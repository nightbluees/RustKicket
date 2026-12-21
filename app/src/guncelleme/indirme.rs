//! Paketi indirme, SHA-256 doğrulaması, açma ve yeni sürümün bu bilgisayarda çalıştığının denenmesi.
//!
//! Her şey `%LOCALAPPDATA%\RustKicket\guncelleme` içinde olur; kurulu uygulamaya burada HİÇ dokunulmaz. Bir deneme
//! yarıda kesilirse klasör silinir ve baştan başlanır.

use super::denetim::{Kaynak, Paket, YeniSurum};
use super::surum::Surum;
use super::{gunluk, kurulum, Asama, Hata};
use sha2::{Digest, Sha256};
use std::fmt;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Başarısız indirmeden sonra beklenecek süreler (deneme sayısı = bir fazlası). Sonra kullanıcıya "Tekrar dene" sunulur.
const BEKLEMELER: [Duration; 2] = [Duration::from_secs(2), Duration::from_secs(5)];
/// Bu süre boyunca hiç veri gelmezse bağlantı kopmuş sayılır
const VERI_BEKLEME: Duration = Duration::from_secs(30);
const INDIRME_SURESI: Duration = Duration::from_secs(60 * 60);
/// Paket bundan büyük olamaz (bozuk yanıt diski doldurmasın)
const EN_BUYUK: u64 = 1024 * 1024 * 1024;
/// Yeni sürümün ilk çalışması: virüs tarayıcı ilk açılışta tüm kitaplıkları tarayabilir (~60 sn görüldü)
const SINAMA_SURESI: Duration = Duration::from_secs(180);

pub(super) fn calisma_klasoru() -> PathBuf {
    let taban = std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    taban.join("RustKicket").join("guncelleme")
}

pub(super) fn io_hata(e: impl fmt::Display) -> Hata {
    Hata::Kurulum(e.to_string())
}

/// Paketi indir, doğrula, aç ve dene; kurulmaya hazır sürümün klasörünü döndürür
pub async fn hazirla(http: &reqwest::Client, kaynak: &Kaynak, yeni: &YeniSurum, bildir: impl Fn(Asama)) -> Result<PathBuf, Hata> {
    let paket = yeni.paket.as_ref().ok_or(Hata::PaketYok)?;
    let klasor = calisma_klasoru();
    let zip = indir_tekrarli(http, kaynak, paket, &klasor, &BEKLEMELER, &bildir).await?;
    bildir(Asama::Hazirlaniyor);
    let surum = yeni.surum.clone();
    let sonuc = tokio::task::spawn_blocking(move || ac_ve_sina(&zip, &surum)).await.map_err(io_hata).and_then(|s| s);
    if sonuc.is_err() {
        temizle(&klasor);
    }
    sonuc
}

/// İndir + doğrula; ağ kesintisi, sunucu hatası ya da tutmayan özette temizleyip `beklemeler` kadar yeniden dene
async fn indir_tekrarli(
    http: &reqwest::Client,
    kaynak: &Kaynak,
    paket: &Paket,
    klasor: &Path,
    beklemeler: &[Duration],
    bildir: &impl Fn(Asama),
) -> Result<PathBuf, Hata> {
    let mut deneme = 0;
    loop {
        gunluk::bilgi(format!("{} indiriliyor (deneme {}/{})", paket.ad, deneme + 1, beklemeler.len() + 1));
        let e = match indir(http, kaynak, paket, klasor, bildir).await {
            Ok(zip) => return Ok(zip),
            Err(e) => e,
        };
        gunluk::hata(format!("indirme başarısız: {e:?}"));
        temizle(klasor);
        match beklemeler.get(deneme) {
            Some(sure) if matches!(e, Hata::Ag | Hata::Sunucu(_) | Hata::Dogrulama) => {
                deneme += 1;
                bildir(Asama::Bekleniyor);
                tokio::time::sleep(*sure).await;
            }
            _ => return Err(e),
        }
    }
}

