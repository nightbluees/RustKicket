//! Tasarım sistemi: Kick'in koyu paletinden ilham alan, daha sakin ve modern yüzeyler.
//! Yazı tipi: Inter (küçültülmüş, gömülü). Kalınlıklar için ayrı aileler: "yari" ve "kalin".

use crate::ui::ikon::Ikon;
use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, RichText, Stroke};
use std::sync::{Arc, OnceLock};

/// Canlı rozeti kırmızısı (tüm temalarda aynı)
pub const CANLI: Color32 = Color32::from_rgb(0xEB, 0x04, 0x00);

/// Tema seçenekleri (ayarlarda saklanır)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub enum TemaTuru {
    /// Gerçek siyah (AMOLED ekranlarda enerji tasarrufu)
    Amoled,
    /// Dengeli koyu tema
    #[default]
    Siyah,
    /// Açık tema
    Beyaz,
}

// Ortak köşe ölçüleri: her yerde aynı üç basamak
/// Menü satırı, liste satırı, küçük düğme
pub const KOSE_KUCUK: f32 = 9.0;
/// Düğme, giriş kutusu, küçük resim
pub const KOSE: f32 = 12.0;
/// Kart ve açılır menü
pub const KOSE_KART: f32 = 14.0;
/// Düğme ve giriş kutusu yüksekliği
pub const DUGME_H: f32 = 38.0;

struct Palet {
    acik: bool,
    vurgu: Color32,
    vurgu_koyu: Color32,
    arka_plan: Color32,
    panel: Color32,
    yuzey: Color32,
    yuzey_ust: Color32,
    /// Düğmelerin zemini: bekleme / fare üstünde / basılı
    kontrol: Color32,
    kontrol_ust: Color32,
    kontrol_basili: Color32,
    cizgi: Color32,
    soluk: Color32,
    metin: Color32,
    uyari: Color32,
    etiket_metin: Color32,
    golge: u8,
}

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

static AMOLED: Palet = Palet {
    acik: false,
    vurgu: rgb(0x53, 0xFC, 0x18),
    vurgu_koyu: rgb(0x2E, 0x8F, 0x0C),
    arka_plan: rgb(0x00, 0x00, 0x00),
    panel: rgb(0x00, 0x00, 0x00),
    yuzey: rgb(0x0F, 0x10, 0x12),
    yuzey_ust: rgb(0x1B, 0x1D, 0x21),
    kontrol: rgb(0x1D, 0x20, 0x23),
    kontrol_ust: rgb(0x2A, 0x2E, 0x33),
    kontrol_basili: rgb(0x35, 0x3A, 0x40),
    cizgi: rgb(0x1E, 0x21, 0x25),
    soluk: rgb(0x8B, 0x93, 0x9C),
    metin: rgb(0xEE, 0xF0, 0xF2),
    uyari: rgb(0xE8, 0xB3, 0x3A),
    etiket_metin: rgb(0xC8, 0xCD, 0xD3),
    golge: 160,
};

static SIYAH: Palet = Palet {
    acik: false,
    vurgu: rgb(0x53, 0xFC, 0x18),
    vurgu_koyu: rgb(0x2E, 0x8F, 0x0C),
    arka_plan: rgb(0x0B, 0x0D, 0x0F),
    panel: rgb(0x10, 0x12, 0x15),
    yuzey: rgb(0x17, 0x1A, 0x1E),
    yuzey_ust: rgb(0x20, 0x24, 0x29),
    kontrol: rgb(0x23, 0x27, 0x2C),
    kontrol_ust: rgb(0x2F, 0x34, 0x3B),
    kontrol_basili: rgb(0x3A, 0x40, 0x48),
    cizgi: rgb(0x24, 0x28, 0x2E),
    soluk: rgb(0x8B, 0x93, 0x9C),
    metin: rgb(0xEE, 0xF0, 0xF2),
    uyari: rgb(0xE8, 0xB3, 0x3A),
    etiket_metin: rgb(0xC8, 0xCD, 0xD3),
    golge: 140,
};

// Açık temada Kick yeşili beyaz üzerinde okunmaz: koyulaştırılmış yeşil (siyah yazıyla dolgu kontrastı ~6:1)
static BEYAZ: Palet = Palet {
    acik: true,
    vurgu: rgb(0x1F, 0xA8, 0x0A),
    vurgu_koyu: rgb(0x17, 0x7D, 0x08),
    arka_plan: rgb(0xF5, 0xF6, 0xF8),
    panel: rgb(0xFF, 0xFF, 0xFF),
    yuzey: rgb(0xEF, 0xF1, 0xF4),
    yuzey_ust: rgb(0xE1, 0xE4, 0xE8),
    kontrol: rgb(0xE0, 0xE3, 0xE8),
    kontrol_ust: rgb(0xD3, 0xD7, 0xDE),
    kontrol_basili: rgb(0xC5, 0xCA, 0xD3),
    cizgi: rgb(0xDA, 0xDD, 0xE2),
    soluk: rgb(0x5C, 0x64, 0x70),
    metin: rgb(0x14, 0x17, 0x1A),
    uyari: rgb(0x9A, 0x62, 0x00),
    etiket_metin: rgb(0x3D, 0x44, 0x4D),
    golge: 40,
};

static TEMA: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);

fn palet() -> &'static Palet {
    match TEMA.load(std::sync::atomic::Ordering::Relaxed) {
        0 => &AMOLED,
        2 => &BEYAZ,
        _ => &SIYAH,
    }
}

/// Ayarlardaki tema seçiminin küçük önizlemesi için o temanın renkleri: zemin, yüzey, düğme, çizgi, yazı, vurgu
pub fn onizleme_renkleri(t: TemaTuru) -> [Color32; 6] {
    let p = match t {
        TemaTuru::Amoled => &AMOLED,
        TemaTuru::Siyah => &SIYAH,
        TemaTuru::Beyaz => &BEYAZ,
    };
    [p.arka_plan, p.yuzey, p.kontrol_ust, p.cizgi, p.soluk, p.vurgu]
}

/// Kullanıcı adı rengi gibi dışarıdan gelen renkleri zemin üzerinde okunur yap
/// (açık temada çok açık renkler koyulaştırılır, koyu temada çok koyular açılır).
pub fn okunur(renk: Color32) -> Color32 {
    let [r, g, b, _] = renk.to_array();
    let parlaklik = (0.299 * r as f32 + 0.587 * g as f32 + 0.114 * b as f32) / 255.0;
    if palet().acik && parlaklik > 0.55 {
        let k = 0.55 / parlaklik;
        Color32::from_rgb((r as f32 * k) as u8, (g as f32 * k) as u8, (b as f32 * k) as u8)
    } else if !palet().acik && parlaklik < 0.35 {
        renk.lerp_to_gamma(Color32::WHITE, 0.45)
    } else {
        renk
    }
}

