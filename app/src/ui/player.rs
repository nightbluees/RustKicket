//! İzle sayfası: video, video üstü kontrol çubuğu (otomatik gizlenir), kanal bilgisi.

use crate::app::{SeciliKanal, Uygulama, VideoDurumu};
use crate::arkaplan::ResimTuru;
use crate::localization::{sistem_metni, Dil, M};
use crate::ui::cift_tik::cift_tiklandi;
use crate::ui::ikon::{self, Ikon};
use crate::ui::tema::{self, ARKA_PLAN, SOLUK, VURGU, YUZEY};
use eframe::egui::{self, Color32};

pub fn goster(app: &mut Uygulama, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    // Çevrimdışı kanalda oynatıcı yok: tam ekran / tiyatro anlamsız, normal sayfaya dönülür
    if app.video_durumu == VideoDurumu::Cevrimdisi {
        if app.tam_ekran {
            app.tam_ekran_ayarla(&ctx, false);
        }
        app.tiyatro = false;
    }
    let tam = app.tam_ekran;
    let kenar = if tam || app.tiyatro { 0 } else { 20 };
    // Kaydırılabilir sayfada sağ kenar daha dar: kaydırma çubuğu kenara yakın durur, içerikle çubuk
    // arasındaki boşluk `kaydirilabilir_sayfa` içinde verilir
    let mut cerceve = egui::Margin::same(kenar);
    if kenar > 0 {
        cerceve.right = 8;
    }
    egui::CentralPanel::default().frame(egui::Frame::new().fill(if tam { Color32::BLACK } else { ARKA_PLAN() }).inner_margin(cerceve)).show(ui, |ui| {
        if !tam {
            // Sinematik ışık sayfanın en altındadır (kenar boşluklarına da yayılır): yeri şimdi ayrılır, videonun
            // konumu yerleşimden sonra belli olunca doldurulur
            app.isik_yeri_ayir(ui);
            if !app.tiyatro {
                kaydirilabilir_sayfa(app, ui, &ctx);
                return;
            }
        }
        // Tam ekran ve tiyatro: yalnızca video, tüm alanı doldurur (görüntü içinde oranı korunur). Tiyatroda kanal bilgisi ve
        // takip düğmesi Kick'in sitesindeki gibi görünmez; Esc ya da T normal görünüme döndürür
        let alan = ui.available_rect_before_wrap();
        let video = egui::Rect::from_min_size(alan.min, egui::vec2(alan.width(), alan.height().max(120.0)));
        video_alani(app, ui, &ctx, video);
        ui.allocate_rect(alan, egui::Sense::hover());
    });
}

fn video_alani(app: &mut Uygulama, ui: &mut egui::Ui, ctx: &egui::Context, video: egui::Rect) {
    let koseler = if app.tam_ekran || app.tiyatro { 0.0 } else { tema::KOSE_KART };
    // Önce tüm alanı tıklanabilir yap; kontroller üstte çizildiği için öncelikli. Tek tıklama yalnızca kontrolleri gösterir;
    // duraklatma ve devam ettirme kontrol çubuğundaki düğmeden ya da Boşluk tuşundan yapılır
    let cevap = ui.interact(video, ui.scope_id().with("video"), egui::Sense::click());
    // Kontrol düğmeleri video alanını örttüğünde de "üzerinde" sayılmalı: dikdörtgen kontrolü kullanılır
    let ustunde = ui.rect_contains_pointer(video);
    // Klavye odağı görüntüye gelince kontroller açılır: sonraki Sekme oynat/duraklat düğmesine gider. Fareyle odak kalmaz
    if cevap.clicked_by(egui::PointerButton::Primary) {
        cevap.surrender_focus();
    }
    let odakta = cevap.has_focus();
    // Sekme ile görüntüye gelinmişse Boşluk/Enter buradan oynatır ya da duraklatır (fare tıklaması bir şey yapmaz)
    if cevap.clicked() && !cevap.clicked_by(egui::PointerButton::Primary) && !app.pip_acik() {
        app.oynat_duraklat(ctx);
    }
    if odakta || (ustunde && ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO || i.pointer.any_pressed())) {
        app.son_hareket = std::time::Instant::now();
    }
    // Ekrandaki fiziksel piksel genişliğine göre çözme boyutunu ayarla
    // (mini oynatıcı açıkken boyutu o pencere belirler)
    if !app.pip_acik() {
        app.video_alani(video.width() * ctx.pixels_per_point());
    }

    let p = ui.painter().clone();
    p.rect_filled(video, koseler, Color32::BLACK);
    let mut cizildi = false;
    if app.pip_acik() {
        mini_oynatici_ekrani(app, ui, &p, video, koseler);
        cizildi = true;
    } else if app.yalniz_ses_caliyor()
        && app.acilis.as_ref().is_none_or(|a| a.bitti())
        && matches!(app.video_durumu, VideoDurumu::Oynuyor | VideoDurumu::Duraklatildi | VideoDurumu::Tampon(_))
    {
        // Ses modu: görüntü yok; sabit (canlandırmasız, ek çizim yükü yok) bilgi ekranı
        ses_modu_ekrani(app, ui, &p, video, koseler);
        cizildi = true;
    } else if let Some(doku) = &app.video_doku {
        let [w, h] = doku.resolution();
        let ko = w as f32 / h.max(1) as f32;
        let (gw, gh) = if video.width() / video.height() > ko { (video.height() * ko, video.height()) } else { (video.width(), video.width() / ko) };
        let r = egui::Rect::from_center_size(video.center(), egui::vec2(gw, gh));
        ortam_isigi(app, ctx, &p, video, r);
        egui::Image::from_texture(egui::load::SizedTexture::from_handle(doku)).corner_radius(koseler).paint_at(ui, r);
        cizildi = true;
    }

    // Yükleme dairesi ve durum yazısı (mini oynatıcı açıkken ikisini de o pencere gösterir)
    let yukleme = app.yukleme().filter(|_| app.secili.is_some() && !app.pip_acik());
    let (b, a) = match (&app.secili, &app.video_durumu) {
        _ if app.pip_acik() => (String::new(), String::new()),
        (None, _) => (app.m(M::YayinSecilmedi).to_string(), app.m(M::YayinSecilmediAciklama).to_string()),
        // Yalnızca ilk kurulumdan sonra: Windows yeni dosyaları tararken yüzde uzun süre duruyor, nedeni yazılır
        (_, VideoDurumu::Hazirlaniyor) if app.video_bekliyor.is_some_and(|t| t.elapsed() > std::time::Duration::from_secs(5)) => {
            (app.m(M::VideoBileseniHazirlaniyor).to_string(), String::new())
        }
        (_, VideoDurumu::YenidenDeneniyor) => (app.m(M::VideoYenidenDeneniyor).to_string(), String::new()),
        (_, VideoDurumu::Cevrimdisi) => (app.m(M::KanalCevrimdisi).to_string(), String::new()),
        (_, VideoDurumu::Hata(e)) => (app.m(M::VideoKullanilamiyor).to_string(), e.clone()),
        _ => (String::new(), String::new()),
    };
    let mesaj_var = !b.is_empty();
    if cizildi && mesaj_var {
        p.rect_filled(video, koseler, Color32::from_black_alpha(150));
    }
    if let Some(y) = yukleme {
        let cap = 76.0_f32.min(video.height() * 0.34);
        tema::yukleme_dairesi(ui, &p, video.center(), cap, y, cizildi && !mesaj_var);
        if mesaj_var {
            p.text(video.center() + egui::vec2(0.0, cap / 2.0 + 26.0), egui::Align2::CENTER_CENTER, b, egui::FontId::proportional(14.0), SOLUK());
        }
    } else if mesaj_var {
        p.text(video.center() - egui::vec2(0.0, 12.0), egui::Align2::CENTER_CENTER, b, egui::FontId::new(18.0, tema::yari()), tema::METIN());
        p.text(video.center() + egui::vec2(0.0, 14.0), egui::Align2::CENTER_CENTER, a, egui::FontId::proportional(13.0), SOLUK());
    }
    if app.video_durumu == VideoDurumu::Duraklatildi && !app.pip_acik() {
        let r = egui::Rect::from_center_size(video.center(), egui::vec2(72.0, 72.0));
        // Durum işareti, düğme değil: "oynat" simgesi tıklanacak yer sanılırdı (devam: duraklatılmışken hep görünen çubuktan)
        p.circle_filled(r.center(), 36.0, Color32::from_black_alpha(150));
        ikon::ciz(&p, r.shrink(20.0), Ikon::Duraklat, Color32::WHITE);
    }

    if app.secili.is_some()
        && app.kontroller_gorunur(ctx)
        && (ustunde || odakta || app.kalite_menusu || app.kisayol_yeni() || cubuk_odakta(ctx) || app.video_durumu != VideoDurumu::Oynuyor)
    {
        kontrol_cubugu(app, ui, ctx, video);
    } else if ustunde && app.tam_ekran {
        ctx.set_cursor_icon(egui::CursorIcon::None);
    }
    // Görüntü burada değilse (mini oynatıcıda) ya da üstünde menü/panel açıksa tıklamalar onların işidir
    if cift_tiklandi(ui, &cevap, app.kalite_menusu || app.ayarlar_acik || app.pip_acik()) {
        let yeni = !app.tam_ekran;
        app.tam_ekran_ayarla(ctx, yeni);
    }
}