async fn indir(http: &reqwest::Client, kaynak: &Kaynak, paket: &Paket, klasor: &Path, bildir: &impl Fn(Asama)) -> Result<PathBuf, Hata> {
    if klasor.exists() {
        std::fs::remove_dir_all(klasor).map_err(io_hata)?;
    }
    std::fs::create_dir_all(klasor).map_err(io_hata)?;
    let gecici = klasor.join("paket.indiriliyor");
    bildir(Asama::Indiriliyor { alinan: 0, toplam: paket.boyut });

    let mut yanit = http.get(&paket.adres).timeout(INDIRME_SURESI).send().await.map_err(|_| Hata::Ag)?;
    if !yanit.status().is_success() {
        return Err(Hata::Sunucu(yanit.status().as_u16()));
    }
    if !kaynak.indirme_yeri_uygun(yanit.url()) {
        gunluk::hata(format!("indirme beklenmeyen bir sunucuya yönlendi: {}", yanit.url().host_str().unwrap_or("?")));
        return Err(Hata::Dogrulama);
    }
    let toplam = yanit.content_length().unwrap_or(paket.boyut);
    let sinir = if paket.boyut > 0 { paket.boyut } else { EN_BUYUK };
    let mut dosya = std::fs::File::create(&gecici).map_err(io_hata)?;
    let mut alinan = 0u64;
    while let Some(parca) = tokio::time::timeout(VERI_BEKLEME, yanit.chunk()).await.map_err(|_| Hata::Ag)?.map_err(|_| Hata::Ag)? {
        alinan += parca.len() as u64;
        if alinan > sinir {
            return Err(Hata::Dogrulama);
        }
        dosya.write_all(&parca).map_err(io_hata)?;
        bildir(Asama::Indiriliyor { alinan, toplam });
    }
    if toplam > 0 && alinan < toplam {
        return Err(Hata::Ag);
    }
    dosya.sync_all().map_err(io_hata)?;
    drop(dosya);

    // Özet, diske yazılmış dosyadan hesaplanır: açılacak olan da tam olarak bu baytlar
    bildir(Asama::Dogrulaniyor);
    let g = gecici.clone();
    let bulunan = tokio::task::spawn_blocking(move || dosya_ozeti(&g)).await.map_err(io_hata)?.map_err(io_hata)?;
    if bulunan != paket.sha256 {
        gunluk::hata(format!("SHA-256 tutmadı: beklenen {}, bulunan {bulunan}", paket.sha256));
        return Err(Hata::Dogrulama);
    }
    gunluk::bilgi(format!("{alinan} bayt indirildi, SHA-256 doğrulandı: {bulunan}"));
    let zip = klasor.join("paket.zip");
    std::fs::rename(&gecici, &zip).map_err(io_hata)?;
    Ok(zip)
}

