//! Kurulum: indirilmiş, doğrulanmış sürümü kurulu klasöre uygulama ve uygulamayı yeniden açma.
//!
//! Çalışan exe kendini değiştiremez; uygulama temiz kapanır, YENİ sürümün exe'si `--guncelleme-uygula <pid> <klasör>`
//! ile eski süreci bekler. Önce bütün yeni dosyalar hedefe `.yeni` adıyla yazılıp diske işlenir (disk dolarsa ya da
//! yazılamazsa eski sürüme hiç dokunulmamış olur), sonra yalnızca ad değiştirilir: eski → `.eski`, `.yeni` → asıl ad.
//! Bir adım başarısız olursa hepsi geri alınır.
//!
//! SÖZLEŞME: `--guncelleme-uygula <pid> <klasör>` eski sürümler tarafından çağrılır; anlamı DEĞİŞTİRİLMEZ.

use super::gunluk;
use super::indirme::calisma_klasoru;
use super::surum::{self, Surum};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub const EXE: &str = "rustkicket.exe";
pub const GIRIS_EXE: &str = "rustkicket-giris.exe";
const UYGULA_BAYRAGI: &str = "--guncelleme-uygula";
/// Eski sürecin kapanması için en uzun bekleme
const KAPANMA_SURESI: Duration = Duration::from_secs(60);

/// Bu kopya kendini güncelleyebilir mi
#[derive(Clone, Debug, PartialEq)]
pub enum Kurulum {
    /// Paketten kurulmamış (`cargo run`, `target\…`): güncellemeye zorlanmaz, yalnızca bilgi verilir
    Gelistirme,
    /// Paketten kurulmuş ama klasöre yazılamıyor: yeni sürüm elle kurulmalı
    Yazilamaz,
    Hazir(PathBuf),
}

/// Paket kurulumu: exe'nin yanında GStreamer eklentileri ve giriş yardımcısı var
pub fn kurulum_turu() -> Kurulum {
    let klasor = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
    let Some(klasor) = klasor.filter(|_| cfg!(windows)) else { return Kurulum::Gelistirme };
    let paket = klasor.join("lib").join("gstreamer-1.0").is_dir() && klasor.join("lib").join(GIRIS_EXE).is_file();
    if !paket || klasor.starts_with(calisma_klasoru()) {
        return Kurulum::Gelistirme;
    }
    let deneme = klasor.join(format!(".rustkicket-yazma-denemesi-{}", std::process::id()));
    if std::fs::write(&deneme, b"").is_err() {
        return Kurulum::Yazilamaz;
    }
    let _ = std::fs::remove_file(&deneme);
    Kurulum::Hazir(klasor)
}

// ------------------------------------------------------------------ Süreçler arası kilit

fn yerel_klasor() -> PathBuf {
    calisma_klasoru().parent().map(Path::to_path_buf).unwrap_or_else(std::env::temp_dir)
}

/// Aynı anda tek güncelleme: uygulama iki kez açıksa ya da kurucu hâlâ çalışıyorsa indirme klasörü paylaşılmaz.
/// Kilit, dönen dosya kapanınca (süreç çökse bile) bırakılır.
pub fn kilitle(sure: Duration) -> std::io::Result<std::fs::File> {
    dosyayi_kilitle(&yerel_klasor().join("guncelleme.kilit"), sure)
}

fn dosyayi_kilitle(yol: &Path, sure: Duration) -> std::io::Result<std::fs::File> {
    if let Some(k) = yol.parent() {
        std::fs::create_dir_all(k)?;
    }
    // Windows yalnızca okuma ya da tam yazma izniyle açılmış dosyayı kilitler (`append` yetmez: "erişim engellendi")
    let dosya = std::fs::OpenOptions::new().create(true).truncate(false).read(true).write(true).open(yol)?;
    let son = Instant::now() + sure;
    loop {
        match dosya.try_lock() {
            Ok(()) => return Ok(dosya),
            Err(std::fs::TryLockError::Error(e)) => return Err(e),
            Err(std::fs::TryLockError::WouldBlock) if Instant::now() >= son => {
                return Err(std::io::Error::other("başka bir RustKicket güncelleme yapıyor"));
            }
            Err(std::fs::TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(100)),
        }
    }
}

// ------------------------------------------------------------------ Yarım kalan kurulum

