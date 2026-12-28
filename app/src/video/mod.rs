//! Video oynatıcı (Aşama 3): GStreamer playbin3 -> appsink (RGBA) -> egui dokusu.
//!
//! Çözme ve dönüştürme GStreamer iş parçacıklarında yapılır; arayüz yalnızca hazır olan son
//! kareyi dokuya yükler. Yayın içi reklamlara dokunulmaz.

use eframe::egui;
use std::sync::{mpsc, Arc, Mutex};

#[cfg_attr(not(feature = "video"), allow(dead_code))]
pub mod acilis;
pub mod kalite;
#[cfg_attr(not(feature = "video"), allow(dead_code))]
mod kare;
#[cfg_attr(not(feature = "video"), allow(dead_code))]
pub mod ortam;
#[cfg_attr(not(feature = "video"), allow(dead_code))]
pub mod vekil;

/// Canlı gecikme modu
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GecikmeModu {
    /// Düşük gecikme (yerel liste aracısı, küçük tampon); false = kararlı (önceki davranış, değişmedi)
    pub dusuk: bool,
    /// Tampon kademesi (0..=3, `vekil::KADEME_TAMPON_SN`): 0 ile (3 sn) başlanır, takılırsa artar
    pub kademe: u32,
}

#[derive(Debug, Clone)]
#[cfg_attr(not(feature = "video"), allow(dead_code))]
pub enum VideoOlayi {
    /// Yayından ilk veri geldi, ses ve görüntü izleri belli oldu
    Akis,
    /// Tamponlama yüzdesi
    Tampon(i32),
    /// Hat oynatma durumuna geçti (ses modunda kare gelmediği için "oynuyor" buradan anlaşılır)
    Calisiyor,
    /// Yayın bitti veya bağlantı koptu
    Bitti,
    Hata(String),
}

/// Video karesini dokuya yükle. Aynı boyuttaysa doku yerinde güncellenir (glTexSubImage: her karede yeni GPU belleği
/// ayrılmaz; sürücüde artık dokular birikmez). Boyut değiştiyse doku yeniden oluşturulur.
pub fn doku_guncelle(ctx: &egui::Context, doku: &mut Option<egui::TextureHandle>, ad: &str, img: impl Into<egui::ImageData>) {
    let img = img.into();
    let secenek = egui::TextureOptions::LINEAR;
    match doku {
        Some(d) if d.resolution() == img.resolution() => d.set_partial([0, 0], img, secenek),
        Some(d) => d.set(img, secenek),
        None => *doku = Some(ctx.load_texture(ad, img, secenek)),
    }
}

#[cfg(feature = "video")]
mod gst_oynatici {
    use super::vekil::ISLEME_PAYI_SN;
    use super::*;
    use gstreamer as gst;
    use gstreamer::prelude::*;
    use gstreamer_app as gst_app;
    use gstreamer_video as gst_video;
    use gstreamer_video::prelude::*;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

    static BASLATILDI: std::sync::OnceLock<Result<(), String>> = std::sync::OnceLock::new();

    /// Arka planda (açılıştaki hazırlık iş parçacığı) hat bileşenlerini bir kez oluşturup READY'ye geçirip bırak:
    /// eklenti DLL'leri yüklenir, ses/GPU bileşenleri ilk kez hazırlanır. Önceden bu iş ilk yayın/önizleme açılışında
    /// ARAYÜZ iş parçacığında ~210 ms sürüyordu (ölçüldü; sonraki açılışlar 5–6 ms) → ilk önizlemede ana sayfa takılıyordu.
    pub fn isit() {
        if hazir_mi().is_err() {
            return;
        }
        let gpu = gpu_donusturme_var();
        let tanim = if gpu {
            "d3d12upload ! d3d12convert ! capsfilter caps=\"video/x-raw(memory:D3D12Memory),format=RGBA,width=320\" ! d3d12download ! video/x-raw,format=RGBA ! appsink"
        } else {
            "videoconvertscale ! capsfilter caps=video/x-raw,format=RGBA,width=320 ! appsink"
        };
        if let Ok(bin) = gst::parse::bin_from_description(tanim, true) {
            let _ = bin.set_state(gst::State::Ready);
            let _ = bin.set_state(gst::State::Null);
        }
        for ad in [
            "playbin3",
            "hlsdemux2",
            "uridecodebin3",
            "urisourcebin",
            "souphttpsrc",
            "decodebin3",
            "d3d12h264dec",
            "h264parse",
            "aacparse",
            "avdec_aac",
            "audioconvert",
            "audioresample",
            "volume",
        ] {
            let _ = gst::ElementFactory::make(ad).build();
        }
        #[cfg(windows)]
        if let Ok(s) = gst::ElementFactory::make("directsoundsink").build() {
            let _ = s.set_state(gst::State::Ready);
            let _ = s.set_state(gst::State::Null);
        }
    }

    /// `isit`'i bir kez, arka plan iş parçacığında başlat. Açılışta DEĞİL, kullanıcı ilk kez bir karta gelince ya da
    /// kanal açınca çağrılır: eklentiler ~50 MB bellek tutar (ölçüldü); hiç yayın açmayan kullanıcı bunu ödemesin.
    /// Bu sırada yayın adresi ağdan alındığı için ısınma ilk hat kurulumundan önce biter.
    pub fn isit_arkada() {
        static BASLADI: AtomicBool = AtomicBool::new(false);
        if BASLADI.swap(true, Ordering::Relaxed) {
            return;
        }
        let r = std::thread::Builder::new().name("gst-isinma".into()).spawn(|| {
            let t = std::time::Instant::now();
            isit();
            ISINDI.store(true, Ordering::Relaxed);
            tracing::info!("video hattı ısıtıldı ({} ms)", t.elapsed().as_millis());
        });
        if r.is_err() {
            ISINDI.store(true, Ordering::Relaxed);
        }
    }

    static ISINDI: AtomicBool = AtomicBool::new(false);

    /// Isınma bitti mi (hat kurulumu arayüzü bekletmez). Çağıran ısınmayı sınırlı süre bekleyebilir.
    pub fn isindi() -> bool {
        ISINDI.load(Ordering::Relaxed)
    }

    /// Şu an yaşayan GStreamer hattı sayısı (ana oynatıcı + önizleme). Hat kapatma iş parçacığı Null'a geçişi
    /// bitirince azalır: kapanmamış (ağ/ses tutan) hat kalıp kalmadığı testte buradan görülür.
    static CANLI_HAT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    pub fn canli_hat_sayisi() -> usize {
        CANLI_HAT.load(Ordering::Relaxed)
    }

    /// Önizlemede en çok bu bit hızındaki varyant seçilir (Kick'te genelde 480p30): kart ~300–600 px genişliğinde,
    /// 1080p60 indirip çözmek ağ ve işlemciyi boşa harcar
    const ONIZLEME_BIT_HIZI: u32 = 2_500_000;

    /// Önizleme hattı: kalite tavanı (sınırın altındaki en yüksek varyant) ve SABİT bağlantı tahmini (ölçüme göre
    /// kalite inip çıkmaz → varyant değişimi yüzünden takılma/fazladan indirme yok)
    fn onizleme_siniri_uygula(e: &gst::Element) {
        for (ad, deger) in
            [("min-bitrate", 0u32), ("max-bitrate", ONIZLEME_BIT_HIZI), ("connection-bitrate", ONIZLEME_BIT_HIZI), ("start-bitrate", ONIZLEME_BIT_HIZI)]
        {
            if e.find_property(ad).is_some() {
                e.set_property(ad, deger);
            }
        }
        if e.find_property("bandwidth-target-ratio").is_some() {
            e.set_property("bandwidth-target-ratio", 1.0f32);
        }
    }

