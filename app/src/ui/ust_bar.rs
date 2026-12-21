//! Üst menü: solda logo ve panel düğmesi, ortada Ana Sayfa · Takip Edilenler ·
//! Gözat · Ara, sağda yenile, ayarlar ve hesap. Dar pencerede ortadaki öğelerin yazıları gizlenir,
//! simgeleri kalır. "Ara"ya basınca arama kutusu menü öğelerinin yerine açılır.

use crate::app::{GozatSekme, Sayfa, Uygulama};
use crate::localization::M;
use crate::ui::ikon::{self, Ikon, MenuIkonu};
use crate::ui::tema::{self, ARKA_PLAN, CIZGI, SOLUK, VURGU};
use eframe::egui;

pub fn goster(app: &mut Uygulama, ui: &mut egui::Ui) {
    let cerceve = egui::Frame::new().fill(ARKA_PLAN()).inner_margin(egui::Margin { left: 18, right: 14, top: 0, bottom: 0 });
    egui::Panel::top("ust_bar").exact_size(YUKSEKLIK).frame(cerceve).show(ui, |ui| {
        app.isik_yeri_ayir(ui);
        let tam = ui.max_rect();
        let (mut sol_son, mut sag_bas) = (tam.left(), tam.right());
        ui.horizontal_centered(|ui| {
            let logo = ui.add(egui::Label::new(tema::k("Rust", 21.0)).sense(egui::Sense::click()));
            ui.add_space(-ui.spacing().item_spacing.x);
            let logo2 = ui.add(egui::Label::new(tema::k("Kicket", 21.0).color(VURGU())).sense(egui::Sense::click()));
            if logo.hovered() || logo2.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if logo.clicked() || logo2.clicked() {
                app.gozata_git(GozatSekme::Canli);
            }
            let ipucu = if app.ayarlar.sol_panel_acik { app.m(M::PaneliDaralt) } else { app.m(M::PaneliGenislet) };
            let c = ikon::dugme(ui, Ikon::Menu, 36.0, ipucu);
            sol_son = c.rect.right();
            if c.clicked() {
                app.ayarlar.sol_panel_acik = !app.ayarlar.sol_panel_acik;
                app.ayarlari_kaydet_sessiz();
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                match app.oturum_kullanici.clone() {
                    Some(ad) => {
                        let gal = ui.painter().layout_no_wrap(ad.clone(), egui::FontId::new(13.5, tema::yari()), tema::METIN());
                        let (r, cevap) = ui.allocate_exact_size(egui::vec2(gal.size().x + 50.0, 36.0), egui::Sense::click());
                        let zemin = tema::kontrol_zemini(ui, &cevap, false);
                        ui.painter().rect_filled(r, KOSE, zemin);
                        tema::odak_halkasi(ui.painter(), r, KOSE, &cevap);
                        if cevap.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        tema::avatar_ciz(ui, egui::pos2(r.left() + 19.0, r.center().y), 12.0, None, &ad);
                        ui.painter().galley(egui::pos2(r.left() + 38.0, r.center().y - gal.size().y / 2.0), gal, tema::METIN());
                        let cevap = cevap.on_hover_text(app.m(M::HesapKick));
                        hesap_menusu(app, &cevap);
                    }
                    None if !app.giris_bekleniyor && !app.ayarlar.hesaplar.is_empty() => {
                        // Oturum kapalı ama kayıtlı hesaplar var: giriş düğmesi hesap menüsünü açar
                        let cevap = tema::birincil(ui, app.m(M::GirisYapKisa));
                        hesap_menusu(app, &cevap);
                    }
                    None => {
                        if app.giris_bekleniyor {
                            let c = ui.add(egui::Spinner::new()).interact(egui::Sense::click()).on_hover_text(app.m(M::GirisTekrarAc));
                            if c.hovered() {
                                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                            }
                            if c.clicked() {
                                app.giris_yap();
                            }
                        } else if tema::birincil(ui, app.m(M::GirisYapKisa)).clicked() {
                            app.giris_yap();
                        }
                    }
                }
                if ikon::dugme(ui, Ikon::Ayar, 36.0, app.m(M::Ayarlar)).clicked() {
                    app.ayarlar_acik = true;
                }
                // Ana sayfanın (Gözat) yenile düğmesi: Ayarlar'ın hemen solunda
                if app.sayfa == Sayfa::Kesfet {
                    ui.add_space(2.0);
                    if ikon::yenile_dugmesi(ui, 36.0, app.gozat_yukleniyor(), app.m(M::Yenile)).clicked() {
                        app.yayinlari_yenile();
                    }
                } else if app.sayfa == Sayfa::Takip && (app.kick_listesi_var() || !app.yerel.liste.is_empty()) {
                    ui.add_space(2.0);
                    let yukleniyor = app.takip_yukleniyor || app.takip_cekiliyor || app.yerel_yukleniyor;
                    if ikon::yenile_dugmesi(ui, 36.0, yukleniyor, app.m(M::Yenile)).clicked() {
                        // Elle yenileme: Kick takipleri (girişliyse) ve yerel favoriler (tek toplu istek)
                        if app.kick_listesi_var() {
                            app.takip_yenile();
                        }
                        app.yerel_yenile();
                    }
                }
                sag_bas = ui.min_rect().left();
            });
        });
        let alan = egui::Rect::from_min_max(egui::pos2(sol_son + 16.0, tam.top()), egui::pos2(sag_bas - 16.0, tam.bottom()));
        if app.arama_acik {
            arama_kutusu(app, ui, tam.center(), alan);
        } else {
            menu_ogeleri(app, ui, tam.center(), alan);
        }
    });
}