macro_rules! renkler {
    ($($ad:ident => $alan:ident),* $(,)?) => {$(
        #[allow(non_snake_case)]
        #[inline]
        pub fn $ad() -> Color32 { palet().$alan }
    )*};
}
renkler! {
    VURGU => vurgu, VURGU_KOYU => vurgu_koyu, ARKA_PLAN => arka_plan, PANEL => panel, YUZEY => yuzey,
    YUZEY_UST => yuzey_ust, KONTROL => kontrol, KONTROL_UST => kontrol_ust, KONTROL_BASILI => kontrol_basili, CIZGI => cizgi, SOLUK => soluk, METIN => metin, UYARI => uyari, ETIKET_METIN => etiket_metin,
}

static INTER_NORMAL: &[u8] = include_bytes!("../../assets/fonts/Inter-Regular.ttf");
static INTER_YARI: &[u8] = include_bytes!("../../assets/fonts/Inter-SemiBold.ttf");
static INTER_KALIN: &[u8] = include_bytes!("../../assets/fonts/Inter-Bold.ttf");
/// Arapça harfler (Inter'de yok): DejaVu Sans'ın yalnızca Arapça blokları (~24 KB)
static ARAPCA_NORMAL: &[u8] = include_bytes!("../../assets/fonts/DejaVuSans-Arabic.ttf");
static ARAPCA_KALIN: &[u8] = include_bytes!("../../assets/fonts/DejaVuSans-Bold-Arabic.ttf");

// Yazı tipi adları bir kez oluşturulur: her karede yüzlerce kez çağrılıyorlar (her seferinde bellek ayrılmasın)
pub fn yari() -> FontFamily {
    static AD: OnceLock<Arc<str>> = OnceLock::new();
    FontFamily::Name(AD.get_or_init(|| "yari".into()).clone())
}
pub fn kalin() -> FontFamily {
    static AD: OnceLock<Arc<str>> = OnceLock::new();
    FontFamily::Name(AD.get_or_init(|| "kalin".into()).clone())
}

/// Yarı kalın metin
pub fn y(metin: impl Into<String>, boyut: f32) -> RichText {
    RichText::new(metin).family(yari()).size(boyut)
}
/// Kalın metin
pub fn k(metin: impl Into<String>, boyut: f32) -> RichText {
    RichText::new(metin).family(kalin()).size(boyut)
}
/// Soluk, küçük metin
pub fn s(metin: impl Into<String>, boyut: f32) -> RichText {
    RichText::new(metin).size(boyut).color(SOLUK())
}

// ---- Birden çok satıra inebilen metin ----
// egui'nin kendi satır bölmesi Arapçada cümleyi sondan başlatır (bkz. localization/rtl.rs); öteki dillerde metin olduğu gibi
// geçer. Uzun metin düz `ui.label` ile değil bunlarla çizilir.

/// Arapça metni bu genişlikte satırlara böl. `ham`: metin mantıksal sırada (dışarıdan gelen metin); değilse arayüz metni.
/// Değişiklik gerekmiyorsa None (Arapça değil ya da tek satıra sığıyor).
fn sarili(ui: &egui::Ui, metin: &str, bicim: &egui::TextFormat, genislik: f32, girinti: f32, ham: bool) -> Option<String> {
    use crate::localization::rtl;
    if !rtl::arapca_var(metin) || !genislik.is_finite() {
        return None;
    }
    // Aynı metin her karede çizilir: bölünmüş hali saklanır (dolunca baştan başlar)
    thread_local!(static ONBELLEK: std::cell::RefCell<std::collections::HashMap<u64, Option<String>>> = Default::default());
    const EN_COK: usize = 512;
    let anahtar = egui::util::hash((metin, &bicim.font_id, genislik.to_bits(), girinti.to_bits(), ui.ctx().pixels_per_point().to_bits(), ham));
    if let Some(s) = ONBELLEK.with_borrow(|o| o.get(&anahtar).cloned()) {
        return s;
    }
    let asil = if ham { Some(metin) } else { rtl::asil(metin) };
    let sonuc = asil.map(|asil| {
        rtl::sar(asil, !ham, girinti > 0.0, |satir, ilk| {
            let is = egui::text::LayoutJob::single_section(satir.to_owned(), egui::TextFormat { line_height: None, ..bicim.clone() });
            ui.fonts_mut(|f| f.layout_job(is)).size().x <= genislik - if ilk { girinti } else { 0.0 }
        })
    });
    let sonuc = sonuc.filter(|s| s != metin);
    ONBELLEK.with_borrow_mut(|o| {
        if o.len() >= EN_COK {
            o.clear();
        }
        o.insert(anahtar, sonuc.clone());
    });
    sonuc
}

fn uzun_etiket(ui: &mut egui::Ui, yazi: RichText, ham: bool) -> egui::Response {
    if !crate::localization::rtl::arapca_var(yazi.text()) {
        return ui.add(egui::Label::new(yazi).wrap());
    }
    let is = egui::WidgetText::from(yazi).into_layout_job(ui.style(), egui::FontSelection::Default, ui.text_valign());
    let mut is = Arc::unwrap_or_clone(is);
    let genislik = ui.available_width();
    // Sarmalayan yatay düzende yazı önceki öğenin yanından başlar (egui'nin `Label`'ı gibi)
    let girinti = if ui.layout().is_horizontal() && ui.layout().main_wrap() { genislik - ui.available_size_before_wrap().x } else { 0.0 };
    if let Some(m) = sarili(ui, &is.text, &is.sections[0].format, genislik, girinti, ham) {
        is = egui::text::LayoutJob::single_section(m, is.sections[0].format.clone());
    }
    ui.add(egui::Label::new(is).wrap())
}

/// Satırlara bölünebilen arayüz metni (`app.m(..)`)
pub fn uzun(ui: &mut egui::Ui, yazi: RichText) -> egui::Response {
    uzun_etiket(ui, yazi, false)
}

/// Satırlara bölünebilen, dışarıdan gelen metin (sohbet mesajı, yayın başlığı, biyografi): mantıksal sırada verilir
pub fn uzun_ham(ui: &mut egui::Ui, yazi: RichText) -> egui::Response {
    uzun_etiket(ui, yazi, true)
}

/// `Painter::layout`'un karşılığı: arayüz metnini verilen genişlikte satırlara bölerek yerleştir
pub fn yerlestir(ui: &egui::Ui, metin: &str, yazi: FontId, renk: Color32, genislik: f32) -> Arc<egui::Galley> {
    let m = sarili(ui, metin, &egui::TextFormat::simple(yazi.clone(), renk), genislik, 0.0, false);
    ui.painter().layout(m.unwrap_or_else(|| metin.to_owned()), yazi, renk, genislik)
}

