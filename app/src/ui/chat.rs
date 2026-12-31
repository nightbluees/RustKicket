//! Sağ panel: canlı sohbet (okuma: resmî olmayan Centrifugo; yazma: giriş ile).

use crate::app::Uygulama;
use crate::kick::resmi_olmayan::KanalV2;
use crate::kick::sohbet::{Mesaj, Parca, Rozet, SohbetDurumu, Yanit};
use crate::kick::sohbet_kurali::{aralik_metni, dakika_metni, saniye_metni, Kilit};
use crate::localization::{sistem_metni, M};
use crate::ui::ikon::{self, Ikon};
use crate::ui::tema::{self, CANLI, CIZGI, PANEL, SOLUK, UYARI, VURGU, YUZEY, YUZEY_UST};
use eframe::egui::{self, Color32};
use std::collections::VecDeque;
use std::ops::Range;
use std::time::{Duration, Instant};

/// Video oynarken her karede yeniden çizildiği için yalnızca son mesajlar çizilir
const CIZILEN_MESAJ: usize = 100;
/// Görünür alanın bu kadar dışına kadar olan mesajlar yine çizilir (kaydırırken kenarda boşluk görünmesin)
const EKRAN_DISI_PAYI: f32 = 120.0;
/// Alıntıya tıklanınca gidilen asıl mesajın vurgusu bu sürede söner
const PARLAMA: Duration = Duration::from_millis(1800);
/// İmleç eylem düğmelerinin üstünde bu kadar kıpırdamadan durursa liste yeniden akar
const DONMA: f32 = 5.0;

/// Sohbet listesinin görünüm durumu. Mesajlar geliş sırasıyla (`Mesaj::sira`) izlenir: liste baştan kısalsa da kaymaz.
#[derive(Default)]
pub struct Gorunum {
    /// Kullanıcı yukarı kaydırdı: listenin başı sabit kalır, okuduğu yer yeni mesajla kaymaz
    yukarida: bool,
    /// İmleç bir mesajın eylem düğmelerinde: yeni mesaj eklenmez, tıklanacak mesaj imlecin altından kaymaz
    donuk: bool,
    /// Çizilen ilk mesajın sırası
    ilk: u64,
    /// Kullanıcının gördüğü son mesajdan sonraki sıra
    gorulen: u64,
    /// Bir sonraki karede gidilecek mesaj
    git: Option<u64>,
    /// Bir sonraki karede en alta inilir (düğmeyle ya da kendi mesajımız gönderilince)
    pub sona_git: bool,
    parlayan: Option<(u64, Instant)>,
    /// Son tıklamanın yapıldığı mesaj (düğmeye, alıntıya ya da başka yere tıklandıysa None)
    son_tik: Option<u64>,
    /// Mesaj kutusuna odaklan (imleç metnin sonunda)
    pub odak_iste: bool,
}

impl Gorunum {
    pub fn duraklatildi(&self) -> bool {
        self.yukarida || self.donuk
    }

    fn sona_git_al(&mut self) -> bool {
        let git = std::mem::take(&mut self.sona_git);
        if git {
            (self.yukarida, self.donuk) = (false, false);
        }
        git
    }

    /// Bu karede çizilecek mesajlar ve henüz görülmemiş mesaj sayısı
    fn aralik(&mut self, sohbet: &VecDeque<Mesaj>) -> (Range<usize>, usize) {
        let n = sohbet.len();
        if !self.duraklatildi() {
            self.gorulen = sohbet.back().map_or(0, |m| m.sira + 1);
            self.ilk = sohbet.get(n.saturating_sub(CIZILEN_MESAJ)).map_or(0, |m| m.sira);
        }
        let gorulen = sohbet.partition_point(|m| m.sira < self.gorulen);
        let son = if self.donuk && !self.yukarida { gorulen } else { n };
        (sohbet.partition_point(|m| m.sira < self.ilk).min(son)..son, n - gorulen)
    }

    /// Asıl mesaja git ve onu kısa süre vurgula
    fn mesaja_git(&mut self, sira: u64) {
        self.yukarida = true;
        self.ilk = self.ilk.min(sira);
        self.git = Some(sira);
        self.parlayan = Some((sira, Instant::now()));
    }
}

/// Sohbet satırında istenen iş; çizim bitince uygulanır (değer: mesajın sırası)
enum Eylem {
    Yanitla(u64),
    Bahset(u64),
    Kopyala(u64),
    /// Alıntılanan mesajın kimliği
    AslinaGit(String),
}

fn rozet(app: &Uygulama, tur: &str) -> Option<(&'static str, Color32)> {
    let (m, renk) = match tur {
        "broadcaster" => (M::RozetYayinci, CANLI),
        "moderator" => (M::RozetMod, Color32::from_rgb(0x00, 0xA8, 0xE8)),
        "vip" => (M::RozetVip, Color32::from_rgb(0xE8, 0x9F, 0x00)),
        "og" => (M::RozetOg, Color32::from_rgb(0x8A, 0x5C, 0xF6)),
        "subscriber" => (M::RozetAbone, tema::VURGU_KOYU()),
        "founder" => (M::RozetKurucu, Color32::from_rgb(0xE8, 0x6A, 0x00)),
        "verified" => (M::RozetOnayli, Color32::from_rgb(0x1E, 0xB8, 0x5A)),
        "sub_gifter" => (M::RozetHediye, Color32::from_rgb(0xD9, 0x46, 0x8E)),
        "staff" => (M::RozetKick, tema::VURGU_KOYU()),
        _ => return None,
    };
    Some((app.m(m), renk))
}

fn rozet_ciz(ui: &mut egui::Ui, ad: &str, renk: Color32) {
    let gal = ui.painter().layout_no_wrap(ad.to_string(), egui::FontId::new(9.5, tema::kalin()), Color32::WHITE);
    let (r, _) = ui.allocate_exact_size(gal.size() + egui::vec2(8.0, 4.0), egui::Sense::hover());
    ui.painter().rect_filled(r, 4.0, renk);
    ui.painter().galley(r.min + egui::vec2(4.0, 2.0), gal, Color32::WHITE);
}

/// Resimli rozetin ekrandaki yüksekliği (Kick sohbetindeki gibi metin boyunda)
const ROZET_H: f32 = 16.0;

