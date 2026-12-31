//! Kalite seçimi (kullanıcı seçer; otomatik düşürme yok).

use crate::kick::hls::Varyant;

/// Adın yüksekliği: "720p60" → 720
fn yukseklik(ad: &str) -> Option<u32> {
    ad.split('p').next()?.parse().ok()
}

/// Kaliteyi seç. `ad`: Kick'teki adı (ör. "720p60", "chunked"); boşsa en yüksek (Kaynak). Kayıtlı kalite bu yayında yoksa,
/// ondan büyük olmayan en yakın kalite.
pub fn varyant_sec<'a>(liste: &'a [Varyant], ad: &str) -> Option<&'a Varyant> {
    let en_yuksek = || liste.iter().max_by_key(|v| (v.cozunurluk.map(|(_, h)| h).unwrap_or(0), v.bant));
    if ad.is_empty() {
        return en_yuksek();
    }
    liste
        .iter()
        .find(|v| v.ad == ad)
        .or_else(|| {
            let h = yukseklik(ad)?;
            liste.iter().filter(|v| v.cozunurluk.is_some_and(|(_, vh)| vh <= h)).max_by_key(|v| (v.cozunurluk.map(|(_, h)| h).unwrap_or(0), v.bant))
        })
        .or_else(en_yuksek)
}

/// Eski sürümlerin geri sarma için diske yazdığı klasörü sil (geri sarma kaldırıldı; artık hiçbir şey yazılmaz)
pub fn eski_disk_onbellegini_sil() {
    if let Some(taban) = std::env::var_os("LOCALAPPDATA") {
        let eski = std::path::PathBuf::from(taban).join("RustKicket").join("zaman-kaydirma");
        if eski.exists() {
            let _ = std::fs::remove_dir_all(eski);
        }
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    fn v(ad: &str, w: u32, bant: u64) -> Varyant {
        Varyant { ad: ad.into(), cozunurluk: Some((w, w * 9 / 16)), bant }
    }

    #[test]
    fn kalite_secimi() {
        let l = vec![v("chunked", 1920, 7_000_000), v("720p60", 1280, 3_400_000), v("480p30", 852, 1_400_000), v("360p30", 640, 900_000)];
        assert_eq!(varyant_sec(&l, "").unwrap().ad, "chunked");
        assert_eq!(varyant_sec(&l, "360p30").unwrap().ad, "360p30");
        // Kayıtlı kalite bu yayında yoksa en yakın düşük/eş kalite
        assert_eq!(varyant_sec(&l, "720p30").unwrap().ad, "720p60");
        assert_eq!(varyant_sec(&l, "540p30").unwrap().ad, "480p30");
        assert_eq!(varyant_sec(&l, "160p30").unwrap().ad, "chunked");
    }
}