/// Metni tek satırda, sığmazsa "…" ile kısaltarak yerleştir. `ham`: dışarıdan gelen metin; Arapçaysa görsel sıraya çevrilir ve
/// cümlenin başı sağda olduğu için sol ucu kısalır (arayüz metni zaten görsel sıradadır).
pub fn tek_satir(ui: &egui::Ui, metin: &str, yazi: FontId, renk: Color32, genislik: f32, ham: bool) -> Arc<egui::Galley> {
    let mut arapca = None;
    if ham && crate::localization::rtl::arapca_var(metin) {
        // "…" payı bırakılarak bölünür; ilk satır cümlenin başıdır
        let s = sarili(ui, metin, &egui::TextFormat::simple(yazi.clone(), renk), genislik - yazi.size, 0.0, true);
        arapca = s.map(|s| s.split_once('\n').map(|(ilk, _)| format!("…{ilk}")).unwrap_or(s));
    }
    let mut is = egui::text::LayoutJob::simple_singleline(arapca.unwrap_or_else(|| metin.to_owned()), yazi, renk);
    is.wrap = egui::text::TextWrapping::truncate_at_width(genislik);
    ui.fonts_mut(|f| f.layout_job(is))
}

/// `on_hover_text` için arayüz metni: ipucu balonunun genişliğinde bölünür
pub fn ipucu_metni(ui: &egui::Ui, metin: &str) -> String {
    let bicim = egui::TextFormat::simple(egui::TextStyle::Body.resolve(ui.style()), METIN());
    sarili(ui, metin, &bicim, ui.spacing().tooltip_width, 0.0, false).unwrap_or_else(|| metin.to_owned())
}

fn yazi_tipleri(ctx: &egui::Context) {
    let mut f = egui::FontDefinitions::empty();
    for (ad, veri) in
        [("inter", INTER_NORMAL), ("inter-yari", INTER_YARI), ("inter-kalin", INTER_KALIN), ("arapca", ARAPCA_NORMAL), ("arapca-kalin", ARAPCA_KALIN)]
    {
        f.font_data.insert(ad.into(), Arc::new(egui::FontData::from_static(veri)));
    }
    // Inter'de olmayan Arapça harfler için yedek yazı tipi
    f.families.insert(FontFamily::Proportional, vec!["inter".into(), "arapca".into()]);
    f.families.insert(FontFamily::Monospace, vec!["inter".into(), "arapca".into()]);
    f.families.insert(yari(), vec!["inter-yari".into(), "inter".into(), "arapca-kalin".into()]);
    f.families.insert(kalin(), vec!["inter-kalin".into(), "inter".into(), "arapca-kalin".into()]);
    ctx.set_fonts(f);
}

pub fn uygula(ctx: &egui::Context, tema: TemaTuru) {
    yazi_tipleri(ctx);
    tema_uygula(ctx, tema);
}

/// Temayı değiştir (anında; yazı tiplerine dokunmaz)
pub fn tema_uygula(ctx: &egui::Context, tema: TemaTuru) {
    TEMA.store(tema as u8, std::sync::atomic::Ordering::Relaxed);
    let pl = palet();
    let mut v = if pl.acik { egui::Visuals::light() } else { egui::Visuals::dark() };
    v.panel_fill = PANEL();
    v.window_fill = PANEL();
    v.extreme_bg_color = YUZEY_UST(); // metin kutuları
    v.faint_bg_color = YUZEY();
    v.override_text_color = Some(METIN());
    v.selection.bg_fill = VURGU().linear_multiply(0.30);
    v.selection.stroke = Stroke::new(1.0, VURGU());
    v.hyperlink_color = VURGU();
    v.window_corner_radius = CornerRadius::same(18);
    v.window_stroke = Stroke::new(1.0, CIZGI());
    v.window_shadow = egui::epaint::Shadow { offset: [0, 10], blur: 28, spread: 0, color: Color32::from_black_alpha(pl.golge) };
    v.popup_shadow = egui::epaint::Shadow { offset: [0, 6], blur: 18, spread: 0, color: Color32::from_black_alpha(pl.golge.saturating_sub(20)) };
    v.menu_corner_radius = CornerRadius::same(KOSE_KART as u8);
    for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open, &mut v.widgets.noninteractive] {
        w.corner_radius = CornerRadius::same(KOSE_KUCUK as u8);
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, CIZGI());
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, METIN());
    v.widgets.inactive.weak_bg_fill = KONTROL();
    v.widgets.inactive.bg_fill = YUZEY_UST();
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, METIN());
    v.widgets.hovered.weak_bg_fill = KONTROL_UST();
    v.widgets.hovered.bg_fill = YUZEY_UST();
    v.widgets.hovered.bg_stroke = Stroke::NONE;
    v.widgets.hovered.fg_stroke = Stroke::new(1.5, METIN());
    v.widgets.active.weak_bg_fill = KONTROL_BASILI();
    v.widgets.active.bg_fill = VURGU();
    v.widgets.active.fg_stroke = Stroke::new(1.5, METIN());
    v.widgets.open.weak_bg_fill = KONTROL_UST();
    v.slider_trailing_fill = true;
    // egui varsayılanı Windows'un açık/koyu moduna uyar ve iki ayrı stil tutar. Yalnızca o anki stili değiştirmek,
    // Windows açık moddayken (ör. yeni kurulu sanal makine) ilk karede açık stile geçilince ayarlar penceresinin ve
    // menülerin egui'nin kendi açık renkleriyle çizilmesine yol açıyordu. Sistem modu izlenmez; iki stile de aynı
    // palet yazılır.
    ctx.set_theme(if pl.acik { egui::Theme::Light } else { egui::Theme::Dark });
    ctx.all_styles_mut(|st| {
        st.visuals = v.clone();
        st.animation_time = 0.10;
        st.spacing.item_spacing = egui::vec2(8.0, 8.0);
        st.spacing.button_padding = egui::vec2(12.0, 7.0);
        st.spacing.interact_size.y = 32.0;
        st.spacing.slider_rail_height = 4.0;
        // Kaydırma çubuğu kendi yerini ayırır: yüzen çubuk sağ kenardaki düğme/izleyici sayısı/kartların
        // üstüne biniyordu (Windows ekran görüntüsü, 3 Aralık)
        let mut kaydirma = egui::style::ScrollStyle::solid();
        kaydirma.bar_width = 6.0;
        kaydirma.bar_inner_margin = 2.0;
        kaydirma.bar_outer_margin = 2.0;
        // Ray zemini çizilmez, yalnızca tutamaç görünür
        kaydirma.dormant_background_opacity = 0.0;
        kaydirma.active_background_opacity = 0.0;
        kaydirma.interact_background_opacity = 0.0;
        st.spacing.scroll = kaydirma;
        st.interaction.selectable_labels = false;
        st.text_styles.insert(egui::TextStyle::Body, FontId::proportional(14.0));
        st.text_styles.insert(egui::TextStyle::Button, FontId::new(14.0, yari()));
        st.text_styles.insert(egui::TextStyle::Small, FontId::proportional(12.0));
        st.text_styles.insert(egui::TextStyle::Heading, FontId::new(22.0, kalin()));
    });
}

