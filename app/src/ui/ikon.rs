//! Vektör ikonlar: yazı tipine bağımlı değil, her boyutta keskin.
//! Her fonksiyon verilen kare alanın içine çizer.

use eframe::egui::{self, pos2, vec2, Color32, Pos2, Rect, Shape, Stroke, Vec2};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ikon {
    Oynat,
    Duraklat,
    Ses,
    SesKapali,
    TamEkran,
    TamEkrandanCik,
    Ayar,
    Tiyatro,
    /// Mini oynatıcı: ekranın sağ altında küçük pencere
    Pip,
    /// Mini oynatıcıdan dön: küçük pencereden büyüğe ok
    PipDon,
    /// Dolu yıldız (sol panelde başa sabitlenmiş kanal; yerel favoride)
    YildizDolu,
    /// Boş yıldız (yerel favorilere ekle)
    Yildiz,
    /// Kalp (Kick'te takip et) / dolu kalp (takip ediliyor)
    Kalp,
    KalpDolu,
    Kapat,
    SolOk,
    Sohbet,
    /// Sinematik ışıklandırma: ışık yayan ekran
    Ortam,
    /// Onaylı rozet (dolu daire içinde tik)
    Onay,
    /// Bağlantı (dış sayfa)
    Baglanti,
    /// Yatay üç çizgi (yan paneli aç/kapat)
    Menu,
    /// Gönder (kâğıt uçak)
    Gonder,
    /// Aşağı ok (aç/kapa bölümü)
    AsagiOk,
    /// Dünya (dil / genel)
    Dunya,
    /// Palet (görünüm)
    Palet,
    /// Ekran (video)
    Ekran,
    /// Kişi (hesap)
    Kisi,
    /// Kulaklık (ses modu)
    Kulaklik,
    /// Kutu/disk (önbellek)
    Disk,
    /// Anahtar (oturum anahtarı, geliştirici uygulaması)
    Anahtar,
    /// Büyüteç artı (arayüz boyutu)
    Buyut,
    /// Asma kilit (güvenli giriş)
    Kilit,
    /// Bilgi (daire içinde i)
    Bilgi,
    /// Yenile: ok uçlu daire (güncellemeleri denetle)
    Yenile,
    /// Belge: köşesi kıvrık sayfa ve satırlar (sürüm notları)
    Belge,
    /// Kod: </> (kaynak kodu)
    Kod,
    /// Bayrak (sorun bildir)
    Bayrak,
    /// Kopyala: üst üste iki sayfa (panoya kopyala)
    Kopyala,
    /// Video: çerçeve içinde oynat üçgeni (Ayarlar → Video)
    Video,
    /// Paneli daralt: sağa bakan ok ve ucunda dikey çizgi (→|, sohbeti gizle)
    PaneliDaralt,
    /// Sırala: giderek kısalan çizgiler ve yanında aşağı ok
    Sirala,
    /// Filtrele: üzerinde topuz olan iki ayar çizgisi
    Filtre,
    /// Onay işareti (menüde seçili satır, onay kutusu)
    Tik,
    /// Sağ ok (kapalı bölüm)
    SagOk,
    /// Geçmiş: saat ve geriye dönen ok (izleme geçmişi)
    Gecmis,
    /// Yanıtla: sola dönen kıvrık ok (sohbet mesajını yanıtla)
    Yanitla,
    /// Bahset: @ işareti
    Bahset,
    /// Saat (yavaş mod)
    Saat,
    /// Klavye (kısayollar)
    Klavye,
}

fn p(r: Rect, x: f32, y: f32) -> Pos2 {
    pos2(r.left() + r.width() * x, r.top() + r.height() * y)
}

/// Tüm çizgili ikonlar için tek kalınlık kuralı: aynı boyuttaki ikonlar aynı ağırlıkta görünür
fn cizgi(r: Rect) -> f32 {
    (r.width() / 12.0).max(1.4)
}

