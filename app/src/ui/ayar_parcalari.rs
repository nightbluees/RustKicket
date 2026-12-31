//! Ayarlar panelinin yapı taşları: grup, satır, seçenek, açılır bölüm, adımlayıcı, kaydırıcı, metin alanı ve dipnot.
//! Bütün sekmeler yalnızca bunlardan kurulur; ölçü, köşe ve boşluklar tek yerde durur.
//!
//! Kural: ilgili ayarlar tek bir `grup` içinde alt alta `satir`lardır. Simge sütunu (solda) ve denetim sütunu (sağda)
//! her satırda aynı hizadadır; satırların arasını ince çizgi ayırır.

use crate::ui::ikon::{self, Ikon};
use crate::ui::tema::{
    self, odak_halkasi, uzun, y, yari, yerlestir, ANAHTAR_G, CIZGI, ETIKET_METIN, KONTROL, KONTROL_BASILI, KONTROL_UST, KOSE, KOSE_KART, KOSE_KUCUK, METIN,
    SOLUK, VURGU, YUZEY, YUZEY_UST,
};
use eframe::egui::{self, pos2, vec2, FontId, Rect, Sense, Stroke};

/// Satırın yan / üst-alt iç boşluğu
const YAN: f32 = 16.0;
const DIKEY: f32 = 13.0;
/// Satır simgesi ve simgeyle yazının arası; yazı sütunu buradan başlar
const SIMGE: f32 = 20.0;
const SIMGE_ARASI: f32 = 14.0;
/// Yazı sütununun grubun sol kenarına uzaklığı
pub const YAZI_X: f32 = YAN + SIMGE + SIMGE_ARASI;
/// Bölümlerin arası ve bölüm başlığının altı
const BOLUM_UST: f32 = 24.0;
const BOLUM_ALT: i8 = 8;
const AD_YAZI: f32 = 13.5;
const ACIKLAMA_YAZI: f32 = 12.5;

/// İkincil (açıklama) metin rengi: SOLUK'tan biraz daha okunaklı, ama ana metinden belirgin biçimde geri planda.
/// Üç temada da çalışır (koyu temada açılır, açık temada koyulaşır).
pub fn ikincil_renk() -> egui::Color32 {
    SOLUK().lerp_to_gamma(METIN(), 0.22)
}

/// Bulunduğu alanın en üstünde miyiz (ilk bölümün üstüne boşluk, ilk satırın üstüne çizgi konmaz)
fn en_ustte(ui: &egui::Ui) -> bool {
    ui.cursor().min.y - ui.max_rect().min.y < 1.0
}

fn el_imleci(ui: &egui::Ui, c: &egui::Response) {
    if c.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}

/// Bölüm başlığı: küçük, ikincil renkte
pub fn bolum(ui: &mut egui::Ui, baslik: &str) {
    if !en_ustte(ui) {
        ui.add_space(BOLUM_UST);
    }
    egui::Frame::new().inner_margin(egui::Margin { left: 4, right: 4, top: 0, bottom: BOLUM_ALT }).show(ui, |ui| {
        ui.label(y(baslik, 12.5).color(ikincil_renk()));
    });
}

/// Bölüm başlığı olmayan iki grubun arası
pub const GRUP_ARASI: f32 = 12.0;

/// İlgili satırları tek yüzeyde toplayan kutu
pub fn grup<R>(ui: &mut egui::Ui, icerik: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .fill(YUZEY())
        .stroke(Stroke::new(1.0, CIZGI()))
        .corner_radius(KOSE_KART)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().item_spacing.y = 0.0;
            icerik(ui)
        })
        .inner
}

/// Grubun içinde, satırların yazı sütunuyla hizalı serbest alan (kaydırıcı, form)
pub fn ic_alan<R>(ui: &mut egui::Ui, sol: f32, icerik: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .inner_margin(egui::Margin { left: sol as i8, right: YAN as i8, top: 2, bottom: 16 })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            icerik(ui)
        })
        .inner
}

/// Grubun altındaki kısa not
pub fn dipnot(ui: &mut egui::Ui, metin: &str) {
    ui.add_space(8.0);
    not(ui, metin);
}