/// Kaydırma alanı; tutamaç kaydırılırken (tekerlek, dokunmatik yüzey ya da sürükleme) yeşil olur, durunca griye
/// döner. egui tutamacı yalnızca üzerine basılıyken "etkin" (yeşil) boyuyor, tekerlekle kaydırırken gri kalıyordu.
/// Renk yalnızca alanın dış `ui`'sinde (tutamacın çizildiği yer) değişir; içerik özgün stille çizilir. Kimlikler
/// değişmez (kaydırma konumları korunur).
pub fn kaydirma<R>(ui: &mut egui::Ui, alan: egui::ScrollArea, icerik: impl FnOnce(&mut egui::Ui) -> R) -> egui::scroll_area::ScrollAreaOutput<R> {
    const SURE: f64 = 0.7;
    let anahtar = ui.next_auto_id().with("kaydirma_yesil");
    let simdi = ui.input(|i| i.time);
    let son: Option<(egui::Vec2, f64)> = ui.data(|d| d.get_temp(anahtar));
    let aktif = son.is_some_and(|(_, t)| simdi - t < SURE);
    let t = ui.ctx().animate_bool_with_time(anahtar.with("t"), aktif, 0.15);
    let ozgun = ui.style().clone();
    if t > 0.0 {
        let w = &mut ui.visuals_mut().widgets;
        w.inactive.bg_fill = w.inactive.bg_fill.lerp_to_gamma(VURGU(), t);
        w.hovered.bg_fill = w.hovered.bg_fill.lerp_to_gamma(VURGU(), t);
    }
    let ic_stil = ozgun.clone();
    let cikti = alan.show(ui, move |ui| {
        ui.set_style(ic_stil);
        icerik(ui)
    });
    ui.set_style(ozgun);
    // Konum değiştiyse ve imleç alanın üzerindeyse kullanıcı kaydırıyor (sohbetin kendiliğinden aşağı kayması sayılmaz)
    let ofs = cikti.state.clamped_offset();
    let imlec_ustunde = ui.ctx().pointer_hover_pos().is_some_and(|p| cikti.inner_rect.expand2(egui::vec2(16.0, 0.0)).contains(p));
    let yeni = match son {
        Some((o, z)) if (o - ofs).length() < 0.5 || !imlec_ustunde => (ofs, z),
        Some(_) => (ofs, simdi),
        None => (ofs, f64::NEG_INFINITY),
    };
    ui.data_mut(|d| d.insert_temp(anahtar, yeni));
    if simdi - yeni.1 < SURE {
        ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64((SURE - (simdi - yeni.1)).max(0.0) + 0.01));
    }
    cikti
}

/// Aç/kapat anahtarının genişliği
pub const ANAHTAR_G: f32 = 40.0;

/// Aç/kapat anahtarının kapsülü: açıkken yeşil, kapalıyken `kapali` renginde; üzerine gelince topuz hafifçe büyür,
/// basılıyken gideceği yöne doğru uzar
pub fn anahtar_ciz(ui: &egui::Ui, cevap: &egui::Response, merkez: egui::Pos2, acik: bool, kapali: Color32) {
    let k = egui::Rect::from_center_size(merkez, egui::vec2(ANAHTAR_G, 22.0));
    let t = ui.ctx().animate_bool_with_time(cevap.id, acik, 0.14);
    let u = ui.ctx().animate_bool(cevap.id.with("ust"), cevap.hovered());
    // Parlak yeşilin üstünde beyaz topuz seçilmiyor: koyu temada açıkken koyulaşır
    let topuz = if palet().acik { Color32::WHITE } else { Color32::WHITE.lerp_to_gamma(rgb(0x0B, 0x0D, 0x0F), t) };
    let basili = ui.ctx().animate_bool(cevap.id.with("basili"), cevap.is_pointer_button_down_on());
    let yaricap = 7.5 + u;
    let uzama = 5.0 * basili;
    let x = egui::lerp(k.left() + 11.0..=k.right() - 11.0 - uzama, t);
    let topuz_r = egui::Rect::from_min_max(egui::pos2(x - yaricap, k.center().y - yaricap), egui::pos2(x + uzama + yaricap, k.center().y + yaricap));
    ui.painter().rect_filled(k, 11.0, kapali.lerp_to_gamma(VURGU(), t));
    ui.painter().rect_filled(topuz_r, yaricap, topuz);
}

/// Açılır bölüm ve seçim kutusunun oku: kapalıyken aşağı (t=0), açıkken yukarı (t=1) bakar, arada döner
pub fn acilir_ok(p: &egui::Painter, m: egui::Pos2, t: f32, renk: Color32) {
    let don = egui::emath::Rot2::from_angle(std::f32::consts::PI * t);
    let nokta = |x: f32, y: f32| m + don * egui::vec2(x, y);
    p.add(egui::Shape::line(vec![nokta(-4.0, -2.0), nokta(0.0, 2.0), nokta(4.0, -2.0)], Stroke::new(1.6, renk)));
}

/// Klavye odağı halkası (tüm düğmelerde aynı)
pub fn odak_halkasi(p: &egui::Painter, r: egui::Rect, kose: f32, c: &egui::Response) {
    if c.has_focus() {
        p.rect_stroke(r, kose, Stroke::new(2.0, VURGU()), egui::StrokeKind::Inside);
    }
}

/// Düğme zemini: bekleme → fare üstünde yumuşak geçiş → basılı. `secili`: seçili ya da menüsü açık.
pub fn kontrol_zemini(ui: &egui::Ui, c: &egui::Response, secili: bool) -> Color32 {
    let t = ui.ctx().animate_bool(c.id.with("ust"), c.hovered() || secili);
    if c.is_pointer_button_down_on() {
        KONTROL_BASILI()
    } else {
        KONTROL().lerp_to_gamma(KONTROL_UST(), t)
    }
}

/// Yeşil düğmenin zemini: üzerine gelince hafifçe, basılıyken belirgin koyulaşır
pub fn vurgu_zemini(ui: &egui::Ui, c: &egui::Response) -> Color32 {
    let t = ui.ctx().animate_bool(c.id.with("ust"), c.hovered());
    let koyu = if c.is_pointer_button_down_on() { 0.45 } else { 0.22 * t };
    VURGU().lerp_to_gamma(VURGU_KOYU(), koyu)
}

