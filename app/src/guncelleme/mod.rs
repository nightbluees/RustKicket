//! Otomatik güncelleme (GitHub Releases).
//!
//! Akış
//! 1. Açılışta son sürüm sorulur (`denetim.rs`). Uygulama beklemeden açılır; denetim sürerken sağ altta küçük bir gösterge
//!    görünür. İnternet ya da GitHub yoksa hiçbir şey olmaz.
//! 2. Daha yeni sürüm varsa ana ekran yerine güncelleme ekranı gelir (`ui/guncelleme.rs`). Paket kendiliğinden iner,
//!    SHA-256 ile doğrulanır, açılır ve bu bilgisayarda çalıştığı denenir (`indirme.rs`). Kullanıcı ekranı çarpıyla
//!    kapatabilir (`ertele`): bu diske yazılmaz, güncellenene kadar her açılışta ekran yeniden gelir.
//! 3. Uygulama temiz kapanır; yeni sürümün exe'si dosyaları değiştirir ve uygulamayı yeniden açar (`kurulum.rs`).
//!
//! Kullanıcı yalnızca GERÇEKTEN kurulabilecek bir güncellemede durdurulur: bu platformun paketi ya da özeti yoksa ve
//! geliştirme derlemesinde uygulama açılır, yeni sürüm Ayarlar → Hakkında'da gösterilir.
//!
//! SÖZLEŞME: `--guncelleme-uygula <pid> <klasör>` ve `--surum-denetle <sürüm>` başka sürümlerce çağrılır; anlamları
//! DEĞİŞTİRİLMEZ. Paket düzeni: kökte `rustkicket.exe` ve kitaplıklar, `lib\rustkicket-giris.exe`.
//!
//! Gizlilik: istekte yalnızca uygulamanın standart HTTP kimliği gider; çerez, hesap ya da cihaz bilgisi gönderilmez.

mod denetim;
mod gunluk;
mod indirme;
mod kurulum;
pub mod surum;

pub use denetim::YeniSurum;
pub use kurulum::{artiklari_temizle, bekleyeni_baslat, kurulum_turu, uygulama_kipi, Kurulum};

use denetim::Kaynak;
use eframe::egui;
use std::path::PathBuf;
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

