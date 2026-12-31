//! Mini oynatıcı (Picture-in-Picture): izlenen yayının hep üstte duran, taşınabilir küçük penceresi.
//!
//! İkinci bir video hattı YOKTUR. Aynı `Oynatici`, aynı doku (iki pencere tek OpenGL bağlamını paylaşır); yalnızca karelerin
//! çizildiği pencere ve ekran kartında küçültüldüğü boyut değişir, bu yüzden geçişte yayın kesilmez.
//!
//! Pencere egui'nin "deferred" görünümüdür: kendi başına çizilir. Mini oynatıcı açıkken video kareleri ana pencereyi
//! uyandırmaz; ana pencere yalnızca kendi içeriği (sohbet, liste) değişince çizilir. Oynatıcının kare başına işleri (doku
//! yükleme, donma ve gecikme denetimi) mini pencerenin her karesinden önce `Uygulama::raw_input_hook` içinde yürür. Zamanlayıcı
//! ya da iş parçacığı yoktur; kapalıyken `Uygulama::pip` None'dır ve hiçbir iş yapılmaz.
//!
//! Windows'a özgü kısım (`pencere`): en-boy oranını koruyan boyutlandırma (WM_SIZING), ekrana yerleştirme, yuvarlak köşe.

use crate::app::{test_kancasi, Sayfa, Uygulama, VideoDurumu, Yukleme, KONTROL_GIZLEME};
use crate::localization::{self, M};
use crate::ui::ikon::{self, Ikon};
use crate::ui::kisayol::{self, Kisayol};
use crate::ui::{baslik_cubugu, cift_tik, tema};
use eframe::egui::{self, pos2, vec2, Color32, Rect, Sense, ViewportCommand, ViewportId};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// Yayın görüntüsü gelmeden önce varsayılan en-boy oranı
const ORAN: f32 = 16.0 / 9.0;
/// Kısa kenarın en küçük boyu (nokta): düğmeler üst üste binmeden sığar
const EN_KISA: f32 = 112.0;
/// Video akarken kare hiç gelmezse pencere yine de bu aralıkla uyanır (donma denetimi çalışsın)
const BEKCI: Duration = Duration::from_secs(1);

pub fn kimlik() -> ViewportId {
    ViewportId::from_hash_of("mini_oynatici")
}

/// Mini pencerede ne gösterileceği
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Gorunum {
    Oynuyor,
    Yukleniyor,
    Duraklatildi,
    Cevrimdisi,
    Hata,
}

impl From<&VideoDurumu> for Gorunum {
    fn from(d: &VideoDurumu) -> Self {
        match d {
            VideoDurumu::Oynuyor => Gorunum::Oynuyor,
            VideoDurumu::Duraklatildi => Gorunum::Duraklatildi,
            VideoDurumu::Cevrimdisi => Gorunum::Cevrimdisi,
            VideoDurumu::Hata(_) => Gorunum::Hata,
            VideoDurumu::Yok | VideoDurumu::Hazirlaniyor | VideoDurumu::Tampon(_) | VideoDurumu::YenidenDeneniyor => Gorunum::Yukleniyor,
        }
    }
}

/// Mini penceredeki düğme ve tuşların uygulamadan istediği iş
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Eylem {
    OynatDuraklat,
    SesAcKapat,
    /// Yayın bağlantısını yenile (F5)
    Yenile,
    /// Ana pencereye dön ve onu öne getir
    Don,
    /// Mini pencereyi kapat: yayın ana oynatıcıda sürer, ana pencere öne getirilmez
    Kapat,
}

/// Uygulamanın yazdığı görünüm bilgisi: değişince iki pencere de bir kez çizilir
#[derive(Clone, PartialEq)]
struct Bilgi {
    gorunum: Gorunum,
    yukleme: Option<Yukleme>,
    yalniz_ses: bool,
    sessiz: bool,
    kanal: String,
}

/// Uygulama ile mini pencerenin çizim işlevi arasındaki ortak durum (ikisi de arayüz iş parçacığında)
struct Ortak {
    bilgi: Bilgi,
    doku: Option<egui::TextureHandle>,
    eylemler: Vec<Eylem>,
    /// Pencerenin fiziksel piksel genişliği: kareler bu boyuta küçültülür
    genislik: f32,
    son_hareket: Instant,
    /// Pencerenin işletim sistemindeki adı (tanıtıcısı bununla bulunur)
    baslik: String,
    oran: f32,
    /// Önceki açılıştaki yeri
    onceki_yer: Option<Alan>,
    pencere: Option<pencere::Pencere>,
}

pub struct Pip {
    ortak: Arc<Mutex<Ortak>>,
}

fn kilitle(o: &Mutex<Ortak>) -> MutexGuard<'_, Ortak> {
    o.lock().unwrap_or_else(|e| e.into_inner())
}