/// Resimli rozet: bellekteki resim hazırsa çizilir (dönüş true); değilse yer ayrılmaz (dönüş false)
fn resim_rozeti(ui: &mut egui::Ui, a: &Uygulama, url: &str, ipucu: &str) -> bool {
    let Some(crate::app::Resim { durum: crate::app::ResimDurumu::Hazir(d), .. }) = a.resimler.get(url) else { return false };
    let [w, h] = d.resolution();
    let boyut = egui::vec2(w as f32 * ROZET_H / h.max(1) as f32, ROZET_H);
    let c = ui.add(egui::Image::from_texture(egui::load::SizedTexture::new(d.id(), boyut)));
    if !ipucu.is_empty() {
        c.on_hover_text(ipucu);
    }
    true
}

pub fn goster(app: &mut Uygulama, ui: &mut egui::Ui) {
    // Çerçeve çizgisi yok: bölümleri egui'nin tek ayırıcı çizgileri ayırır (ikisi üst üste kalın görünüyordu)
    let cerceve = egui::Frame::new().fill(PANEL()).inner_margin(egui::Margin::ZERO);
    egui::Panel::right("sohbet").resizable(true).default_size(340.0).size_range(280.0..=520.0).frame(cerceve).show(ui, |ui| {
        app.isik_yeri_ayir(ui);
        // Başlık: solda daraltma düğmesi (sohbeti gizler) ve "Sohbet"; bağlantı durumu yalnızca bağlı değilken
        // görünür (bağlıyken yazı yok); sağda sohbet kuralları düğmesi
        egui::Panel::top("sohbet_baslik").exact_size(48.0).frame(egui::Frame::new().inner_margin(egui::Margin { left: 8, right: 10, top: 0, bottom: 0 })).show(
            ui,
            |ui| {
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    if ikon::dugme(ui, Ikon::PaneliDaralt, 32.0, app.m(M::SohbetiGizle)).clicked() {
                        app.ayarlar.sohbet_paneli_acik = false;
                        app.ayarlari_kaydet_sessiz();
                    }
                    ui.label(tema::k(app.m(M::SohbetBasligi), 14.0));
                    let durum = match app.sohbet_durumu {
                        Some(SohbetDurumu::Bagli) => None,
                        Some(SohbetDurumu::Koptu) => Some((app.m(M::SohbetKoptu), UYARI())),
                        Some(SohbetDurumu::Engellendi) => Some((app.m(M::SohbetEngellendi), CANLI)),
                        _ => Some((app.m(M::SohbetBaglaniyor), SOLUK())),
                    };
                    if let Some((durum, renk)) = durum {
                        ui.add_space(2.0);
                        let (r, _) = ui.allocate_exact_size(egui::vec2(6.0, 6.0), egui::Sense::hover());
                        ui.painter().circle_filled(r.center(), 3.0, renk);
                        ui.add(egui::Label::new(egui::RichText::new(durum).size(11.5).color(renk)).truncate());
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        bilgi_dugmesi(app, ui);
                    });
                });
            },
        );
        // Mesaj yazma alanı: yuvarlatılmış kutu (odakta vurgu çizgisi), içinde metin ve sağ altta gönder
        // düğmesi. Uzun mesaj en çok 4 satıra kadar büyür; Enter gönderir (Kick sohbeti tek satırlıdır,
        // satır sonları boşluğa çevrilir). Giriş yokken kutu kilitli, altında tek satır açıklama + giriş.
        egui::Panel::bottom("mesaj_alani").frame(egui::Frame::new().inner_margin(egui::Margin { left: 12, right: 12, top: 10, bottom: 12 })).show(ui, |ui| {
            mesaj_alani(app, ui);
        });

        mesaj_listesi(app, ui);
    });
}

fn mesaj_listesi(app: &mut Uygulama, ui: &mut egui::Ui) {
    let sona_git = app.sohbet_gorunum.sona_git_al();
    let (aralik, yeni) = app.sohbet_gorunum.aralik(&app.sohbet);
    let git = app.sohbet_gorunum.git.take();
    let parlayan = app.sohbet_gorunum.parlayan.map(|(sira, an)| (sira, 1.0 - an.elapsed().as_secs_f32() / PARLAMA.as_secs_f32())).filter(|(_, t)| *t > 0.0);
    if parlayan.is_some() {
        ui.ctx().request_repaint_after(Duration::from_millis(33));
    } else {
        app.sohbet_gorunum.parlayan = None;
    }

    // Kopyalamadan oku (her video karesinde yeniden çizilir)
    let a: &Uygulama = app;
    let kanal = a.v2.clone();
    let mut c = Cizim {
        a,
        kanal: kanal.as_deref(),
        // Gönderim sürerken yanıt seçilemez: sonuç gelince kutu ve yanıt temizleniyor, yeni seçim de silinirdi
        yazabilir: a.oturum_kullanici.is_some() && a.sohbet_kilidi() == Kilit::Acik && !a.mesaj_gonderiliyor,
        onceki_tik: a.sohbet_gorunum.son_tik,
        tik: None,
        parlaklik: 0.0,
        istenen: Vec::new(),
        rozet_resimleri: Vec::new(),
        eylem: None,
        seritte: false,
    };
    // Canlandırmasız: "en alta in" aynı karede uygulanır; bir kare gecikince araya giren mesaj listeyi duraklamış bırakıyordu
    let alan = egui::ScrollArea::vertical().stick_to_bottom(true).auto_shrink([false, false]).animated(false);
    let cikti = tema::kaydirma(ui, alan, |ui| {
        // Satır arası boşluk satırların içindedir: imleç satırdan satıra geçerken arada boşluğa düşmez
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.add_space(6.0);
        if a.sohbet.is_empty() {
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add_space(14.0);
                ui.label(tema::s(a.m(M::SohbetBos), 13.0));
            });
        }
        let genislik = ui.available_width();
        for m in a.sohbet.range(aralik) {
            // Ekran dışındaki mesaj (bu genişlikte daha önce çizildiyse): yerleştirilmez, yalnızca yüksekliği kadar
            // yer ayrılır. Sohbet her video karesinde çizildiği için görünmeyen ~80 mesajın metin/rozet/emote
            // yerleşimi her karede boşuna yapılıyordu. Görünür olunca yeniden çizilir ve ölçüsü güncellenir.
            let [olculen_g, olculen_h] = m.cizim_olcusu.get();
            let hedef = git == Some(m.sira);
            if olculen_h > 0.0 && (olculen_g - genislik).abs() < 0.5 {
                let yer = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(genislik, olculen_h));
                if !ui.is_rect_visible(yer.expand(EKRAN_DISI_PAYI)) {
                    ui.allocate_space(egui::vec2(1.0, olculen_h));
                    if hedef {
                        ui.scroll_to_rect_animation(yer, Some(egui::Align::Center), egui::style::ScrollAnimation::none());
                    }
                    continue;
                }
            }
            c.parlaklik = parlayan.filter(|(sira, _)| *sira == m.sira).map_or(0.0, |(_, t)| t);
            let yer = c.mesaj(ui, m);
            m.cizim_olcusu.set([genislik, yer.height()]);
            if hedef {
                ui.scroll_to_rect_animation(yer, Some(egui::Align::Center), egui::style::ScrollAnimation::none());
            }
        }
        ui.add_space(6.0);
        if sona_git {
            ui.scroll_to_cursor_animation(Some(egui::Align::BOTTOM), egui::style::ScrollAnimation::none());
        }
    });
    let Cizim { istenen, rozet_resimleri, eylem, seritte, tik, .. } = c;
    if ui.input(|i| i.pointer.primary_clicked()) {
        app.sohbet_gorunum.son_tik = tik.filter(|_| eylem.is_none());
    }
    for id in istenen {
        let _ = app.emote(id);
    }
    for url in rozet_resimleri {
        let _ = app.resim(&url, crate::arkaplan::ResimTuru::Rozet);
    }

    let hareketsiz = ui.input(|i| i.pointer.time_since_last_movement());
    let g = &mut app.sohbet_gorunum;
    g.donuk = seritte && hareketsiz < DONMA;
    if g.donuk {
        ui.ctx().request_repaint_after(Duration::from_secs_f32(DONMA - hareketsiz + 0.01));
    }
    // Aşağı kaydırılınca (ya da liste panele sığınca) yeni mesajlar yine kendiliğinden akar
    g.yukarida = cikti.state.clamped_offset().y + cikti.inner_rect.height() < cikti.content_size.y - 4.0;
    if git.is_some() || sona_git {
        ui.ctx().request_repaint();
    }
    if g.yukarida || (g.donuk && yeni > 0) {
        en_yeni_dugmesi(app, ui, cikti.inner_rect, yeni);
    }
    if let Some(e) = eylem {
        eylemi_uygula(app, ui, e);
    }
}