/// Projenin GitHub deposu (Hakkında → bağlantılar; yalnızca tıklanınca kullanıcının tarayıcısında açılır)
pub const DEPO_SAYFASI: &str = "https://github.com/nightbluees/RustKicket";
/// Sürümlerin listelendiği sayfa (paket indirilemiyorsa kullanıcı buraya yönlendirilir)
pub const SURUMLER_SAYFASI: &str = "https://github.com/nightbluees/RustKicket/releases";
const SINA_BAYRAGI: &str = "--surum-denetle";
/// Hazır olan güncelleme bu süre sonunda kendiliğinden kurulur ("Yeniden başlatılıyor" yazısı görülebilsin)
const YENIDEN_BASLATMA_BEKLEME: Duration = Duration::from_secs(2);
/// İndirme ilerlemesi arayüze en sık bu aralıkla bildirilir
const ILERLEME_ARALIGI: Duration = Duration::from_millis(100);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Hata {
    /// Bağlantı kurulamadı, koptu ya da zaman aşımı
    Ag,
    /// GitHub beklenmeyen bir durum kodu verdi
    Sunucu(u16),
    /// Yanıt ya da sürüm etiketi anlaşılamadı
    Bozuk,
    /// Bu sürüm için bu bilgisayara uygun paket yok
    PaketYok,
    /// SHA-256 tutmadı ya da paket beklenmeyen bir yerden geldi
    Dogrulama,
    /// Dosya yazılamadı, zip açılamadı, yeni sürüm çalışmadı …
    Kurulum(String),
    /// Önceki oturumda başlatılan kurulum tamamlanamadı (eski sürüm yeniden açıldı)
    YarimKaldi,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Asama {
    /// `toplam` bilinmiyorsa 0
    Indiriliyor {
        alinan: u64,
        toplam: u64,
    },
    /// İndirme başarısız oldu, birazdan baştan denenecek
    Bekleniyor,
    Dogrulaniyor,
    /// Açılıyor ve deneniyor
    Hazirlaniyor,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Durum {
    Bos,
    Denetleniyor,
    /// Son denetimde daha yeni sürüm yoktu
    Guncel,
    /// Yeni sürüm var ama bu kopya onu kendisi kuramıyor
    Yeni(Arc<YeniSurum>),
    Suruyor {
        yeni: Arc<YeniSurum>,
        asama: Asama,
    },
    /// İndirildi, doğrulandı, denendi: yeniden başlatınca kurulur
    Hazir {
        yeni: Arc<YeniSurum>,
        klasor: PathBuf,
        zaman: Instant,
    },
    /// `yeni` varsa güncelleme sırasında, yoksa denetimde
    Hata {
        hata: Hata,
        yeni: Option<Arc<YeniSurum>>,
    },
}

enum Ileti {
    Denetlendi(Result<Option<YeniSurum>, Hata>),
    Asama(Asama),
    Hazirlandi(Result<PathBuf, Hata>),
}

pub struct Guncelleyici {
    pub durum: Durum,
    pub kurulum: Kurulum,
    acilis_istendi: bool,
    /// Önceki oturumda kurulamayan sürüm: kendiliğinden yeniden denenmez
    yarim_kalan: Option<surum::Surum>,
    kapaniyor: bool,
    /// Kullanıcı güncelleme ekranını bu oturum için kapattı
    pub ertelendi: bool,
    /// Süren indirme ya da ertelenen indirmenin temizliği
    gorev: Option<tokio::task::JoinHandle<()>>,
    /// İndirme klasörünün kilidi; süreç kapanana kadar tutulur (kurucu ancak sonra çalışır)
    kilit: Arc<Mutex<Option<std::fs::File>>>,
    gonder: mpsc::Sender<Ileti>,
    al: mpsc::Receiver<Ileti>,
}

impl Default for Guncelleyici {
    fn default() -> Self {
        let (gonder, al) = mpsc::channel();
        let kurulum = kurulum_turu();
        Guncelleyici {
            durum: Durum::Bos,
            acilis_istendi: false,
            yarim_kalan: if cfg!(test) { None } else { kurulum::yarim_kalan() },
            kapaniyor: false,
            ertelendi: false,
            gorev: None,
            kilit: Default::default(),
            kurulum,
            gonder,
            al,
        }
    }
}

impl Guncelleyici {
    pub fn mesgul(&self) -> bool {
        matches!(self.durum, Durum::Denetleniyor | Durum::Suruyor { .. } | Durum::Hazir { .. }) || self.gorev.as_ref().is_some_and(|g| !g.is_finished())
    }

    /// Ana ekran yerine güncelleme ekranı mı gösterilmeli
    pub fn ekran_acik(&self) -> bool {
        !self.ertelendi
            && match &self.durum {
                Durum::Yeni(y) => y.paket.is_some() && self.kurulum != Kurulum::Gelistirme,
                Durum::Suruyor { .. } | Durum::Hazir { .. } | Durum::Hata { yeni: Some(_), .. } => true,
                _ => false,
            }
    }

    /// Her karede: açılış denetimini başlat ve arka plandan gelenleri uygula
    pub fn yonet(&mut self, ctx: &egui::Context) {
        if !self.acilis_istendi {
            self.acilis_istendi = self.denetle(ctx);
            if !self.acilis_istendi {
                // Ağ işçisi henüz başlamadı
                ctx.request_repaint_after(Duration::from_millis(20));
            }
        }
        while let Ok(i) = self.al.try_recv() {
            self.isle(i);
            // Yeni bulunan güncelleme beklemeden iner; önceki kurulum tutmadıysa karar kullanıcının
            if let (Durum::Yeni(y), true, Kurulum::Hazir(_)) = (&self.durum, self.ekran_acik(), &self.kurulum) {
                if self.yarim_kalan.take().is_some_and(|s| s == y.surum) {
                    self.durum = Durum::Hata { hata: Hata::YarimKaldi, yeni: Some(y.clone()) };
                } else {
                    self.indir(ctx);
                }
            }
        }
    }

    fn isle(&mut self, i: Ileti) {
        match i {
            Ileti::Denetlendi(sonuc) => {
                self.durum = match sonuc {
                    Ok(Some(y)) => Durum::Yeni(Arc::new(y)),
                    Ok(None) => Durum::Guncel,
                    Err(hata) => Durum::Hata { hata, yeni: None },
                };
            }
            Ileti::Asama(a) => {
                if let Durum::Suruyor { asama, .. } = &mut self.durum {
                    *asama = a;
                }
            }
            Ileti::Hazirlandi(sonuc) => {
                let Durum::Suruyor { yeni, .. } = &self.durum else { return };
                let yeni = yeni.clone();
                self.durum = match sonuc {
                    Ok(klasor) => Durum::Hazir { yeni, klasor, zaman: Instant::now() },
                    Err(hata) => Durum::Hata { hata, yeni: Some(yeni) },
                };
            }
        }
    }

    /// GitHub'a son sürümü sor. Ağ işçisi henüz hazır değilse false (sonra yeniden denenir).
    pub fn denetle(&mut self, ctx: &egui::Context) -> bool {
        if self.mesgul() {
            return true;
        }
        let Some(rt) = crate::arkaplan::calisma_ortami() else { return false };
        self.durum = Durum::Denetleniyor;
        self.ertelendi = false; // elle denetim: ekran yeniden gelebilir
        let (tx, ctx) = (self.gonder.clone(), ctx.clone());
        rt.spawn(async move {
            let sonuc = denetim::son_surumu_al(&crate::kick::resmi::http_istemcisi(), &Kaynak::gecerli(), &surum::calisan()).await;
            match &sonuc {
                Ok(Some(y)) if y.paket.is_some() => gunluk::bilgi(format!("yeni sürüm bulundu: {}", y.surum)),
                Ok(Some(y)) => gunluk::hata(format!("yeni sürüm {} ama bu bilgisayara uygun, özeti bilinen paket yok", y.surum)),
                Ok(None) => gunluk::bilgi("denetlendi, güncel"),
                Err(e) => gunluk::hata(format!("denetlenemedi: {e:?}")),
            }
            let _ = tx.send(Ileti::Denetlendi(sonuc));
            crate::arkaplan::uyandir(&ctx);
        });
        true
    }

    /// Güncellemeyi indirip hazırla (ilk kez ya da hatadan sonra "Tekrar dene")
    pub fn indir(&mut self, ctx: &egui::Context) {
        let yeni = match &self.durum {
            Durum::Yeni(y) | Durum::Hata { yeni: Some(y), .. } => y.clone(),
            _ => return,
        };
        let (Kurulum::Hazir(_), Some(paket), Some(rt)) = (&self.kurulum, &yeni.paket, crate::arkaplan::calisma_ortami()) else { return };
        self.durum = Durum::Suruyor { asama: Asama::Indiriliyor { alinan: 0, toplam: paket.boyut }, yeni: yeni.clone() };
        gunluk::bilgi(format!("güncelleme başladı: {} → {}", surum::calisan(), yeni.surum));
        let (tx, ctx, kilit) = (self.gonder.clone(), ctx.clone(), self.kilit.clone());
        self.gorev = Some(rt.spawn(async move {
            let son_bildirim = Mutex::new(None::<Instant>);
            let bildir = |a: Asama| {
                let mut son = son_bildirim.lock().unwrap_or_else(|e| e.into_inner());
                let ara = matches!(a, Asama::Indiriliyor { alinan, toplam } if alinan > 0 && alinan != toplam);
                if ara && son.is_some_and(|z| z.elapsed() < ILERLEME_ARALIGI) {
                    return;
                }
                *son = Some(Instant::now());
                let _ = tx.send(Ileti::Asama(a));
                crate::arkaplan::uyandir(&ctx);
            };
            let sonuc = match kilidi_al(&kilit).await {
                Ok(()) => indirme::hazirla(&crate::kick::resmi::http_istemcisi(), &Kaynak::gecerli(), &yeni, bildir).await,
                Err(e) => Err(e),
            };
            if let Err(e) = &sonuc {
                // Kullanıcı "Tekrar dene"yene kadar başka bir pencere güncelleyebilsin
                *kilit.lock().unwrap_or_else(|e| e.into_inner()) = None;
                gunluk::hata(format!("güncelleme hazırlanamadı: {e:?}"));
            }
            let _ = tx.send(Ileti::Hazirlandi(sonuc));
            crate::arkaplan::uyandir(&ctx);
        }));
    }

    /// Kullanıcı güncelleme ekranını kapattı: indirme bırakılır, hiçbir şey kurulmaz ve bu oturumda ekran kendiliğinden
    /// gelmez. Kurulum için kapanma başladıysa artık ertelenemez.
    pub fn ertele(&mut self) {
        let yeni = match &self.durum {
            Durum::Yeni(y) | Durum::Suruyor { yeni: y, .. } | Durum::Hazir { yeni: y, .. } | Durum::Hata { yeni: Some(y), .. } if !self.kapaniyor => y.clone(),
            _ => return,
        };
        gunluk::bilgi(format!("{} ertelendi, sonraki açılışta yeniden gösterilecek", yeni.surum));
        if let (Some(gorev), Some(rt)) = (self.gorev.take(), crate::arkaplan::calisma_ortami()) {
            // Ağ beklemesi hemen kesilir; diskteki doğrulama ve sınama yarıda kesilemez, bitince temizlenir
            if matches!(self.durum, Durum::Suruyor { asama: Asama::Indiriliyor { .. } | Asama::Bekleniyor, .. }) {
                gorev.abort();
            }
            let kilit = self.kilit.clone();
            self.gorev = Some(rt.spawn(async move {
                let _ = gorev.await;
                let _ = tokio::task::spawn_blocking(indirme::birak).await;
                *kilit.lock().unwrap_or_else(|e| e.into_inner()) = None;
            }));
        }
        self.durum = Durum::Yeni(yeni);
        self.ertelendi = true;
    }

    /// Hazır güncellemenin kurulum zamanı geldiyse kapanışta kurulacak şekilde planlar ve BİR KEZ true döndürür
    /// (uygulama kapatılmalı).
    pub fn kapanma_zamani(&mut self, ctx: &egui::Context) -> bool {
        let (Durum::Hazir { yeni, klasor, zaman }, Kurulum::Hazir(hedef), false) = (&self.durum, &self.kurulum, self.kapaniyor) else { return false };
        if let Some(kalan) = YENIDEN_BASLATMA_BEKLEME.checked_sub(zaman.elapsed()) {
            ctx.request_repaint_after(kalan);
            return false;
        }
        kurulum::planla(klasor, hedef, &yeni.surum);
        self.kapaniyor = true;
        true
    }
}

async fn kilidi_al(kilit: &Mutex<Option<std::fs::File>>) -> Result<(), Hata> {
    let dosya = tokio::task::spawn_blocking(|| kurulum::kilitle(Duration::from_secs(5))).await.map_err(indirme::io_hata)?.map_err(indirme::io_hata)?;
    *kilit.lock().unwrap_or_else(|e| e.into_inner()) = Some(dosya);
    Ok(())
}

/// `--surum-denetle <sürüm>` ile açıldıysa: bu exe o sürümse 0, değilse 3. Pencere açılmaz, hiçbir dosyaya dokunulmaz.
/// Güncelleyici yeni paketi kurmadan önce, `tools/build.ps1` paketi oluşturduktan sonra çağırır.
pub fn sina_kipi() -> Option<i32> {
    let mut a = std::env::args().skip(1);
    if a.next().as_deref() != Some(SINA_BAYRAGI) {
        return None;
    }
    Some(if a.next().as_deref() == Some(env!("CARGO_PKG_VERSION")) { 0 } else { 3 })
}

#[cfg(test)]
mod testler {
    use super::*;

    fn guncelleyici(kurulum: Kurulum) -> Guncelleyici {
        Guncelleyici { kurulum, ..Default::default() }
    }

    fn yeni(paketli: bool) -> YeniSurum {
        let paket = denetim::Paket { ad: "x.zip".into(), adres: "x".into(), boyut: 10, sha256: "0".repeat(64) };
        YeniSurum { surum: surum::Surum::new(99, 0, 0), sayfa: String::new(), notlar: vec![], paket: paketli.then_some(paket) }
    }

    #[test]
    fn denetim_uygulamayi_bekletmez() {
        for sonuc in [Err(Hata::Ag), Ok(None)] {
            let mut g = guncelleyici(Kurulum::Hazir("x".into()));
            assert!(!g.ekran_acik());
            g.durum = Durum::Denetleniyor;
            assert!(!g.ekran_acik());
            g.isle(Ileti::Denetlendi(sonuc));
            assert!(!g.ekran_acik());
        }
    }

    #[test]
    fn yeni_surum_ana_ekrani_kapatir() {
        for (kurulum, paketli, beklenen) in [
            (Kurulum::Hazir("x".into()), true, true),
            (Kurulum::Yazilamaz, true, true),
            (Kurulum::Gelistirme, true, false),
            // Kurulabilecek paket yoksa kullanıcı kilitlenmez
            (Kurulum::Hazir("x".into()), false, false),
        ] {
            let mut g = guncelleyici(kurulum.clone());
            g.isle(Ileti::Denetlendi(Ok(Some(yeni(paketli)))));
            assert_eq!(g.ekran_acik(), beklenen, "{kurulum:?} paket={paketli}");
        }
    }

    #[test]
    fn hata_ekrani_kapatmaz_hazir_olunca_bir_kez_kapanir() {
        let ctx = egui::Context::default();
        let mut g = guncelleyici(Kurulum::Hazir("hedef".into()));
        let y = Arc::new(yeni(true));
        g.durum = Durum::Suruyor { yeni: y.clone(), asama: Asama::Dogrulaniyor };
        g.isle(Ileti::Hazirlandi(Err(Hata::Dogrulama)));
        assert!(g.ekran_acik());
        assert!(!g.kapanma_zamani(&ctx));
        g.durum = Durum::Suruyor { yeni: y, asama: Asama::Hazirlaniyor };
        g.isle(Ileti::Hazirlandi(Ok("klasor".into())));
        assert!(!g.kapanma_zamani(&ctx), "bekleme dolmadan kapanmamalı");
        if let Durum::Hazir { zaman, .. } = &mut g.durum {
            *zaman = Instant::now().checked_sub(YENIDEN_BASLATMA_BEKLEME * 2).unwrap();
        }
        assert!(g.kapanma_zamani(&ctx));
        assert!(!g.kapanma_zamani(&ctx));
        // Kapanma başladıktan sonra çarpı etkisizdir
        g.ertele();
        assert!(!g.ertelendi);
    }

    #[test]
    fn ertelenince_uygulama_acilir_ve_kurulmaz() {
        let ctx = egui::Context::default();
        let y = Arc::new(yeni(true));
        for durum in [
            Durum::Yeni(y.clone()),
            Durum::Suruyor { yeni: y.clone(), asama: Asama::Indiriliyor { alinan: 1, toplam: 10 } },
            Durum::Hazir { yeni: y.clone(), klasor: "klasor".into(), zaman: Instant::now().checked_sub(YENIDEN_BASLATMA_BEKLEME * 2).unwrap() },
            Durum::Hata { hata: Hata::Ag, yeni: Some(y.clone()) },
        ] {
            let mut g = guncelleyici(Kurulum::Hazir("hedef".into()));
            g.durum = durum;
            assert!(g.ekran_acik());
            g.ertele();
            assert_eq!((g.ekran_acik(), &g.durum), (false, &Durum::Yeni(y.clone())));
            // Yolda olan sonuç da kurulum başlatmaz
            g.isle(Ileti::Hazirlandi(Ok("klasor".into())));
            assert!(!g.ekran_acik());
            assert!(!g.kapanma_zamani(&ctx));
        }
        // Sonraki açılış (yeni nesne): ekran yine gelir
        let mut g = guncelleyici(Kurulum::Hazir("hedef".into()));
        g.isle(Ileti::Denetlendi(Ok(Some(yeni(true)))));
        assert!(g.ekran_acik());
    }
}