pub fn ciz(painter: &egui::Painter, r: Rect, ikon: Ikon, renk: Color32) {
    let w = cizgi(r);
    let st = Stroke::new(w, renk);
    match ikon {
        Ikon::Oynat => {
            painter.add(Shape::convex_polygon(vec![p(r, 0.28, 0.18), p(r, 0.82, 0.5), p(r, 0.28, 0.82)], renk, Stroke::NONE));
        }
        Ikon::Duraklat => {
            painter.rect_filled(Rect::from_min_max(p(r, 0.24, 0.18), p(r, 0.42, 0.82)), 1.5, renk);
            painter.rect_filled(Rect::from_min_max(p(r, 0.58, 0.18), p(r, 0.76, 0.82)), 1.5, renk);
        }
        Ikon::Ses | Ikon::SesKapali => {
            painter.add(Shape::convex_polygon(
                vec![p(r, 0.12, 0.38), p(r, 0.3, 0.38), p(r, 0.52, 0.18), p(r, 0.52, 0.82), p(r, 0.3, 0.62), p(r, 0.12, 0.62)],
                renk,
                Stroke::NONE,
            ));
            if ikon == Ikon::Ses {
                let m = p(r, 0.52, 0.5);
                for (yc, a) in [(0.2f32, 0.9f32), (0.34, 0.95)] {
                    let pts: Vec<Pos2> = (0..=10)
                        .map(|i| {
                            let t = -a + 2.0 * a * i as f32 / 10.0;
                            m + vec2(t.cos(), t.sin()) * r.width() * yc
                        })
                        .collect();
                    yuvarlak_cizgi(painter, pts, st);
                }
            } else {
                yuvarlak_cizgi(painter, vec![p(r, 0.66, 0.36), p(r, 0.9, 0.64)], st);
                yuvarlak_cizgi(painter, vec![p(r, 0.9, 0.36), p(r, 0.66, 0.64)], st);
            }
        }
        Ikon::TamEkran | Ikon::TamEkrandanCik => {
            let (a, b) = if ikon == Ikon::TamEkran { (0.14, 0.36) } else { (0.36, 0.14) };
            // dört köşe
            for (cx, cy, sx, sy) in [(0.14, 0.14, 1.0, 1.0), (0.86, 0.14, -1.0, 1.0), (0.14, 0.86, 1.0, -1.0), (0.86, 0.86, -1.0, -1.0)] {
                let k = if ikon == Ikon::TamEkran { p(r, cx, cy) } else { p(r, cx + sx * 0.22, cy + sy * 0.22) };
                let d = r.width() * 0.22;
                let _ = (a, b);
                if ikon == Ikon::TamEkran {
                    yuvarlak_cizgi(painter, vec![k + vec2(0.0, sy * d), k, k + vec2(sx * d, 0.0)], st);
                } else {
                    yuvarlak_cizgi(painter, vec![k + vec2(-sx * d, 0.0), k, k + vec2(0.0, -sy * d)], st);
                }
            }
        }
        Ikon::Ayar => {
            let m = r.center();
            let ro = r.width() * 0.36;
            let ri = r.width() * 0.26;
            let mut pts = Vec::new();
            for i in 0..32 {
                let t = i as f32 / 32.0 * std::f32::consts::TAU;
                let dis = if (i / 2) % 2 == 0 { ro } else { ri };
                pts.push(m + vec2(t.cos(), t.sin()) * dis);
            }
            painter.add(Shape::closed_line(pts, st));
            painter.circle_stroke(m, r.width() * 0.11, st);
        }
        Ikon::Tiyatro => {
            painter.rect_stroke(Rect::from_min_max(p(r, 0.08, 0.26), p(r, 0.92, 0.74)), 2.0, st, egui::StrokeKind::Middle);
            yuvarlak_cizgi(painter, vec![p(r, 0.66, 0.26), p(r, 0.66, 0.74)], st);
        }
        Ikon::Pip => {
            painter.rect_stroke(Rect::from_min_max(p(r, 0.08, 0.18), p(r, 0.92, 0.82)), 2.0, st, egui::StrokeKind::Middle);
            painter.rect_filled(Rect::from_min_max(p(r, 0.5, 0.48), p(r, 0.8, 0.7)), 1.0, renk);
        }
        Ikon::PipDon => {
            painter.rect_stroke(Rect::from_min_max(p(r, 0.08, 0.18), p(r, 0.92, 0.82)), 2.0, st, egui::StrokeKind::Middle);
            yuvarlak_cizgi(painter, vec![p(r, 0.7, 0.66), p(r, 0.32, 0.36)], st);
            yuvarlak_cizgi(painter, vec![p(r, 0.54, 0.36), p(r, 0.32, 0.36), p(r, 0.32, 0.56)], st);
        }
        Ikon::YildizDolu | Ikon::Yildiz => {
            let m = r.center() + vec2(0.0, r.height() * 0.04);
            let pts: Vec<Pos2> = (0..10)
                .map(|i| {
                    let t = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
                    let dis = if i % 2 == 0 { r.width() * 0.44 } else { r.width() * 0.19 };
                    m + vec2(t.cos(), t.sin()) * dis
                })
                .collect();
            if ikon == Ikon::Yildiz {
                painter.add(Shape::closed_line(pts, st));
                return;
            }
            // Yıldız dışbükey olmadığı için merkezden üçgenlerle doldur
            let mut mesh = egui::Mesh::default();
            mesh.colored_vertex(m, renk);
            for q in &pts {
                mesh.colored_vertex(*q, renk);
            }
            for i in 0..10u32 {
                mesh.add_triangle(0, 1 + i, 1 + (i + 1) % 10);
            }
            painter.add(Shape::mesh(mesh));
        }
        Ikon::Kalp | Ikon::KalpDolu => {
            // Klasik kalp eğrisi: x = 16 sin³t, y = 13 cos t − 5 cos 2t − 2 cos 3t − cos 4t (y ∈ [−17, 12])
            let s = r.width() * 0.42 / 16.0;
            let m = r.center();
            let pts: Vec<Pos2> = (0..48)
                .map(|i| {
                    let t = i as f32 / 48.0 * std::f32::consts::TAU;
                    let x = 16.0 * t.sin().powi(3);
                    let y = 13.0 * t.cos() - 5.0 * (2.0 * t).cos() - 2.0 * (3.0 * t).cos() - (4.0 * t).cos();
                    pos2(m.x + x * s, m.y - (y + 2.5) * s)
                })
                .collect();
            if ikon == Ikon::KalpDolu {
                // Kalp dışbükey değil: içteki bir noktadan üçgenlerle doldur
                let mut mesh = egui::Mesh::default();
                mesh.colored_vertex(pos2(m.x, m.y + s), renk);
                for q in &pts {
                    mesh.colored_vertex(*q, renk);
                }
                let n = pts.len() as u32;
                for i in 0..n {
                    mesh.add_triangle(0, 1 + i, 1 + (i + 1) % n);
                }
                painter.add(Shape::mesh(mesh));
            } else {
                // Üstteki çentik ve alttaki sivri uç iki yarının birleştiği yer: tek kapalı çizgide buralarda sivri
                // çıkıntılar oluşuyordu
                yuvarlak_cizgi(painter, pts[..=24].to_vec(), st);
                yuvarlak_cizgi(painter, pts[24..].iter().chain(&pts[..1]).copied().collect(), st);
            }
        }
        Ikon::Kapat => {
            yuvarlak_cizgi(painter, vec![p(r, 0.24, 0.24), p(r, 0.76, 0.76)], st);
            yuvarlak_cizgi(painter, vec![p(r, 0.76, 0.24), p(r, 0.24, 0.76)], st);
        }
        Ikon::SolOk => {
            yuvarlak_cizgi(painter, vec![p(r, 0.62, 0.22), p(r, 0.38, 0.5), p(r, 0.62, 0.78)], st);
        }
        Ikon::Sohbet => {
            painter.rect_stroke(Rect::from_min_max(p(r, 0.12, 0.18), p(r, 0.88, 0.7)), 3.0, st, egui::StrokeKind::Middle);
            yuvarlak_cizgi(painter, vec![p(r, 0.3, 0.7), p(r, 0.26, 0.86), p(r, 0.46, 0.7)], st);
        }
        Ikon::Onay => {
            painter.circle_filled(r.center(), r.width() * 0.46, renk);
            let koyu = Stroke::new(w * 1.1, Color32::BLACK);
            yuvarlak_cizgi(painter, vec![p(r, 0.29, 0.52), p(r, 0.44, 0.67), p(r, 0.72, 0.36)], koyu);
        }
        Ikon::Baglanti => {
            painter.rect_stroke(Rect::from_min_max(p(r, 0.16, 0.3), p(r, 0.7, 0.84)), 2.0, st, egui::StrokeKind::Middle);
            yuvarlak_cizgi(painter, vec![p(r, 0.46, 0.54), p(r, 0.84, 0.16)], st);
            yuvarlak_cizgi(painter, vec![p(r, 0.56, 0.16), p(r, 0.84, 0.16), p(r, 0.84, 0.44)], st);
        }
        Ikon::Menu => {
            let st = Stroke::new((r.width() / 10.0).max(1.6), renk);
            for y in [0.27, 0.5, 0.73] {
                yuvarlak_cizgi(painter, vec![p(r, 0.16, y), p(r, 0.84, y)], st);
            }
        }
        Ikon::Gonder => {
            // Sağa bakan kâğıt uçak: dolu üçgen, ortasında çentik
            painter.add(Shape::convex_polygon(vec![p(r, 0.12, 0.14), p(r, 0.9, 0.5), p(r, 0.4, 0.5)], renk, Stroke::NONE));
            painter.add(Shape::convex_polygon(vec![p(r, 0.4, 0.5), p(r, 0.9, 0.5), p(r, 0.12, 0.86)], renk, Stroke::NONE));
        }
        Ikon::AsagiOk => {
            yuvarlak_cizgi(painter, vec![p(r, 0.26, 0.38), p(r, 0.5, 0.62), p(r, 0.74, 0.38)], st);
        }
        Ikon::Dunya => {
            let m = r.center();
            let yr = r.width() * 0.4;
            painter.circle_stroke(m, yr, st);
            yuvarlak_cizgi(painter, vec![m - vec2(yr, 0.0), m + vec2(yr, 0.0)], st);
            // Boylam: iki yay
            for yon in [-1.0f32, 1.0] {
                let pts: Vec<Pos2> = (0..=12)
                    .map(|i| {
                        let t = -std::f32::consts::FRAC_PI_2 + std::f32::consts::PI * i as f32 / 12.0;
                        m + vec2(yon * t.cos() * yr * 0.45, t.sin() * yr)
                    })
                    .collect();
                yuvarlak_cizgi(painter, pts, st);
            }
        }
        Ikon::Palet => {
            painter.circle_stroke(r.center(), r.width() * 0.38, st);
            for (x, y) in [(0.36, 0.38), (0.55, 0.3), (0.68, 0.48)] {
                painter.circle_filled(p(r, x, y), r.width() * 0.065, renk);
            }
            painter.circle_filled(p(r, 0.42, 0.66), r.width() * 0.1, renk);
        }
        Ikon::Ekran => {
            painter.rect_stroke(Rect::from_min_max(p(r, 0.12, 0.2), p(r, 0.88, 0.7)), 2.0, st, egui::StrokeKind::Middle);
            yuvarlak_cizgi(painter, vec![p(r, 0.5, 0.7), p(r, 0.5, 0.82)], st);
            yuvarlak_cizgi(painter, vec![p(r, 0.32, 0.84), p(r, 0.68, 0.84)], st);
            painter.add(Shape::convex_polygon(vec![p(r, 0.43, 0.34), p(r, 0.62, 0.45), p(r, 0.43, 0.56)], renk, Stroke::NONE));
        }
        Ikon::Kisi => {
            painter.circle_stroke(p(r, 0.5, 0.34), r.width() * 0.16, st);
            let pts: Vec<Pos2> = (0..=12)
                .map(|i| {
                    let t = std::f32::consts::PI + std::f32::consts::PI * i as f32 / 12.0;
                    p(r, 0.5, 0.88) + vec2(t.cos() * r.width() * 0.3, t.sin() * r.width() * 0.3)
                })
                .collect();
            yuvarlak_cizgi(painter, pts, st);
        }
        Ikon::Kulaklik => {
            let m = p(r, 0.5, 0.55);
            let yr = r.width() * 0.34;
            let pts: Vec<Pos2> = (0..=14)
                .map(|i| {
                    let t = std::f32::consts::PI + std::f32::consts::PI * i as f32 / 14.0;
                    m + vec2(t.cos() * yr, t.sin() * yr)
                })
                .collect();
            yuvarlak_cizgi(painter, pts, st);
            painter.rect_filled(Rect::from_min_max(p(r, 0.12, 0.52), p(r, 0.28, 0.82)), 2.0, renk);
            painter.rect_filled(Rect::from_min_max(p(r, 0.72, 0.52), p(r, 0.88, 0.82)), 2.0, renk);
        }
        Ikon::Disk => {
            painter.rect_stroke(Rect::from_min_max(p(r, 0.16, 0.22), p(r, 0.84, 0.8)), 3.0, st, egui::StrokeKind::Middle);
            yuvarlak_cizgi(painter, vec![p(r, 0.16, 0.5), p(r, 0.84, 0.5)], st);
            painter.circle_filled(p(r, 0.7, 0.66), r.width() * 0.05, renk);
            painter.circle_filled(p(r, 0.7, 0.36), r.width() * 0.05, renk);
        }
        Ikon::Anahtar => {
            painter.circle_stroke(p(r, 0.32, 0.5), r.width() * 0.16, st);
            yuvarlak_cizgi(painter, vec![p(r, 0.48, 0.5), p(r, 0.88, 0.5)], st);
            yuvarlak_cizgi(painter, vec![p(r, 0.76, 0.5), p(r, 0.76, 0.66)], st);
            yuvarlak_cizgi(painter, vec![p(r, 0.86, 0.5), p(r, 0.86, 0.62)], st);
        }
        Ikon::Buyut => {
            painter.circle_stroke(p(r, 0.42, 0.42), r.width() * 0.26, st);
            yuvarlak_cizgi(painter, vec![p(r, 0.61, 0.61), p(r, 0.86, 0.86)], st);
            yuvarlak_cizgi(painter, vec![p(r, 0.42, 0.3), p(r, 0.42, 0.54)], st);
            yuvarlak_cizgi(painter, vec![p(r, 0.3, 0.42), p(r, 0.54, 0.42)], st);
        }
        Ikon::Bilgi => {
            painter.circle_stroke(r.center(), r.width() * 0.4, st);
            painter.circle_filled(p(r, 0.5, 0.32), r.width() * 0.055, renk);
            yuvarlak_cizgi(painter, vec![p(r, 0.5, 0.45), p(r, 0.5, 0.7)], st);
        }
        Ikon::Kilit => {
            painter.rect_filled(Rect::from_min_max(p(r, 0.2, 0.46), p(r, 0.8, 0.88)), r.width() * 0.08, renk);
            let pts: Vec<Pos2> = (0..=16)
                .map(|i| {
                    let a = std::f32::consts::PI * (1.0 + i as f32 / 16.0);
                    pos2(r.center().x + a.cos() * r.width() * 0.2, r.top() + r.height() * 0.4 + a.sin() * r.height() * 0.24)
                })
                .collect();
            let mut yay = vec![p(r, 0.3, 0.48)];
            yay.extend(pts);
            yay.push(p(r, 0.7, 0.48));
            yuvarlak_cizgi(painter, yay, st);
        }
        Ikon::Ortam => {
            // Ortada dolu ekran, çevresinde dışa yayılan ışınlar
            painter.rect_filled(Rect::from_min_max(p(r, 0.26, 0.34), p(r, 0.74, 0.66)), r.width() * 0.07, renk);
            for (a, b) in [
                ((0.5, 0.2), (0.5, 0.08)),
                ((0.5, 0.8), (0.5, 0.92)),
                ((0.14, 0.5), (0.03, 0.5)),
                ((0.86, 0.5), (0.97, 0.5)),
                ((0.2, 0.25), (0.12, 0.17)),
                ((0.8, 0.25), (0.88, 0.17)),
                ((0.2, 0.75), (0.12, 0.83)),
                ((0.8, 0.75), (0.88, 0.83)),
            ] {
                yuvarlak_cizgi(painter, vec![p(r, a.0, a.1), p(r, b.0, b.1)], st);
            }
        }
        Ikon::Yenile => {
            // Saat yönünde ~290°'lik yay (üstte boşluk); yayın sonunda, gidiş yönünü gösteren ok ucu
            let m = r.center();
            let yr = r.width() * 0.33;
            let (bas, son) = (-1.2f32, 3.9f32);
            let nokta = |a: f32| m + vec2(a.cos(), a.sin()) * yr;
            let pts: Vec<Pos2> = (0..=24).map(|i| nokta(bas + (son - bas) * i as f32 / 24.0)).collect();
            yuvarlak_cizgi(painter, pts, st);
            let uc = nokta(son);
            let yon = vec2(-son.sin(), son.cos()); // açı artarken (saat yönü) teğet
            let dis = vec2(son.cos(), son.sin());
            let d = r.width() * 0.2;
            yuvarlak_cizgi(painter, vec![uc - yon * d + dis * d * 0.7, uc, uc - yon * d - dis * d * 0.7], st);
        }
        Ikon::Belge => {
            let (s, u, sg, a) = (0.22, 0.12, 0.78, 0.88);
            let kivrim = 0.22;
            painter.add(Shape::closed_line(vec![p(r, s, u), p(r, sg - kivrim, u), p(r, sg, u + kivrim), p(r, sg, a), p(r, s, a)], st));
            yuvarlak_cizgi(painter, vec![p(r, sg - kivrim, u), p(r, sg - kivrim, u + kivrim), p(r, sg, u + kivrim)], st);
            for y in [0.52, 0.7] {
                yuvarlak_cizgi(painter, vec![p(r, 0.34, y), p(r, 0.66, y)], st);
            }
        }
        Ikon::Klavye => {
            painter.rect_stroke(Rect::from_min_max(p(r, 0.06, 0.22), p(r, 0.94, 0.78)), 2.5, st, egui::StrokeKind::Middle);
            for (y, xler) in [(0.4, &[0.24, 0.41, 0.59, 0.76][..]), (0.6, &[0.24, 0.76][..])] {
                for x in xler {
                    painter.circle_filled(p(r, *x, y), w * 0.62, renk);
                }
            }
            yuvarlak_cizgi(painter, vec![p(r, 0.4, 0.6), p(r, 0.6, 0.6)], st);
        }
        Ikon::Kod => {
            yuvarlak_cizgi(painter, vec![p(r, 0.32, 0.28), p(r, 0.1, 0.5), p(r, 0.32, 0.72)], st);
            yuvarlak_cizgi(painter, vec![p(r, 0.68, 0.28), p(r, 0.9, 0.5), p(r, 0.68, 0.72)], st);
            yuvarlak_cizgi(painter, vec![p(r, 0.57, 0.2), p(r, 0.43, 0.8)], st);
        }
        Ikon::Bayrak => {
            yuvarlak_cizgi(painter, vec![p(r, 0.24, 0.1), p(r, 0.24, 0.9)], st);
            painter.add(Shape::closed_line(vec![p(r, 0.24, 0.14), p(r, 0.8, 0.14), p(r, 0.66, 0.34), p(r, 0.8, 0.54), p(r, 0.24, 0.54)], st));
        }
        Ikon::Kopyala => {
            painter.rect_stroke(Rect::from_min_max(p(r, 0.34, 0.34), p(r, 0.86, 0.86)), 2.0, st, egui::StrokeKind::Middle);
            yuvarlak_cizgi(painter, vec![p(r, 0.22, 0.66), p(r, 0.14, 0.66), p(r, 0.14, 0.14), p(r, 0.66, 0.14), p(r, 0.66, 0.22)], st);
        }
        Ikon::Video => {
            painter.rect_stroke(Rect::from_min_max(p(r, 0.1, 0.2), p(r, 0.9, 0.8)), 2.5, st, egui::StrokeKind::Middle);
            painter.add(Shape::convex_polygon(vec![p(r, 0.42, 0.36), p(r, 0.64, 0.5), p(r, 0.42, 0.64)], renk, Stroke::NONE));
        }
        Ikon::Sirala => {
            for (y, sag) in [(0.24, 0.56), (0.5, 0.46), (0.76, 0.36)] {
                yuvarlak_cizgi(painter, vec![p(r, 0.08, y), p(r, sag, y)], st);
            }
            yuvarlak_cizgi(painter, vec![p(r, 0.76, 0.2), p(r, 0.76, 0.8)], st);
            yuvarlak_cizgi(painter, vec![p(r, 0.6, 0.64), p(r, 0.76, 0.8), p(r, 0.92, 0.64)], st);
        }
        Ikon::Filtre => {
            for (y, topuz) in [(0.32, 0.66), (0.68, 0.34)] {
                let yr = 0.12;
                yuvarlak_cizgi(painter, vec![p(r, 0.08, y), p(r, topuz - yr, y)], st);
                yuvarlak_cizgi(painter, vec![p(r, topuz + yr, y), p(r, 0.92, y)], st);
                painter.circle_stroke(p(r, topuz, y), r.width() * yr, st);
            }
        }
        Ikon::Tik => {
            yuvarlak_cizgi(painter, vec![p(r, 0.18, 0.54), p(r, 0.4, 0.74), p(r, 0.82, 0.28)], st);
        }
        Ikon::SagOk => {
            yuvarlak_cizgi(painter, vec![p(r, 0.38, 0.26), p(r, 0.62, 0.5), p(r, 0.38, 0.74)], st);
        }
        Ikon::Gecmis => {
            // Solda ucu açık saat çemberi; açık uçta geriye bakan ok
            let m = r.center();
            let yr = r.width() * 0.38;
            let bas = -2.75f32;
            let pts: Vec<Pos2> = (0..=28).map(|i| m + Vec2::angled(bas + 5.5 * i as f32 / 28.0) * yr).collect();
            let uc = pts[0];
            yuvarlak_cizgi(painter, pts, st);
            yuvarlak_cizgi(painter, vec![uc + vec2(-0.05, -0.24) * r.width(), uc, uc + vec2(0.24, -0.02) * r.width()], st);
            yuvarlak_cizgi(painter, vec![p(r, 0.5, 0.3), p(r, 0.5, 0.52), p(r, 0.65, 0.61)], st);
        }
        Ikon::Yanitla => {
            yuvarlak_cizgi(painter, vec![p(r, 0.36, 0.16), p(r, 0.1, 0.42), p(r, 0.36, 0.68)], st);
            // Okun gövdesi sağda aşağı kıvrılır
            let m = p(r, 0.58, 0.72);
            let mut pts = vec![p(r, 0.1, 0.42)];
            pts.extend((0..=8).map(|i| m + Vec2::angled(-std::f32::consts::FRAC_PI_2 * (1.0 - i as f32 / 8.0)) * r.width() * 0.3));
            pts.push(p(r, 0.88, 0.84));
            yuvarlak_cizgi(painter, pts, st);
        }
        Ikon::Bahset => {
            let (m, yr) = (r.center(), r.width() * 0.41);
            painter.circle_stroke(m, r.width() * 0.16, st);
            // İçteki dairenin sağındaki kuyruk ve çevresini saran, sağ altta açık yay
            let mut pts = vec![p(r, 0.66, 0.34), p(r, 0.66, 0.56)];
            pts.extend((0..=6).map(|i| p(r, 0.785, 0.56) + Vec2::angled(std::f32::consts::PI * (1.0 - i as f32 / 6.0)) * r.width() * 0.125));
            pts.extend((0..=24).map(|i| m + Vec2::angled(-(i as f32) / 24.0 * 5.3) * yr));
            yuvarlak_cizgi(painter, pts, st);
        }
        Ikon::Saat => {
            painter.circle_stroke(r.center(), r.width() * 0.38, st);
            yuvarlak_cizgi(painter, vec![p(r, 0.5, 0.28), p(r, 0.5, 0.52), p(r, 0.65, 0.62)], st);
        }
        Ikon::PaneliDaralt => {
            yuvarlak_cizgi(painter, vec![p(r, 0.14, 0.5), p(r, 0.66, 0.5)], st);
            yuvarlak_cizgi(painter, vec![p(r, 0.44, 0.28), p(r, 0.66, 0.5), p(r, 0.44, 0.72)], st);
            yuvarlak_cizgi(painter, vec![p(r, 0.84, 0.22), p(r, 0.84, 0.78)], st);
        }
    }
}

