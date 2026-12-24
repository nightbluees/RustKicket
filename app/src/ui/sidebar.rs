//! Sol panel: Kick'te takip edilen kanallar ve önerilen canlı kanallar (avatar, kategori, izleyici).
//! "Takip Edilen Kanallar": Kick hesabıyla girişte Kick'teki takipler (Kick'ten alınır; takip etmek/bırakmak yayın
//! sayfasındaki "Takip Et" düğmesiyle). Girişsizken aynı bölüm YEREL FAVORİLERİ gösterir (`yerel_favori.rs`; giriş
//! gerektirmez, bu bilgisayarda). Girişliyken yerel favoriler ayrı "Yerel Favoriler" başlığıyla altta durur.
//! Daraltılmış hâlde yalnızca avatarlar ve canlı göstergesi.

use crate::app::{Liste, Sayfa, SeciliKanal, Uygulama};
use crate::arkaplan::ResimTuru;
use crate::kick::resmi::Yayin;
use crate::localization::M;
use crate::ui::ikon::{self, Ikon};
use crate::ui::tema::{self, ARKA_PLAN, SOLUK};
use eframe::egui;

struct Satir {
    kanal: SeciliKanal,
    canli: bool,
    sabit: bool,
}

fn yayindan(y: &Yayin) -> Satir {
    Satir { kanal: SeciliKanal::from(y), canli: true, sabit: false }
}

