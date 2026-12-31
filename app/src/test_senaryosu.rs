//! Yalnızca geliştirme derlemesinde: arayüzü gerçek fare/klavye olaylarıyla deneyen ve ekran görüntüsü alan senaryo.
//! Son kullanıcı sürümüne derlenmez. Yerel sahte sunucuyla (`RUSTKICKET_TEST_WEB` …) birlikte kullanılır.
//!
//! `RUSTKICKET_TEST_SENARYO="2:pencere 1280 760;5:fare 1200 300;6:tikla 1200 300;7:yaz selam;8:tus Enter;9:resim C:/a.png;10:bitir"`
//! - Adımlar `;` ile ayrılır, baştaki sayı uygulama açıldıktan sonraki saniyedir; konumlar arayüz noktasıdır (piksel / yakınlaştırma).
//! - `cifttikla`, `kaydir <x> <y> <miktar>` (eksi: aşağı), `tema amoled|siyah|beyaz`, `dil <sıra>`, `ayarlar <sekme sırası>`, `kanal <ad>`, `pencere <g> <y> [x y]`.
//!
//! `RUSTKICKET_TEST_OTURUM=<kullanıcı adı>`: oturum açılmış gibi davranır (kayıtlı kimliklere dokunmaz). Yalnızca Kick adresi
//! bu bilgisayardaki sahte sunucuyu gösteriyorsa geçerlidir: gerçek Kick'e sahte anahtarla istek gitmez.

use crate::app::{SeciliKanal, Uygulama};
use crate::ui::tema::TemaTuru;
use eframe::egui::{self, Event, Key, PointerButton, ViewportCommand};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

pub fn oturum() -> Option<&'static str> {
    static AD: OnceLock<Option<String>> = OnceLock::new();
    AD.get_or_init(|| {
        let yerel = std::env::var("RUSTKICKET_TEST_WEB").is_ok_and(|w| w.starts_with("http://127.0.0.1:"));
        std::env::var("RUSTKICKET_TEST_OTURUM").ok().filter(|a| yerel && !a.is_empty())
    })
    .as_deref()
}

struct Senaryo {
    bas: Instant,
    adimlar: std::vec::IntoIter<(f64, String)>,
    siradaki: Option<(f64, String)>,
}

fn oku(ctx: &egui::Context) -> Option<Senaryo> {
    let metin = std::env::var("RUSTKICKET_TEST_SENARYO").ok()?;
    // Pencere arkada kalsa da adımlar zamanında işlensin
    let ctx = ctx.clone();
    let _ = std::thread::Builder::new().name("test-senaryo".into()).spawn(move || loop {
        std::thread::sleep(Duration::from_millis(50));
        ctx.request_repaint_of(egui::ViewportId::ROOT);
    });
    let adimlar: Vec<_> =
        metin.split(';').filter_map(|a| a.split_once(':')).filter_map(|(sn, e)| Some((sn.trim().parse().ok()?, e.trim().to_string()))).collect();
    let mut adimlar = adimlar.into_iter();
    Some(Senaryo { bas: Instant::now(), siradaki: adimlar.next(), adimlar })
}

