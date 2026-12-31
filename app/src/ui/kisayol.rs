//! Oynatıcının klavye kısayolları: hangi tuş ne yapar ve ne zaman sayılır. Ana pencere, mini oynatıcı ve Ayarlar → Klavye
//! kısayolları aynı listeyi kullanır; yazılan tuş ile çalışan tuş ayrışamaz.
//!
//! Tuş ancak şu durumda kısayoldur:
//! - Metin kutusunda yazılmıyor (sohbet, arama, ayarlardaki alanlar).
//! - Ctrl, Alt, Shift basılı değil (Alt+Boşluk Windows'un pencere menüsüdür).
//! - Yeni basıldı: basılı tutulan tuşun yinelemeleri sayılmaz (tam ekran açılıp kapanmasın, yayın durup başlamasın).
//! - Boşluk için: klavye odağı bir düğmede değil. Öyleyse Boşluk o düğmeye basar (egui), oynatmaya ayrıca dokunmaz.

use eframe::egui::{self, Key};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kisayol {
    OynatDuraklat,
    Ses,
    TamEkran,
    Tiyatro,
    YayiniYenile,
}

impl Kisayol {
    pub const TUMU: [Kisayol; 5] = [Kisayol::OynatDuraklat, Kisayol::Ses, Kisayol::TamEkran, Kisayol::Tiyatro, Kisayol::YayiniYenile];

    pub fn tus(self) -> Key {
        match self {
            Kisayol::OynatDuraklat => Key::Space,
            Kisayol::Ses => Key::M,
            Kisayol::TamEkran => Key::F,
            Kisayol::Tiyatro => Key::T,
            Kisayol::YayiniYenile => Key::F5,
        }
    }
}

/// Tuşa bu karede yeni ve tek başına basıldı mı
pub fn yeni_basildi(ctx: &egui::Context, tus: Key) -> bool {
    ctx.input(|i| {
        i.events
            .iter()
            .any(|e| matches!(e, egui::Event::Key { key, pressed: true, repeat: false, modifiers, .. } if *key == tus && !modifiers.any()))
    })
}

/// Bu karede basılan oynatıcı kısayolu. Arayüz çizilmeden önce çağrılır.
pub fn basilan(ctx: &egui::Context) -> Option<Kisayol> {
    let k = Kisayol::TUMU.into_iter().find(|k| yeni_basildi(ctx, k.tus()))?;
    let odakta = ctx.memory(|m| m.focused().is_some());
    let mesgul = ctx.text_edit_focused() || (k == Kisayol::OynatDuraklat && odakta);
    (!mesgul).then_some(k)
}

/// Ctrl+Alt+Q uygulamayı kapatmasın (Türkçe Q klavyede "@"): egui'nin hazır çıkış kısayolu Ctrl+Q'dur ve fazladan basılan Alt'ı
/// yok sayar. Olay egui'ye verilmeden atılır; yalın Ctrl+Q çalışmayı sürdürür.
pub fn yanlis_cikisi_ayikla(olaylar: &mut Vec<egui::Event>) {
    olaylar.retain(|e| !matches!(e, egui::Event::Key { key: Key::Q, pressed: true, modifiers, .. } if modifiers.ctrl && modifiers.alt));
}

#[cfg(test)]
mod testler {
    use super::*;
    use crate::ui::cift_tik::testler::Deneme;
    use egui::{vec2, Event, Modifiers};

    fn olay(key: Key, repeat: bool, modifiers: Modifiers) -> Event {
        Event::Key { key, physical_key: None, pressed: true, repeat, modifiers }
    }

    /// Bir metin kutusu ve bir düğmesi olan pencere; `odak`: hangisi klavye odağında
    #[derive(Default)]
    struct Sayfa {
        odak: Option<&'static str>,
        yazi: String,
        dugme: u32,
        basilanlar: Vec<Kisayol>,
    }

    impl Sayfa {
        fn ciz(&mut self, ui: &mut egui::Ui) {
            self.basilanlar.extend(basilan(ui.ctx()));
            let y = ui.text_edit_singleline(&mut self.yazi);
            let d = ui.button("düğme");
            self.dugme += u32::from(d.clicked());
            match self.odak.take() {
                Some("yazi") => y.request_focus(),
                Some("dugme") => d.request_focus(),
                _ => {}
            }
        }
    }