/// Liste yukarıdayken altta ortada duran "En yeni mesajlar" düğmesi ve bekleyen mesaj sayısı
fn en_yeni_dugmesi(app: &mut Uygulama, ui: &mut egui::Ui, liste: egui::Rect, yeni: usize) {
    let metin = app.m(M::SohbetEnYeni);
    let metin = if yeni > 0 { format!("{metin} · {yeni}") } else { metin.to_owned() };
    let gal = ui.painter().layout_no_wrap(metin.clone(), egui::FontId::new(12.5, tema::yari()), tema::METIN());
    let boyut = egui::vec2(gal.size().x + 42.0, 30.0);
    let r = egui::Rect::from_center_size(egui::pos2(liste.center().x, liste.bottom() - 24.0), boyut);
    let c = ui.interact(r, ui.scope_id().with("sohbet_en_yeni"), egui::Sense::click());
    c.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &metin));
    let zemin = tema::kontrol_zemini(ui, &c, false);
    let p = ui.painter();
    p.rect(r, 15.0, zemin, egui::Stroke::new(1.0, CIZGI()), egui::StrokeKind::Inside);
    tema::odak_halkasi(p, r, 15.0, &c);
    ikon::ciz(p, egui::Rect::from_center_size(egui::pos2(r.left() + 19.0, r.center().y), egui::vec2(14.0, 14.0)), Ikon::AsagiOk, VURGU());
    p.galley(egui::pos2(r.left() + 30.0, r.center().y - gal.size().y / 2.0), gal, tema::METIN());
    if c.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if c.clicked() {
        app.sohbet_gorunum.sona_git = true;
        app.sohbet_gorunum.son_tik = None;
        ui.ctx().request_repaint();
    }
}

fn eylemi_uygula(app: &mut Uygulama, ui: &egui::Ui, e: Eylem) {
    ui.ctx().request_repaint();
    let bul = |app: &Uygulama, sira: u64| app.sohbet.iter().position(|m| m.sira == sira);
    match e {
        Eylem::Yanitla(sira) => app.yanitla(sira),
        Eylem::Bahset(sira) => {
            if let Some(i) = bul(app, sira) {
                let ad = app.sohbet[i].kullanici.clone();
                app.bahset(&ad);
            }
        }
        // kick.com ile aynı biçim: "ad: içerik"
        Eylem::Kopyala(sira) => {
            if let Some(i) = bul(app, sira) {
                let m = &app.sohbet[i];
                ui.ctx().copy_text(format!("{}: {}", m.kullanici, m.ham_icerik()));
                app.bildir(app.m(M::MesajKopyalandi));
            }
        }
        Eylem::AslinaGit(id) => match app.sohbet.iter().find(|m| m.id == id).map(|m| m.sira) {
            Some(sira) => app.sohbet_gorunum.mesaja_git(sira),
            None => app.bildir(app.m(M::YanitAsilYok)),
        },
    }
}

/// Bir karede mesajları çizerken toplananlar
struct Cizim<'a> {
    a: &'a Uygulama,
    kanal: Option<&'a KanalV2>,
    /// Oturum açık ve sohbet kilitli değil: yanıtla/bahset düğmeleri gösterilir (yoksa yalnızca kopyala)
    yazabilir: bool,
    onceki_tik: Option<u64>,
    tik: Option<u64>,
    /// Çizilen mesajın vurgusu (1 → 0)
    parlaklik: f32,
    istenen: Vec<u64>,
    /// Bu karede çizilen ya da beklenen rozet resimleri: kare sonunda istenir / "kullanıldı" diye işaretlenir
    /// (çizilmeyen rozet birkaç dakika sonra bellekten atılır; diske hiç yazılmaz)
    rozet_resimleri: Vec<String>,
    eylem: Option<Eylem>,
    /// İmleç eylem düğmelerinin üstünde
    seritte: bool,
}