/// Dokunun en-boy oranı
fn doku_orani(doku: Option<&egui::TextureHandle>) -> Option<f32> {
    doku.map(|d| d.resolution()).filter(|[w, h]| *w > 0 && *h > 0).map(|[w, h]| w as f32 / h as f32)
}

impl Uygulama {
    pub fn pip_acik(&self) -> bool {
        self.pip.is_some()
    }

    /// Videonun kare başına işlerini uyandıracak pencere (mini oynatıcı açıksa o, değilse ana pencere)
    pub fn video_penceresi(&self) -> ViewportId {
        if self.pip.is_some() {
            kimlik()
        } else {
            ViewportId::ROOT
        }
    }

    fn pip_bilgisi(&self) -> Bilgi {
        Bilgi {
            gorunum: Gorunum::from(&self.video_durumu),
            yukleme: self.yukleme(),
            yalniz_ses: self.yalniz_ses_caliyor(),
            sessiz: self.ayarlar.sessiz || self.ayarlar.ses <= 0.001,
            kanal: self.secili.as_ref().map(|k| if k.ad.is_empty() { k.slug.clone() } else { k.ad.clone() }).unwrap_or_default(),
        }
    }

    /// İzlenen yayını mini pencereye taşı. Tam ekrandan ve tiyatrodan çıkılır; oynatıcıya dokunulmaz.
    pub fn pip_ac(&mut self, ctx: &egui::Context) {
        if self.pip.is_some() || self.secili.is_none() || self.video_durumu == VideoDurumu::Cevrimdisi {
            return;
        }
        self.tam_ekran_ayarla(ctx, false);
        self.tiyatro = false;
        self.kalite_menusu = false;
        // Sinematik ışık ana penceredeki videonun ışığıdır
        self.isik_doku = None;
        let ortak = Ortak {
            bilgi: self.pip_bilgisi(),
            doku: self.video_doku.clone(),
            eylemler: Vec::new(),
            genislik: 0.0,
            son_hareket: Instant::now(),
            baslik: format!("{} - RustKicket", localization::sistem_metni(M::MiniOynatici)),
            oran: doku_orani(self.video_doku.as_ref()).unwrap_or(ORAN),
            onceki_yer: self.pip_yeri,
            pencere: None,
        };
        self.pip = Some(Pip { ortak: Arc::new(Mutex::new(ortak)) });
        if let Some(v) = &self.video {
            v.pencere_ayarla(kimlik());
        }
        tracing::info!("mini oynatıcı açıldı");
        ctx.request_repaint_of(ViewportId::ROOT);
    }

    /// Mini pencereyi kapat, yayın ana oynatıcıda kaldığı yerden sürsün. `one_getir`: ana pencere küçültülmüşse açılır ve öne gelir.
    pub fn pip_kapat(&mut self, ctx: &egui::Context, one_getir: bool) {
        if !self.pip_birak() {
            return;
        }
        self.sayfaya_git(Sayfa::Izle);
        self.son_hareket = Instant::now();
        if one_getir {
            ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Minimized(false));
            ctx.send_viewport_cmd_to(ViewportId::ROOT, ViewportCommand::Focus);
        }
        // Pencere, ana pencerenin onu artık istemediği ilk geçişte yok edilir (yüzeyi ve tanıtıcısıyla birlikte)
        ctx.request_repaint_of(ViewportId::ROOT);
    }

    /// Mini oynatıcı durumunu bırak (sayfa değiştirmeden). Açık değilse false.
    pub fn pip_birak(&mut self) -> bool {
        let Some(p) = self.pip.take() else { return false };
        self.pip_yeri = kilitle(&p.ortak).pencere.as_ref().and_then(|p| p.yer()).or(self.pip_yeri);
        if let Some(v) = &self.video {
            v.pencere_ayarla(ViewportId::ROOT);
        }
        tracing::info!("mini oynatıcı kapandı");
        true
    }

    /// Mini pencere ile uygulamayı eşitle: düğmelerin işini yap, kare boyutunu ve görünümü güncelle. Her iki pencerenin
    /// karesinden önce, `video_isle`'den sonra çağrılır.
    pub fn pip_isle(&mut self, ctx: &egui::Context) {
        let Some(p) = &self.pip else { return };
        let ortak = p.ortak.clone();
        let eylemler = std::mem::take(&mut kilitle(&ortak).eylemler);
        for e in eylemler {
            match e {
                Eylem::OynatDuraklat => self.oynat_duraklat(ctx),
                Eylem::SesAcKapat => self.sesi_ac_kapat(),
                Eylem::Yenile => self.yayin_baglantisini_yenile(),
                Eylem::Don | Eylem::Kapat => {
                    self.pip_kapat(ctx, e == Eylem::Don);
                    return;
                }
            }
        }
        let genislik = kilitle(&ortak).genislik;
        if genislik > 0.0 {
            self.video_alani(genislik);
        }
        let yeni = self.pip_bilgisi();
        let mut o = kilitle(&ortak);
        o.doku = if yeni.yalniz_ses { None } else { self.video_doku.clone() };
        if o.bilgi != yeni {
            o.bilgi = yeni;
            drop(o);
            for pencere in [ViewportId::ROOT, kimlik()] {
                ctx.request_repaint_after_for(Duration::from_millis(1), pencere);
            }
        }
    }

    /// Mini pencereyi bu karede de iste (ana pencerenin her geçişinde çağrılmalı; çağrılmazsa pencere yok edilir)
    pub fn pip_goster(&self, ctx: &egui::Context) {
        let Some(p) = &self.pip else { return };
        let ortak = p.ortak.clone();
        let (baslik, dik) = {
            let o = kilitle(&ortak);
            (o.baslik.clone(), o.oran < 1.0)
        };
        let en_kucuk = if dik { vec2(EN_KISA, EN_KISA / ORAN) } else { vec2(EN_KISA * ORAN, EN_KISA) };
        let pencere = egui::ViewportBuilder::default()
            .with_title(baslik)
            .with_inner_size(vec2(EN_KISA * 2.0 * ORAN, EN_KISA * 2.0))
            .with_min_inner_size(en_kucuk)
            .with_decorations(false)
            .with_resizable(true)
            // Kenara sürükleyince ekranı kaplamasın / yarıya yaslanmasın
            .with_maximize_button(false)
            .with_minimize_button(false)
            .with_taskbar(false)
            .with_always_on_top()
            // Windows'ta ilk karede yerine konup öyle gösterilir (yanlış yerde bir an görünmesin)
            .with_visible(!cfg!(windows));
        ctx.show_viewport_deferred(kimlik(), pencere, move |ui, _| ciz(ui, &mut kilitle(&ortak)));
    }
}

