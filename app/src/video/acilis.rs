//! Yayın açılışının GERÇEK ilerlemesi (yükleme dairesindeki yüzde).
//!
//! Yüzde yalnızca olmuş olaylardan hesaplanır: her aşama gerçekten tamamlanınca o aşamanın payına ulaşılır, tampon aşamasında
//! GStreamer'ın bildirdiği doluluk kullanılır. Zamanla kendiliğinden artan bir sayaç YOKTUR; bağlantı takılırsa yüzde de durur.
//! Ekrandaki değer hedefe yumuşakça yaklaşır ama onu hiç geçmez. %100 yalnızca ilk görüntü karesi (ses modunda sesin
//! başlaması) geldikten sonra görülür.

use std::time::{Duration, Instant};

/// Açılışta sırayla tamamlanan işler
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Asama {
    /// Kick'e soruldu, yanıt bekleniyor
    Istendi,
    /// Kanal bilgisi ve yayın adresi alındı
    AdresAlindi,
    /// Kalite listesi alındı
    ListeAlindi,
    /// Oynatıcı kuruldu, yayına bağlanıyor
    Baglaniyor,
    /// Yayından ilk veri geldi, ses ve görüntü izleri belli oldu
    VeriGeldi,
    /// Oynatmaya yetecek veri indi; ilk kare çözülüyor
    TamponDoldu,
    /// İlk kare geldi: yayın oynuyor
    Oynuyor,
}

impl Asama {
    /// Aşama tamamlanınca ulaşılan yüzde. Paylar gerçek açılışlardaki sürelere yakındır (en uzunu tamponun dolması).
    fn yuzde(self) -> f32 {
        match self {
            Asama::Istendi => 0.0,
            Asama::AdresAlindi => 15.0,
            Asama::ListeAlindi => 20.0,
            Asama::Baglaniyor => 22.0,
            Asama::VeriGeldi => 30.0,
            Asama::TamponDoldu => 97.0,
            Asama::Oynuyor => 100.0,
        }
    }
}

/// Ekrandaki değerin hedefe yaklaşma hızı (1/sn)
const YAKLASMA: f32 = 9.0;
/// Yayın başlayınca dairenin sönme süresi
const SONME: Duration = Duration::from_millis(280);

#[derive(Debug, Clone)]
pub struct Acilis {
    asama: Asama,
    hedef: f32,
    gosterilen: f32,
    son: Instant,
    baslangic: Instant,
    /// Aşamaların tamamlandığı anlar (günlük için)
    sureler: String,
    bitis: Option<Instant>,
}

impl Acilis {
    pub fn yeni(simdi: Instant) -> Self {
        Acilis { asama: Asama::Istendi, hedef: 0.0, gosterilen: 0.0, son: simdi, baslangic: simdi, sureler: String::new(), bitis: None }
    }

    /// Bir aşama gerçekten tamamlandı. Önceki aşamalardan biri yeniden bildirilirse yok sayılır.
    pub fn ulasti(&mut self, asama: Asama, simdi: Instant) {
        if asama <= self.asama {
            return;
        }
        self.asama = asama;
        let ms = simdi.saturating_duration_since(self.baslangic).as_millis();
        self.sureler.push_str(&format!(" {asama:?}={ms}"));
        self.hedef = self.hedef.max(asama.yuzde());
        if asama == Asama::Oynuyor {
            self.bitis = Some(simdi);
        }
    }

    /// GStreamer'ın tampon doluluğu (0–100). Tampon ancak veri gelince dolar: doluluk aynı zamanda ilk verinin geldiğini gösterir.
    pub fn tampon(&mut self, dolu: i32, simdi: Instant) {
        if self.asama < Asama::Baglaniyor || self.asama >= Asama::TamponDoldu || dolu <= 0 {
            return;
        }
        if dolu >= 100 {
            self.ulasti(Asama::TamponDoldu, simdi);
            return;
        }
        self.ulasti(Asama::VeriGeldi, simdi);
        let (alt, ust) = (Asama::VeriGeldi.yuzde(), Asama::TamponDoldu.yuzde());
        self.hedef = self.hedef.max(alt + (ust - alt) * dolu as f32 / 100.0);
    }

    pub fn asama(&self) -> Asama {
        self.asama
    }

    /// " AdresAlindi=210 ListeAlindi=390 …" (ms)
    pub fn sureler(&self) -> &str {
        &self.sureler
    }