pub fn goster(app: &mut Uygulama, ui: &mut egui::Ui) {
    // Pencere (mantıksal genişlik; büyük ölçekte daha küçük) sohbetle birlikte izleme sayfasına dar
    // geliyorsa sol panel kendiliğinden simge görünümüne geçer (kayıtlı tercih değişmez)
    let sohbet_acik = app.sayfa == Sayfa::Izle && app.ayarlar.sohbet_paneli_acik && !app.tam_ekran;
    let otomatik_dar = sohbet_acik && ui.available_width() < 1100.0;
    let dar = !app.ayarlar.sol_panel_acik || otomatik_dar;
    let genislik = if dar { 68.0 } else { 256.0 };
    // Çerçeve çizgisi yok: paneli içerikten egui'nin tek ayırıcı çizgisi ayırır
    let cerceve = egui::Frame::new().fill(ARKA_PLAN()).inner_margin(egui::Margin { left: 8, right: if dar { 2 } else { 4 }, top: 10, bottom: 8 });

    // Favoriler: canlı olanlar önce, izleyiciye göre
    // Önce sıralanır, sonra yalnızca gösterilecek olanlar kopyalanır (bu kod her karede çalışır)
    let mut sirali: Vec<_> = app.favoriler.iter().map(|f| (f, app.favori_canli.get(&f.slug))).collect();
    // Sabitlenenler en üstte; sonra canlılar (izleyiciye göre)
    sirali.sort_by_key(|(f, y)| (!f.sabit, y.is_none(), std::cmp::Reverse(y.map_or(0, |y| y.izleyici))));
    let takip_toplam = sirali.len();
    if !app.takip_hepsi && !dar {
        sirali.truncate(TAKIP_ILK);
    }
    let favoriler: Vec<Satir> = sirali
        .into_iter()
        .map(|(f, y)| match y {
            Some(y) => {
                let mut s = Satir { sabit: f.sabit, ..yayindan(y) };
                // Hesapsız canlı durum yanıtında profil resmi yok: kayıtlı resim kullanılır
                if s.kanal.avatar.is_none() {
                    s.kanal.avatar = f.avatar.clone();
                }
                if s.kanal.yayinci_id == 0 {
                    s.kanal.yayinci_id = f.yayinci_id;
                }
                s
            }
            None => Satir {
                kanal: SeciliKanal { slug: f.slug.clone(), yayinci_id: f.yayinci_id, avatar: f.avatar.clone(), ..Default::default() },
                canli: false,
                sabit: f.sabit,
            },
        })
        .collect();
    // Yerel favoriler (girişsiz, bu bilgisayarda): canlılar önce (izleyiciye göre), sonra eklenme sırasıyla.
    // Çevrimdışı kanallar listede kalır.
    let mut yerel_sirali: Vec<_> = app.yerel.liste.iter().map(|f| (f, app.yerel_canli.get(&f.slug))).collect();
    yerel_sirali.sort_by_key(|(f, y)| (y.is_none(), std::cmp::Reverse(y.map_or(0, |y| y.izleyici)), f.eklendi));
    let yerel_toplam = yerel_sirali.len();
    if !app.yerel_hepsi && !dar {
        yerel_sirali.truncate(TAKIP_ILK);
    }
    let yerel: Vec<Satir> = yerel_sirali
        .into_iter()
        .map(|(f, y)| {
            let mut s = match y {
                Some(y) => yayindan(y),
                None => Satir { kanal: SeciliKanal { slug: f.slug.clone(), yayinci_id: f.kullanici_id, ..Default::default() }, canli: false, sabit: false },
            };
            if s.kanal.avatar.is_none() {
                s.kanal.avatar = f.avatar.clone();
            }
            if s.kanal.yayinci_id == 0 {
                s.kanal.yayinci_id = f.kullanici_id;
            }
            if s.kanal.ad.is_empty() || s.kanal.ad == s.kanal.slug {
                s.kanal.ad = if f.ad.is_empty() { f.slug.clone() } else { f.ad.clone() };
            }
            s
        })
        .collect();
    // Son izlenenler: takip listesinde olmayanlar; canlı bilgisi biliniyorsa kullanılır
    let bilinen = |slug: &str| -> Option<&Yayin> {
        app.onerilen
            .iter()
            .chain(match &app.liste {
                Liste::Hazir(l) => l.iter(),
                _ => [].iter(),
            })
            .find(|y| y.slug == slug)
    };
    let gecmis = &app.ayarlar.gecmis;
    let son_izlenen: Vec<Satir> = gecmis
        .kanallar()
        .iter()
        .filter(|s| !app.favoriler.iter().any(|f| &f.slug == *s) && !app.yerel.iceriyor(0, s))
        .map(|s| {
            let mut satir = match bilinen(s) {
                Some(y) => yayindan(y),
                None => Satir { kanal: SeciliKanal { slug: s.clone(), ..Default::default() }, canli: false, sabit: false },
            };
            // Çevrimdışı kanalın resmi listelerde yok: hatırlanan resim kullanılır
            if satir.kanal.avatar.is_none() {
                satir.kanal.avatar = gecmis.avatar(s).cloned();
            }
            satir
        })
        .collect();
    let onerilen: Vec<Satir> = app
        .onerilen
        .iter()
        .filter(|y| !app.favoriler.iter().any(|f| f.slug == y.slug) && !app.yerel.iceriyor(y.yayinci_id, &y.slug) && !gecmis.kanallar().contains(&y.slug))
        .take(10)
        .map(yayindan)
        .collect();

    let mut ac: Option<SeciliKanal> = None;
    egui::Panel::left("sol").resizable(false).exact_size(genislik).frame(cerceve).show(ui, |ui| {
        app.isik_yeri_ayir(ui);
        tema::kaydirma(ui, egui::ScrollArea::vertical().auto_shrink([false, false]), |ui| {
            // Satırlar arası dar: her satırın kendi iç boşluğu var
            ui.spacing_mut().item_spacing.y = 2.0;
            // --- Takip edilen kanallar
            // Girişsiz: bu bölüm YALNIZCA yerel favorileri gösterir. Kick hesabıyla girişte Kick'teki takipler burada,
            // yerel favoriler ayrı başlıkla hemen altında (iki liste birbirine karışmaz).
            if !app.kick_listesi_var() {
                if let Some(k) = yerel_bolumu(app, ui, &yerel, yerel_toplam, app.m(M::Favoriler), dar, true) {
                    ac = Some(k);
                }
                if !dar {
                    ui.add_space(12.0);
                }
            } else {
                if !dar {
                    bolum_basligi(ui, app.m(M::Favoriler), |_| {});
                    // Durum: yükleniyor / hata / boş
                    if app.takip_yukleniyor && !favoriler.is_empty() && app.favori_canli.is_empty() {
                        ui.horizontal(|ui| {
                            ui.add(tema::Cark::new());
                            ui.label(tema::s(app.m(M::TakipYukleniyor), 12.0));
                        });
                    }
                    if let Some(h) = app.takip_hatasi.clone() {
                        tema::uzun(ui, egui::RichText::new(h).size(11.5).color(tema::UYARI()));
                        if tema::yazi_dugmesi(ui, app.m(M::Yenile), 13.0, SOLUK()).clicked() {
                            app.takip_yenile();
                        }
                    }
                    if favoriler.is_empty() && !app.takip_cekiliyor {
                        bilgi_kutusu(ui, |ui| {
                            tema::uzun(ui, tema::y(app.m(M::FavoriYok), 13.0));
                            ui.add_space(4.0);
                            tema::uzun(ui, tema::s(app.m(M::TakipBilgi), 12.0));
                        });
                    }
                }
                for s in favoriler.iter() {
                    let c = satir(app, ui, s, dar);
                    if c.clicked() {
                        ac = Some(s.kanal.clone());
                    }
                    // Sağ tık: başa sabitle (yalnızca görünüm; takibi bırakmak kanal sayfasındaki "Takip Ediliyor" düğmesiyle)
                    c.context_menu(|ui| {
                        let (m, yeni) = if s.sabit { (M::SabitlemeyiKaldir, false) } else { (M::Sabitle, true) };
                        if ui.button(app.m(m)).clicked() {
                            app.sabitle(&s.kanal.slug, yeni);
                            ui.close();
                        }
                        favori_menusu(app, ui, &s.kanal);
                    });
                }
                if !dar && takip_toplam > TAKIP_ILK {
                    let metin = if app.takip_hepsi { app.m(M::DahaAz) } else { app.m(M::DahaFazla) };
                    if tema::yazi_dugmesi(ui, metin, 13.0, SOLUK()).clicked() {
                        app.takip_hepsi = !app.takip_hepsi;
                    }
                }
                if !dar {
                    ui.add_space(12.0);
                }
                // --- Yerel favoriler (girişliyken ayrı bölüm; boşsa gösterilmez)
                if yerel_toplam > 0 {
                    if dar && !favoriler.is_empty() {
                        ayrac(ui);
                    }
                    if let Some(k) = yerel_bolumu(app, ui, &yerel, yerel_toplam, app.m(M::YerelFavoriler), dar, false) {
                        ac = Some(k);
                    }
                    if !dar {
                        ui.add_space(12.0);
                    }
                }
            }
            // --- Son izlenenler (takip listesinde olmayanlar); başlığın sağında "Temizle". Geçmiş kapalıyken liste ve
            // "Geri al" boş gelir: başlık, satır ya da boşluk çizilmez.
            if !son_izlenen.is_empty() && !dar {
                let mut temizle = false;
                bolum_basligi(ui, app.m(M::SonIzlenenler), |ui| temizle = tema::yazi_dugmesi(ui, app.m(M::Temizle), 12.5, SOLUK()).clicked());
                if temizle {
                    app.son_izlenenleri_temizle();
                }
                for s in son_izlenen.iter() {
                    let c = satir(app, ui, s, dar);
                    if c.clicked() {
                        ac = Some(s.kanal.clone());
                    }
                    c.context_menu(|ui| favori_menusu(app, ui, &s.kanal));
                }
                ui.add_space(12.0);
            } else if !dar {
                // Temizlendikten sonra kısa süre "Geri al"
                if let Some(kalan) = app.ayarlar.gecmis.geri_al_kalan() {
                    ui.ctx().request_repaint_after(kalan);
                    let mut geri_al = false;
                    egui::Frame::new().fill(tema::YUZEY()).corner_radius(tema::KOSE).inner_margin(egui::Margin { left: 12, right: 4, top: 4, bottom: 4 }).show(
                        ui,
                        |ui| {
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                geri_al = tema::yazi_dugmesi(ui, app.m(M::GeriAl), 12.5, tema::VURGU()).clicked();
                                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                                    ui.add(egui::Label::new(tema::s(app.m(M::SonIzlenenlerTemizlendi), 12.0)).truncate());
                                });
                            });
                        },
                    );
                    if geri_al {
                        app.son_izlenenleri_geri_al();
                    }
                    ui.add_space(12.0);
                }
            }
            // --- Önerilen kanallar (başlığa tıklayınca açılır/kapanır; tercih hatırlanır)
            if !onerilen.is_empty() || app.ayarlar.onerilen_gizli {
                let acik = !app.ayarlar.onerilen_gizli;
                if dar {
                    // Dar görünümde başlık yok; çizgi yalnızca üstte kanal varsa
                    if !yerel.is_empty() || (app.kick_listesi_var() && !favoriler.is_empty()) {
                        ayrac(ui);
                    }
                } else {
                    let eylem = if acik { app.m(M::Gizle) } else { app.m(M::Goster) };
                    if katlanir_baslik(ui, app.m(M::Onerilen), eylem, acik) {
                        app.onerilen_ac_kapat();
                    }
                }
                if acik || dar {
                    for s in onerilen.iter() {
                        let c = satir(app, ui, s, dar);
                        if c.clicked() {
                            ac = Some(s.kanal.clone());
                        }
                        c.context_menu(|ui| favori_menusu(app, ui, &s.kanal));
                    }
                }
            }
        });
    });
    if let Some(k) = ac {
        app.yayini_ac(k);
    }
}