/// Sinematik ışıklandırma: görüntünün renklerindeki ışık. Sayfa zeminine (videonun arkasına) çizilir; tiyatroda görüntü alanı
/// doldurmuyorsa yanlardaki siyah boşluklara da yayılır. Açıp kapatınca yumuşakça belirir/söner. Tam ekranda çizilmez.
fn ortam_isigi(app: &Uygulama, ctx: &egui::Context, p: &egui::Painter, video: egui::Rect, goruntu: egui::Rect) {
    let guc = ctx.animate_bool_with_time(egui::Id::unique("ortam_isigi"), app.ayarlar.ortam_modu, 0.4);
    let Some(doku) = &app.isik_doku else { return };
    if guc <= 0.0 {
        return;
    }
    let sekil = || {
        let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
        egui::Shape::image(doku.id(), crate::video::ortam::isik_alani(goruntu), uv, Color32::WHITE.gamma_multiply(guc))
    };
    // Sayfa, sol panel, sohbet ve üst menü: hepsinde aynı ışık; her biri kendi alanına düşen parçasını gösterir
    for (zemin, yer) in &app.isik_yerleri {
        zemin.set(*yer, sekil());
    }
    if app.tiyatro && (video.width() - goruntu.width() > 1.0 || video.height() - goruntu.height() > 1.0) {
        p.with_clip_rect(video.intersect(p.clip_rect())).add(sekil());
    }
}

/// Yayın mini oynatıcıdayken videonun yerindeki ekran: ne olduğu ve geri getirme düğmesi
fn mini_oynatici_ekrani(app: &mut Uygulama, ui: &mut egui::Ui, p: &egui::Painter, video: egui::Rect, koseler: f32) {
    p.rect_filled(video, koseler, YUZEY());
    let m = video.center() - egui::vec2(0.0, 40.0);
    ikon::ciz(p, egui::Rect::from_center_size(m, egui::vec2(44.0, 44.0)), Ikon::Pip, SOLUK());
    p.text(m + egui::vec2(0.0, 42.0), egui::Align2::CENTER_CENTER, app.m(M::MiniOynaticida), egui::FontId::new(16.0, tema::yari()), tema::METIN());
    let metin = app.m(M::AnaPencereyeDon);
    let gal = p.layout_no_wrap(metin.to_string(), egui::FontId::new(13.5, tema::yari()), tema::METIN());
    let dugme = egui::Rect::from_center_size(m + egui::vec2(0.0, 84.0), egui::vec2(gal.size().x + 32.0, 36.0));
    if dugme.bottom() > video.bottom() - CUBUK_KENAR_ALT - ikon::VIDEO_DUGME - 4.0 {
        return; // alçak videoda kontrol çubuğundaki düğme yeter
    }
    let cevap = ui.interact(dugme, ui.scope_id().with("mini_oynaticidan_don"), egui::Sense::click());
    cevap.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, metin));
    p.rect_filled(dugme, tema::KOSE, tema::kontrol_zemini(ui, &cevap, false));
    tema::odak_halkasi(p, dugme, tema::KOSE, &cevap);
    p.galley(dugme.center() - gal.size() / 2.0, gal, tema::METIN());
    if cevap.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if cevap.clicked() {
        app.pip_kapat(ui.ctx(), true);
    }
}

fn ses_modu_ekrani(app: &mut Uygulama, ui: &mut egui::Ui, p: &egui::Painter, video: egui::Rect, koseler: f32) {
    p.rect_filled(video, koseler, tema::YUZEY());
    // Açık temada karartma yok: beyaz yüzey griye dönüp kirli görünüyordu (kontrol çubuğunun kendi karartması var)
    if app.ayarlar.tema != tema::TemaTuru::Beyaz {
        tema::dikey_gecis_alt_koseli(&p.with_clip_rect(video), video, Color32::TRANSPARENT, Color32::from_black_alpha(90), koseler);
    }
    let m = video.center() - egui::vec2(0.0, 26.0);
    let k = app.secili.clone();
    if let Some(k) = &k {
        let doku = k.avatar.clone().or_else(|| app.v2.as_ref().and_then(|v| v.avatar.clone())).and_then(|u| app.resim(&u, ResimTuru::Avatar));
        p.circle_stroke(m, 42.0, egui::Stroke::new(2.0, VURGU()));
        tema::avatar_ciz(ui, m, 38.0, doku.as_ref(), &k.slug);
    }
    // Avatarın sağ altında kulaklık rozeti
    let rozet = egui::Rect::from_center_size(m + egui::vec2(30.0, 30.0), egui::vec2(26.0, 26.0));
    p.circle_filled(rozet.center(), 15.0, VURGU());
    ikon::ciz(p, rozet.shrink(4.0), Ikon::Kulaklik, Color32::BLACK);
    p.text(m + egui::vec2(0.0, 62.0), egui::Align2::CENTER_CENTER, app.m(M::SesModuBaslik), egui::FontId::new(17.0, tema::kalin()), tema::METIN());
    p.text(m + egui::vec2(0.0, 86.0), egui::Align2::CENTER_CENTER, app.m(M::SesModuAciklamaKisa), egui::FontId::proportional(13.0), SOLUK());
    // "Görüntüyü aç": ses modundan tek tıkla çıkış (giriş çark menüsünde). Kontrol çubuğuyla çakışacak kadar
    // alçak videoda çizilmez (çıkış yine çark menüsünden).
    // Görüntü arkada açılırken ses sürer: düğme yerini durum yazısına bırakır (yeniden tıklanmaz).
    let aciliyor = app.goruntu_aciliyor();
    let metin = app.m(if aciliyor { M::GoruntuAciliyor } else { M::VideoModunaGec });
    let gal = p.layout_no_wrap(metin.to_string(), egui::FontId::new(13.5, tema::yari()), tema::METIN());
    let dugme = egui::Rect::from_center_size(m + egui::vec2(0.0, 124.0), egui::vec2(gal.size().x + 50.0, 36.0));
    if dugme.bottom() > video.bottom() - CUBUK_KENAR_ALT - ikon::VIDEO_DUGME - 12.0 {
        return;
    }
    if aciliyor {
        let r = egui::Rect::from_center_size(egui::pos2(dugme.left() + 20.0, dugme.center().y), egui::vec2(16.0, 16.0));
        tema::Cark::new().size(16.0).color(VURGU()).paint_at(ui, r);
        p.galley(egui::pos2(dugme.left() + 34.0, dugme.center().y - gal.size().y / 2.0), gal, tema::METIN());
        return;
    }
    let cevap = ui.interact(dugme, ui.scope_id().with("ses_modu_cikis"), egui::Sense::click());
    cevap.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, metin));
    p.rect_filled(dugme, tema::KOSE, tema::kontrol_zemini(ui, &cevap, false));
    tema::odak_halkasi(p, dugme, tema::KOSE, &cevap);
    let ikon_r = egui::Rect::from_center_size(egui::pos2(dugme.left() + 20.0, dugme.center().y), egui::vec2(16.0, 16.0));
    ikon::ciz(p, ikon_r, Ikon::Ekran, tema::METIN());
    p.galley(egui::pos2(dugme.left() + 34.0, dugme.center().y - gal.size().y / 2.0), gal, tema::METIN());
    if cevap.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if cevap.clicked() {
        app.ses_modu_ayarla(ui.ctx(), false);
        app.son_hareket = std::time::Instant::now();
    }
}