    pub fn bitti(&self) -> bool {
        self.bitis.is_some()
    }

    /// Ekrandaki değeri hedefe yaklaştır (her karede). false: yayın oynuyor ve daire söndü, artık çizilmez.
    pub fn ilerlet(&mut self, simdi: Instant) -> bool {
        // Uzun süre çizilmediyse (pencere gizliydi) tek adımda yetişir
        let dt = simdi.saturating_duration_since(self.son).as_secs_f32();
        self.son = simdi;
        let hiz = if self.bitti() { YAKLASMA * 3.0 } else { YAKLASMA };
        self.gosterilen += (self.hedef - self.gosterilen) * (1.0 - (-dt * hiz).exp());
        if self.hedef - self.gosterilen < 0.3 {
            self.gosterilen = self.hedef;
        }
        self.bitis.is_none_or(|b| simdi.saturating_duration_since(b) < SONME)
    }

    /// Ekranda yazan yüzde. Aşağı yuvarlanır: yayın oynamadan 100 görünmez.
    pub fn yuzde(&self) -> u8 {
        self.gosterilen.floor().clamp(0.0, 100.0) as u8
    }

    /// Dairenin görünürlüğü: yayın başlayınca 1'den 0'a iner
    pub fn opaklik(&self, simdi: Instant) -> f32 {
        self.bitis.map_or(1.0, |b| 1.0 - (simdi.saturating_duration_since(b).as_secs_f32() / SONME.as_secs_f32()).min(1.0))
    }
}

#[cfg(test)]
mod testler {
    use super::*;

    /// `sn` boyunca 60 kare/sn çiz; her karede görülen yüzdeler
    fn ciz(a: &mut Acilis, t: &mut Instant, sn: f32) -> Vec<u8> {
        (0..(sn * 60.0) as u32)
            .map(|_| {
                *t += Duration::from_micros(16_667);
                a.ilerlet(*t);
                a.yuzde()
            })
            .collect()
    }

    #[test]
    fn olay_olmadan_ilerlemez() {
        let mut t = Instant::now();
        let mut a = Acilis::yeni(t);
        assert!(ciz(&mut a, &mut t, 30.0).iter().all(|y| *y == 0));
        a.ulasti(Asama::AdresAlindi, t);
        assert_eq!(*ciz(&mut a, &mut t, 30.0).last().unwrap(), 15);
        a.ulasti(Asama::Baglaniyor, t);
        a.tampon(50, t);
        assert_eq!(*ciz(&mut a, &mut t, 60.0).last().unwrap(), 63);
    }

    #[test]
    fn oynamadan_yuz_gorunmez_ve_geri_gitmez() {
        let mut t = Instant::now();
        let mut a = Acilis::yeni(t);
        let mut gorulen = Vec::new();
        for s in [Asama::AdresAlindi, Asama::ListeAlindi, Asama::Baglaniyor, Asama::VeriGeldi] {
            a.ulasti(s, t);
            gorulen.extend(ciz(&mut a, &mut t, 0.2));
        }
        // Doluluk bildirimi geri gitse de (iz değişimi, boşalma) yüzde geri gitmez
        for d in [10, 60, 0, 30, 90, 100, 40, 100] {
            a.tampon(d, t);
            gorulen.extend(ciz(&mut a, &mut t, 0.3));
        }
        gorulen.extend(ciz(&mut a, &mut t, 20.0));
        assert_eq!(*gorulen.last().unwrap(), 97);
        assert!(!a.bitti());
        a.ulasti(Asama::Oynuyor, t);
        gorulen.extend(ciz(&mut a, &mut t, 0.25));
        assert_eq!(*gorulen.last().unwrap(), 100);
        assert!(gorulen.windows(2).all(|p| p[0] <= p[1]), "{gorulen:?}");
        assert!(a.opaklik(t) < 0.2);
        assert!(!a.ilerlet(t + SONME));
    }

    /// Oynatıcı kurulmadan gelen (önceki hattan kalmış) doluluk sayılmaz
    #[test]
    fn baglanmadan_tampon_sayilmaz() {
        let t = Instant::now();
        let mut a = Acilis::yeni(t);
        a.tampon(80, t);
        assert_eq!(a.asama(), Asama::Istendi);
        a.ulasti(Asama::Baglaniyor, t);
        a.tampon(0, t);
        assert_eq!(a.asama(), Asama::Baglaniyor);
    }
}