/// Bölüm başlığının altında tek başına duran not
pub fn not(ui: &mut egui::Ui, metin: &str) {
    egui::Frame::new().inner_margin(egui::Margin::symmetric(4, 0)).show(ui, |ui| {
        uzun(ui, egui::RichText::new(metin).color(SOLUK()).size(12.0));
    });
}

/// Satırın solunda ne var
pub enum Bas<'a> {
    Simge(Ikon),
    /// Tek seçimlik liste: içi dolu/boş yuvarlak
    Secim(bool),
    /// Hesap: baş harfli avatar
    Avatar(&'a str),
}

/// Grubun bir satırı: solda simge, ortada ad ve açıklama, sağda `kontrol_g` genişliğinde denetim alanı.
/// `tiklanir`: satırın tamamı tek denetimdir. Dönüş: satırın yanıtı ve denetim alanı.
pub fn satir(ui: &mut egui::Ui, bas: Bas, ad: &str, metin: &str, kontrol_g: f32, tiklanir: bool) -> (egui::Response, Rect) {
    let ilk = en_ustte(ui);
    let w = ui.available_width();
    let kontrol_yeri = if kontrol_g > 0.0 { kontrol_g + 20.0 } else { 0.0 };
    let yazi_g = (w - YAZI_X - YAN - kontrol_yeri).max(80.0);
    let ad_gal = yerlestir(ui, ad, FontId::new(AD_YAZI, yari()), METIN(), yazi_g);
    let metin_gal = (!metin.is_empty()).then(|| yerlestir(ui, metin, FontId::proportional(ACIKLAMA_YAZI), ikincil_renk(), yazi_g));
    let ad_h = ad_gal.size().y;
    let yazi_h = ad_h + metin_gal.as_ref().map_or(0.0, |g| g.size().y + 3.0);
    // Düğmeli satır düğmeden, tek satırlık satır rahat tıklanacak boydan alçak olmaz
    let h = (yazi_h + 2.0 * DIKEY).max(if kontrol_g > 0.0 { 56.0 } else { 46.0 }).round();
    let (r, c) = ui.allocate_exact_size(vec2(w, h), if tiklanir { Sense::click() } else { Sense::hover() });
    if !ui.is_rect_visible(r) {
        return (c, Rect::from_min_max(pos2(r.right() - YAN - kontrol_g, r.top()), pos2(r.right() - YAN, r.bottom())));
    }
    let p = ui.painter();
    if !ilk {
        p.hline(r.left() + YAZI_X..=r.right() - YAN, r.top(), Stroke::new(1.0, CIZGI()));
    }
    let t = if tiklanir { ui.ctx().animate_bool(c.id.with("satir_ust"), c.hovered()) } else { 0.0 };
    if tiklanir {
        let ic = r.shrink2(vec2(5.0, 5.0));
        let basili = c.is_pointer_button_down_on();
        if let Bas::Secim(true) = bas {
            p.rect_filled(ic, KOSE_KUCUK, VURGU().gamma_multiply(0.09 + 0.04 * t));
        } else if basili || t > 0.0 {
            p.rect_filled(ic, KOSE_KUCUK, KONTROL().gamma_multiply(if basili { 1.0 } else { 0.6 * t }));
        }
        odak_halkasi(p, ic, KOSE_KUCUK, &c);
        el_imleci(ui, &c);
    }
    // Yazı bloğu satırın ortasında; simge birden çok satırlık açıklamada adın hizasında kalır
    let ust = r.center().y - yazi_h / 2.0;
    let x = r.left() + YAZI_X;
    let tek = metin_gal.as_ref().is_none_or(|g| g.rows.len() <= 1);
    let simge_m = pos2(r.left() + YAN + SIMGE / 2.0, if tek { r.center().y } else { ust + ad_h / 2.0 + 1.0 });
    match bas {
        Bas::Simge(s) => ikon::ciz(p, Rect::from_center_size(simge_m, vec2(SIMGE, SIMGE)), s, ikincil_renk().lerp_to_gamma(METIN(), 0.35 + 0.65 * t)),
        Bas::Secim(secili) => secim_noktasi(ui, &c, simge_m, secili),
        Bas::Avatar(ad) => tema::avatar_ciz(ui, pos2(simge_m.x, r.center().y), 15.0, None, ad),
    }
    p.galley(pos2(x, ust), ad_gal, METIN());
    if let Some(g) = metin_gal {
        p.galley(pos2(x, ust + ad_h + 3.0), g, ikincil_renk());
    }
    (c, Rect::from_min_max(pos2(r.right() - YAN - kontrol_g, r.top()), pos2(r.right() - YAN, r.bottom())))
}

