//! Gözat: canlı yayınlar ve kategoriler.
//! Sekmeler: Canlı Yayınlar ve Kategoriler (klipler bilinçli olarak yok).
//! Canlı Yayınlar: dil filtresi (çoklu, aramalı), sıralama, kart ızgarası.
//! Kategoriler: Kick'in kendi kategori listesi (sayfa sayfa, aramalı); tıklayınca kategori sayfası (dil filtresi orada).

use crate::app::{GozatSekme, KategoriListesi, Liste, SeciliKanal, Uygulama};
use crate::arkaplan::ResimTuru;
use crate::kick::resmi::{Hata, KategoriOzet, Siralama, Yayin};
use crate::localization::{self, M};
use crate::ui::ikon::{self, Ikon};
use crate::ui::tema::{self, ARKA_PLAN, SOLUK, VURGU, YUZEY};
use eframe::egui;

pub fn goster(app: &mut Uygulama, ui: &mut egui::Ui) {
    egui::CentralPanel::default().frame(egui::Frame::new().fill(ARKA_PLAN()).inner_margin(egui::Margin { left: 28, right: 20, top: 20, bottom: 0 })).show(
        ui,
        |ui| {
            if app.kategori_secili.is_some() {
                kategori_basligi(app, ui);
            } else {
                baslik_ve_sekmeler(app, ui);
            }
            ui.add_space(20.0);
            if app.sekme == GozatSekme::Kategoriler && app.kategori_secili.is_none() {
                kategoriler(app, ui);
            } else {
                yayinlar(app, ui);
            }
        },
    );
}

/// Sayfa başlığı: solda büyük başlık (dar yerde "…" ile kısalır), sağda araçlar (sırala, filtrele, arama)
fn sayfa_basligi(ui: &mut egui::Ui, baslik: &str, not: Option<String>, araclar: impl FnOnce(&mut egui::Ui)) {
    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 44.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.set_min_height(44.0);
        ui.spacing_mut().item_spacing.x = 10.0;
        araclar(ui);
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.add(egui::Label::new(tema::k(baslik, 28.0)).truncate());
            if let Some(n) = not {
                ui.label(tema::s(n, 14.0));
            }
        });
    });
}

fn baslik_ve_sekmeler(app: &mut Uygulama, ui: &mut egui::Ui) {
    // Başlık, üst menüde seçili görünen öğeyle aynı
    let canli = app.sekme == GozatSekme::Canli;
    sayfa_basligi(ui, app.m(if canli { M::AnaSayfa } else { M::Gozat }), None, |ui| {
        if canli {
            araclar(app, ui);
        } else {
            kategori_aramasi(app, ui);
        }
    });
    ui.add_space(6.0);
    const H: f32 = 40.0;
    let mut secim = None;
    let satir = ui
        .horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 26.0;
            for (s, ad) in [(GozatSekme::Canli, M::CanliYayinlar), (GozatSekme::Kategoriler, M::Kategoriler)] {
                let (secili, ad) = (app.sekme == s, app.m(ad));
                let gal = ui.painter().layout_no_wrap(ad.to_owned(), egui::FontId::new(15.0, tema::yari()), tema::METIN());
                let (r, c) = ui.allocate_exact_size(egui::vec2(gal.size().x, H), egui::Sense::click());
                c.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, secili, ad));
                let t = ui.ctx().animate_bool(c.id.with("ust"), c.hovered() || secili);
                let p = ui.painter();
                p.galley_with_override_text_color(egui::pos2(r.left(), r.center().y - gal.size().y / 2.0), gal, SOLUK().lerp_to_gamma(tema::METIN(), t));
                // Seçili sekmenin çizgisi ayırıcının üstüne oturur; üzerine gelinen sekmede soluk belirir
                let cizgi = egui::Rect::from_min_max(egui::pos2(r.left(), r.bottom() - 2.5), r.right_bottom());
                if secili {
                    p.rect_filled(cizgi, 1.25, VURGU());
                } else if t > 0.0 {
                    p.rect_filled(cizgi, 1.25, tema::KONTROL_BASILI().gamma_multiply(t));
                }
                tema::odak_halkasi(p, r.expand2(egui::vec2(8.0, -3.0)), tema::KOSE_KUCUK, &c);
                if c.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if c.clicked() {
                    secim = Some(s);
                }
            }
        })
        .response
        .rect;
    ui.painter().hline(ui.max_rect().x_range(), satir.bottom(), egui::Stroke::new(1.0, tema::CIZGI()));
    if let Some(s) = secim {
        app.sekme_sec(s);
    }
}