/// Üst menünün simgeleri. RustKicket'in kendi takımı: uygulamanın öteki simgeleriyle aynı ağırlıkta yuvarlak uçlu
/// çizgi, her simgede tek bir vurgu renkli parça.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MenuIkonu {
    Ev,
    Gozat,
    Ara,
}

/// Uçları yuvarlak çizgi (egui çizgileri düz keser). Yarı saydam renkte uçlar çizgiyle üst üste binip koyulaşacağı
/// için düz bırakılır.
fn yuvarlak_cizgi(painter: &egui::Painter, pts: Vec<Pos2>, st: Stroke) {
    let uclar = if st.color.is_opaque() { [pts.first(), pts.last()] } else { [None, None] };
    for uc in uclar.into_iter().flatten() {
        painter.circle_filled(*uc, st.width / 2.0, st.color);
    }
    painter.add(Shape::line(pts, st));
}

/// Çokgenin köşeleri yuvarlatılmış çevresi
fn yuvarlak_cevre(koseler: &[Pos2], yaricap: f32) -> Vec<Pos2> {
    let n = koseler.len();
    let mut pts = Vec::with_capacity(n * 9);
    for i in 0..n {
        let (once, k, sonra) = (koseler[(i + n - 1) % n], koseler[i], koseler[(i + 1) % n]);
        let uzak = |q: Pos2| yaricap.min((q - k).length() * 0.45);
        let a = k + (once - k).normalized() * uzak(once);
        let b = k + (sonra - k).normalized() * uzak(sonra);
        pts.extend((0..=8).map(|j| {
            let t = j as f32 / 8.0;
            a.lerp(k, t).lerp(k.lerp(b, t), t)
        }));
    }
    pts
}

