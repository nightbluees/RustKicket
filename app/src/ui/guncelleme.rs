//! Güncelleme ekranı: ana ekranın YERİNE çizilir. Sürüm numaraları, aşamalar (indirme → doğrulama → hazırlama → yeniden
//! başlatma), canlı ilerleme, sürüm notları ve hatada "Tekrar dene". Sağ üstteki çarpı güncellemeyi bu oturum için erteler.
//! Durum makinesi: `guncelleme/mod.rs`.

use crate::app::Uygulama;
use crate::guncelleme::{Asama, Durum, Hata, Kurulum, YeniSurum};
use crate::localization::{Dil, M};
use crate::ui::ikon::{self, Ikon};
use crate::ui::tema::{self, k, y, CIZGI, METIN, SOLUK, UYARI, VURGU, YUZEY, YUZEY_UST};
use eframe::egui::{self, pos2, vec2, Align, Align2, Color32, FontId, Layout, Rect, RichText, Sense, Stroke};

const GENISLIK: f32 = 560.0;
/// Çarpı düğmesinin kenarı
const CARPI: f32 = 26.0;
/// Bundan alçak alanda ad yazılmaz (başlık çubuğunda zaten var): ilerleme ve notlar pencereye sığsın
const KISA: f32 = 460.0;
/// Notlar kartı en az bu kadar yer varsa çizilir (yarım kart kalmasın)
const NOTLAR_EN_AZ: f32 = 108.0;

pub fn goster(app: &mut Uygulama, ui: &mut egui::Ui) {
    let (mut tekrar, mut sayfa, mut ertele) = (false, None::<String>, false);
    egui::CentralPanel::default().frame(egui::Frame::new().fill(tema::ARKA_PLAN())).show(ui, |ui| {
        let alan = ui.max_rect();
        let en = GENISLIK.min(alan.width() - 48.0);
        let ust = ((alan.height() - KISA) * 0.2).clamp(12.0, 72.0);
        let sutun = Rect::from_min_max(
            pos2(alan.center().x - en / 2.0, alan.top() + ust),
            pos2(alan.center().x + en / 2.0, alan.bottom() - if alan.height() < KISA { 10.0 } else { 20.0 }),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(sutun).layout(Layout::top_down(Align::Min)), |ui| {
            let (tekrar_, sayfa_) = icerik(app, ui, alan.height() < KISA);
            (tekrar, sayfa) = (tekrar_, sayfa_);
        });
        let kose = Rect::from_min_size(sutun.right_top() - vec2(CARPI, 0.0), vec2(CARPI, CARPI));
        ui.scope_builder(egui::UiBuilder::new().max_rect(kose), |ui| ertele = ikon::dugme(ui, Ikon::Kapat, CARPI, app.m(M::GuncellemeSonra)).clicked());
    });
    if tekrar {
        let ctx = ui.ctx().clone();
        app.guncelleme.indir(&ctx);
    }
    if ertele {
        app.guncellemeyi_ertele();
    }
    if let Some(s) = sayfa {
        crate::kick::oauth::tarayicida_ac(&s);
    }
}

/// Denetim sürerken sağ altta küçük gösterge: yavaşça belirir ve kaybolur, tıklamaları engellemez. Ayarlar açıkken
/// çizilmez (orada kendi satırı var).
pub fn denetim_gostergesi(app: &Uygulama, ctx: &egui::Context, yer_bos: bool) {
    let suruyor = app.guncelleme.durum == Durum::Denetleniyor && yer_bos && !app.ayarlar_acik && !app.tam_ekran;
    let gorunurluk = ctx.animate_bool_with_time(egui::Id::unique("guncelleme_denetim_gorunurluk"), suruyor, 0.35);
    if gorunurluk <= 0.0 {
        return;
    }
    egui::Area::new(egui::Id::unique("guncelleme_denetim"))
        .order(egui::Order::Foreground)
        .interactable(false)
        .anchor(Align2::RIGHT_BOTTOM, vec2(-16.0, -16.0))
        .show(ctx, |ui| {
            ui.set_opacity(gorunurluk);
            egui::Frame::new().fill(YUZEY()).stroke(Stroke::new(1.0, CIZGI())).corner_radius(14.0).inner_margin(egui::Margin::symmetric(12, 7)).show(
                ui,
                |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        ui.add(egui::Spinner::new().size(11.0).color(VURGU().gamma_multiply(0.8)));
                        ui.add(egui::Label::new(RichText::new(app.m(M::GuncellemeDenetleniyor)).size(12.0).color(SOLUK())).selectable(false).extend());
                    });
                },
            );
        });
}