impl Cizim<'_> {
    /// Bir mesaj: (varsa) alıntı satırı, rozetler, ad ve metin; üzerine gelince sağ üstte eylem düğmeleri
    fn mesaj(&mut self, ui: &mut egui::Ui, m: &Mesaj) -> egui::Rect {
        // Zemin içerikten önce çizilmeli ama yüksekliği içerik çizilince belli olur
        let zemin = ui.painter().add(egui::Shape::Noop);
        let (sol, dikey) = if m.bahis { (17, 9) } else { (14, 6) };
        let cizilen = egui::Frame::new().inner_margin(egui::Margin { left: sol, right: 10, top: dikey, bottom: dikey }).show(ui, |ui| {
            ui.spacing_mut().item_spacing = egui::vec2(4.0, 1.0);
            // Satır yüksekliği metin kadar olsun (varsayılan 32 px etkileşim yüksekliği değil)
            ui.spacing_mut().interact_size.y = 18.0;
            if let Some(y) = &m.yanit {
                self.alinti(ui, y);
            }
            ui.horizontal_wrapped(|ui| self.icerik(ui, m));
        });
        let satir = cizilen.response.rect;
        let satir = egui::Rect::from_x_y_ranges(ui.max_rect().x_range(), satir.y_range());
        let ustunde = ui.rect_contains_pointer(satir);
        let kutu = satir.shrink2(egui::vec2(6.0, if m.bahis { 2.0 } else { 1.0 }));
        let mut sekiller = Vec::new();
        if m.bahis {
            // Bizden bahseden (ya da bize yanıt veren) mesaj: yeşil zemin, ince çerçeve ve solda kalın çizgi
            let zemin = VURGU().gamma_multiply(if ustunde { 0.20 } else { 0.14 });
            sekiller.push(egui::Shape::rect_filled(kutu, tema::KOSE_KUCUK, zemin));
            sekiller.push(egui::Shape::rect_stroke(kutu, tema::KOSE_KUCUK, egui::Stroke::new(1.0, VURGU().gamma_multiply(0.55)), egui::StrokeKind::Inside));
            let cizgi = egui::Rect::from_min_size(kutu.min + egui::vec2(3.0, 5.0), egui::vec2(3.0, (kutu.height() - 10.0).max(4.0)));
            sekiller.push(egui::Shape::rect_filled(cizgi, 1.5, VURGU()));
        } else if ustunde {
            sekiller.push(egui::Shape::rect_filled(kutu, 6.0, YUZEY()));
        }
        if self.parlaklik > 0.0 {
            sekiller.push(egui::Shape::rect_filled(kutu, 6.0, VURGU().gamma_multiply(0.30 * self.parlaklik)));
        }
        if !sekiller.is_empty() {
            ui.painter().set(zemin, egui::Shape::Vec(sekiller));
        }
        if ustunde {
            self.eylemler(ui, m, kutu);
        }
        cizilen.response.rect
    }

    /// Yanıtlanan mesaj: ok, yazan ve tek satırlık metin. Tıklanınca asıl mesaja gidilir.
    fn alinti(&mut self, ui: &mut egui::Ui, y: &Yanit) {
        let (r, c) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 18.0), if y.silindi { egui::Sense::hover() } else { egui::Sense::click() });
        let renk = if c.hovered() && !y.silindi { tema::METIN() } else { SOLUK() };
        let orta = r.center().y;
        let yaz = |ui: &egui::Ui, x: f32, metin: &str, aile: egui::FontFamily, en_cok: f32, ham: bool| {
            let gal = tema::tek_satir(ui, metin, egui::FontId::new(12.0, aile), renk, en_cok, ham);
            let g = gal.size().x;
            ui.painter().galley(egui::pos2(x, orta - gal.size().y / 2.0), gal, renk);
            g
        };
        ikon::ciz(ui.painter(), egui::Rect::from_center_size(egui::pos2(r.left() + 6.0, orta), egui::vec2(12.0, 12.0)), Ikon::Yanitla, renk);
        let x = r.left() + 17.0;
        let ad_g = yaz(ui, x, &y.kullanici, tema::yari(), r.width() * 0.45, true);
        let x = x + ad_g + 6.0;
        let metin = if y.silindi { self.a.m(M::MesajSilindi) } else { &y.ozet };
        yaz(ui, x, metin, egui::FontFamily::Proportional, (r.right() - x).max(20.0), !y.silindi);
        if y.silindi {
            return;
        }
        if c.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if c.clicked() {
            self.eylem = Some(Eylem::AslinaGit(y.mesaj_id.clone()));
        }
        c.on_hover_ui(|ui| {
            ui.set_max_width(300.0);
            ui.label(tema::y(&y.kullanici, 12.5));
            tema::uzun_ham(ui, egui::RichText::new(&y.ozet).size(12.5));
        });
    }

    /// Aynı rozet ekrandaki pek çok mesajda geçer: adresi bir kez kopyalanır
    fn rozet_resmi_iste(&mut self, url: &str) {
        if !self.rozet_resimleri.iter().any(|u| u == url) {
            self.rozet_resimleri.push(url.to_owned());
        }
    }

    fn icerik(&mut self, ui: &mut egui::Ui, m: &Mesaj) {
        let a = self.a;
        for r in &m.rozetler {
            match r {
                Rozet::Tur(t) => {
                    if let Some((ad, renk)) = rozet(a, t) {
                        rozet_ciz(ui, ad, renk);
                    }
                }
                // Kanalın kendi abone rozeti (süreye göre); kanalın rozeti yoksa ya da resim henüz
                // gelmediyse yazılı "Abone" etiketi
                Rozet::Abone { ay } => {
                    let ipucu = format!("{} · {ay}", a.m(M::RozetAbone));
                    let url = self.kanal.and_then(|k| k.abone_rozeti(*ay));
                    let cizildi = url.is_some_and(|u| resim_rozeti(ui, a, u, &ipucu));
                    if let Some(u) = url {
                        self.rozet_resmi_iste(u);
                    }
                    if !cizildi {
                        if let Some((ad, renk)) = rozet(a, "subscriber") {
                            rozet_ciz(ui, ad, renk);
                        }
                    }
                }
                Rozet::Resim { url, ad } => {
                    resim_rozeti(ui, a, url, ad);
                    self.rozet_resmi_iste(url);
                }
            }
        }
        let renk = tema::okunur(m.renk.map(|[r, g, b]| Color32::from_rgb(r, g, b)).unwrap_or(VURGU()));
        ui.label(tema::y(format!("{}:", m.kullanici), 13.5).color(renk));
        for p in &m.parcalar {
            match p {
                Parca::Metin(t) => {
                    let t = t.trim();
                    if !t.is_empty() {
                        tema::uzun_ham(ui, egui::RichText::new(t).size(13.5));
                    }
                }
                Parca::Emote { id, ad } => match a.emoteler.get(id) {
                    Some(crate::app::ResimDurumu::Hazir(d)) => {
                        let [w, h] = d.resolution();
                        let olcek = 26.0 / h.max(1) as f32;
                        ui.add(egui::Image::from_texture(egui::load::SizedTexture::new(d.id(), egui::vec2(w as f32 * olcek, 26.0)))).on_hover_text(ad);
                    }
                    durum => {
                        if durum.is_none() {
                            self.istenen.push(*id);
                        }
                        ui.label(egui::RichText::new(ad).size(13.0).italics().color(SOLUK()));
                    }
                },
            }
        }
    }

    /// Mesajın sağ üstündeki düğmeler. Satırın içinde kalır: imleç düğmeye giderken üstteki mesaja geçmez.
    fn eylemler(&mut self, ui: &mut egui::Ui, m: &Mesaj, satir: egui::Rect) {
        const BOY: f32 = 22.0;
        let a = self.a;
        let hepsi = [(Ikon::Yanitla, M::Yanitla, true), (Ikon::Bahset, M::BahsetIpucu, true), (Ikon::Kopyala, M::MesajiKopyala, false)];
        let gosterilen = || hepsi.iter().filter(|(_, _, yazmak)| self.yazabilir || !yazmak);
        let boyut = egui::vec2(gosterilen().count() as f32 * BOY + 4.0, BOY.min(satir.height() - 6.0));
        let r = egui::Rect::from_min_size(egui::pos2(satir.right() - boyut.x - 3.0, satir.top() + if m.bahis { 5.0 } else { 3.0 }), boyut);
        ui.painter().rect(r, 7.0, YUZEY_UST(), egui::Stroke::new(1.0, CIZGI()), egui::StrokeKind::Inside);
        // Kimlik mesaja özgü: basma ile bırakma arasında satır değişirse başka mesaja tıklanmış sayılmaz
        let ic = egui::UiBuilder::new().id_salt(("sohbet_eylem", m.sira)).max_rect(r.shrink2(egui::vec2(2.0, 0.0)));
        let mut ic = ui.new_child(ic.layout(egui::Layout::left_to_right(egui::Align::Center)));
        ic.spacing_mut().item_spacing.x = 0.0;
        let mut secilen = None;
        for (simge, ad, _) in gosterilen() {
            let gecis = egui::Id::unique(("sohbet_eylem", a.m(*ad)));
            if ikon::dugme_gecisli(&mut ic, *simge, BOY, a.m(*ad), Some(gecis)).clicked() {
                secilen = Some(*simge);
            }
        }
        self.seritte = ui.rect_contains_pointer(r);
        match secilen {
            Some(Ikon::Yanitla) => self.eylem = Some(Eylem::Yanitla(m.sira)),
            Some(Ikon::Bahset) => self.eylem = Some(Eylem::Bahset(m.sira)),
            Some(_) => self.eylem = Some(Eylem::Kopyala(m.sira)),
            None if self.eylem.is_none() && !self.seritte && ui.input(|i| i.pointer.primary_clicked()) => {
                self.tik = Some(m.sira);
                // kick.com'daki gibi: mesaja çift tıklamak da yanıtlar. egui çift tıklamayı yalnız konumdan sayar: ilk tıklama
                // listeyi kaydırdıysa ikincisi başka mesaja düşer, ona yanıt başlatılmaz (iki tıklama tek karede de gelebilir)
                let (cift, basma) = ui.input(|i| {
                    let basma = |e: &&egui::Event| matches!(e, egui::Event::PointerButton { button: egui::PointerButton::Primary, pressed: true, .. });
                    (i.pointer.button_double_clicked(egui::PointerButton::Primary), i.events.iter().filter(basma).count())
                });
                if self.yazabilir && cift && (self.onceki_tik == Some(m.sira) || basma > 1) {
                    self.eylem = Some(Eylem::Yanitla(m.sira));
                }
            }
            None => {}
        }
    }
}