/// Üst menü simgesi (20×20 ızgara). `vurgu`: simgenin tek renkli parçası.
pub fn menu_ikonu(painter: &egui::Painter, r: Rect, ikon: MenuIkonu, renk: Color32, vurgu: Color32) {
    let b = r.width() / 20.0;
    let q = |x: f32, y: f32| pos2(r.left() + x * b, r.top() + y * b);
    let st = Stroke::new(1.7 * b, renk);
    match ikon {
        MenuIkonu::Ev => {
            // Ev çizgisi; içinde kapı yerine yatay ışık çizgisi
            let cevre = yuvarlak_cevre(&[q(10.0, 1.9), q(17.6, 8.0), q(17.6, 17.7), q(2.4, 17.7), q(2.4, 8.0)], 2.8 * b);
            painter.add(Shape::closed_line(cevre, st));
            yuvarlak_cizgi(painter, vec![q(7.2, 13.4), q(12.8, 13.4)], Stroke::new(2.0 * b, vurgu));
        }
        MenuIkonu::Gozat => {
            // Kategori karoları; biri dolu
            for (x, y) in [(2.0, 2.0), (11.2, 2.0), (2.0, 11.2)] {
                painter.rect_stroke(Rect::from_min_max(q(x, y), q(x + 6.8, y + 6.8)), 2.0 * b, st, egui::StrokeKind::Inside);
            }
            painter.rect_filled(Rect::from_min_max(q(11.2, 11.2), q(18.0, 18.0)), 2.0 * b, vurgu);
        }
        MenuIkonu::Ara => {
            painter.circle_stroke(q(8.6, 8.6), 5.9 * b, st);
            yuvarlak_cizgi(painter, vec![q(13.9, 13.9), q(17.2, 17.2)], Stroke::new(2.2 * b, vurgu));
        }
    }
}