/// Ortalanmış "RustKicket" yazısı
fn logo(ui: &egui::Ui, orta: egui::Pos2, boyut: f32) {
    let p = ui.painter();
    let yazi = FontId::new(boyut, tema::kalin());
    let (a, b) = (p.layout_no_wrap("Rust".into(), yazi.clone(), METIN()), p.layout_no_wrap("Kicket".into(), yazi, VURGU()));
    let sol = orta - vec2((a.size().x + b.size().x) / 2.0, a.size().y / 2.0);
    let ara = a.size().x;
    p.galley(sol, a, METIN());
    p.galley(sol + vec2(ara, 0.0), b, VURGU());
}

/// (tekrar denensin mi, açılacak sayfa)
fn icerik(app: &Uygulama, ui: &mut egui::Ui, kisa: bool) -> (bool, Option<String>) {
    let (yeni, hata): (&YeniSurum, Option<&Hata>) = match &app.guncelleme.durum {
        Durum::Yeni(y) | Durum::Suruyor { yeni: y, .. } | Durum::Hazir { yeni: y, .. } => (y, None),
        Durum::Hata { yeni: Some(y), hata } => (y, Some(hata)),
        _ => return (false, None),
    };
    let yazilamaz = app.guncelleme.kurulum == Kurulum::Yazilamaz;
    let (mut tekrar, mut sayfa) = (false, false);

    ui.vertical_centered(|ui| {
        if !kisa {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
            logo(ui, r.center(), 28.0);
            ui.add_space(14.0);
        }
        let ara = if kisa { 2.0 } else { 8.0 };
        ui.label(k(app.m(M::GuncellemeVar), 22.0).color(METIN()));
        ui.add_space(ara);
        surumler(ui, &yeni.surum.to_string());
        ui.add_space(ara);
        if hata.is_none() && !yazilamaz {
            ui.add(egui::Label::new(RichText::new(app.m(M::GuncellemeVarMetin)).size(13.5).color(SOLUK())).wrap());
        }
    });
    ui.add_space(if kisa { 4.0 } else { 12.0 });

    kart(ui, |ui| {
        if hata.is_some() || yazilamaz {
            let m = match hata {
                None => M::GuncellemeYazilamaz,
                Some(Hata::Ag | Hata::Sunucu(_) | Hata::Bozuk) => M::GuncellemeHataIndirme,
                Some(Hata::PaketYok) => M::GuncellemePaketYok,
                Some(Hata::Dogrulama) => M::GuncellemeHataDogrulama,
                Some(Hata::Kurulum(_)) => M::GuncellemeHataKurulum,
                Some(Hata::YarimKaldi) => M::GuncellemeHataYarimKaldi,
            };
            ui.add(egui::Label::new(RichText::new(app.m(m)).size(13.5).color(UYARI())).wrap());
            ui.add_space(12.0);
            ui.horizontal(|ui| {
                tekrar = !yazilamaz && tema::birincil(ui, app.m(M::GuncellemeTekrarDene)).clicked();
                sayfa = tema::ikincil(ui, app.m(M::GuncellemeSayfa)).clicked();
            });
        } else {
            asamalar(app, ui);
        }
    });

    if !yeni.notlar.is_empty() && ui.available_height() >= NOTLAR_EN_AZ {
        ui.add_space(if kisa { 4.0 } else { 12.0 });
        kart(ui, |ui| {
            ui.label(y(app.m(M::GuncellemeNotlar), 14.0).color(METIN()));
            ui.add_space(6.0);
            let yukseklik = (ui.available_height() - 16.0).max(40.0);
            tema::kaydirma(ui, egui::ScrollArea::vertical().max_height(yukseklik).min_scrolled_height(yukseklik.min(64.0)).auto_shrink([false, true]), |ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                for (baslik, metin) in &yeni.notlar {
                    let yazi = if *baslik { y(metin, 13.0).color(METIN()) } else { RichText::new(metin).size(13.0).color(SOLUK().lerp_to_gamma(METIN(), 0.3)) };
                    ui.add(egui::Label::new(yazi).wrap());
                }
            });
        });
    }
    (tekrar, sayfa.then(|| yeni.sayfa.clone()))
}