/// Kurulumdan hemen önce yazılır. Sonraki açılışta hâlâ eski sürüm çalışıyorsa kurulum tutmamış demektir: kendiliğinden
/// yeniden denenmez (indir → kur → eski sürüm aç döngüsü olmasın), kullanıcıya "Tekrar dene" gösterilir.
fn deneme_dosyasi() -> PathBuf {
    yerel_klasor().join("guncelleme-denemesi.txt")
}

/// Önceki oturumun kurmaya çalıştığı ama kurulamayan sürüm (kayıt okununca silinir)
pub fn yarim_kalan() -> Option<Surum> {
    let metin = std::fs::read_to_string(deneme_dosyasi()).ok()?;
    let _ = std::fs::remove_file(deneme_dosyasi());
    let denenen = surum::ayristir(&metin)?;
    if surum::yeni_mi(&denenen, &surum::calisan()) {
        gunluk::hata(format!("{denenen} kurulumu tamamlanamamış, eski sürüm çalışıyor"));
        return Some(denenen);
    }
    gunluk::bilgi(format!("güncelleme tamamlandı, {} çalışıyor", surum::calisan()));
    None
}

// ------------------------------------------------------------------ Uygulama tarafı

struct Plan {
    /// Yeni sürümün açıldığı klasör
    kaynak: PathBuf,
    hedef: PathBuf,
    surum: Surum,
}

/// Uygulama kapanınca çalıştırılacak kurulum
static BEKLEYEN: std::sync::Mutex<Option<Plan>> = std::sync::Mutex::new(None);

/// Kapanışta `kaynak` klasöründeki yeni sürüm `hedef` klasörüne kurulsun
pub fn planla(kaynak: &Path, hedef: &Path, surum: &Surum) {
    *BEKLEYEN.lock().unwrap_or_else(|e| e.into_inner()) = Some(Plan { kaynak: kaynak.into(), hedef: hedef.into(), surum: surum.clone() });
}

/// `main` en sonda çağırır (video, bağlantılar ve ayar dosyası kapanmıştır): planlanmış kurulum varsa yeni sürümün
/// kurucusunu başlatır. Kurucu başlatılamazsa kullanıcı uygulamasız kalmasın diye eski sürüm yeniden açılır.
pub fn bekleyeni_baslat() {
    let Some(plan) = BEKLEYEN.lock().unwrap_or_else(|e| e.into_inner()).take() else { return };
    if let Err(e) = std::fs::write(deneme_dosyasi(), plan.surum.to_string()) {
        gunluk::hata(format!("deneme kaydı yazılamadı: {e}"));
    }
    let mut komut = std::process::Command::new(plan.kaynak.join(EXE));
    komut.arg(UYGULA_BAYRAGI).arg(std::process::id().to_string()).arg(&plan.hedef).current_dir(&plan.kaynak);
    match komut.spawn() {
        Ok(_) => gunluk::bilgi(format!("{} kurucusu başlatıldı, uygulama kapanıyor", plan.surum)),
        Err(e) => {
            gunluk::hata(format!("kurucu başlatılamadı: {e}"));
            uygulamayi_ac(&plan.hedef);
        }
    }
}

fn uygulamayi_ac(klasor: &Path) {
    match std::process::Command::new(klasor.join(EXE)).current_dir(klasor).spawn() {
        Ok(_) => gunluk::bilgi("uygulama yeniden açıldı"),
        Err(e) => gunluk::hata(format!("uygulama yeniden açılamadı: {e}")),
    }
}

// ------------------------------------------------------------------ Kurucu süreç

/// `rustkicket.exe --guncelleme-uygula <pid> <klasör>` ile açıldıysa kurulumu yapar ve çıkış kodunu döndürür.
/// Normal açılışta None (uygulama her zamanki gibi başlar).
pub fn uygulama_kipi() -> Option<i32> {
    let a: Vec<std::ffi::OsString> = std::env::args_os().collect();
    if a.get(1).and_then(|s| s.to_str()) != Some(UYGULA_BAYRAGI) {
        return None;
    }
    let (Some(pid), Some(hedef)) = (a.get(2).and_then(|p| p.to_str()?.parse::<u32>().ok()), a.get(3)) else {
        gunluk::hata("kurucu: eksik bağımsız değişken");
        return Some(2);
    };
    Some(match uygula(pid, Path::new(hedef)) {
        Ok(()) => 0,
        Err(e) => {
            gunluk::hata(format!("kurulamadı, eski sürüm korundu: {e}"));
            1
        }
    })
}