pub const MESAJ_SINIRI: usize = 500;

/// Kilidin kullanıcıya gösterilen sebebi (Arapça mantıksal sırada; `tema::uzun_ham` ile çizilir)
fn kilit_metni(k: &Kilit) -> String {
    match k {
        Kilit::Acik => String::new(),
        Kilit::KaliciYasak => sistem_metni(M::SohbetKilitYasak).to_string(),
        Kilit::Susturuldu { kalan_sn } => sistem_metni(M::SohbetKilitSusturma).replace("{}", &saniye_metni(*kalan_sn)),
        Kilit::SadeceAbone => sistem_metni(M::SohbetKilitAbone).to_string(),
        Kilit::TakipGerekli => sistem_metni(M::SohbetKilitTakip).to_string(),
        Kilit::TakipSuresi { kalan_dk } => sistem_metni(M::SohbetKilitTakipSure).replace("{}", &dakika_metni(*kalan_dk)),
    }
}

/// Sohbetin etkin modları (takipçi / abone / emote / yavaş). Boşsa sohbet herkese açık.
fn etkin_modlar(app: &Uygulama) -> Vec<String> {
    let Some(a) = app.sohbet_ayar.as_ref() else { return Vec::new() };
    let mut m = Vec::new();
    if a.abone_modu {
        m.push(app.m(M::SohbetAboneModu).to_string());
    }
    if a.takipci_modu {
        let mut h = app.m(M::SohbetTakipciModu).to_string();
        if a.takip_dk > 0 {
            h.push_str(&format!(" · {}", dakika_metni(a.takip_dk)));
        }
        m.push(h);
    }
    if a.emote_modu {
        m.push(app.m(M::SohbetEmoteModu).to_string());
    }
    if a.yavas_sn > 0 {
        m.push(app.m(M::SohbetYavasMod).replace("{}", &aralik_metni(a.yavas_sn)));
    }
    m
}