/// Mini pencerenin bir karesi
fn ciz(ui: &mut egui::Ui, o: &mut Ortak) {
    let ctx = ui.ctx().clone();
    test_kancasi::pip_karesi();
    let tam = ctx.content_rect();
    if o.pencere.is_none() {
        o.pencere = pencere::Pencere::bul(&o.baslik);
        if let Some(p) = &o.pencere {
            p.yerlestir(o.oran, o.onceki_yer);
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        }
    }
    // Yayının oranı pencereninkinden farklıysa (dikey yayın, görüntü sonradan geldi) pencere ona uyar
    if let Some(oran) = doku_orani(o.doku.as_ref()).filter(|y| (y / o.oran - 1.0).abs() > 0.01) {
        o.oran = oran;
        if let Some(p) = &o.pencere {
            p.orana_uydur(oran);
        }
    }
    o.genislik = tam.width() * ctx.pixels_per_point();

    let b = o.bilgi.clone();
    let p = ui.painter().clone();
    p.rect_filled(tam, 0.0, Color32::BLACK);
    if let Some(doku) = &o.doku {
        egui::Image::from_texture(egui::load::SizedTexture::from_handle(doku)).paint_at(ui, goruntu_alani(tam, o.oran));
    }

    // Sürükleyince pencere taşınır, çift tıklayınca ana pencereye dönülür. Düğmeler sonra çizildiği için önceliklidir.
    let zemin = ui.interact(tam, ui.scope_id().with("tasi"), Sense::click_and_drag());
    if zemin.drag_started_by(egui::PointerButton::Primary) {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
    let (ustunde, hareket, esc, kapan) = ctx.input(|i| {
        (
            i.pointer.hover_pos().is_some_and(|f| tam.contains(f)),
            i.pointer.delta() != egui::Vec2::ZERO || i.pointer.any_pressed(),
            i.key_pressed(egui::Key::Escape),
            i.viewport().close_requested(),
        )
    });
    if ustunde && hareket {
        o.son_hareket = Instant::now();
    }
    if esc || kapan {
        o.eylemler.push(Eylem::Kapat);
    }
    // Tam ekran ve tiyatro ana penceredeki oynatıcınındır: burada tuşları yok
    o.eylemler.extend(match kisayol::basilan(&ctx) {
        Some(Kisayol::OynatDuraklat) => Some(Eylem::OynatDuraklat),
        Some(Kisayol::Ses) => Some(Eylem::SesAcKapat),
        Some(Kisayol::YayiniYenile) => Some(Eylem::Yenile),
        Some(Kisayol::TamEkran | Kisayol::Tiyatro) | None => None,
    });

    // Kontroller fare durunca (ya da pencereden çıkınca) gizlenir; duraklatılmışken fare üstündeyken hep görünür
    let gecen = o.son_hareket.elapsed();
    let taze = gecen < KONTROL_GIZLEME;
    let odakta = ctx.memory(|m| m.focused().is_some());
    let kontroller = odakta || (ustunde && (taze || b.gorunum == Gorunum::Duraklatildi));
    if ustunde && taze {
        ctx.request_repaint_after(KONTROL_GIZLEME - gecen);
    }
    durum_ciz(ui, &p, tam, &b, o.doku.is_some(), kontroller);
    if kontroller {
        kontrolleri_ciz(ui, &p, tam, &b, &mut o.eylemler);
    }
    if cift_tik::cift_tiklandi(ui, &zemin, false) {
        o.eylemler.push(Eylem::Don);
    }
    baslik_cubugu::boyutlandirma_kenarlari(ui);

    // İşi uygulama yapar: bir sonraki kareden önce (`pip_isle`)
    if !o.eylemler.is_empty() {
        ctx.request_repaint_after(Duration::from_millis(1));
    }
    if matches!(b.gorunum, Gorunum::Oynuyor | Gorunum::Yukleniyor) {
        ctx.request_repaint_after(BEKCI);
    }
}

/// Görüntünün pencere içindeki yeri (oranı korunur). Yuvarlama yüzünden kalan bir iki piksellik kenar siyah bırakılmaz.
fn goruntu_alani(tam: Rect, oran: f32) -> Rect {
    let boy = if tam.width() / tam.height().max(1.0) > oran { vec2(tam.height() * oran, tam.height()) } else { vec2(tam.width(), tam.width() / oran) };
    if (tam.width() - boy.x) + (tam.height() - boy.y) < 3.0 {
        return tam;
    }
    Rect::from_center_size(tam.center(), boy)
}

/// Görüntünün üstündeki durum: yükleniyor, ses modu, çevrimdışı, hata
fn durum_ciz(ui: &egui::Ui, p: &egui::Painter, tam: Rect, b: &Bilgi, doku_var: bool, kontroller: bool) {
    let yazi = |m: M| {
        p.rect_filled(tam, 0.0, Color32::from_black_alpha(160));
        let g = p.layout(localization::m(m).to_string(), egui::FontId::new(13.0, tema::yari()), Color32::WHITE, tam.width() - 24.0);
        p.galley(tam.center() - g.size() / 2.0, g, Color32::WHITE);
    };
    match b.gorunum {
        Gorunum::Cevrimdisi => yazi(M::KanalCevrimdisi),
        Gorunum::Hata => yazi(M::VideoKullanilamiyor),
        _ if b.yukleme.is_some() => {
            if let Some(y) = b.yukleme {
                tema::yukleme_dairesi(ui, p, tam.center(), 54.0_f32.min(tam.height() * 0.4), y, doku_var);
            }
        }
        _ if kontroller => {}
        _ if b.yalniz_ses => ikon::ciz(p, Rect::from_center_size(tam.center(), vec2(34.0, 34.0)), Ikon::Kulaklik, tema::VURGU()),
        Gorunum::Duraklatildi => {
            p.circle_filled(tam.center(), 24.0, Color32::from_black_alpha(150));
            ikon::ciz(p, Rect::from_center_size(tam.center(), vec2(22.0, 22.0)), Ikon::Oynat, Color32::WHITE);
        }
        Gorunum::Oynuyor | Gorunum::Yukleniyor => {}
    }
}

/// Üstte kanal adı, "ana pencereye dön" ve kapat; ortada oynat/duraklat; sağ altta ses
fn kontrolleri_ciz(ui: &mut egui::Ui, p: &egui::Painter, tam: Rect, b: &Bilgi, eylemler: &mut Vec<Eylem>) {
    const D: f32 = ikon::VIDEO_DUGME;
    const K: f32 = 4.0;
    // Video üstündeki kontroller her temada koyu zeminde beyazdır (ana oynatıcıdaki gibi)
    let serit = 56.0_f32.min(tam.height() / 2.0);
    tema::dikey_gecis(p, Rect::from_min_size(tam.min, vec2(tam.width(), serit)), Color32::from_black_alpha(190), Color32::TRANSPARENT);
    tema::dikey_gecis(p, Rect::from_min_max(pos2(tam.left(), tam.bottom() - serit), tam.max), Color32::TRANSPARENT, Color32::from_black_alpha(190));
    let mut dugme = |ui: &mut egui::Ui, x: f32, y: f32, ik: Ikon, ad: M, e: Eylem| {
        let r = Rect::from_min_size(pos2(x, y), vec2(D, D));
        if ui.put(r, |ui: &mut egui::Ui| ikon::video_dugme(ui, ik, localization::m(ad))).clicked() {
            eylemler.push(e);
        }
    };
    let (ust, sag) = (tam.top() + K, tam.right() - K);
    dugme(ui, sag - D, ust, Ikon::Kapat, M::Kapat, Eylem::Kapat);
    dugme(ui, sag - 2.0 * D, ust, Ikon::PipDon, M::AnaPencereyeDon, Eylem::Don);
    let (ik, ad) = if b.sessiz { (Ikon::SesKapali, M::SesiAc) } else { (Ikon::Ses, M::SesiKapat) };
    dugme(ui, sag - D, tam.bottom() - K - D, ik, ad, Eylem::SesAcKapat);
    if matches!(b.gorunum, Gorunum::Oynuyor | Gorunum::Duraklatildi) {
        p.circle_filled(tam.center(), D / 2.0 + 3.0, Color32::from_black_alpha(140));
        let (ik, ad) = if b.gorunum == Gorunum::Oynuyor { (Ikon::Duraklat, M::Duraklat) } else { (Ikon::Oynat, M::Oynat) };
        dugme(ui, tam.center().x - D / 2.0, tam.center().y - D / 2.0, ik, ad, Eylem::OynatDuraklat);
    }
    // Kanal adı: düğmelere kalan yere sığdığı kadar
    let yer = tam.width() - 2.0 * D - K - 20.0;
    if yer > 40.0 {
        let mut is = egui::text::LayoutJob::simple_singleline(b.kanal.clone(), egui::FontId::new(13.0, tema::yari()), Color32::WHITE);
        is.wrap = egui::text::TextWrapping::truncate_at_width(yer);
        let g = ui.fonts_mut(|f| f.layout_job(is));
        p.galley(pos2(tam.left() + 12.0, ust + (D - g.size().y) / 2.0), g, Color32::WHITE);
    }
}

/// Ekrandaki dikdörtgen (fiziksel piksel)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Alan {
    sol: i32,
    ust: i32,
    sag: i32,
    alt: i32,
}