/// Yerel favoriler bölümü: başlık + sağda yenile düğmesi (elle yenileme; tek toplu istek, yüklenirken döner),
/// "giriş gerekmez" notu, ilk yükleme/hata/boş durumları ve satırlar. `misafir`: girişsiz (bölüm "Takip Edilen
/// Kanallar" başlığıyla gösterilir; boşsa giriş bağlantısı da çıkar). Tıklanan kanalı döndürür.
fn yerel_bolumu(app: &mut Uygulama, ui: &mut egui::Ui, satirlar: &[Satir], toplam: usize, baslik: &str, dar: bool, misafir: bool) -> Option<SeciliKanal> {
    let mut ac = None;
    if !dar {
        bolum_basligi(ui, baslik, |ui| {
            if toplam > 0 && ikon::yenile_dugmesi(ui, 28.0, app.yerel_yukleniyor, app.m(M::Yenile)).clicked() {
                app.yerel_yenile();
            }
        });
        if toplam > 0 {
            // Giriş yapmadan çalıştığı anlaşılsın
            ui.horizontal_top(|ui| {
                ui.spacing_mut().interact_size.y = 0.0;
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.add_space(BASLIK_PAYI);
                tema::uzun(ui, tema::s(app.m(M::YerelFavoriNot), 11.5));
            });
            ui.add_space(6.0);
        }
        // İlk yüklemede gösterge; sonraki yenilemelerde liste boşaltılmaz, son bilinen veri görünür kalır
        if app.yerel_yukleniyor && !app.yerel_durum_alindi {
            ui.horizontal(|ui| {
                ui.add(tema::Cark::new());
                ui.label(tema::s(app.m(M::TakipYukleniyor), 12.0));
            });
        }
        if let Some(h) = app.yerel_hatasi.clone() {
            // Hata: favoriler ve son bilinen durumlar korunur, yalnızca uyarı
            tema::uzun(ui, egui::RichText::new(h).size(11.5).color(tema::UYARI()));
        }
        if toplam == 0 {
            bilgi_kutusu(ui, |ui| {
                tema::uzun(ui, tema::y(app.m(M::FavoriBos), 13.0));
                ui.add_space(4.0);
                tema::uzun(ui, tema::s(app.m(M::FavoriBosBilgi), 12.0));
                if misafir {
                    ui.add_space(8.0);
                    tema::uzun(ui, tema::s(app.m(M::TakipGirisBilgi), 12.0));
                    if !app.giris_bekleniyor {
                        ui.add_space(10.0);
                        if tema::ikincil(ui, app.m(M::GirisYapKisa)).clicked() {
                            app.giris_yap();
                        }
                    }
                }
            });
        }
    }
    for s in satirlar {
        let c = satir(app, ui, s, dar);
        if c.clicked() {
            ac = Some(s.kanal.clone());
        }
        c.context_menu(|ui| favori_menusu(app, ui, &s.kanal));
    }
    if !dar && toplam > TAKIP_ILK {
        let metin = if app.yerel_hepsi { app.m(M::DahaAz) } else { app.m(M::DahaFazla) };
        if tema::yazi_dugmesi(ui, metin, 13.0, SOLUK()).clicked() {
            app.yerel_hepsi = !app.yerel_hepsi;
        }
    }
    ac
}