/// Yazılı düğmenin görünüşü. `secili`: menüsü açık; `rozet`: sağdaki sayı (0 = gösterilmez)
#[derive(Default)]
struct DugmeBicimi {
    simge: Option<Ikon>,
    birincil: bool,
    secili: bool,
    rozet: usize,
}

/// Tüm yazılı düğmelerin ortak çizimi: solda isteğe bağlı simge, yazı, sağda isteğe bağlı sayı rozeti
fn dugme_ortak(ui: &mut egui::Ui, h: f32, metin: &str, boyut: f32, bicim: DugmeBicimi) -> egui::Response {
    let DugmeBicimi { simge, birincil, secili, rozet } = bicim;
    let yazi_rengi = if birincil { Color32::BLACK } else { METIN() };
    let kenar = (h * 0.38).round();
    let gal = ui.painter().layout_no_wrap(metin.to_owned(), FontId::new(boyut, yari()), yazi_rengi);
    let rozet_gal = (rozet > 0).then(|| ui.painter().layout_no_wrap(rozet.to_string(), FontId::new(11.5, kalin()), Color32::BLACK));
    let rozet_g = rozet_gal.as_ref().map(|g| (g.size().x + 11.0).max(19.0));
    let simge_g = if simge.is_some() { 26.0 } else { 0.0 };
    let g = 2.0 * kenar + simge_g + gal.size().x + rozet_g.map_or(0.0, |g| g + 8.0);
    let (r, c) = ui.allocate_exact_size(egui::vec2(g, h), egui::Sense::click());
    c.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), metin));
    if ui.is_rect_visible(r) {
        let zemin = if birincil { vurgu_zemini(ui, &c) } else { kontrol_zemini(ui, &c, secili) };
        let kose = (h * 0.32).min(KOSE);
        let p = ui.painter();
        p.rect_filled(r, kose, zemin);
        if birincil && c.has_focus() {
            // Yeşil düğmede yeşil halka görünmez: yazı renginde
            p.rect_stroke(r.shrink(2.0), kose - 2.0, Stroke::new(1.5, Color32::BLACK), egui::StrokeKind::Inside);
        } else {
            odak_halkasi(p, r, kose, &c);
        }
        let mut x = r.left() + kenar;
        if let Some(s) = simge {
            crate::ui::ikon::ciz(p, egui::Rect::from_center_size(egui::pos2(x + 9.0, r.center().y), egui::vec2(18.0, 18.0)), s, yazi_rengi);
            x += simge_g;
        }
        let yazi_g = gal.size().x;
        p.galley(egui::pos2(x, r.center().y - gal.size().y / 2.0), gal, yazi_rengi);
        if let (Some(rg), Some(w)) = (rozet_gal, rozet_g) {
            let rr = egui::Rect::from_min_size(egui::pos2(x + yazi_g + 8.0, r.center().y - 9.5), egui::vec2(w, 19.0));
            p.rect_filled(rr, 9.5, VURGU());
            p.galley(rr.center() - rg.size() / 2.0, rg, Color32::BLACK);
        }
    }
    if c.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    c
}

/// Birincil (yeşil) düğme
pub fn birincil(ui: &mut egui::Ui, metin: &str) -> egui::Response {
    dugme_ortak(ui, 36.0, metin, 14.0, DugmeBicimi { birincil: true, ..Default::default() })
}

/// Dar yerler için birincil düğme (sohbet paneli)
pub fn birincil_kucuk(ui: &mut egui::Ui, metin: &str) -> egui::Response {
    dugme_ortak(ui, 30.0, metin, 13.0, DugmeBicimi { birincil: true, ..Default::default() })
}

/// İkincil düğme
pub fn ikincil(ui: &mut egui::Ui, metin: &str) -> egui::Response {
    dugme_ortak(ui, 34.0, metin, 13.0, DugmeBicimi::default())
}

/// Simgeli araç düğmesi (sırala, filtrele). `acik`: menüsü açık; `rozet`: etkin filtre sayısı (0 = gösterilmez).
pub fn arac_dugmesi(ui: &mut egui::Ui, simge: Ikon, metin: &str, acik: bool, rozet: usize) -> egui::Response {
    dugme_ortak(ui, DUGME_H, metin, 14.0, DugmeBicimi { simge: Some(simge), secili: acik, rozet, ..Default::default() })
}

/// Yalnızca yazıdan oluşan küçük eylem ("Temizle", "Daha fazla"): üzerine gelince belirginleşir
pub fn yazi_dugmesi(ui: &mut egui::Ui, metin: &str, boyut: f32, renk: Color32) -> egui::Response {
    let gal = ui.painter().layout_no_wrap(metin.to_owned(), FontId::new(boyut, yari()), renk);
    let (r, c) = ui.allocate_exact_size(gal.size() + egui::vec2(16.0, 10.0), egui::Sense::click());
    c.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), metin));
    let t = ui.ctx().animate_bool(c.id.with("ust"), c.hovered());
    let p = ui.painter();
    p.rect_filled(r, KOSE_KUCUK, if c.is_pointer_button_down_on() { KONTROL_UST() } else { KONTROL().gamma_multiply(t) });
    odak_halkasi(p, r, KOSE_KUCUK, &c);
    // Yazı düğmenin rengiyle çizilir; soluk yazı üzerine gelince ana metin rengine döner
    let son = if renk == SOLUK() { renk.lerp_to_gamma(METIN(), t) } else { renk };
    p.galley_with_override_text_color(r.center() - gal.size() / 2.0, gal, son);
    if c.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    c
}

/// Açılır menülerin ortak çerçevesi
pub fn menu_cercevesi() -> egui::Frame {
    egui::Frame::new()
        .fill(if palet().acik { PANEL() } else { YUZEY() })
        .stroke(Stroke::new(1.0, CIZGI()))
        .corner_radius(KOSE_KART)
        .inner_margin(egui::Margin::same(6))
        .shadow(egui::epaint::Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(palet().golge) })
}

/// Düğmenin altında açılan menü. `coklu`: seçim yapınca kapanmaz (çoklu seçim, arama kutusu).
pub fn menu<'a>(dugme: &egui::Response, coklu: bool) -> egui::Popup<'a> {
    let kapanma = if coklu { egui::PopupCloseBehavior::CloseOnClickOutside } else { egui::PopupCloseBehavior::CloseOnClick };
    egui::Popup::menu(dugme).align(egui::RectAlign::BOTTOM_END).gap(6.0).frame(menu_cercevesi()).close_behavior(kapanma)
}