    fn sayfa(odak: Option<&'static str>) -> (Deneme, Sayfa) {
        let (mut d, mut s) = (Deneme::yeni(vec2(400.0, 300.0)), Sayfa { odak, ..Default::default() });
        for _ in 0..3 {
            d.kare(0.016, Vec::new(), &mut |ui| s.ciz(ui));
        }
        (d, s)
    }

    #[test]
    fn her_tus_bir_kez_calisir() {
        let (mut d, mut s) = sayfa(None);
        for k in Kisayol::TUMU {
            d.tus(k.tus(), &mut |ui| s.ciz(ui));
        }
        assert_eq!(s.basilanlar, Kisayol::TUMU);
    }

    #[test]
    fn ctrl_alt_q_kapatmaz() {
        let kapanir = |modifiers: Modifiers, ayikla: bool| {
            let mut events = vec![olay(Key::Q, false, modifiers)];
            if ayikla {
                yanlis_cikisi_ayikla(&mut events);
            }
            let mut cikti = egui::Context::default().run_ui(egui::RawInput { events, ..Default::default() }, |_| {});
            cikti.textures_delta.clear();
            cikti.viewport_output.values().any(|v| v.commands.contains(&egui::ViewportCommand::Close))
        };
        let ctrl = Modifiers { ctrl: true, command: true, ..Default::default() };
        let ctrl_alt = Modifiers { alt: true, ..ctrl };
        assert!(kapanir(ctrl_alt, false), "egui artık Alt'ı ayırıyor: ayıklama kaldırılabilir");
        assert!(!kapanir(ctrl_alt, true));
        assert!(kapanir(ctrl, true));
    }

    #[test]
    fn tuslar_cakismaz() {
        for (i, a) in Kisayol::TUMU.iter().enumerate() {
            assert!(Kisayol::TUMU[i + 1..].iter().all(|b| a.tus() != b.tus()) && ![Key::F11, Key::Escape].contains(&a.tus()), "{a:?}");
        }
    }

    #[test]
    fn basili_tutma_ve_ctrl_alt_sayilmaz() {
        let (mut d, mut s) = sayfa(None);
        for k in Kisayol::TUMU {
            d.kare(0.03, vec![olay(k.tus(), false, Modifiers::NONE)], &mut |ui| s.ciz(ui));
            // egui yinelemeyi tuşun hâlâ basılı olmasından anlar
            for _ in 0..5 {
                d.kare(0.03, vec![olay(k.tus(), true, Modifiers::NONE)], &mut |ui| s.ciz(ui));
            }
        }
        assert_eq!(s.basilanlar, Kisayol::TUMU);
        let (mut d, mut s) = sayfa(None);
        for m in [Modifiers::CTRL, Modifiers::ALT, Modifiers::SHIFT] {
            for k in Kisayol::TUMU {
                d.kare(0.03, vec![olay(k.tus(), false, m)], &mut |ui| s.ciz(ui));
                d.kare(0.03, vec![Event::Key { key: k.tus(), physical_key: None, pressed: false, repeat: false, modifiers: m }], &mut |ui| s.ciz(ui));
            }
        }
        assert_eq!(s.basilanlar, []);
    }

    #[test]
    fn yazi_yazarken_calismaz() {
        let (mut d, mut s) = sayfa(Some("yazi"));
        for (k, harf) in [(Key::F, "f"), (Key::M, "m"), (Key::Space, " "), (Key::T, "t"), (Key::F5, "")] {
            let mut olaylar = vec![olay(k, false, Modifiers::NONE)];
            olaylar.extend((!harf.is_empty()).then(|| Event::Text(harf.into())));
            d.kare(0.03, olaylar, &mut |ui| s.ciz(ui));
        }
        assert_eq!(s.basilanlar, []);
        assert_eq!(s.yazi, "fm t");
    }

    #[test]
    fn odaktaki_dugmede_bosluk_yalniz_dugmeye_basar() {
        let (mut d, mut s) = sayfa(Some("dugme"));
        d.tus(Key::Space, &mut |ui| s.ciz(ui));
        assert_eq!((s.dugme, s.basilanlar.as_slice()), (1, [].as_slice()));
        // Harfler düğmenin işi değildir: kısayol çalışır
        d.tus(Key::M, &mut |ui| s.ciz(ui));
        assert_eq!((s.dugme, s.basilanlar.as_slice()), (1, [Kisayol::Ses].as_slice()));
    }
}