/// Kategori sayfasının başlığı: kapak, ad, "375,9 B kişi izliyor  4,1 Mn takipçi", etiketler.
/// Takipçi ve etiketler sayfa açılınca Kick'ten gelir (`Komut::KategoriAyrintisi`).
fn kategori_basligi(app: &mut Uygulama, ui: &mut egui::Ui) {
    let Some(k) = app.kategori_secili.clone() else { return };
    let mut geri = false;
    ui.horizontal_top(|ui| {
        if ikon::dugme(ui, Ikon::SolOk, 34.0, app.m(M::Geri)).clicked() {
            geri = true;
        }
        ui.add_space(6.0);
        let (r, _) = ui.allocate_exact_size(egui::vec2(120.0, 160.0), egui::Sense::hover());
        match k.resim.as_deref().and_then(|u| app.resim(u, ResimTuru::Kapak)) {
            Some(d) => {
                egui::Image::from_texture(egui::load::SizedTexture::from_handle(&d)).corner_radius(tema::KOSE).paint_at(ui, r);
            }
            None => {
                ui.painter().rect_filled(r, tema::KOSE, YUZEY());
            }
        }
        ui.add_space(14.0);
        ui.vertical(|ui| {
            ui.add_space(30.0);
            ui.label(tema::k(&k.ad, 30.0));
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                ui.label(tema::k(tema::kisa_sayi(k.izleyici), 16.0));
                ui.label(tema::y(app.m(M::KisiIzliyor), 16.0).color(SOLUK()));
                if let Some(t) = k.takipci {
                    ui.add_space(8.0);
                    ui.label(tema::k(tema::kisa_sayi(t), 16.0));
                    ui.label(tema::y(app.m(M::TakipciSayisi), 16.0).color(SOLUK()));
                }
            });
            if !k.etiketler.is_empty() {
                ui.add_space(8.0);
                let sol_ust = ui.cursor().min;
                let y = etiket_haplari(ui.painter(), sol_ust, ui.max_rect().right(), &k.etiketler, 13.0);
                ui.add_space(y);
            }
        });
    });
    ui.add_space(14.0);
    // Yayınların başlığı ve araçları: ana sayfadakiyle aynı düğmeler, aynı yerde
    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), tema::DUGME_H), egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        araclar(app, ui);
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.add(egui::Label::new(tema::k(app.m(M::CanliYayinlar), 18.0)).truncate());
        });
    });
    if geri {
        app.kategori_secili = None;
        app.sekme = GozatSekme::Kategoriler;
        app.gozat_iste();
    }
}

/// Başlığın sağındaki "Önerilen" (sıralama) ve "Filtrele" (dil) düğmeleri. Sağdan sola düzende çağrılır.
fn araclar(app: &mut Uygulama, ui: &mut egui::Ui) {
    let acik = |ui: &egui::Ui, c: &egui::Response| egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(c));
    // Menüsü açıkken düğme basılı görünür: önceki karenin durumu hatırlanır (düğmenin kimliği çizilmeden bilinmez)
    let (filtre_id, sirala_id) = (egui::Id::unique("filtre_acik"), egui::Id::unique("sirala_acik"));
    let onceki = |ui: &egui::Ui, id: egui::Id| ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);

    let filtre = tema::arac_dugmesi(ui, Ikon::Filtre, app.m(M::Filtrele), onceki(ui, filtre_id), app.ayarlar.gozat_diller.len());
    dil_menusu(app, &filtre);
    let durum = acik(ui, &filtre);
    ui.data_mut(|d| d.insert_temp(filtre_id, durum));

    let (kisa, siralar) = (
        |s: Siralama| match s {
            Siralama::Populer => M::SiralaPopulerKisa,
            Siralama::AzIzlenen => M::SiralaAzKisa,
            Siralama::Yeni => M::SiralaYeni,
        },
        [(Siralama::Populer, M::SiralaPopuler), (Siralama::AzIzlenen, M::SiralaAz), (Siralama::Yeni, M::SiralaYeni)],
    );
    let sirala = tema::arac_dugmesi(ui, Ikon::Sirala, app.m(kisa(app.siralama)), onceki(ui, sirala_id), 0);
    let mut secim = app.siralama;
    tema::menu(&sirala, false).show(|ui| {
        // En uzun seçeneğe göre (dilden dile çok değişiyor)
        let olc = |m: M| ui.painter().layout_no_wrap(app.m(m).to_owned(), egui::FontId::new(13.5, tema::yari()), SOLUK()).size().x;
        ui.set_width(siralar.iter().map(|(_, m)| olc(*m)).fold(170.0, f32::max) + 56.0);
        ui.spacing_mut().item_spacing.y = 2.0;
        menu_basligi(ui, app.m(M::Sirala));
        for (s, ad) in siralar {
            if tema::menu_satiri(ui, app.m(ad), app.siralama == s, false).clicked() {
                secim = s;
            }
        }
    });
    let durum = acik(ui, &sirala);
    ui.data_mut(|d| d.insert_temp(sirala_id, durum));
    if secim != app.siralama {
        app.siralama_sec(secim);
    }
}