/// Yenile: açık uçlu çember ve ucunda dolu ok başı. `aci` (radyan) ile döndürülür (yüklenirken).
fn yenile_ciz(painter: &egui::Painter, r: Rect, renk: Color32, aci: f32) {
    let m = r.center();
    let yr = r.width() * 0.33;
    let w = cizgi(r);
    let bas = -1.2 + aci;
    let son_aci = bas + 5.0;
    let pts: Vec<Pos2> = (0..=24).map(|i| m + egui::Vec2::angled(bas + (son_aci - bas) * i as f32 / 24.0) * yr).collect();
    painter.add(Shape::line(pts, Stroke::new(w, renk)));
    // Ok başı: çemberin ucunda, teğet yönünde
    let uc = m + egui::Vec2::angled(son_aci) * yr;
    let teget = egui::Vec2::angled(son_aci + std::f32::consts::FRAC_PI_2);
    let disari = egui::Vec2::angled(son_aci);
    let b = r.width() * 0.17;
    painter.add(Shape::convex_polygon(
        vec![uc + teget * b * 0.9, uc - disari * b * 0.75 - teget * b * 0.25, uc + disari * b * 0.75 - teget * b * 0.25],
        renk,
        Stroke::NONE,
    ));
}

/// Zeminsiz yenile simgesi (düğme içlerinde)
pub fn yenile_simgesi(painter: &egui::Painter, r: Rect, renk: Color32) {
    yenile_ciz(painter, r, renk, 0.0);
}