/// Sağ tık menüsüne "Favorilere ekle / Favorilerden çıkar" (girişsiz yerel favoriler)
fn favori_menusu(app: &mut Uygulama, ui: &mut egui::Ui, k: &SeciliKanal) {
    let m = if app.yerel_favori_mi(k.yayinci_id, &k.slug) { M::FavoridenCikar } else { M::FavoriyeEkle };
    if ui.button(app.m(m)).clicked() {
        app.yerel_favori_degistir(k);
        ui.close();
    }
}

/// Bölüm başlığı: solda ad (uzunsa "…" ile kısalır), sağda isteğe bağlı küçük düğme
fn bolum_basligi(ui: &mut egui::Ui, baslik: &str, sag: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(4.0);
    ui.allocate_ui_with_layout(egui::vec2(ui.available_width(), 30.0), egui::Layout::right_to_left(egui::Align::Center), |ui| {
        ui.set_min_height(30.0);
        sag(ui);
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.add_space(BASLIK_PAYI);
            ui.add(egui::Label::new(tema::k(baslik, 14.5)).truncate());
        });
    });
}

/// Açılıp kapanan bölümün başlığı: satırın tamamı tıklanır, sağda ok. Tıklandıysa true.
fn katlanir_baslik(ui: &mut egui::Ui, baslik: &str, eylem: &str, acik: bool) -> bool {
    ui.add_space(4.0);
    let (r, c) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 30.0), egui::Sense::click());
    c.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, acik, baslik));
    let t = ui.ctx().animate_bool(c.id.with("ust"), c.hovered());
    let mut is = egui::text::LayoutJob::simple_singleline(baslik.to_string(), egui::FontId::new(14.5, tema::kalin()), tema::METIN());
    is.wrap = egui::text::TextWrapping::truncate_at_width(r.width() - BASLIK_PAYI - 34.0);
    let gal = ui.fonts_mut(|f| f.layout_job(is));
    let p = ui.painter();
    p.rect_filled(r, tema::KOSE_KUCUK, tema::KONTROL().gamma_multiply(t));
    tema::odak_halkasi(p, r, tema::KOSE_KUCUK, &c);
    p.galley(egui::pos2(r.left() + BASLIK_PAYI, r.center().y - gal.size().y / 2.0), gal, tema::METIN());
    let ok = egui::Rect::from_center_size(egui::pos2(r.right() - 15.0, r.center().y), egui::vec2(16.0, 16.0));
    ikon::ciz(p, ok, if acik { Ikon::AsagiOk } else { Ikon::SagOk }, SOLUK().lerp_to_gamma(tema::METIN(), t));
    if c.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    c.on_hover_text(eylem).clicked()
}