    /// Son kullanıcı paketi: GStreamer eklentileri exe'nin yanındaki `lib\gstreamer-1.0` klasöründedir. Bilgisayarda
    /// ayrıca kurulu bir GStreamer varsa karışmasın diye yalnızca bu klasör ve kendi eklenti kaydımız kullanılır.
    /// `GST_REGISTRY_FORK=no`: eklentiler ayrı bir konsol programıyla (gst-plugin-scanner) taranmaz, siyah pencere
    /// açılmaz. Geliştirme derlemesinde bu klasör yoktur; kurulu GStreamer olduğu gibi kullanılır.
    #[cfg(windows)]
    fn paketteki_gstreameri_kullan() {
        let Some(eklentiler) = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join("lib").join("gstreamer-1.0"))) else { return };
        if !eklentiler.is_dir() {
            return;
        }
        std::env::set_var("GST_PLUGIN_SYSTEM_PATH_1_0", &eklentiler);
        std::env::remove_var("GST_PLUGIN_PATH_1_0");
        std::env::remove_var("GST_PLUGIN_PATH");
        std::env::set_var("GST_REGISTRY_FORK", "no");
        if let Some(yerel) = std::env::var_os("LOCALAPPDATA") {
            let klasor = std::path::PathBuf::from(yerel).join("RustKicket");
            let _ = std::fs::create_dir_all(&klasor);
            std::env::set_var("GST_REGISTRY_1_0", klasor.join("gstreamer-kayit.bin"));
        }
        tracing::info!("GStreamer: paketteki eklentiler kullanılıyor");
    }

    /// GStreamer hazırlığı (eklenti taraması) bitti mi — BEKLEMEZ; bitmediyse arka planda başlatır. Hazırlık genelde
    /// <1 sn, ama internetten yeni indirilmiş pakette ilk açılışta Windows'un virüs taraması yüzünden ~60 sn sürdü
    /// (ölçüldü, 0.2.0). Arayüz iş parçacığı hat kurmadan önce buna bakar; `hazir_mi` hazırlık bitene kadar BEKLER.
    pub fn hazirlik_bitti() -> bool {
        if BASLATILDI.get().is_some() {
            return true;
        }
        hazirla_arkada();
        false
    }

    /// `hazir_mi`'yi bir kez, arka plan iş parçacığında çalıştır (açılışın ilk karesinde çağrılır)
    pub fn hazirla_arkada() {
        static BASLADI: AtomicBool = AtomicBool::new(false);
        if BASLADI.swap(true, Ordering::Relaxed) {
            return;
        }
        let _ = std::thread::Builder::new().name("gst-hazirlik".into()).spawn(|| {
            let t = std::time::Instant::now();
            let r = hazir_mi();
            tracing::info!("video bileşeni hazırlandı ({} ms, {})", t.elapsed().as_millis(), if r.is_ok() { "tamam" } else { "yok" });
        });
    }

    /// Hazırlanmış GStreamer'ın sürümü (Hakkında → sistem bilgisi); hazırlık bitmediyse ya da başarısızsa None. BEKLEMEZ.
    pub fn gst_surumu() -> Option<String> {
        matches!(BASLATILDI.get(), Some(Ok(()))).then(|| gst::version_string().to_string())
    }

    pub fn hazir_mi() -> Result<(), String> {
        BASLATILDI
            .get_or_init(|| {
                #[cfg(windows)]
                paketteki_gstreameri_kullan();
                // Yalnızca test: ilk açılıştaki yavaş hazırlığı (yeni indirilmiş paket) taklit et
                if let Some(ms) = std::env::var("RUSTKICKET_TEST_GST_GECIKME").ok().and_then(|m| m.parse::<u64>().ok()) {
                    std::thread::sleep(std::time::Duration::from_millis(ms));
                }
                gst::init().map_err(|e| e.to_string())?;
                for gerekli in ["playbin3", "appsink", "videoconvertscale"] {
                    if gst::ElementFactory::find(gerekli).is_none() {
                        return Err(format!("GStreamer bileşeni eksik: {gerekli}"));
                    }
                }
                tracing::info!("GStreamer {} hazır", gst::version_string());
                Ok(())
            })
            .clone()
    }

    /// Ses moduna geçişte ayrıştırıcının iz değiştirmesine tanınan süre (ölçülen: 30–170 ms)
    const IZ_DEGISIM_SURESI: std::time::Duration = std::time::Duration::from_millis(1500);

    /// Ses modunda açılırken görüntü izini bırakma isteği geri çevrilirse bu aralıkla yinelenir
    const SES_SECIM_ARALIGI: std::time::Duration = std::time::Duration::from_millis(100);

    /// Tampon dolana kadar en fazla bu kadar beklenir
    const TAMPON_EN_FAZLA_SN: u64 = 8;

    /// Bu süre boyunca tampon canlı hızdan belirgin hızlı dolmuyorsa hazır veri bitmiş, canlı uca ulaşılmıştır
    const INME_PENCERESI: std::time::Duration = std::time::Duration::from_millis(160);

    /// Ayrıştırıcıda bekleyen veri (sn): ses ve görüntüden az olanı
    fn tampon_seviyesi(demux: &gst::Element) -> f64 {
        ["current-level-time-video", "current-level-time-audio"]
            .iter()
            .filter(|ad| demux.find_property(ad).is_some())
            .map(|ad| demux.property::<u64>(ad))
            .filter(|s| *s > 0)
            .min()
            .unwrap_or(0) as f64
            / 1e9
    }

    /// `kesme`den (akış saati, ns) önceki ses/görüntü çıkışa verilmez: açılışta tamponun fazlası böyle atlanır. 0: henüz karar
    /// verilmedi. Sınırı geçen ilk veriyle süzgeç kendini kaldırır (sonraki atlamalarda saat sıfırdan başlayabilir).
    fn atlama_suzgeci(pad: &gst::Pad, kesme: Arc<AtomicU64>) {
        pad.add_probe(gst::PadProbeType::BUFFER, move |pad, bilgi| {
            let sinir = kesme.load(Ordering::Relaxed);
            if sinir == 0 {
                return gst::PadProbeReturn::Ok;
            }
            let akis_saati = bilgi.buffer().and_then(|b| b.pts()).and_then(|p| {
                let olay = pad.sticky_event::<gst::event::Segment>(0)?;
                olay.segment().downcast_ref::<gst::ClockTime>()?.to_running_time(p)
            });
            match akis_saati {
                Some(t) if t.nseconds() < sinir => gst::PadProbeReturn::Drop,
                Some(_) => gst::PadProbeReturn::Remove,
                None => gst::PadProbeReturn::Ok,
            }
        });
    }

    /// Bağlantı hızı en az bu kadarlık (sn) video inerken ve en az bu süre boyunca ölçülür (hat kurulurken inmiş veri bir anda
    /// belirir: çok kısa ölçüm hızı olduğundan yüksek gösterir)
    const OLCUM_VERISI_SN: f64 = 0.8;
    const OLCUM_SURESI: std::time::Duration = std::time::Duration::from_millis(40);

    /// Hızlı açılışta hattın PAUSED olması en çok bu kadar beklenir
    const HAZIRLIK_SINIRI: std::time::Duration = std::time::Duration::from_secs(4);

    /// Canlı uca bu kadar yaklaşınca hazır verinin tamamı inmiş sayılır (sn)
    const UC_PAYI_SN: f64 = 0.5;

    /// HIZLI AÇILIŞ: tampon hedefe ulaşınca, hâlâ inmekte olan hazır veri varsa bekle; sonra hedefin fazlasını göstermeden
    /// atla. Böylece hazır parçadan başlamak canlıya uzaklığı artırmaz. Ne kadar veri olduğu listeden bilinir (`plan`).
    /// En geç, üretilmekte olan parçadan başlansa tamponun dolacağı anda oynatılır: yavaş bağlantı açılışı uzatmaz.
    ///
    /// Hat PAUSED iken çağrılır; oynatma başlangıç saati (`start_time`) ileri alınır. GStreamer canlı HLS'te ileri atlamayı
    /// (seek) reddettiği için bu yol.
    fn fazlayi_atla(playbin: &gst::Element, demux: &gst::Element, plan: super::vekil::AcilisPlani, hedef_sn: f64, kesme: &AtomicU64, dur: &AtomicBool) {
        let bas = std::time::Instant::now();
        let en_gec = hedef_sn - plan.yas.unwrap_or(0.0) + ISLEME_PAYI_SN;
        let mut seviye = tampon_seviyesi(demux);
        let hedefe_ulasma = plan.an.elapsed().as_millis();
        let mut yavas = 0;
        while !dur.load(Ordering::Relaxed) {
            std::thread::sleep(INME_PENCERESI);
            let yeni = tampon_seviyesi(demux);
            yavas = if yeni - seviye < INME_PENCERESI.as_secs_f64() * 2.0 { yavas + 1 } else { 0 };
            seviye = yeni;
            let gecen = plan.an.elapsed().as_secs_f64();
            // Beklenen kadar veri indiyse hemen; değilse (yaş bilinmiyor ya da Kick bu yayını geç işliyor) inme iki ölçüm üst üste
            // yavaşlayınca canlı uca ulaşılmıştır. Tek ölçüm yetmez: parçalar arasında kısa duraklama olur
            let beklenen = plan.yas.map(|yas| yas + plan.on_sure + gecen - ISLEME_PAYI_SN - UC_PAYI_SN);
            let indi = yavas >= 2 || (yavas == 1 && beklenen.is_some_and(|b| seviye >= b));
            if indi || gecen >= en_gec {
                break;
            }
        }
        // İlk karenin çözülmesi (yavaş ekran kartı) henüz bitmemiş olabilir: atlama yalnızca PAUSED iken yapılabilir
        let mut durum = playbin.state(gst::ClockTime::from_mseconds(100)).1;
        while durum != gst::State::Paused && bas.elapsed() < HAZIRLIK_SINIRI && !dur.load(Ordering::Relaxed) {
            durum = playbin.state(gst::ClockTime::from_mseconds(100)).1;
        }
        let seviye = tampon_seviyesi(demux);
        let fazla = seviye - hedef_sn;
        let baslangic = playbin.start_time().unwrap_or(gst::ClockTime::ZERO);
        tracing::info!(
            "hızlı açılış: önden {} parça ({:.1} sn), yaş {:.1?}, tampon {seviye:.2} sn, atlanan {:.2} sn, hedefe {hedefe_ulasma} ms, bekleme {} ms ({durum:?})",
            plan.on_parca,
            plan.on_sure,
            plan.yas,
            fazla.max(0.0),
            bas.elapsed().as_millis()
        );
        if fazla < 0.1 || durum != gst::State::Paused {
            kesme.store(1, Ordering::Relaxed);
            return;
        }
        let yeni = baslangic + gst::ClockTime::from_nseconds((fazla * 1e9) as u64);
        kesme.store(yeni.nseconds(), Ordering::Relaxed);
        playbin.set_start_time(yeni);
    }

    fn hizli_acilisi_bitir_atlamadan(demux: Option<gst::Element>, esik_ms: u64, kesme: &AtomicU64) {
        kesme.store(1, Ordering::Relaxed);
        if let Some(d) = demux {
            d.set_property("high-watermark-time", esik_ms * gst::ClockTime::MSECOND.nseconds());
        }
    }

    /// Hızlı açılışın son adımı: gerekiyorsa fazlayı atla, süzgeci bırak, üst eşiği her zamanki değerine getir
    fn hizli_acilisi_bitir(
        playbin: &gst::Element,
        demux: Option<gst::Element>,
        plan: Option<super::vekil::AcilisPlani>,
        esik_ms: u64,
        kesme: &AtomicU64,
        dur: &AtomicBool,
    ) {
        match (&demux, plan.filter(|p| p.on_parca > 0)) {
            (Some(d), Some(plan)) => {
                fazlayi_atla(playbin, d, plan, esik_ms as f64 / 1000.0, kesme, dur);
                d.set_property("high-watermark-time", esik_ms * gst::ClockTime::MSECOND.nseconds());
            }
            _ => kesme.store(1, Ordering::Relaxed),
        }
    }

    /// HLS ayrıştırıcı tamponu (sn): (en fazla, oynatmaya başlama eşiği).
    /// Değerler ölçümle belirlendi. Test için RUSTKICKET_TEST_TAMPON="a,b".
    fn tampon_suresi_ms(dusuk: bool, kademe: u32) -> (u64, u64) {
        if std::env::var_os("RUSTKICKET_TEST_TAMPON").is_none() && dusuk {
            // Düşük gecikme: canlı uçta oynanır (aracı üretilmekte olan parçadan başlatır); oynatmaya başlama/devam eşiği
            // AÇIKÇA kademe 0 tamponu (3 sn). 0 (otomatik) verilirse GStreamer eşiği HOLD-BACK'ten türetir; HOLD-BACK
            // artık başlangıç konumu için 2 parça kadar olduğundan eşik 6 sn olurdu (uzun yükleme).
            return (10_000, (super::vekil::kademe_tamponu(kademe) * 1000.0) as u64);
        }
        let (a, b) = tampon_suresi();
        (a * 1000, b * 1000)
    }

    fn tampon_suresi() -> (u64, u64) {
        if let Some((a, b)) = std::env::var("RUSTKICKET_TEST_TAMPON").ok().and_then(|v| {
            let (a, b) = v.split_once(',')?;
            Some((a.trim().parse().ok()?, b.trim().parse().ok()?))
        }) {
            return (a, b);
        }
        (8, 6)
    }

    pub struct Oynatici {
        playbin: gst::Element,
        /// Hattın kendi ses düzeyi (`audio-filter`); ses çıkışının ses ayarı kullanılmaz
        ses_ogesi: gst::Element,
        /// Görüntü ölçekleyicinin boyut süzgeci (ses modunda görüntü hattı yok: None)
        olcek: Option<gst::Element>,
        /// Görüntü GPU'da (D3D12) dönüştürülüyor: ölçek süzgecinin biçimi GPU belleği özelliği taşır
        gpu: bool,
        genislik: u32,
        pub kare: Arc<Mutex<Option<Arc<egui::ColorImage>>>>,
        /// Sinematik ışıklandırma: hazır ışık dokusu (arayüz alınca boşalır)
        pub isik: Arc<Mutex<Option<egui::ColorImage>>>,
        /// Işık hesaplansın mı (kapalıyken hiç iş yapılmaz)
        isik_gerekli: Arc<AtomicBool>,
        pub olaylar: mpsc::Receiver<VideoOlayi>,
        /// Çözülüp görüntü hattının sonuna ulaşan kare sayısı (pencere gizliyken işlenmeyenler dahil)
        kare_sayaci: Arc<AtomicU64>,
        /// Kare ekrana yüklenecek mi (pencere görünür). false iken kare kopyalanmaz, arayüz uyandırılmaz.
        goruntu_gerekli: Arc<AtomicBool>,
        /// Yeni karenin uyandıracağı pencere: ana pencere ya da mini oynatıcı
        pencere: Arc<Mutex<egui::ViewportId>>,
        dur: Arc<AtomicBool>,
        /// Kullanıcı duraklattı (tampon dolunca otomatik devam etmesin)
        kullanici_durdu: Arc<AtomicBool>,
        /// HLS ayrıştırıcı (kalite kilidi çalışırken değiştirilir) ve istenen kalite bit hızı
        demux: Arc<Mutex<Option<gst::glib::WeakRef<gst::Element>>>>,
        kilit: Arc<Mutex<Option<u64>>>,
        /// Tampon boşaldığı için beklenen toplam süre (ms): canlı yayında her bekleme canlıdan o kadar
        /// geride kalmak demektir (oynatıcı hızlanarak yetişmez)
        birikmis_bekleme: Arc<std::sync::atomic::AtomicU64>,
        /// Yerel liste aracısı (başlatılamadıysa None: doğrudan Kick, gecikme ölçülmez)
        vekil: Option<super::vekil::Vekil>,
        /// Düşük gecikme modu etkin (aracı canlı uca göre düzenliyor)
        dusuk: bool,
        /// İlk dolumdan sonraki tampon beklemesi sayısı (takılma yönetimi için)
        yeniden_tampon: Arc<std::sync::atomic::AtomicU32>,
        /// Veri yolu iş parçacığı: kapatmada hat Null'a geçmeden ÖNCE bitmesi beklenir (bkz. `hatti_kapat`)
        veri_yolu_is: Option<std::thread::JoinHandle<()>>,
        /// Yayındaki izler (ses, görüntü): ses moduna geçerken hangi izin süreceği buradan seçilir
        izler: Arc<Mutex<Option<gst::StreamCollection>>>,
        /// Son iz değişiminin anı: hemen ardından gelen geçici "%0 tampon" bildirimi oynatmayı durdurmaz
        iz_degisimi: Arc<Mutex<Option<std::time::Instant>>>,
        /// Günlük için: "video hattı" / "önizleme hattı"
        ad: &'static str,
    }

    /// Kapatmada, açılıştaki durum geçişinin (ilk liste, akış hazırlığı, ayrıştırıcı kurulumu) bitmesi en çok bu
    /// kadar beklenir. Normalde 0,2–1 sn; ağ takılmışsa süre dolunca yine kapatılır.
    const KAPATMA_HAZIRLIK_BEKLEME_SN: u64 = 8;

    /// Bir hattı GÜVENLİ sırayla kapat (arayüz dışında, `video-kapat` iş parçacığında çalışır).
    ///
    /// NEDEN (8 Aralık çökmeleri, 7/7 Windows döküm + stres testi ile doğrulandı): GStreamer 1.28 adaptivedemux2,
    /// hat AÇILIRKEN (ilk ana/varyant liste işlenip akış hazırlanırken, ayrıştırıcı kurulurken) Null'a çekilirse yarışa
    /// giriyor: (a) `AdaptiveDemux` iş parçacığı `gst_adaptive_demux2_stream_create_parser` → `gst_element_set_state`
    /// içinde serbest bırakılmış nesneye yazıp süreci 0xc0000005 ile ÖLDÜRÜYOR (uyarısız kapanma); (b) akış iş
    /// parçacığı `gst_adaptive_demux2_stream_wait_prepared` içinde sonsuza dek bekliyor, kapatma `gst_pad_set_active`
    /// içinde ona takılıyor → hat (ağ, çözücü, iş parçacıkları) hiç kapanmıyor. Tetikleyen: önizlemede 0,1 sn'lik
    /// geçişler, hızlı kanal değişimi; üstüne aracı (vekil) ve veri yolu iş parçacığı hattan ÖNCE kapanıyordu.
    /// Sıra: 1) veri yolu iş parçacığı biter (artık başka iş parçacığı durum değiştirmez), 2) süren durum geçişi
    /// biter (sessiz; ayrıştırıcı kurulmuş, akış hazır olur), 3) Null, 4) aracı EN SON kapanır (Null sırasında
    /// liste istekleri yanıtsız kalmaz).
    fn hatti_kapat(playbin: gst::Element, veri_yolu_is: Option<std::thread::JoinHandle<()>>, vekil: Option<super::vekil::Vekil>, ad: &'static str) {
        let bas = std::time::Instant::now();
        if let Some(j) = veri_yolu_is {
            let _ = j.join();
        }
        // Hat zaten oynuyorsa açılış yarışı geçmiştir. O sırada yalnızca tampon beklemesi (Playing → Paused) sürüyor olabilir;
        // veri gelmediği için o geçiş bitmez ve kapanış boşuna 8 sn beklerdi.
        let (_, su_an, _) = playbin.state(gst::ClockTime::ZERO);
        let bekleme = if su_an == gst::State::Playing { gst::ClockTime::ZERO } else { gst::ClockTime::from_seconds(KAPATMA_HAZIRLIK_BEKLEME_SN) };
        let (sonuc, simdiki, bekleyen) = playbin.state(bekleme);
        let hazirlik_ms = bas.elapsed().as_millis();
        if su_an != gst::State::Playing && bekleyen != gst::State::VoidPending && sonuc.is_ok() {
            // Süre doldu ve geçiş hâlâ sürüyor (ağ takılmış): yine kapatılır, iz bırakılır
            tracing::warn!("{ad} kapatılıyor: durum geçişi {KAPATMA_HAZIRLIK_BEKLEME_SN} sn'de bitmedi ({simdiki:?} → {bekleyen:?})");
        }
        let _ = playbin.set_state(gst::State::Null);
        drop(playbin);
        drop(vekil);
        CANLI_HAT.fetch_sub(1, Ordering::Relaxed);
        let toplam = bas.elapsed().as_millis();
        if toplam > 1500 {
            tracing::info!("{ad} kapandı: {toplam} ms (hazırlık beklemesi {hazirlik_ms} ms)");
        } else {
            tracing::debug!("{ad} kapandı: {toplam} ms (hazırlık beklemesi {hazirlik_ms} ms)");
        }
    }

    /// Kaliteyi kilitle: ayrıştırıcı yalnızca bu bit hızındaki varyantı seçer (bant genişliği ölçümüne göre
    /// otomatik düşürme yok). `None` = sınır yok (liste henüz bilinmiyor). Çalışırken değiştirilince
    /// hlsdemux2 bir sonraki parçadan itibaren yeni varyanta geçer; oynatıcı yeniden açılmaz.
    fn kilit_uygula(e: &gst::Element, bant: Option<u64>) {
        // ±%5 pay: Kick, kaynak kalitenin BANDWIDTH değerini istekten isteğe biraz değiştiriyor (ölçülen en çok %0,9). Birebir
        // kilitte değer düşük gelince uygun varyant kalmıyor, yayın "Could not find an initial variant" ile açılamıyordu.
        let sinirla = |b: u64| b.min(u32::MAX as u64) as u32;
        let (alt, ust, oran) = match bant {
            Some(b) => (sinirla(b / 100 * 95), sinirla(b / 100 * 105), 1.0f32),
            None => (0, 0, 0.8),
        };
        for (ad, sinir) in [("min-bitrate", alt), ("max-bitrate", ust), ("connection-bitrate", ust), ("start-bitrate", ust)] {
            if e.find_property(ad).is_some() {
                e.set_property(ad, sinir);
            }
        }
        if e.find_property("bandwidth-target-ratio").is_some() {
            e.set_property("bandwidth-target-ratio", oran);
        }
    }

    /// GPU'da renk dönüştürme + ölçekleme için D3D12 bileşenleri var mı (Windows; RUSTKICKET_TEST_CPU_DONUSTUR ile kapatılır)
    fn gpu_donusturme_var() -> bool {
        static VAR: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *VAR.get_or_init(|| {
            let var = cfg!(windows)
                && std::env::var_os("RUSTKICKET_TEST_CPU_DONUSTUR").is_none()
                && ["d3d12upload", "d3d12convert", "d3d12download"].iter().all(|e| gst::ElementFactory::find(e).is_some());
            tracing::info!("video dönüştürme: {}", if var { "GPU (D3D12)" } else { "işlemci (videoconvertscale)" });
            var
        })
    }

    /// Ölçek süzgecinin biçimi. GPU yolunda kare GPU belleğinde (D3D12) RGBA'ya çevrilip küçültülür.
    fn olcek_caps(genislik: u32, gpu: bool) -> gst::Caps {
        let b = gst::Caps::builder("video/x-raw").field("format", "RGBA").field("pixel-aspect-ratio", gst::Fraction::new(1, 1)).field("width", genislik as i32);
        if gpu {
            b.features(["memory:D3D12Memory"]).build()
        } else {
            b.build()
        }
    }

    /// Görüntü hattı → appsink → egui dokusu için RGBA kare (ekrandaki genişlikte).
    /// GPU yolu (Windows, D3D12): çözücünün GPU'daki karesi orada RGBA'ya çevrilip ekran boyutuna küçültülür, işlemciye
    /// yalnızca küçük RGBA kare indirilir. Önceden çözülen tam boyutlu kare (1080p NV12) her karede işlemci belleğine
    /// indirilip videoconvertscale ile TEK iş parçacığında dönüştürülüyordu (videonun asıl işlemci yükü).
    /// D3D12 yoksa ya da hat kurulamazsa işlemci yolu (videoconvertscale) kullanılır.
    fn goruntu_hatti(
        ctx: &egui::Context,
        playbin: &gst::Element,
        genislik: u32,
        kare: Arc<Mutex<Option<Arc<egui::ColorImage>>>>,
        sayac: Arc<AtomicU64>,
        (gorunur, pencere): (Arc<AtomicBool>, Arc<Mutex<egui::ViewportId>>),
        (isik, isik_gerekli, kesme): (Arc<Mutex<Option<egui::ColorImage>>>, Arc<AtomicBool>, Arc<AtomicU64>),
    ) -> Result<(gst::Element, bool), String> {
        let w = genislik.max(160);
        let gpu_tanimi = format!(
            "d3d12upload ! d3d12convert ! capsfilter name=olcek caps=\"video/x-raw(memory:D3D12Memory),format=RGBA,pixel-aspect-ratio=1/1,width={w}\" ! d3d12download ! video/x-raw,format=RGBA ! appsink name=hedef"
        );
        let cekirdek = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(2).clamp(1, 4);
        let cpu_tanimi = format!(
            "videoconvertscale n-threads={cekirdek} ! capsfilter name=olcek caps=video/x-raw,format=RGBA,pixel-aspect-ratio=1/1,width={w} ! appsink name=hedef"
        );
        let (bin, gpu) = match gpu_donusturme_var().then(|| gst::parse::bin_from_description(&gpu_tanimi, true)) {
            Some(Ok(b)) => (b, true),
            hata => {
                if let Some(Err(e)) = hata {
                    tracing::warn!("GPU görüntü hattı kurulamadı, işlemci yolu: {e}");
                }
                (gst::parse::bin_from_description(&cpu_tanimi, true).map_err(|e| e.to_string())?, false)
            }
        };
        let olcek = bin.by_name("olcek").ok_or("capsfilter oluşturulamadı")?;
        let hedef = bin.by_name("hedef").and_then(|e| e.downcast::<gst_app::AppSink>().ok()).ok_or("appsink oluşturulamadı")?;
        hedef.set_max_buffers(1);
        hedef.set_drop(true);

        let kare2 = kare;
        let ctx2 = ctx.clone();
        let mut ortam = super::ortam::Isik::default();
        let mut havuz = super::kare::KareHavuzu::default();
        hedef.set_callbacks(
            gst_app::AppSinkCallbacks::builder()
                .new_sample(move |s| {
                    let ornek = s.pull_sample().map_err(|_| gst::FlowError::Eos)?;
                    // Hızlı açılışta atlanan bölümden, süzgeçten önce çıkışa ulaşmış ilk kare: gösterilmez, sayılmaz (yoksa
                    // yayın birkaç saniye eski, donuk bir kareyle "açılmış" görünürdü)
                    let sinir = kesme.load(Ordering::Relaxed);
                    if sinir > 1 {
                        let pts = ornek.buffer().and_then(|b| b.pts());
                        let saat = ornek.segment().and_then(|b| b.downcast_ref::<gst::ClockTime>()?.to_running_time(pts));
                        if saat.is_some_and(|t| t.nseconds() < sinir) {
                            return Ok(gst::FlowSuccess::Ok);
                        }
                    }
                    // Akışın canlı olduğu (donma bekçisi) kare sayacından anlaşılır: pencere gizliyken kare hiç
                    // işlenmese de sayılır
                    sayac.fetch_add(1, Ordering::Relaxed);
                    if !gorunur.load(Ordering::Relaxed) {
                        // Pencere küçültülmüş/gizli: kare ekrana yüklenmeyecek. Piksel kopyası (kare başına ekran
                        // genişliğinde birkaç MB) ve arayüzü saniyede 60 kez uyandırma boşuna olurdu. Ses ve
                        // çözme sürer; pencere açılınca bir sonraki kare (≤ 1/30 sn) hemen gösterilir.
                        havuz.bosalt();
                        return Ok(gst::FlowSuccess::Ok);
                    }
                    let tampon = ornek.buffer().ok_or(gst::FlowError::Error)?;
                    let caps = ornek.caps().ok_or(gst::FlowError::Error)?;
                    let bilgi = gst_video::VideoInfo::from_caps(caps).map_err(|_| gst::FlowError::Error)?;
                    let cerceve = gst_video::VideoFrameRef::from_buffer_ref_readable(tampon, &bilgi).map_err(|_| gst::FlowError::Error)?;
                    let (w, h) = (bilgi.width() as usize, bilgi.height() as usize);
                    let adim = cerceve.plane_stride()[0] as usize;
                    let veri = cerceve.plane_data(0).map_err(|_| gst::FlowError::Error)?;
                    // Video opaktır (alfa=255): ön-çarpımlı ve çarpımsız aynıdır, doğrudan kopyalanır
                    let img = havuz.doldur([w, h], adim, veri, || drop(kare2.lock().map(|mut k| k.take()))).ok_or(gst::FlowError::Error)?;
                    crate::app::test_kancasi::uretilen_kare();
                    // Sinematik ışık burada, GStreamer iş parçacığında hesaplanır (arayüz yalnızca küçük dokuyu yükler)
                    if isik_gerekli.load(Ordering::Relaxed) {
                        if let (Some(i), Ok(mut hedef)) = (ortam.guncelle(&img), isik.lock()) {
                            *hedef = Some(i);
                        }
                    }
                    if let Ok(mut k) = kare2.lock() {
                        *k = Some(img);
                    }
                    // Hemen çizim, ama `request_repaint()` DEĞİL: egui sıfır gecikmeli her isteğe "yerleşsin diye"
                    // İKİNCİ bir kare ekler → 60 kare/sn videoda arayüz ~110 kez çiziliyordu (ölçüldü). 1 ns gecikme
                    // o fazladan kareyi istemez; eframe isteği işlerken süre çoktan dolduğu için çizim beklemeden
                    // başlar. (1 ms gibi gerçek bir gecikme Windows zamanlayıcısı yüzünden ~15 ms bekletip kare
                    // kaçırıyordu: 60 karenin ~48'i gösteriliyordu.)
                    let hedef = *pencere.lock().unwrap_or_else(|e| e.into_inner());
                    ctx2.request_repaint_after_for(std::time::Duration::from_nanos(1), hedef);
                    Ok(gst::FlowSuccess::Ok)
                })
                .build(),
        );
        playbin.set_property("video-sink", &bin);
        Ok((olcek, gpu))
    }

    /// Yayındaki ses izlerinin kimlikleri
    fn ses_izleri(c: &gst::StreamCollection) -> Vec<gst::glib::GString> {
        c.iter().filter(|a| a.stream_type().contains(gst::StreamType::AUDIO)).filter_map(|a| a.stream_id()).collect()
    }

    /// Hatta yalnızca ses izlerini seç: görüntü çözülmez. false: ses izi yok ya da istek reddedildi (seçim değişmez).
    fn yalniz_sesi_sec(playbin: &gst::Element, c: &gst::StreamCollection) -> bool {
        let ses = ses_izleri(c);
        !ses.is_empty() && playbin.send_event(gst::event::SelectStreams::new(ses.iter().map(|s| s.as_str())))
    }

    impl Oynatici {
        /// `yalniz_ses`: SES MODU — görüntü hattı hiç kurulmaz (çözücü, renk dönüştürme, ölçekleme, doku yükleme
        /// yok); playbin yalnızca sesi çözer. Çağıran ayrıca yalnızca-ses varyantına kilitler (görüntü indirilmez).
        #[allow(clippy::too_many_arguments)]
        pub fn baslat(
            ctx: egui::Context,
            uri: &str,
            ses: f64,
            sessiz: bool,
            genislik: u32,
            bant: Option<u64>,
            yalniz_ses: bool,
            gmod: super::GecikmeModu,
        ) -> Result<Oynatici, String> {
            Self::kur(ctx, uri, ses, sessiz, genislik, bant, yalniz_ses, gmod, false)
        }

        /// Gözat kartı ÖNİZLEMESİ: ana oynatıcıdan tamamen ayrı hat (kendi karesi, olayları, aracısı). Kararlı
        /// mod (aracı altyazı izlerini çıkarır — yoksa açılış altyazıyı beklerdi), kalite tavanı ~480p, küçük
        /// tampon (1,5 sn'de oynamaya başlar, en çok 5 sn indirir), kalite listesi beklenmez.
        pub fn onizleme(ctx: egui::Context, uri: &str, ses: f64, sessiz: bool, genislik: u32) -> Result<Oynatici, String> {
            Self::kur(ctx, uri, ses, sessiz, genislik, None, false, super::GecikmeModu { dusuk: false, kademe: 0 }, true)
        }

        #[allow(clippy::too_many_arguments)]
        fn kur(
            ctx: egui::Context,
            uri: &str,
            ses: f64,
            sessiz: bool,
            genislik: u32,
            bant: Option<u64>,
            yalniz_ses: bool,
            gmod: super::GecikmeModu,
            onizleme: bool,
        ) -> Result<Oynatici, String> {
            hazir_mi()?;
            // GStreamer listeyi yerel aracıdan alır (parçalar yine doğrudan Kick'ten iner). Düşük gecikmede liste canlı uca
            // göre düzenlenir; kararlıda aynen geçirilir (yalnızca altyazı izleri çıkarılır ve gecikme ölçülür).
            let vekil = match super::vekil::Vekil::baslat(uri, gmod.kademe, gmod.dusuk) {
                Ok(v) => Some(v),
                Err(e) => {
                    tracing::warn!("liste aracısı başlatılamadı, kararlı modla doğrudan oynatılıyor: {e}");
                    None
                }
            };
            let dusuk = gmod.dusuk && vekil.is_some();
            let uri = vekil.as_ref().map(|v| v.master_adres.clone()).unwrap_or_else(|| uri.to_string());
            if !onizleme {
                tracing::info!("oynatma modu: {}", if dusuk { format!("düşük gecikme (kademe {})", gmod.kademe) } else { "kararlı".into() });
            }
            let playbin = gst::ElementFactory::make("playbin3").property("uri", &uri).build().map_err(|e| e.to_string())?;
            let kare: Arc<Mutex<Option<Arc<egui::ColorImage>>>> = Arc::new(Mutex::new(None));
            let kare_sayaci = Arc::new(AtomicU64::new(0));
            let goruntu_gerekli = Arc::new(AtomicBool::new(true));
            let pencere = Arc::new(Mutex::new(egui::ViewportId::ROOT));
            let isik: Arc<Mutex<Option<egui::ColorImage>>> = Arc::new(Mutex::new(None));
            let isik_gerekli = Arc::new(AtomicBool::new(false));
            let kesme = Arc::new(AtomicU64::new(0));
            let olcek = if yalniz_ses {
                // video/text bayrakları kaldırılır: görüntü akışı seçilmez, çözülmez
                playbin.set_property_from_str("flags", "audio+soft-volume");
                None
            } else {
                // "text" bayrağı KAPALI: bazı yayınların HLS'inde altyazı/metin izi var (ör. Arapça); playbin onu
                // videonun üstüne kendi yazı tipiyle çiziyor ve eksik glifler "06 29" gibi kutucuklar olarak
                // görünüyordu. Metin izi seçilmez, çözülmez, çizilmez (biraz da işlemci tasarrufu).
                playbin.set_property_from_str("flags", "video+audio+soft-volume");
                let isik = (isik.clone(), isik_gerekli.clone(), kesme.clone());
                Some(goruntu_hatti(&ctx, &playbin, genislik, kare.clone(), kare_sayaci.clone(), (goruntu_gerekli.clone(), pencere.clone()), isik)?)
            };
            let (olcek, gpu) = match olcek {
                Some((o, g)) => (Some(o), g),
                None => (None, false),
            };
            // HLS ayrıştırıcının bellek tamponunu küçült (varsayılan 30 sn). Özellik yoksa (eski
            // GStreamer) dokunulmaz. Geri sarma listesi yerel sunucudan geldiğinde tampon daha küçük tutulur.
            let (tampon_ms, esik_ms) = if onizleme { (5_000, 1_500) } else { tampon_suresi_ms(dusuk, gmod.kademe) };
            let demux: Arc<Mutex<Option<gst::glib::WeakRef<gst::Element>>>> = Arc::new(Mutex::new(None));
            let kilit = Arc::new(Mutex::new(bant));
            let (demux2, kilit2) = (demux.clone(), kilit.clone());
            playbin.connect("element-setup", false, move |degerler| {
                if let Some(e) = degerler.get(1).and_then(|d| d.get::<gst::Element>().ok()) {
                    let ad = e.factory().map(|f| f.name().to_string()).unwrap_or_default();
                    // Hangi çözücü/çıkış kullanıldığı tanı için günlüğe (bellek ölçümlerini yorumlamak için)
                    let tur = e.factory().and_then(|f| f.metadata("klass").map(|k| k.to_string())).unwrap_or_default();
                    if (tur.contains("Decoder") || tur.contains("Sink") || ad.starts_with("hlsdemux")) && !onizleme {
                        tracing::info!("video bileşeni: {ad}");
                    }
                    // Yazılım çözücü (donanım çözücü yoksa): her iş parçacığı ayrı kare tamponları tutar;
                    // çekirdek sayısı kadar (ör. 12) yerine 4 iş parçacığı 1080p60 için yeterli ve daha az bellek.
                    if ad.starts_with("avdec_h26") && e.find_property("max-threads").is_some() && std::env::var_os("RUSTKICKET_TEST_TUM_IS").is_none() {
                        let cekirdek = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
                        e.set_property("max-threads", cekirdek.min(4) as i32);
                    }
                    if ad.starts_with("hlsdemux") {
                        if e.find_property("max-buffering-time").is_some() {
                            e.set_property("max-buffering-time", tampon_ms * gst::ClockTime::MSECOND.nseconds());
                        }
                        if e.find_property("high-watermark-time").is_some() {
                            e.set_property("high-watermark-time", esik_ms * gst::ClockTime::MSECOND.nseconds());
                        }
                        // Düşük gecikme: alt eşik de AÇIKÇA. Verilmezse adaptivedemux2 alt eşiği listenin önerdiği eşik
                        // (min(1,5 parça, HOLD-BACK) = Kick'te 6,26 sn) yapar ve üst eşiği de ona yükseltir
                        // (calculate_track_thresholds) → açılışta 6+ sn yükleme, fazladan gecikme.
                        // Önizleme de: alt eşik verilmezse üst eşik ~6 sn'ye yükselir (açılış uzar)
                        if (dusuk || onizleme) && e.find_property("low-watermark-time").is_some() {
                            e.set_property("low-watermark-time", esik_ms * gst::ClockTime::MSECOND.nseconds());
                        }
                        if onizleme {
                            onizleme_siniri_uygula(&e);
                        } else {
                            kilit_uygula(&e, *kilit2.lock().unwrap_or_else(|x| x.into_inner()));
                        }
                        *demux2.lock().unwrap_or_else(|x| x.into_inner()) = Some(e.downgrade());
                    }
                }
                None
            });
            // Windows: WASAPI2 bazı cihazlarda AUDCLNT_E_BUFFER_TOO_LARGE verip yayını durdurabiliyor;
            // DirectSound daha kararlı. Bulunamazsa GStreamer'ın varsayılan ses çıkışı kullanılır.
            #[cfg(windows)]
            if let Ok(ses_cikisi) = gst::ElementFactory::make("directsoundsink").build() {
                playbin.set_property("audio-sink", &ses_cikisi);
            }
            // Ses düzeyi ve sessize alma hattın KENDİ `volume` öğesinde: playbin'in "volume"/"mute" özelliği directsoundsink'inkine
            // bağlanıyor ve o, aynı süreçteki hatlar arasında karışıyor (24 Aralık, ölçüldü): ikinci hat sessiz açılınca ya da eski
            // hat bırakılırken susturulunca çalan hattın sesi de kesiliyor, özellikler doğru görünse bile geri gelmiyordu.
            let ses_ogesi = gst::ElementFactory::make("volume").build().map_err(|e| e.to_string())?;
            ses_ogesi.set_property("volume", ses.clamp(0.0, 1.0));
            ses_ogesi.set_property("mute", sessiz);
            playbin.set_property("audio-filter", &ses_ogesi);
            // Hızlı açılış: yalnızca düşük gecikmede (kararlı mod zaten hazır parçalardan başlar)
            let hizli = dusuk && super::vekil::hizli_acilis();
            if hizli {
                let goruntu = (!yalniz_ses).then(|| playbin.property::<Option<gst::Element>>("video-sink")).flatten();
                for pad in [Some(&ses_ogesi), goruntu.as_ref()].into_iter().flatten().filter_map(|e| e.static_pad("sink")) {
                    atlama_suzgeci(&pad, kesme.clone());
                }
            }
            let demux3 = demux.clone();
            let vekil_durumu = vekil.as_ref().map(|v| v.durum.clone());

            let (gonder, olaylar) = mpsc::channel();
            let dur = Arc::new(AtomicBool::new(false));
            let veri_yolu = playbin.bus().ok_or("GStreamer veri yolu yok")?;
            let dur2 = dur.clone();
            let kullanici_durdu = Arc::new(AtomicBool::new(false));
            let kd2 = kullanici_durdu.clone();
            let pb2 = playbin.downgrade();
            let mut tampon_duraklatti = false;
            let birikmis_bekleme = Arc::new(std::sync::atomic::AtomicU64::new(0));
            let bb2 = birikmis_bekleme.clone();
            // İlk dolum (açılış) gecikme sayılmaz; yalnızca oynatma başladıktan sonraki beklemeler
            let mut ilk_dolum_bitti = false;
            let mut tampon_baslangic = std::time::Instant::now();
            let yeniden_tampon = Arc::new(std::sync::atomic::AtomicU32::new(0));
            let yt2 = yeniden_tampon.clone();
            let izler: Arc<Mutex<Option<gst::StreamCollection>>> = Arc::new(Mutex::new(None));
            let iz_degisimi: Arc<Mutex<Option<std::time::Instant>>> = Arc::new(Mutex::new(None));
            let (izler2, iz_degisimi2) = (izler.clone(), iz_degisimi.clone());
            let mut ertelenen: Option<i32> = None;
            let mut esik_yukseldi = false;
            let (mut hiz_olculdu, mut hiz_baslangic) = (yalniz_ses, None::<(std::time::Instant, f64)>);
            // Ses modu: görüntü izini bırakma isteği bekliyor mu, en son ne zaman denendi
            let (mut ses_secilecek, mut ses_denemesi) = (false, None::<std::time::Instant>);
            let veri_yolu_is = std::thread::Builder::new()
                .name(if onizleme { "rustkicket-onizleme-bus" } else { "rustkicket-video-bus" }.into())
                .spawn(move || {
                    let gonder = |o: VideoOlayi| {
                        let _ = gonder.send(o);
                        crate::arkaplan::uyandir(&ctx);
                    };
                    let demux_al = || demux3.lock().unwrap_or_else(|x| x.into_inner()).as_ref().and_then(|w| w.upgrade());
                    let plan_al = || vekil_durumu.as_ref().and_then(|v| *v.acilis.lock().unwrap_or_else(|x| x.into_inner()));
                    let tampon_gunlugu = std::env::var_os("RUSTKICKET_TEST_TAMPON_GUNLUK").is_some();
                    while !dur2.load(Ordering::Relaxed) {
                        let msg = veri_yolu.timed_pop(gst::ClockTime::from_mseconds(250));
                        // Güvenlik: tampon %100'e hiç ulaşmazsa sonsuza dek beklemesin
                        if tampon_duraklatti && tampon_baslangic.elapsed() > std::time::Duration::from_secs(TAMPON_EN_FAZLA_SN) {
                            tampon_duraklatti = false;
                            if ilk_dolum_bitti {
                                bb2.fetch_add(tampon_baslangic.elapsed().as_millis() as u64, Ordering::Relaxed);
                            } else if let (true, Some(pb)) = (hizli, pb2.upgrade()) {
                                hizli_acilisi_bitir(&pb, demux_al(), plan_al(), esik_ms, &kesme, &dur2);
                            }
                            ilk_dolum_bitti = true;
                            if let (Some(pb), false) = (pb2.upgrade(), kd2.load(Ordering::Relaxed)) {
                                tracing::debug!("tampon beklemesi zaman aşımı; oynatma sürdürülüyor");
                                let _ = pb.set_state(gst::State::Playing);
                            }
                        }
                        // Ses moduna geçilirken ayrıştırıcı izleri değiştirir ve tampon doluyken birkaç ms "%0" bildirir. Buna
                        // uyup durmak sesi kesiyordu: geçişte boş tampon bildirimi bekletilir, süre bitince hâlâ geçerliyse uyulur
                        let iz_degisiyor = iz_degisimi2.lock().unwrap_or_else(|x| x.into_inner()).is_some_and(|t| t.elapsed() < IZ_DEGISIM_SURESI);
                        let mut yuzde = if iz_degisiyor { None } else { ertelenen.take() };
                        use gst::MessageView;
                        match msg.as_ref().map(|m| m.view()) {
                            None => {}
                            Some(MessageView::Error(e)) => {
                                tracing::warn!("video hatası: {} ({:?})", e.error(), e.debug());
                                gonder(VideoOlayi::Hata(e.error().to_string()));
                            }
                            Some(MessageView::Eos(_)) => gonder(VideoOlayi::Bitti),
                            Some(MessageView::StreamCollection(c)) => {
                                let c = c.stream_collection();
                                ses_secilecek = yalniz_ses;
                                *izler2.lock().unwrap_or_else(|x| x.into_inner()) = Some(c);
                                gonder(VideoOlayi::Akis);
                            }
                            // Hattın gerçekte seçtiği izler: görüntü hâlâ seçiliyse istek yinelenir
                            Some(MessageView::StreamsSelected(s)) if yalniz_ses => {
                                ses_secilecek = s.streams().any(|a| a.stream_type().contains(gst::StreamType::VIDEO));
                            }
                            Some(MessageView::Buffering(b)) => yuzde = Some(b.percent()),
                            Some(MessageView::StateChanged(d))
                                if d.current() == gst::State::Playing && d.src().is_some_and(|k| k.downcast_ref::<gst::Pipeline>().is_some()) =>
                            {
                                gonder(VideoOlayi::Calisiyor)
                            }
                            Some(_) => {}
                        }
                        // Ses modunda açılış: "flags" görüntüyü yalnızca ÇIKIŞA bağlamaz, playbin3 yine de çözer (ekran kartı boşuna
                        // çalışırdı). İzler belli olur olmaz yalnız ses seçilir. Hat o an isteği geri çevirebilir: yeniden denenir.
                        if ses_secilecek && ses_denemesi.is_none_or(|t| t.elapsed() >= SES_SECIM_ARALIGI) {
                            ses_denemesi = Some(std::time::Instant::now());
                            let c = izler2.lock().unwrap_or_else(|x| x.into_inner()).clone();
                            if let (Some(pb), Some(c)) = (pb2.upgrade(), c) {
                                ses_secilecek = !yalniz_sesi_sec(&pb, &c);
                            }
                        }
                        // Ağdan gelen veri bitince oynatmayı tampon dolana kadar beklet: aksi halde görüntü takılır, ses kopar ve
                        // senkron bozulur (GStreamer'ın önerdiği yöntem).
                        let Some(yuzde) = yuzde else { continue };
                        // Hızlı açılışta indirme eşikte durmaz: önden istenen parçanın ardından üretilmekte olan da hemen insin
                        if hizli && !esik_yukseldi && !ilk_dolum_bitti {
                            if let (Some(d), true) = (demux_al(), plan_al().is_some_and(|p| p.on_parca > 0)) {
                                esik_yukseldi = true;
                                d.set_property("high-watermark-time", tampon_ms * gst::ClockTime::MSECOND.nseconds());
                            }
                        }
                        // Bağlantı hızı, açılışta hazır veri inerken tamponun dolma hızından öğrenilir (sonraki açılışın yolu için)
                        let olculecek = vekil_durumu.as_ref().filter(|_| !hiz_olculdu).zip(if hiz_olculdu { None } else { demux_al() });
                        if let Some((v, d)) = olculecek {
                            let seviye = tampon_seviyesi(&d);
                            let (t0, s0) = *hiz_baslangic.get_or_insert_with(|| (std::time::Instant::now(), seviye));
                            let yeterli_yas = OLCUM_VERISI_SN + 2.0 * ISLEME_PAYI_SN;
                            let hazir_veri_var = !dusuk || plan_al().is_some_and(|p| p.on_parca > 0 || p.yas.is_some_and(|y| y > yeterli_yas));
                            if seviye - s0 >= OLCUM_VERISI_SN && t0.elapsed() >= OLCUM_SURESI {
                                hiz_olculdu = true;
                                let bit_hizi = *v.bit_hizi.lock().unwrap_or_else(|x| x.into_inner());
                                if let Some(b) = bit_hizi.filter(|_| hazir_veri_var) {
                                    super::vekil::baglanti_hizi_yaz((seviye - s0) * b / t0.elapsed().as_secs_f64(), onizleme);
                                }
                            }
                        }
                        if tampon_gunlugu {
                            tracing::info!(
                                "test-tampon {yuzde} duraklatti={tampon_duraklatti} ilk={ilk_dolum_bitti} iz_degisiyor={iz_degisiyor} t={:.1}",
                                tampon_baslangic.elapsed().as_secs_f32()
                            );
                        }
                        // Kararlı: %100'ün altında dur, %100'de devam (önceki davranış). Düşük gecikme: canlı uca yakın oynarken yüzde
                        // doğal olarak %100'ün biraz altında gidip gelir; orada durmak hem mini takılma hem fazladan gecikme demek →
                        // yalnızca neredeyse boşken durulur, tam eşikte (GStreamer önerisi: 1,5 parça, canlı başlangıç mesafesini
                        // aşmaz) devam edilir. %20 (3 sn eşikte ~0,6 sn): tamamen kurumadan durmak, kod çözücü aç kalıp görüntü/ses
                        // kesik kesik oynamasından (5 Aralık raporundaki "ciddi takılma") iyidir.
                        // Önizleme de küçük tamponla oynar: düşük gecikmenin eşikleri
                        let (dur_alti, devam) = if dusuk || onizleme { (20, 100) } else { (100, 100) };
                        if iz_degisiyor && !tampon_duraklatti && yuzde < devam {
                            ertelenen = Some(yuzde);
                            continue;
                        }
                        ertelenen = None;
                        if let Some(pb) = pb2.upgrade() {
                            if yuzde < dur_alti && !tampon_duraklatti && !kd2.load(Ordering::Relaxed) {
                                tampon_duraklatti = true;
                                tampon_baslangic = std::time::Instant::now();
                                if ilk_dolum_bitti {
                                    yt2.fetch_add(1, Ordering::Relaxed);
                                }
                                let _ = pb.set_state(gst::State::Paused);
                                tracing::debug!("tampon boşaldı, bekleniyor");
                            } else if yuzde >= devam && tampon_duraklatti {
                                tampon_duraklatti = false;
                                if ilk_dolum_bitti {
                                    bb2.fetch_add(tampon_baslangic.elapsed().as_millis() as u64, Ordering::Relaxed);
                                } else if hizli {
                                    hizli_acilisi_bitir(&pb, demux_al(), plan_al(), esik_ms, &kesme, &dur2);
                                }
                                if !kd2.load(Ordering::Relaxed) {
                                    let _ = pb.set_state(gst::State::Playing);
                                }
                            }
                        }
                        if yuzde >= 100 {
                            if hizli && !ilk_dolum_bitti && kesme.load(Ordering::Relaxed) == 0 {
                                // Hat hiç duraklatılmadan doldu: atlanacak an geçti, yalnızca açılış ayarları kapatılır
                                hizli_acilisi_bitir_atlamadan(demux_al(), esik_ms, &kesme);
                            }
                            ilk_dolum_bitti = true;
                        }
                        gonder(VideoOlayi::Tampon(yuzde));
                    }
                })
                .map_err(|e| e.to_string())?;

            if playbin.set_state(gst::State::Playing).is_err() {
                // Veri yolu iş parçacığı ve hat açık kalmasın
                dur.store(true, Ordering::Relaxed);
                let _ = veri_yolu_is.join();
                let _ = playbin.set_state(gst::State::Null);
                return Err("oynatma başlatılamadı".to_string());
            }
            CANLI_HAT.fetch_add(1, Ordering::Relaxed);
            let ad = if onizleme { "önizleme hattı" } else { "video hattı" };
            Ok(Oynatici {
                playbin,
                ses_ogesi,
                olcek,
                gpu,
                genislik,
                kare,
                isik,
                isik_gerekli,
                olaylar,
                kare_sayaci,
                goruntu_gerekli,
                pencere,
                dur,
                kullanici_durdu,
                demux,
                kilit,
                birikmis_bekleme,
                vekil,
                dusuk,
                yeniden_tampon,
                izler,
                iz_degisimi,
                veri_yolu_is: Some(veri_yolu_is),
                ad,
            })
        }

        pub fn ses_ayarla(&self, ses: f64, sessiz: bool) {
            self.ses_ogesi.set_property("volume", ses.clamp(0.0, 1.0));
            self.ses_ogesi.set_property("mute", sessiz);
        }

        /// Pencere görünür mü: değilse kareler dönüştürülüp arayüze gönderilmez (ses ve çözme sürer)
        pub fn goruntu_gerekli(&self, gerekli: bool) {
            self.goruntu_gerekli.store(gerekli, Ordering::Relaxed);
        }

        /// Kareler hangi pencerede çiziliyor (yalnızca o uyandırılır)
        pub fn pencere_ayarla(&self, p: egui::ViewportId) {
            *self.pencere.lock().unwrap_or_else(|e| e.into_inner()) = p;
        }

        /// Sinematik ışık hesaplansın mı (kapalıyken kare başına hiç ek iş yok)
        pub fn isik_gerekli(&self, gerekli: bool) {
            self.isik_gerekli.store(gerekli, Ordering::Relaxed);
        }

        /// Şimdiye kadar gelen kare sayısı: değiştiyse görüntü akıyor (pencere gizliyken de artar)
        pub fn kare_sayisi(&self) -> u64 {
            self.kare_sayaci.load(Ordering::Relaxed)
        }

        /// Çözülen karenin genişliği (yükseklik en-boy oranına göre otomatik)
        pub fn genislik_ayarla(&mut self, w: u32) {
            let w = w.clamp(160, 3840);
            if w == self.genislik {
                return;
            }
            self.genislik = w;
            tracing::info!("video çözme genişliği: {w} px");
            let caps = olcek_caps(w, self.gpu);
            if let Some(o) = &self.olcek {
                o.set_property("caps", &caps);
            }
        }

        pub fn genislik(&self) -> u32 {
            self.genislik
        }

        /// Kaliteyi oynatıcıyı yeniden açmadan değiştir (bkz. `kilit_uygula`). Tampondaki parçalar
        /// (birkaç saniye) eski kalitede oynar, sonra görüntü kesilmeden yeni kaliteye geçilir.
        /// (Boşaltmalı atlama denendi: canlı HLS'te etkisiz kaldı, gerçek Kick'te riskli → kullanılmıyor.)
        pub fn kalite_kilitle(&self, bant: Option<u64>) {
            *self.kilit.lock().unwrap_or_else(|x| x.into_inner()) = bant;
            let Some(e) = self.demux.lock().unwrap_or_else(|x| x.into_inner()).as_ref().and_then(|w| w.upgrade()) else { return };
            kilit_uygula(&e, bant);
            tracing::info!("kalite kilidi: {}", bant.map(|b| format!("{} kbit/sn", b / 1000)).unwrap_or_else(|| "yok".into()));
        }

        /// SES MODUNA GEÇ, oynatıcıyı yeniden açmadan: görüntü izi bırakılır (çözücüye artık veri gitmez), ses
        /// aynı bağlantı ve tampondan kesilmeden sürer; ayrıştırıcı bir sonraki parçadan itibaren `bant` varyantını
        /// indirir. Oynayan hatta çağrılır (açılış bitmiş olmalı). false: izler bilinmiyor ya da istek reddedildi.
        ///
        /// TEK YÖNLÜDÜR. Aynı yöntemle görüntüyü geri eklemek denendi (22 Aralık, GStreamer 1.28.9, gerçek Kick): 3 denemenin
        /// 2'sinde hat 1,5 sn sonra tamamen duruyor (ses de). Görüntüye dönüş yeni hatla yapılır (`Uygulama::ses_modu_ayarla`).
        pub fn sese_gec(&self, bant: Option<u64>) -> bool {
            let Some(c) = self.izler.lock().unwrap_or_else(|x| x.into_inner()).clone() else { return false };
            if ses_izleri(&c).is_empty() {
                return false;
            }
            self.goruntu_gerekli(false);
            *self.iz_degisimi.lock().unwrap_or_else(|x| x.into_inner()) = Some(std::time::Instant::now());
            if !yalniz_sesi_sec(&self.playbin, &c) {
                return false;
            }
            self.kalite_kilitle(bant);
            true
        }

        pub fn duraklat(&self) {
            self.kullanici_durdu.store(true, Ordering::Relaxed);
            let _ = self.playbin.set_state(gst::State::Paused);
        }

        /// Açılıştan beri tampon beklemesiyle canlıdan geri kalınan tahmini süre
        pub fn canlidan_geride(&self) -> std::time::Duration {
            std::time::Duration::from_millis(self.birikmis_bekleme.load(Ordering::Relaxed))
        }

        /// Düşük gecikme modunda mı (aracı çalışıyor)
        pub fn dusuk_gecikme(&self) -> bool {
            self.dusuk
        }

        /// GERÇEK canlı gecikme (sn): şimdiki saat − oynayan karenin yayın saati. Yayın saati, Kick listesindeki
        /// `EXT-X-PROGRAM-DATE-TIME` + oynatma konumundan bulunur (GStreamer akış zamanını ilk sunulan listenin ilk
        /// parçasından 0 başlatır). Liste saat içermiyorsa ya da aracı çalışmıyorsa None. İki modda da ölçülür.
        pub fn gecikme_sn(&self) -> Option<f64> {
            let v = self.vekil.as_ref()?;
            let pdt = (*v.durum.ilk_pdt.lock().unwrap_or_else(|e| e.into_inner()))?;
            let konum = self.playbin.query_position::<gst::ClockTime>()?.seconds_f64();
            // Kick sunucusunun saatiyle (bilgisayar saati kaymışsa düzeltilir). X-SERVER-TIME listenin üretildiği an;
            // liste bir parça süresine kadar eski gelebildiği için fark hep biraz negatif görünür. Yalnızca bununla
            // açıklanamayan farklar (bilgisayar saati geride ya da 10 sn'den fazla ileride) gerçek kayma sayılır.
            let ham = (*v.durum.saat_farki.lock().unwrap_or_else(|e| e.into_inner())).unwrap_or(0.0);
            let fark = if ham > 0.5 || ham < -10.0 { ham } else { 0.0 };
            let simdi = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs_f64() + fark;
            let g = simdi - (pdt + konum);
            // Saat kayması/ölçüm hatası: makul aralık dışı değerler gösterilmez
            (-2.0..120.0).contains(&g).then_some(g.max(0.0))
        }

        /// İlk dolumdan sonra kaç kez tampon beklendi
        pub fn yeniden_tampon_sayisi(&self) -> u32 {
            self.yeniden_tampon.load(Ordering::Relaxed)
        }

        /// Tampon kademesini değiştir: oynatmaya devam eşiği hemen değişir (sonraki takılmada daha çok veri beklenir;
        /// oynatıcı yeniden açılmaz), canlıya atlamada bırakılan pay da bu
        pub fn kademe_ayarla(&self, kademe: u32) {
            if let Some(v) = self.vekil.as_ref().filter(|_| self.dusuk) {
                v.durum.kademe.store(kademe.min(3), Ordering::Relaxed);
                let esik = (super::vekil::kademe_tamponu(kademe) * 1e9) as u64;
                if let Some(d) = self.demux.lock().unwrap_or_else(|x| x.into_inner()).as_ref().and_then(|w| w.upgrade()) {
                    for ad in ["low-watermark-time", "high-watermark-time"] {
                        if d.find_property(ad).is_some() {
                            d.set_property(ad, esik);
                        }
                    }
                }
            }
        }

        /// Oynatıcıyı yeniden kurmadan canlı uca yaklaş: ayrıştırıcının canlı penceresinde, uçtan `kenar` parça
        /// gerisine atlanır (anahtar kareye). Başarısızsa false (çağıran oynatıcıyı yeniden açabilir).
        pub fn canliya_atla(&self, fazla_sn: Option<f64>) -> bool {
            let Some(v) = self.vekil.as_ref().filter(|_| self.dusuk) else { return false };
            let ort = (*v.durum.ort_parca.lock().unwrap_or_else(|e| e.into_inner())).unwrap_or(2.0).max(0.5);
            // Aranabilir aralığın sonu PREFETCH (gelecek) parçalarını da içerir: üretilmekte olanın başına kadar geri
            // gelinir, sonra tampon payı bırakılır (önceki sürüm geleceğe atlamaya çalışıp başarısız oluyordu)
            let gelecek = v.durum.ozellikler.lock().unwrap_or_else(|e| e.into_inner()).as_ref().map_or(0, |o| o.prefetch) as f64 * ort;
            let geri = gelecek + super::vekil::kademe_tamponu(v.durum.kademe.load(Ordering::Relaxed));
            let mut q = gst::query::Seeking::new(gst::Format::Time);
            if !self.playbin.query(&mut q) {
                tracing::info!("canlıya atlama yapılamadı: aranabilirlik sorgusu yanıtsız");
                return false;
            }
            let (aranabilir, bas, son) = q.result();
            let son = match son {
                gst::GenericFormattedValue::Time(Some(t)) => t.seconds_f64(),
                _ => {
                    tracing::info!("canlıya atlama yapılamadı: aralık sonu yok");
                    return false;
                }
            };
            let konum = self.playbin.query_position::<gst::ClockTime>().map(|k| k.seconds_f64()).unwrap_or(0.0);
            // Aralık sonu canlı HLS'te bayat kalabiliyor (Linux 1.24: ilk listenin süresi, konumdan küçük). O durumda
            // hedef, ölçülen gecikmeden bulunur: konum + (gecikme − istenen tampon − gelecek pay yok).
            let hedef = if son > konum + 1.0 {
                (son - geri).max(0.0)
            } else {
                match fazla_sn {
                    Some(f) if f > 1.0 => konum + f,
                    _ => 0.0,
                }
            };
            if !aranabilir || hedef <= konum + 0.5 {
                tracing::info!("canlıya atlama yapılamadı: aranabilir={aranabilir} aralık={bas:?}..{son:.1} konum={konum:.1} hedef={hedef:.1}");
                return false;
            }
            let ok = self
                .playbin
                .seek_simple(gst::SeekFlags::FLUSH | gst::SeekFlags::KEY_UNIT | gst::SeekFlags::SNAP_AFTER, gst::ClockTime::from_nseconds((hedef * 1e9) as u64))
                .is_ok();
            tracing::info!("canlıya atlama: {konum:.1} → {hedef:.1} sn ({})", if ok { "tamam" } else { "başarısız" });
            ok
        }

        /// Yalnızca ölçüm: son çağrıdan beri ses çıkışına giden veride 5 ms'yi aşan boşluk/atlamalar ve görüntü çözücüye giren
        /// parça sayısı
        #[cfg(test)]
        pub fn ses_denetimi(&self) -> (Vec<String>, u64) {
            static BOSLUK: Mutex<Vec<String>> = Mutex::new(Vec::new());
            static COZULEN: AtomicU64 = AtomicU64::new(0);
            static KURULDU: AtomicBool = AtomicBool::new(false);
            if !KURULDU.swap(true, Ordering::Relaxed) {
                let pad = self.playbin.property::<gst::Element>("audio-sink").static_pad("sink").expect("ses çıkışı");
                let beklenen: Mutex<Option<gst::ClockTime>> = Mutex::new(None);
                pad.add_probe(gst::PadProbeType::BUFFER, move |_, b| {
                    if let Some(b) = b.buffer() {
                        let mut beklenen = beklenen.lock().unwrap();
                        if let (Some(p), Some(e)) = (b.pts(), *beklenen) {
                            let fark = p.nseconds() as i64 - e.nseconds() as i64;
                            if fark.abs() > 5_000_000 {
                                BOSLUK.lock().unwrap().push(format!("{p}: {} ms", fark / 1_000_000));
                            }
                        }
                        *beklenen = b.pts().zip(b.duration()).map(|(p, d)| p + d);
                    }
                    gst::PadProbeReturn::Ok
                });
                let bin = self.playbin.downcast_ref::<gst::Bin>().expect("playbin");
                let cozucu = bin.iterate_recurse().into_iter().flatten().find(|e| e.factory().is_some_and(|f| f.name().contains("264dec")));
                cozucu.expect("görüntü çözücü").static_pad("sink").unwrap().add_probe(gst::PadProbeType::BUFFER, |_, _| {
                    COZULEN.fetch_add(1, Ordering::Relaxed);
                    gst::PadProbeReturn::Ok
                });
            }
            (std::mem::take(&mut BOSLUK.lock().unwrap()), COZULEN.swap(0, Ordering::Relaxed))
        }

        /// Yalnızca test: hattaki görüntü çözücülere (varsa) giren parçaları `sayac`ta say. Sık çağrılır: çözücü açılışta
        /// sonradan eklenir. Dönüş: hatta görüntü çözücü var mı.
        #[cfg(test)]
        pub fn goruntu_cozuculeri_say(&self, sayac: &Arc<AtomicU64>) -> bool {
            let bin = self.playbin.downcast_ref::<gst::Bin>().expect("playbin");
            let mut var = false;
            for e in bin.iterate_recurse().into_iter().flatten().filter(|e| e.factory().is_some_and(|f| f.name().contains("264dec"))) {
                var = true;
                let pad = e.static_pad("sink").expect("çözücü girişi");
                // SAFETY: anahtar yalnızca burada ve hep `bool` ile kullanılır
                unsafe {
                    if pad.data::<bool>("sayiliyor").is_none() {
                        pad.set_data("sayiliyor", true);
                        let s = sayac.clone();
                        pad.add_probe(gst::PadProbeType::BUFFER, move |_, _| {
                            s.fetch_add(1, Ordering::Relaxed);
                            gst::PadProbeReturn::Ok
                        });
                    }
                }
            }
            var
        }

        /// Oynatma konumu (saniye, akış zamanı; yalnızca test günlüğü için)
        pub fn konum_sn(&self) -> Option<f64> {
            Some(self.playbin.query_position::<gst::ClockTime>()?.seconds_f64())
        }
    }

    impl Drop for Oynatici {
        fn drop(&mut self) {
            self.dur.store(true, Ordering::Relaxed);
            // Ses HEMEN kesilir (özellik ataması, beklemez): kapatma iş parçacığı Null'a geçene kadar eski hattın sesi
            // yenisiyle (ör. önizlemeden önizlemeye hızlı geçiş) üst üste duyulmasın
            self.ses_ogesi.set_property("mute", true);
            // Hattı kapatmak (ağ bağlantıları, çözücü; açılış anındaysa hazırlığın bitmesi) yüzlerce ms sürebilir:
            // arayüzü bekletmemek için ayrı iş parçacığında, güvenli sırayla kapatılır (bkz. `hatti_kapat`).
            let paket = std::sync::Arc::new(Mutex::new(Some((self.playbin.clone(), self.veri_yolu_is.take(), self.vekil.take()))));
            let ad = self.ad;
            let kapat = move || {
                if let Some((p, j, v)) = paket.lock().unwrap_or_else(|e| e.into_inner()).take() {
                    hatti_kapat(p, j, v, ad);
                }
            };
            if let Err(e) = std::thread::Builder::new().name("video-kapat".into()).spawn(kapat.clone()) {
                tracing::warn!("kapatma iş parçacığı açılamadı ({e}); hat bu iş parçacığında kapatılıyor");
                kapat();
            }
        }
    }
}