/// Başlıktaki (i) düğmesi: tıklanınca sohbet kurallarını küçük bir pencerede gösterir (alanı kalabalıklaştırmaz)
fn bilgi_dugmesi(app: &Uygulama, ui: &mut egui::Ui) {
    if app.sohbet_ayar.is_none() {
        return;
    }
    let modlar = etkin_modlar(app);
    let cevap = ikon::dugme(ui, Ikon::Bilgi, 32.0, app.m(M::SohbetKurallari));
    if !modlar.is_empty() {
        // Etkin bir kural var: sağ üstte küçük yeşil nokta
        ui.painter().circle_filled(cevap.rect.right_top() + egui::vec2(-7.0, 7.0), 3.0, VURGU());
    }
    tema::menu(&cevap, false).frame(tema::menu_cercevesi().inner_margin(egui::Margin::same(14))).show(|ui| {
        ui.set_min_width(200.0);
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(tema::y(app.m(M::SohbetKurallari), 13.0));
        ui.add_space(4.0);
        if modlar.is_empty() {
            tema::uzun(ui, egui::RichText::new(app.m(M::SohbetHerkeseAcik)).size(12.5).color(SOLUK()));
        }
        for m in modlar {
            ui.horizontal(|ui| {
                let (d, _) = ui.allocate_exact_size(egui::vec2(6.0, 14.0), egui::Sense::hover());
                ui.painter().circle_filled(d.center(), 2.5, VURGU());
                ui.label(egui::RichText::new(m).size(12.5));
            });
        }
    });
}

/// Kilitliyken giriş alanının altındaki açıklama kartı: sebep + (varsa) tek tıkla Kick'te takip/abone
fn kilit_karti(app: &mut Uygulama, ui: &mut egui::Ui, kilit: &Kilit) {
    let metin = kilit_metni(kilit);
    let eylem = match kilit {
        Kilit::TakipGerekli => Some(M::KickteTakipEt),
        Kilit::SadeceAbone => Some(M::KickteAboneOl),
        _ => None,
    };
    ui.add_space(8.0);
    egui::Frame::new()
        .fill(YUZEY())
        .corner_radius(tema::KOSE)
        .stroke(egui::Stroke::new(1.0, UYARI().linear_multiply(0.6)))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let (r, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
                ikon::ciz(ui.painter(), r, Ikon::Kilit, UYARI());
                ui.vertical(|ui| {
                    tema::uzun_ham(ui, egui::RichText::new(&metin).size(12.5).color(tema::METIN()));
                    if app.kanal_sayfasi_acik {
                        ui.add_space(4.0);
                        ui.horizontal_top(|ui| {
                            ui.add(tema::Cark::new().size(12.0).color(VURGU()));
                            tema::uzun(ui, egui::RichText::new(app.m(M::KanalSayfasiAcik)).size(11.5).color(SOLUK()));
                        });
                    } else if let Some(e) = eylem {
                        ui.add_space(6.0);
                        if tema::birincil_kucuk(ui, app.m(e)).clicked() {
                            if e == M::KickteTakipEt {
                                // Uygulamadaki "Takip Et" düğmesiyle aynı yol (Kick hesabı yoksa giriş kartı)
                                app.takip_dugmesi();
                            } else {
                                app.kanal_sayfasini_ac(None);
                            }
                        }
                    } else if matches!(kilit, Kilit::TakipSuresi { .. }) && ui.link(egui::RichText::new(app.m(M::YenidenKontrol)).size(12.0)).clicked() {
                        app.sohbet_kurali_yenile();
                    }
                });
            });
        });
}

/// Yavaş mod açıkken mesaj kutusunun üstündeki satır: aralık, geri sayım ya da muafiyet
fn yavas_mod_satiri(app: &Uygulama, ui: &mut egui::Ui, kalan_sn: u64) {
    let aralik = app.yavas_sn();
    if aralik == 0 {
        return;
    }
    let bekliyor = kalan_sn > 0;
    let sag = if app.yavas_muaf() {
        Some(app.m(M::SohbetYavasMuaf).to_owned())
    } else {
        bekliyor.then(|| app.m(M::SohbetYavasBekle).replace("{}", &aralik_metni(kalan_sn)))
    };
    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 18.0), egui::Sense::hover());
    let y = r.center().y;
    let renk = if bekliyor { UYARI() } else { SOLUK() };
    ikon::ciz(ui.painter(), egui::Rect::from_center_size(egui::pos2(r.left() + 9.0, y), egui::vec2(13.0, 13.0)), Ikon::Saat, renk);
    let mut sinir = r.right() - 2.0;
    if let Some(s) = sag {
        let gal = ui.painter().layout_no_wrap(s, egui::FontId::new(12.0, tema::yari()), renk);
        sinir -= gal.size().x;
        ui.painter().galley(egui::pos2(sinir, y - gal.size().y / 2.0), gal, renk);
        sinir -= 8.0;
    }
    let x = r.left() + 20.0;
    let gal = tema::tek_satir(
        ui,
        &app.m(M::SohbetYavasMod).replace("{}", &aralik_metni(aralik)),
        egui::FontId::proportional(12.0),
        renk,
        (sinir - x).max(10.0),
        false,
    );
    ui.painter().galley(egui::pos2(x, y - gal.size().y / 2.0), gal, renk);
    ui.add_space(6.0);
}

/// Gönder düğmesinin yerindeki geri sayım: azalan halka ve ortasında saniye. `oran`: kalan / aralık
fn geri_sayim_ciz(p: &egui::Painter, r: egui::Rect, sn: u64, oran: f32) {
    p.rect_filled(r, 9.0, YUZEY_UST());
    let yaricap = r.width() * 0.5 - 4.0;
    p.circle_stroke(r.center(), yaricap, egui::Stroke::new(2.0, CIZGI()));
    let tur = std::f32::consts::TAU * oran.clamp(0.0, 1.0);
    let n = (tur * 8.0).ceil().max(1.0) as usize;
    let yay = (0..=n).map(|i| r.center() + egui::Vec2::angled(-std::f32::consts::FRAC_PI_2 - tur * i as f32 / n as f32) * yaricap).collect();
    p.add(egui::Shape::line(yay, egui::Stroke::new(2.0, UYARI())));
    let boy = if sn > 99 { 10.0 } else { 12.5 };
    p.text(r.center(), egui::Align2::CENTER_CENTER, sn, egui::FontId::new(boy, tema::kalin()), tema::METIN());
}

