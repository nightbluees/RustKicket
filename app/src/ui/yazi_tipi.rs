//! Gömülü yazı tipinde olmayan harfler (Japonca, Korece, emoji…) için Windows'un yazı tipleri.
//!
//! egui eksik harfin yazı tipini, harf İLK çizilirken arayüz iş parçacığında arar. Dosya diskten ilk kez okunuyorsa bu 40–50 ms
//! (açılışta, yazı tipleri daha sayılırken yüzlerce ms) sürüyor, görüntü ve sohbet o sırada duruyordu. Artık metin arayüze
//! gönderilmeden önce ağ iş parçacığında `hazirla` ile aranır; arayüz hazır sonucu alır.

use eframe::egui::epaint::text::{FallbackRequest, FontInsert, FontPriority, FontProvider, InsertFontFamily};
use eframe::egui::{Context, FontData, FontFamily};
use egui_system_font_provider::SystemFontProvider;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

static SAGLAYICI: OnceLock<Saglayici> = OnceLock::new();

struct Saglayici {
    sistem: SystemFontProvider,
    bulunan: Mutex<Bulunan>,
}

#[derive(Default)]
struct Bulunan {
    /// Harf → `yazilar`daki sırası (None: hiçbir yazı tipinde yok)
    harfler: HashMap<char, Option<usize>>,
    yazilar: Vec<(String, FontData)>,
}

/// Bu kod noktasının altındaki harfler (Latin) gömülü yazı tipinde var
const ILK_ARANAN: char = '\u{0250}';

/// Sağlayıcıyı egui'ye tanıt (eframe'in kendi sağlayıcısının yerine; bkz. `system_font_fallback: false`)
pub fn kur(ctx: &Context) {
    // Yazı tipleri burada, kendi iş parçacığında sayılmaya başlar
    SAGLAYICI.get_or_init(|| Saglayici { sistem: SystemFontProvider::new(), bulunan: Default::default() });
    ctx.add_font_provider(Arc::new(Kopru));
}

/// Metindeki harflerin yazı tiplerini ara. Arayüz iş parçacığında ÇAĞRILMAZ: ilk aramada dosya okur, bekleyebilir.
pub fn hazirla(metin: &str) {
    let Some(s) = SAGLAYICI.get() else { return };
    for c in metin.chars().filter(|c| *c >= ILK_ARANAN) {
        if !s.kilit().harfler.contains_key(&c) {
            s.ara(c);
        }
    }
}

impl Saglayici {
    fn kilit(&self) -> MutexGuard<'_, Bulunan> {
        self.bulunan.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Arama sürerken `bulunan` kilitli DEĞİLDİR: arayüz o sırada hazır harfleri beklemeden alır
    fn ara(&self, c: char) {
        let sonuc = self.sistem.font_for(&FallbackRequest { cluster: c.encode_utf8(&mut [0; 4]), family: &FontFamily::Proportional });
        let mut b = self.kilit();
        let sira = sonuc.map(|y| {
            b.yazilar.iter().position(|(ad, _)| *ad == y.name).unwrap_or_else(|| {
                b.yazilar.push((y.name, y.data));
                b.yazilar.len() - 1
            })
        });
        b.harfler.insert(c, sira);
    }
}

struct Kopru;

impl FontProvider for Kopru {
    fn font_for(&self, istek: &FallbackRequest<'_>) -> Option<FontInsert> {
        let s = SAGLAYICI.get()?;
        if *istek.family == FontFamily::Monospace {
            return s.sistem.font_for(istek);
        }
        let c = istek.cluster.chars().next()?;
        if !s.kilit().harfler.contains_key(&c) {
            s.ara(c);
        }
        let b = s.kilit();
        let (ad, veri) = b.yazilar.get((*b.harfler.get(&c)?)?)?;
        Some(FontInsert {
            name: ad.clone(),
            data: veri.clone(),
            families: vec![InsertFontFamily { family: istek.family.clone(), priority: FontPriority::Lowest }],
        })
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn hazirlanan_harf_ayni_yazi_tipini_verir() {
        kur(&Context::default());
        hazirla("abc 日本 한 😂 日");
        let s = SAGLAYICI.get().unwrap();
        assert!(!s.kilit().harfler.contains_key(&'a'), "gömülü harf aranmaz");
        assert_eq!(s.kilit().harfler.len(), 4);
        for aile in [FontFamily::Proportional, FontFamily::Name("yari".into())] {
            for m in ["日", "한", "😂"] {
                let istek = FallbackRequest { cluster: m, family: &aile };
                let (bizim, sistem) = (Kopru.font_for(&istek), s.sistem.font_for(&istek));
                assert_eq!(bizim.as_ref().map(|y| &y.name), sistem.as_ref().map(|y| &y.name), "{m}");
                if let Some(y) = bizim {
                    assert_eq!(y.families[0].family, aile);
                }
            }
        }
    }
}