fn kart(ui: &mut egui::Ui, icerik: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new().fill(YUZEY()).stroke(Stroke::new(1.0, CIZGI())).corner_radius(tema::KOSE_KART).inner_margin(egui::Margin::same(16)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        icerik(ui);
    });
}

/// "v0.6.0 → v0.7.0" (ok çizilir: yazı tipinde olmayabilir)
fn surumler(ui: &mut egui::Ui, yeni: &str) {
    let yazi = FontId::new(14.0, tema::yari());
    let p = ui.painter().clone();
    let a = p.layout_no_wrap(format!("v{}", env!("CARGO_PKG_VERSION")), yazi.clone(), SOLUK());
    let b = p.layout_no_wrap(format!("v{yeni}"), yazi, VURGU());
    const ARA: f32 = 44.0;
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 22.0), Sense::hover());
    let sol = r.center().x - (a.size().x + ARA + b.size().x) / 2.0;
    let (ya, yb) = (r.center().y - a.size().y / 2.0, r.center().y - b.size().y / 2.0);
    let (ok_sol, ok_sag) = (sol + a.size().x + 14.0, sol + a.size().x + ARA - 14.0);
    p.galley(pos2(sol, ya), a, SOLUK());
    p.galley(pos2(ok_sag + 14.0, yb), b, VURGU());
    let (uc, st) = (pos2(ok_sag, r.center().y), Stroke::new(1.5, SOLUK()));
    p.line_segment([pos2(ok_sol, r.center().y), uc], st);
    p.line_segment([uc - vec2(4.5, 4.5), uc], st);
    p.line_segment([uc - vec2(4.5, -4.5), uc], st);
}

