//! Video karelerinin belleği. 1080p kare ~8 MB'tır ve saniyede 60 kez gelir: her kare için yeni bellek istemek Windows'un her
//! seferinde binlerce bellek sayfasını sıfırlayıp eşlemesi demekti. Arayüz kareyi ekran kartına yükleyip bıraktıktan sonra aynı
//! bellek bir sonraki kare için kullanılır.

use eframe::egui::{Color32, ColorImage};
use std::sync::Arc;

/// Biri doldurulurken öteki arayüzde. Arayüz gecikirse üçüncüsü geçici ayrılır, havuzda tutulmaz (1080p kare ~8 MB)
const EN_COK: usize = 2;

#[derive(Default)]
pub struct KareHavuzu(Vec<Arc<ColorImage>>);

impl KareHavuzu {
    /// `veri`: satır başına `adim` baytlık RGBA kare (satır sonunda dolgu olabilir). `birak`: boşta bellek yoksa çağrılır;
    /// henüz gösterilmemiş eski kareyi bırakır. Veri kareden kısaysa None.
    pub fn doldur(&mut self, [w, h]: [usize; 2], adim: usize, veri: &[u8], birak: impl FnOnce()) -> Option<Arc<ColorImage>> {
        let satir = w * 4;
        if satir == 0 || h == 0 || adim < satir || veri.len() < adim * (h - 1) + satir {
            return None;
        }
        // Boyut değiştiyse (pencere, kalite) eski boyuttaki bellek tutulmaz
        self.0.retain(|k| k.resolution() == [w, h]);
        let mut kare = match self.bosta().or_else(|| {
            birak();
            self.bosta()
        }) {
            Some(i) => self.0.swap_remove(i),
            None => Arc::new(ColorImage::filled([w, h], Color32::BLACK)),
        };
        let hedef = Arc::get_mut(&mut kare)?.as_raw_mut();
        if adim == satir {
            hedef.copy_from_slice(&veri[..satir * h]);
        } else {
            for (h, v) in hedef.chunks_exact_mut(satir).zip(veri.chunks(adim)) {
                h.copy_from_slice(&v[..satir]);
            }
        }
        if self.0.len() < EN_COK {
            self.0.push(kare.clone());
        }
        Some(kare)
    }

    /// Kare gösterilmiyorken (pencere küçültülmüş) bellek boşuna tutulmasın
    pub fn bosalt(&mut self) {
        self.0 = Vec::new();
    }

    fn bosta(&mut self) -> Option<usize> {
        self.0.iter_mut().position(|k| Arc::get_mut(k).is_some())
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn bellek_yeniden_kullanilir_ve_kare_dogru_kopyalanir() {
        let mut h = KareHavuzu::default();
        let bir = h.doldur([2, 2], 8, &(0..16).collect::<Vec<u8>>(), || ()).unwrap();
        assert_eq!(bir.as_raw(), (0..16).collect::<Vec<u8>>());
        let adres = bir.as_raw().as_ptr();
        // Arayüz hâlâ tutuyor: üstüne yazılmaz
        let iki = h.doldur([2, 2], 8, &[7; 16], || ()).unwrap();
        assert_ne!(iki.as_raw().as_ptr(), adres);
        assert_eq!(bir.as_raw()[5], 5);
        drop(bir);
        // Satır sonu dolgulu kare (son satırda dolgu olmayabilir)
        let mut dolgulu = vec![9u8; 12 + 8];
        dolgulu[8..12].fill(0);
        let uc = h.doldur([2, 2], 12, &dolgulu, || ()).unwrap();
        assert_eq!((uc.as_raw().as_ptr(), uc.as_raw()), (adres, &[9u8; 16][..]));
    }

    #[test]
    fn gosterilmeyen_kare_geri_alinir_ve_havuz_buyumez() {
        let mut h = KareHavuzu::default();
        let mut yuva = None;
        for i in 0..20u8 {
            let k = h.doldur([1, 1], 4, &[i; 4], || yuva = None).unwrap();
            yuva = Some(k);
            assert!(h.0.len() <= 2, "{}", h.0.len());
        }
        let tutulan: Vec<_> = (0..6).map(|_| h.doldur([1, 1], 4, &[1; 4], || ()).unwrap()).collect();
        assert!(h.0.len() <= EN_COK);
        drop(tutulan);
        assert!(h.doldur([2, 2], 8, &[0; 15], || ()).is_none(), "eksik veri");
        h.doldur([2, 2], 8, &[0; 16], || ()).unwrap();
        assert_eq!(h.0.len(), 1, "eski boyut bırakılır");
        h.bosalt();
        assert!(h.0.is_empty());
    }
}
