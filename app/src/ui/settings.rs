//! Ayarlar paneli: solda sekmeler, sağda seçili sekmenin ayarları. Satır, grup ve denetimler `ayar_parcalari`nda.

use crate::app::Uygulama;
use crate::localization::{Dil, M};
use crate::ui::ayar_parcalari::{self as parca, ikincil_renk, Bas};
use crate::ui::ikon::{self, Ikon};
use crate::ui::kisayol::Kisayol;
use crate::ui::tema::{
    self, ipucu_metni, k, kalin, odak_halkasi, uzun, y, yari, CIZGI, KONTROL, KONTROL_BASILI, KOSE_KART, KOSE_KUCUK, METIN, PANEL, SOLUK, UYARI, VURGU, YUZEY,
};
use eframe::egui::{self, emath::GuiRounding as _};

/// Panelin boyutu: her sekmede aynı (sekme değişince pencere zıplamaz), küçük ekranda daralır
const GENISLIK: f32 = 780.0;
const YUKSEKLIK: f32 = 620.0;
/// Sekme sütunu
const SOL_GENISLIK: f32 = 188.0;
/// İçerik alanının yan boşluğu
const YAN: i8 = 24;
/// Pencerenin köşesi (`tema_uygula`: window_corner_radius)
const PENCERE_KOSE: u8 = 18;

/// Ayarlar kategorileri
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Hash)]
pub enum AyarSekmesi {
    #[default]
    Genel,
    Gorunum,
    Video,
    Kisayollar,
    Hesap,
    Hakkinda,
}

/// Geliştiriciye destek sayfası; yalnızca kullanıcı düğmeye basınca kendi tarayıcısında açılır
const DESTEK_SAYFASI: &str = "https://buymeacoffee.com/yusufbeyjz";

pub const SEKMELER: [(AyarSekmesi, Ikon, M); 6] = [
    (AyarSekmesi::Genel, Ikon::Ayar, M::AyarGenel),
    (AyarSekmesi::Gorunum, Ikon::Palet, M::AyarGorunum),
    (AyarSekmesi::Video, Ikon::Video, M::AyarVideo),
    (AyarSekmesi::Kisayollar, Ikon::Klavye, M::AyarKisayollar),
    (AyarSekmesi::Hesap, Ikon::Kisi, M::AyarHesap),
    (AyarSekmesi::Hakkinda, Ikon::Bilgi, M::AyarHakkinda),
];

/// Sol sütundaki sekme düğmesi: simge + ad
fn sekme_dugmesi(ui: &mut egui::Ui, simge: Ikon, ad: &str, secili: bool) -> bool {
    let (r, cevap) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 38.0), egui::Sense::click());
    cevap.widget_info(|| egui::WidgetInfo::selected(egui::Role::Tab, true, secili, ad));
    let t = ui.ctx().animate_bool(cevap.id.with("ust"), cevap.hovered() || secili);
    let p = ui.painter();
    if cevap.is_pointer_button_down_on() {
        p.rect_filled(r, KOSE_KUCUK, KONTROL_BASILI());
    } else if t > 0.0 {
        p.rect_filled(r, KOSE_KUCUK, KONTROL().gamma_multiply(if secili { 1.0 } else { 0.6 * t }));
    }
    odak_halkasi(p, r, KOSE_KUCUK, &cevap);
    let renk = ikincil_renk().lerp_to_gamma(METIN(), t);
    let simge_r = egui::Rect::from_center_size(egui::pos2(r.left() + 20.0, r.center().y), egui::vec2(18.0, 18.0));
    ikon::ciz(p, simge_r, simge, if secili { VURGU() } else { renk });
    p.text(egui::pos2(r.left() + 40.0, r.center().y), egui::Align2::LEFT_CENTER, ad, egui::FontId::new(13.5, yari()), renk);
    if cevap.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    cevap.clicked()
}