/// Yenile düğmesi: öteki simge düğmeleriyle aynı görünür; yükleniyorsa simge döner ve tıklanmaz
pub fn yenile_dugmesi(ui: &mut egui::Ui, boyut: f32, yukleniyor: bool, ipucu: &str) -> egui::Response {
    let (rect, cevap) = ui.allocate_exact_size(vec2(boyut, boyut), if yukleniyor { egui::Sense::hover() } else { egui::Sense::click() });
    if ui.is_rect_visible(rect) {
        let ustunde = cevap.hovered() && !yukleniyor;
        let renk = simge_dugmesi_zemini(ui, rect, &cevap, !yukleniyor);
        let aci = if yukleniyor {
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
            ui.input(|i| i.time) as f32 * 5.0
        } else if ustunde {
            // Üzerine gelince hafifçe döner (tıklanabilir olduğu belli olsun)
            0.35
        } else {
            0.0
        };
        yenile_ciz(ui.painter(), rect.shrink(boyut * 0.22), renk, aci);
    }
    if cevap.hovered() {
        ui.ctx().set_cursor_icon(if yukleniyor { egui::CursorIcon::Progress } else { egui::CursorIcon::PointingHand });
    }
    if ipucu.is_empty() {
        cevap
    } else {
        cevap.on_hover_text(ipucu)
    }
}