/// Açılır menünün üstündeki küçük başlık
fn menu_basligi(ui: &mut egui::Ui, metin: &str) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 28.0), egui::Sense::hover());
    ui.painter().text(egui::pos2(r.left() + 12.0, r.center().y), egui::Align2::LEFT_CENTER, metin, egui::FontId::new(12.0, tema::yari()), SOLUK());
}

/// Filtrele menüsü: aramalı, çok seçimli dil listesi. Dışarı tıklayınca ya da Esc ile kapanır.
fn dil_menusu(app: &mut Uygulama, dugme: &egui::Response) {
    if dugme.clicked() {
        app.dil_arama.clear();
    }
    let mut degisen: Option<String> = None;
    let mut temizle = false;
    tema::menu(dugme, true).show(|ui| {
        let arayuz = app.ayarlar.dil;
        // Seçililer önce, sonra yaygın diller ve listede görülen diğer diller
        let mut kodlar: Vec<String> = app.ayarlar.gozat_diller.clone();
        for k in localization::YAYGIN_DILLER {
            if !kodlar.iter().any(|x| x == k) {
                kodlar.push(k.to_string());
            }
        }
        if let Liste::Hazir(l) = &app.liste {
            for y in l {
                let k = y.dil.to_lowercase();
                if !k.is_empty() && !kodlar.contains(&k) {
                    kodlar.push(k);
                }
            }
        }
        ui.set_width(270.0);
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 34.0), egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.add_space(12.0);
            ui.label(tema::y(app.m(M::Dil), 13.5));
            if !app.ayarlar.gozat_diller.is_empty() {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    temizle = tema::yazi_dugmesi(ui, app.m(M::TumunuTemizle), 12.0, SOLUK()).clicked();
                });
            }
        });
        tema::arama_alani(ui, &mut app.dil_arama, localization::m(M::Ara), ui.available_width());
        ui.add_space(4.0);
        let arama = app.dil_arama.to_lowercase();
        tema::kaydirma(ui, egui::ScrollArea::vertical().max_height(300.0), |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for k in &kodlar {
                let ad = localization::dil_adi(arayuz, k);
                if !arama.is_empty() && !ad.to_lowercase().contains(&arama) && !k.contains(&arama) {
                    continue;
                }
                if tema::menu_satiri(ui, &ad, app.ayarlar.gozat_diller.contains(k), true).clicked() {
                    degisen = Some(k.clone());
                }
            }
        });
    });
    if let Some(k) = degisen {
        app.dil_degistir(&k);
    }
    if temizle {
        app.diller_temizle();
    }
}

fn yayinlar(app: &mut Uygulama, ui: &mut egui::Ui) {
    let mut ac: Option<SeciliKanal> = None;
    let mut kategoriye: Option<u64> = None;
    match &app.liste {
        Liste::Hata(Hata::KimlikYok) => kimlik_gerekli(app, ui),
        Liste::Hata(h) => hata_kutusu(app, ui, h.clone()),
        Liste::Bos | Liste::Yukleniyor => iskelet(ui, 16.0 / 9.0, 70.0),
        Liste::Hazir(l) if l.is_empty() => {
            ortada(ui, |ui| {
                ui.label(app.m(M::YayinYok));
            });
        }
        Liste::Hazir(_) => {
            // Liste her karede kopyalanmaz: çizim süresince geçici olarak alınır, sonra geri konur
            if let Liste::Hazir(l) = std::mem::replace(&mut app.liste, Liste::Bos) {
                let (a, k) = izgara(app, ui, &l);
                ac = a;
                kategoriye = k;
                if matches!(app.liste, Liste::Bos) {
                    app.liste = Liste::Hazir(l);
                }
            }
        }
    }
    if let Some(k) = ac {
        app.yayini_ac(k);
    }
    if let Some(id) = kategoriye {
        let ozet = match &app.liste {
            Liste::Hazir(l) => {
                let ilgili: Vec<Yayin> = l.iter().filter(|y| y.kategori_id == id).cloned().collect();
                crate::kick::resmi::kategori_ozetleri(&ilgili).into_iter().next()
            }
            _ => None,
        };
        if let Some(o) = ozet {
            app.kategori_sec(Some(o));
        }
    }
}

fn hata_kutusu(app: &mut Uygulama, ui: &mut egui::Ui, h: Hata) {
    let m = app.hata_metni(&h);
    ortada(ui, |ui| {
        tema::uzun(ui, egui::RichText::new(m).size(15.0));
        ui.add_space(8.0);
        if tema::birincil(ui, app.m(M::Yenile)).clicked() {
            app.gozat_iste();
        }
    });
}

fn ortada(ui: &mut egui::Ui, icerik: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(ui.available_height() * 0.28);
    ui.vertical_centered(icerik);
}