/// Tek seçimlik listenin yuvarlağı: seçilince içi yumuşakça dolar
pub fn secim_noktasi(ui: &egui::Ui, c: &egui::Response, m: egui::Pos2, secili: bool) {
    let t = ui.ctx().animate_bool_with_time(c.id.with("nokta"), secili, 0.14);
    let u = ui.ctx().animate_bool(c.id.with("nokta_ust"), c.hovered());
    let p = ui.painter();
    p.circle_stroke(m, 8.0, Stroke::new(1.5, SOLUK().gamma_multiply(0.7 + 0.3 * u).lerp_to_gamma(VURGU(), t)));
    if t > 0.0 {
        p.circle_filled(m, 4.5 * t, VURGU());
    }
}

/// Tek seçimlik listenin satırı (oynatma modu, gecikme): ad ve seçeneğin kendi açıklaması. Tıklandıysa true.
pub fn secenek(ui: &mut egui::Ui, ad: &str, metin: &str, secili: bool) -> bool {
    let (c, _) = satir(ui, Bas::Secim(secili), ad, metin, 0.0, true);
    c.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, secili, ad));
    c.clicked()
}

/// Aç/kapat ayarı: satırın tamamı tıklanır (fare, Boşluk/Enter)
pub fn anahtar(ui: &mut egui::Ui, simge: Ikon, ad: &str, metin: &str, acik: &mut bool) {
    let (c, yer) = satir(ui, Bas::Simge(simge), ad, metin, ANAHTAR_G, true);
    if c.clicked() {
        *acik = !*acik;
    }
    let durum = *acik;
    c.widget_info(|| egui::WidgetInfo::selected(egui::Role::Switch, true, durum, ad));
    tema::anahtar_ciz(ui, &c, yer.center(), durum, SOLUK().gamma_multiply(0.55));
}

/// Satırın denetim alanına (sağda, dikeyde ortada) düğme ya da seçim kutusu yerleştirir
pub fn denetim<R>(ui: &mut egui::Ui, yer: Rect, icerik: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let mut ic = ui.new_child(egui::UiBuilder::new().max_rect(yer).layout(egui::Layout::right_to_left(egui::Align::Center)));
    icerik(&mut ic)
}

/// Sağında tek düğme olan satır. Tıklandıysa true.
pub fn dugmeli(ui: &mut egui::Ui, bas: Bas, ad: &str, metin: &str, dugme: &str, birincil: bool) -> bool {
    let (yazi, kenar) = if birincil { (14.0, 28.0) } else { (13.0, 26.0) };
    let g = ui.painter().layout_no_wrap(dugme.to_owned(), FontId::new(yazi, yari()), METIN()).size().x + kenar;
    let (_, yer) = satir(ui, bas, ad, metin, g, false);
    denetim(ui, yer, |ui| if birincil { tema::birincil(ui, dugme) } else { tema::ikincil(ui, dugme) }).clicked()
}

/// Klavye tuşu görünümü: kenarlı kutu, altında tuşun kalınlığı
const TUS_H: f32 = 28.0;
const TUS_ARASI: f32 = 6.0;