fn uygula(pid: u32, hedef: &Path) -> std::io::Result<()> {
    let exe = std::env::current_exe()?;
    let kaynak = exe.parent().ok_or_else(|| std::io::Error::other("kaynak klasör yok"))?;
    if !hedef.join(EXE).is_file() {
        return Err(std::io::Error::other("hedef klasörde rustkicket.exe yok"));
    }
    if std::fs::canonicalize(kaynak)? == std::fs::canonicalize(hedef)? {
        return Err(std::io::Error::other("kaynak ve hedef aynı klasör"));
    }
    gunluk::bilgi(format!("kurucu: {pid} numaralı sürecin kapanması bekleniyor"));
    let sonuc = kapanmayi_bekleyip_degistir(pid, kaynak, hedef);
    if sonuc.is_ok() {
        gunluk::bilgi(format!("kurucu: {} dosyaları yerleştirildi", env!("CARGO_PKG_VERSION")));
    }
    // Başarılıysa yeni, geri alındıysa eski sürüm açılır
    uygulamayi_ac(hedef);
    sonuc
}

fn kapanmayi_bekleyip_degistir(pid: u32, kaynak: &Path, hedef: &Path) -> std::io::Result<()> {
    if !sureci_bekle(pid, KAPANMA_SURESI) {
        return Err(std::io::Error::other("eski sürüm kapanmadı"));
    }
    let _kilit = kilitle(Duration::from_secs(15))?;
    dosyalari_degistir(kaynak, hedef)
}

/// Süreç bittiyse (ya da zaten yoksa) true, süre dolduysa false
#[cfg(windows)]
fn sureci_bekle(pid: u32, sure: Duration) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
    use windows_sys::Win32::System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE};
    // SAFETY: tutamaç yalnızca bu blokta kullanılır ve kapatılır; süreç yoksa OpenProcess boş döner
    unsafe {
        let h = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if h.is_null() {
            return true;
        }
        let r = WaitForSingleObject(h, sure.as_millis().min(u128::from(u32::MAX - 1)) as u32);
        CloseHandle(h);
        r == WAIT_OBJECT_0
    }
}

#[cfg(not(windows))]
fn sureci_bekle(_pid: u32, _sure: Duration) -> bool {
    std::thread::sleep(Duration::from_secs(2));
    true
}

/// Kurulu klasörde güncellemenin yönettiği dosyalar: kökteki exe/dll/metin dosyaları ile `lib\` ve `lisanslar\`.
/// Başka her şey (kaldırıcı, eski giriş penceresi verisi, kullanıcının koyduğu dosyalar) dokunulmadan kalır.
fn yonetilen_dosyalar(klasor: &Path) -> std::io::Result<Vec<PathBuf>> {
    fn gez(kok: &Path, alt: &Path, sonuc: &mut Vec<PathBuf>) -> std::io::Result<()> {
        for g in std::fs::read_dir(kok.join(alt))? {
            let g = g?;
            let goreli = alt.join(g.file_name());
            if g.file_type()?.is_dir() {
                gez(kok, &goreli, sonuc)?;
            } else if !artik_mi(&goreli) {
                sonuc.push(goreli);
            }
        }
        Ok(())
    }
    let mut v = Vec::new();
    for g in std::fs::read_dir(klasor)? {
        let g = g?;
        let ad = PathBuf::from(g.file_name());
        let tur = g.file_type()?;
        if tur.is_dir() {
            if ad == Path::new("lib") || ad == Path::new("lisanslar") {
                gez(klasor, &ad, &mut v)?;
            }
        } else {
            let k = ad.to_string_lossy().to_ascii_lowercase();
            if [".exe", ".dll", ".txt"].iter().any(|e| k.ends_with(e)) {
                v.push(ad);
            }
        }
    }
    Ok(v)
}

const ESKI: &str = ".eski";
const YENI: &str = ".yeni";

fn ekli(yol: &Path, ek: &str) -> PathBuf {
    let mut ad = yol.as_os_str().to_owned();
    ad.push(ek);
    PathBuf::from(ad)
}