/// Ana pencerenin karesinden önce: zamanı gelen adımı uygula (kare başına bir adım: basma ve sonucu ayrı karelerde görülür)
pub fn kare(app: &mut Uygulama, ctx: &egui::Context, girdi: &mut egui::RawInput) {
    static SENARYO: std::sync::Mutex<Option<Option<Senaryo>>> = std::sync::Mutex::new(None);
    let mut s = SENARYO.lock().unwrap_or_else(|e| e.into_inner());
    let Some(s) = s.get_or_insert_with(|| oku(ctx)) else { return };
    // Gerçek fare senaryoyu bozmasın
    girdi
        .events
        .retain(|e| !matches!(e, Event::PointerMoved(_) | Event::PointerButton { .. } | Event::PointerGone | Event::MouseMoved(_) | Event::MouseWheel { .. }));
    let Some((_, adim)) = s.siradaki.take_if(|(sn, _)| s.bas.elapsed().as_secs_f64() >= *sn) else { return };
    s.siradaki = s.adimlar.next();
    tracing::info!("test-senaryo: {adim}");
    let (ad, kalan) = adim.split_once(' ').unwrap_or((adim.as_str(), ""));
    let n: Vec<f32> = kalan.split(' ').filter_map(|x| x.parse().ok()).collect();
    let konum = egui::pos2(n.first().copied().unwrap_or(0.0), n.get(1).copied().unwrap_or(0.0));
    match ad {
        "fare" => girdi.events.push(Event::PointerMoved(konum)),
        "tikla" | "cifttikla" => {
            girdi.events.push(Event::PointerMoved(konum));
            for pressed in [true, false].repeat(if ad == "tikla" { 1 } else { 2 }) {
                girdi.events.push(Event::PointerButton { pos: konum, button: PointerButton::Primary, pressed, modifiers: Default::default() });
            }
        }
        "kaydir" => {
            girdi.events.push(Event::PointerMoved(konum));
            girdi.events.push(Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                source: egui::MouseWheelSource::Wheel,
                delta: egui::vec2(0.0, n.get(2).copied().unwrap_or(0.0)),
                phase: egui::TouchPhase::Move,
                modifiers: Default::default(),
            });
        }
        "yaz" => girdi.events.push(Event::Text(kalan.to_string())),
        "tus" => {
            // "Ctrl+Alt+Q" gibi değiştiricili de olur
            let (degistiriciler, tus) = kalan.rsplit_once('+').unwrap_or(("", kalan));
            let ctrl = degistiriciler.contains("Ctrl");
            let modifiers = egui::Modifiers { ctrl, command: ctrl, alt: degistiriciler.contains("Alt"), ..Default::default() };
            let Some(key) = Key::from_name(tus) else { return };
            for pressed in [true, false] {
                girdi.events.push(Event::Key { key, physical_key: None, pressed, repeat: false, modifiers });
            }
        }
        "tema" => {
            app.tema_sec(ctx, [TemaTuru::Amoled, TemaTuru::Siyah, TemaTuru::Beyaz][["amoled", "siyah", "beyaz"].iter().position(|t| *t == kalan).unwrap_or(0)])
        }
        "dil" => app.dil_sec(crate::localization::Dil::TUMU[n.first().map_or(0, |i| *i as usize).min(crate::localization::Dil::TUMU.len() - 1)]),
        "ayarlar" => {
            app.ayarlar_acik = true;
            app.ayar_sekmesi = crate::ui::settings::SEKMELER[n.first().map_or(0, |i| *i as usize).min(crate::ui::settings::SEKMELER.len() - 1)].0;
        }
        "kanal" => app.yayini_ac(SeciliKanal { slug: kalan.to_string(), ..Default::default() }),
        "pencere" => {
            ctx.send_viewport_cmd(ViewportCommand::Maximized(false));
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(konum.to_vec2()));
            if let [_, _, x, y] = n[..] {
                ctx.send_viewport_cmd(ViewportCommand::OuterPosition(egui::pos2(x, y)));
            }
        }
        "resim" => {
            let yol = kalan.to_string();
            ctx.request_screenshot(move |r| {
                let [g, y] = r.resolution();
                let bayt: Vec<u8> = r.pixels().iter().flat_map(|p| [p.r(), p.g(), p.b()]).collect();
                if let Err(e) = image::save_buffer(&yol, &bayt, g as u32, y as u32, image::ColorType::Rgb8) {
                    tracing::warn!("test-senaryo: {yol} yazılamadı: {e}");
                }
            });
        }
        "bitir" => ctx.send_viewport_cmd(ViewportCommand::Close),
        _ => tracing::warn!("test-senaryo: bilinmeyen adım {adim}"),
    }
}