#[cfg(not(feature = "video"))]
mod gst_oynatici {
    use super::*;
    pub fn hazir_mi() -> Result<(), String> {
        Err("Bu sürüm video desteği olmadan derlendi.".into())
    }
    pub fn canli_hat_sayisi() -> usize {
        0
    }
    pub fn isit_arkada() {}
    pub fn isindi() -> bool {
        true
    }
    pub fn hazirlik_bitti() -> bool {
        true
    }
    pub fn hazirla_arkada() {}
    pub fn gst_surumu() -> Option<String> {
        None
    }
    pub struct Oynatici {
        pub kare: Arc<Mutex<Option<Arc<egui::ColorImage>>>>,
        pub isik: Arc<Mutex<Option<egui::ColorImage>>>,
        pub olaylar: mpsc::Receiver<VideoOlayi>,
    }
    impl Oynatici {
        #[allow(clippy::too_many_arguments)]
        pub fn baslat(_: egui::Context, _: &str, _: f64, _: bool, _: u32, _: Option<u64>, _: bool, _: super::GecikmeModu) -> Result<Oynatici, String> {
            Err(hazir_mi().unwrap_err())
        }
        pub fn onizleme(_: egui::Context, _: &str, _: f64, _: bool, _: u32) -> Result<Oynatici, String> {
            Err(hazir_mi().unwrap_err())
        }
        pub fn kalite_kilitle(&self, _: Option<u64>) {}
        pub fn sese_gec(&self, _: Option<u64>) -> bool {
            false
        }
        pub fn canlidan_geride(&self) -> std::time::Duration {
            std::time::Duration::ZERO
        }
        pub fn ses_ayarla(&self, _: f64, _: bool) {}
        pub fn goruntu_gerekli(&self, _: bool) {}
        pub fn pencere_ayarla(&self, _: egui::ViewportId) {}
        pub fn isik_gerekli(&self, _: bool) {}
        pub fn kare_sayisi(&self) -> u64 {
            0
        }
        pub fn genislik_ayarla(&mut self, _: u32) {}
        pub fn genislik(&self) -> u32 {
            0
        }
        pub fn duraklat(&self) {}
        pub fn dusuk_gecikme(&self) -> bool {
            false
        }
        pub fn gecikme_sn(&self) -> Option<f64> {
            None
        }
        pub fn yeniden_tampon_sayisi(&self) -> u32 {
            0
        }
        pub fn kademe_ayarla(&self, _: u32) {}
        pub fn canliya_atla(&self, _fazla_sn: Option<f64>) -> bool {
            false
        }
        pub fn konum_sn(&self) -> Option<f64> {
            None
        }
    }
}

