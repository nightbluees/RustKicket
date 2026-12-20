//! Sinematik ışıklandırma: oynayan görüntünün renklerinden, videonun arkasına yayılan yumuşak ışık.
//!
//! Hesap GStreamer iş parçacığında, arayüz için zaten hazırlanmış kare üzerinde yapılır: kare 32×18 hücreye seyrek
//! örneklenir, zamanla yumuşatılır, kenarlardan dışa doğru söndürülüp bulanıklaştırılır. Arayüz yalnızca küçük
//! (60×46 piksel, ~11 KB) dokuyu yükler; büyütmeyi ekran kartı yapar. Ek kare istenmez: ışık video karesiyle çizilir.

use eframe::egui::{Color32, ColorImage, Rect};
use std::time::{Duration, Instant};

/// Görüntünün örneklendiği hücreler (16:9)
const SUTUN: usize = 32;
const SATIR: usize = 18;
/// Işığın görüntünün dışına taştığı hücre sayısı (her yönde)
const PAY: usize = 14;
const EN: usize = SUTUN + 2 * PAY;
const BOY: usize = SATIR + 2 * PAY;
/// Bir hücrede her eksende okunan nokta sayısı
const NOKTA: usize = 4;
/// Işık en çok bu sıklıkta yenilenir (renkler zaten yavaş akar; 60 kare/sn gerekmez)
const ARALIK: Duration = Duration::from_millis(33);
/// Renk geçişinin zaman sabiti (sn): sahne değişince ışık yanıp sönmez, akar
const YUMUSAMA_SN: f32 = 0.45;
/// Işığın videonun hemen kenarındaki gücü. Altındaki yazılar okunur kalacak kadar düşük.
const GUC: f32 = 0.42;

type Renk = [f32; 3];

/// Bir oynatıcının ışık durumu
#[derive(Default)]
pub struct Isik {
    renkler: Option<Vec<Renk>>,
    son: Option<Instant>,
}

impl Isik {
    /// Yeni kareden ışık dokusunu üret. Sırası gelmediyse ya da kare boşsa None.
    pub fn guncelle(&mut self, kare: &ColorImage) -> Option<ColorImage> {
        let simdi = Instant::now();
        let gecen = self.son.map(|s| simdi - s);
        if gecen.is_some_and(|g| g < ARALIK) {
            return None;
        }
        let [w, h] = kare.resolution();
        let pikseller = kare.pixels();
        if w < SUTUN || h < SATIR || pikseller.len() < w * h {
            return None;
        }
        self.son = Some(simdi);
        let hedef = ornekle(w, h, |x, y| pikseller[y * w + x]);
        Some(self.ilerlet(hedef, gecen))
    }

    /// Kayıtlı renkleri hedefe yaklaştırıp dokuyu çiz (ilk karede doğrudan hedef)
    fn ilerlet(&mut self, hedef: Vec<Renk>, gecen: Option<Duration>) -> ColorImage {
        let renkler = match (self.renkler.take(), gecen) {
            (Some(mut r), Some(g)) => {
                let a = 1.0 - (-g.as_secs_f32() / YUMUSAMA_SN).exp();
                for (r, h) in r.iter_mut().zip(&hedef) {
                    for k in 0..3 {
                        r[k] += (h[k] - r[k]) * a;
                    }
                }
                r
            }
            _ => hedef,
        };
        let doku = doku_ciz(&renkler);
        self.renkler = Some(renkler);
        doku
    }
}