#[cfg_attr(not(windows), allow(dead_code))]
impl Alan {
    fn en(self) -> i32 {
        self.sag - self.sol
    }

    fn boy(self) -> i32 {
        self.alt - self.ust
    }

    /// İlk açılışta: çalışma alanının (görev çubuğu hariç) sağ alt köşesi, genişliğin dörtte biri
    fn ilk_yer(is: Alan, oran: f32) -> Alan {
        let bosluk = is.en() / 80;
        // Dikey yayında genişlik değil yükseklik belirler
        let en = (is.en() as f32 / 4.0).min(is.boy() as f32 / 2.0 * oran);
        let (en, boy) = (en.round() as i32, (en / oran).round() as i32);
        let (sag, alt) = (is.sag - bosluk, is.alt - bosluk);
        Alan { sol: sag - en, ust: alt - boy, sag, alt }
    }

    /// Önceki yeri çalışma alanının içine al (ekran çözünürlüğü değişmiş olabilir) ve orana uydur
    fn sigdir(self, is: Alan, oran: f32) -> Alan {
        let en = (self.en().min(is.en()) as f32).min(is.boy() as f32 * oran);
        let (en, boy) = (en.round() as i32, (en / oran).round() as i32);
        let sol = self.sol.clamp(is.sol, (is.sag - en).max(is.sol));
        let ust = self.ust.clamp(is.ust, (is.alt - boy).max(is.ust));
        Alan { sol, ust, sag: sol + en, alt: ust + boy }
    }