/// Yüklenirken soluk kart iskeletleri
fn iskelet(ui: &mut egui::Ui, oran: f32, alt: f32) {
    let (sutun, kart_g) = olcu(ui.available_width(), if oran > 1.0 { 260.0 } else { 150.0 });
    let resim_y = kart_g / oran;
    let t = ui.input(|i| i.time) as f32;
    let alfa = 0.55 + 0.25 * (t * 3.0).sin();
    ui.ctx().request_repaint_after(std::time::Duration::from_millis(50));
    for _ in 0..2 {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = ARALIK;
            for _ in 0..sutun {
                let (r, _) = ui.allocate_exact_size(egui::vec2(kart_g, resim_y + alt), egui::Sense::hover());
                let renk = YUZEY().linear_multiply(alfa);
                ui.painter().rect_filled(egui::Rect::from_min_size(r.min, egui::vec2(kart_g, resim_y)), tema::KOSE, renk);
                ui.painter().rect_filled(egui::Rect::from_min_size(egui::pos2(r.left(), r.top() + resim_y + 12.0), egui::vec2(kart_g * 0.6, 12.0)), 4.0, renk);
                ui.painter().rect_filled(egui::Rect::from_min_size(egui::pos2(r.left(), r.top() + resim_y + 32.0), egui::vec2(kart_g * 0.35, 10.0)), 4.0, renk);
            }
        });
        ui.add_space(ARALIK);
    }
}

fn kimlik_gerekli(app: &mut Uygulama, ui: &mut egui::Ui) {
    bilgi_karti(ui, |ui| {
        tema::uzun(ui, tema::k(app.m(M::KimlikGerekliBaslik), 18.0));
        ui.add_space(8.0);
        tema::uzun(ui, tema::s(app.m(M::KimlikGerekliAciklama), 13.5));
        ui.add_space(16.0);
        if tema::birincil(ui, app.m(M::AyarlariAc)).clicked() {
            app.ayarlar_acik = true;
        }
    });
}

const ARALIK: f32 = 20.0;

fn olcu(genislik: f32, min_genislik: f32) -> (usize, f32) {
    let sutun = (((genislik + ARALIK) / (min_genislik + ARALIK)).floor() as usize).clamp(1, 8);
    (sutun, (genislik - ARALIK * (sutun as f32 - 1.0)) / sutun as f32)
}

/// Duyarlı kart ızgarası. Tıklanan yayını veya kategori etiketini döndürür.
fn izgara(app: &mut Uygulama, ui: &mut egui::Ui, liste: &[Yayin]) -> (Option<SeciliKanal>, Option<u64>) {
    let mut secilen = None;
    let mut kategori = None;
    tema::kaydirma(ui, egui::ScrollArea::vertical().auto_shrink([false, false]), |ui| {
        let (sutun, kart_g) = olcu(ui.available_width() - 2.0, 260.0);
        for satir in liste.chunks(sutun) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = ARALIK;
                for y in satir {
                    match kart(app, ui, y, kart_g) {
                        KartTiklama::Yayin => secilen = Some(SeciliKanal::from(y)),
                        KartTiklama::Kategori => kategori = Some(y.kategori_id),
                        KartTiklama::Yok => {}
                    }
                }
            });
            ui.add_space(ARALIK + 4.0);
        }
    });
    (secilen, kategori)
}

enum KartTiklama {
    Yok,
    Yayin,
    Kategori,
}

/// Resmin sol üstünde "● 374 B"
fn izleyici_rozeti(p: &egui::Painter, sol_ust: egui::Pos2, izleyici: u64) {
    let gal = p.layout_no_wrap(tema::kisa_sayi(izleyici), egui::FontId::new(12.5, tema::kalin()), egui::Color32::WHITE);
    let r = egui::Rect::from_min_size(sol_ust, gal.size() + egui::vec2(26.0, 6.0));
    p.rect_filled(r, 7.0, egui::Color32::from_black_alpha(190));
    p.circle_filled(egui::pos2(r.left() + 9.0, r.center().y), 3.8, egui::Color32::from_rgb(0x53, 0xFC, 0x18));
    p.galley(r.min + egui::vec2(18.0, 3.0), gal, egui::Color32::WHITE);
}

/// Kategori etiketleri (IRL, Casual…) tek satırda hap olarak; sığmayan atlanır. Döndürülen: kullanılan yükseklik.
fn etiket_haplari(p: &egui::Painter, sol_ust: egui::Pos2, en_sag: f32, etiketler: &[String], boyut: f32) -> f32 {
    let mut x = sol_ust.x;
    let mut y = 0.0f32;
    for e in etiketler {
        let gal = p.layout_no_wrap(e.clone(), egui::FontId::new(boyut, tema::yari()), tema::ETIKET_METIN());
        let r = egui::Rect::from_min_size(egui::pos2(x, sol_ust.y), gal.size() + egui::vec2(18.0, 7.0));
        if r.right() > en_sag {
            break;
        }
        p.rect_filled(r, r.height() / 2.0, tema::KONTROL());
        p.galley(r.min + egui::vec2(9.0, 3.5), gal, tema::ETIKET_METIN());
        x = r.right() + 6.0;
        y = r.height();
    }
    y
}