/// Kısayol satırı: solda ne yaptığı, sağda tuşlar (birden çoksa hepsi aynı işi yapar)
pub fn kisayol(ui: &mut egui::Ui, simge: Ikon, ad: &str, metin: &str, tuslar: &[&str]) {
    let yazilar: Vec<_> = tuslar.iter().map(|t| ui.painter().layout_no_wrap((*t).to_owned(), FontId::new(12.5, yari()), METIN())).collect();
    let en = |g: &std::sync::Arc<egui::Galley>| (g.size().x + 20.0).max(TUS_H + 4.0);
    let toplam = yazilar.iter().map(en).sum::<f32>() + TUS_ARASI * (yazilar.len().max(1) - 1) as f32;
    let (c, yer) = satir(ui, Bas::Simge(simge), ad, metin, toplam, false);
    c.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, format!("{ad}: {}", tuslar.join(", "))));
    if !ui.is_rect_visible(c.rect) {
        return;
    }
    let p = ui.painter();
    let mut x = yer.left();
    for g in yazilar {
        let r = Rect::from_min_size(pos2(x, yer.center().y - TUS_H / 2.0), vec2(en(&g), TUS_H));
        p.rect_filled(r, 7.0, KONTROL_BASILI());
        let ust = Rect::from_min_max(r.min, r.max - vec2(0.0, 2.5));
        p.rect(ust, 7.0, KONTROL(), Stroke::new(1.0, KONTROL_UST()), egui::StrokeKind::Inside);
        p.galley(ust.center() - g.size() / 2.0, g, METIN());
        x = r.right() + TUS_ARASI;
    }
}

/// Sağa yukarı bakan ok: tarayıcıda açılır
pub fn dis_ok(p: &egui::Painter, m: egui::Pos2, renk: egui::Color32) {
    let st = Stroke::new(1.4, renk);
    let d = 3.6;
    p.line_segment([m + vec2(-d, d), m + vec2(d, -d)], st);
    p.add(egui::Shape::line(vec![m + vec2(-d * 0.7, -d), m + vec2(d, -d), m + vec2(d, d * 0.7)], st));
}

/// Tıklanan tek satır (bağlantı, kopyala). `dis`: tarayıcıda açılır → sağda çapraz ok
pub fn eylem(ui: &mut egui::Ui, simge: Ikon, ad: &str, dis: bool) -> egui::Response {
    let (c, yer) = satir(ui, Bas::Simge(simge), ad, "", 0.0, true);
    c.widget_info(|| egui::WidgetInfo::labeled(if dis { egui::Role::Link } else { egui::Role::Button }, true, ad));
    if dis {
        let t = ui.ctx().animate_bool(c.id.with("satir_ust"), c.hovered());
        dis_ok(ui.painter(), yer.right_center() - vec2(6.0, 0.0), SOLUK().lerp_to_gamma(METIN(), t));
    }
    c
}

/// Açılıp kapanan bölümün başlık satırı; durum oturum boyunca hatırlanır. Dönüş: açık mı.
pub fn acilir(ui: &mut egui::Ui, id: &str, bas_acik: bool, simge: Ikon, ad: &str, metin: &str) -> bool {
    let id = egui::Id::unique(id);
    let mut acik = ui.data(|d| d.get_temp(id)).unwrap_or(bas_acik);
    let (c, yer) = satir(ui, Bas::Simge(simge), ad, metin, 16.0, true);
    if c.clicked() {
        acik = !acik;
        ui.data_mut(|d| d.insert_temp(id, acik));
    }
    c.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, acik, ad));
    let t = ui.ctx().animate_bool_with_time(c.id.with("ok"), acik, 0.14);
    tema::acilir_ok(ui.painter(), yer.center(), t, ikincil_renk());
    acik
}