/// Tema seçeneği: temanın kendi renkleriyle küçük bir pencere önizlemesi, altında yuvarlak seçim işareti ve adı
fn tema_karosu(ui: &mut egui::Ui, w: f32, tema: tema::TemaTuru, ad: &str, secili: bool) -> bool {
    use egui::{pos2, vec2, Rect, Stroke, StrokeKind};
    const ONIZLEME: f32 = 92.0;
    let (r, c) = ui.allocate_exact_size(vec2(w, ONIZLEME + 34.0), egui::Sense::click());
    c.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, secili, ad));
    let t = ui.ctx().animate_bool(c.id.with("ust"), c.hovered());
    let s = ui.ctx().animate_bool_with_time(c.id.with("secili"), secili, 0.14);
    let kose = KOSE_KART;
    let o = Rect::from_min_size(r.min, vec2(w, ONIZLEME));
    let [zemin, yuzey, dugme, cizgi, yazi, vurgu] = tema::onizleme_renkleri(tema);
    let kenar = CIZGI().lerp_to_gamma(SOLUK(), 0.35 + 0.65 * t).lerp_to_gamma(VURGU(), s);
    let p = ui.painter();
    p.rect_filled(o, kose, zemin);
    {
        let p = p.with_clip_rect(o.shrink(2.0).intersect(ui.clip_rect()));
        // Sol panel: kanal satırları
        let sol = o.left() + (o.width() * 0.28).round();
        p.vline(sol, o.y_range(), Stroke::new(1.0, cizgi));
        for i in 0..4 {
            let yy = o.top() + 18.0 + i as f32 * 18.0;
            p.circle_filled(pos2(o.left() + 14.0, yy), 4.0, if i == 0 { vurgu } else { dugme });
            p.rect_filled(Rect::from_min_max(pos2(o.left() + 22.0, yy - 1.5), pos2(sol - 7.0, yy + 1.5)), 1.5, yazi.gamma_multiply(0.55));
        }
        // İçerik: başlık, araç düğmesi ve iki kart
        let (x0, x1) = (sol + 10.0, o.right() - 12.0);
        p.rect_filled(Rect::from_min_max(pos2(x0, o.top() + 13.0), pos2(x0 + (x1 - x0) * 0.4, o.top() + 18.0)), 2.5, yazi);
        p.rect_filled(Rect::from_min_max(pos2(x1 - 18.0, o.top() + 11.0), pos2(x1, o.top() + 20.0)), 3.0, dugme);
        let g = (x1 - x0 - 7.0) / 2.0;
        for i in 0..2 {
            let x = x0 + i as f32 * (g + 7.0);
            p.rect(Rect::from_min_max(pos2(x, o.top() + 30.0), pos2(x + g, o.top() + 62.0)), 4.0, yuzey, Stroke::new(1.0, cizgi), StrokeKind::Inside);
            p.rect_filled(Rect::from_min_max(pos2(x, o.top() + 69.0), pos2(x + g * 0.7, o.top() + 72.0)), 1.5, yazi.gamma_multiply(0.55));
        }
    }
    p.rect_stroke(o, kose, Stroke::new(1.0 + s, kenar), StrokeKind::Inside);
    if c.has_focus() {
        p.rect_stroke(o.expand(3.0), kose + 3.0, Stroke::new(1.5, METIN()), StrokeKind::Inside);
    }
    let alt = o.bottom() + 20.0;
    parca::secim_noktasi(ui, &c, pos2(r.left() + 10.0, alt), secili);
    let gal = crate::ui::tema::tek_satir(ui, ad, egui::FontId::new(13.0, yari()), METIN(), w - 28.0, false);
    ui.painter().galley_with_override_text_color(pos2(r.left() + 26.0, alt - gal.size().y / 2.0), gal, ikincil_renk().lerp_to_gamma(METIN(), t.max(s)));
    if c.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    c.clicked()
}

fn genel(ui: &mut egui::Ui, app: &mut Uygulama) {
    parca::grup(ui, |ui| {
        // Arayüz dili
        const DIL_G: f32 = 150.0;
        let etiket = app.m(M::DilEtiketi);
        let (_, yer) = parca::satir(ui, Bas::Simge(Ikon::Dunya), etiket, app.m(M::DilAciklama), DIL_G, false);
        let secili = Dil::TUMU.iter().position(|d| *d == app.ayarlar.dil).unwrap_or(0);
        let adlar: Vec<&str> = Dil::TUMU.iter().map(|d| d.ad()).collect();
        if let Some(i) = parca::denetim(ui, yer, |ui| tema::secim_kutusu(ui, DIL_G, etiket, secili, &adlar)) {
            app.dil_sec(Dil::TUMU[i]);
        }
        // İzleme geçmişi (kaydı ve gösterimi yöneten tek yer: `izleme_gecmisi.rs`)
        let mut gecmis = app.ayarlar.gecmis.acik();
        parca::anahtar(ui, Ikon::Gecmis, app.m(M::IzlemeGecmisi), app.m(M::IzlemeGecmisiAciklama), &mut gecmis);
        app.izleme_gecmisi_ayarla(gecmis);
        // Önbellek
        if parca::dugmeli(ui, Bas::Simge(Ikon::Disk), app.m(M::OnbellekBaslik), app.m(M::OnbellekAciklama), app.m(M::OnbellekTemizle), false) {
            app.onbellegi_temizle();
        }
    });
    parca::bolum(ui, app.m(M::ResmiOlmayanBaslik));
    parca::not(ui, app.m(M::ResmiOlmayanAciklama));
}