/// Kontrol çubuğu ölçüleri: tüm düğmeler `ikon::VIDEO_DUGME` (36), ikonlar 20; grup içi 4, gruplar arası 10;
/// sağ/sol kenar 12, alt kenar 8 (köşedeki tam ekran düğmesi kenara yapışmaz). Düğmelerin kendi iç boşluğu (ikon
/// çevresinde 8) da göze boşluk olarak görünür: gruplar arası görünen mesafe ≈ 8 + 10 + 8 = 26.
const GRUP_ICI: f32 = 4.0;
const GRUP_ARASI: f32 = 10.0;
const CUBUK_KENAR_X: f32 = 12.0;
const CUBUK_KENAR_ALT: f32 = 8.0;

/// Klavye odağı kontrol çubuğundayken çubuk gizlenmez (fare videonun dışında olsa da)
fn cubuk_odak_id() -> egui::Id {
    egui::Id::unique("oynatici_cubuk_odakta")
}

fn cubuk_odakta(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(cubuk_odak_id())).unwrap_or(false)
}

/// Düzen: [oynat · ses · kaydırıcı] | [süre · ● CANLI · gecikme] ……… [yenile] | [⚙ kalite] | [sohbet · tiyatro · tam ekran]
fn kontrol_cubugu(app: &mut Uygulama, ui: &mut egui::Ui, ctx: &egui::Context, video: egui::Rect) {
    let cubuk = egui::Rect::from_min_max(
        egui::pos2(video.left() + CUBUK_KENAR_X, video.bottom() - CUBUK_KENAR_ALT - ikon::VIDEO_DUGME),
        egui::pos2(video.right() - CUBUK_KENAR_X, video.bottom() - CUBUK_KENAR_ALT),
    );
    // Geçiş iki parça: düğme satırının üstünde şeffaftan %59'a, satır boyunca %59'dan %86'ya. Böylece açık
    // sahnelerde de satırın üst kenarındaki ikonlar okunur (önceden orada ~%40 siyahtı).
    let p = ui.painter().with_clip_rect(video);
    let ust = egui::Rect::from_min_max(egui::pos2(video.left(), cubuk.top() - 56.0), egui::pos2(video.right(), cubuk.top()));
    tema::dikey_gecis(&p, ust, Color32::TRANSPARENT, Color32::from_black_alpha(150));
    let alt = egui::Rect::from_min_max(egui::pos2(video.left(), cubuk.top()), video.right_bottom());
    // Alt köşeler videonunki gibi yuvarlak (açık temada karartmanın sivri köşeleri dışarı taşıyordu)
    let kose = if app.tam_ekran || app.tiyatro { 0.0 } else { tema::KOSE_KART };
    tema::dikey_gecis_alt_koseli(&p, alt, Color32::from_black_alpha(150), Color32::from_black_alpha(220), kose);
    // Düğmelerin arasına ve yazılara yapılan tıklama görüntüye geçmez (çift tıklama tam ekran yapmasın)
    ui.interact(alt, ui.scope_id().with("kontrol_cubugu"), egui::Sense::CLICK);
    let mut cui = ui.new_child(egui::UiBuilder::new().max_rect(cubuk).layout(egui::Layout::left_to_right(egui::Align::Center)));
    let cui = &mut cui;
    cui.spacing_mut().item_spacing.x = GRUP_ICI;
    let mut hareket = false;
    let mut odak = false;

    // ── Oynatma grubu ──
    let duraklatildi = app.video_durumu == VideoDurumu::Duraklatildi;
    let (ik, ip) = if duraklatildi { (Ikon::Oynat, app.m(M::Oynat)) } else { (Ikon::Duraklat, app.m(M::Duraklat)) };
    let c = ikon::video_dugme(cui, ik, ip);
    odak |= c.has_focus();
    if c.clicked() {
        app.oynat_duraklat(ctx);
        hareket = true;
    }
    let (ik, ip) = if app.ayarlar.sessiz || app.ayarlar.ses <= 0.001 { (Ikon::SesKapali, app.m(M::SesiAc)) } else { (Ikon::Ses, app.m(M::SesiKapat)) };
    let c = ikon::video_dugme(cui, ik, ip);
    odak |= c.has_focus();
    if c.clicked() {
        app.sesi_ac_kapat();
        hareket = true;
    }
    let ses_adi = app.m(M::SesSeviyesi);
    cui.scope(|ui| {
        ui.spacing_mut().slider_width = 88.0;
        ui.spacing_mut().interact_size.y = 14.0;
        // egui'nin kendi çizimi burada bozuk görünüyordu: topuz, ray ile aynı yarı saydam rengi kullandığı için
        // içinden beyaz dolgu görünüyordu; dolgu da köşe yuvarlaklığı kadar topuzun ötesine taşıyordu. Bu yüzden
        // egui yalnızca etkileşimi (sürükleme, tıklama, klavye) yapar; ray, dolgu ve topuzu aşağıda biz çizeriz.
        {
            let v = ui.visuals_mut();
            v.selection.bg_fill = Color32::TRANSPARENT;
            for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
                w.bg_fill = Color32::TRANSPARENT;
                w.weak_bg_fill = Color32::TRANSPARENT;
                w.fg_stroke = egui::Stroke::NONE;
                w.bg_stroke = egui::Stroke::NONE;
            }
        }
        let ses = ui.add(egui::Slider::new(&mut app.ayarlar.ses, 0.0..=1.0).show_value(false));
        {
            let r = ses.rect;
            let yaricap = 6.0;
            let y = r.center().y;
            // egui fareyi rayın iki ucundan `yükseklik / 2.5` içeride eşler; topuz imlecin tam altında kalsın
            let pay = r.height() / 2.5;
            let (sol, sag) = (r.left() + pay, r.right() - pay);
            let x = egui::lerp(sol..=sag, app.ayarlar.ses.clamp(0.0, 1.0));
            let ray = egui::Rect::from_min_max(egui::pos2(sol, y - 2.0), egui::pos2(sag, y + 2.0));
            let p = ui.painter();
            p.rect_filled(ray, 2.0, Color32::from_white_alpha(60));
            p.rect_filled(egui::Rect::from_min_max(ray.min, egui::pos2(x, ray.max.y)), 2.0, Color32::WHITE);
            let buyut = if ses.hovered() || ses.dragged() { 1.0 } else { 0.0 };
            p.circle_filled(egui::pos2(x, y), yaricap + buyut, Color32::WHITE);
            if ses.has_focus() {
                p.circle_stroke(egui::pos2(x, y), yaricap + 3.0, egui::Stroke::new(1.5, VURGU()));
            }
        }
        // Ekran okuyucu: kaydırıcının adı ve değeri
        let deger = app.ayarlar.ses;
        ses.widget_info(|| {
            let mut bilgi = egui::WidgetInfo::labeled(egui::Role::Slider, true, ses_adi);
            bilgi.value = Some(f64::from(deger) * 100.0);
            bilgi
        });
        odak |= ses.has_focus();
        if ses.changed() {
            if app.ayarlar.sessiz && app.ayarlar.ses > 0.0 {
                app.ayarlar.sessiz = false;
            }
            app.ses_uygula();
            hareket = true;
        }
        if ses.drag_stopped() || (ses.changed() && !ses.dragged()) {
            app.ayarlari_kaydet_sessiz();
        }
    });
    // ── Bilgi grubu ──
    cui.add_space(GRUP_ARASI - GRUP_ICI);
    // Dar çubukta (sohbet açık, küçük pencere) yazılar sağdaki düğmelerle çakışmasın: önce kalite adı,
    // daha da darsa yayın süresi gizlenir
    let genislik = cubuk.width();
    let sure_goster = genislik >= 540.0;
    let kalite_adi_goster = genislik >= 680.0;
    // Yayın süresi
    if let Some(b) = app.secili.as_ref().and_then(|k| k.baslangic).filter(|_| sure_goster) {
        cui.label(tema::y(crate::zaman::sure_bicimle(crate::zaman::simdi() - b), 14.0).color(Color32::WHITE));
        cui.add_space(GRUP_ARASI / 2.0 - GRUP_ICI);
    }
    ctx.request_repaint_after(std::time::Duration::from_millis(1000));
    // ● CANLI
    let gal = cui.painter().layout_no_wrap(app.m(M::Canli).to_string(), egui::FontId::new(13.0, tema::kalin()), Color32::WHITE);
    let (r, canli_cevap) = cui.allocate_exact_size(egui::vec2(gal.size().x + 22.0, 28.0), egui::Sense::hover());
    cui.painter().circle_filled(egui::pos2(r.left() + 8.0, r.center().y), 4.0, VURGU());
    cui.painter().galley(egui::pos2(r.left() + 18.0, r.center().y - gal.size().y / 2.0), gal, Color32::WHITE);
    // Ölçülen canlı gecikme (iki modda da, Kick listesi yayın saati içeriyorsa). Geniş çubukta CANLI'nın
    // yanında, dar çubukta CANLI'nın ipucunda (sağdaki düğmelerin üstüne binmesin).
    if let Some(g) = app.olculen_gecikme {
        let dil = app.ayarlar.dil;
        let sayi = gecikme_sayisi(g, dil);
        let mut cevap = canli_cevap;
        if kalite_adi_goster {
            let birim = if dil == Dil::Turkce { "sn" } else { "s" };
            cevap |= cui.label(tema::y(format!("{sayi} {birim}"), 13.0).color(ikon::VIDEO_METIN));
        }
        cevap.on_hover_ui(|ui| gecikme_ipucu(app, ui, g, &sayi));
    }

    // Sağ taraf
    let mut ayar_dugmesi: Option<egui::Rect> = None;
    cui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = GRUP_ICI;
        // ── Görünüm grubu (sağdan sola: tam ekran, mini oynatıcı, tiyatro, sohbet) ──
        let (ik, ip) = if app.tam_ekran { (Ikon::TamEkrandanCik, app.m(M::TamEkrandanCik)) } else { (Ikon::TamEkran, app.m(M::TamEkran)) };
        let c = ikon::video_dugme(ui, ik, ip);
        odak |= c.has_focus();
        if c.clicked() {
            let yeni = !app.tam_ekran;
            app.tam_ekran_ayarla(ctx, yeni);
            hareket = true;
        }
        let (ik, ip) = if app.pip_acik() { (Ikon::PipDon, app.m(M::AnaPencereyeDon)) } else { (Ikon::Pip, app.m(M::MiniOynatici)) };
        let c = ikon::video_dugme(ui, ik, ip);
        odak |= c.has_focus();
        if c.clicked() {
            if app.pip_acik() {
                app.pip_kapat(ctx, true);
            } else {
                app.pip_ac(ctx);
            }
            hareket = true;
        }
        if !app.tam_ekran && !app.pip_acik() {
            let c = ikon::video_dugme(ui, Ikon::Tiyatro, app.m(M::Tiyatro));
            odak |= c.has_focus();
            if c.clicked() {
                app.tiyatro = !app.tiyatro;
                hareket = true;
            }
        }
        if !app.ayarlar.sohbet_paneli_acik && !app.tam_ekran {
            let c = ikon::video_dugme(ui, Ikon::Sohbet, app.m(M::SohbetiGoster));
            odak |= c.has_focus();
            if c.clicked() {
                app.ayarlar.sohbet_paneli_acik = true;
                app.ayarlari_kaydet_sessiz();
            }
        }
        ui.add_space(GRUP_ARASI - GRUP_ICI);
        // ── Oynatma ayarları: çark + seçili kalite TEK düğme, ses modunda da yerinde kalır (düzen kaymaz).
        // Menüde: Ses modu anahtarı + Kalite listesi.
        let ad = if app.ayarlar.ses_modu {
            app.m(M::ModSes).to_string()
        } else if let Some(v) = app.secili_varyant() {
            v.gorunen_ad()
        } else if app.ayarlar.kalite.is_empty() {
            app.m(M::KaliteEnYuksek).to_string()
        } else {
            app.kaliteler.iter().find(|v| v.ad == app.ayarlar.kalite).map(|v| v.gorunen_ad()).unwrap_or_else(|| app.ayarlar.kalite.clone())
        };
        let etiket = if kalite_adi_goster { ad.as_str() } else { "" };
        let ayar = ikon::video_metinli_dugme(ui, Ikon::Ayar, etiket, app.m(M::OynatmaAyarlari));
        odak |= ayar.has_focus();
        if ayar.clicked() {
            app.kalite_menusu = !app.kalite_menusu;
            hareket = true;
        }
        ayar_dugmesi = Some(ayar.rect);
        ui.add_space(GRUP_ARASI - GRUP_ICI);
        // ── Araç: yayını yenile (oynatıcı, yayın adresi ve sohbet baştan kurulur). Görüntü gelmezken kontrol
        // çubuğu hep görünür, düğme de onunla birlikte.
        let yukleniyor = matches!(app.video_durumu, VideoDurumu::Hazirlaniyor | VideoDurumu::YenidenDeneniyor | VideoDurumu::Yok);
        let c = ikon::video_yenile(ui, yukleniyor, app.m(M::YayiniYenile));
        odak |= c.has_focus();
        if c.clicked() {
            app.yayini_yenile();
            hareket = true;
        }
    });
    if hareket || odak {
        app.son_hareket = std::time::Instant::now();
    }
    ctx.data_mut(|d| d.insert_temp(cubuk_odak_id(), odak));
    if let (true, Some(r)) = (app.kalite_menusu, ayar_dugmesi) {
        ayar_menusu(app, ctx, r);
    }
}