/// Menü satırı: solda yazı, seçiliyse sağda onay işareti. `kutulu`: çoklu seçim (sağda hep onay kutusu).
pub fn menu_satiri(ui: &mut egui::Ui, metin: &str, secili: bool, kutulu: bool) -> egui::Response {
    let (r, c) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 36.0), egui::Sense::click());
    c.widget_info(|| egui::WidgetInfo::selected(if kutulu { egui::Role::CheckBox } else { egui::Role::RadioButton }, true, secili, metin));
    if ui.is_rect_visible(r) {
        let p = ui.painter();
        let ustunde = c.hovered() || c.has_focus();
        if c.is_pointer_button_down_on() {
            p.rect_filled(r, KOSE_KUCUK, KONTROL_BASILI());
        } else if ustunde || (secili && !kutulu) {
            p.rect_filled(r, KOSE_KUCUK, if ustunde { KONTROL_UST() } else { KONTROL() });
        }
        odak_halkasi(p, r, KOSE_KUCUK, &c);
        let mut is = egui::text::LayoutJob::simple_singleline(
            metin.to_owned(),
            FontId::new(13.5, if secili { yari() } else { FontFamily::Proportional }),
            if secili || ustunde { METIN() } else { ETIKET_METIN() },
        );
        is.wrap = egui::text::TextWrapping::truncate_at_width(r.width() - 48.0);
        let gal = ui.fonts_mut(|f| f.layout_job(is));
        let p = ui.painter();
        p.galley(egui::pos2(r.left() + 12.0, r.center().y - gal.size().y / 2.0), gal, METIN());
        let k = egui::Rect::from_center_size(egui::pos2(r.right() - 20.0, r.center().y), egui::vec2(18.0, 18.0));
        if kutulu {
            if secili {
                p.rect_filled(k, 5.5, VURGU());
                crate::ui::ikon::ciz(p, k.shrink(2.5), Ikon::Tik, Color32::BLACK);
            } else {
                p.rect_stroke(k, 5.5, Stroke::new(1.5, SOLUK().gamma_multiply(if ustunde { 1.0 } else { 0.6 })), egui::StrokeKind::Inside);
            }
        } else if secili {
            crate::ui::ikon::ciz(p, k, Ikon::Tik, VURGU());
        }
    }
    if c.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    c
}

/// Seçim kutusu (ör. arayüz dili): seçili değer ve aşağı ok; tıklayınca menü açılır. Dönüş: seçilen sıra.
pub fn secim_kutusu(ui: &mut egui::Ui, genislik: f32, ad: &str, secili: usize, secenekler: &[&str]) -> Option<usize> {
    let (r, c) = ui.allocate_exact_size(egui::vec2(genislik, DUGME_H), egui::Sense::click());
    c.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, ad));
    let acik = egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&c));
    let zemin = kontrol_zemini(ui, &c, acik);
    let t = ui.ctx().animate_bool_with_time(c.id.with("ok"), acik, 0.14);
    let p = ui.painter();
    p.rect_filled(r, KOSE, zemin);
    odak_halkasi(p, r, KOSE, &c);
    p.text(
        egui::pos2(r.left() + 14.0, r.center().y),
        egui::Align2::LEFT_CENTER,
        secenekler.get(secili).copied().unwrap_or(""),
        FontId::new(13.5, yari()),
        METIN(),
    );
    acilir_ok(p, egui::pos2(r.right() - 18.0, r.center().y), t, SOLUK().lerp_to_gamma(METIN(), t));
    if c.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let mut yeni = None;
    menu(&c, false).show(|ui| {
        ui.set_width(genislik - 12.0);
        ui.spacing_mut().item_spacing.y = 2.0;
        for (i, s) in secenekler.iter().enumerate() {
            if menu_satiri(ui, s, i == secili, false).clicked() {
                yeni = Some(i);
            }
        }
    });
    yeni
}