fn dosya_ozeti(yol: &Path) -> std::io::Result<String> {
    let mut dosya = std::fs::File::open(yol)?;
    let mut ozet = Sha256::new();
    let mut tampon = vec![0u8; 256 * 1024];
    loop {
        match dosya.read(&mut tampon)? {
            0 => break,
            n => ozet.update(&tampon[..n]),
        }
    }
    Ok(ozet.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Ertelenen güncellemenin indirme klasörünü sil
pub(super) fn birak() {
    temizle(&calisma_klasoru());
}

fn temizle(klasor: &Path) {
    if let Err(e) = std::fs::remove_dir_all(klasor) {
        if e.kind() != std::io::ErrorKind::NotFound {
            gunluk::hata(format!("geçici dosyalar silinemedi: {e}"));
        }
    }
}

/// Zip'i yanındaki `acik` klasörüne aç, sürüm klasörünü bul ve içindeki uygulamayı dene
fn ac_ve_sina(zip: &Path, surum: &Surum) -> Result<PathBuf, Hata> {
    let acik = zip.with_file_name("acik");
    zip_ac(zip, &acik)?;
    let _ = std::fs::remove_file(zip);
    // Zip'te tek üst klasör var (RustKicket-X.Y.Z-windows-x64)
    let klasor = std::fs::read_dir(&acik)
        .map_err(io_hata)?
        .flatten()
        .map(|g| g.path())
        .find(|p| p.join(kurulum::EXE).is_file() && p.join("lib").join(kurulum::GIRIS_EXE).is_file())
        .ok_or_else(|| Hata::Kurulum("pakette rustkicket.exe bulunamadı".into()))?;
    sina(&klasor.join(kurulum::EXE), surum)?;
    gunluk::bilgi(format!("{surum} açıldı ve bu bilgisayarda çalıştığı doğrulandı"));
    Ok(klasor)
}

/// Windows'un kendi tar.exe'si (bsdtar) zip açar; mutlak ve `..` içeren yolları reddeder
fn zip_ac(zip: &Path, hedef: &Path) -> Result<(), Hata> {
    std::fs::create_dir_all(hedef).map_err(io_hata)?;
    let tar = std::env::var_os("SystemRoot").map(|r| PathBuf::from(r).join("System32").join("tar.exe")).unwrap_or_else(|| PathBuf::from("tar"));
    let mut komut = std::process::Command::new(tar);
    komut.arg("-xf").arg(zip).arg("-C").arg(hedef);
    penceresiz(&mut komut);
    let cikti = komut.output().map_err(io_hata)?;
    if !cikti.status.success() {
        return Err(Hata::Kurulum(format!("zip açılamadı: {}", String::from_utf8_lossy(&cikti.stderr).trim())));
    }
    Ok(())
}

/// Yeni exe'yi `--surum-denetle <sürüm>` ile çalıştır: kitaplıkları yüklenip doğru sürümü bildirmiyorsa eski sürüme
/// hiç dokunulmadan vazgeçilir. (Yanlış numaralı paket sonu gelmeyen güncelleme döngüsü yaratırdı.)
fn sina(exe: &Path, surum: &Surum) -> Result<(), Hata> {
    let mut komut = std::process::Command::new(exe);
    komut.arg(super::SINA_BAYRAGI).arg(surum.to_string());
    penceresiz(&mut komut);
    let mut surec = komut.spawn().map_err(|e| Hata::Kurulum(format!("yeni sürüm başlatılamadı: {e}")))?;
    let son = Instant::now() + SINAMA_SURESI;
    loop {
        match surec.try_wait().map_err(io_hata)? {
            Some(d) if d.success() => return Ok(()),
            Some(d) => return Err(Hata::Kurulum(format!("yeni sürüm bu bilgisayarda çalışmadı ({d})"))),
            None if Instant::now() >= son => {
                let _ = surec.kill();
                let _ = surec.wait();
                return Err(Hata::Kurulum("yeni sürümün denemesi zaman aşımına uğradı".into()));
            }
            None => std::thread::sleep(Duration::from_millis(100)),
        }
    }
}

fn penceresiz(komut: &mut std::process::Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        komut.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    #[cfg(not(windows))]
    let _ = komut;
}

#[cfg(test)]
mod testler {
    use super::*;
    use std::sync::{Arc, Mutex};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    /// Sırayla verilen yanıtları (durum satırı + bildirilen uzunluk, gövde) döndüren yerel sunucu
    async fn sunucu(yanitlar: Vec<(&'static str, usize, Vec<u8>)>) -> u16 {
        let dinle = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = dinle.local_addr().unwrap().port();
        tokio::spawn(async move {
            for (durum, uzunluk, govde) in yanitlar {
                let (mut s, _) = dinle.accept().await.unwrap();
                let mut b = [0u8; 4096];
                let _ = s.read(&mut b).await;
                let _ = s.write_all(format!("HTTP/1.1 {durum}\r\nContent-Length: {uzunluk}\r\nConnection: close\r\n\r\n").as_bytes()).await;
                let _ = s.write_all(&govde).await;
                let _ = s.shutdown().await;
            }
        });
        port
    }

    fn ozet(b: &[u8]) -> String {
        Sha256::digest(b).iter().map(|b| format!("{b:02x}")).collect()
    }

    /// (sonuç, görülen aşamalar, klasör) — sonda klasörün durumu çağıranda denetlenir
    async fn calistir(ad: &str, yanitlar: Vec<(&'static str, usize, Vec<u8>)>, sha256: String) -> (Result<PathBuf, Hata>, Vec<Asama>, PathBuf) {
        let _ = rustls::crypto::ring::default_provider().install_default();
        let klasor = std::env::temp_dir().join(format!("rustkicket-indirme-{}-{ad}", std::process::id()));
        let port = sunucu(yanitlar).await;
        let paket = Paket { ad: "x.zip".into(), adres: format!("http://127.0.0.1:{port}/x.zip"), boyut: 0, sha256 };
        let asamalar = Arc::new(Mutex::new(Vec::new()));
        let a = asamalar.clone();
        let http = reqwest::Client::builder().no_proxy().build().unwrap();
        let r = indir_tekrarli(&http, &Kaynak::yerel(port), &paket, &klasor, &[Duration::from_millis(10); 2], &|x| a.lock().unwrap().push(x)).await;
        let a = asamalar.lock().unwrap().clone();
        (r, a, klasor)
    }

    #[tokio::test]
    async fn indirilir_ve_dogrulanir() {
        let g = vec![7u8; 100_000];
        let (r, asamalar, k) = calistir("tamam", vec![("200 OK", g.len(), g.clone())], ozet(&g)).await;
        assert_eq!(std::fs::read(r.unwrap()).unwrap(), g);
        assert!(asamalar.contains(&Asama::Indiriliyor { alinan: 100_000, toplam: 100_000 }));
        assert_eq!(asamalar.last(), Some(&Asama::Dogrulaniyor));
        assert!(!k.join("paket.indiriliyor").exists());
        let _ = std::fs::remove_dir_all(&k);
    }

    #[tokio::test]
    async fn yarida_kesilirse_yeniden_denenir() {
        let g = vec![3u8; 50_000];
        let yanitlar = vec![("200 OK", g.len(), g[..20_000].to_vec()), ("503 Service Unavailable", 0, vec![]), ("200 OK", g.len(), g.clone())];
        let (r, asamalar, k) = calistir("kesik", yanitlar, ozet(&g)).await;
        assert_eq!(std::fs::read(r.unwrap()).unwrap(), g);
        assert_eq!(asamalar.iter().filter(|a| **a == Asama::Bekleniyor).count(), 2);
        let _ = std::fs::remove_dir_all(&k);
    }

    #[tokio::test]
    async fn tutmayan_ozet_reddedilir_ve_temizlenir() {
        let g = vec![1u8; 1000];
        let yanitlar = (0..3).map(|_| ("200 OK", g.len(), g.clone())).collect();
        let (r, _, k) = calistir("ozet", yanitlar, ozet(b"baska")).await;
        assert_eq!(r, Err(Hata::Dogrulama));
        assert!(!k.exists(), "doğrulanmayan paket diskte kalmamalı");
    }

    #[tokio::test]
    async fn sunucu_yoksa_hata_doner() {
        let (r, _, k) = calistir("yok", vec![], ozet(b"")).await;
        assert_eq!(r, Err(Hata::Ag));
        assert!(!k.exists());
    }
}