/// Ölçülen gecikme bu sürenin altındaysa görüntü Kick'in kendi oynatıcısıyla "neredeyse eş zamanlı" sayılır (yan yana ölçümde
/// Kick'in oynatıcısı canlının ~2 sn gerisindeydi)
const ES_ZAMANLI_SN: f64 = 6.0;

/// Gecikme değeri, arayüz dilinin ondalık ayracıyla ("4,9")
fn gecikme_sayisi(g: f64, dil: Dil) -> String {
    let s = format!("{g:.1}");
    if dil.ondalik_virgul() {
        s.replace('.', ",")
    } else {
        s
    }
}

/// İpucunun açıklaması. `dusuk`: oynatıcı şu an gerçekten düşük gecikmede (ayar açık olsa da bağlantı yüzünden kararlı moda
/// geçilmiş olabilir). Mod düşük olsa bile ölçüm yüksekse eş zamanlı olduğu söylenmez.
fn gecikme_metni(dusuk: bool, g: f64) -> M {
    if dusuk && g < ES_ZAMANLI_SN {
        M::GecikmeIpucuDusuk
    } else {
        M::GecikmeIpucuNormal
    }
}

/// Canlı gecikmenin ipucu: çalışan mod, ölçülen gecikme ve (kararlı mod kullanıcının seçimiyse) canlıya nasıl yaklaşılacağı
fn gecikme_ipucu(app: &Uygulama, ui: &mut egui::Ui, g: f64, sayi: &str) {
    let dusuk = app.dusuk_gecikmede();
    ui.set_max_width(300.0);
    ui.spacing_mut().item_spacing.y = 4.0;
    ui.label(tema::y(app.m(if dusuk { M::GecikmeDusuk } else { M::GecikmeKararli }), 13.5).color(tema::METIN()));
    // Değer metne yerleştirildiği için Arapça burada mantıksal sırada verilir
    let metin = sistem_metni(gecikme_metni(dusuk, g)).replace("{}", sayi);
    tema::uzun_ham(ui, egui::RichText::new(metin).size(13.0).color(tema::METIN()));
    if !app.ayarlar.dusuk_gecikme {
        tema::uzun(ui, egui::RichText::new(app.m(M::GecikmeIpucuOneri)).size(12.0).color(SOLUK()));
    }
}