pub use gst_oynatici::{canli_hat_sayisi, gst_surumu, hazir_mi, hazirla_arkada, hazirlik_bitti, isindi, isit_arkada, Oynatici};

/// GERÇEK yayında arayüzsüz ölçüm (yalnızca elle çalıştırılır):
/// `RUSTKICKET_OLCUM_URL=<kick master adresi> RUSTKICKET_OLCUM_DUSUK=1 cargo test --release olcum -- --ignored --nocapture`
/// Yazdırır: açılış (ilk kare) süresi, takılmalar, her saniye gerçek gecikme.
#[cfg(all(test, feature = "video"))]
mod olcum {
    use super::*;

    /// Önceki açılışta öğrenilmiş bağlantı hızı: RUSTKICKET_OLCUM_HIZ (Mbit/sn); RUSTKICKET_OLCUM_ZORLA=1 → ayar "Hızlı"
    fn hizi_yukle() {
        if let Some(h) = std::env::var("RUSTKICKET_OLCUM_HIZ").ok().and_then(|v| v.parse::<f64>().ok()) {
            vekil::baglanti_hizi_yaz(h * 1e6, false);
        }
        if std::env::var("RUSTKICKET_OLCUM_ZORLA").is_ok_and(|v| v == "1") {
            vekil::hizli_acilis_ayarla(vekil::HizliAcilis::Acik);
        }
    }