    /// Kenardan ya da köşeden boyutlandırırken oranı koru. `kenar`: WM_SIZING'in WMSZ_* değeri (1 sol, 2 sağ, 3 üst, 4 sol üst,
    /// 5 sağ üst, 6 alt, 7 sol alt, 8 sağ alt). Sürüklenmeyen kenar yerinde kalır.
    fn oranla(self, kenar: u32, oran: f32, en_az: i32, en_cok: i32) -> Alan {
        let ham = if matches!(kenar, 3 | 6) { self.boy() as f32 * oran } else { self.en() as f32 };
        let en = ham.clamp(en_az as f32, en_cok.max(en_az) as f32);
        let (en, boy) = (en.round() as i32, (en / oran).round() as i32);
        let (sol, sag) = if matches!(kenar, 1 | 4 | 7) { (self.sag - en, self.sag) } else { (self.sol, self.sol + en) };
        let (ust, alt) = if matches!(kenar, 3..=5) { (self.alt - boy, self.alt) } else { (self.ust, self.ust + boy) };
        Alan { sol, ust, sag, alt }
    }
}

#[cfg(windows)]
mod pencere {
    use super::Alan;
    use std::sync::atomic::{AtomicIsize, AtomicU32, Ordering};
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
    use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND};
    use windows_sys::Win32::Graphics::Gdi::{
        GetMonitorInfoW, MonitorFromRect, MonitorFromWindow, HMONITOR, MONITORINFO, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTONULL,
    };
    use windows_sys::Win32::System::Threading::GetCurrentThreadId;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallWindowProcW, DefWindowProcW, EnumThreadWindows, GetWindowRect, GetWindowTextW, IsWindow, SendMessageW, SetWindowLongPtrW, SetWindowPos,
        GWLP_WNDPROC, HWND_TOPMOST, MINMAXINFO, SWP_NOACTIVATE, WM_GETMINMAXINFO, WM_NCDESTROY, WM_SIZING, WNDPROC,
    };

    /// winit'in pencere işlevi (aynı anda en çok bir mini pencere var; winit bütün pencerelerinde aynı işlevi kullanır)
    static ONCEKI_ISLEV: AtomicIsize = AtomicIsize::new(0);
    /// Yayının en-boy oranı (f32 bitleri)
    static ORAN: AtomicU32 = AtomicU32::new(0);

    pub struct Pencere(isize);

    impl Pencere {
        /// Arayüz iş parçacığının `baslik` adlı penceresi; boyutlandırma işlevi takılır
        pub fn bul(baslik: &str) -> Option<Pencere> {
            let h = ada_gore(baslik)?;
            // SAFETY: pencere bu iş parçacığına ait ve yaşıyor; yeni işlev aynı imzada ve süreç boyunca geçerli
            unsafe {
                let eski = SetWindowLongPtrW(h, GWLP_WNDPROC, islev as *const () as isize);
                if eski != 0 && eski != islev as *const () as isize {
                    ONCEKI_ISLEV.store(eski, Ordering::Relaxed);
                }
                // Windows 11: yuvarlak köşe (Windows 10'da hata döner, köşeler düz kalır)
                let kose = DWMWCP_ROUND;
                DwmSetWindowAttribute(h, DWMWA_WINDOW_CORNER_PREFERENCE as u32, (&raw const kose).cast(), 4);
            }
            Some(Pencere(h as isize))
        }

        fn tanitici(&self) -> Option<HWND> {
            let h = self.0 as HWND;
            // SAFETY: IsWindow geçersiz tanıtıcıda yalnızca 0 döner
            (unsafe { IsWindow(h) } != 0).then_some(h)
        }

        pub fn yer(&self) -> Option<Alan> {
            alan(self.tanitici()?)
        }

        /// Önceki yerine (o ekran hâlâ varsa), yoksa ana pencerenin bulunduğu ekranın sağ altına koy
        pub fn yerlestir(&self, oran: f32, onceki: Option<Alan>) {
            ORAN.store(oran.to_bits(), Ordering::Relaxed);
            let Some(h) = self.tanitici() else { return };
            let eski = onceki.and_then(|o| {
                let r = RECT { left: o.sol, top: o.ust, right: o.sag, bottom: o.alt };
                // SAFETY: r geçerli bir RECT
                let ekran = unsafe { MonitorFromRect(&r, MONITOR_DEFAULTTONULL) };
                Some(o.sigdir(calisma_alani(ekran)?, oran))
            });
            let yer = eski.or_else(|| {
                let ana = ada_gore("RustKicket").unwrap_or(h);
                // SAFETY: tanıtıcı bu iş parçacığının penceresi
                let ekran = unsafe { MonitorFromWindow(ana, MONITOR_DEFAULTTONEAREST) };
                Some(Alan::ilk_yer(calisma_alani(ekran)?, oran))
            });
            if let Some(y) = yer {
                tasi(h, y);
                // Başka ölçekli (DPI) ekrana geçtiyse Windows boyutu o ölçeğe göre değiştirir: istenen boyut yeniden verilir
                if alan(h) != Some(y) {
                    tasi(h, y);
                }
            }
        }

        /// Yayının oranı değişti: genişlik kalsın, yükseklik uysun (ekrandan taşmadan)
        pub fn orana_uydur(&self, oran: f32) {
            ORAN.store(oran.to_bits(), Ordering::Relaxed);
            let Some(h) = self.tanitici() else { return };
            // SAFETY: tanıtıcı geçerli
            let ekran = unsafe { MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST) };
            if let (Some(a), Some(is)) = (alan(h), calisma_alani(ekran)) {
                tasi(h, a.sigdir(is, oran));
            }
        }
    }

    fn tasi(h: HWND, a: Alan) {
        // SAFETY: tanıtıcı bu iş parçacığının penceresi
        unsafe { SetWindowPos(h, HWND_TOPMOST, a.sol, a.ust, a.en(), a.boy(), SWP_NOACTIVATE) };
    }

    fn alan(h: HWND) -> Option<Alan> {
        let mut r = RECT::default();
        // SAFETY: r yazılabilir
        (unsafe { GetWindowRect(h, &mut r) } != 0).then_some(Alan { sol: r.left, ust: r.top, sag: r.right, alt: r.bottom })
    }

    fn calisma_alani(ekran: HMONITOR) -> Option<Alan> {
        if ekran.is_null() {
            return None;
        }
        let mut b = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        // SAFETY: b yazılabilir, boyutu verildi
        let tamam = unsafe { GetMonitorInfoW(ekran, &mut b) } != 0;
        tamam.then_some(Alan { sol: b.rcWork.left, ust: b.rcWork.top, sag: b.rcWork.right, alt: b.rcWork.bottom })
    }

    /// Bu iş parçacığının verilen adlı penceresi
    fn ada_gore(baslik: &str) -> Option<HWND> {
        struct Arama {
            ad: Vec<u16>,
            bulunan: HWND,
        }
        unsafe extern "system" fn bak(h: HWND, p: LPARAM) -> i32 {
            // SAFETY: p, aşağıdaki çağrı süresince yaşayan Arama
            let a = unsafe { &mut *(p as *mut Arama) };
            let mut metin = [0u16; 128];
            // SAFETY: tampon ve boyutu doğru
            let n = unsafe { GetWindowTextW(h, metin.as_mut_ptr(), metin.len() as i32) }.max(0) as usize;
            if metin[..n] == a.ad[..] {
                a.bulunan = h;
                return 0;
            }
            1
        }
        let mut a = Arama { ad: baslik.encode_utf16().take(127).collect(), bulunan: std::ptr::null_mut() };
        // SAFETY: geri çağırma yalnızca bu çağrı sırasında çalışır
        unsafe { EnumThreadWindows(GetCurrentThreadId(), Some(bak), &raw mut a as LPARAM) };
        (!a.bulunan.is_null()).then_some(a.bulunan)
    }

    /// Mini pencerenin işlevi: boyutlandırırken oranı korur, gerisini winit'e bırakır
    unsafe extern "system" fn islev(h: HWND, ileti: u32, w: WPARAM, l: LPARAM) -> LRESULT {
        // SAFETY: ONCEKI_ISLEV winit'in pencere işlevi (0 ise Windows'unki kullanılır); l WM_SIZING'de geçerli bir RECT'tir
        unsafe {
            let onceki = ONCEKI_ISLEV.load(Ordering::Relaxed);
            if ileti == WM_NCDESTROY && onceki != 0 {
                SetWindowLongPtrW(h, GWLP_WNDPROC, onceki);
            }
            let sonuc =
                if onceki == 0 { DefWindowProcW(h, ileti, w, l) } else { CallWindowProcW(std::mem::transmute::<isize, WNDPROC>(onceki), h, ileti, w, l) };
            let oran = f32::from_bits(ORAN.load(Ordering::Relaxed));
            if ileti != WM_SIZING || l == 0 || !oran.is_normal() {
                return sonuc;
            }
            let r = &mut *(l as *mut RECT);
            let mut sinir = MINMAXINFO::default();
            SendMessageW(h, WM_GETMINMAXINFO, 0, &raw mut sinir as LPARAM);
            let is = calisma_alani(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST));
            let en_cok = is.map_or(i32::MAX, |a| (a.en() as f32).min(a.boy() as f32 * oran) as i32);
            let a = Alan { sol: r.left, ust: r.top, sag: r.right, alt: r.bottom }.oranla(w as u32, oran, sinir.ptMinTrackSize.x.max(1), en_cok);
            *r = RECT { left: a.sol, top: a.ust, right: a.sag, bottom: a.alt };
            1
        }
    }
}