/// Simge düğmesinin zemini (beklerken saydam; üzerine gelince yumuşakça belirir, basılıyken koyulaşır, klavye
/// odağında halka). Dönüş: simgenin rengi.
fn simge_dugmesi_zemini(ui: &egui::Ui, rect: Rect, cevap: &egui::Response, tiklanir: bool) -> Color32 {
    simge_zemini(ui, rect, cevap, tiklanir, cevap.id)
}

fn simge_zemini(ui: &egui::Ui, rect: Rect, cevap: &egui::Response, tiklanir: bool, gecis: egui::Id) -> Color32 {
    use crate::ui::tema::{odak_halkasi, ETIKET_METIN, KONTROL_BASILI, KONTROL_UST, METIN};
    let t = ui.ctx().animate_bool(gecis.with("ust"), tiklanir && cevap.hovered());
    let kose = rect.width() * 0.3;
    let p = ui.painter();
    if tiklanir && cevap.is_pointer_button_down_on() {
        p.rect_filled(rect, kose, KONTROL_BASILI());
    } else if t > 0.0 {
        p.rect_filled(rect, kose, KONTROL_UST().gamma_multiply(t));
    }
    odak_halkasi(p, rect, kose, cevap);
    ETIKET_METIN().lerp_to_gamma(METIN(), t)
}

/// Simge düğmesi (temaya uyar)
pub fn dugme(ui: &mut egui::Ui, ikon: Ikon, boyut: f32, ipucu: &str) -> egui::Response {
    dugme_gecisli(ui, ikon, boyut, ipucu, None)
}

/// `gecis`: üzerine gelme geçişinin kimliği. egui geçiş kayıtlarını hiç silmez; kimliği sürekli değişen düğmeler (sohbet
/// mesajları) sabit bir kimlik verir ki bellekte birikmesin.
pub fn dugme_gecisli(ui: &mut egui::Ui, ikon: Ikon, boyut: f32, ipucu: &str, gecis: Option<egui::Id>) -> egui::Response {
    let (rect, cevap) = ui.allocate_exact_size(vec2(boyut, boyut), egui::Sense::click());
    cevap.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), ipucu));
    if ui.is_rect_visible(rect) {
        let renk = simge_zemini(ui, rect, &cevap, true, gecis.unwrap_or(cevap.id));
        ciz(ui.painter(), rect.shrink(boyut * 0.21), ikon, renk);
    }
    if cevap.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if ipucu.is_empty() {
        cevap
    } else {
        cevap.on_hover_text(ipucu)
    }
}

/// Buy Me a Coffee'nin marka sarısı
pub const KAHVE_SARI: Color32 = Color32::from_rgb(0xFF, 0xDD, 0x00);

/// Buy Me a Coffee'nin bardak işareti: siyah çizgili kapak ve bardak, içinde marka sarısı. Marka renkleri temayla değişmez;
/// sarı zemine çizilir.
pub fn kahve_bardagi(painter: &egui::Painter, r: Rect) {
    let siyah = Color32::from_rgb(0x0D, 0x0C, 0x22);
    let st = Stroke::new((r.width() / 15.0).max(1.4), siyah);
    let dortgen = |a: [(f32, f32); 4], dolgu: Color32, st: Stroke| {
        painter.add(Shape::convex_polygon(a.iter().map(|(x, y)| p(r, *x, *y)).collect(), dolgu, st));
    };
    // Bardak ve içindeki kahve
    let govde = [(0.24, 0.3), (0.76, 0.3), (0.67, 0.95), (0.33, 0.95)];
    dortgen(govde, Color32::WHITE, Stroke::NONE);
    dortgen([(0.268, 0.5), (0.732, 0.5), (0.688, 0.82), (0.312, 0.82)], KAHVE_SARI, Stroke::NONE);
    dortgen(govde, Color32::TRANSPARENT, st);
    // Kapak: üstte dar parça, altta geniş kenar
    dortgen([(0.3, 0.06), (0.7, 0.06), (0.76, 0.18), (0.24, 0.18)], Color32::WHITE, st);
    painter.rect(Rect::from_min_max(p(r, 0.17, 0.18), p(r, 0.83, 0.31)), r.width() * 0.03, Color32::WHITE, st, egui::StrokeKind::Middle);
}