// Ölçüler: 14 pt yazı, 20'lik simge, öğe içi 12, öğeler arası 16 (yalnızca simgeyken 4)
const YUKSEKLIK: f32 = 64.0;
const OGE_H: f32 = 44.0;
const OGE_IC: f32 = 12.0;
const SIMGE: f32 = 20.0;
const SIMGE_YAZI: f32 = 7.0;
const KOSE: f32 = tema::KOSE;

/// Ortalanmış menü: yazılar yalnızca pencerenin ortasında, yandaki düğmelere değmeden sığıyorsa gösterilir
fn menu_ogeleri(app: &mut Uygulama, ui: &mut egui::Ui, merkez: egui::Pos2, alan: egui::Rect) {
    let gozatta = app.sayfa == Sayfa::Kesfet;
    let canli = app.sekme == GozatSekme::Canli && app.kategori_secili.is_none();
    let ogeler = [
        (MenuIkonu::Ev, M::AnaSayfa, gozatta && canli),
        (MenuIkonu::Kalp, M::TakipEdilenler, app.sayfa == Sayfa::Takip),
        (MenuIkonu::Gozat, M::Gozat, gozatta && !canli),
        (MenuIkonu::Ara, M::Ara, false),
    ];
    let yazi = egui::FontId::new(14.0, tema::yari());
    let galeriler = ogeler.map(|(_, ad, _)| ui.painter().layout_no_wrap(app.m(ad).to_owned(), yazi.clone(), tema::METIN()));
    // "Ara" her zaman yalnızca simgedir
    let yazisi_var = |i: usize, yazili: bool| yazili && ogeler[i].0 != MenuIkonu::Ara;
    let genislik = |i: usize, yazili: bool| if yazisi_var(i, yazili) { 2.0 * OGE_IC + SIMGE + SIMGE_YAZI + galeriler[i].size().x } else { OGE_H };
    let toplam = |yazili: bool, ara: f32| (0..ogeler.len()).map(|i| genislik(i, yazili)).sum::<f32>() + ara * (ogeler.len() - 1) as f32;
    let yari = toplam(true, 16.0) / 2.0;
    let yazili = merkez.x - yari >= alan.left() && merkez.x + yari <= alan.right();
    let ara = if yazili { 16.0 } else { 4.0 };
    let g = toplam(yazili, ara);
    // Yalnızca simgeler de ortaya sığmıyorsa (çok uzun hesap adı) yandaki düğmelere binmeyecek kadar kaydırılır
    let mut x = (merkez.x - g / 2.0).min(alan.right() - g).max(alan.left());
    let mut tiklanan = None;
    for (i, (simge, ad, secili)) in ogeler.into_iter().enumerate() {
        let r = egui::Rect::from_min_size(egui::pos2(x, merkez.y - OGE_H / 2.0), egui::vec2(genislik(i, yazili), OGE_H));
        x = r.right() + ara;
        let c = ui.interact(r, ui.scope_id().with(("ust_menu", i)), egui::Sense::click());
        let ad = app.m(ad);
        c.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, secili, ad));
        let p = ui.painter();
        // Seçili değilken kutu çizilmez: Sinematik ışık menünün arkasından kesintisiz geçer
        let t = ui.ctx().animate_bool(c.id.with("ust"), c.hovered());
        if c.is_pointer_button_down_on() {
            p.rect_filled(r, KOSE, tema::KONTROL_BASILI());
        } else if secili {
            p.rect_filled(r, KOSE, tema::KONTROL().lerp_to_gamma(tema::KONTROL_UST(), t));
        } else if t > 0.0 {
            p.rect_filled(r, KOSE, tema::KONTROL().gamma_multiply(t));
        }
        tema::odak_halkasi(p, r, KOSE, &c);
        let simge_x = if yazisi_var(i, yazili) { r.left() + OGE_IC + SIMGE / 2.0 } else { r.center().x };
        let simge_r = egui::Rect::from_center_size(egui::pos2(simge_x, r.center().y), egui::Vec2::splat(SIMGE));
        ikon::menu_ikonu(p, simge_r, simge, tema::METIN(), VURGU());
        if yazisi_var(i, yazili) {
            let gal = galeriler[i].clone();
            p.galley(egui::pos2(simge_r.right() + SIMGE_YAZI, r.center().y - gal.size().y / 2.0), gal, tema::METIN());
        }
        if c.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if c.clicked() {
            tiklanan = Some(simge);
        }
        if !yazisi_var(i, yazili) {
            c.on_hover_text(ad);
        }
    }
    match tiklanan {
        Some(MenuIkonu::Ev) => app.gozata_git(GozatSekme::Canli),
        Some(MenuIkonu::Kalp) => app.sayfaya_git(Sayfa::Takip),
        Some(MenuIkonu::Gozat) => app.gozata_git(GozatSekme::Kategoriler),
        Some(MenuIkonu::Ara) => {
            app.arama_acik = true;
            ui.memory_mut(|m| m.request_focus(arama_id()));
        }
        None => {}
    }
}

