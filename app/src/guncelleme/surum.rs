//! Sürüm karşılaştırma (SemVer, `semver` paketi) ve paket dosyası adlandırması.
//!
//! Standart: etiket `vX.Y.Z[-ön.sürüm]`, paket `RustKicket-X.Y.Z-<platform>.zip` (`tools/build.ps1` ile aynı).
//! Yeni bir platform paketi yayımlanırsa adı `platform_adi`'na eklenir.

pub use semver::Version as Surum;

/// "v1.2.3", "1.2.3-rc.1" … Geçersizse None.
pub fn ayristir(metin: &str) -> Option<Surum> {
    let s = metin.trim();
    Surum::parse(s.strip_prefix(['v', 'V']).unwrap_or(s)).ok()
}

/// Çalışan uygulamanın sürümü (Cargo.toml). Cargo geçersiz SemVer'i derlemez; yine de okunamazsa "en yeni" sayılır ki
/// uygulama sonu gelmeyen bir güncellemeye girmesin.
pub fn calisan() -> Surum {
    ayristir(env!("CARGO_PKG_VERSION")).unwrap_or(Surum::new(u64::MAX, 0, 0))
}

/// `aday`, `mevcut`tan yeni mi (SemVer §10: derleme bilgisi sayılmaz)
pub fn yeni_mi(aday: &Surum, mevcut: &Surum) -> bool {
    aday.cmp_precedence(mevcut).is_gt()
}

/// İşletim sistemi + işlemci → paket adındaki platform (`std::env::consts` değerleri). Paketi olmayan platform: None.
fn platform_adi(isletim: &str, islemci: &str) -> Option<&'static str> {
    match (isletim, islemci) {
        ("windows", "x86_64") => Some("windows-x64"),
        ("windows", "aarch64") => Some("windows-arm64"),
        _ => None,
    }
}

/// Bu derlemenin platformuna uygun paketin adı
pub fn paket_adi(s: &Surum) -> Option<String> {
    platform_adi(std::env::consts::OS, std::env::consts::ARCH).map(|p| format!("RustKicket-{s}-{p}.zip"))
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn ayristirma() {
        assert_eq!(ayristir("v1.2.3"), Some(Surum::new(1, 2, 3)));
        assert_eq!(ayristir("1.2.3-beta.2").map(|s| s.to_string()).as_deref(), Some("1.2.3-beta.2"));
        for kotu in ["", "1.2", "1.2.3.4", "01.2.3", "1.2.x", "v", "1.2.3-", "1.2.3-a..b", "son-surum"] {
            assert!(ayristir(kotu).is_none(), "{kotu}");
        }
        assert_eq!(calisan().to_string(), env!("CARGO_PKG_VERSION"));
    }

    #[test]
    fn karsilastirma() {
        let y = |a: &str, b: &str| yeni_mi(&ayristir(a).unwrap(), &ayristir(b).unwrap());
        assert!(y("0.10.0", "0.9.9"));
        assert!(y("1.0.0", "1.0.0-rc.1"));
        assert!(y("1.0.0-beta.11", "1.0.0-beta.2"));
        assert!(!y("0.6.0", "0.6.0"));
        assert!(!y("0.5.9", "0.6.0"));
        assert!(!y("1.0.0+b", "1.0.0+a"));
    }

    #[test]
    fn platforma_uygun_paket() {
        assert_eq!(platform_adi("windows", "x86_64"), Some("windows-x64"));
        assert_eq!(platform_adi("windows", "aarch64"), Some("windows-arm64"));
        assert_eq!(platform_adi("windows", "x86"), None);
        assert_eq!(platform_adi("linux", "x86_64"), None);
    }
}