fn gorunum(ui: &mut egui::Ui, app: &mut Uygulama) {
    use tema::TemaTuru;
    parca::bolum(ui, app.m(M::TemaBaslik));
    let temalar = [
        (TemaTuru::Amoled, M::TemaAmoled, M::TemaAmoledAciklama),
        (TemaTuru::Siyah, M::TemaSiyah, M::TemaSiyahAciklama),
        (TemaTuru::Beyaz, M::TemaBeyaz, M::TemaBeyazAciklama),
    ];
    // Üç eşit karo, her biri kendi renkleriyle; altında seçili temanın açıklaması
    const ARA: f32 = 12.0;
    let w = ((ui.available_width() - 2.0 * ARA) / 3.0).floor();
    let mut secim = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = ARA;
        for (t, ad, _) in temalar {
            if tema_karosu(ui, w, t, app.m(ad), app.ayarlar.tema == t) {
                secim = Some(t);
            }
        }
    });
    if let Some(t) = secim {
        app.tema_sec(ui.ctx(), t);
    }
    if let Some((_, _, acik)) = temalar.iter().find(|(t, _, _)| *t == app.ayarlar.tema) {
        parca::dipnot(ui, app.m(*acik));
    }
    ui.add_space(20.0);
    parca::grup(ui, |ui| {
        olcek(ui, app);
        // Sinematik ışıklandırma (oynatıcının çark menüsündeki anahtarla aynı ayar)
        let mut ortam = app.ayarlar.ortam_modu;
        parca::anahtar(ui, Ikon::Ortam, app.m(M::OrtamModu), app.m(M::OrtamModuAciklama), &mut ortam);
        app.ortam_modu_ayarla(ortam);
    });
}

/// Arayüz ölçeği: standart (%100) etrafında %70–%130, %5 adımlı. Sağda adımlayıcı, altında kaydırıcı; standart dışındaysa
/// "Standarda dön". Kaydırıcı bırakılınca uygulanır (yakınlaştırma değişince imleç altındaki yerleşim kayardı).
fn olcek(ui: &mut egui::Ui, app: &mut Uygulama) {
    use crate::app::{olcek_sinirla, OLCEK_EN_AZ, OLCEK_EN_COK};
    let simdiki = olcek_sinirla(app.ayarlar.arayuz_boyutu);
    let taslak_id = egui::Id::unique("ayarlar_olcek_taslak");
    let gosterilen = ui.data(|d| d.get_temp::<f32>(taslak_id)).unwrap_or(simdiki);
    let mut yeni = None;
    let (_, yer) = parca::satir(ui, Bas::Simge(Ikon::Buyut), app.m(M::ArayuzOlcegi), app.m(M::ArayuzOlcegiAciklama), parca::ADIM_G, false);
    let yuzde = crate::ui::guncelleme::yuzde((gosterilen * 100.0).round() as u64, app.ayarlar.dil);
    let azalt = (app.m(M::Kucult), simdiki > OLCEK_EN_AZ + 0.001);
    let artir = (app.m(M::Buyut), simdiki < OLCEK_EN_COK - 0.001);
    if let Some(yon) = parca::denetim(ui, yer, |ui| parca::adimlayici(ui, &yuzde, azalt, artir)) {
        yeni = Some(simdiki + yon as f32 * 0.05);
    }
    parca::ic_alan(ui, parca::YAZI_X, |ui| {
        let aralik = parca::Aralik { en_az: OLCEK_EN_AZ, en_cok: OLCEK_EN_COK, adim: 0.05 };
        // Ortadaki etiket standarda döndürür
        let orta = if (gosterilen - 1.0).abs() < 0.001 { M::OlcekStandart } else { M::OlcekSifirla };
        let etiketler = [(OLCEK_EN_AZ, app.m(M::OlcekKompakt)), (1.0, app.m(orta)), (OLCEK_EN_COK, app.m(M::OlcekGenis))];
        yeni = parca::kaydirici(ui, taslak_id, app.m(M::ArayuzOlcegi), simdiki, &aralik, &etiketler).or(yeni);
    });
    if let Some(o) = yeni {
        app.olcek_sec(ui.ctx(), o);
    }
}

/// Video her zaman açık (uygulamanın asıl işi); burada görüntü/ses ve gecikme seçimi var
fn video(ui: &mut egui::Ui, app: &mut Uygulama) {
    parca::bolum(ui, app.m(M::OynatmaModu));
    let mut ses = app.ayarlar.ses_modu;
    parca::grup(ui, |ui| {
        for (m, ad, metin) in [(false, M::ModVideo, M::ModVideoAciklama), (true, M::ModSes, M::ModSesAciklama)] {
            if parca::secenek(ui, app.m(ad), app.m(metin), app.ayarlar.ses_modu == m) {
                ses = m;
            }
        }
    });
    app.ses_modu_ayarla(ui.ctx(), ses);
    parca::dipnot(ui, app.m(M::OynatmaModuAciklama));

    parca::bolum(ui, app.m(M::GecikmeBaslik));
    let mut dusuk = app.ayarlar.dusuk_gecikme;
    parca::grup(ui, |ui| {
        for (d, ad, metin) in [(true, M::GecikmeDusuk, M::GecikmeDusukAciklama), (false, M::GecikmeKararli, M::GecikmeKararliAciklama)] {
            if parca::secenek(ui, app.m(ad), app.m(metin), app.ayarlar.dusuk_gecikme == d) {
                dusuk = d;
            }
        }
    });
    if dusuk != app.ayarlar.dusuk_gecikme {
        app.gecikme_modu_ayarla(ui.ctx(), dusuk);
    }
    parca::dipnot(ui, app.m(M::GecikmeAciklama));
}