fn arama_id() -> egui::Id {
    egui::Id::unique("ust_menu_arama")
}

/// Menü öğelerinin yerinde arama kutusu ve kapatma düğmesi. Esc, çarpı ya da boşken dışarı tıklamak menüye döndürür.
fn arama_kutusu(app: &mut Uygulama, ui: &mut egui::Ui, merkez: egui::Pos2, alan: egui::Rect) {
    const KAPAT: f32 = 40.0;
    let genislik = 520.0_f32.min(alan.width());
    let x = (merkez.x - genislik / 2.0).min(alan.right() - genislik).max(alan.left());
    let r = egui::Rect::from_min_size(egui::pos2(x, merkez.y - 20.0), egui::vec2(genislik, 40.0));
    let kutu = egui::Rect::from_min_max(r.min, egui::pos2(r.right() - KAPAT - 6.0, r.bottom()));
    ui.painter().rect_filled(kutu, KOSE, tema::KONTROL());
    let simge = egui::Rect::from_center_size(kutu.left_center() + egui::vec2(22.0, 0.0), egui::Vec2::splat(18.0));
    if app.araniyor {
        egui::Spinner::new().size(16.0).paint_at(ui, simge);
    } else {
        ikon::menu_ikonu(ui.painter(), simge, MenuIkonu::Ara, SOLUK(), SOLUK());
    }
    let yazi_r = egui::Rect::from_min_max(egui::pos2(kutu.left() + 42.0, kutu.top()), egui::pos2(kutu.right() - 12.0, kutu.bottom()));
    let ipucu = app.m(M::AramaIpucu);
    let mut yazi_ui = ui.new_child(egui::UiBuilder::new().max_rect(yazi_r).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let cevap = yazi_ui.add(
        egui::TextEdit::singleline(&mut app.arama)
            .id(arama_id())
            .hint_text(egui::RichText::new(ipucu).color(SOLUK()))
            .frame(egui::Frame::NONE)
            .desired_width(f32::INFINITY)
            .align(egui::Align2::LEFT_CENTER),
    );
    let kenar = if cevap.has_focus() { VURGU().linear_multiply(0.7) } else { CIZGI() };
    ui.painter().rect_stroke(kutu, KOSE, egui::Stroke::new(1.0, kenar), egui::StrokeKind::Inside);
    let kapat_r = egui::Rect::from_min_size(egui::pos2(r.right() - KAPAT, r.top()), egui::Vec2::splat(KAPAT));
    let mut kapat_ui = ui.new_child(egui::UiBuilder::new().max_rect(kapat_r));
    let mut kapat = ikon::dugme(&mut kapat_ui, Ikon::Kapat, KAPAT, app.m(M::Iptal)).clicked();
    if cevap.lost_focus() {
        if ui.input(|i| i.key_pressed(egui::Key::Enter)) && !app.arama.trim().is_empty() {
            app.kanal_ara();
        } else if app.arama.trim().is_empty() || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            kapat = true;
        }
    }
    if kapat {
        app.arama.clear();
        app.arama_acik = false;
    }
}