/// Görüntünün her hücresinin ortalama rengi (hücre başına `NOKTA`² piksel)
fn ornekle(w: usize, h: usize, piksel: impl Fn(usize, usize) -> Color32) -> Vec<Renk> {
    let konum = |i: usize, adet: usize, boyut: usize| ((2 * i + 1) * boyut / (2 * adet)).min(boyut - 1);
    let mut sonuc = Vec::with_capacity(SUTUN * SATIR);
    for sy in 0..SATIR {
        for sx in 0..SUTUN {
            let mut t = [0.0f32; 3];
            for ny in 0..NOKTA {
                let y = konum(sy * NOKTA + ny, SATIR * NOKTA, h);
                for nx in 0..NOKTA {
                    let p = piksel(konum(sx * NOKTA + nx, SUTUN * NOKTA, w), y);
                    t[0] += f32::from(p.r());
                    t[1] += f32::from(p.g());
                    t[2] += f32::from(p.b());
                }
            }
            sonuc.push(t.map(|v| v / (NOKTA * NOKTA) as f32));
        }
    }
    sonuc
}

/// Renkleri kenarlardan dışa uzat, bulanıklaştır ve dışa doğru söndür
fn doku_ciz(renkler: &[Renk]) -> ColorImage {
    let mut alan: Vec<Renk> = Vec::with_capacity(EN * BOY);
    for y in 0..BOY {
        let sy = y.saturating_sub(PAY).min(SATIR - 1);
        for x in 0..EN {
            alan.push(renkler[sy * SUTUN + x.saturating_sub(PAY).min(SUTUN - 1)]);
        }
    }
    // Art arda kutu bulanıklığı ≈ Gauss
    for _ in 0..3 {
        alan = bulanik(&alan, EN, BOY, 1, EN);
        alan = bulanik(&alan, BOY, EN, EN, 1);
    }
    let pikseller = alan
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let k = GUC * sonme(i % EN, i / EN);
            let [r, g, b] = r.map(|v| (v * k).round().clamp(0.0, 255.0) as u8);
            // Saydamlık rengin parlaklığı kadar: siyah sahne zemini karartmaz, açık temayı griye boyamaz
            Color32::from_rgba_premultiplied(r, g, b, r.max(g).max(b))
        })
        .collect();
    ColorImage::new([EN, BOY], pikseller)
}

/// Bir eksende kutu bulanıklığı. `n`: satır uzunluğu, `m`: satır sayısı, `adim`/`satir_adim`: dizideki uzaklıklar.
fn bulanik(a: &[Renk], n: usize, m: usize, adim: usize, satir_adim: usize) -> Vec<Renk> {
    const Y: usize = 2;
    let mut c = vec![[0.0f32; 3]; a.len()];
    for s in 0..m {
        for i in 0..n {
            let mut t = [0.0f32; 3];
            for d in 0..=2 * Y {
                let j = (i + d).saturating_sub(Y).min(n - 1);
                let r = a[s * satir_adim + j * adim];
                for k in 0..3 {
                    t[k] += r[k];
                }
            }
            c[s * satir_adim + i * adim] = t.map(|v| v / (2 * Y + 1) as f32);
        }
    }
    c
}