/// Çark menüsü: üstte "Ses modu" ve "Sinematik ışıklandırma" anahtarları, altında Kalite listesi (ses modunda soluk ve devre dışı; gizlenmez,
/// menü zıplamaz). Esc ile kapanır (`Uygulama::kisayollar`), dışarı tıklayınca kapanır.
fn ayar_menusu(app: &mut Uygulama, ctx: &egui::Context, dugme: egui::Rect) {
    let mut secim: Option<String> = None;
    let mut ses_modu = app.ayarlar.ses_modu;
    let mut mod_degisti = false;
    let mut ortam = app.ayarlar.ortam_modu;
    let alan = egui::Area::new(egui::Id::unique("oynatici_ayar_menusu"))
        .order(egui::Order::Foreground)
        .pivot(egui::Align2::RIGHT_BOTTOM)
        .fixed_pos(egui::pos2(dugme.right(), dugme.top() - 8.0))
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgba_unmultiplied(18, 20, 23, 245))
                .corner_radius(tema::KOSE_KART)
                .stroke(egui::Stroke::new(1.0, Color32::from_white_alpha(22)))
                .inner_margin(egui::Margin::same(6))
                .show(ui, |ui| {
                    // Sabit genişlik: satırlar `available_width` kullandığı için alan sınırsız genişlemesin. En uzun
                    // anahtar adı (dile göre değişir) anahtarın altına girmeyecek kadar geniş: 36 simge + 58 anahtar
                    let en_uzun = [M::SesModuBaslik, M::OrtamModu]
                        .map(|m| ui.painter().layout_no_wrap(app.m(m).to_owned(), egui::FontId::new(13.5, tema::yari()), ikon::VIDEO_METIN).size().x)
                        .into_iter()
                        .fold(0.0_f32, f32::max);
                    ui.set_width((en_uzun + 94.0).max(220.0));
                    ui.spacing_mut().item_spacing.y = 2.0;
                    // 1) Ses modu
                    if anahtar_satiri(ui, Ikon::Kulaklik, app.m(M::SesModuBaslik), &mut ses_modu).changed() {
                        mod_degisti = true;
                    }
                    // 2) Sinematik ışıklandırma (Ayarlar → Görünüm'deki anahtarla aynı ayar)
                    anahtar_satiri(ui, Ikon::Ortam, app.m(M::OrtamModu), &mut ortam);
                    // Ayırıcı (egui separator yerine elle: tam genişlik, ince)
                    ui.add_space(4.0);
                    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
                    ui.painter().rect_filled(r, 0.0, Color32::from_white_alpha(22));
                    ui.add_space(4.0);
                    // 3) Kalite (menü her temada koyu: yazı renkleri de temadan bağımsız)
                    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 26.0), egui::Sense::hover());
                    ui.painter().text(
                        egui::pos2(r.left() + 10.0, r.center().y),
                        egui::Align2::LEFT_CENTER,
                        app.m(M::KaliteMenusu),
                        egui::FontId::new(12.0, tema::yari()),
                        MENU_SOLUK,
                    );
                    let gecerli = app.secili_varyant().map(|v| v.ad.clone());
                    // Yüksekten alçağa: yayıncının listesi bit hızına göre gelir, 720p60 bazen 1080p'nin üstünde kalıyordu
                    let mut kaliteler = app.kaliteler.clone();
                    kaliteler.sort_by_key(|v| std::cmp::Reverse(v.cozunurluk.map_or(0, |(w, h)| u64::from(w) * u64::from(h))));
                    ui.add_enabled_ui(!app.ayarlar.ses_modu, |ui| {
                        for v in &kaliteler {
                            let secili = !app.ayarlar.ses_modu && gecerli.as_deref() == Some(v.ad.as_str());
                            if kalite_satiri(ui, &v.gorunen_ad(), secili).clicked() {
                                secim = Some(v.ad.clone());
                            }
                        }
                    });
                    if app.ayarlar.ses_modu {
                        ui.add_space(2.0);
                        tema::uzun(ui, tema::y(app.m(M::SesModundaKaliteYok), 12.0).color(MENU_SOLUK));
                    }
                });
        });
    if mod_degisti {
        app.ses_modu_ayarla(ctx, ses_modu);
    }
    app.ortam_modu_ayarla(ortam);
    if let Some(s) = secim {
        app.kalite_sec(ctx, s);
    } else if ctx.input(|i| i.pointer.any_click())
        && !alan.response.contains_pointer()
        && !dugme.contains(ctx.input(|i| i.pointer.interact_pos()).unwrap_or_default())
    {
        app.kalite_menusu = false;
    }
}

/// Oynatıcı menüsündeki ikincil yazı (menü her temada koyu)
const MENU_SOLUK: Color32 = Color32::from_rgb(0x9A, 0xA2, 0xAB);

/// Kalite satırı: seçili olan yarı kalın, sağında yeşil onay işareti
fn kalite_satiri(ui: &mut egui::Ui, ad: &str, secili: bool) -> egui::Response {
    let (r, c) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 32.0), egui::Sense::click());
    c.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, ui.is_enabled(), secili, ad));
    let p = ui.painter();
    let alfa = match () {
        _ if c.is_pointer_button_down_on() => 34,
        _ if c.hovered() || c.has_focus() => 22,
        _ if secili => 12,
        _ => 0,
    };
    p.rect_filled(r, tema::KOSE_KUCUK, Color32::from_white_alpha(alfa));
    tema::odak_halkasi(p, r, tema::KOSE_KUCUK, &c);
    let yazi = egui::FontId::new(13.5, if secili { tema::yari() } else { egui::FontFamily::Proportional });
    p.text(egui::pos2(r.left() + 10.0, r.center().y), egui::Align2::LEFT_CENTER, ad, yazi, if secili { Color32::WHITE } else { ikon::VIDEO_METIN });
    if secili {
        ikon::ciz(p, egui::Rect::from_center_size(egui::pos2(r.right() - 18.0, r.center().y), egui::vec2(16.0, 16.0)), Ikon::Tik, VURGU());
    }
    if c.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    c
}

/// Erişilebilir anahtar satırı: tüm satır tıklanır (fare, Boşluk/Enter), ekran okuyucuya "onay kutusu + seçili"
/// olarak bildirilir; sağda kapsül anahtar.
fn anahtar_satiri(ui: &mut egui::Ui, ikon_turu: Ikon, metin: &str, acik: &mut bool) -> egui::Response {
    let (r, mut c) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 34.0), egui::Sense::click());
    if c.clicked() {
        *acik = !*acik;
        c.mark_changed();
    }
    let durum = *acik;
    c.widget_info(|| egui::WidgetInfo::selected(egui::Role::Switch, true, durum, metin));
    if ui.is_rect_visible(r) {
        // Menü her temada koyu: renkler temadan bağımsız (açık temada da okunur)
        let p = ui.painter();
        if c.hovered() || c.has_focus() {
            p.rect_filled(r, tema::KOSE_KUCUK, Color32::from_white_alpha(22));
        }
        tema::odak_halkasi(p, r, tema::KOSE_KUCUK, &c);
        ikon::ciz(p, egui::Rect::from_center_size(egui::pos2(r.left() + 18.0, r.center().y), egui::vec2(18.0, 18.0)), ikon_turu, ikon::VIDEO_METIN);
        p.text(egui::pos2(r.left() + 36.0, r.center().y), egui::Align2::LEFT_CENTER, metin, egui::FontId::new(13.5, tema::yari()), ikon::VIDEO_METIN);
        // Kapalıyken de iz belirgin (önceki koyu çizgi rengi menü zemininde kayboluyordu)
        tema::anahtar_ciz(ui, &c, egui::pos2(r.right() - 26.0, r.center().y), durum, Color32::from_white_alpha(70));
    }
    if c.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    c
}

/// Normal görünüm: video üstte, altında kanal başlığı ve "Hakkında" kartı; sayfa kaydırılır.
fn kaydirilabilir_sayfa(app: &mut Uygulama, ui: &mut egui::Ui, ctx: &egui::Context) {
    let alan = ui.available_rect_before_wrap();
    // Sağdaki takip düğmesi / izleyici sayısı / kartlar kaydırma çubuğuna yapışmasın
    ui.spacing_mut().scroll.bar_inner_margin = 12.0;
    tema::kaydirma(ui, egui::ScrollArea::vertical().auto_shrink([false, false]).id_salt("izle_sayfasi"), |ui| {
        let w = ui.available_width();
        // Başlık ve "Hakkında" videonun sütununa hizalanır (video yükseklikten dolayı daraldığında
        // bilgi satırı kenarlara/kaydırma çubuğuna taşmaz)
        let mut sutun = w;
        if app.video_durumu == VideoDurumu::Cevrimdisi {
            // Yayında değil: oynatıcı yerine çevrimdışı kartı
            cevrimdisi_karti(app, ui, w);
        } else {
            // Video, başlık satırı görünür kalacak şekilde ekrana sığar
            let h = (w * 9.0 / 16.0).min((alan.height() - 118.0).max(160.0));
            let vw = h * 16.0 / 9.0;
            let (satir, _) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
            let video = egui::Rect::from_min_size(egui::pos2(satir.center().x - vw / 2.0, satir.top()), egui::vec2(vw, h));
            video_alani(app, ui, ctx, video);
            // Çok dar videoda bilgi sütunu yine okunabilir genişlikte kalır
            sutun = vw.max(w.min(420.0)).min(w);
        }
        ui.add_space(6.0);
        let bosluk = ((w - sutun) / 2.0).max(0.0);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(bosluk);
            ui.vertical(|ui| {
                ui.set_width(sutun);
                ui.spacing_mut().item_spacing.x = 8.0;
                kanal_bilgisi(app, ui);
                ui.add_space(6.0);
                hakkinda(app, ui);
                ui.add_space(24.0);
            });
        });
    });
}