/// Yanıt yazılırken mesaj kutusunun içinde, metnin üstünde duran bölüm: kime yanıt verildiği, asıl metin ve iptal düğmesi
fn yanit_cubugu(app: &mut Uygulama, ui: &mut egui::Ui) {
    let Some(y) = &app.yanit else { return };
    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 38.0), egui::Sense::hover());
    let (x, en_cok) = (r.left() + 19.0, r.width() - 19.0 - 34.0);
    ikon::ciz(ui.painter(), egui::Rect::from_center_size(egui::pos2(r.left() + 6.0, r.top() + 11.0), egui::vec2(14.0, 14.0)), Ikon::Yanitla, VURGU());
    let baslik = app.m(M::YanitlananKisi).replace("{}", &y.hedef.kullanici);
    let gal = tema::tek_satir(ui, &baslik, egui::FontId::new(12.5, tema::yari()), tema::METIN(), en_cok, false);
    ui.painter().galley(egui::pos2(x, r.top() + 11.0 - gal.size().y / 2.0), gal, tema::METIN());
    let (metin, renk) = if y.silindi { (app.m(M::MesajSilindi), UYARI()) } else { (y.ozet.as_str(), SOLUK()) };
    let gal = tema::tek_satir(ui, metin, egui::FontId::proportional(12.0), renk, en_cok, !y.silindi);
    ui.painter().galley(egui::pos2(x, r.top() + 28.0 - gal.size().y / 2.0), gal, renk);
    let dugme = egui::Rect::from_min_size(egui::pos2(r.right() - 32.0, r.top() + 2.0), egui::vec2(26.0, 26.0));
    let mut ic = ui.new_child(egui::UiBuilder::new().id_salt("yanit_iptal").max_rect(dugme));
    if ikon::dugme(&mut ic, Ikon::Kapat, 26.0, app.m(M::YanitIptal)).clicked() {
        app.yanit = None;
        app.sohbet_gorunum.odak_iste = true;
        ui.ctx().request_repaint();
    }
    let y = r.bottom() + 3.0;
    ui.painter().hline(r.left()..=r.right() - 6.0, y, egui::Stroke::new(1.0, CIZGI()));
    ui.add_space(6.0);
}