/// Arama kutusu: solda büyüteç, odaktayken yeşil kenarlık
pub fn arama_alani(ui: &mut egui::Ui, metin: &mut String, ipucu: &str, genislik: f32) -> egui::Response {
    let (r, zemin) = ui.allocate_exact_size(egui::vec2(genislik, DUGME_H), egui::Sense::click());
    ui.painter().rect_filled(r, KOSE, if zemin.hovered() { KONTROL_UST() } else { KONTROL() });
    let simge = egui::Rect::from_center_size(egui::pos2(r.left() + 20.0, r.center().y), egui::vec2(16.0, 16.0));
    crate::ui::ikon::menu_ikonu(ui.painter(), simge, crate::ui::ikon::MenuIkonu::Ara, SOLUK(), SOLUK());
    let yazi_r = egui::Rect::from_min_max(egui::pos2(r.left() + 36.0, r.top()), egui::pos2(r.right() - 10.0, r.bottom()));
    let mut ic = ui.new_child(egui::UiBuilder::new().max_rect(yazi_r).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let c = ic.add(
        egui::TextEdit::singleline(metin)
            .hint_text(RichText::new(ipucu).color(SOLUK()))
            .frame(egui::Frame::NONE)
            .desired_width(f32::INFINITY)
            .align(egui::Align2::LEFT_CENTER),
    );
    if zemin.clicked() {
        c.request_focus();
    }
    odak_halkasi(ui.painter(), r, KOSE, &c);
    c
}

/// Küçük etiket hapı (kategori, dil). `tiklanir`: üzerine gelince belirginleşir. Yazı `en_cok` genişliğinde "…" ile kısalır.
pub fn etiket_hapi(ui: &mut egui::Ui, metin: &str, en_cok: f32, tiklanir: bool) -> egui::Response {
    let mut is = egui::text::LayoutJob::simple_singleline(metin.to_owned(), FontId::new(12.0, yari()), ETIKET_METIN());
    is.wrap = egui::text::TextWrapping::truncate_at_width((en_cok - 18.0).max(24.0));
    let gal = ui.fonts_mut(|f| f.layout_job(is));
    let (r, c) = ui.allocate_exact_size(egui::vec2(gal.size().x + 18.0, 24.0), if tiklanir { egui::Sense::click() } else { egui::Sense::hover() });
    let ustunde = tiklanir && c.hovered();
    let zemin = if tiklanir { kontrol_zemini(ui, &c, false) } else { KONTROL() };
    let p = ui.painter();
    p.rect_filled(r, 12.0, zemin);
    if tiklanir {
        odak_halkasi(p, r, 12.0, &c);
    }
    p.galley_with_override_text_color(r.center() - gal.size() / 2.0, gal, if ustunde { METIN() } else { ETIKET_METIN() });
    if ustunde {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    c
}

/// Yuvarlak avatar (doku yoksa baş harfli renkli daire)
pub fn avatar_ciz(ui: &egui::Ui, merkez: egui::Pos2, yaricap: f32, doku: Option<&egui::TextureHandle>, ad: &str) {
    let r = egui::Rect::from_center_size(merkez, egui::vec2(yaricap * 2.0, yaricap * 2.0));
    match doku {
        Some(d) => {
            egui::Image::from_texture(egui::load::SizedTexture::from_handle(d)).corner_radius(yaricap).paint_at(ui, r);
        }
        None => {
            let h = ad.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
            let renk = Color32::from_rgb(40 + (h % 120) as u8, 40 + ((h / 7) % 120) as u8, 40 + ((h / 49) % 120) as u8);
            ui.painter().circle_filled(merkez, yaricap, renk);
            let harf: String = ad.chars().next().map(|c| c.to_uppercase().collect()).unwrap_or_default();
            ui.painter().text(merkez, egui::Align2::CENTER_CENTER, harf, FontId::new(yaricap, kalin()), Color32::WHITE);
        }
    }
}

/// Yukarıdan aşağı saydamdan siyaha geçiş (video kontrol çubuğu arkası)
pub fn dikey_gecis(painter: &egui::Painter, rect: egui::Rect, ust: Color32, alt: Color32) {
    let mut m = egui::Mesh::default();
    m.colored_vertex(rect.left_top(), ust);
    m.colored_vertex(rect.right_top(), ust);
    m.colored_vertex(rect.left_bottom(), alt);
    m.colored_vertex(rect.right_bottom(), alt);
    m.add_triangle(0, 1, 2);
    m.add_triangle(1, 3, 2);
    painter.add(egui::Shape::mesh(m));
}

/// `dikey_gecis`, alt köşeleri `kose` yarıçapıyla yuvarlatılmış (yuvarlak köşeli yüzeyin dışına taşmaz)
pub fn dikey_gecis_alt_koseli(painter: &egui::Painter, rect: egui::Rect, ust: Color32, alt: Color32, kose: f32) {
    const DILIM: u32 = 8;
    let kose = kose.clamp(0.0, rect.height().min(rect.width() / 2.0));
    if kose <= 0.0 {
        return dikey_gecis(painter, rect, ust, alt);
    }
    let mut m = egui::Mesh::default();
    let mut satir = |y: f32, iceri: f32| {
        let renk = ust.lerp_to_gamma(alt, (y - rect.top()) / rect.height());
        let i = m.vertices.len() as u32;
        m.colored_vertex(egui::pos2(rect.left() + iceri, y), renk);
        m.colored_vertex(egui::pos2(rect.right() - iceri, y), renk);
        if i > 0 {
            m.add_triangle(i - 2, i - 1, i);
            m.add_triangle(i - 1, i + 1, i);
        }
    };
    satir(rect.top(), 0.0);
    for d in 0..=DILIM {
        let aci = d as f32 / DILIM as f32 * std::f32::consts::FRAC_PI_2;
        satir(rect.bottom() - kose + kose * aci.sin(), kose * (1.0 - aci.cos()));
    }
    painter.add(egui::Shape::mesh(m));
}

/// 81712 -> "81,7 B", 90000 -> "90 B", 950 -> "950"
pub fn kisa_sayi(n: u64) -> String {
    use crate::localization::{aktif_dil, m, Dil, M};
    let (deger, ek) = match n {
        0..=999 => return n.to_string(),
        1_000..=999_999 => (n as f64 / 1_000.0, m(M::Bin)),
        _ => (n as f64 / 1_000_000.0, m(M::Milyon)),
    };
    let s = format!("{deger:.1}");
    let s = s.strip_suffix(".0").unwrap_or(&s);
    let d = aktif_dil();
    let s = if d.ondalik_virgul() { s.replace('.', ",") } else { s.to_string() };
    // İngilizce: "1.3M", "90K"; diğerleri: "1,3 Mn", "90 B", "90 mil"
    match d {
        Dil::English => format!("{s}{ek}"),
        // Arapça metin görsel sırada çizilir: sağdan okununca "90 ألف" olsun diye birim solda
        Dil::Arapca => format!("{ek} {s}"),
        _ => format!("{s} {ek}"),
    }
}

/// Yükleme iskeleti rengi: hafifçe nabız atar (yükleme sürerken yeniden çizim istenir)
pub fn iskelet_rengi(ui: &egui::Ui) -> Color32 {
    let t = ui.input(|i| i.time) as f32;
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
    YUZEY_UST().linear_multiply(0.75 + 0.25 * (t * 3.0).sin())
}

/// Sabit boyutlu iskelet çubuğu (yükleme sırasında yer tutar; içerik gelince yerleşim kaymaz)
pub fn iskelet_cubuk(ui: &mut egui::Ui, genislik: f32, yukseklik: f32) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(genislik.max(8.0), yukseklik), egui::Sense::hover());
    let renk = iskelet_rengi(ui);
    ui.painter().rect_filled(r, yukseklik.min(8.0) / 2.0 + 2.0, renk);
}

/// Yayın yükleme dairesi: incelerek sönen, dönen bir yay ve ortasında gerçek ilerleme yüzdesi. `p`ye çizilir, yer kaplamaz.
/// `zemin`: altında görüntü varsa okunaklı kalması için koyu bir daire konur.
pub fn yukleme_dairesi(ui: &egui::Ui, p: &egui::Painter, merkez: egui::Pos2, cap: f32, y: crate::app::Yukleme, zemin: bool) {
    const DILIM: u32 = 56;
    /// Yayın uzunluğu ve dönüş hızı (tur, tur/sn)
    const UZUNLUK: f32 = 0.62;
    const HIZ: f64 = 1.05;
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(16));
    let kalin = (cap * 0.055).max(2.0) / 2.0;
    let r = cap / 2.0 - kalin;
    if zemin {
        p.circle_filled(merkez, cap / 2.0 + cap * 0.16, Color32::from_black_alpha(150).gamma_multiply(y.opaklik));
    }
    // Sayı 1 turdan küçük tutulur: uzun süre açık kalan uygulamada f32 duyarlığı bozulmasın
    let bas = (ui.input(|i| i.time) * HIZ).fract() as f32;
    let kenar = 1.0 / ui.ctx().pixels_per_point();
    let mut m = egui::Mesh::default();
    for i in 0..=DILIM {
        // 0 = kuyruk (ince, saydam), 1 = baş
        let f = i as f32 / DILIM as f32;
        let yon = egui::Vec2::angled((bas + UZUNLUK * f) * std::f32::consts::TAU);
        let yari_en = kalin * (0.15 + 0.85 * f);
        let renk = VURGU().gamma_multiply(f.powf(0.8) * y.opaklik);
        // Kenarlar yumuşatılır: dıştan içe saydam, dolu, dolu, saydam
        for (uzaklik, renk) in [(yari_en + kenar, Color32::TRANSPARENT), (yari_en, renk), (-yari_en, renk), (-yari_en - kenar, Color32::TRANSPARENT)] {
            m.colored_vertex(merkez + yon * (r + uzaklik), renk);
        }
        if i > 0 {
            let s = i * 4;
            for k in 0..3 {
                m.add_triangle(s + k - 4, s + k - 3, s + k);
                m.add_triangle(s + k - 3, s + k + 1, s + k);
            }
        }
    }
    p.add(egui::Shape::mesh(m));
    // Yuvarlak baş
    p.circle_filled(merkez + egui::Vec2::angled((bas + UZUNLUK) * std::f32::consts::TAU) * r, kalin, VURGU().gamma_multiply(y.opaklik));
    if let Some(n) = y.yuzde {
        let metin = crate::ui::guncelleme::yuzde(u64::from(n), crate::localization::aktif_dil());
        p.text(merkez, egui::Align2::CENTER_CENTER, metin, FontId::new((cap * 0.2).max(11.0), yari()), Color32::WHITE.gamma_multiply(y.opaklik));
    }
}