/// Video kontrol çubuğundaki her düğmenin boyutu (tıklama alanı)
pub const VIDEO_DUGME: f32 = 36.0;
/// Video düğmelerinde ikonun çizildiği kare (çizgi kalınlığı da buna göre: ~1,7 px)
const VIDEO_IKON: f32 = 20.0;
const VIDEO_KOSE: f32 = 8.0;
/// Video üzerindeki ikonların bekleme rengi (tüm temalarda; koyu geçiş üzerinde yüksek kontrast)
pub const VIDEO_METIN: Color32 = Color32::from_rgb(0xE2, 0xE5, 0xE9);

/// Video çubuğundaki düğmelerin ortak çerçevesi: fare üstü / basılı / klavye odağı durumları ve ekran
/// okuyucu için ad. `icerik` ikon alanını ve o anki rengi alır.
fn video_cerceve(ui: &mut egui::Ui, genislik: f32, ad: &str, sense: egui::Sense, icerik: impl FnOnce(&egui::Painter, Rect, Color32)) -> egui::Response {
    let (rect, cevap) = ui.allocate_exact_size(vec2(genislik, VIDEO_DUGME), sense);
    // Fareyle basılan düğmede klavye odağı kalmaz: sonra basılan Boşluk/Enter onu yeniden çalıştırmasın
    if cevap.clicked_by(egui::PointerButton::Primary) {
        cevap.surrender_focus();
    }
    let etkin = ui.is_enabled();
    cevap.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, etkin, ad));
    if ui.is_rect_visible(rect) {
        let p = ui.painter();
        let odak = cevap.has_focus();
        let vurgulu = cevap.hovered() || odak;
        let zemin = if cevap.is_pointer_button_down_on() {
            46
        } else if vurgulu {
            28
        } else {
            0
        };
        if zemin > 0 {
            p.rect_filled(rect, VIDEO_KOSE, Color32::from_white_alpha(zemin));
        }
        if odak {
            p.rect_stroke(rect, VIDEO_KOSE, Stroke::new(2.0, crate::ui::tema::VURGU()), egui::StrokeKind::Inside);
        }
        let renk = if !etkin {
            VIDEO_METIN.gamma_multiply(0.4)
        } else if vurgulu {
            Color32::WHITE
        } else {
            VIDEO_METIN
        };
        icerik(p, rect, renk);
    }
    if cevap.hovered() && sense.senses_click() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if ad.is_empty() {
        cevap
    } else {
        cevap.on_hover_text(ad)
    }
}

/// İkon alanı: düğmenin solunda (metinli düğmede) ya da ortasında
fn video_ikon_alani(rect: Rect, sola: bool) -> Rect {
    let x = if sola { rect.left() + VIDEO_DUGME / 2.0 } else { rect.center().x };
    Rect::from_center_size(pos2(x, rect.center().y), Vec2::splat(VIDEO_IKON))
}

/// Video üzerindeki koyu kontrol çubuğu için kare ikon düğmesi (tüm temalarda beyaz)
pub fn video_dugme(ui: &mut egui::Ui, ikon: Ikon, ad: &str) -> egui::Response {
    video_cerceve(ui, VIDEO_DUGME, ad, egui::Sense::click(), |p, r, renk| ciz(p, video_ikon_alani(r, false), ikon, renk))
}

/// İkon + kısa metin (ör. çark + "1080p"); metin boşsa kare düğme olur
pub fn video_metinli_dugme(ui: &mut egui::Ui, ikon: Ikon, metin: &str, ad: &str) -> egui::Response {
    let font = egui::FontId::new(13.0, crate::ui::tema::yari());
    let gal = (!metin.is_empty()).then(|| ui.painter().layout_no_wrap(metin.to_string(), font, VIDEO_METIN));
    // Metin ikondan 4 px sonra başlar (VIDEO_DUGME - 4); sağ iç boşluk ikonun sol boşluğuyla aynı (8)
    let genislik = gal.as_ref().map_or(VIDEO_DUGME, |g| VIDEO_DUGME - 4.0 + g.size().x + 8.0);
    video_cerceve(ui, genislik, ad, egui::Sense::click(), |p, r, renk| {
        ciz(p, video_ikon_alani(r, true), ikon, renk);
        if let Some(g) = gal {
            p.galley_with_override_text_color(pos2(r.left() + VIDEO_DUGME - 4.0, r.center().y - g.size().y / 2.0), g, renk);
        }
    })
}

/// Video çubuğundaki yenile: diğer düğmelerle aynı çerçeve (kalıcı zemin yok); yüklenirken döner ve tıklanmaz
pub fn video_yenile(ui: &mut egui::Ui, yukleniyor: bool, ad: &str) -> egui::Response {
    let aci = if yukleniyor {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
        ui.input(|i| i.time) as f32 * 5.0
    } else {
        0.0
    };
    let sense = if yukleniyor { egui::Sense::hover() } else { egui::Sense::click() };
    let cevap = video_cerceve(ui, VIDEO_DUGME, ad, sense, |p, r, renk| yenile_ciz(p, video_ikon_alani(r, false), renk, aci));
    if yukleniyor && cevap.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Progress);
    }
    cevap
}