/// Windows dışı (yalnızca geliştirme): yer ve boyut pencere yöneticisine bırakılır
#[cfg(not(windows))]
mod pencere {
    use super::Alan;
    pub struct Pencere;
    impl Pencere {
        pub fn bul(_: &str) -> Option<Pencere> {
            None
        }
        pub fn yer(&self) -> Option<Alan> {
            None
        }
        pub fn yerlestir(&self, _: f32, _: Option<Alan>) {}
        pub fn orana_uydur(&self, _: f32) {}
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    /// Mini pencerenin tamamı, gerçek fare ve tuş olaylarıyla: uygulamadan istenen işler
    #[test]
    fn tiklama_yayini_durdurmaz_kisayollar_calisir() {
        use crate::ui::cift_tik::testler::Deneme;
        let eski = || Instant::now().checked_sub(KONTROL_GIZLEME * 2).unwrap();
        let mut o = Ortak {
            bilgi: Bilgi { gorunum: Gorunum::Oynuyor, yukleme: None, yalniz_ses: false, sessiz: false, kanal: "kanal".into() },
            doku: None,
            eylemler: Vec::new(),
            genislik: 0.0,
            son_hareket: eski(),
            baslik: "test penceresi".into(),
            oran: ORAN,
            onceki_yer: None,
            pencere: None,
        };
        let mut d = Deneme::yeni(vec2(480.0, 270.0));
        // Fare ortada bir süredir kıpırdamıyor: kontroller gizli
        let orta = pos2(240.0, 135.0);
        d.fare(orta, &mut |ui| ciz(ui, &mut o));
        o.son_hareket = eski();
        d.bekle(&mut |ui| ciz(ui, &mut o));
        for (tus, eylem) in [(egui::Key::Space, Eylem::OynatDuraklat), (egui::Key::M, Eylem::SesAcKapat), (egui::Key::F5, Eylem::Yenile)] {
            d.tus(tus, &mut |ui| ciz(ui, &mut o));
            assert_eq!(std::mem::take(&mut o.eylemler), [eylem]);
        }
        // Çift tıklama: ilki duraklat düğmesini ortaya çıkarır, ikincisi ona basmaz
        d.tikla(orta, &mut |ui| ciz(ui, &mut o));
        assert_eq!(o.eylemler, []);
        d.tikla(orta, &mut |ui| ciz(ui, &mut o));
        assert_eq!(std::mem::take(&mut o.eylemler), [Eylem::Don]);
        // Fareyle basılan düğmede odak kalmaz: sonra basılan Boşluk bir kez sayılır (hem düğme hem kısayol değil)
        d.bekle(&mut |ui| ciz(ui, &mut o));
        d.tikla(orta, &mut |ui| ciz(ui, &mut o));
        assert_eq!(std::mem::take(&mut o.eylemler), [Eylem::OynatDuraklat]);
        d.tus(egui::Key::Space, &mut |ui| ciz(ui, &mut o));
        assert_eq!(std::mem::take(&mut o.eylemler), [Eylem::OynatDuraklat]);
        // Düğmeye çift tıklama ana pencereye döndürmez
        d.bekle(&mut |ui| ciz(ui, &mut o));
        d.tikla(orta, &mut |ui| ciz(ui, &mut o));
        d.tikla(orta, &mut |ui| ciz(ui, &mut o));
        assert!(!o.eylemler.contains(&Eylem::Don), "{:?}", o.eylemler);
    }