/// Klavye kısayolları: her satırda işi ve tuşu. Tuşlar `ui/kisayol.rs`'teki listeden gelir.
fn kisayollar(ui: &mut egui::Ui, app: &Uygulama) {
    let tus = |k: Kisayol| match k.tus() {
        egui::Key::Space => app.m(M::TusBosluk),
        t => t.name(),
    };
    parca::grup(ui, |ui| {
        for k in Kisayol::TUMU {
            let (simge, ad, metin) = match k {
                Kisayol::OynatDuraklat => (Ikon::Duraklat, M::KisayolDuraklat, M::KisayolDuraklatAciklama),
                Kisayol::Ses => (Ikon::Ses, M::KisayolSes, M::KisayolSesAciklama),
                Kisayol::TamEkran => (Ikon::TamEkran, M::KisayolTamEkran, M::KisayolTamEkranAciklama),
                Kisayol::Tiyatro => (Ikon::Tiyatro, M::KisayolTiyatro, M::KisayolTiyatroAciklama),
                Kisayol::YayiniYenile => (Ikon::Yenile, M::YayiniYenile, M::KisayolYenileAciklama),
            };
            // F11 her yerde tam ekrandır
            let tuslar = [tus(k), egui::Key::F11.name()];
            parca::kisayol(ui, simge, app.m(ad), app.m(metin), &tuslar[..if k == Kisayol::TamEkran { 2 } else { 1 }]);
        }
        parca::kisayol(ui, Ikon::Kapat, app.m(M::KisayolGeri), app.m(M::KisayolGeriAciklama), &["Esc"]);
    });
    parca::dipnot(ui, app.m(M::KisayolNot));
}

/// Geliştiriciye destek kartı: ödeme uygulamada yapılmaz, düğme Buy Me a Coffee sayfasını tarayıcıda açar
fn destek(ui: &mut egui::Ui, app: &Uygulama) {
    parca::grup(ui, |ui| {
        egui::Frame::new().inner_margin(egui::Margin::same(16)).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 16.0;
                let (r, _) = ui.allocate_exact_size(egui::vec2(52.0, 52.0), egui::Sense::hover());
                ui.painter().rect_filled(r, KOSE_KART, ikon::KAHVE_SARI);
                ikon::kahve_bardagi(ui.painter(), r.shrink(9.0));
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 0.0;
                    uzun(ui, k(app.m(M::DestekBaslik), 15.0).color(METIN()));
                    ui.add_space(4.0);
                    uzun(ui, egui::RichText::new(app.m(M::DestekMetin)).color(ikincil_renk()).size(12.5));
                    ui.add_space(12.0);
                    if destek_dugmesi(ui).on_hover_text(DESTEK_SAYFASI).clicked() {
                        crate::kick::oauth::tarayicida_ac(DESTEK_SAYFASI);
                    }
                    ui.add_space(10.0);
                    uzun(ui, egui::RichText::new(app.m(M::DestekNot)).color(SOLUK()).size(12.0));
                });
            });
        });
    });
}

/// "Buy Me a Coffee" düğmesi: markanın sarısı üstünde siyah yazı (her temada aynı), tarayıcıda açıldığını gösteren ok
fn destek_dugmesi(ui: &mut egui::Ui) -> egui::Response {
    const AD: &str = "Buy Me a Coffee";
    let gal = ui.painter().layout_no_wrap(AD.to_owned(), egui::FontId::new(14.0, kalin()), egui::Color32::BLACK);
    let (r, c) = ui.allocate_exact_size(egui::vec2(gal.size().x + 52.0, 38.0), egui::Sense::click());
    c.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, AD));
    let t = ui.ctx().animate_bool(c.id.with("ust"), c.hovered());
    let koyu = if c.is_pointer_button_down_on() { 0.2 } else { 0.09 * t };
    let p = ui.painter();
    p.rect_filled(r, tema::KOSE, ikon::KAHVE_SARI.lerp_to_gamma(egui::Color32::BLACK, koyu));
    if c.has_focus() {
        p.rect_stroke(r.shrink(2.0), tema::KOSE - 2.0, egui::Stroke::new(1.5, egui::Color32::BLACK), egui::StrokeKind::Inside);
    }
    parca::dis_ok(p, r.right_center() - egui::vec2(20.0, 0.0), egui::Color32::BLACK);
    p.galley(egui::pos2(r.left() + 16.0, r.center().y - gal.size().y / 2.0), gal, egui::Color32::BLACK);
    if c.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    c
}

