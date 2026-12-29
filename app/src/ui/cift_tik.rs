//! Görüntüye çift tıklama: ana oynatıcıda tam ekran, mini oynatıcıda ana pencereye dönüş.
//!
//! egui çift tıklamayı yalnızca zamandan ve konumdan sayar, neye tıklandığına bakmaz. Bu iki yanlışa yol açar:
//! - İlk tıklama bir düğmeyi, menüyü ya da paneli kapatırsa ikincisi altından çıkan görüntüde "çift tıklama" olur.
//! - İlk tıklama gizli kontrolleri ortaya çıkarırsa ikincisi farenin altında beliren düğmeye basar (ör. duraklatır).
//!
//! Bu yüzden iki tıklamanın da görüntüye yapılması aranır; ilkinden sonra, çift tıklama süresi boyunca, tıklanan nokta
//! kontrollerin üstünde de görüntüye aittir. Hiçbir tıklama geciktirilmez.

use eframe::egui::{self, PointerButton, Pos2, Rect, Sense, Vec2};
use std::time::Duration;

#[derive(Clone, Copy, Default)]
struct Durum {
    /// Görüntüye yapılan ilk tıklama: zamanı ve yeri
    ilk: Option<(f64, Pos2)>,
    /// Önceki karede `engelli` miydi: menüyü kapatan tıklama işlenirken menü çoktan kapanmış olabilir
    engelliydi: bool,
}

/// Görüntüye çift tıklandı mı. Görüntünün üstündeki kontroller çizildikten SONRA çağrılır. `engelli`: üstte açık bir menü ya da
/// panel var veya görüntü burada değil; bu sırada yapılan tıklama (menüyü kapatan da) sayılmaz.
pub fn cift_tiklandi(ui: &egui::Ui, goruntu: &egui::Response, engelli: bool) -> bool {
    let ctx = ui.ctx();
    let id = goruntu.id.with("cift_tik");
    let engelli = engelli || egui::Popup::is_any_open(ctx);
    let (sure, uzaklik) = ctx.options(|o| (o.input_options.max_double_click_delay, o.input_options.max_click_dist));
    let (simdi, birakma) = ctx.input(|i| {
        let birakma = |e: &&egui::Event| matches!(e, egui::Event::PointerButton { button: PointerButton::Primary, pressed: false, .. });
        (i.time, i.events.iter().filter(birakma).count())
    });
    let mut d = ctx.data(|d| d.get_temp::<Durum>(id)).unwrap_or_default();
    d.ilk = d.ilk.filter(|(an, _)| simdi - an < sure);
    // Uzun süren bir karede iki tıklama birden gelebilir
    let mut cift = birakma > 1 && !d.engelliydi && goruntu.double_clicked();
    if goruntu.clicked_by(PointerButton::Primary) && !cift && !engelli && !d.engelliydi {
        d.ilk = goruntu.interact_pointer_pos().map(|yer| (simdi, yer));
        // Süre dolunca nokta yeniden kontrollerin olsun
        ctx.request_repaint_after(Duration::from_secs_f64(sure));
    }
    // İlk tıklamanın karesinde eklenir: sonraki basış nereye gideceğini bu karenin yerleşiminden bulur
    if let Some((_, yer)) = d.ilk {
        let alan = Rect::from_center_size(yer, Vec2::splat(2.0 * uzaklik)).intersect(goruntu.rect);
        cift |= ui.interact(alan, id, Sense::CLICK).double_clicked();
    }
    cift &= !engelli;
    if cift {
        d.ilk = None;
    }
    d.engelliydi = engelli;
    ctx.data_mut(|v| v.insert_temp(id, d));
    cift
}

#[cfg(test)]
pub mod testler {
    use super::*;
    use crate::ui::{ikon, tema};
    use egui::{pos2, vec2, Event, Key, Modifiers, RawInput};

    /// Penceresiz egui: gerçek fare ve tuş olaylarıyla bir arayüzü kare kare yürütür
    pub struct Deneme {
        ctx: egui::Context,
        an: f64,
        pub boyut: Vec2,
    }

    impl Deneme {
        pub fn yeni(boyut: Vec2) -> Deneme {
            let ctx = egui::Context::default();
            tema::uygula(&ctx, Default::default());
            Deneme { ctx, an: 10.0, boyut }
        }

