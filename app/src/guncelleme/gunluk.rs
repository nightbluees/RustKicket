//! Güncelleme günlüğü: `%APPDATA%\RustKicket\gunlukler\updater.log`
//!
//! Her satır UTC zaman damgalıdır ve eşzamanlı yazılır: uygulama kapanırken ve kurucu süreç çalışırken de kaybolmaz
//! (ikisi aynı dosyaya ekler). 512 KB'ı aşınca `updater.onceki.log` olur. Yalnızca yereldir, hiçbir yere gönderilmez.

use std::io::Write;
use std::path::{Path, PathBuf};

const SINIR: u64 = 512 * 1024;

fn yol() -> PathBuf {
    crate::config::veri_klasoru().join("gunlukler").join("updater.log")
}

fn ekle(yol: &Path, duzey: &str, metin: &str) -> std::io::Result<()> {
    if let Some(k) = yol.parent() {
        std::fs::create_dir_all(k)?;
    }
    if std::fs::metadata(yol).is_ok_and(|m| m.len() > SINIR) {
        let _ = std::fs::rename(yol, yol.with_file_name("updater.onceki.log"));
    }
    let zaman = crate::logging::utc_metin(crate::zaman::simdi());
    // Tek yazma: iki süreç aynı anda eklerse satırlar birbirine karışmaz
    let satir = format!("{zaman} {duzey:<5} [{}] v{} {}\n", std::process::id(), env!("CARGO_PKG_VERSION"), metin.replace(['\r', '\n'], " "));
    std::fs::OpenOptions::new().create(true).append(true).open(yol)?.write_all(satir.as_bytes())
}

fn yaz(duzey: &str, metin: &str) {
    // Testler kullanıcının günlüğüne yazmasın
    if !cfg!(test) {
        let _ = ekle(&yol(), duzey, metin);
    }
}

pub fn bilgi(metin: impl AsRef<str>) {
    tracing::info!("güncelleme: {}", metin.as_ref());
    yaz("INFO", metin.as_ref());
}

pub fn hata(metin: impl AsRef<str>) {
    tracing::warn!("güncelleme: {}", metin.as_ref());
    yaz("ERROR", metin.as_ref());
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn zaman_damgali_satir_ve_dondurme() {
        let k = std::env::temp_dir().join(format!("rustkicket-updater-log-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&k);
        let y = k.join("updater.log");
        ekle(&y, "INFO", "bir\niki").unwrap();
        let m = std::fs::read_to_string(&y).unwrap();
        assert_eq!(m.lines().count(), 1);
        assert!(crate::zaman::iso_unix(m.split(' ').next().unwrap()).is_some(), "{m}");
        assert!(m.contains("INFO") && m.trim_end().ends_with("bir iki"));
        std::fs::write(&y, vec![b'x'; SINIR as usize + 1]).unwrap();
        ekle(&y, "ERROR", "yeni").unwrap();
        assert!(k.join("updater.onceki.log").exists());
        assert!(std::fs::metadata(&y).unwrap().len() < 200);
        let _ = std::fs::remove_dir_all(&k);
    }
}