    #[test]
    #[ignore]
    fn olcum() {
        let Ok(url) = std::env::var("RUSTKICKET_OLCUM_URL") else { return };
        let dusuk = std::env::var("RUSTKICKET_OLCUM_DUSUK").is_ok_and(|v| v == "1");
        let sure: u64 = std::env::var("RUSTKICKET_OLCUM_SN").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
        let _ = tracing_subscriber::fmt().with_max_level(tracing::Level::INFO).try_init();
        let _ = rustls::crypto::ring::default_provider().install_default();
        // İsteğe bağlı: kalite kilidi (bit/sn), uygulamadaki gibi
        let bant = std::env::var("RUSTKICKET_OLCUM_BANT").ok().and_then(|v| v.parse().ok());
        hizi_yukle();
        let bas = std::time::Instant::now();
        let ctx = egui::Context::default();
        let o = Oynatici::baslat(ctx, &url, 0.0, true, 1280, bant, false, GecikmeModu { dusuk, kademe: 0 }).expect("başlatılamadı");
        let mut ilk_kare: Option<f64> = None;
        let mut son_sn = 0;
        let (mut bosluk, mut kare_sn, mut son_kare) = (Vec::new(), Vec::new(), 0);
        while bas.elapsed().as_secs() < sure {
            while let Ok(ol) = o.olaylar.try_recv() {
                if let VideoOlayi::Tampon(y) = ol {
                    if y == 0 || y >= 100 {
                        println!("{:6.2} sn  tampon %{y}", bas.elapsed().as_secs_f64());
                    }
                } else {
                    println!("{:6.2} sn  {ol:?}", bas.elapsed().as_secs_f64());
                }
            }
            if ilk_kare.is_none() && o.kare.lock().unwrap().is_some() {
                ilk_kare = Some(bas.elapsed().as_secs_f64());
                println!("{:6.2} sn  İLK KARE", ilk_kare.unwrap());
            }
            let s = bas.elapsed().as_secs();
            if s != son_sn {
                son_sn = s;
                if ilk_kare.is_some() {
                    bosluk.extend(o.ses_denetimi().0);
                    let k = o.kare_sayisi();
                    kare_sn.push(k - son_kare);
                    son_kare = k;
                }
                println!(
                    "{:6.2} sn  konum={:?} gecikme={:?} takılma={}",
                    bas.elapsed().as_secs_f64(),
                    o.konum_sn().map(|k| (k * 10.0).round() / 10.0),
                    o.gecikme_sn().map(|g| (g * 10.0).round() / 10.0),
                    o.yeniden_tampon_sayisi()
                );
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        println!("ses boşluğu {bosluk:?}\nkare/sn {kare_sn:?}");
        println!("SONUÇ: dusuk={dusuk} ilk_kare={ilk_kare:?} takılma={} gecikme={:?}", o.yeniden_tampon_sayisi(), o.gecikme_sn());
    }

    /// Ölçülecek yayın: RUSTKICKET_OLCUM_URL ya da en çok izlenen Türkçe yayınlardan biri
    fn yayin_bul() -> (String, Vec<crate::kick::hls::Varyant>) {
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        let http = reqwest::Client::builder().user_agent(crate::kick::resmi::HTTP_KIMLIGI).build().unwrap();
        rt.block_on(async {
            if let Ok(u) = std::env::var("RUSTKICKET_OLCUM_URL") {
                let k = crate::kick::resmi_olmayan::kaliteler(&http, &u).await;
                return (u, k);
            }
            let s = crate::kick::resmi::YayinSorgusu { diller: vec!["tr".into()], kategori: None, siralama: crate::kick::resmi::Siralama::Populer };
            for y in crate::kick::anonim::canli_yayinlar(&http, &s).await.expect("yayın listesi") {
                if let Some(u) = crate::kick::resmi_olmayan::kanal(&http, &y.slug).await.ok().and_then(|k| k.playback_url) {
                    let k = crate::kick::resmi_olmayan::kaliteler(&http, &u).await;
                    if k.len() > 1 {
                        return (u, k);
                    }
                }
            }
            panic!("yayın bulunamadı")
        })
    }

    /// MOD GEÇİŞİ: 10 sn video, sonra `sese_gec`, ses modunda RUSTKICKET_OLCUM_SN (40) sn. Ses çıkışına giden verinin zaman
    /// damgaları izlenir: geçişte boşluk ya da atlama olmamalı, görüntü çözücüye hiç veri gitmemeli.
    /// `RUSTKICKET_OLCUM_DUSUK=1 cargo test --release mod_gecisi -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn mod_gecisi() {
        let _ = tracing_subscriber::fmt().with_max_level(tracing::Level::INFO).try_init();
        let _ = rustls::crypto::ring::default_provider().install_default();
        hizi_yukle();
        let (url, kaliteler) = yayin_bul();
        let ses_bant = kaliteler.iter().find(|k| k.yalniz_ses()).map(|k| k.bant).or_else(|| kaliteler.iter().map(|k| k.bant).min());
        let gmod = GecikmeModu { dusuk: std::env::var("RUSTKICKET_OLCUM_DUSUK").is_ok_and(|v| v == "1"), kademe: 0 };
        let sure: u64 = std::env::var("RUSTKICKET_OLCUM_SN").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
        let o = Oynatici::baslat(egui::Context::default(), &url, 0.0, true, 1280, kaliteler.iter().map(|k| k.bant).max(), false, gmod).expect("başlatılamadı");
        let izle = |ne: &str, sn: u64| {
            let (t, k0) = (std::time::Instant::now(), o.kare_sayisi());
            let (mut son, mut degisti, mut en_uzun) = (None, t, 0);
            while t.elapsed().as_secs() < sn {
                while let Ok(ol) = o.olaylar.try_recv() {
                    assert!(!matches!(ol, VideoOlayi::Hata(_) | VideoOlayi::Bitti), "{ne}: {ol:?}");
                }
                let k = o.konum_sn();
                en_uzun = en_uzun.max(degisti.elapsed().as_millis());
                if k != son {
                    (son, degisti) = (k, std::time::Instant::now());
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            let (bosluk, cozulen) = o.ses_denetimi();
            println!(
                "{ne}: konum {son:.1?}, en uzun duraklama {en_uzun} ms, kare {}, takılma {}, gecikme {:.1?}, ses boşluğu {bosluk:?}, çözülen {cozulen}",
                o.kare_sayisi() - k0,
                o.yeniden_tampon_sayisi(),
                o.gecikme_sn()
            );
            (en_uzun, bosluk, cozulen)
        };
        izle("açılış", 4);
        izle("video", 6);
        let t = std::time::Instant::now();
        assert!(o.sese_gec(ses_bant));
        println!("sese_gec çağrısı: {:.1} ms", t.elapsed().as_secs_f64() * 1000.0);
        let (duraklama, bosluk, _) = izle("geçiş", 5);
        assert!(duraklama < 200 && bosluk.is_empty(), "ses kesildi");
        let (duraklama, _, cozulen) = izle("ses", sure);
        assert!(duraklama < 2000);
        assert_eq!(cozulen, 0, "görüntü hâlâ çözülüyor");
    }

    /// SES MODUNDA AÇILIŞ: yayın doğrudan ses modunda açılır, iki gecikme modunda RUSTKICKET_OLCUM_TUR (3) kez ve hepsi birlikte.
    /// Görüntü çözücüye (varsa) açılış anından sonra hiç veri gitmemeli, ses kesilmeden akmalı.
    /// `cargo test --release ses_acilisi -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn ses_acilisi() {
        /// Açılışın oturması: izler seçilmeden yola çıkmış birkaç parça bu sürede çözücüye ulaşabilir
        const OTURMA_SN: u64 = 8;
        let _ = tracing_subscriber::fmt().with_max_level(tracing::Level::WARN).try_init();
        let _ = rustls::crypto::ring::default_provider().install_default();
        hizi_yukle();
        let (url, kaliteler) = yayin_bul();
        let bant = kaliteler.iter().find(|k| k.yalniz_ses()).map(|k| k.bant).or_else(|| kaliteler.iter().map(|k| k.bant).min());
        let tur: usize = std::env::var("RUSTKICKET_OLCUM_TUR").ok().and_then(|v| v.parse().ok()).unwrap_or(3);
        let sure: u64 = std::env::var("RUSTKICKET_OLCUM_SN").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
        let isler: Vec<_> = (0..tur * 2)
            .map(|i| {
                let url = url.clone();
                std::thread::spawn(move || {
                    let gmod = GecikmeModu { dusuk: i % 2 == 0, kademe: 0 };
                    let bas = std::time::Instant::now();
                    let o = Oynatici::baslat(egui::Context::default(), &url, 0.0, true, 1280, bant, true, gmod).expect("başlatılamadı");
                    let sayac = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
                    let (mut cozucu, mut acilis, mut acilista, mut son, mut en_uzun, mut en_uzun_sonra) = (false, None, 0, 0.0, 0, 0);
                    let mut degisti = bas;
                    while bas.elapsed().as_secs() < sure {
                        while let Ok(ol) = o.olaylar.try_recv() {
                            assert!(!matches!(ol, VideoOlayi::Hata(_) | VideoOlayi::Bitti), "{i}: {ol:?}");
                        }
                        cozucu |= o.goruntu_cozuculeri_say(&sayac);
                        let k = o.konum_sn().unwrap_or(0.0);
                        if k > son + 0.001 {
                            if acilis.is_none() && k > 0.5 {
                                acilis = Some(bas.elapsed().as_millis());
                            } else if bas.elapsed().as_secs() < OTURMA_SN {
                                en_uzun = en_uzun.max(degisti.elapsed().as_millis());
                            } else {
                                en_uzun_sonra = en_uzun_sonra.max(degisti.elapsed().as_millis());
                            }
                            (son, degisti) = (k, std::time::Instant::now());
                        }
                        if bas.elapsed().as_secs() < OTURMA_SN {
                            acilista = sayac.load(std::sync::atomic::Ordering::Relaxed);
                        }
                        std::thread::sleep(std::time::Duration::from_millis(5));
                    }
                    let cozulen = sayac.load(std::sync::atomic::Ordering::Relaxed);
                    println!(
                        "{i} dusuk={}: açılış {acilis:?} ms, konum {son:.1}, en uzun duraklama ilk {OTURMA_SN} sn {en_uzun} ms, sonra {en_uzun_sonra} ms, takılma {}, gecikme {:.1?}, çözücü var={cozucu}, açılışta giren {acilista}, toplam {cozulen}",
                        gmod.dusuk,
                        o.yeniden_tampon_sayisi(),
                        o.gecikme_sn()
                    );
                    (acilis, degisti.elapsed().as_millis(), cozulen - acilista)
                })
            })
            .collect();
        for (i, is) in isler.into_iter().enumerate() {
            let (acilis, durali, cozulen) = is.join().expect("ölçüm");
            assert!(acilis.is_some() && durali < 2000, "{i}: ses akmıyor");
            assert_eq!(cozulen, 0, "{i}: görüntü hâlâ çözülüyor");
        }
    }

    /// STRES: Gözat önizlemesinde hızlı kart geçişi ve art arda kanal açıp kapatmanın arayüzsüz benzetimi. Hatlar
    /// rastgele 0–900 ms yaşatılıp bırakılır (çoğu açılışın ilk anında: adaptivedemux2 ayrıştırıcıyı kurarken),
    /// aynı anda en çok bir önizleme + bir ana oynatıcı. 8 Aralık çökmesi (0xc0000005, AdaptiveDemux iş parçacığı,
    /// `gst_adaptive_demux2_stream_create_parser` → `gst_element_set_state`) bu senaryoda yeniden üretildi.
    /// `RUSTKICKET_OLCUM_URL=<adres>[,<adres>…] RUSTKICKET_STRES_TUR=200 cargo test --release stres -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn stres_ac_kapat() {
        let Ok(adresler) = std::env::var("RUSTKICKET_OLCUM_URL") else { return };
        let adresler: Vec<String> = adresler.split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
        let tur: u32 = std::env::var("RUSTKICKET_STRES_TUR").ok().and_then(|v| v.parse().ok()).unwrap_or(120);
        let _ = tracing_subscriber::fmt().with_max_level(tracing::Level::WARN).try_init();
        let _ = rustls::crypto::ring::default_provider().install_default();
        hizi_yukle();
        let ctx = egui::Context::default();
        let mut tohum = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos() as u64 | 1;
        let mut rastgele = move |n: u64| {
            tohum ^= tohum << 13;
            tohum ^= tohum >> 7;
            tohum ^= tohum << 17;
            tohum % n
        };
        let bas = std::time::Instant::now();
        let mut ana: Option<Oynatici> = None;
        let mut en_cok = 0;
        for i in 0..tur {
            let url = &adresler[rastgele(adresler.len() as u64) as usize];
            let onizleme = rastgele(3) != 0;
            let o = if onizleme {
                Oynatici::onizleme(ctx.clone(), url, 0.0, true, 448)
            } else {
                Oynatici::baslat(ctx.clone(), url, 0.0, true, 1280, None, false, GecikmeModu { dusuk: rastgele(2) == 0, kademe: 0 })
            }
            .expect("başlatılamadı");
            // Ağırlık kısa sürelerde: hover 0,1 sn, tıklama, hızlı kanal değişimi
            let bekle = match rastgele(10) {
                0..=4 => rastgele(150),
                5..=7 => 150 + rastgele(450),
                _ => 600 + rastgele(300),
            };
            std::thread::sleep(std::time::Duration::from_millis(bekle));
            if onizleme {
                drop(o);
            } else {
                ana = Some(o); // önceki ana oynatıcı burada bırakılır (kanal değişimi)
            }
            en_cok = en_cok.max(canli_hat_sayisi());
            if i % 10 == 0 {
                println!("{:6.1} sn  tur {i}/{tur}  canlı hat={}  en çok={en_cok}", bas.elapsed().as_secs_f64(), canli_hat_sayisi());
            }
        }
        drop(ana);
        let t = std::time::Instant::now();
        while canli_hat_sayisi() > 0 && t.elapsed().as_secs() < 30 {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        println!(
            "SONUÇ: {tur} tur, {:.1} sn, çökme yok; kalan hat={} (kapanış {} ms), aynı anda en çok {en_cok}",
            bas.elapsed().as_secs_f64(),
            canli_hat_sayisi(),
            t.elapsed().as_millis()
        );
        assert_eq!(canli_hat_sayisi(), 0, "kapanmamış hat kaldı");
    }
}