/// Dört aşama ve altında canlı ilerleme
fn asamalar(app: &Uygulama, ui: &mut egui::Ui) {
    // (etkin aşama, dolu oran, sağdaki ilerleme yazısı, bağlantı koptu mu)
    let (etkin, oran, miktar, koptu) = match &app.guncelleme.durum {
        Durum::Suruyor { asama: Asama::Indiriliyor { alinan, toplam }, .. } => {
            let oran = if *toplam > 0 { (*alinan as f64 / *toplam as f64).clamp(0.0, 1.0) as f32 } else { 0.0 };
            (0, oran, ilerleme_metni(*alinan, *toplam, app.ayarlar.dil), false)
        }
        Durum::Suruyor { asama: Asama::Bekleniyor, .. } => (0, 0.0, String::new(), true),
        Durum::Suruyor { asama: Asama::Dogrulaniyor, .. } => (1, 1.0, yuzde(100, app.ayarlar.dil), false),
        Durum::Suruyor { asama: Asama::Hazirlaniyor, .. } => (2, 1.0, yuzde(100, app.ayarlar.dil), false),
        _ => (3, 1.0, yuzde(100, app.ayarlar.dil), false),
    };
    let adlar = [M::GuncellemeIndiriliyor, M::GuncellemeDogrulaniyor, M::GuncellemeHazirlaniyor, M::GuncellemeYenidenBaslatiliyor];

    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
    let p = ui.painter();
    let hucre = r.width() / adlar.len() as f32;
    let merkez = |i: usize| pos2(r.left() + hucre * (i as f32 + 0.5), r.top() + 10.0);
    for (i, ad) in adlar.iter().enumerate() {
        if i > 0 {
            let renk = if i <= etkin { VURGU() } else { CIZGI() };
            p.line_segment([merkez(i - 1) + vec2(14.0, 0.0), merkez(i) - vec2(14.0, 0.0)], Stroke::new(1.5, renk));
        }
        let m = merkez(i);
        let renk = if i < etkin {
            ikon::ciz(p, Rect::from_center_size(m, vec2(18.0, 18.0)), Ikon::Onay, VURGU());
            SOLUK()
        } else if i == etkin {
            p.circle(m, 8.0, VURGU().gamma_multiply(0.18), Stroke::new(1.5, VURGU()));
            p.circle_filled(m, 3.5, VURGU());
            METIN()
        } else {
            p.circle_stroke(m, 8.0, Stroke::new(1.5, CIZGI()));
            SOLUK()
        };
        // Uzun çeviriler komşu aşamaya taşmasın
        let yazi = p.layout(app.m(*ad).to_owned(), FontId::new(12.0, tema::yari()), renk, hucre - 6.0);
        p.galley(pos2(m.x - yazi.size().x / 2.0, r.top() + 27.0), yazi, renk);
    }
    ui.add_space(12.0);

    let (cubuk, cevap) = ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
    cevap.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ProgressIndicator, true, format!("{} {miktar}", app.m(adlar[etkin]))));
    let p = ui.painter();
    p.rect_filled(cubuk, 4.0, YUZEY_UST());
    if oran > 0.0 {
        p.rect_filled(Rect::from_min_size(cubuk.min, vec2((cubuk.width() * oran).max(8.0), cubuk.height())), 4.0, VURGU());
    }
    ui.add_space(8.0);
    let (satir, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
    let p = ui.painter();
    let (sol, renk): (_, Color32) = if koptu { (M::GuncellemeYenidenDenenecek, UYARI()) } else { (adlar[etkin], SOLUK()) };
    p.text(satir.left_center(), Align2::LEFT_CENTER, app.m(sol), FontId::proportional(13.0), renk);
    p.text(satir.right_center(), Align2::RIGHT_CENTER, miktar, FontId::new(13.0, tema::yari()), METIN());
}

/// "%43 · 12,4 / 28,1 MB"; toplam bilinmiyorsa yalnızca inen miktar
fn ilerleme_metni(alinan: u64, toplam: u64, dil: Dil) -> String {
    let mb = |b: u64| {
        let s = format!("{:.1}", b as f64 / 1_048_576.0);
        if dil.ondalik_virgul() {
            s.replace('.', ",")
        } else {
            s
        }
    };
    if toplam == 0 {
        return format!("{} MB", mb(alinan));
    }
    format!("{} · {} / {} MB", yuzde(alinan.min(toplam).saturating_mul(100) / toplam, dil), mb(alinan), mb(toplam))
}

/// Türkçede "%43", diğer dillerde "43%"
fn yuzde(n: u64, dil: Dil) -> String {
    if dil == Dil::Turkce {
        format!("%{n}")
    } else {
        format!("{n}%")
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn ilerleme_yazisi() {
        assert_eq!(ilerleme_metni(12_582_912, 25_165_824, Dil::Turkce), "%50 · 12,0 / 24,0 MB");
        assert_eq!(ilerleme_metni(1_572_864, 0, Dil::English), "1.5 MB");
        assert_eq!(ilerleme_metni(30, 20, Dil::English), "100% · 0.0 / 0.0 MB");
    }
}