/// Yükleniyor çarkı. `egui::Spinner` ekranın yenileme hızında (ör. 165 Hz) tüm arayüzü yeniden çizdiriyordu; bu çark
/// 30 kare/sn ister ve gözle aynı akıcılıkta döner.
#[derive(Default)]
pub struct Cark {
    boy: Option<f32>,
    renk: Option<Color32>,
}

impl Cark {
    const ARALIK: std::time::Duration = std::time::Duration::from_millis(33);

    pub fn new() -> Self {
        Self::default()
    }

    pub fn size(mut self, boy: f32) -> Self {
        self.boy = Some(boy);
        self
    }

    pub fn color(mut self, renk: Color32) -> Self {
        self.renk = Some(renk);
        self
    }

    /// Verilen alana çizer; yerleşimde yer kaplamaz
    pub fn paint_at(&self, ui: &egui::Ui, r: egui::Rect) {
        if !ui.is_rect_visible(r) {
            return;
        }
        ui.ctx().request_repaint_after(Self::ARALIK);
        let renk = self.renk.unwrap_or_else(|| ui.visuals().strong_text_color());
        let yaricap = r.height().min(r.width()) * 0.5 - 2.0;
        let n = (yaricap.round() as u32).clamp(8, 128);
        let t = ui.input(|i| i.time);
        let bas = t * std::f64::consts::TAU;
        let yay = 240f64.to_radians() * t.sin();
        let noktalar = (0..n)
            .map(|i| {
                let (s, c) = (bas + yay * f64::from(i) / f64::from(n)).sin_cos();
                r.center() + yaricap * egui::vec2(c as f32, s as f32)
            })
            .collect();
        ui.painter().add(egui::Shape::line(noktalar, Stroke::new(3.0, renk)));
    }
}

impl egui::Widget for Cark {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let boy = self.boy.unwrap_or(ui.spacing().interact_size.y);
        let (r, cevap) = ui.allocate_exact_size(egui::Vec2::splat(boy), egui::Sense::hover());
        cevap.widget_info(|| egui::WidgetInfo::new(egui::Role::ProgressIndicator));
        self.paint_at(ui, r);
        cevap
    }
}

#[cfg(test)]
mod testler {
    #[test]
    fn kisa_sayilar() {
        assert_eq!(super::kisa_sayi(950), "950");
        assert_eq!(super::kisa_sayi(81712), "81,7 B");
        assert_eq!(super::kisa_sayi(90000), "90 B");
        assert_eq!(super::kisa_sayi(1_260_000), "1,3 Mn");
    }

    /// Gerçek yazı tipleriyle: bölünen Arapça metni egui yeniden bölmez (bölerse satır sırası yine bozulur)
    #[test]
    fn arapca_satirlari_egui_yeniden_bolmez() {
        use super::*;
        use crate::localization::{rtl, t, Dil, M};
        let ctx = egui::Context::default();
        yazi_tipleri(&ctx);
        let mut bolunen = 0;
        let mut kare = |ui: &mut egui::Ui| {
            for m in M::TUMU {
                for (yazi, genislik) in [(FontId::proportional(12.5), 330.0), (FontId::new(14.0, yari()), 240.0), (FontId::new(15.0, kalin()), 451.3)] {
                    let metin = t(Dil::Arapca, *m);
                    let g = yerlestir(ui, metin, yazi.clone(), Color32::WHITE, genislik);
                    let satir = g.text().split('\n').count();
                    assert_eq!(g.rows.len(), satir, "{m:?} {genislik}: {:?}", g.text());
                    if satir > metin.split('\n').count() {
                        bolunen += 1;
                        // Cümlenin ilk sözcüğü en üst satırın en sağında
                        let asil = rtl::asil(metin).unwrap();
                        let ilk = rtl::gorsel(asil.split_whitespace().next().unwrap());
                        assert!(g.text().split('\n').next().unwrap().ends_with(&ilk), "{m:?}: {:?}", g.text());
                    } else {
                        assert!(satir > 1 || g.text() == metin, "{m:?}");
                    }
                    // Öteki diller egui'ye olduğu gibi gider
                    let ingilizce = t(Dil::English, *m);
                    assert_eq!(yerlestir(ui, ingilizce, yazi, Color32::WHITE, genislik).text(), ingilizce);
                }
            }
        };
        ctx.run_ui(Default::default(), |ui| kare(ui)).textures_delta.clear();
        assert!(bolunen > 50, "{bolunen}");
    }

    /// Sarmalayan yatay düzende (sohbet: rozet, ad, mesaj) ilk satır önceki öğenin yanından başlar
    #[test]
    fn arapca_sohbet_mesaji_adin_yanindan_baslar() {
        use super::*;
        let ctx = egui::Context::default();
        yazi_tipleri(&ctx);
        let mesaj = "بيت كلب شمس قمر ورد نهر جبل بحر بيت كلب شمس قمر ورد نهر جبل بحر";
        let mut cikti = ctx.run_ui(Default::default(), |ui| {
            ui.set_max_width(180.0);
            for ad_g in [40.0, 100.0, 175.0] {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(4.0, 1.0);
                    let (ad, _) = ui.allocate_exact_size(egui::vec2(ad_g, 18.0), egui::Sense::hover());
                    let c = uzun_ham(ui, RichText::new(mesaj).size(13.5));
                    assert!(c.rect.right() <= ui.max_rect().right() + 1.0, "{ad_g}: {:?}", c.rect);
                    assert!(c.rect.bottom() > ad.bottom() + 20.0, "{ad_g}: {:?}", c.rect);
                });
            }
        });
        cikti.textures_delta.clear();
    }
}