/// Güncellemeden kalan geçici dosya mı
fn artik_mi(yol: &Path) -> bool {
    let ad = yol.to_string_lossy();
    ad.ends_with(ESKI) || ad.ends_with(YENI)
}

/// Dosya kısa süre kilitli olabilir (kapanan süreç, virüs tarayıcı): birkaç kez dene
fn tekrarla(mut is: impl FnMut() -> std::io::Result<()>) -> std::io::Result<()> {
    const DENEME: u32 = if cfg!(test) { 3 } else { 40 };
    for _ in 1..DENEME {
        if is().is_ok() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    is()
}

/// Yeni paketi hedefe uygula. Hata olursa hedef ilk hâline döner.
fn dosyalari_degistir(kaynak: &Path, hedef: &Path) -> std::io::Result<()> {
    let mut yeni = yonetilen_dosyalar(kaynak)?;
    // Uygulamanın kendisi en sonda: yarıda elektrik kesilirse eski exe açılabilir kalır ve güncelleme yeniden denenir
    yeni.sort_by_key(|p| p == Path::new(EXE));
    let sonuc = hazirla(kaynak, hedef, &yeni).and_then(|()| yer_degistir(hedef, &yeni));
    if sonuc.is_err() {
        for g in &yeni {
            let _ = std::fs::remove_file(ekli(&hedef.join(g), YENI));
        }
    }
    sonuc
}

/// 1. adım: yeni dosyaları `.yeni` adıyla hedefe yaz ve diske işle. Kurulu dosyalara dokunmaz.
fn hazirla(kaynak: &Path, hedef: &Path, yeni: &[PathBuf]) -> std::io::Result<()> {
    for g in yeni {
        let h = ekli(&hedef.join(g), YENI);
        if let Some(ust) = h.parent() {
            std::fs::create_dir_all(ust)?;
        }
        tekrarla(|| {
            std::fs::copy(kaynak.join(g), &h)?;
            std::fs::OpenOptions::new().write(true).open(&h)?.sync_all()
        })?;
    }
    Ok(())
}

/// 2. adım: yalnızca ad değiştirme. Her değişen/kalkan dosyanın eskisi `.eski` olur; hata olursa hepsi geri alınır.
fn yer_degistir(hedef: &Path, yeni: &[PathBuf]) -> std::io::Result<()> {
    let yeni_kume: std::collections::HashSet<String> = yeni.iter().map(|p| p.to_string_lossy().to_lowercase()).collect();
    // Yeni pakette olmayan eski kitaplıklar (ör. sürümü değişen bir DLL) kaldırılır
    let fazla: Vec<PathBuf> = yonetilen_dosyalar(hedef)?.into_iter().filter(|p| !yeni_kume.contains(&p.to_string_lossy().to_lowercase())).collect();
    // (hedefteki yol, eskisinin yedeği)
    let mut yapilan: Vec<(PathBuf, Option<PathBuf>)> = Vec::new();
    let kenara_al = |h: &Path| -> std::io::Result<Option<PathBuf>> {
        if !h.exists() {
            return Ok(None);
        }
        let y = ekli(h, ESKI);
        let _ = std::fs::remove_file(&y);
        tekrarla(|| std::fs::rename(h, &y))?;
        Ok(Some(y))
    };
    let mut adim = || -> std::io::Result<()> {
        for g in fazla.iter().chain(yeni) {
            let h = hedef.join(g);
            let yedek = kenara_al(&h)?;
            yapilan.push((h.clone(), yedek));
            if yeni_kume.contains(&g.to_string_lossy().to_lowercase()) {
                tekrarla(|| std::fs::rename(ekli(&h, YENI), &h))?;
            }
        }
        Ok(())
    };
    let sonuc = adim();
    match &sonuc {
        Ok(()) => {
            for y in yapilan.iter().filter_map(|(_, y)| y.as_ref()) {
                let _ = std::fs::remove_file(y);
            }
        }
        Err(e) => {
            gunluk::hata(format!("dosya değiştirilemedi ({e}), geri alınıyor"));
            for (h, y) in yapilan.iter().rev() {
                let geri = match y {
                    // Üzerine yazan ad değiştirme: dosya hiçbir an eksik kalmaz
                    Some(y) => tekrarla(|| std::fs::rename(y, h)),
                    None => std::fs::remove_file(h).or_else(|e| if e.kind() == std::io::ErrorKind::NotFound { Ok(()) } else { Err(e) }),
                };
                if let Err(e) = geri {
                    gunluk::hata(format!("geri alınamadı: {} ({e})", h.display()));
                }
            }
        }
    }
    sonuc
}

/// Açılışta (arka planda): önceki güncellemenin indirme klasörünü ve silinemeyen geçici dosyaları temizle
pub fn artiklari_temizle() {
    let _ = std::thread::Builder::new().name("guncelleme-temizlik".into()).spawn(|| {
        // Kurucu süreç kapanırken klasör birkaç saniye kilitli kalabilir
        std::thread::sleep(Duration::from_secs(10));
        // Şu an güncelleme indiriliyor ya da kuruluyorsa dokunma: kendi artığını kendisi temizler
        let Ok(_kilit) = kilitle(Duration::ZERO) else { return };
        let k = calisma_klasoru();
        if k.exists() {
            if let Err(e) = std::fs::remove_dir_all(&k) {
                tracing::debug!("güncelleme klasörü silinemedi (sonraki açılışta denenecek): {e}");
            }
        }
        // Yalnızca paketten kurulmuş klasör
        let Kurulum::Hazir(kurulu) = kurulum_turu() else { return };
        fn gez(k: &Path, derinlik: u8) {
            let Ok(ic) = std::fs::read_dir(k) else { return };
            for g in ic.flatten() {
                let p = g.path();
                if p.is_dir() {
                    let ad = g.file_name();
                    if derinlik == 0 && ad != "lib" && ad != "lisanslar" {
                        continue;
                    }
                    gez(&p, derinlik + 1);
                } else if artik_mi(&p) {
                    let _ = std::fs::remove_file(&p);
                }
            }
        }
        gez(&kurulu, 0);
    });
}

#[cfg(test)]
mod testler {
    use super::*;

    fn gecici(ad: &str) -> PathBuf {
        let k = std::env::temp_dir().join(format!("rustkicket-guncelleme-{}-{ad}", std::process::id()));
        let _ = std::fs::remove_dir_all(&k);
        std::fs::create_dir_all(&k).unwrap();
        k
    }

    fn yaz(k: &Path, yol: &str, icerik: &str) {
        let p = k.join(yol);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, icerik).unwrap();
    }

    #[test]
    fn dosyalar_degisir_kullanici_verisi_kalir() {
        let (kaynak, hedef) = (gecici("kaynak"), gecici("hedef"));
        yaz(&kaynak, "rustkicket.exe", "yeni");
        yaz(&kaynak, "yeni-1.dll", "yeni");
        yaz(&kaynak, "lib/gstreamer-1.0/gstapp.dll", "yeni");
        yaz(&kaynak, "lib/rustkicket-giris.exe", "yeni");
        yaz(&hedef, "rustkicket.exe", "eski");
        // 0.1.0 düzeni: giriş yardımcısı kökteydi → kaldırılır
        yaz(&hedef, "rustkicket-giris.exe", "eski");
        yaz(&hedef, "eski-1.dll", "eski");
        yaz(&hedef, "lib/gstreamer-1.0/gsteski.dll", "eski");
        yaz(&hedef, "rustkicket-giris.exe.WebView2/EBWebView/cerez", "kullanici");
        yaz(&hedef, "notlarim.md", "kullanici");
        dosyalari_degistir(&kaynak, &hedef).unwrap();
        assert_eq!(std::fs::read_to_string(hedef.join("rustkicket.exe")).unwrap(), "yeni");
        assert_eq!(std::fs::read_to_string(hedef.join("lib/gstreamer-1.0/gstapp.dll")).unwrap(), "yeni");
        assert!(hedef.join("yeni-1.dll").exists());
        assert!(!hedef.join("eski-1.dll").exists() && !hedef.join("eski-1.dll.eski").exists());
        assert!(!hedef.join("lib/gstreamer-1.0/gsteski.dll").exists());
        assert!(!hedef.join("rustkicket.exe.eski").exists());
        assert!(!hedef.join("rustkicket-giris.exe").exists() && !hedef.join("rustkicket-giris.exe.eski").exists());
        assert_eq!(std::fs::read_to_string(hedef.join("lib/rustkicket-giris.exe")).unwrap(), "yeni");
        assert_eq!(std::fs::read_to_string(hedef.join("rustkicket-giris.exe.WebView2/EBWebView/cerez")).unwrap(), "kullanici");
        assert_eq!(std::fs::read_to_string(hedef.join("notlarim.md")).unwrap(), "kullanici");
        let _ = std::fs::remove_dir_all(&kaynak);
        let _ = std::fs::remove_dir_all(&hedef);
    }

    #[test]
    fn hata_olursa_geri_alinir() {
        let (kaynak, hedef) = (gecici("kaynak-geri"), gecici("hedef-geri"));
        yaz(&kaynak, "a.dll", "yeni");
        yaz(&kaynak, "rustkicket.exe", "yeni");
        yaz(&hedef, "a.dll", "eski");
        yaz(&hedef, "rustkicket.exe", "eski");
        // Hedefte "lib" bir DOSYA: kaynaktaki lib\x.dll için klasör açılamaz → a.dll değiştirildikten sonra hata, geri alma
        yaz(&kaynak, "lib/x.dll", "yeni");
        yaz(&hedef, "lib", "engel");
        assert!(dosyalari_degistir(&kaynak, &hedef).is_err());
        assert_eq!(std::fs::read_to_string(hedef.join("lib")).unwrap(), "engel");
        assert_eq!(std::fs::read_to_string(hedef.join("a.dll")).unwrap(), "eski");
        assert_eq!(std::fs::read_to_string(hedef.join("rustkicket.exe")).unwrap(), "eski");
        assert!(!hedef.join("a.dll.eski").exists());
        let _ = std::fs::remove_dir_all(&kaynak);
        let _ = std::fs::remove_dir_all(&hedef);
    }

    #[test]
    fn ayni_anda_tek_guncelleme() {
        let k = gecici("kilit");
        let yol = k.join("alt").join("guncelleme.kilit");
        let ilk = dosyayi_kilitle(&yol, Duration::ZERO).unwrap();
        assert!(dosyayi_kilitle(&yol, Duration::ZERO).is_err());
        drop(ilk);
        assert!(dosyayi_kilitle(&yol, Duration::from_secs(1)).is_ok());
        let _ = std::fs::remove_dir_all(&k);
    }

    /// Yer değiştirme sırasında bir dosya kilitliyse (başka program açık tutuyor) önceki adımlar geri alınır
    #[cfg(windows)]
    #[test]
    fn kilitli_dosyada_geri_alinir() {
        use std::os::windows::fs::OpenOptionsExt;
        let (kaynak, hedef) = (gecici("kaynak-kilit"), gecici("hedef-kilit"));
        for d in ["a.dll", "lib/b.dll", "rustkicket.exe"] {
            yaz(&kaynak, d, "yeni");
            yaz(&hedef, d, "eski");
        }
        yaz(&kaynak, "ek.dll", "yeni");
        yaz(&hedef, "fazla.dll", "eski");
        let kilit = std::fs::OpenOptions::new().read(true).share_mode(0).open(hedef.join("rustkicket.exe")).unwrap();
        assert!(dosyalari_degistir(&kaynak, &hedef).is_err());
        drop(kilit);
        for d in ["a.dll", "lib/b.dll", "rustkicket.exe", "fazla.dll"] {
            assert_eq!(std::fs::read_to_string(hedef.join(d)).unwrap(), "eski", "{d}");
        }
        assert!(!hedef.join("ek.dll").exists());
        let mut kalan = Vec::new();
        for k in [hedef.clone(), hedef.join("lib")] {
            kalan.extend(std::fs::read_dir(k).unwrap().flatten().map(|g| g.path()).filter(|p| artik_mi(p)));
        }
        assert!(kalan.is_empty(), "{kalan:?}");
        // Kilit kalkınca aynı güncelleme kurulur
        dosyalari_degistir(&kaynak, &hedef).unwrap();
        assert_eq!(std::fs::read_to_string(hedef.join("rustkicket.exe")).unwrap(), "yeni");
        assert!(!hedef.join("fazla.dll").exists());
        let _ = std::fs::remove_dir_all(&kaynak);
        let _ = std::fs::remove_dir_all(&hedef);
    }
}