fn mesaj_alani(app: &mut Uygulama, ui: &mut egui::Ui) {
    let girisli = app.oturum_kullanici.is_some();
    let kilit = app.sohbet_kilidi();
    let kalan = app.yavas_kalan();
    // Ekrandaki sayı (yukarı yuvarlanır): bir sonraki saniyeye geçerken yeniden çizilir, arada değil
    let kalan_sn = kalan.as_secs_f32().ceil() as u64;
    if kalan_sn > 0 {
        ui.ctx().request_repaint_after(kalan.saturating_sub(Duration::from_secs(kalan_sn - 1)) + Duration::from_millis(5));
    }
    // Yavaş mod beklerken de yazılabilir: taslak hazırlanır, süre dolunca gönderilir
    let etkin = girisli && !app.mesaj_gonderiliyor && kilit == Kilit::Acik;
    let gonderilebilir = etkin && kalan_sn == 0 && !app.yanit.as_ref().is_some_and(|y| y.silindi);
    let kutu_id = ui.make_persistent_id("mesaj_kutusu");
    if std::mem::take(&mut app.sohbet_gorunum.odak_iste) && etkin {
        let mut durum = egui::TextEdit::load_state(ui.ctx(), kutu_id).unwrap_or_default();
        let son = egui::text::CCursor::new(app.mesaj.chars().count());
        durum.cursor.set_char_range(Some(egui::text::CCursorRange::one(son)));
        durum.store(ui.ctx(), kutu_id);
        ui.memory_mut(|m| m.request_focus(kutu_id));
    }
    let odakta = ui.memory(|m| m.has_focus(kutu_id));
    // Enter: gönder (beklerken `mesaj_gonder` reddeder; TextEdit'e satır sonu olarak gitmeden önce yakalanır); Shift+Enter yok sayılır
    let mut gonder = false;
    if odakta && etkin {
        gonder = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
        ui.input_mut(|i| i.consume_key(egui::Modifiers::SHIFT, egui::Key::Enter));
    }
    if girisli && kilit == Kilit::Acik {
        yavas_mod_satiri(app, ui, kalan_sn);
    }
    let cizgi = if odakta && etkin { VURGU().linear_multiply(0.85) } else { CIZGI() };
    let cerceve = egui::Frame::new()
        .fill(YUZEY())
        .corner_radius(tema::KOSE_KART)
        .stroke(egui::Stroke::new(if odakta && etkin { 1.5 } else { 1.0 }, cizgi))
        .inner_margin(egui::Margin { left: 12, right: 6, top: 6, bottom: 6 });
    cerceve.show(ui, |ui| {
        ui.set_width(ui.available_width());
        if girisli {
            yanit_cubugu(app, ui);
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let dugme_g = 34.0;
            let ipucu: &str = if !girisli {
                app.m(M::MesajIcinGiris)
            } else if kilit != Kilit::Acik {
                // Sebebin tamamı alttaki kartta; kutuda kısa ipucu (tek satıra sığsın)
                app.m(M::SohbetKilitliIpucu)
            } else {
                app.m(M::MesajIpucu)
            };
            // Görünen satır sayısı (1–4): metin bu genişlikte kaç satıra sarılıyorsa; fazlası kutu içinde kayar
            let yazi = egui::FontId::proportional(14.0);
            let metin_g = ui.available_width() - dugme_g - 8.0;
            let satir_h = ui.fonts_mut(|f| f.row_height(&yazi));
            let satir = if app.mesaj.is_empty() {
                1
            } else {
                ui.fonts_mut(|f| f.layout(app.mesaj.clone(), yazi.clone(), Color32::WHITE, metin_g)).rows.len().clamp(1, 4)
            };
            let kutu_h = satir as f32 * satir_h + 14.0;
            let metin_h = ui
                .add_enabled_ui(etkin, |ui| {
                    let kutu = egui::TextEdit::multiline(&mut app.mesaj)
                        .id(kutu_id)
                        .hint_text(egui::RichText::new(ipucu).color(SOLUK()))
                        .char_limit(MESAJ_SINIRI)
                        // Boşluk çerçevede verilir: çerçeve verilince `margin` yok sayılıyor, yazı kutunun üstüne yapışıyordu
                        .frame(egui::Frame::NONE.inner_margin(egui::Margin { left: 0, right: 0, top: 8, bottom: 6 }))
                        .desired_rows(1)
                        .desired_width(metin_g)
                        .font(yazi.clone());
                    // En çok 4 satır; daha uzunsa kutu içinde kaydırılır
                    egui::ScrollArea::vertical()
                        .max_height(kutu_h)
                        .min_scrolled_height(kutu_h)
                        .id_salt("mesaj_kaydir")
                        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                        .show(ui, |ui| ui.add(kutu))
                        .inner_rect
                        .height()
                })
                .inner;
            // Gönder düğmesi metin kutusunun yüksekliğinde bir sütunda, alta hizalı (kutu büyüyünce aşağıda
            // kalır). Sütun yüksekliği sabitlenir; yoksa alt düzen panelin tüm yüksekliğini kaplar.
            ui.allocate_ui_with_layout(egui::vec2(dugme_g, metin_h.max(dugme_g)), egui::Layout::bottom_up(egui::Align::Center), |ui| {
                let bos = app.mesaj.trim().is_empty();
                let basilir = gonderilebilir && !bos;
                let (r, cevap) = ui.allocate_exact_size(egui::vec2(dugme_g, dugme_g), if basilir { egui::Sense::click() } else { egui::Sense::hover() });
                let p = ui.painter();
                if app.mesaj_gonderiliyor {
                    p.rect_filled(r, 9.0, YUZEY_UST());
                    tema::Cark::new().size(16.0).color(VURGU()).paint_at(ui, r.shrink(8.0));
                } else if etkin && kalan_sn > 0 {
                    geri_sayim_ciz(p, r, kalan_sn, kalan.as_secs_f32() / app.yavas_sn().max(kalan_sn) as f32);
                } else {
                    let (zemin, renk) = if basilir { (tema::vurgu_zemini(ui, &cevap), Color32::BLACK) } else { (YUZEY_UST(), SOLUK()) };
                    p.rect_filled(r, 9.0, zemin);
                    ikon::ciz(p, r.shrink(9.0), Ikon::Gonder, renk);
                }
                if cevap.hovered() && basilir {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                let ipucu = match kalan_sn {
                    1.. => app.m(M::SohbetYavasBekle).replace("{}", &aralik_metni(kalan_sn)),
                    _ => app.m(M::Gonder).to_owned(),
                };
                if cevap.on_hover_text(ipucu).clicked() {
                    gonder = true;
                }
            });
        });
    });
    // Alt satır: sınıra yaklaşınca karakter sayacı; giriş yoksa açıklama + giriş bağlantısı
    let n = app.mesaj.chars().count();
    if girisli && n > MESAJ_SINIRI - 100 {
        ui.add_space(3.0);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let renk = if n >= MESAJ_SINIRI { CANLI } else { SOLUK() };
            ui.label(egui::RichText::new(format!("{n}/{MESAJ_SINIRI}")).size(11.0).color(renk));
        });
    }
    if girisli && kilit != Kilit::Acik {
        kilit_karti(app, ui, &kilit);
    }
    if !girisli {
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if app.giris_bekleniyor {
                let c = ui
                    .horizontal(|ui| {
                        ui.add(tema::Cark::new().size(14.0));
                        ui.label(egui::RichText::new(app.m(M::GirisBekleniyor)).size(12.0).color(SOLUK()));
                    })
                    .response
                    .interact(egui::Sense::click())
                    .on_hover_text(app.m(M::GirisTekrarAc));
                if c.clicked() {
                    app.giris_yap();
                }
            } else {
                ui.label(egui::RichText::new(app.m(M::HesapsizIzleme)).size(12.0).color(SOLUK()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if tema::birincil_kucuk(ui, app.m(M::GirisYapKisa)).clicked() {
                        app.giris_yap();
                    }
                });
            }
        });
    }
    if gonder {
        // Kick sohbeti tek satır: satır sonları boşluğa çevrilir
        if app.mesaj.contains('\n') {
            app.mesaj = app.mesaj.split_whitespace().collect::<Vec<_>>().join(" ");
        }
        app.mesaj_gonder();
        ui.memory_mut(|m| m.request_focus(kutu_id));
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    fn sohbet(siralar: Range<u64>) -> VecDeque<Mesaj> {
        siralar
            .map(|sira| {
                let m = serde_json::json!({"id": sira.to_string(), "content": "x", "sender": {"username": "a"}});
                Mesaj { sira, ..crate::kick::sohbet::mesaj_ayristir(&m).unwrap() }
            })
            .collect()
    }

    #[test]
    fn liste_akarken_son_mesajlar_cizilir() {
        let mut g = Gorunum::default();
        assert_eq!(g.aralik(&sohbet(0..0)), (0..0, 0));
        assert_eq!(g.aralik(&sohbet(0..30)), (0..30, 0));
        assert_eq!(g.aralik(&sohbet(50..300)), (150..250, 0));
    }

    #[test]
    fn yukarida_listenin_basi_sabit_kalir() {
        let mut g = Gorunum::default();
        g.aralik(&sohbet(0..250));
        g.yukarida = true;
        // 40 yeni mesaj: ilk çizilen mesaj (sıra 150) değişmez, yeniler alta eklenir ve sayılır
        assert_eq!(g.aralik(&sohbet(0..290)), (150..290, 40));
        // Liste baştan kısalsa da (üst sınır) aynı mesajdan başlar
        assert_eq!(g.aralik(&sohbet(100..290)), (50..190, 40));
        // Asıl mesaj daha eskideyse liste oraya kadar uzar
        g.mesaja_git(120);
        assert_eq!(g.aralik(&sohbet(100..290)), (20..190, 40));
        g.yukarida = false;
        assert_eq!(g.aralik(&sohbet(100..290)), (90..190, 0));
    }

    #[test]
    fn dugmelerin_ustundeyken_liste_kaymaz() {
        let mut g = Gorunum::default();
        g.aralik(&sohbet(0..120));
        g.donuk = true;
        assert_eq!(g.aralik(&sohbet(0..125)), (20..120, 5));
        g.donuk = false;
        assert_eq!(g.aralik(&sohbet(0..125)), (25..125, 0));
    }
}