/// Küçük etiket hapı (durum/özellik rozeti)
pub fn cip(ui: &mut egui::Ui, simge: Option<Ikon>, metin: &str, vurgulu: bool) {
    let (zemin, renk) = if vurgulu { (VURGU().gamma_multiply(0.16), VURGU()) } else { (YUZEY_UST(), ETIKET_METIN()) };
    let gal = ui.painter().layout_no_wrap(metin.to_owned(), FontId::new(11.5, yari()), renk);
    let bas = if simge.is_some() { 18.0 } else { 0.0 };
    let (r, _) = ui.allocate_exact_size(vec2(gal.size().x + 20.0 + bas, 24.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 12.0, zemin);
    if let Some(s) = simge {
        ikon::ciz(p, Rect::from_center_size(pos2(r.left() + 16.0, r.center().y), vec2(13.0, 13.0)), s, VURGU());
    }
    p.galley(pos2(r.left() + 10.0 + bas, r.center().y - gal.size().y / 2.0), gal, renk);
}

/// Adımlayıcının genişliği
pub const ADIM_G: f32 = 132.0;

/// Adımlayıcı: tek parça kutuda −, değer, +. Dönüş: basılan yön (−1 / +1).
pub fn adimlayici(ui: &mut egui::Ui, deger: &str, azalt: (&str, bool), artir: (&str, bool)) -> Option<i32> {
    let (r, _) = ui.allocate_exact_size(vec2(ADIM_G, 34.0), Sense::hover());
    ui.painter().rect_filled(r, KOSE, KONTROL());
    let mut sonuc = None;
    for (yon, (ad, etkin)) in [(-1, azalt), (1, artir)] {
        let x = if yon < 0 { r.left() + 17.0 } else { r.right() - 17.0 };
        let d = Rect::from_center_size(pos2(x, r.center().y), vec2(34.0, 34.0));
        let c = ui.interact(d, ui.scope_id().with(("adim", yon)), if etkin { Sense::click() } else { Sense::hover() });
        c.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, etkin, ad));
        let t = ui.ctx().animate_bool(c.id.with("ust"), etkin && c.hovered());
        let p = ui.painter();
        let ic = d.shrink(3.0);
        if etkin && c.is_pointer_button_down_on() {
            p.rect_filled(ic, KOSE_KUCUK, KONTROL_BASILI());
        } else if t > 0.0 {
            p.rect_filled(ic, KOSE_KUCUK, KONTROL_UST().gamma_multiply(t));
        }
        odak_halkasi(p, ic, KOSE_KUCUK, &c);
        let st = Stroke::new(1.6, if etkin { METIN() } else { SOLUK().gamma_multiply(0.5) });
        p.hline(x - 5.0..=x + 5.0, d.center().y, st);
        if yon > 0 {
            p.vline(x, d.center().y - 5.0..=d.center().y + 5.0, st);
        }
        if etkin {
            el_imleci(ui, &c);
        }
        if c.on_hover_text(ad).clicked() {
            sonuc = Some(yon);
        }
    }
    ui.painter().text(r.center(), egui::Align2::CENTER_CENTER, deger, FontId::new(13.5, yari()), METIN());
    sonuc
}

/// Ayarlar panelindeki kaydırıcının değer aralığı ve adımı
pub struct Aralik {
    pub en_az: f32,
    pub en_cok: f32,
    pub adim: f32,
}