/// Görüntünün içinde 1; dışında uzaklıkla 0'a yumuşakça iner (dokunun en dış pikseli tam saydam)
fn sonme(x: usize, y: usize) -> f32 {
    let disari = |v: usize, boy: usize| {
        let m = v as f32 + 0.5 - PAY as f32;
        (-m).max(m - boy as f32).max(0.0)
    };
    let (dx, dy) = (disari(x, SUTUN), disari(y, SATIR));
    let t = (1.0 - (dx * dx + dy * dy).sqrt() / (PAY as f32 - 0.5)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Görüntü `goruntu` alanındayken ışık dokusunun kaplayacağı alan
pub fn isik_alani(goruntu: Rect) -> Rect {
    let pay = eframe::egui::vec2(goruntu.width() / SUTUN as f32, goruntu.height() / SATIR as f32) * PAY as f32;
    goruntu.expand2(pay)
}

#[cfg(test)]
mod testler {
    use super::*;
    use eframe::egui::{pos2, vec2};

    fn duz(renk: Color32) -> ColorImage {
        ColorImage::filled([320, 180], renk)
    }

    #[test]
    fn rengi_izler_ve_disa_dogru_soner() {
        let d = Isik::default().guncelle(&duz(Color32::from_rgb(200, 40, 0))).expect("ilk kare hemen çizilir");
        assert_eq!(d.resolution(), [EN, BOY]);
        let orta = d.pixels()[BOY / 2 * EN + EN / 2];
        assert!(orta.r() > 3 * orta.g() && orta.b() == 0, "{orta:?}");
        // Videonun kenarından dışa doğru hiç artmaz; dokunun kenarı tam saydam (büyütülünce çizgi görünmesin)
        let satir: Vec<u8> = (0..=PAY).map(|x| d.pixels()[BOY / 2 * EN + x].r()).collect();
        assert!(satir.windows(2).all(|c| c[0] <= c[1]), "{satir:?}");
        for x in 0..EN {
            assert_eq!(d.pixels()[x], Color32::TRANSPARENT);
            assert_eq!(d.pixels()[(BOY - 1) * EN + x], Color32::TRANSPARENT);
        }
        for y in 0..BOY {
            assert_eq!(d.pixels()[y * EN], Color32::TRANSPARENT);
            assert_eq!(d.pixels()[y * EN + EN - 1], Color32::TRANSPARENT);
        }
    }

    #[test]
    fn siyah_goruntu_isik_vermez() {
        let d = Isik::default().guncelle(&duz(Color32::BLACK)).unwrap();
        assert!(d.pixels().iter().all(|p| *p == Color32::TRANSPARENT));
    }

    #[test]
    fn sol_ve_sag_renkler_karismaz() {
        let pikseller = (0..320 * 180).map(|i| if i % 320 < 160 { Color32::from_rgb(220, 0, 0) } else { Color32::from_rgb(0, 0, 220) }).collect();
        let k = ColorImage::new([320, 180], pikseller);
        let d = Isik::default().guncelle(&k).unwrap();
        let (sol, sag) = (d.pixels()[BOY / 2 * EN + PAY - 2], d.pixels()[BOY / 2 * EN + EN - PAY + 1]);
        assert!(sol.r() > 0 && sol.b() == 0 && sag.b() > 0 && sag.r() == 0, "{sol:?} {sag:?}");
    }

    #[test]
    fn sahne_degisince_yumusak_gecer() {
        let mut i = Isik::default();
        let siyah = vec![[0.0; 3]; SUTUN * SATIR];
        let beyaz = vec![[255.0; 3]; SUTUN * SATIR];
        let orta = |d: &ColorImage| d.pixels()[BOY / 2 * EN + EN / 2].r();
        i.ilerlet(siyah, None);
        let bir = orta(&i.ilerlet(beyaz.clone(), Some(Duration::from_millis(33))));
        let mut son = bir;
        for _ in 0..90 {
            let yeni = orta(&i.ilerlet(beyaz.clone(), Some(Duration::from_millis(33))));
            assert!(yeni >= son);
            son = yeni;
        }
        let tam = (255.0 * GUC).round() as u8;
        assert!(bir < tam / 8, "ilk adımda sıçrama: {bir}");
        assert!(son >= tam - 1, "hedefe ulaşmadı: {son}/{tam}");
    }

    #[test]
    fn sik_kareler_ve_bozuk_kare_atlanir() {
        let mut i = Isik::default();
        assert!(i.guncelle(&duz(Color32::WHITE)).is_some());
        assert!(i.guncelle(&duz(Color32::WHITE)).is_none());
        assert!(Isik::default().guncelle(&ColorImage::filled([8, 8], Color32::WHITE)).is_none());
    }

    #[test]
    fn alan_goruntuyu_ortalar() {
        let g = Rect::from_min_size(pos2(100.0, 50.0), vec2(640.0, 360.0));
        let a = isik_alani(g);
        assert_eq!(a.center(), g.center());
        assert!((a.width() - 640.0 * EN as f32 / SUTUN as f32).abs() < 0.01 && (a.height() - 360.0 * BOY as f32 / SATIR as f32).abs() < 0.01);
    }
}