fn kart(app: &mut Uygulama, ui: &mut egui::Ui, y: &Yayin, g: f32) -> KartTiklama {
    let resim_y = g * 9.0 / 16.0;
    let (rect, cevap) = ui.allocate_exact_size(egui::vec2(g, resim_y + 82.0), egui::Sense::click());
    if !ui.is_rect_visible(rect) {
        return KartTiklama::Yok;
    }
    cevap.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, format!("{} · {}", y.ad, y.kategori)));
    let resim_rect = egui::Rect::from_min_size(rect.min, egui::vec2(g, resim_y));
    let ustunde = ui.rect_contains_pointer(resim_rect) || cevap.hovered();
    if ustunde {
        // Canlı önizleme (YouTube benzeri): kare kartın fiziksel genişliğinde çözülür (64'ün katı: GPU'dan indirilen
        // satırlar dolgusuz)
        let px = ((g * ui.ctx().pixels_per_point()) as u32).div_ceil(64) * 64;
        app.onizleme.kart_ustunde(&y.slug, px.clamp(320, 896));
    }
    let onizleme = app.onizleme.doku(&y.slug);
    let doku = if onizleme.is_some() { None } else { y.kucuk_resim.as_deref().and_then(|u| app.resim(u, ResimTuru::Kart)) };
    if let Some(d) = &onizleme {
        // Kare oranı korunur (16:9 dışı yayında kenarlar siyah)
        ui.painter().rect_filled(resim_rect, tema::KOSE, egui::Color32::BLACK);
        let [w, h] = d.resolution();
        let olcek = (resim_rect.width() / w as f32).min(resim_rect.height() / h as f32);
        let r = egui::Rect::from_center_size(resim_rect.center(), egui::vec2(w as f32, h as f32) * olcek);
        egui::Image::from_texture(egui::load::SizedTexture::from_handle(d)).corner_radius(tema::KOSE).paint_at(ui, r);
    } else if let Some(d) = &doku {
        egui::Image::from_texture(egui::load::SizedTexture::from_handle(d)).corner_radius(tema::KOSE).paint_at(ui, resim_rect);
    } else {
        ui.painter().rect_filled(resim_rect, tema::KOSE, YUZEY());
        // Küçük resim yoksa/yüklenemezse yayıncının profil resmi ortada gösterilir
        let yukleniyor = y.kucuk_resim.as_deref().is_some_and(|u| matches!(app.resimler.get(u).map(|r| &r.durum), Some(crate::app::ResimDurumu::Yukleniyor)));
        if !yukleniyor {
            let a = y.avatar.as_deref().and_then(|u| app.resim(u, ResimTuru::Avatar));
            tema::avatar_ciz(ui, resim_rect.center(), (resim_y * 0.22).min(40.0), a.as_ref(), &y.slug);
        }
    }
    if onizleme.is_none() && ustunde && app.onizleme.yukleniyor(&y.slug) {
        // Önizleme hazırlanıyor: küçük resmin altında ince, kayan yeşil çizgi
        let t = ui.input(|i| i.time) as f32;
        let iz = egui::Rect::from_min_max(
            egui::pos2(resim_rect.left() + 10.0, resim_rect.bottom() - 4.0),
            egui::pos2(resim_rect.right() - 10.0, resim_rect.bottom() - 1.5),
        );
        let parca = iz.width() * 0.3;
        let x = iz.left() + (t * 0.9).fract() * (iz.width() + parca) - parca;
        let r = egui::Rect::from_min_max(egui::pos2(x.max(iz.left()), iz.top()), egui::pos2((x + parca).min(iz.right()), iz.bottom()));
        if r.width() > 0.0 {
            ui.painter().rect_filled(r, 1.5, VURGU());
        }
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
    }
    let vurgu = kart_vurgusu(ui, resim_rect, &cevap, ustunde);
    izleyici_rozeti(ui.painter(), resim_rect.min + egui::vec2(8.0, 8.0), y.izleyici);

    // Sağ üst: yerel favori yıldızı (kart üzerindeyken ya da favorideyse görünür). Tıklama kartı açmaz.
    let favoride = app.yerel_favori_mi(y.yayinci_id, &y.slug);
    let mut favori_tik = false;
    if ustunde || favoride {
        let yr = egui::Rect::from_min_size(egui::pos2(resim_rect.right() - 36.0, resim_rect.top() + 6.0), egui::vec2(30.0, 30.0));
        let yc = ui.interact(yr, ui.scope_id().with(("yerel_favori", &y.slug)), egui::Sense::click());
        let p = ui.painter();
        p.circle_filled(yr.center(), 15.0, egui::Color32::from_black_alpha(if yc.hovered() { 235 } else { 170 }));
        let (ik, renk) =
            if favoride { (Ikon::YildizDolu, tema::UYARI()) } else { (Ikon::Yildiz, if yc.hovered() { tema::UYARI() } else { egui::Color32::WHITE }) };
        ikon::ciz(p, yr.shrink(7.0), ik, renk);
        let ipucu = if favoride { app.m(M::FavoridenCikar) } else { app.m(M::FavoriyeEkleIpucu) };
        favori_tik = yc.on_hover_text(ipucu).clicked();
    }

    // Alt bilgi: avatar + ad + başlık + etiketler (kategori, dil)
    let ust = resim_rect.max.y + 10.0;
    let avatar = y.avatar.as_deref().and_then(|u| app.resim(u, ResimTuru::Avatar));
    tema::avatar_ciz(ui, egui::pos2(rect.left() + 18.0, ust + 18.0), 18.0, avatar.as_ref(), &y.slug);
    let metin_rect = egui::Rect::from_min_max(egui::pos2(rect.left() + 46.0, ust - 1.0), egui::pos2(rect.right(), rect.bottom()));
    let mut alt = ui.new_child(egui::UiBuilder::new().max_rect(metin_rect).layout(egui::Layout::top_down(egui::Align::Min)));
    alt.spacing_mut().item_spacing.y = 2.0;
    let ad_renk = tema::METIN().lerp_to_gamma(VURGU(), vurgu);
    alt.add(egui::Label::new(tema::k(&y.ad, 14.5).color(ad_renk)).truncate().show_tooltip_when_elided(false).selectable(false));
    let baslik = if y.baslik.is_empty() { y.slug.clone() } else { crate::localization::rtl::gorsel(&y.baslik) };
    alt.add(egui::Label::new(egui::RichText::new(baslik).size(13.5).color(SOLUK())).truncate().show_tooltip_when_elided(false).selectable(false));
    alt.add_space(3.0);
    let mut sonuc = if cevap.clicked() { KartTiklama::Yayin } else { KartTiklama::Yok };
    alt.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        if !y.kategori.is_empty() {
            // Dil etiketine yer kalsın diye uzun kategori adı kısalır
            let en_cok = ui.available_width() * if y.dil.is_empty() { 1.0 } else { 0.66 };
            let tiklanir = y.kategori_id != 0 && app.kategori_secili.is_none();
            if tema::etiket_hapi(ui, &y.kategori, en_cok, tiklanir).clicked() {
                sonuc = KartTiklama::Kategori;
            }
        }
        if !y.dil.is_empty() {
            let en_cok = ui.available_width();
            tema::etiket_hapi(ui, &localization::dil_adi(app.ayarlar.dil, &y.dil), en_cok, false);
        }
    });
    if favori_tik {
        app.yerel_favori_degistir(&SeciliKanal::from(y));
        // Kartın yayın bilgisi eksiksiz: favorinin canlı kaydına aynen yazılır (yeni istek yok)
        if let Some(c) = app.yerel_canli.get_mut(&y.slug) {
            *c = y.clone();
        }
        return KartTiklama::Yok;
    }
    sonuc
}

