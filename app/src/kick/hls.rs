//! HLS master playlist ayrıştırma (kalite seçenekleri).

#[derive(Debug, Clone, PartialEq)]
pub struct Varyant {
    /// Kick'in verdiği ad (ör. "720p60", "chunked" = kaynak kalite)
    pub ad: String,
    pub cozunurluk: Option<(u32, u32)>,
    pub bant: u64,
}

impl Varyant {
    /// Yalnızca ses varyantı (Kick/IVS: VIDEO="audio_only", çözünürlük yok)
    pub fn yalniz_ses(&self) -> bool {
        self.cozunurluk.is_none() && self.ad.to_ascii_lowercase().contains("audio")
    }

    /// Kullanıcıya gösterilecek ad
    pub fn gorunen_ad(&self) -> String {
        if self.ad == "chunked" {
            match self.cozunurluk {
                Some((_, h)) => format!("{} ({h}p)", crate::localization::m(crate::localization::M::Kaynak)),
                None => crate::localization::m(crate::localization::M::Kaynak).into(),
            }
        } else {
            self.ad.clone()
        }
    }
}

fn oznitelik(satir: &str, anahtar: &str) -> Option<String> {
    let mut i = 0;
    while let Some(bul) = satir[i..].find(&format!("{anahtar}=")) {
        let k = i + bul;
        let onceki = if k == 0 { b':' } else { satir.as_bytes()[k - 1] };
        if onceki == b':' || onceki == b',' {
            let kalan = &satir[k + anahtar.len() + 1..];
            return if let Some(t) = kalan.strip_prefix('"') { t.split('"').next().map(String::from) } else { kalan.split(',').next().map(String::from) };
        }
        i = k + anahtar.len();
    }
    None
}

pub fn ayristir(metin: &str) -> Vec<Varyant> {
    let mut sonuc = Vec::new();
    let mut satirlar = metin.lines();
    while let Some(s) = satirlar.next() {
        let Some(attr) = s.strip_prefix("#EXT-X-STREAM-INF:") else { continue };
        // Adres satırı atlanır (kalite bit hızıyla seçilir); adresi olmayan varyant sayılmaz
        if !satirlar.any(|u| !u.trim().is_empty() && !u.starts_with('#')) {
            break;
        }
        let coz = oznitelik(attr, "RESOLUTION").and_then(|r| {
            let (w, h) = r.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?))
        });
        let ad = oznitelik(attr, "VIDEO").or_else(|| oznitelik(attr, "NAME")).or_else(|| coz.map(|(_, h)| format!("{h}p"))).unwrap_or_else(|| "?".into());
        sonuc.push(Varyant { ad, cozunurluk: coz, bant: oznitelik(attr, "BANDWIDTH").and_then(|b| b.parse().ok()).unwrap_or(0) });
    }
    sonuc.sort_by_key(|v| std::cmp::Reverse(v.bant));
    sonuc
}

#[cfg(test)]
mod testler {
    use super::*;
    #[test]
    fn kick_master_listesi() {
        let m = "#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=900000,RESOLUTION=640x360,VIDEO=\"360p30\"\n360p30/index.m3u8\n\
#EXT-X-STREAM-INF:BANDWIDTH=7000000,AVERAGE-BANDWIDTH=6000000,RESOLUTION=1920x1080,FRAME-RATE=60.000,VIDEO=\"chunked\"\nhttps://cdn.test/chunked/index.m3u8\n";
        let v = ayristir(m);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].gorunen_ad(), "Kaynak (1080p)");
        assert_eq!(v[0].bant, 7_000_000);
        assert_eq!(v[1].gorunen_ad(), "360p30");
        // Adresi olmayan (yarım inmiş) varyant listeye girmez
        assert!(ayristir("#EXTM3U\n#EXT-X-STREAM-INF:BANDWIDTH=900000,VIDEO=\"360p30\"\n\n#EXT-X-ENDLIST\n").is_empty());
    }
}