/// Çevrimdışı kanal: oynatıcı yerine sabit yükseklikte, ortalanmış bir durum kartı
fn cevrimdisi_karti(app: &mut Uygulama, ui: &mut egui::Ui, w: f32) {
    let Some(k) = app.secili.clone() else { return };
    // Yükseklik içeriğe göre (dar pencerede açıklama iki-üç satıra iner, düğme kesilmesin)
    let aciklama_h = tema::yerlestir(ui, app.m(M::CevrimdisiAciklama), egui::FontId::proportional(13.0), SOLUK(), (w - 80.0).min(520.0)).size().y;
    let gereken = 196.0 + aciklama_h;
    let h = (w * 0.28).clamp(200.0, 300.0).max(gereken);
    let (r, _) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, tema::KOSE_KART, YUZEY());
    let v2 = app.v2.clone();
    let ad = v2.as_ref().map(|v| v.ad.clone()).filter(|a| !a.is_empty()).unwrap_or_else(|| if k.ad.is_empty() { k.slug.clone() } else { k.ad.clone() });
    let doku = k.avatar.clone().or_else(|| v2.as_ref().and_then(|v| v.avatar.clone())).and_then(|u| app.resim(&u, ResimTuru::Avatar));
    let ust_bosluk = ((h - gereken) / 2.0).max(0.0);
    let merkez = egui::pos2(r.center().x, r.top() + 24.0 + 35.0 + ust_bosluk);
    // Soluk halka + avatar
    ui.painter().circle_stroke(merkez, 35.0, egui::Stroke::new(2.0, tema::CIZGI()));
    tema::avatar_ciz(ui, merkez, 31.0, doku.as_ref(), &k.slug);
    let p = ui.painter();
    let baslik_y = merkez.y + 52.0;
    // Uzun adlar kartın dışına taşmasın
    let mut is = egui::text::LayoutJob::default();
    is.append(&ad, 0.0, egui::TextFormat::simple(egui::FontId::new(18.0, tema::kalin()), tema::METIN()));
    is.append(&format!(" {}", app.m(M::CevrimdisiBaslik)), 0.0, egui::TextFormat::simple(egui::FontId::new(18.0, tema::yari()), SOLUK()));
    is.wrap = egui::text::TextWrapping::truncate_at_width(w - 48.0);
    is.halign = egui::Align::Center;
    let gal = ui.fonts_mut(|f| f.layout_job(is));
    p.galley(egui::pos2(r.center().x, baslik_y - gal.size().y / 2.0), gal, tema::METIN());
    let aciklama = tema::yerlestir(ui, app.m(M::CevrimdisiAciklama), egui::FontId::proportional(13.0), SOLUK(), (w - 80.0).min(520.0));
    let ay = baslik_y + 18.0;
    p.galley(egui::pos2(r.center().x - aciklama.size().x / 2.0, ay), aciklama.clone(), SOLUK());
    // "Yeniden kontrol et" düğmesi
    let metin = app.m(M::YenidenKontrol);
    let gal = p.layout_no_wrap(metin.to_string(), egui::FontId::new(13.5, tema::yari()), tema::METIN());
    let dugme = egui::Rect::from_center_size(egui::pos2(r.center().x, ay + aciklama.size().y + 26.0), egui::vec2(gal.size().x + 50.0, 34.0));
    {
        let cevap = ui.interact(dugme, ui.scope_id().with("cevrimdisi_yenile"), egui::Sense::click());
        cevap.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, metin));
        let zemin = tema::kontrol_zemini(ui, &cevap, false);
        ui.painter().rect_filled(dugme, tema::KOSE, zemin);
        tema::odak_halkasi(ui.painter(), dugme, tema::KOSE, &cevap);
        let ikon_r = egui::Rect::from_center_size(egui::pos2(dugme.left() + 20.0, dugme.center().y), egui::vec2(16.0, 16.0));
        ikon::yenile_simgesi(ui.painter(), ikon_r, tema::METIN());
        ui.painter().galley(egui::pos2(dugme.left() + 34.0, dugme.center().y - gal.size().y / 2.0), gal, tema::METIN());
        if cevap.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if cevap.clicked() {
            app.yayini_yenile();
        }
    }
}

/// Kanal bilgisi (v2) henüz gelmedi ve gelmesi bekleniyor: iskelet gösterilir
fn kanal_yukleniyor(app: &Uygulama) -> bool {
    app.v2.is_none() && !matches!(app.video_durumu, VideoDurumu::Hata(_))
}

/// Videonun altı: avatar · ad (+onay), altında "takipçi · izleyici", sağda favori ve takip
/// düğmeleri; hemen altında yayın başlığı ve kategorinin kartı
fn kanal_bilgisi(app: &mut Uygulama, ui: &mut egui::Ui) {
    const AVATAR: f32 = 60.0;
    // Sağdaki favori (yıldız) ve takip düğmelerine ayrılan yer
    const SAG: f32 = 240.0;
    let Some(k) = app.secili.clone() else { return };
    let v2 = app.v2.clone();
    // Dar pencerede (ör. sohbet açıkken 960 px) düğmeler bilginin altına iner; yan yana sığdırmaya çalışmak
    // öğeleri üst üste bindirir ve sayfayı sohbet panelinin altına taşırır
    let dar = ui.available_width() < AVATAR + 10.0 + SAG + 12.0 + 220.0;
    ui.horizontal_top(|ui| {
        // Avatar (canlıysa ince yeşil halka)
        let (r, _) = ui.allocate_exact_size(egui::vec2(AVATAR, AVATAR), egui::Sense::hover());
        let doku = k.avatar.clone().or_else(|| v2.as_ref().and_then(|v| v.avatar.clone())).and_then(|u| app.resim(&u, ResimTuru::Avatar));
        if k.canli {
            ui.painter().circle_stroke(r.center(), AVATAR / 2.0 - 1.0, egui::Stroke::new(1.5, VURGU()));
        }
        tema::avatar_ciz(ui, r.center(), AVATAR / 2.0 - 4.0, doku.as_ref(), &k.slug);
        ui.add_space(10.0);
        let sol_g = if dar { ui.available_width().max(120.0) } else { (ui.available_width() - SAG - 12.0).max(160.0) };
        ui.vertical(|ui| {
            ui.set_width(sol_g);
            // Satırlar yazı yüksekliğinde (egui yatay satırı en az düğme yüksekliğinde tutar): ad ile sayılar birbirine
            // yakın durur, ikisi birlikte avatarın ortasına hizalanır
            ui.spacing_mut().interact_size.y = 0.0;
            ui.spacing_mut().item_spacing.y = 4.0;
            ui.add_space(6.0);
            let ad = v2
                .as_ref()
                .map(|v| v.ad.clone())
                .filter(|a| !a.is_empty())
                .or_else(|| (!k.ad.is_empty()).then(|| k.ad.clone()))
                .unwrap_or_else(|| k.slug.clone());
            ui.horizontal(|ui| {
                ui.label(tema::k(&ad, 20.0));
                if v2.as_ref().is_some_and(|v| v.onayli) {
                    let (r, _) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), egui::Sense::hover());
                    ikon::ciz(ui.painter(), r, Ikon::Onay, VURGU());
                }
            });
            takipci_ve_izleyici(app, ui, &k);
        });
        if !dar {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                takip_dugmesi(app, ui, &k);
                favori_dugmesi(app, ui, &k);
            });
        }
    });
    if dar {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            takip_dugmesi(app, ui, &k);
            favori_dugmesi(app, ui, &k);
        });
    }
    yayin_karti(app, ui, &k);
}