/// Kart resminin üzerine gelince (ya da klavye odağında) yumuşakça beliren yeşil çerçeve. Dönüş: 0–1 belirginlik.
fn kart_vurgusu(ui: &egui::Ui, r: egui::Rect, cevap: &egui::Response, ustunde: bool) -> f32 {
    let t = ui.ctx().animate_bool(cevap.id.with("vurgu"), ustunde || cevap.has_focus());
    if t > 0.0 {
        ui.painter().rect_stroke(r, tema::KOSE, egui::Stroke::new(2.0, VURGU().gamma_multiply(t)), egui::StrokeKind::Inside);
    }
    if ustunde {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    t
}

// ------------------------------------------------------------ Takip Edilenler

/// Takip Edilenler sayfası: takip edilen kanallardan yalnızca şu an canlı olanlar, Gözat'la aynı
/// kart ızgarasında (önizleme dahil), izleyiciye göre. Veri sol paneldeki takip listesiyle aynı (`favori_canli`).
pub fn takip_goster(app: &mut Uygulama, ui: &mut egui::Ui) {
    egui::CentralPanel::default().frame(egui::Frame::new().fill(ARKA_PLAN()).inner_margin(egui::Margin { left: 28, right: 20, top: 20, bottom: 0 })).show(
        ui,
        |ui| {
            // Yalnızca liste gerçekten çizilecekse kopyalanır (girişsizken her karede boşuna kopyalanmasın)
            let mut canli: Vec<Yayin> = if !app.kick_listesi_var() {
                Vec::new()
            } else {
                app.favoriler
                    .iter()
                    .filter_map(|f| {
                        let mut y = app.favori_canli.get(&f.slug)?.clone();
                        // Hesapsız canlı durum yanıtında profil resmi yok: kayıtlı resim kullanılır
                        if y.avatar.is_none() {
                            y.avatar = f.avatar.clone();
                        }
                        Some(y)
                    })
                    .collect()
            };
            // Yerel favorilerden (girişsiz) canlı olanlar; Kick listesinde zaten olan kanal iki kez gösterilmez
            for f in &app.yerel.liste {
                if let Some(y) = app.yerel_canli.get(&f.slug) {
                    if !canli.iter().any(|c| c.slug == y.slug) {
                        let mut y = y.clone();
                        if y.avatar.is_none() {
                            y.avatar = f.avatar.clone();
                        }
                        canli.push(y);
                    }
                }
            }
            canli.sort_by_key(|y| std::cmp::Reverse(y.izleyici));

            let sayi = (!canli.is_empty()).then(|| format!("{} {}", canli.len(), app.m(M::CanliYayinlar).to_lowercase()));
            sayfa_basligi(ui, app.m(M::TakipEdilenler), sayi, |_| {});
            ui.add_space(18.0);

            let kick = app.kick_listesi_var();
            if !kick && app.yerel.liste.is_empty() {
                // Girişsiz ve yerel favori yok: favorilerin giriş gerektirmediği ve Kick takipleri için giriş anlatılır
                bilgi_karti(ui, |ui| {
                    tema::uzun(ui, tema::k(app.m(M::FavoriBos), 18.0));
                    ui.add_space(8.0);
                    tema::uzun(ui, tema::s(app.m(M::FavoriBosBilgi), 13.5));
                    ui.add_space(12.0);
                    tema::uzun(ui, tema::s(app.m(M::TakipGirisBilgi), 13.5));
                    ui.add_space(16.0);
                    if app.giris_bekleniyor {
                        ui.add(tema::Cark::new());
                    } else if tema::birincil(ui, app.m(M::GirisYap)).clicked() {
                        app.giris_yap();
                    }
                });
                return;
            }
            if canli.is_empty() {
                let kick_yukleniyor = kick && (app.takip_yukleniyor || app.takip_cekiliyor) && app.favori_canli.is_empty();
                let yerel_yukleniyor = app.yerel_yukleniyor && !app.yerel_durum_alindi;
                let hata = if kick { app.takip_hatasi.clone() } else { None }.or_else(|| app.yerel_hatasi.clone());
                if kick_yukleniyor || yerel_yukleniyor {
                    iskelet(ui, 16.0 / 9.0, 70.0);
                } else if let Some(h) = hata {
                    ortada(ui, |ui| {
                        tema::uzun(ui, egui::RichText::new(h).size(15.0));
                        ui.add_space(8.0);
                        if tema::birincil(ui, app.m(M::Yenile)).clicked() {
                            if kick {
                                app.takip_yenile();
                            }
                            app.yerel_yenile();
                        }
                    });
                } else if app.favoriler.is_empty() && app.yerel.liste.is_empty() {
                    ortada(ui, |ui| {
                        tema::uzun(ui, egui::RichText::new(app.m(M::FavoriYok)).size(15.0));
                        ui.add_space(6.0);
                        tema::uzun(ui, tema::s(app.m(M::TakipBilgi), 13.0));
                    });
                } else {
                    ortada(ui, |ui| {
                        tema::uzun(ui, egui::RichText::new(app.m(M::TakipCanliYok)).size(15.0));
                    });
                }
                return;
            }

            let (ac, kategoriye) = izgara(app, ui, &canli);
            if let Some(k) = ac {
                app.yayini_ac(k);
            } else if let Some(id) = kategoriye {
                let ilgili: Vec<Yayin> = canli.iter().filter(|y| y.kategori_id == id).cloned().collect();
                if let Some(o) = crate::kick::resmi::kategori_ozetleri(&ilgili).into_iter().next() {
                    app.sekme = GozatSekme::Kategoriler;
                    app.kategori_sec(Some(o));
                }
            }
        },
    );
}

/// Ortada, yuvarlak köşeli bilgi kartı
fn bilgi_karti(ui: &mut egui::Ui, icerik: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(ui.available_height() * 0.18);
    ui.vertical_centered(|ui| {
        egui::Frame::new().fill(YUZEY()).stroke(egui::Stroke::new(1.0, tema::CIZGI())).corner_radius(18.0).inner_margin(egui::Margin::same(28)).show(
            ui,
            |ui| {
                ui.set_max_width(460.0);
                ui.vertical_centered(icerik);
            },
        );
    });
}

// ------------------------------------------------------------ Kategoriler

/// Kategori araması (başlığın sağında). Kick'e, yazmayı bitirince sorulur.
fn kategori_aramasi(app: &mut Uygulama, ui: &mut egui::Ui) {
    let genislik = 280.0_f32.min(ui.available_width() * 0.6);
    let c = tema::arama_alani(ui, &mut app.kat_arama, localization::m(M::KategoriAra), genislik);
    if c.changed() {
        app.kat_arama_zamani = Some(std::time::Instant::now());
    }
    if let Some(t) = app.kat_arama_zamani {
        let bekle = std::time::Duration::from_millis(400);
        if t.elapsed() >= bekle || (c.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter))) {
            app.gozat_iste();
        } else {
            ui.ctx().request_repaint_after(bekle - t.elapsed());
        }
    }
}

