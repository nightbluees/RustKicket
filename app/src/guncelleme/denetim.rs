//! Sürüm denetimi.
//!
//! 1. `github.com/<depo>/releases/latest` adresine HEAD: son kararlı sürümün `releases/tag/vX.Y.Z` sayfasına yönlenir.
//!    Her açılışta yapılan tek istek budur; GitHub API'sinin IP başına saatlik 60 istek sınırını harcamaz.
//! 2. Yalnızca daha yeni sürüm varsa API'den o sürümün notları, paketi ve SHA-256 özeti (`digest`) alınır.
//! 3. API yanıt vermezse (istek sınırı: 403/429) özet, sürüm sayfasının dosya listesinden okunur; notlar gösterilmez.
//!
//! Özeti bilinmeyen paket `paket: None` sayılır: ne kurulur ne de kullanıcı güncellemeye zorlanır.

use super::surum::{ayristir, paket_adi, yeni_mi, Surum};
use super::Hata;
use serde::Deserialize;
use std::time::Duration;

const ISTEK_SURESI: Duration = Duration::from_secs(10);
/// Sürüm notlarından gösterilecek en fazla karakter
const NOT_SINIRI: usize = 8000;

/// Sürümlerin alındığı yer. Yayımlanan uygulamada her zaman GitHub'dır.
#[derive(Clone, Debug)]
pub struct Kaynak {
    sayfa: String,
    api: String,
    yerel: bool,
}

impl Kaynak {
    pub fn gecerli() -> Kaynak {
        // Uçtan uca deneme (tools/test-update.ps1). Son kullanıcı derlemesinde bu dal HİÇ derlenmez.
        #[cfg(debug_assertions)]
        if let Some(port) = std::env::var("RUSTKICKET_TEST_GUNCELLEME").ok().and_then(|p| p.parse().ok()) {
            return Kaynak::yerel(port);
        }
        Kaynak { sayfa: super::DEPO_SAYFASI.into(), api: "https://api.github.com/repos/nightbluees/RustKicket".into(), yerel: false }
    }

    #[cfg(any(test, debug_assertions))]
    pub fn yerel(port: u16) -> Kaynak {
        Kaynak { sayfa: format!("http://127.0.0.1:{port}/depo"), api: format!("http://127.0.0.1:{port}/api"), yerel: true }
    }

    fn etiket_oneki(&self) -> String {
        format!("{}/releases/tag/", self.sayfa)
    }

    fn indirme_oneki(&self) -> String {
        format!("{}/releases/download/", self.sayfa)
    }