const CIKIS_RENGI: egui::Color32 = egui::Color32::from_rgb(240, 90, 90);
const MENU_GENISLIK: f32 = 230.0;

/// Hesap menüsü. Oturum açıkken: hesap kartı (avatar, ad, "Kick hesabı") ve Çıkış yap
/// (Ayarlar yalnızca üst çubuktaki çark simgesinde; oturum kapalıyken de erişilebilmesi için).
/// Oturum kapalıyken: kayıtlı hesapla tek tıkla devam (tarayıcısız) ve Giriş yap.
/// Aynı anda tek hesap açık olduğu için "Hesap değiştir" başlığı ve hesap listesi oturum açıkken gösterilmez.
fn hesap_menusu(app: &mut Uygulama, cevap: &egui::Response) {
    let mut gec: Option<u64> = None;
    let mut kaldir: Option<u64> = None;
    let mut giris = false;
    let mut cikis = false;
    let menu = egui::Popup::menu(cevap).gap(6.0).frame(tema::menu_cercevesi());
    menu.show(|ui| {
        ui.set_width(MENU_GENISLIK);
        ui.spacing_mut().item_spacing.y = 2.0;
        match app.oturum_kullanici.clone() {
            Some(ad) => {
                // Hesap kartı
                let (r, _) = ui.allocate_exact_size(egui::vec2(MENU_GENISLIK, 56.0), egui::Sense::hover());
                tema::avatar_ciz(ui, egui::pos2(r.left() + 26.0, r.center().y), 18.0, None, &ad);
                let p = ui.painter();
                let ad_gal = p.layout(ad, egui::FontId::new(14.5, tema::yari()), tema::METIN(), MENU_GENISLIK - 64.0);
                let alt_gal = p.layout_no_wrap(app.m(M::HesapKick).to_string(), egui::FontId::proportional(12.0), SOLUK());
                let toplam = ad_gal.size().y + 2.0 + alt_gal.size().y;
                let x = r.left() + 54.0;
                let ust = r.center().y - toplam / 2.0;
                let alt_y = ust + ad_gal.size().y + 2.0;
                p.galley(egui::pos2(x, ust), ad_gal, tema::METIN());
                p.galley(egui::pos2(x, alt_y), alt_gal, SOLUK());
                ayirici(ui);
                if menu_ogesi(ui, Ikon::SolOk, app.m(M::CikisYap), Some(CIKIS_RENGI)).clicked() {
                    cikis = true;
                }
            }
            None => {
                // Kayıtlı hesaplar: tıklayınca tarayıcı açmadan o hesapla devam edilir
                for h in app.ayarlar.hesaplar.clone() {
                    let (r, c) = ui.allocate_exact_size(egui::vec2(MENU_GENISLIK, 44.0), egui::Sense::click());
                    let kaldir_r = egui::Rect::from_center_size(egui::pos2(r.right() - 18.0, r.center().y), egui::vec2(24.0, 24.0));
                    let kaldir_c = ui.interact(kaldir_r, c.id.with("kaldir"), egui::Sense::click()).on_hover_text(app.m(M::HesabiKaldir));
                    let ustunde = c.hovered() || kaldir_c.hovered();
                    if ustunde {
                        ui.painter().rect_filled(r, tema::KOSE_KUCUK, tema::KONTROL_UST());
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    tema::avatar_ciz(ui, egui::pos2(r.left() + 22.0, r.center().y), 14.0, None, &h.ad);
                    let gal = ui.painter().layout(h.ad.clone(), egui::FontId::new(13.5, tema::yari()), tema::METIN(), MENU_GENISLIK - 84.0);
                    ui.painter().galley(egui::pos2(r.left() + 44.0, r.center().y - gal.size().y / 2.0), gal, tema::METIN());
                    if ustunde {
                        let renk = if kaldir_c.hovered() { tema::METIN() } else { SOLUK() };
                        ikon::ciz(ui.painter(), kaldir_r.shrink(6.0), Ikon::Kapat, renk);
                    }
                    if kaldir_c.clicked() {
                        kaldir = Some(h.id);
                    } else if c.clicked() {
                        gec = Some(h.id);
                    }
                }
                ayirici(ui);
                if menu_ogesi(ui, Ikon::Kisi, app.m(M::GirisYapKisa), None).clicked() {
                    giris = true;
                }
            }
        }
    });
    if let Some(id) = gec {
        app.hesap_degistir(id);
    } else if let Some(id) = kaldir {
        app.hesabi_kaldir(id);
    } else if giris {
        app.giris_yap();
    } else if cikis {
        app.cikis_yap();
    }
}

/// Menüde ince yatay çizgi (egui separator'ından daha sade, kenarlardan içeride)
fn ayirici(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(MENU_GENISLIK, 9.0), egui::Sense::hover());
    ui.painter().hline(r.left() + 6.0..=r.right() - 6.0, r.center().y, egui::Stroke::new(1.0, CIZGI()));
}