/// Dil filtresi YOK (Kick'in sayıları tüm dillerin toplamı; dil filtresi kategori sayfasında).
/// Liste Kick'in kendi sırası; aşağı kaydırdıkça sonraki sayfa gelir.
fn kategoriler(app: &mut Uygulama, ui: &mut egui::Ui) {
    let mut secilen: Option<KategoriOzet> = None;
    let mut sona_gelindi = false;
    match &app.kategoriler {
        KategoriListesi::Hata(Hata::KimlikYok) => kimlik_gerekli(app, ui),
        KategoriListesi::Hata(h) => hata_kutusu(app, ui, h.clone()),
        KategoriListesi::Bos | KategoriListesi::Yukleniyor => iskelet(ui, 3.0 / 4.0, KART_ALTI),
        KategoriListesi::Hazir(l) if l.is_empty() => {
            ortada(ui, |ui| {
                ui.label(app.m(M::KategoriYok));
            });
        }
        KategoriListesi::Hazir(_) => {
            // Liste her karede kopyalanmaz: çizim süresince geçici olarak alınır, sonra geri konur
            let KategoriListesi::Hazir(l) = std::mem::replace(&mut app.kategoriler, KategoriListesi::Bos) else { return };
            tema::kaydirma(ui, egui::ScrollArea::vertical().auto_shrink([false, false]), |ui| {
                let (sutun, g) = olcu(ui.available_width() - 2.0, 150.0);
                for satir in l.chunks(sutun) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = ARALIK;
                        for k in satir {
                            if kategori_karti(app, ui, k, g) {
                                secilen = Some(k.clone());
                            }
                        }
                    });
                    ui.add_space(ARALIK + 4.0);
                }
                if app.kat_devam {
                    // Liste sonu görününce sonraki sayfa istenir
                    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 48.0), egui::Sense::hover());
                    if ui.is_rect_visible(r) {
                        sona_gelindi = true;
                        ui.put(egui::Rect::from_center_size(r.center(), egui::vec2(24.0, 24.0)), tema::Cark::new().color(SOLUK()));
                    }
                }
            });
            if matches!(app.kategoriler, KategoriListesi::Bos) {
                app.kategoriler = KategoriListesi::Hazir(l);
            }
        }
    }
    if sona_gelindi {
        app.kategoriler_devam();
    }
    if let Some(k) = secilen {
        app.kategori_sec(Some(k));
    }
}