    /// Paketin gerçekten indiği adres (yönlendirmeden sonra) GitHub'ın mı ve şifreli mi
    pub fn indirme_yeri_uygun(&self, adres: &reqwest::Url) -> bool {
        if self.yerel {
            return adres.host_str() == Some("127.0.0.1");
        }
        let sunucu = adres.host_str().unwrap_or_default();
        adres.scheme() == "https" && (sunucu == "github.com" || sunucu.ends_with(".githubusercontent.com"))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct YeniSurum {
    pub surum: Surum,
    /// Sürümün GitHub sayfası
    pub sayfa: String,
    /// Sürüm notları, sade satırlar: (başlık mı, metin)
    pub notlar: Vec<(bool, String)>,
    /// Bu bilgisayara uygun, özeti bilinen paket (yoksa yalnızca sayfa açılabilir)
    pub paket: Option<Paket>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Paket {
    pub ad: String,
    pub adres: String,
    /// Bayt; bilinmiyorsa 0
    pub boyut: u64,
    /// GitHub'ın verdiği SHA-256 (küçük harf onaltılık)
    pub sha256: String,
}

#[derive(Deserialize)]
struct SurumYaniti {
    tag_name: String,
    #[serde(default)]
    html_url: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<Varlik>,
}

#[derive(Deserialize)]
struct Varlik {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
    /// "sha256:<64 onaltılık>" (GitHub her varlık için hesaplar)
    #[serde(default)]
    digest: Option<String>,
}

/// "sha256:<64 onaltılık>…" → küçük harf özet
fn sha256_ayikla(metin: &str) -> Option<String> {
    let s = metin.trim().strip_prefix("sha256:")?;
    let ozet = s.get(..64)?;
    let bitti = !s[64..].starts_with(|c: char| c.is_ascii_hexdigit());
    (bitti && ozet.bytes().all(|b| b.is_ascii_hexdigit())).then(|| ozet.to_ascii_lowercase())
}

/// Son sürümü sor. Ok(None): güncel (ya da hiç sürüm yok).
pub async fn son_surumu_al(http: &reqwest::Client, kaynak: &Kaynak, calisan: &Surum) -> Result<Option<YeniSurum>, Hata> {
    let yanit = http.head(format!("{}/releases/latest", kaynak.sayfa)).timeout(ISTEK_SURESI).send().await.map_err(|_| Hata::Ag)?;
    let kod = yanit.status().as_u16();
    // Depo herkese açık değil ya da hiç sürüm yayımlanmamış
    if kod == 404 {
        return Ok(None);
    }
    if !yanit.status().is_success() {
        super::gunluk::bilgi(format!("sürüm sayfası HTTP {kod} verdi, API'den soruluyor"));
        return api_al(http, kaynak, "latest", calisan).await;
    }
    let Some((surum, etiket)) = yonlendirmeyi_coz(kaynak, yanit.url().as_str(), calisan)? else { return Ok(None) };
    match api_al(http, kaynak, &format!("tags/{etiket}"), calisan).await {
        Ok(y) => Ok(y),
        Err(e) => {
            super::gunluk::bilgi(format!("GitHub API yanıt vermedi ({e:?}), {etiket} dosya listesinden okunuyor"));
            dosya_listesinden_al(http, kaynak, surum, &etiket).await.map(Some)
        }
    }
}

async fn metin_al(http: &reqwest::Client, adres: &str) -> Result<String, Hata> {
    let yanit = http
        .get(adres)
        .header(reqwest::header::ACCEPT, "application/vnd.github+json, text/html;q=0.9")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .timeout(ISTEK_SURESI)
        .send()
        .await
        .map_err(|_| Hata::Ag)?;
    if !yanit.status().is_success() {
        return Err(Hata::Sunucu(yanit.status().as_u16()));
    }
    yanit.text().await.map_err(|_| Hata::Ag)
}

async fn api_al(http: &reqwest::Client, kaynak: &Kaynak, hangi: &str, calisan: &Surum) -> Result<Option<YeniSurum>, Hata> {
    match metin_al(http, &format!("{}/releases/{hangi}", kaynak.api)).await {
        Ok(m) => yaniti_coz(kaynak, &m, calisan),
        Err(Hata::Sunucu(404)) if hangi == "latest" => Ok(None),
        Err(e) => Err(e),
    }
}

/// API yanıtı → çalışandan yeniyse bilgisi (taslak ve ön sürümler önerilmez)
fn yaniti_coz(kaynak: &Kaynak, json: &str, calisan: &Surum) -> Result<Option<YeniSurum>, Hata> {
    let y: SurumYaniti = serde_json::from_str(json).map_err(|_| Hata::Bozuk)?;
    if y.draft || y.prerelease {
        return Ok(None);
    }
    let surum = ayristir(&y.tag_name).ok_or(Hata::Bozuk)?;
    if !yeni_mi(&surum, calisan) {
        return Ok(None);
    }
    let onek = kaynak.indirme_oneki();
    let paket = paket_adi(&surum).and_then(|ad| {
        let v = y.assets.iter().find(|v| v.name == ad && v.browser_download_url.starts_with(&onek))?;
        Some(Paket { ad, adres: v.browser_download_url.clone(), boyut: v.size, sha256: sha256_ayikla(v.digest.as_deref()?)? })
    });
    let sayfa = if y.html_url.starts_with(&kaynak.etiket_oneki()) { y.html_url } else { super::SURUMLER_SAYFASI.to_string() };
    Ok(Some(YeniSurum { surum, sayfa, notlar: notlari_sadele(&y.body.unwrap_or_default()), paket }))
}

/// `releases/latest`'in yönlendiği adres → çalışandan yeniyse (sürüm, etiket)
fn yonlendirmeyi_coz(kaynak: &Kaynak, adres: &str, calisan: &Surum) -> Result<Option<(Surum, String)>, Hata> {
    // Hiç sürüm yoksa `releases` sayfasında kalınır
    let Some(etiket) = adres.strip_prefix(&kaynak.etiket_oneki()) else { return Ok(None) };
    let surum = ayristir(etiket).ok_or(Hata::Bozuk)?;
    // Sonraki adreslere yalnızca "vX.Y.Z[-ön]" biçimindeki etiket girer
    if etiket != format!("v{surum}") || !surum.build.is_empty() {
        return Err(Hata::Bozuk);
    }
    Ok((surum.pre.is_empty() && yeni_mi(&surum, calisan)).then(|| (surum, etiket.to_string())))
}

async fn dosya_listesinden_al(http: &reqwest::Client, kaynak: &Kaynak, surum: Surum, etiket: &str) -> Result<YeniSurum, Hata> {
    let html = metin_al(http, &format!("{}/releases/expanded_assets/{etiket}", kaynak.sayfa)).await?;
    let paket = paket_adi(&surum).and_then(|ad| {
        let sha256 = listede_ozet_bul(&html, &ad)?;
        Some(Paket { adres: format!("{}{etiket}/{ad}", kaynak.indirme_oneki()), ad, boyut: 0, sha256 })
    });
    Ok(YeniSurum { sayfa: format!("{}{etiket}", kaynak.etiket_oneki()), surum, notlar: Vec::new(), paket })
}

/// Sürüm sayfasının dosya listesinde `…/<ad>"` bağlantısını izleyen özet. Bir sonraki dosyanın özetine taşılmaz.
fn listede_ozet_bul(html: &str, ad: &str) -> Option<String> {
    let aranan = format!("/{ad}\"");
    let kalan = &html[html.find(&aranan)? + aranan.len()..];
    let satir = &kalan[..kalan.find("href=\"").unwrap_or(kalan.len())];
    sha256_ayikla(&satir[satir.find("sha256:")?..])
}

/// Sürüm notlarını sade satırlara çevirir: (başlık mı, metin). Markdown işaretleri atılır.
fn notlari_sadele(md: &str) -> Vec<(bool, String)> {
    let md = md.replace("\r\n", "\n");
    // İş akışının eklediği kurulum/özet bilgisi ("---" ayracından sonrası) uygulamada gösterilmez
    let md = md.split("\n---\n").next().unwrap_or_default();
    let mut v = Vec::new();
    let mut uzunluk = 0;
    // CHANGELOG satırları 120 karakterde kırılır; girintili devam satırı önceki maddeye eklenir
    let mut satirlar: Vec<String> = Vec::new();
    for ham in md.lines() {
        match satirlar.last_mut() {
            Some(son) if ham.starts_with("  ") && !ham.trim().is_empty() && !ham.trim_start().starts_with(['-', '*']) && !son.is_empty() => {
                son.push(' ');
                son.push_str(ham.trim());
            }
            _ => satirlar.push(ham.trim().to_string()),
        }
    }
    for s in satirlar.iter().filter(|s| !s.is_empty()) {
        uzunluk += s.chars().count();
        if uzunluk > NOT_SINIRI {
            v.push((false, "…".to_string()));
            break;
        }
        let baslik = s.starts_with('#');
        let madde = s.strip_prefix("- ").or_else(|| s.strip_prefix("* "));
        let govde = if baslik { s.trim_start_matches('#').trim() } else { madde.unwrap_or(s) };
        let mut temiz = String::with_capacity(govde.len());
        // [metin](adres) → metin; ** ve ` işaretleri atılır
        let mut kalan = govde;
        while let Some(i) = kalan.find('[') {
            temiz.push_str(&kalan[..i]);
            let geri = &kalan[i + 1..];
            match geri.find("](").and_then(|j| geri[j + 2..].find(')').map(|k| (j, j + 2 + k))) {
                Some((j, son)) => {
                    temiz.push_str(&geri[..j]);
                    kalan = &geri[son + 1..];
                }
                None => {
                    temiz.push('[');
                    kalan = geri;
                }
            }
        }
        temiz.push_str(kalan);
        let temiz = temiz.replace("**", "").replace('`', "");
        v.push((baslik, if !baslik && madde.is_some() { format!("• {temiz}") } else { temiz }));
    }
    v
}

#[cfg(test)]
mod testler {
    use super::*;

    const OZET: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
    const ETIKET: &str = "https://github.com/nightbluees/RustKicket/releases/tag/";

    fn s(x: &str) -> Surum {
        ayristir(x).unwrap()
    }

    fn github() -> Kaynak {
        Kaynak { sayfa: super::super::DEPO_SAYFASI.into(), api: String::new(), yerel: false }
    }

    fn yanit(etiket: &str) -> String {
        let ad = paket_adi(&s("0.2.0")).unwrap_or_default();
        format!(
            r####"{{"tag_name":"{etiket}","html_url":"{ETIKET}{etiket}","body":"### Added\r\n- Yeni\n\n---\nKurulum","draft":false,"prerelease":false,"assets":[{{"name":"RustKicket-0.2.0-setup.exe","browser_download_url":"https://github.com/nightbluees/RustKicket/releases/download/{etiket}/RustKicket-0.2.0-setup.exe","size":9,"digest":"sha256:{}"}},{{"name":"{ad}","browser_download_url":"https://github.com/nightbluees/RustKicket/releases/download/{etiket}/{ad}","size":1234,"digest":"sha256:{OZET}"}}]}}"####,
            "b".repeat(64)
        )
    }

    #[cfg(windows)]
    #[test]
    fn yeni_surum_bulunur() {
        let y = yaniti_coz(&github(), &yanit("v0.2.0"), &s("0.1.0")).unwrap().unwrap();
        assert_eq!(y.surum, s("0.2.0"));
        assert_eq!(y.sayfa, format!("{ETIKET}v0.2.0"));
        assert_eq!(y.notlar, vec![(true, "Added".to_string()), (false, "• Yeni".to_string())]);
        let p = y.paket.unwrap();
        assert!(p.adres.ends_with(&p.ad));
        assert_eq!((p.boyut, p.sha256.as_str()), (1234, OZET));
    }

    #[test]
    fn ayni_ya_da_eski_surum_yok_sayilir() {
        let k = github();
        assert_eq!(yaniti_coz(&k, &yanit("v0.1.0"), &s("0.1.0")), Ok(None));
        assert_eq!(yaniti_coz(&k, &yanit("v0.0.9"), &s("0.1.0")), Ok(None));
        let on = yanit("v0.2.0").replace(r#""prerelease":false"#, r#""prerelease":true"#);
        assert_eq!(yaniti_coz(&k, &on, &s("0.1.0")), Ok(None));
        assert_eq!(yaniti_coz(&k, "{bozuk", &s("0.1.0")), Err(Hata::Bozuk));
        assert_eq!(yaniti_coz(&k, &yanit("son-surum"), &s("0.1.0")), Err(Hata::Bozuk));
    }

    #[test]
    fn baska_adres_ve_ozetsiz_paket_kabul_edilmez() {
        let k = github();
        let coz = |j: String| yaniti_coz(&k, &j, &s("0.1.0")).unwrap().unwrap();
        assert_eq!(coz(yanit("v0.2.0").replace("https://github.com/nightbluees/RustKicket/releases/download/", "https://kotu.test/")).paket, None);
        assert_eq!(coz(yanit("v0.2.0").replace(&format!("sha256:{OZET}"), "md5:abc")).paket, None);
        assert_eq!(coz(yanit("v0.2.0").replace(ETIKET, "https://kotu.test/")).sayfa, super::super::SURUMLER_SAYFASI);
        let uygun = |a: &str| k.indirme_yeri_uygun(&reqwest::Url::parse(a).unwrap());
        assert!(uygun("https://release-assets.githubusercontent.com/x"));
        assert!(!uygun("http://release-assets.githubusercontent.com/x"));
        assert!(!uygun("https://githubusercontent.com.kotu.test/x"));
    }

    #[test]
    fn yonlendirme_cozulur() {
        let k = github();
        let coz = |a: &str, c: &str| yonlendirmeyi_coz(&k, a, &s(c));
        assert_eq!(coz(&format!("{ETIKET}v0.2.0"), "0.1.0"), Ok(Some((s("0.2.0"), "v0.2.0".into()))));
        // Güncel, sürüm yok, ön sürüm, başka adres, garip etiket
        assert_eq!(coz(&format!("{ETIKET}v0.2.0"), "0.2.0"), Ok(None));
        assert_eq!(coz("https://github.com/nightbluees/RustKicket/releases", "0.1.0"), Ok(None));
        assert_eq!(coz(&format!("{ETIKET}v0.3.0-rc.1"), "0.1.0"), Ok(None));
        assert_eq!(coz("https://x/releases/tag/v9.0.0", "0.1.0"), Ok(None));
        assert_eq!(coz(&format!("{ETIKET}v0.2.0/../x"), "0.1.0"), Err(Hata::Bozuk));
        assert_eq!(coz(&format!("{ETIKET}v0.2.0+x"), "0.1.0"), Err(Hata::Bozuk));
    }

    #[test]
    fn dosya_listesinden_ozet() {
        // GitHub'ın `expanded_assets` yanıtının kısaltılmışı (0.6.0, 20 Aralık 2026)
        let html = format!(
            r#"<a href="/d/RustKicket-0.6.0-setup.exe" rel="nofollow"></a><span>sha256:{}</span>
            <a href="/d/RustKicket-0.6.0-windows-x64.zip" rel="nofollow"></a><span>sha256:{OZET}</span><clipboard-copy value="sha256:{OZET}">
            <a href="/d/ozetsiz.zip"></a> <a href="/d/v0.6.0.zip"></a><span>sha256:{OZET}</span>"#,
            "b".repeat(64)
        );
        assert_eq!(listede_ozet_bul(&html, "RustKicket-0.6.0-windows-x64.zip").as_deref(), Some(OZET));
        assert_eq!(listede_ozet_bul(&html, "ozetsiz.zip"), None);
        assert_eq!(listede_ozet_bul(&html, "yok.zip"), None);
        assert_eq!(sha256_ayikla("sha256:kisa"), None);
        assert_eq!(sha256_ayikla(&format!("sha256:{OZET}a")), None);
    }

    #[test]
    fn notlar_sadelesir() {
        let v = notlari_sadele("## [0.2.0] — 2026-12-13\n\n### Added\n- **Güncelleme** denetimi ([#3](https://x))\n  devam satırı\n* `kod`\nDüz satır");
        assert_eq!(
            v,
            vec![
                (true, "[0.2.0] — 2026-12-13".to_string()),
                (true, "Added".to_string()),
                (false, "• Güncelleme denetimi (#3) devam satırı".to_string()),
                (false, "• kod".to_string()),
                (false, "Düz satır".to_string()),
            ]
        );
        assert!(notlari_sadele(&"- abcdefgh\n".repeat(5000)).len() < 1000);
    }
    /// Yola göre yanıt veren yerel "GitHub"; `api`: API'nin durum satırı ve gövdesi. Dönüş: (port, istenen yollar)
    async fn sunucu(etiket: &'static str, api: (&'static str, String), liste: String) -> (u16, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let _ = rustls::crypto::ring::default_provider().install_default();
        let dinle = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = dinle.local_addr().unwrap().port();
        let istekler = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let kayit = istekler.clone();
        tokio::spawn(async move {
            while let Ok((mut s, _)) = dinle.accept().await {
                let mut b = [0u8; 4096];
                let n = s.read(&mut b).await.unwrap_or(0);
                let ilk = String::from_utf8_lossy(&b[..n]).lines().next().unwrap_or_default().to_string();
                let yol = ilk.split(' ').nth(1).unwrap_or_default().to_string();
                let (durum, ek, govde) = match yol.as_str() {
                    "/depo/releases/latest" => ("302 Found", format!("Location: /depo/releases/tag/{etiket}\r\n"), String::new()),
                    y if y.starts_with("/api/") => (api.0, String::new(), api.1.clone()),
                    y if y.contains("/expanded_assets/") => ("200 OK", String::new(), liste.clone()),
                    _ => ("200 OK", String::new(), String::new()),
                };
                kayit.lock().unwrap().push(yol);
                let _ = s.write_all(format!("HTTP/1.1 {durum}\r\n{ek}Content-Length: {}\r\nConnection: close\r\n\r\n{govde}", govde.len()).as_bytes()).await;
                let _ = s.shutdown().await;
            }
        });
        (port, istekler)
    }

    async fn sor(port: u16, calisan: &str) -> Result<Option<YeniSurum>, Hata> {
        let http = reqwest::Client::builder().no_proxy().build().unwrap();
        son_surumu_al(&http, &Kaynak::yerel(port), &s(calisan)).await
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn api_siniri_dolunca_dosya_listesi_kullanilir() {
        let ad = paket_adi(&s("0.2.0")).unwrap();
        let liste = format!(r#"<a href="/depo/releases/download/v0.2.0/{ad}"></a><span>sha256:{OZET}</span>"#);
        let (port, istekler) = sunucu("v0.2.0", ("403 Forbidden", String::new()), liste).await;
        let y = sor(port, "0.1.0").await.unwrap().unwrap();
        let p = y.paket.unwrap();
        assert_eq!((y.surum, p.sha256.as_str()), (s("0.2.0"), OZET));
        assert_eq!(p.adres, format!("http://127.0.0.1:{port}/depo/releases/download/v0.2.0/{ad}"));
        assert!(istekler.lock().unwrap().iter().any(|y| y == "/api/releases/tags/v0.2.0"));
        // Güncelken API'ye hiç gidilmez
        istekler.lock().unwrap().clear();
        assert_eq!(sor(port, "0.2.0").await, Ok(None));
        assert!(!istekler.lock().unwrap().iter().any(|y| y.starts_with("/api/")));
    }

    #[tokio::test]
    async fn baglanti_yoksa_ag_hatasi() {
        let _ = rustls::crypto::ring::default_provider().install_default();
        let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        assert_eq!(sor(port, "0.1.0").await, Err(Hata::Ag));
    }
}