/// Kaydırıcı: ince ray, dolu kısmı yeşil. Klavyede sol/sağ ok bir adım götürür. Değer sürüklenirken UYGULANMAZ, yalnızca
/// gösterge değişir (o anki değer `taslak_id` ile geçici bellekte durur); bırakınca döner. `etiketler`: rayın altında
/// değer ve adı, tıklanınca o değere gider.
pub fn kaydirici(ui: &mut egui::Ui, taslak_id: egui::Id, ad: &str, deger: f32, aralik: &Aralik, etiketler: &[(f32, &str)]) -> Option<f32> {
    let Aralik { en_az, en_cok, adim } = *aralik;
    let yuvarla = |v: f32| (((v - en_az) / adim).round() * adim + en_az).clamp(en_az, en_cok);
    let mut yeni = None;
    let w = ui.available_width();
    let (r, c) = ui.allocate_exact_size(vec2(w, 26.0), Sense::click_and_drag());

    let taslak: Option<f32> = ui.data(|d| d.get_temp(taslak_id));
    // Tutamaç uçta da alanın içinde kalsın
    let (sol, sag) = (r.left() + 9.0, r.right() - 9.0);
    let x_bul = |v: f32| sol + (v - en_az) / (en_cok - en_az) * (sag - sol);
    let fare = c.interact_pointer_pos().map(|p| yuvarla(en_az + ((p.x - sol) / (sag - sol)).clamp(0.0, 1.0) * (en_cok - en_az)));
    if c.drag_stopped() {
        yeni = taslak;
        ui.data_mut(|d| d.remove::<f32>(taslak_id));
    } else if c.clicked() {
        yeni = fare;
    } else if let (true, Some(v)) = (c.dragged(), fare) {
        ui.data_mut(|d| d.insert_temp(taslak_id, v));
    }
    if c.clicked() || c.drag_started() {
        // Fareyle seçilen değer oklarla ince ayarlanabilsin
        c.request_focus();
    }
    if c.has_focus() {
        // Oklar odağı başka öğeye taşımasın
        ui.memory_mut(|m| m.set_focus_lock_filter(c.id, egui::EventFilter { horizontal_arrows: true, ..Default::default() }));
        let yon = ui.input(|i| i.key_pressed(egui::Key::ArrowRight) as i32 - i.key_pressed(egui::Key::ArrowLeft) as i32);
        if yon != 0 {
            yeni = Some(yuvarla(deger + yon as f32 * adim));
        }
    }
    let goster = yeni.or(if c.dragged() { fare } else { None }).unwrap_or(deger);
    c.widget_info(|| egui::WidgetInfo::slider(true, f64::from(goster), ad));
    if c.hovered() || c.dragged() {
        ui.ctx().set_cursor_icon(if c.dragged() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::PointingHand });
    }
    let p = ui.painter();
    let (cy, kx) = (r.center().y, x_bul(goster));
    let ray = |a: f32, b: f32| Rect::from_min_max(pos2(a, cy - 2.0), pos2(b, cy + 2.0));
    p.rect_filled(ray(sol, sag), 2.0, KONTROL_UST());
    p.rect_filled(ray(sol, kx), 2.0, VURGU());
    let t = ui.ctx().animate_bool(c.id.with("ust"), c.hovered() || c.dragged() || c.has_focus());
    if t > 0.0 {
        p.circle_filled(pos2(kx, cy), 8.0 + 6.0 * t, VURGU().gamma_multiply(0.18 * t));
    }
    p.circle_filled(pos2(kx, cy), 8.0, VURGU());
    p.circle_stroke(pos2(kx, cy), 9.0, Stroke::new(2.0, YUZEY()));

    let (lr, _) = ui.allocate_exact_size(vec2(w, 18.0), Sense::hover());
    for (i, (v, metin)) in etiketler.iter().enumerate() {
        let x = x_bul(*v);
        let secili = (goster - v).abs() < adim / 2.0;
        let gal = ui.painter().layout_no_wrap((*metin).to_owned(), FontId::new(11.5, yari()), METIN());
        let sol_x = (x - gal.size().x / 2.0).clamp(lr.left(), (lr.right() - gal.size().x).max(lr.left()));
        let yer = Rect::from_min_size(pos2(sol_x, lr.center().y - gal.size().y / 2.0), gal.size());
        let e = ui.interact(yer.expand2(vec2(8.0, 3.0)), taslak_id.with(i), Sense::click());
        e.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, secili, *metin));
        odak_halkasi(ui.painter(), e.rect, 6.0, &e);
        el_imleci(ui, &e);
        let renk = if secili || e.hovered() { METIN() } else { SOLUK() };
        ui.painter().galley_with_override_text_color(yer.min, gal, renk);
        if e.clicked() {
            yeni = Some(*v);
        }
    }
    yeni
}

/// Etiketi üstünde duran metin kutusu. `gizli`: yazılan görünmez.
pub fn metin_alani(ui: &mut egui::Ui, etiket: &str, metin: &mut String, ipucu: &str, gizli: bool) {
    ui.label(y(etiket, 12.5).color(ikincil_renk()));
    ui.add_space(5.0);
    let (r, zemin) = ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
    ui.painter().rect_filled(r, KOSE, if zemin.hovered() { KONTROL_UST() } else { KONTROL() });
    let mut ic = ui.new_child(egui::UiBuilder::new().max_rect(r.shrink2(vec2(12.0, 0.0))).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let c = ic.add(
        egui::TextEdit::singleline(metin)
            .password(gizli)
            .hint_text(egui::RichText::new(ipucu).color(SOLUK()))
            .frame(egui::Frame::NONE)
            .desired_width(f32::INFINITY)
            .align(egui::Align2::LEFT_CENTER),
    );
    if zemin.clicked() {
        c.request_focus();
    }
    odak_halkasi(ui.painter(), r, KOSE, &c);
    ui.add_space(12.0);
}