/// Kategori kartının resim altındaki yüksekliği (ad + etiketler)
const KART_ALTI: f32 = 66.0;

/// Kategori kartı: 3:4 kapak, sol üstte "● izleyici", altta ad ve etiketler
fn kategori_karti(app: &mut Uygulama, ui: &mut egui::Ui, k: &KategoriOzet, g: f32) -> bool {
    let resim_y = g * 4.0 / 3.0;
    let (rect, cevap) = ui.allocate_exact_size(egui::vec2(g, resim_y + KART_ALTI), egui::Sense::click());
    if !ui.is_rect_visible(rect) {
        return false;
    }
    cevap.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &k.ad));
    let ustunde = cevap.hovered();
    let r = egui::Rect::from_min_size(rect.min, egui::vec2(g, resim_y));
    match k.resim.as_deref().and_then(|u| app.resim(u, ResimTuru::Kapak)) {
        Some(d) => {
            egui::Image::from_texture(egui::load::SizedTexture::from_handle(&d)).corner_radius(tema::KOSE).paint_at(ui, r);
        }
        None => {
            ui.painter().rect_filled(r, tema::KOSE, YUZEY());
            ui.painter().text(
                r.center(),
                egui::Align2::CENTER_CENTER,
                k.ad.chars().next().unwrap_or('?').to_string(),
                egui::FontId::new(36.0, tema::kalin()),
                SOLUK(),
            );
        }
    }
    let vurgu = kart_vurgusu(ui, r, &cevap, ustunde);
    izleyici_rozeti(ui.painter(), r.min + egui::vec2(8.0, 8.0), k.izleyici);
    let alt = egui::Rect::from_min_max(egui::pos2(rect.left(), r.bottom() + 7.0), rect.max);
    let mut a = ui.new_child(egui::UiBuilder::new().max_rect(alt).layout(egui::Layout::top_down(egui::Align::Min)));
    let ad = a.add(
        egui::Label::new(tema::k(&k.ad, 14.5).color(tema::METIN().lerp_to_gamma(VURGU(), vurgu))).truncate().show_tooltip_when_elided(false).selectable(false),
    );
    etiket_haplari(ui.painter(), egui::pos2(alt.left(), ad.rect.bottom() + 6.0), alt.right(), &k.etiketler, 12.0);
    cevap.clicked()
}