/// Bölüm başlıklarının ve açıklamaların soldan payı: satırlardaki profil resimleriyle aynı hizada
const BASLIK_PAYI: f32 = 8.0;

/// Takip listesinde en başta gösterilen kanal sayısı ("Daha Fazla Göster" ile tümü)
const TAKIP_ILK: usize = 5;

/// Boş bölümün açıklama kutusu
fn bilgi_kutusu(ui: &mut egui::Ui, icerik: impl FnOnce(&mut egui::Ui)) {
    ui.add_space(4.0);
    egui::Frame::new()
        .fill(tema::YUZEY())
        .stroke(egui::Stroke::new(1.0, tema::CIZGI()))
        .corner_radius(tema::KOSE_KART)
        .inner_margin(egui::Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            icerik(ui);
        });
}

/// Dar görünümde bölümler arası çizgi (başlıkların yerine)
fn ayrac(ui: &mut egui::Ui) {
    ui.add_space(8.0);
    ui.separator();
}

fn satir(app: &mut Uygulama, ui: &mut egui::Ui, s: &Satir, dar: bool) -> egui::Response {
    let yukseklik = 48.0;
    let (rect, cevap) = ui.allocate_exact_size(egui::vec2(ui.available_width(), yukseklik), egui::Sense::click());
    if !ui.is_rect_visible(rect) {
        return cevap;
    }
    let secili = app.secili.as_ref().is_some_and(|k| k.slug == s.kanal.slug);
    cevap.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, secili, &s.kanal.slug));
    let t = ui.ctx().animate_bool(cevap.id.with("ust"), cevap.hovered());
    let p = ui.painter();
    if cevap.is_pointer_button_down_on() {
        p.rect_filled(rect, tema::KOSE, tema::KONTROL_BASILI());
    } else if secili {
        p.rect_filled(rect, tema::KOSE, tema::KONTROL().lerp_to_gamma(tema::KONTROL_UST(), t));
    } else if t > 0.0 {
        p.rect_filled(rect, tema::KOSE, tema::KONTROL().gamma_multiply(t));
    }
    if secili {
        // İzlenen kanal: sol kenarda ince yeşil çizgi
        let iz = egui::Rect::from_center_size(egui::pos2(rect.left() + 1.5, rect.center().y), egui::vec2(3.0, 20.0));
        p.rect_filled(iz, 1.5, tema::VURGU());
    }
    tema::odak_halkasi(p, rect, tema::KOSE, &cevap);
    if cevap.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    let doku = s.kanal.avatar.clone().and_then(|u| app.resim(&u, ResimTuru::Avatar));
    let merkez = if dar { rect.center() } else { egui::pos2(rect.left() + 26.0, rect.center().y) };
    let soluk = !s.canli;
    tema::avatar_ciz(ui, merkez, 16.0, doku.as_ref(), &s.kanal.slug);
    if soluk {
        // Çevrimdışı: resim zemin rengine doğru solar (açık temada kararmaz)
        ui.painter().circle_filled(merkez, 16.5, ARKA_PLAN().gamma_multiply(0.5));
    }
    if dar {
        if s.canli {
            let n = merkez + egui::vec2(12.0, 12.0);
            ui.painter().circle_filled(n, 5.5, ARKA_PLAN());
            ui.painter().circle_filled(n, 4.0, tema::VURGU());
        }
        return cevap.on_hover_text(&s.kanal.slug);
    }
    let p = ui.painter();
    let x = rect.left() + 52.0;
    let sag = rect.right() - 10.0;
    // Sağda izleyici
    let mut metin_sag = sag;
    if s.canli {
        let gal = p.layout_no_wrap(tema::kisa_sayi(s.kanal.izleyici), egui::FontId::proportional(12.5), tema::METIN());
        let w = gal.size().x;
        p.galley(egui::pos2(sag - w, rect.top() + 8.0), gal, tema::METIN());
        p.circle_filled(egui::pos2(sag - w - 8.0, rect.top() + 15.5), 3.5, tema::VURGU());
        metin_sag = sag - w - 16.0;
    } else {
        let gal = p.layout_no_wrap(app.m(M::CevrimdisiKucuk).to_string(), egui::FontId::proportional(11.5), SOLUK());
        let w = gal.size().x;
        p.galley(egui::pos2(sag - w, rect.center().y - gal.size().y / 2.0), gal, SOLUK());
        metin_sag = metin_sag.min(sag - w - 8.0);
    }
    // Uzun adlar sağdaki izleyici sayısına değmeden "…" ile kısaltılır
    let kisalt = |metin: String, font: egui::FontId, renk: egui::Color32, genislik: f32| {
        let mut is = egui::text::LayoutJob::simple_singleline(metin, font, renk);
        is.wrap = egui::text::TextWrapping::truncate_at_width(genislik.max(10.0));
        p.layout_job(is)
    };
    let ad = kisalt(
        if s.kanal.ad.is_empty() { s.kanal.slug.clone() } else { s.kanal.ad.clone() },
        egui::FontId::new(13.5, tema::yari()),
        if soluk { SOLUK() } else { tema::METIN() },
        metin_sag - x - 4.0,
    );
    // Çevrimdışı kanalda ikinci satır yok: ad ortalanır
    let ad_y = if s.canli && !s.kanal.kategori.is_empty() { rect.top() + 7.0 } else { rect.center().y - ad.size().y / 2.0 };
    p.galley(egui::pos2(x, ad_y), ad, tema::METIN());
    if s.canli && !s.kanal.kategori.is_empty() {
        let kat = kisalt(s.kanal.kategori.clone(), egui::FontId::proportional(12.0), SOLUK(), sag - x);
        p.galley(egui::pos2(x, rect.top() + 26.0), kat, SOLUK());
    }
    // Sabitlenmiş: avatarın sağ altında küçük yıldız
    if s.sabit {
        let r = egui::Rect::from_center_size(merkez + egui::vec2(12.0, 12.0), egui::vec2(12.0, 12.0));
        p.circle_filled(r.center(), 7.0, ARKA_PLAN());
        ikon::ciz(p, r, Ikon::YildizDolu, tema::UYARI());
    }
    cevap
}