        pub fn kare(&mut self, gecen: f64, events: Vec<Event>, ciz: &mut dyn FnMut(&mut egui::Ui)) {
            self.an += gecen;
            let girdi = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.boyut)), time: Some(self.an), events, ..Default::default() };
            self.ctx.run_ui(girdi, |ui| ciz(ui)).textures_delta.clear();
        }

        pub fn fare(&mut self, yer: Pos2, ciz: &mut dyn FnMut(&mut egui::Ui)) {
            self.kare(0.016, vec![Event::PointerMoved(yer)], ciz);
        }

        /// Farenin önceki tıklamadan bu yana hep aynı yerde olduğu tıklama (bas, 40 ms, bırak)
        pub fn tikla(&mut self, yer: Pos2, ciz: &mut dyn FnMut(&mut egui::Ui)) {
            for (gecen, pressed) in [(0.06, true), (0.04, false)] {
                self.kare(gecen, vec![basma(yer, pressed)], ciz);
            }
        }

        pub fn tus(&mut self, key: Key, ciz: &mut dyn FnMut(&mut egui::Ui)) {
            for pressed in [true, false] {
                self.kare(0.03, vec![Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE }], ciz);
            }
        }

        /// Çift tıklama süresini geçir
        pub fn bekle(&mut self, ciz: &mut dyn FnMut(&mut egui::Ui)) {
            self.kare(1.0, Vec::new(), ciz);
        }
    }

    pub fn basma(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
    }

    /// İzle sayfasının küçük örneği: görüntü, altta gerçek video düğmesi, üstte isteğe bağlı kapatılabilir panel
    #[derive(Default)]
    struct Sayfa {
        kontroller: bool,
        /// Kontroller yalnızca basılınca görünür (fare durunca gizlenmiş gibi)
        basinca_gorunur: bool,
        panel: bool,
        menu: bool,
        tam_ekran: u32,
        dugme: u32,
    }

    const RESIM: Pos2 = pos2(400.0, 200.0);
    const DUGME: Pos2 = pos2(30.0, 420.0);

    impl Sayfa {
        fn ciz(&mut self, ui: &mut egui::Ui) {
            let video = Rect::from_min_size(Pos2::ZERO, vec2(800.0, 450.0));
            let goruntu = ui.interact(video, ui.scope_id().with("video"), Sense::click());
            let engelli = self.menu;
            if self.basinca_gorunur && ui.input(|i| i.pointer.any_pressed()) {
                self.kontroller = true;
            }
            if self.kontroller {
                let r = Rect::from_center_size(DUGME, Vec2::splat(ikon::VIDEO_DUGME));
                let c = ui.put(r, |ui: &mut egui::Ui| ikon::video_dugme(ui, ikon::Ikon::Duraklat, "Duraklat"));
                self.dugme += u32::from(c.clicked());
            }
            if self.panel && ui.interact(video, ui.scope_id().with("panel"), Sense::click()).clicked() {
                self.panel = false;
            }
            self.tam_ekran += u32::from(cift_tiklandi(ui, &goruntu, engelli));
            // Çark menüsü gibi: dışarı tıklanınca kapanır, tıklama görüntüye de ulaşır
            if self.menu && ui.input(|i| i.pointer.any_click()) {
                self.menu = false;
            }
        }

        /// (tam ekran geçişi, düğmeye basılma)
        fn sayac(&self) -> (u32, u32) {
            (self.tam_ekran, self.dugme)
        }
    }

    fn baslat(mut s: Sayfa, yer: Pos2) -> (Deneme, Sayfa) {
        let mut d = Deneme::yeni(vec2(800.0, 450.0));
        d.fare(yer, &mut |ui| s.ciz(ui));
        d.fare(yer, &mut |ui| s.ciz(ui));
        (d, s)
    }

    #[test]
    fn tek_tik_bir_sey_yapmaz_cift_tik_bir_kez_gecer() {
        let (mut d, mut s) = baslat(Sayfa { kontroller: true, ..Default::default() }, RESIM);
        d.tikla(RESIM, &mut |ui| s.ciz(ui));
        assert_eq!(s.sayac(), (0, 0));
        d.bekle(&mut |ui| s.ciz(ui));
        // Aralıklı iki tıklama çift tıklama değildir
        d.tikla(RESIM, &mut |ui| s.ciz(ui));
        d.bekle(&mut |ui| s.ciz(ui));
        assert_eq!(s.sayac(), (0, 0));
        d.tikla(RESIM, &mut |ui| s.ciz(ui));
        assert_eq!(s.sayac(), (0, 0), "ilk tıklama hiçbir şey başlatmamalı");
        d.tikla(RESIM, &mut |ui| s.ciz(ui));
        assert_eq!(s.sayac(), (1, 0));
        // Üçüncü ve dördüncü hızlı tıklama geri döndürmez
        d.tikla(RESIM, &mut |ui| s.ciz(ui));
        d.tikla(RESIM, &mut |ui| s.ciz(ui));
        assert_eq!(s.sayac(), (1, 0));
        // Yeni bir çift tıklama geri döner
        d.bekle(&mut |ui| s.ciz(ui));
        d.tikla(RESIM, &mut |ui| s.ciz(ui));
        d.tikla(RESIM, &mut |ui| s.ciz(ui));
        assert_eq!(s.sayac(), (2, 0));
    }

    #[test]
    fn tek_karede_gelen_cift_tik() {
        let (mut d, mut s) = baslat(Sayfa::default(), RESIM);
        d.kare(0.2, [true, false, true, false].map(|b| basma(RESIM, b)).to_vec(), &mut |ui| s.ciz(ui));
        assert_eq!(s.sayac(), (1, 0));
    }

    #[test]
    fn dugmeye_cift_tik_tam_ekran_yapmaz() {
        let (mut d, mut s) = baslat(Sayfa { kontroller: true, ..Default::default() }, DUGME);
        d.tikla(DUGME, &mut |ui| s.ciz(ui));
        d.tikla(DUGME, &mut |ui| s.ciz(ui));
        assert_eq!(s.sayac(), (0, 2));
        // İlk tıklamada kaybolan düğme: ikincisi altındaki görüntüye düşer
        d.bekle(&mut |ui| s.ciz(ui));
        d.tikla(DUGME, &mut |ui| s.ciz(ui));
        s.kontroller = false;
        d.tikla(DUGME, &mut |ui| s.ciz(ui));
        assert_eq!(s.sayac(), (0, 3));
    }

    #[test]
    fn beliren_dugme_cift_tiklamayi_yutmaz() {
        let (mut d, mut s) = baslat(Sayfa { basinca_gorunur: true, ..Default::default() }, DUGME);
        d.tikla(DUGME, &mut |ui| s.ciz(ui));
        assert!(s.kontroller);
        d.tikla(DUGME, &mut |ui| s.ciz(ui));
        assert_eq!(s.sayac(), (1, 0));
        // Süre dolunca düğme yine düğmedir
        d.bekle(&mut |ui| s.ciz(ui));
        d.tikla(DUGME, &mut |ui| s.ciz(ui));
        assert_eq!(s.sayac(), (1, 1));
    }

    #[test]
    fn kapatan_tiklama_goruntuye_gecmez() {
        for s in [Sayfa { panel: true, ..Default::default() }, Sayfa { menu: true, ..Default::default() }] {
            let (mut d, mut s) = baslat(s, RESIM);
            d.tikla(RESIM, &mut |ui| s.ciz(ui));
            assert!(!s.panel && !s.menu);
            d.tikla(RESIM, &mut |ui| s.ciz(ui));
            assert_eq!(s.sayac(), (0, 0));
        }
    }

    #[test]
    fn bosluk_tiklamadan_sonra_bir_sey_yapmaz() {
        let (mut d, mut s) = baslat(Sayfa { kontroller: true, ..Default::default() }, RESIM);
        d.tus(Key::Space, &mut |ui| s.ciz(ui));
        d.tikla(RESIM, &mut |ui| s.ciz(ui));
        d.tus(Key::Space, &mut |ui| s.ciz(ui));
        assert_eq!(s.sayac(), (0, 0));
        d.fare(DUGME, &mut |ui| s.ciz(ui));
        d.tikla(DUGME, &mut |ui| s.ciz(ui));
        d.tus(Key::Space, &mut |ui| s.ciz(ui));
        d.tus(Key::Enter, &mut |ui| s.ciz(ui));
        assert_eq!(s.sayac(), (0, 1));
        // Sekme tuşuyla gelen odak: Boşluk düğmeye basar (erişilebilirlik); fareyle basılınca odak kalmaz
        d.tus(Key::Tab, &mut |ui| s.ciz(ui));
        d.tus(Key::Tab, &mut |ui| s.ciz(ui));
        d.tus(Key::Space, &mut |ui| s.ciz(ui));
        assert_eq!(s.sayac(), (0, 2));
        d.tikla(DUGME, &mut |ui| s.ciz(ui));
        d.tus(Key::Space, &mut |ui| s.ciz(ui));
        assert_eq!(s.sayac(), (0, 3));
    }
}