/// "270,1 B takipçi · 5.953 kişi izliyor" (izleyici yalnızca canlıyken). Sığmazsa izleyici alt satıra iner.
fn takipci_ve_izleyici(app: &Uygulama, ui: &mut egui::Ui, k: &SeciliKanal) {
    let takipci = app.v2.as_ref().and_then(|v| v.takipci).map(tema::kisa_sayi);
    let izleyici = k.canli.then(|| crate::app::sayi_bicimle(k.izleyici));
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 5.0;
        if let Some(t) = &takipci {
            ui.label(tema::k(t, 14.0));
            ui.label(tema::y(app.m(M::TakipciSayisi), 14.0).color(SOLUK()));
        } else if kanal_yukleniyor(app) {
            tema::iskelet_cubuk(ui, 104.0, 14.0);
        }
        let Some(i) = izleyici else { return };
        // Sayı ile yazısı ayrı satırlara bölünmesin: birlikte sığmıyorsa ikisi de alta
        let olc = |m: &str, f: egui::FontId| ui.painter().layout_no_wrap(m.to_string(), f, Color32::WHITE).size().x;
        let g = 20.0 + olc(&i, egui::FontId::new(14.0, tema::kalin())) + olc(app.m(M::KisiIzliyor), egui::FontId::new(14.0, tema::yari()));
        let solda = ui.cursor().left() > ui.max_rect().left() + 1.0;
        if solda && ui.available_size_before_wrap().x < g {
            ui.end_row();
        } else if solda {
            ui.label(tema::k("·", 14.0).color(SOLUK()));
        }
        ui.label(tema::k(i, 14.0).color(izleyici_rengi(app)));
        ui.label(tema::y(app.m(M::KisiIzliyor), 14.0).color(SOLUK()));
    });
}

/// Yayın kartı: başlık (uzunsa alt satıra sarar), altında kategori (tıklanır) ve dil / 18+ / etiketler
fn yayin_karti(app: &mut Uygulama, ui: &mut egui::Ui, k: &SeciliKanal) {
    let yukleniyor = kanal_yukleniyor(app);
    let v2 = app.v2.clone();
    let mut etiketler: Vec<String> = Vec::new();
    if let Some(v) = &v2 {
        let dil = (!v.dil.is_empty()).then(|| crate::localization::dil_adi(app.ayarlar.dil, &dil_kodu(&v.dil)).to_string());
        etiketler.extend(dil.clone());
        if v.yetiskin {
            etiketler.push("18+".into());
        }
        // Dil adını tekrar eden etiketler gösterilmez
        etiketler.extend(v.etiketler.iter().filter(|e| dil.as_ref().is_none_or(|d| e.to_lowercase() != d.to_lowercase())).take(3).cloned());
    }
    if !yukleniyor && k.baslik.is_empty() && k.kategori.is_empty() && etiketler.is_empty() {
        return;
    }
    ui.add_space(6.0);
    egui::Frame::new().fill(YUZEY()).corner_radius(tema::KOSE_KART).inner_margin(egui::Margin::symmetric(20, 16)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 8.0;
        // Satır yüksekliği = etiket yüksekliği: kategori yazısı etiketlerle aynı hizada durur
        ui.spacing_mut().interact_size.y = 22.0;
        if !k.baslik.is_empty() {
            tema::uzun_ham(ui, tema::k(&k.baslik, 16.5));
        } else if yukleniyor {
            // Başlık gelene kadar aynı yükseklikte yer tutucu (sonradan içerik aşağı kaymaz)
            tema::iskelet_cubuk(ui, ui.available_width() * 0.45, 20.0);
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if yukleniyor {
                for g in [96.0, 62.0] {
                    tema::iskelet_cubuk(ui, g, 24.0);
                }
                return;
            }
            if !k.kategori.is_empty() {
                let yazi = |renk| tema::y(&k.kategori, 14.0).color(renk);
                let c = ui.add(egui::Label::new(yazi(SOLUK())).sense(egui::Sense::click()));
                if c.hovered() {
                    // Tıklanabilir olduğu belli olsun: üzerine gelince yeşile döner
                    let gal = ui.painter().layout_no_wrap(k.kategori.clone(), egui::FontId::new(14.0, tema::yari()), VURGU());
                    if gal.size().x <= c.rect.width() + 1.0 {
                        ui.painter().galley(c.rect.min, gal, VURGU());
                    }
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                if c.clicked() {
                    app.kategoriye_git_ad(&k.kategori);
                }
            }
            for e in &etiketler {
                hap(ui, e);
            }
        });
    });
}

/// Sayı 3 dakikadır güncellenemediyse (bağlantı yok / uç bozuk) soluk: eski değer güncelmiş gibi durmasın
fn izleyici_rengi(app: &Uygulama) -> Color32 {
    if app.izleyici_bayat() {
        VURGU().gamma_multiply(0.45)
    } else {
        VURGU()
    }
}

/// Kick'in verdiği dil adını ("Turkish") koda çevir; kod geldiyse olduğu gibi
fn dil_kodu(dil: &str) -> String {
    match dil.to_ascii_lowercase().as_str() {
        "turkish" => "tr".into(),
        "english" => "en".into(),
        "spanish" => "es".into(),
        "german" => "de".into(),
        "french" => "fr".into(),
        "portuguese" => "pt".into(),
        "arabic" => "ar".into(),
        "russian" => "ru".into(),
        "italian" => "it".into(),
        "polish" => "pl".into(),
        k => k.to_string(),
    }
}

/// Yayın kartındaki etiket: Gözat kartlarındaki etiketlerle aynı hap
fn hap(ui: &mut egui::Ui, metin: &str) {
    // Çerçeve genişliğini sarmalayıcı önceden bilemez: sığmayacaksa yeni satıra geç
    if ui.layout().main_wrap {
        let g = ui.painter().layout_no_wrap(metin.to_string(), egui::FontId::new(12.5, tema::yari()), Color32::WHITE).size().x + 20.0;
        if ui.available_size_before_wrap().x < g && ui.cursor().left() > ui.max_rect().left() + 1.0 {
            ui.end_row();
        }
    }
    egui::Frame::new().fill(tema::KONTROL()).corner_radius(12.0).inner_margin(egui::Margin::symmetric(10, 3)).show(ui, |ui| {
        ui.add(egui::Label::new(tema::y(metin, 12.5).color(tema::ETIKET_METIN())).wrap_mode(egui::TextWrapMode::Extend));
    });
}

/// "Hakkında" kartı: sosyal bağlantılar ve biyografi (ikisi de yoksa gösterilmez; takipçi sayısı kanal adının altında)
fn hakkinda(app: &mut Uygulama, ui: &mut egui::Ui) {
    let Some(v) = app.v2.clone() else {
        if app.secili.is_some() && kanal_yukleniyor(app) {
            hakkinda_iskeleti(app, ui);
        }
        return;
    };
    if v.biyografi.is_empty() && v.sosyal.is_empty() {
        return;
    }
    egui::Frame::new().fill(YUZEY()).corner_radius(tema::KOSE_KART).inner_margin(egui::Margin::symmetric(20, 18)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 12.0;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            ui.label(tema::k(app.m(M::Hakkinda), 18.0));
            if v.onayli {
                let (r, _) = ui.allocate_exact_size(egui::vec2(17.0, 17.0), egui::Sense::hover());
                ikon::ciz(ui.painter(), r, Ikon::Onay, VURGU());
            }
        });
        if !v.sosyal.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 26.0;
                for (platform, deger) in &v.sosyal {
                    let ad = match platform.as_str() {
                        "instagram" => "Instagram",
                        "twitter" => "X",
                        "youtube" => "YouTube",
                        "discord" => "Discord",
                        "tiktok" => "TikTok",
                        "facebook" => "Facebook",
                        d => d,
                    };
                    // Her bağlantı sabit genişlikte bir kutu olarak yerleştirilir (uzun değerler "…" ile
                    // kısalır): iç içe yatay gruplar sarmalayıcıya genişliğini bildiremediği için önceden ölçülür
                    let deger_metni = deger.trim_start_matches('@').trim_start_matches("https://").trim_start_matches("http://");
                    let olc = |m: &str, f: egui::FontId| ui.painter().layout_no_wrap(m.to_string(), f, Color32::WHITE).size().x;
                    let ad_g = olc(ad, egui::FontId::new(13.0, tema::yari()));
                    let deger_g = olc(deger_metni, egui::FontId::new(14.5, tema::kalin())).min(220.0);
                    let tavan = ui.max_rect().width();
                    let genislik = (15.0 + 12.0 + ad_g + deger_g + 2.0).min(tavan);
                    if ui.available_size_before_wrap().x < genislik && ui.cursor().left() > ui.max_rect().left() + 1.0 {
                        ui.end_row();
                    }
                    let (kutu, _) = ui.allocate_exact_size(egui::vec2(genislik, 22.0), egui::Sense::hover());
                    {
                        let p = ui.painter().with_clip_rect(kutu);
                        let r = egui::Rect::from_center_size(egui::pos2(kutu.left() + 7.5, kutu.center().y), egui::vec2(15.0, 15.0));
                        ikon::ciz(&p, r, Ikon::Baglanti, SOLUK());
                        p.text(egui::pos2(kutu.left() + 21.0, kutu.center().y), egui::Align2::LEFT_CENTER, ad, egui::FontId::new(13.0, tema::yari()), SOLUK());
                        let mut is = egui::text::LayoutJob::simple_singleline(deger_metni.to_string(), egui::FontId::new(14.5, tema::kalin()), tema::METIN());
                        is.wrap = egui::text::TextWrapping::truncate_at_width((kutu.width() - 27.0 - ad_g).max(20.0));
                        let gal = ui.fonts_mut(|f| f.layout_job(is));
                        p.galley(egui::pos2(kutu.left() + 27.0 + ad_g, kutu.center().y - gal.size().y / 2.0), gal, tema::METIN());
                    }
                    let c = ui
                        .interact(kutu, ui.scope_id().with(("sosyal", platform)), egui::Sense::click())
                        .on_hover_text(crate::kick::resmi_olmayan::sosyal_adres(platform, deger));
                    if c.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                    }
                    if c.clicked() {
                        crate::kick::oauth::tarayicida_ac(&crate::kick::resmi_olmayan::sosyal_adres(platform, deger));
                    }
                }
            });
        }
        if !v.biyografi.is_empty() {
            tema::uzun_ham(ui, egui::RichText::new(&v.biyografi).size(14.5).color(tema::METIN()));
        }
    });
}