/// Simgeli, tam genişlikte menü satırı; üstüne gelince yuvarlatılmış zemin. `renk` verilirse (ör. çıkış) simge ve yazı o renkte.
fn menu_ogesi(ui: &mut egui::Ui, simge: Ikon, metin: &str, renk: Option<egui::Color32>) -> egui::Response {
    let (r, c) = ui.allocate_exact_size(egui::vec2(MENU_GENISLIK, 36.0), egui::Sense::click());
    let ustunde = c.hovered() || c.has_focus();
    if ustunde {
        let zemin = match renk {
            Some(k) => k.linear_multiply(0.12),
            None => tema::KONTROL_UST(),
        };
        ui.painter().rect_filled(r, tema::KOSE_KUCUK, zemin);
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let yazi_rengi = renk.unwrap_or(tema::METIN());
    let simge_rengi = renk.unwrap_or(if ustunde { tema::METIN() } else { SOLUK() });
    let ikon_r = egui::Rect::from_center_size(egui::pos2(r.left() + 20.0, r.center().y), egui::vec2(16.0, 16.0));
    ikon::ciz(ui.painter(), ikon_r, simge, simge_rengi);
    let gal = ui.painter().layout_no_wrap(metin.to_string(), egui::FontId::new(13.5, tema::yari()), yazi_rengi);
    ui.painter().galley(egui::pos2(r.left() + 40.0, r.center().y - gal.size().y / 2.0), gal, yazi_rengi);
    c.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, metin));
    c
}