    const EKRAN: Alan = Alan { sol: 0, ust: 0, sag: 2560, alt: 1392 };

    fn oran(a: Alan) -> f32 {
        a.en() as f32 / a.boy() as f32
    }

    #[test]
    fn ilk_yer_sag_altta_ve_oranli() {
        for (is, o) in [(EKRAN, ORAN), (EKRAN, 9.0 / 16.0), (Alan { sol: -1366, ust: 100, sag: 0, alt: 828 }, ORAN), (EKRAN, 21.0 / 9.0)] {
            let a = Alan::ilk_yer(is, o);
            assert!((oran(a) / o - 1.0).abs() < 0.01, "{a:?}");
            assert!(a.sol >= is.sol && a.ust >= is.ust && a.sag < is.sag && a.alt < is.alt, "{a:?}");
        }
    }

    #[test]
    fn onceki_yer_ekrana_sigar() {
        // Ekran küçüldü: pencere içeride ve oranında kalır
        let kucuk = Alan { sol: 0, ust: 0, sag: 1280, alt: 680 };
        let a = Alan { sol: 1900, ust: 1000, sag: 2540, alt: 1360 }.sigdir(kucuk, ORAN);
        assert_eq!((a.sag, a.alt, a.en(), a.boy()), (1280, 680, 640, 360));
        // Ekrandan büyük pencere küçültülür
        let a = Alan { sol: 0, ust: 0, sag: 2560, alt: 1440 }.sigdir(kucuk, ORAN);
        assert!(a.en() <= 1280 && a.boy() <= 680 && (oran(a) / ORAN - 1.0).abs() < 0.01);
        // Yeri zaten uygunsa değişmez
        let a = Alan { sol: 100, ust: 100, sag: 740, alt: 460 };
        assert_eq!(a.sigdir(EKRAN, ORAN), a);
    }