/// Kanal bilgisi gelene kadar "Hakkında" kartının sabit boyutlu yer tutucusu
fn hakkinda_iskeleti(app: &Uygulama, ui: &mut egui::Ui) {
    egui::Frame::new().fill(YUZEY()).corner_radius(tema::KOSE_KART).inner_margin(egui::Margin::symmetric(20, 18)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 12.0;
        let w = ui.available_width();
        ui.label(tema::k(app.m(M::Hakkinda), 18.0));
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 26.0;
            for g in [150.0f32, 120.0, 140.0] {
                tema::iskelet_cubuk(ui, g.min(w / 3.5), 16.0);
            }
        });
        tema::iskelet_cubuk(ui, w * 0.9, 13.0);
        tema::iskelet_cubuk(ui, w * 0.6, 13.0);
    });
}

/// Yerel favori düğmesi (girişsiz): boş yıldız = favorilere ekle, dolu sarı yıldız = favoride (üstüne gelince
/// "Favorilerden çıkar"). Tıklama anında uygulanır ve diske yazılır; Kick'e istek gönderilmez.
fn favori_dugmesi(app: &mut Uygulama, ui: &mut egui::Ui, k: &SeciliKanal) {
    let id = if k.yayinci_id > 0 { k.yayinci_id } else { app.v2.as_ref().filter(|v| v.slug.eq_ignore_ascii_case(&k.slug)).map_or(0, |v| v.yayinci_id) };
    let favoride = app.yerel_favori_mi(id, &k.slug);
    let (r, cevap) = ui.allocate_exact_size(egui::vec2(38.0, 38.0), egui::Sense::click());
    let ustunde = cevap.hovered();
    let zemin = tema::kontrol_zemini(ui, &cevap, false);
    ui.painter().rect_filled(r, tema::KOSE, zemin);
    tema::odak_halkasi(ui.painter(), r, tema::KOSE, &cevap);
    let ikon_r = egui::Rect::from_center_size(r.center(), egui::vec2(20.0, 20.0));
    let (ik, renk) = if favoride { (Ikon::YildizDolu, tema::UYARI()) } else { (Ikon::Yildiz, if ustunde { tema::UYARI() } else { tema::METIN() }) };
    ikon::ciz(ui.painter(), ikon_r, ik, renk);
    if ustunde {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let ipucu = if favoride { app.m(M::FavoridenCikar) } else { app.m(M::FavoriyeEkleIpucu) };
    if cevap.on_hover_text(ipucu).clicked() {
        let mut kanal = k.clone();
        kanal.yayinci_id = id;
        app.yerel_favori_degistir(&kanal);
    }
}

/// Kick'teki takip düğmesi: "Takip Et" (yeşil, boş kalp) / "Takip Ediliyor" (dolu kalp; üstüne gelince
/// "Takipten Çık"). İşlem doğrudan Kick hesabında yapılır; sürerken bekleme göstergesi çizilir.
fn takip_dugmesi(app: &mut Uygulama, ui: &mut egui::Ui, k: &SeciliKanal) {
    let takipte = app.takip_ediliyor(&k.slug);
    let isleniyor = app.takip_islemi.is_some() && app.kanal_sayfasi_acik;
    // Genişlik iki metnin uzununa göre: üstüne gelince yazı değişse de düğme zıplamasın
    let font = egui::FontId::new(14.0, tema::yari());
    let olc = |m: &str| ui.painter().layout_no_wrap(m.to_string(), font.clone(), Color32::WHITE).size().x;
    let genislik = if takipte { olc(app.m(M::TakipEdiliyor)).max(olc(app.m(M::TakiptenCik))) } else { olc(app.m(M::TakipEt)) };
    let (r, cevap) = ui.allocate_exact_size(egui::vec2(genislik + 48.0, 38.0), if isleniyor { egui::Sense::hover() } else { egui::Sense::click() });
    let ustunde = cevap.hovered() && !isleniyor;
    let (metin, arka, yazi, ik, ikon_renk) = if takipte {
        if ustunde {
            (app.m(M::TakiptenCik), tema::kontrol_zemini(ui, &cevap, false), tema::METIN(), Ikon::Kalp, tema::METIN())
        } else {
            (app.m(M::TakipEdiliyor), tema::kontrol_zemini(ui, &cevap, false), tema::METIN(), Ikon::KalpDolu, VURGU())
        }
    } else {
        (app.m(M::TakipEt), tema::vurgu_zemini(ui, &cevap), Color32::BLACK, Ikon::Kalp, Color32::BLACK)
    };
    let p = ui.painter();
    p.rect_filled(r, tema::KOSE, arka);
    if takipte {
        tema::odak_halkasi(p, r, tema::KOSE, &cevap);
    } else if cevap.has_focus() {
        p.rect_stroke(r.shrink(2.0), tema::KOSE - 2.0, egui::Stroke::new(1.5, Color32::BLACK), egui::StrokeKind::Inside);
    }
    let ikon_r = egui::Rect::from_center_size(egui::pos2(r.left() + 20.0, r.center().y), egui::vec2(18.0, 18.0));
    if isleniyor {
        tema::Cark::new().size(15.0).color(yazi).paint_at(ui, ikon_r);
    } else {
        ikon::ciz(p, ikon_r, ik, ikon_renk);
    }
    let gal = ui.painter().layout_no_wrap(metin.to_string(), font, yazi);
    ui.painter().galley(egui::pos2(r.left() + 36.0, r.center().y - gal.size().y / 2.0), gal, yazi);
    if ustunde {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let cevap = if isleniyor { cevap.on_hover_text(tema::ipucu_metni(ui, app.m(M::KanalSayfasiAcik))) } else { cevap };
    if cevap.clicked() {
        app.takip_dugmesi();
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn gecikme_aciklamasi_olcume_uyar() {
        assert_eq!(gecikme_metni(true, 3.6), M::GecikmeIpucuDusuk);
        // Mod düşük olsa da yayın geride kaldıysa "eş zamanlı" denmez
        assert_eq!(gecikme_metni(true, 11.0), M::GecikmeIpucuNormal);
        assert_eq!(gecikme_metni(false, 4.0), M::GecikmeIpucuNormal);
        assert_eq!((gecikme_sayisi(4.94, Dil::Turkce).as_str(), gecikme_sayisi(24.0, Dil::English).as_str()), ("4,9", "24.0"));
        // Ölçülen değer her dilde yerine yazılır
        for m in [M::GecikmeIpucuDusuk, M::GecikmeIpucuNormal] {
            assert!(Dil::TUMU.iter().all(|d| *d == Dil::Arapca || crate::localization::t(*d, m).matches("{}").count() == 1), "{m:?}");
        }
    }
}