fn hesap(ui: &mut egui::Ui, app: &mut Uygulama) {
    // 1) Kick hesabı: standart giriş (geliştirici uygulaması gerekmez)
    parca::grup(ui, |ui| match (app.oturum_kullanici.clone(), app.giris_bekleniyor) {
        (Some(ad), _) => {
            let tur = app.m(if app.oturum_web { M::OturumTuruWeb } else { M::OturumTuruOauth });
            if parca::dugmeli(ui, Bas::Avatar(&ad), &ad, tur, app.m(M::CikisYap), false) {
                app.cikis_yap();
            }
            if app.web_oturum_kayitli() {
                let (baslik, metin) = (app.m(M::TakipListesiBaslik), app.m(M::TakipListesiAciklama));
                if app.takip_cekiliyor && !app.takip_sessiz {
                    let (_, yer) = parca::satir(ui, Bas::Simge(Ikon::Kalp), baslik, metin, 20.0, false);
                    parca::denetim(ui, yer, |ui| ui.add(tema::Cark::new().size(18.0)));
                } else if parca::dugmeli(ui, Bas::Simge(Ikon::Kalp), baslik, metin, app.m(M::WebOturumSimdi), false) {
                    app.takip_cek();
                }
            }
        }
        (None, true) => {
            let (_, yer) = parca::satir(ui, Bas::Simge(Ikon::Kisi), app.m(M::HesapKick), app.m(M::GirisBekleniyor), 20.0, false);
            parca::denetim(ui, yer, |ui| ui.add(tema::Cark::new().size(18.0)));
        }
        (None, false) => {
            if parca::dugmeli(ui, Bas::Simge(Ikon::Kisi), app.m(M::HesapKick), app.m(M::GirisAciklama), app.m(M::GirisYapKisa), true) {
                app.giris_yap();
            }
        }
    });

    // 2) Gelişmiş, isteğe bağlı: kendi Kick geliştirici uygulaması (resmî API, OAuth)
    ui.add_space(parca::GRUP_ARASI);
    parca::grup(ui, |ui| {
        if !parca::acilir(ui, "gelismis_oauth", app.secret_kayitli, Ikon::Anahtar, app.m(M::GelismisBaslik), app.m(M::HesapsizBilgi)) {
            return;
        }
        parca::ic_alan(ui, parca::YAZI_X, |ui| {
            ui.add_space(4.0);
            let (etiket, ipucu) = (app.m(M::ClientIdEtiket), app.m(M::ClientIdIpucu));
            parca::metin_alani(ui, etiket, &mut app.ayarlar.client_id, ipucu, false);
            let (etiket, ipucu) = (app.m(M::ClientSecretEtiket), app.m(M::SecretIpucu));
            parca::metin_alani(ui, etiket, &mut app.secret_girdisi, ipucu, true);
            let (durum, renk) = if app.secret_kayitli { (M::SecretKayitli, VURGU()) } else { (M::SecretYok, ikincil_renk()) };
            uzun(ui, egui::RichText::new(app.m(durum)).color(renk).size(12.0));
            uzun(ui, egui::RichText::new(app.m(M::SecretBilgi)).color(SOLUK()).size(12.0));
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                if tema::birincil(ui, app.m(M::Kaydet)).clicked() {
                    app.kimlik_kaydet();
                }
                if app.oturum_kullanici.is_none() && ui.add_enabled_ui(app.kimlik_hazir(), |ui| tema::ikincil(ui, app.m(M::OauthGiris))).inner.clicked() {
                    app.oauth_giris_yap();
                }
                if app.secret_kayitli && tema::ikincil(ui, app.m(M::SecretSil)).clicked() {
                    app.secret_sil();
                }
            });
            if app.oturum_kullanici.is_none() && !app.kimlik_hazir() {
                ui.add_space(8.0);
                uzun(ui, egui::RichText::new(app.m(M::GirisOnce)).color(UYARI()).size(12.0));
            }
        });
    });
}

/// Kimlik ve güncelleme, destek, ilkeler, bağlantılar, özellikler ve yasal not
fn hakkinda(ui: &mut egui::Ui, app: &mut Uygulama) {
    parca::grup(ui, |ui| {
        kimlik(ui, app.m(M::HakkindaSlogan));
        // Ayırıcı burada logonun sol kenarından başlar; satır kendi alanının ilk satırı olduğu için ikinci çizgi çizmez
        let (x, y) = (ui.max_rect().x_range().shrink(16.0), ui.cursor().min.y);
        ui.painter().hline(x, y, egui::Stroke::new(1.0, CIZGI()));
        ui.scope(|ui| guncelleme_satiri(ui, app));
    });
    parca::dipnot(ui, app.m(M::GuncellemeGizlilik));

    ui.add_space(16.0);
    destek(ui, app);

    parca::bolum(ui, app.m(M::HakkindaGenelBakis));
    egui::Frame::new().inner_margin(egui::Margin::symmetric(4, 0)).show(ui, |ui| {
        uzun(ui, egui::RichText::new(app.m(M::HakkindaGiris)).size(13.0).color(METIN()));
    });
    ui.add_space(12.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
        for (simge, metin) in [(Ikon::Kilit, M::CipTelemetriYok), (Ikon::Onay, M::CipReklamYok), (Ikon::Ekran, M::CipYerel)] {
            parca::cip(ui, simge, app.m(metin));
        }
    });
    ui.add_space(16.0);
    parca::grup(ui, |ui| {
        if parca::acilir(ui, "hakkinda_ozellikler", false, Ikon::YildizDolu, app.m(M::HakkindaOzellikler), "") {
            parca::ic_alan(ui, 16.0, |ui| ozellikler(ui, app));
        }
    });

    // Tarayıcıda açılan sayfalar ve tanılama raporu
    ui.add_space(parca::GRUP_ARASI);
    let surum_notlari = format!("{}/tag/v{}", crate::guncelleme::SURUMLER_SAYFASI, env!("CARGO_PKG_VERSION"));
    let sorun = format!("{}/issues/new", crate::guncelleme::DEPO_SAYFASI);
    parca::grup(ui, |ui| {
        for (simge, ad, adres) in [
            (Ikon::Belge, M::BaglantiSurumNotlari, surum_notlari.as_str()),
            (Ikon::Kod, M::BaglantiDepo, crate::guncelleme::DEPO_SAYFASI),
            (Ikon::Bayrak, M::BaglantiSorunBildir, sorun.as_str()),
        ] {
            if parca::eylem(ui, simge, app.m(ad), true).on_hover_text(adres).clicked() {
                crate::kick::oauth::tarayicida_ac(adres);
            }
        }
        let ipucu = ipucu_metni(ui, app.m(M::SistemBilgisiAciklama));
        if parca::eylem(ui, Ikon::Kopyala, app.m(M::SistemBilgisiKopyala), false).on_hover_text(ipucu).clicked() {
            let rapor = crate::sistem_bilgisi::metin(app, ui.ctx());
            ui.ctx().copy_text(rapor);
            app.bildir(app.m(M::SistemBilgisiKopyalandi));
        }
    });

    ui.add_space(8.0);
    parca::dipnot(ui, app.m(M::HakkindaBagimsiz));
    parca::dipnot(ui, "© 2026 RustKicket");
}