    #[test]
    fn boyutlandirma_orani_korur() {
        let a = Alan { sol: 100, ust: 100, sag: 900, alt: 400 };
        for kenar in 1..=8 {
            let y = a.oranla(kenar, ORAN, 200, 2000);
            assert!((oran(y) / ORAN - 1.0).abs() < 0.01, "kenar {kenar}: {y:?}");
            // Sürüklenmeyen kenarlar yerinde
            assert!(if matches!(kenar, 1 | 4 | 7) { y.sag == a.sag } else { y.sol == a.sol }, "kenar {kenar}: {y:?}");
            assert!(if matches!(kenar, 3..=5) { y.alt == a.alt } else { y.ust == a.ust }, "kenar {kenar}: {y:?}");
        }
        assert_eq!(a.oranla(8, ORAN, 1000, 2000).en(), 1000);
        assert_eq!(a.oranla(8, ORAN, 200, 500).en(), 500);
    }

    #[test]
    fn goruntu_pencereyi_doldurur() {
        let tam = Rect::from_min_size(pos2(0.0, 0.0), vec2(640.0, 361.0));
        assert_eq!(goruntu_alani(tam, ORAN), tam);
        let dik = goruntu_alani(tam, 9.0 / 16.0);
        assert!((dik.width() / dik.height() - 9.0 / 16.0).abs() < 0.001 && dik.height() == 361.0);
    }
}