/// Uygulamanın kimliği: logo, yanında ad + sürüm ve altında slogan. Yazılar ölçülüp logoya göre dikeyde ortalanır.
fn kimlik(ui: &mut egui::Ui, slogan: &str) {
    const LOGO: f32 = 52.0;
    let (r, cevap) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 84.0), egui::Sense::hover());
    let surum = concat!("v", env!("CARGO_PKG_VERSION"));
    cevap.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, format!("RustKicket {surum}, {slogan}")));
    let bosluk = (r.height() - LOGO) / 2.0;
    let logo = egui::Rect::from_min_size(r.min + egui::vec2(bosluk, bosluk), egui::Vec2::splat(LOGO)).round_to_pixels(ui.pixels_per_point());
    let p = ui.painter();
    p.image(logo_dokusu(ui, logo.width()).id(), logo, egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)), egui::Color32::WHITE);
    // Simgenin siyah zemini koyu temalarda karta karışmasın: kenarına ince bir çizgi (dosyada 256'da 4 boşluk var)
    p.rect_stroke(logo.shrink(LOGO / 64.0), LOGO * 0.22, egui::Stroke::new(1.0, egui::Color32::from_white_alpha(30)), egui::StrokeKind::Inside);

    let x = logo.right() + bosluk;
    let ad = egui::FontId::new(20.0, kalin());
    let (rust, kicket) = (p.layout_no_wrap("Rust".into(), ad.clone(), METIN()), p.layout_no_wrap("Kicket".into(), ad, VURGU()));
    let surum = p.layout_no_wrap(surum.into(), egui::FontId::new(11.0, yari()), VURGU());
    let slogan = tema::yerlestir(ui, slogan, egui::FontId::proportional(12.5), ikincil_renk(), r.right() - bosluk - x);
    let ust = r.center().y - (rust.size().y + 3.0 + slogan.size().y) / 2.0;
    let (ad_y, kicket_x) = (ust + rust.size().y / 2.0, x + rust.size().x);
    let hap = egui::Rect::from_min_size(egui::pos2(kicket_x + kicket.size().x + 10.0, ad_y - 10.0), surum.size() * egui::Vec2::X + egui::vec2(16.0, 20.0));
    p.rect_filled(hap, 10.0, VURGU().gamma_multiply(0.16));
    p.galley(hap.center() - surum.size() / 2.0, surum, VURGU());
    p.galley(egui::pos2(x, ust + rust.size().y + 3.0), slogan, ikincil_renk());
    p.galley(egui::pos2(x, ust), rust, METIN());
    p.galley(egui::pos2(kicket_x, ust), kicket, VURGU());
}

/// Uygulama simgesi (pencere ve kısayoldakiyle aynı dosya), çizileceği piksel boyutuna bir kez küçültülmüş
fn logo_dokusu(ui: &egui::Ui, boyut: f32) -> egui::TextureHandle {
    let px = (boyut * ui.pixels_per_point()).round() as usize;
    let kimlik = egui::Id::unique(("uygulama_logosu", px));
    if let Some(d) = ui.data(|d| d.get_temp::<egui::TextureHandle>(kimlik)) {
        return d;
    }
    let simge = crate::simge();
    let resim = image::RgbaImage::from_raw(simge.width, simge.height, simge.rgba).unwrap_or_default();
    let kucuk = image::imageops::resize(&resim, px as u32, px as u32, image::imageops::FilterType::Lanczos3);
    let doku = ui.ctx().load_texture("uygulama_logosu", egui::ColorImage::from_rgba_unmultiplied([px, px], &kucuk), egui::TextureOptions::LINEAR);
    ui.data_mut(|d| d.insert_temp(kimlik, doku.clone()));
    doku
}

/// Öne çıkan özellikler: iki sütunlu, kutusuz liste
fn ozellikler(ui: &mut egui::Ui, app: &Uygulama) {
    const LISTE: [(Ikon, M, M); 10] = [
        (Ikon::Ekran, M::OzHafifBaslik, M::OzHafif),
        (Ikon::Kilit, M::OzGizlilikBaslik, M::OzGizlilik),
        (Ikon::Oynat, M::OzOynaticiBaslik, M::OzOynatici),
        (Ikon::Ayar, M::OzKaliteBaslik, M::OzKalite),
        (Ikon::Sohbet, M::OzSohbetBaslik, M::OzSohbet),
        (Ikon::Kalp, M::OzTakipBaslik, M::OzTakip),
        (Ikon::Anahtar, M::OzGirisBaslik, M::OzGiris),
        (Ikon::Kulaklik, M::SesModuBaslik, M::OzSes),
        (Ikon::Palet, M::OzKisiselBaslik, M::OzKisisel),
        (Ikon::Pip, M::MiniOynatici, M::OzMini),
    ];
    const ARA: f32 = 24.0;
    let w = ((ui.available_width() - ARA) / 2.0).floor();
    for cift in LISTE.chunks(2) {
        ui.add_space(12.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = ARA;
            for (simge, baslik, metin) in cift {
                ui.vertical(|ui| {
                    ui.set_width(w);
                    ui.spacing_mut().interact_size.y = 18.0;
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        let (r, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                        ikon::ciz(ui.painter(), r, *simge, VURGU());
                        ui.add(egui::Label::new(y(app.m(*baslik), 13.0)).truncate());
                    });
                    ui.add_space(3.0);
                    uzun(ui, egui::RichText::new(app.m(*metin)).color(ikincil_renk()).size(12.0));
                });
            }
        });
    }
}

/// Güncellemeler: son denetimin sonucu ve elle denetim. Kurulabilecek yeni sürüm bulunursa bu pencere kapanır, güncelleme
/// ekranı gelir (`ui/guncelleme.rs`); burada yalnızca ertelenen ya da kurulamayan sürüm görünür.
fn guncelleme_satiri(ui: &mut egui::Ui, app: &mut Uygulama) {
    use crate::guncelleme::{Durum, Hata, Kurulum};
    let ctx = ui.ctx().clone();
    // Durum yazısı ve sürüm sayfası düğmesinin adresi (gerekiyorsa)
    let (durum, sayfa) = match &app.guncelleme.durum {
        Durum::Bos | Durum::Suruyor { .. } | Durum::Hazir { .. } => (format!("{} v{}", app.m(M::Surum), env!("CARGO_PKG_VERSION")), None),
        Durum::Denetleniyor => (app.m(M::GuncellemeDenetleniyor).to_owned(), None),
        Durum::Guncel => (app.m(M::GuncellemeGuncel).to_owned(), None),
        Durum::Hata { hata, .. } => {
            let m = if *hata == Hata::Ag { M::GuncellemeHataAg } else { M::GuncellemeHataSunucu };
            (app.m(m).to_owned(), Some(crate::guncelleme::SURUMLER_SAYFASI.to_owned()))
        }
        Durum::Yeni(ys) => {
            let m = match app.guncelleme.kurulum {
                _ if app.guncelleme.ertelendi => M::GuncellemeErtelendi,
                Kurulum::Gelistirme => M::GuncellemeElle,
                _ => M::GuncellemePaketYok,
            };
            (app.m(m).to_owned(), Some(ys.sayfa.clone()))
        }
    };
    let baslik = match &app.guncelleme.durum {
        Durum::Yeni(ys) => format!("{} v{}", app.m(M::GuncellemeYeni), ys.surum),
        _ => app.m(M::GuncellemeBaslik).to_owned(),
    };
    let bas = Bas::Simge(if matches!(app.guncelleme.durum, Durum::Guncel) { Ikon::Onay } else { Ikon::Yenile });
    if app.guncelleme.mesgul() {
        let (_, yer) = parca::satir(ui, bas, &baslik, &durum, 20.0, false);
        parca::denetim(ui, yer, |ui| ui.add(tema::Cark::new().size(18.0)));
    } else if parca::dugmeli(ui, bas, &baslik, &durum, app.m(M::GuncellemeDenetle), false) {
        app.guncellemeyi_denetle(&ctx);
    }
    if let Some(s) = sayfa {
        if parca::eylem(ui, Ikon::Belge, app.m(M::GuncellemeSayfa), true).on_hover_text(s.as_str()).clicked() {
            crate::kick::oauth::tarayicida_ac(&s);
        }
    }
}

/// Sekme sütunu: başlık ve sekmeler. Pencerenin sol köşelerine uyan kendi zemini var.
fn sekmeler(ui: &mut egui::Ui, app: &mut Uygulama, r: egui::Rect) {
    let kose = egui::CornerRadius { nw: PENCERE_KOSE, sw: PENCERE_KOSE, ne: 0, se: 0 };
    ui.painter().rect_filled(r, kose, PANEL().lerp_to_gamma(YUZEY(), 0.6));
    ui.painter().vline(r.right(), r.y_range(), egui::Stroke::new(1.0, CIZGI()));
    ui.scope_builder(egui::UiBuilder::new().max_rect(r.shrink2(egui::vec2(12.0, 18.0))), |ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.horizontal(|ui| {
            ui.set_min_height(30.0);
            ui.add_space(10.0);
            ui.label(k(app.m(M::Ayarlar), 18.0));
        });
        ui.add_space(12.0);
        for (s, simge, ad) in SEKMELER {
            if sekme_dugmesi(ui, simge, app.m(ad), app.ayar_sekmesi == s) {
                app.ayar_sekmesi = s;
            }
        }
    });
}

/// Seçili sekmenin başlığı ve kaydırılan içeriği. Dönüş: kapatma düğmesine basıldı mı.
fn icerik(ui: &mut egui::Ui, app: &mut Uygulama, r: egui::Rect) -> bool {
    let sekme = app.ayar_sekmesi;
    let baslik = SEKMELER.iter().find(|(s, ..)| *s == sekme).map_or("", |(.., ad)| app.m(*ad));
    let ust = egui::Rect::from_min_size(r.min + egui::vec2(f32::from(YAN), 17.0), egui::vec2(r.width() - f32::from(YAN) - 14.0, 34.0));
    let kapat = ui
        .scope_builder(egui::UiBuilder::new().max_rect(ust).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| {
            let kapat = ikon::dugme(ui, Ikon::Kapat, 34.0, app.m(M::Kapat)).clicked();
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| ui.label(k(baslik, 20.0)));
            kapat
        })
        .inner;
    let alt = egui::Rect::from_min_max(egui::pos2(r.left(), ust.bottom() + 8.0), r.max - egui::vec2(4.0, 2.0));
    ui.scope_builder(egui::UiBuilder::new().max_rect(alt), |ui| {
        // Her sekmenin kendi kaydırma konumu; geçiş animasyonları sekmeler arasında karışmaz
        let alan = egui::ScrollArea::vertical().id_salt(sekme).auto_shrink([false, false]);
        tema::kaydirma(ui, alan, |ui| {
            egui::Frame::new().inner_margin(egui::Margin { left: YAN, right: 0, top: 8, bottom: 24 }).show(ui, |ui| {
                // Genişlik sabit: kaydırma çubuğu sağ boşlukta durur, görünüp kaybolunca satırlar kaymaz
                ui.set_width(r.width() - 2.0 * f32::from(YAN));
                ui.spacing_mut().item_spacing.y = 0.0;
                match sekme {
                    AyarSekmesi::Genel => genel(ui, app),
                    AyarSekmesi::Gorunum => gorunum(ui, app),
                    AyarSekmesi::Video => video(ui, app),
                    AyarSekmesi::Kisayollar => kisayollar(ui, app),
                    AyarSekmesi::Hesap => hesap(ui, app),
                    AyarSekmesi::Hakkinda => hakkinda(ui, app),
                }
            });
        });
    });
    kapat
}

/// `ust`: pencerenin başlık çubuğu yüksekliği (orası perdeyle örtülmez: pencere taşınabilir, küçültülebilir)
pub fn goster(app: &mut Uygulama, ctx: &egui::Context, ust: f32) {
    if !app.ayarlar_acik {
        return;
    }
    let ekran = ctx.content_rect();
    let sayfa = egui::Rect::from_min_max(egui::pos2(ekran.left(), ekran.top() + ust), ekran.max);
    // Kenardaki birkaç nokta boş kalır: pencere kenarından boyutlandırma çalışmaya devam eder
    let alan = sayfa.shrink(5.0);
    egui::Area::new(egui::Id::unique("ayarlar_penceresi")).fixed_pos(alan.min).constrain(false).sense(egui::Sense::hover()).show(ctx, |ui| {
        let perde = ui.allocate_rect(alan, egui::Sense::click());
        ui.painter().with_clip_rect(ekran).rect_filled(sayfa, 0.0, egui::Color32::from_black_alpha(120));
        let boyut = egui::vec2(GENISLIK, YUKSEKLIK).min(alan.size() - egui::vec2(30.0, 30.0)).floor();
        let r = egui::Rect::from_min_size((alan.center() - boyut / 2.0).round(), boyut);
        let govde = ui.interact(r, ui.scope_id().with("govde"), egui::Sense::click());
        let cerceve = egui::Frame::window(ui.style());
        ui.painter().add(cerceve.shadow.as_shape(r, PENCERE_KOSE));
        ui.painter().rect(r, PENCERE_KOSE, cerceve.fill, cerceve.stroke, egui::StrokeKind::Outside);
        let (sol, sag) = r.split_left_right_at_x(r.left() + SOL_GENISLIK);
        sekmeler(ui, app, sol);
        let kapat = icerik(ui, app, sag);
        // Boşluğa tıklayınca kapanır; açık bir menü varsa o tıklama yalnızca menüyü kapatır
        let menu_acik = egui::Popup::is_any_open(ctx);
        let disari = perde.clicked() && !govde.contains_pointer() && !menu_acik;
        if kapat || disari {
            app.ayarlari_kapat();
        }
    });
}
