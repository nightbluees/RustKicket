//! Merkezi yerelleştirme sistemi (i18n).
//!
//! Kullanıcıya gösterilen HER metin burada tanımlanır; kodun başka yerlerine metin yazılmaz.
//! - Türkçe ve İngilizce: aşağıdaki `metinler!` tablosu (anahtarların kaynağı).
//! - İspanyolca, Portekizce, Rusça, Arapça: `es.rs`, `pt.rs`, `ru.rs`, `ar.rs` (her biri bütün anahtarları
//!   kapsayan bir eşleşme; eksik çeviri derleme hatasıdır).
//! - Arapça görüntüleme (harf birleştirme + sağdan sola): `rtl.rs`.
//!
//! Yeni dil: `Dil`'e varyant, yeni bir `xx.rs` dosyası, `t()` ve `Dil::ad()` içinde eşleme.

mod ar;
mod es;
mod pt;
pub mod rtl;
mod ru;

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dil {
    #[default]
    Turkce,
    English,
    Espanol,
    Portugues,
    Rusca,
    Arapca,
}

impl Dil {
    /// Dil menüsündeki sıra (İngilizce ilk)
    pub const TUMU: &'static [Dil] = &[Dil::English, Dil::Turkce, Dil::Espanol, Dil::Portugues, Dil::Rusca, Dil::Arapca];

    /// Dilin kendi dilindeki adı (dil seçim menüsünde gösterilir).
    pub fn ad(self) -> &'static str {
        match self {
            Dil::Turkce => "Türkçe",
            Dil::English => "English",
            Dil::Espanol => "Español",
            Dil::Portugues => "Português",
            Dil::Rusca => "Русский",
            Dil::Arapca => rtl::arapca_adi(),
        }
    }

    /// Sayılarda binlik ayracı (81.712 / 81,712 / 81 712)
    pub fn binlik(self) -> char {
        match self {
            Dil::Turkce | Dil::Espanol | Dil::Portugues => '.',
            Dil::Rusca => '\u{a0}',
            Dil::English | Dil::Arapca => ',',
        }
    }

    /// Ondalık ayracı virgül mü (1,3 / 1.3)
    pub fn ondalik_virgul(self) -> bool {
        !matches!(self, Dil::English | Dil::Arapca)
    }
}

/// Etkin arayüz dili (arka plan iş parçacıklarındaki ve yardımcı fonksiyonlardaki metinler için)
static AKTIF: AtomicU8 = AtomicU8::new(0);

pub fn dil_ayarla(d: Dil) {
    AKTIF.store(d as u8, Ordering::Relaxed);
}

pub fn aktif_dil() -> Dil {
    match AKTIF.load(Ordering::Relaxed) {
        1 => Dil::English,
        2 => Dil::Espanol,
        3 => Dil::Portugues,
        4 => Dil::Rusca,
        5 => Dil::Arapca,
        _ => Dil::Turkce,
    }
}

/// Etkin dilde metin
pub fn m(m: M) -> &'static str {
    t(aktif_dil(), m)
}

macro_rules! metinler {
    ($($anahtar:ident => ($tr:expr, $en:expr)),* $(,)?) => {
        /// Arayüz metin anahtarları.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum M { $($anahtar),* }

        impl M {
            #[cfg(test)]
            pub const TUMU: &'static [M] = &[$(M::$anahtar),*];
        }

        fn turkce(m: M) -> &'static str {
            match m { $(M::$anahtar => $tr),* }
        }

        fn ingilizce(m: M) -> &'static str {
            match m { $(M::$anahtar => $en),* }
        }
    };
}

metinler! {
    UygulamaAdi => ("RustKicket", "RustKicket"),
    AramaIpucu => ("Tam kanal adı (ör. xqc)", "Exact channel name (e.g. xqc)"),
    AnaSayfa => ("Ana Sayfa", "Home"),
    OrtamModu => ("Sinematik ışıklandırma", "Cinematic lighting"),
    OrtamModuAciklama => ("Oynayan yayının renkleri videodan sayfaya yumuşak bir ışık olarak yayılır. Tam ekranda ve ses modunda görünmez.", "The colors of the stream spread from the video across the page as a soft glow. Not shown in full screen or audio mode."),
    Onerilen => ("Önerilen Kanallar", "Recommended Channels"),
    Tiyatro => ("Tiyatro modu (T)", "Theater mode (T)"),
    Oynat => ("Oynat (Boşluk)", "Play (Space)"),
    Duraklat => ("Duraklat (Boşluk)", "Pause (Space)"),
    CevrimdisiKucuk => ("Çevrimdışı", "Offline"),
    KaliteMenusu => ("Kalite", "Quality"),
    SohbetBasligi => ("Sohbet", "Chat"),
    TemaBaslik => ("Tema", "Theme"),
    TemaAmoled => ("AMOLED Siyah", "AMOLED Black"),
    TemaSiyah => ("Siyah", "Dark"),
    TemaBeyaz => ("Beyaz", "Light"),
    TemaAmoledAciklama => ("Saf siyah arka plan; OLED/AMOLED ekranlarda yüksek kontrast ve daha düşük güç tüketimi sağlar.", "Pure black background; high contrast and lower power use on OLED/AMOLED screens."),
    TemaSiyahAciklama => ("Dengeli koyu gri tonlar; uzun süre izlerken gözü yormayan varsayılan tema.", "Balanced dark grey tones; the default theme, easy on the eyes for long sessions."),
    TemaBeyazAciklama => ("Açık ve sade görünüm; aydınlık ortamlarda daha okunaklı.", "Clean light look; easier to read in bright rooms."),
    HesapKick => ("Kick hesabı", "Kick account"),
    GirisYap => ("Kick hesabınla giriş yap", "Sign in with your Kick account"),
    GirisYapKisa => ("Giriş yap", "Sign in"),
    CikisYap => ("Çıkış yap", "Sign out"),
    HesabiKaldir => ("Bu bilgisayardan kaldır", "Remove from this computer"),
    GirisBekleniyor => ("Tarayıcıda Kick girişi bekleniyor…", "Waiting for Kick sign-in in your browser…"),
    GirisTekrarAc => ("Tarayıcıda Kick girişi bekleniyor… Sayfayı kapattıysanız yeniden açmak için tıklayın.", "Waiting for Kick sign-in in your browser… Click to open the page again if you closed it."),
    GirisYapildi => ("Giriş yapıldı", "Signed in"),
    GirisAciklama => ("Sohbete yazmak ve takip ettiğin kanalları otomatik almak için Kick hesabınla giriş yap. Geliştirici uygulaması, Client ID ya da Secret gerekmez.", "Sign in with your Kick account to chat and to fetch the channels you follow automatically. No developer app, Client ID or Secret is needed."),
    GirisOnce => ("Önce Client ID ve Client Secret'ı kaydedin.", "Save your Client ID and Client Secret first."),
    GirisYetkiHatasi => ("Kick girişi kabul etmedi. Geliştirici uygulamanızdaki Redirect URL tam olarak http://localhost:53682/callback olmalı.", "Kick rejected the sign-in. The Redirect URL in your developer app must be exactly http://localhost:53682/callback."),
    GirisPortHatasi => ("Giriş için gereken yerel bağlantı noktası (53682) başka bir program tarafından kullanılıyor.", "The local port needed for sign-in (53682) is used by another program."),
    GirisZamanAsimi => ("Giriş zaman aşımına uğradı. Tekrar deneyin.", "Sign-in timed out. Please try again."),
    GirisReddedildi => ("Giriş iptal edildi veya reddedildi.", "Sign-in was cancelled or denied."),
    MesajGonderilemedi => ("Mesaj gönderilemedi", "Message could not be sent"),
    MesajYavas => ("Çok hızlı mesaj gönderiyorsunuz. Birkaç saniye bekleyin.", "You are sending messages too fast. Wait a few seconds."),
    MesajYetkisiz => ("Bu sohbete mesaj gönderme izniniz yok (takipçi/abone modu veya yasak olabilir).", "You are not allowed to send messages in this chat (followers/subscribers mode or a ban may apply)."),
    Favoriler => ("Takip Edilen Kanallar", "Followed Channels"),
    FavoriYok => ("Bu hesap için takip listesi boş.", "The followed list for this account is empty."),
    PaneliDaralt => ("Paneli daralt", "Collapse panel"),
    PaneliGenislet => ("Paneli genişlet", "Expand panel"),
    CanliYayinlar => ("Canlı Yayınlar", "Live Channels"),
    Yenile => ("Yenile", "Refresh"),
    OturumTuruWeb => ("Kick hesabıyla giriş yapıldı: sohbete yazabilir, takip listeni otomatik alabilirsin.", "Signed in with your Kick account: you can chat, and your follow list is fetched automatically."),
    OturumTuruOauth => ("Geliştirici uygulamasıyla giriş yapıldı (resmî API).", "Signed in with your developer app (official API)."),
    GelismisBaslik => ("Kendi geliştirici uygulaman (isteğe bağlı)", "Your own developer app (optional)"),
    OauthGiris => ("Geliştirici uygulamasıyla giriş", "Sign in with developer app"),
    OynatmaModu => ("Video / Ses modu", "Video / Audio mode"),
    ModVideo => ("Video", "Video"),
    ModSes => ("Yalnızca ses", "Audio only"),
    OynatmaModuAciklama => ("Geçiş sırasında ses kesilmez. Oynatıcının ayarlar (çark) menüsünden de değiştirilebilir.", "Sound keeps playing while you switch. You can also change this from the player's settings (gear) menu."),
    ModVideoAciklama => ("Görüntü ve ses birlikte oynar.", "Picture and sound play together."),
    ModSesAciklama => ("Görüntü indirilmez, çözülmez ve çizilmez; işlemci, bellek ve internet kullanımı belirgin şekilde düşer. Arka planda dinlemek için ideal.", "The picture is not downloaded, decoded or drawn, so CPU, memory and data use drop noticeably. Ideal for listening in the background."),
    SesModuBaslik => ("Ses modu", "Audio mode"),
    SesModuAciklamaKisa => ("Görüntü kapalı, yalnızca ses çalıyor.", "Video is off; only audio is playing."),
    VideoModunaGec => ("Görüntüyü aç", "Turn video on"),
    GoruntuAciliyor => ("Görüntü açılıyor…", "Turning video on…"),
    OynatmaAyarlari => ("Oynatma ayarları", "Playback settings"),
    SesModundaKaliteYok => ("Ses modunda görüntü kalitesi seçilmez.", "Video quality is not used in audio mode."),
    SesSeviyesi => ("Ses seviyesi", "Volume"),
    Temizle => ("Temizle", "Clear"),
    GirisYardimciHatasi => ("Giriş penceresi açılamadı. Uygulamayı yeniden kurmayı deneyin.", "The login window could not be opened. Try reinstalling the app."),
    GirisKartBaslik => ("Şifreniz Kick ile sizin aranızda", "Your password stays between you and Kick"),
    GirisKartMetin => ("Açılan pencere Kick'in kendi giriş sayfasıdır. RustKicket şifrenizi okumaz, kaydetmez.", "The window that opened is Kick's own sign-in page. RustKicket never reads or saves your password."),
    GirisKartAyrinti => ("Ayrıntılar", "Details"),
    GirisKartAyrintiMetin => ("Ayrı pencere: Giriş sayfası, RustKicket'ten ayrı bir süreçte, Microsoft WebView2 ile açılır. Giriş bitince bu süreç tamamen kapatılır.\n\nŞifre değil, anahtar: RustKicket yalnızca Kick'in giriş sonrası verdiği oturum anahtarını alır. Anahtar, Windows Kimlik Bilgisi Yöneticisi'nde şifreli saklanır.\n\nVeri toplanmaz: Telemetri yoktur. Oturum anahtarınız yalnızca Kick'e gönderilir, çıkış yaptığınızda bu bilgisayardan silinir.", "Separate window: The sign-in page opens with Microsoft WebView2, in a process separate from RustKicket. That process is shut down completely when you're done.\n\nA key, not your password: RustKicket only receives the session key Kick issues after you sign in. The key is stored encrypted in Windows Credential Manager.\n\nNo data collection: There is no telemetry. Your session key is sent only to Kick and is deleted from this computer when you sign out."),
    GirisKartGizle => ("Ayrıntıları gizle", "Hide details"),
    Iptal => ("İptal", "Cancel"),
    GirisPencereBasligi => ("Kick'e giriş — kick.com (güvenli bağlantı)", "Sign in to Kick — kick.com (secure connection)"),
    DusukGecikmeKapandi => ("Bağlantı düşük gecikme için yetersiz; bu yayında kararlı moda geçildi.", "Connection too unstable for low latency; switched to stable mode for this stream."),
    GecikmeBaslik => ("Canlı gecikme", "Live latency"),
    GecikmeDusuk => ("Düşük gecikme", "Low latency"),
    GecikmeKararli => ("Kararlı", "Stable"),
    GecikmeDusukAciklama => ("Canlıya en yakın izleme deneyimi: yayın genellikle 3-5 saniye geriden gelir ve sohbetle neredeyse aynı anda ilerler. Bağlantınız dalgalanırsa kısa duraklamalar görebilirsiniz; duraklamalar sürerse o yayın kendiliğinden Kararlı moda geçer.", "The closest to live: the stream usually plays 3-5 seconds behind and stays nearly in step with chat. If your connection fluctuates you may see short pauses; if they continue, that stream switches to Stable mode by itself."),
    GecikmeKararliAciklama => ("Akıcı ve kesintisiz izlemeye öncelik verir: yayın, kısa bağlantı dalgalanmaları görüntüye daha az yansısın diye bilinçli olarak yaklaşık 20-30 saniye geriden oynatılır. Sohbet canlı aktığı için mesajlar görüntüden önce gelir.", "Puts smooth, uninterrupted playback first: the stream deliberately plays about 20-30 seconds behind live, so short connection problems are less likely to reach the picture. Chat stays live, so messages arrive before the video does."),
    GecikmeAciklama => ("Görüntü kalitesi ve internet kullanımı iki modda da aynıdır. İzlerken mod değiştirirseniz yayın kısa bir an yeniden yüklenir. Ölçülen gecikme oynatıcı çubuğunda gösterilir.", "Picture quality and data use are the same in both modes. If you switch while watching, the stream reloads briefly. The measured delay is shown in the player bar."),
    GecikmeIpucuDusuk => ("Yayını düşük gecikme modunda izliyorsunuz. Görüntü neredeyse Kick ile eş zamanlı: canlı yayının yaklaşık {} saniye gerisindesiniz.", "You are watching in low latency mode. The picture is almost in sync with Kick: you are about {} seconds behind live."),
    GecikmeIpucuNormal => ("Yayın şu anda yaklaşık {} saniye gecikmeyle oynatılıyor.", "The stream is currently playing with a delay of about {} seconds."),
    GecikmeIpucuOneri => ("Canlıya daha yakın izlemek için Ayarlar'ın Video bölümünden Düşük gecikme'yi seçebilirsiniz.", "To watch closer to live, choose Low latency in the Video section of Settings."),
    AyarKisayollar => ("Klavye kısayolları", "Shortcuts"),
    KisayolDuraklat => ("Duraklat / devam et", "Pause / resume"),
    KisayolDuraklatAciklama => ("Devam ettiğinizde yayın canlı andan sürer.", "Resuming takes you back to the live moment."),
    KisayolSes => ("Sesi kapat / aç", "Mute / unmute"),
    KisayolSesAciklama => ("Ses düzeyiniz değişmez.", "Your volume level stays the same."),
    KisayolTamEkran => ("Tam ekran", "Full screen"),
    KisayolTamEkranAciklama => ("Yayını tam ekran yapar, yeniden basınca çıkar.", "Makes the stream full screen; press again to exit."),
    KisayolTiyatro => ("Tiyatro modu", "Theater mode"),
    KisayolTiyatroAciklama => ("Videoyu pencereye yayar; üst çubuğu ve sol paneli gizler.", "Fills the window with the video and hides the top bar and side panel."),
    KisayolYenileAciklama => ("Yalnızca yayın bağlantısını yeniden kurar, sohbet kesilmez.", "Reconnects only the stream; chat is not interrupted."),
    KisayolGeri => ("Geri", "Back"),
    KisayolGeriAciklama => ("Açık menüyü kapatır; tam ekrandan ya da tiyatro modundan çıkar.", "Closes an open menu; leaves full screen or theater mode."),
    KisayolNot => ("Kısayollar yayın izlerken çalışır; mesaj ya da arama yazarken devre dışı kalır. Boşluk, M ve F5 mini oynatıcıda da geçerlidir.", "Shortcuts work while you are watching a stream and are off while you type a message or a search. Space, M and F5 also work in the mini player."),
    TusBosluk => ("Boşluk", "Space"),
    DestekBaslik => ("Geliştiriciyi Destekle", "Support the developer"),
    DestekMetin => ("RustKicket'i geliştirmeye devam edebilmem için destek olmak ister misin? Yapacağın her katkı projenin gelişmesine yardımcı olur.", "Would you like to help me keep developing RustKicket? Every contribution helps the project grow."),
    DestekNot => ("Bağlantı tarayıcında açılır; işlem Buy Me a Coffee'nin kendi sitesinde yapılır. RustKicket ödeme bilgilerini görmez.", "The link opens in your browser and everything takes place on Buy Me a Coffee's own site. RustKicket never sees your payment details."),
    VideoBileseniHazirlaniyor => ("Video bileşeni hazırlanıyor…", "Preparing the video component…"),
    KickteTakipEdildi => ("Kick'te takip edildi", "Followed on Kick"),
    KickteTakipEdilemedi => ("Kick'te takip edilemedi, Kick sayfasındaki takip düğmesiyle tekrar deneyin", "Could not follow on Kick, try again with the follow button on the Kick page"),
    KickteTakipBirakildi => ("Kick'te takipten çıkıldı", "Unfollowed on Kick"),
    KickteTakipBirakilamadi => ("Kick'te takipten çıkılamadı, Kick sayfasındaki takip düğmesiyle tekrar deneyin", "Could not unfollow on Kick, try again with the follow button on the Kick page"),
    TakipEt => ("Takip Et", "Follow"),
    TakipEdiliyor => ("Takip Ediliyor", "Following"),
    TakiptenCik => ("Takipten Çık", "Unfollow"),
    TakipGirisBaslik => ("Takip etmek için giriş yapın", "Sign in to follow"),
    TakipGirisMetin => ("Kanallar doğrudan Kick hesabınızda takip edilir. Bunun için önce Kick hesabınızla giriş yapın; giriş tamamlanınca bu kanal takip edilir.", "Channels are followed directly on your Kick account. Sign in with your Kick account first; this channel is followed once you are signed in."),
    TakipListesiGuncellendi => ("Kick'teki takip listesi alındı", "Kick follow list loaded"),
    SohbetKurallari => ("Sohbet kuralları", "Chat rules"),
    SohbetHerkeseAcik => ("Sohbet herkese açık.", "Chat is open to everyone."),
    SohbetKilitliIpucu => ("Bu sohbete şu an yazamazsınız", "You can't chat here right now"),
    BirimGun => ("gün", "d"),
    BirimSaat => ("sa", "h"),
    BirimDakika => ("dk", "min"),
    BirimSaniye => ("sn", "s"),
    SohbetKilitAbone => ("Bu sohbet yalnızca abonelere açık.", "This chat is open to subscribers only."),
    SohbetKilitTakip => ("Bu sohbete yazabilmek için kanalı takip etmelisiniz.", "You need to follow this channel to chat."),
    SohbetKilitTakipSure => ("Takipçi modu: yazabilmek için {} daha beklemelisiniz.", "Followers-only mode: you can chat in {}."),
    SohbetKilitYasak => ("Bu kanalın sohbetinden yasaklandınız.", "You are banned from this channel's chat."),
    SohbetKilitSusturma => ("Bu sohbette geçici olarak susturuldunuz. Kalan süre: {}", "You are timed out in this chat. Time left: {}"),
    KickteTakipEt => ("Kick'te takip et", "Follow on Kick"),
    KickteAboneOl => ("Kick'te abone ol", "Subscribe on Kick"),
    KanalSayfasiAcik => ("Kick'in kanal sayfası açık. İşlemi orada yapıp pencereyi kapatın; durum kendiliğinden güncellenir.", "Kick's channel page is open. Do it there and close the window; the status updates automatically."),
    KanalSayfasiBaslik => ("Kick kanal sayfası (güvenli bağlantı)", "Kick channel page (secure connection)"),
    SohbetYavasMod => ("Yavaş mod: {}", "Slow mode: {}"),
    SohbetYavasBekle => ("{} sonra yazabilirsiniz", "You can chat in {}"),
    SohbetYavasMuaf => ("sizi etkilemez", "doesn't affect you"),
    Yanitla => ("Yanıtla", "Reply"),
    YanitlananKisi => ("Yanıtlanan: {}", "Replying to {}"),
    YanitIptal => ("Yanıtı iptal et (Esc)", "Cancel reply (Esc)"),
    YanitHedefYok => ("Yanıtladığınız mesaj silinmiş. Normal mesaj göndermek için yanıtı iptal edin.", "The message you're replying to was deleted. Cancel the reply to send a normal message."),
    YanitAsilYok => ("Asıl mesaj artık sohbet listesinde yok.", "The original message is no longer in the chat list."),
    MesajSilindi => ("Mesaj silindi", "Message deleted"),
    BahsetIpucu => ("Kullanıcıdan bahset", "Mention user"),
    MesajiKopyala => ("Mesajı kopyala", "Copy message"),
    MesajKopyalandi => ("Mesaj kopyalandı", "Message copied"),
    SohbetEnYeni => ("En yeni mesajlar", "Latest messages"),
    SohbetEmoteModu => ("Yalnızca emote modu", "Emote-only mode"),
    SohbetTakipciModu => ("Takipçi modu", "Followers-only mode"),
    SohbetAboneModu => ("Abone modu", "Subscribers-only mode"),
    HesapsizBilgi => ("Gerekli değil: izleme, Gözat ve Kick hesabıyla giriş bunlar olmadan çalışır. Kendi geliştirici uygulamanı girersen listeler Kick'in resmî API'sinden alınır ve resmî yolla da giriş yapabilirsin.", "Not required: watching, browsing and signing in with your Kick account all work without these. If you enter your own developer app, lists come from Kick's official API and you can also sign in the official way."),
    CevrimdisiBaslik => ("şu anda çevrimdışı", "is offline"),
    CevrimdisiAciklama => ("Yayına başladığında burada kendiliğinden açılır. Sohbet ve kanal bilgileri aşağıda.", "The stream opens here automatically when it goes live. Chat and channel info are below."),
    YenidenKontrol => ("Yeniden kontrol et", "Check again"),
    MesajIcinGiris => ("Mesaj yazmak için giriş yapın", "Sign in to chat"),
    GeriAl => ("Geri al", "Undo"),
    SonIzlenenlerTemizlendi => ("Son izlenenler temizlendi", "Recently watched cleared"),
    Gizle => ("Gizle", "Hide"),
    Goster => ("Göster", "Show"),
    YayiniYenile => ("Yayını yenile", "Reload stream"),
    OnbellekBaslik => ("Önbellek", "Cache"),
    OnbellekAciklama => ("Profil resimleri, kategori kapakları ve emoteler bu bilgisayarda saklanır; her açılışta yeniden indirilmez. 30 gündür kullanılmayanlar ve 40 MB'ı aşan kısım kendiliğinden silinir.", "Profile pictures, category covers and emotes are kept on this computer instead of being downloaded on every start. Items unused for 30 days and anything beyond 40 MB are removed automatically."),
    OnbellekTemizle => ("Önbelleği temizle", "Clear cache"),
    OnbellekTemizlendi => ("Önbellek temizlendi", "Cache cleared"),
    Canli => ("CANLI", "LIVE"),
    TakipciSayisi => ("takipçi", "followers"),
    YayinYok => ("Şu an listelenecek canlı yayın yok.", "No live streams to show right now."),
    KimlikGerekliBaslik => ("Canlı yayınları görmek için Kick bilgileriniz gerekiyor", "Your Kick credentials are needed to see live streams"),
    KimlikGerekliAciklama => ("Ayarlar'a Kick geliştirici uygulamanızın Client ID ve Client Secret değerlerini bir kez girin. Secret, Windows Kimlik Bilgisi Yöneticisi'nde güvenle saklanır.", "Enter your Kick developer app's Client ID and Client Secret in Settings once. The secret is stored securely in Windows Credential Manager."),
    AyarlariAc => ("Ayarları aç", "Open settings"),
    HataYetki => ("Kick bilgileri kabul edilmedi. Ayarlar'daki Client ID ve Client Secret'ı kontrol edin.", "Kick did not accept the credentials. Check the Client ID and Client Secret in Settings."),
    IcerikKisitli => ("Kick bu içeriği bulunduğunuz bağlantıya kapatmış. Bu RustKicket'in bir hatası değil; kısıt aşılmaz.", "Kick has made this content unavailable on your connection. This is not a RustKicket error, and the restriction is not bypassed."),
    MiniOynatici => ("Mini oynatıcı", "Mini player"),
    MiniOynaticida => ("Yayın mini oynatıcıda oynuyor", "Playing in the mini player"),
    AnaPencereyeDon => ("Ana pencereye dön", "Back to main window"),
    HataEngellendi => ("Kick bu isteği engelledi. Engel aşılmaya çalışılmaz; daha sonra tekrar deneyin.", "Kick blocked this request. No attempt is made to bypass it; try again later."),
    HataCokIstek => ("Çok sık istek gönderildi. Biraz bekleyip tekrar deneyin.", "Too many requests. Wait a bit and try again."),
    HataSunucu => ("Kick sunucusu bir hata döndürdü. Daha sonra tekrar deneyin.", "The Kick server returned an error. Try again later."),
    HataAg => ("İnternet bağlantısı kurulamadı.", "Could not connect to the internet."),
    KanalBulunamadi => ("Bu adla bir kanal bulunamadı. Kanal adını tam yazın (ör. xqc).", "No channel with this name. Type the exact channel name (e.g. xqc)."),
    YayinSecilmedi => ("Yayın seçilmedi", "No stream selected"),
    YayinSecilmediAciklama => ("Gözat'tan bir yayın seçin veya üstten tam kanal adıyla arayın.", "Pick a stream from Browse or search by the exact channel name at the top."),
    VideoYenidenDeneniyor => ("Bağlantı koptu, yeniden deneniyor…", "Connection lost, retrying…"),
    KanalCevrimdisi => ("Bu kanal şu an yayında değil.", "This channel is not live right now."),
    VideoKullanilamiyor => ("Video oynatılamıyor", "Video cannot be played"),
    GstreamerYok => ("Video bileşeni (GStreamer) bulunamadı. RustKicket'i yeniden kurun.", "The video component (GStreamer) was not found. Reinstall RustKicket."),
    ResmiOlmayanEngel => ("Kick yayın bilgisini engelledi (resmî olmayan kaynak). Engel aşılmaya çalışılmaz.", "Kick blocked the stream information (unofficial source). No attempt is made to bypass it."),
    SohbetBaglaniyor => ("Sohbete bağlanılıyor…", "Connecting to chat…"),
    SohbetKoptu => ("Bağlantı koptu, yeniden bağlanılıyor…", "Connection lost, reconnecting…"),
    SohbetEngellendi => ("Kick sohbet bağlantısını reddetti. Engel aşılmaya çalışılmaz.", "Kick refused the chat connection. No attempt is made to bypass it."),
    RozetYayinci => ("YAYINCI", "STREAMER"),
    RozetMod => ("MOD", "MOD"),
    RozetVip => ("VIP", "VIP"),
    RozetOg => ("OG", "OG"),
    RozetAbone => ("ABONE", "SUB"),
    RozetKurucu => ("KURUCU", "FOUNDER"),
    RozetOnayli => ("ONAYLI", "VERIFIED"),
    RozetHediye => ("HEDİYE", "GIFTER"),
    RozetKick => ("KICK", "KICK"),
    KaliteEnYuksek => ("En yüksek", "Highest"),
    SesiKapat => ("Sesi kapat (M)", "Mute (M)"),
    SesiAc => ("Sesi aç (M)", "Unmute (M)"),
    TamEkran => ("Tam ekran (F)", "Full screen (F)"),
    TamEkrandanCik => ("Tam ekrandan çık (Esc)", "Exit full screen (Esc)"),
    SohbetiGizle => ("Sohbeti gizle", "Hide chat"),
    SohbetiGoster => ("Sohbeti göster", "Show chat"),
    SohbetBos => ("Mesajlar bekleniyor…", "Waiting for messages…"),
    MesajIpucu => ("Mesaj yaz…", "Send a message…"),
    Gonder => ("Gönder", "Send"),
    GirisGerekli => ("Mesaj göndermek için Kick hesabınızla giriş yapın.", "Sign in with your Kick account to send messages."),
    HesapsizIzleme => ("Hesapsız izliyorsunuz.", "Watching without an account."),
    Ayarlar => ("Ayarlar", "Settings"),
    AyarlarBaslik => ("Ayarlar", "Settings"),
    DilEtiketi => ("Dil", "Language"),
    ResmiOlmayanBaslik => ("Resmî olmayan özellikler", "Unofficial features"),
    ResmiOlmayanAciklama => ("Bu özellikler Kick'in resmî API'sinde bulunmayan, herkese açık uç noktaları kullanır. Kick bunları haber vermeden değiştirebilir. Engellenirlerse aşılmaya çalışılmaz; özellik devre dışı kalır.", "These features use public endpoints that are not part of Kick's official API. Kick may change them without notice. If they are blocked, no attempt is made to bypass it; the feature is disabled."),
    WebOturumSimdi => ("Listeyi şimdi al", "Fetch list now"),
    TakipListesiBaslik => ("Takip listesi", "Follow list"),
    TakipListesiAciklama => ("Kick'te takip ettiğin kanallar açılışta kendiliğinden alınır.", "The channels you follow on Kick are fetched automatically at startup."),
    TakipBos => ("Kick'teki takip listeniz boş görünüyor.", "Your Kick follow list appears to be empty."),
    WebOturumAliniyor => ("Takip listesi Kick'ten alınıyor…", "Fetching follow list from Kick…"),
    WebOturumYetki => ("Kick oturumu geçersiz ya da süresi dolmuş. Lütfen yeniden giriş yap.", "Your Kick session is invalid or has expired. Please sign in again."),
    WebOturumEngel => ("Kick bu isteği engelledi; aşılmayacak. Biraz sonra yeniden deneyin.", "Kick blocked this request; it will not be bypassed. Try again later."),
    ClientIdEtiket => ("Client ID", "Client ID"),
    ClientIdIpucu => ("Client ID değerini yapıştırın", "Paste your Client ID"),
    ClientSecretEtiket => ("Client Secret", "Client Secret"),
    SecretIpucu => ("Yeni secret yapıştırın (görünmez)", "Paste a new secret (hidden)"),
    SecretKayitli => ("Secret kayıtlı (Windows Kimlik Bilgisi Yöneticisi).", "Secret saved (Windows Credential Manager)."),
    SecretYok => ("Secret kayıtlı değil.", "No secret saved."),
    SecretSil => ("Secret'ı sil", "Delete secret"),
    SecretKaydedilemedi => ("Secret kaydedilemedi. Ayrıntılar günlük dosyasında.", "The secret could not be saved. Details are in the log file."),
    SecretBilgi => ("Secret uygulamaya gömülmez, ayar dosyasına ve günlüklere yazılmaz.", "The secret is not embedded in the app and is never written to the settings file or logs."),
    Kaydet => ("Kaydet", "Save"),
    Kapat => ("Kapat", "Close"),
    PencereKucult => ("Küçült", "Minimize"),
    PencereKapla => ("Ekranı kapla", "Maximize"),
    PencereGeriAl => ("Önceki boyuta dön", "Restore"),
    AyarlarKaydedildi => ("Ayarlar kaydedildi.", "Settings saved."),
    AyarlarKaydedilemedi => ("Ayarlar kaydedilemedi. Ayrıntılar günlük dosyasında.", "Settings could not be saved. Details are in the log file."),
    Surum => ("Sürüm", "Version"),
    Gozat => ("Gözat", "Browse"),
    Kategoriler => ("Kategoriler", "Categories"),
    Geri => ("Geri", "Back"),
    Filtrele => ("Filtrele", "Filter"),
    Dil => ("Dil", "Language"),
    Sirala => ("Sırala", "Sort by"),
    SiralaPopuler => ("Önerilen (en çok izlenen)", "Recommended (most viewers)"),
    SiralaPopulerKisa => ("Önerilen", "Recommended"),
    SiralaAz => ("İzleyici (azdan çoğa)", "Viewers (low to high)"),
    SiralaAzKisa => ("Az izlenen", "Fewest viewers"),
    SiralaYeni => ("Yeni başlayanlar", "Recently started"),
    Ara => ("Ara", "Search"),
    TumunuTemizle => ("Tümünü temizle", "Clear all"),
    KategoriAra => ("Kategori ara", "Search categories"),
    KategoriYok => ("Bu ölçütlere uyan kategori yok.", "No categories match."),
    DahaFazla => ("Daha Fazla Göster", "Show More"),
    DahaAz => ("Daha Az Göster", "Show Less"),
    TakipBilgi => ("Bir yayının sayfasındaki \"Takip Et\" düğmesiyle Kick'te takip ettiğiniz kanallar burada görünür.", "Channels you follow on Kick with the \"Follow\" button on a stream page appear here."),
    TakipGirisBilgi => ("Kick'te takip ettiğiniz kanalları burada görmek için Kick hesabınızla giriş yapın.", "Sign in with your Kick account to see the channels you follow on Kick here."),
    AyarGenel => ("Genel", "General"),
    AyarGorunum => ("Görünüm", "Appearance"),
    AyarVideo => ("Video", "Video"),
    AyarHesap => ("Hesap", "Account"),
    DilAciklama => ("Arayüz dili. Seçim hemen uygulanır ve hatırlanır.", "Interface language. Applied immediately and remembered."),
    ArayuzOlcegi => ("Arayüz ölçeği", "Interface scale"),
    ArayuzOlcegiAciklama => ("Yazılar, düğmeler, kartlar ve menüler birlikte büyür ya da küçülür. Ekrana sığmayacak boyutlar ekran sınırında durur.", "Text, buttons, cards and menus grow or shrink together. Sizes too large for your screen stop at its limit."),
    Kucult => ("Küçült", "Smaller"),
    Buyut => ("Büyüt", "Larger"),
    AyarHakkinda => ("Hakkında", "About"),
    OlcekStandart => ("Standart", "Standard"),
    OlcekKompakt => ("Kompakt", "Compact"),
    OlcekGenis => ("Büyük", "Large"),
    OlcekSifirla => ("Standarda dön", "Reset to standard"),
    HakkindaSlogan => ("Kick için hafif ve hızlı masaüstü istemcisi", "A lightweight, fast desktop client for Kick"),
    CipTelemetriYok => ("Telemetri yok", "No telemetry"),
    CipReklamYok => ("Reklam yok", "No ads"),
    CipYerel => ("Windows için yerel", "Native for Windows"),
    HakkindaGenelBakis => ("Genel bakış", "Overview"),
    HakkindaGiris => ("RustKicket, Kick yayınlarını tarayıcı gerektirmeden izlemek için Rust ile geliştirilmiş bağımsız ve yerel bir masaüstü istemcisidir. Tüm oturum verileri ve ayarlar yalnızca yerel cihazınızda saklanır.", "RustKicket is an independent, native desktop client built with Rust for watching Kick streams without a browser. All session data and settings are stored only on your local device."),
    HakkindaOzellikler => ("Öne çıkan özellikler", "Highlights"),
    OzHafifBaslik => ("Hafif ve hızlı", "Light and fast"),
    OzHafif => ("Yerel kodla çalışır; Electron ya da gömülü tarayıcı yoktur. Saniyenin altında açılır, az bellek ve işlemci kullanır.", "Runs as native code, with no Electron or embedded browser. Opens in under a second and uses little memory and CPU."),
    OzGizlilikBaslik => ("Önce gizlilik", "Privacy first"),
    OzGizlilik => ("Hiçbir kullanım verisi gönderilmez. Oturum anahtarları Windows Kimlik Bilgisi Yöneticisi'nde güvenle saklanır, ayar dosyasına yazılmaz.", "No usage data is ever sent. Session keys are stored safely in Windows Credential Manager, never in the settings file."),
    OzOynaticiBaslik => ("Güçlü oynatıcı", "Powerful player"),
    OzOynatici => ("GStreamer tabanlı, donanım hızlandırmalı video çözme; tiyatro ve tam ekran modu, isteğe bağlı düşük gecikme.", "GStreamer-based, hardware-accelerated video decoding; theater and fullscreen modes, optional low latency."),
    OzKaliteBaslik => ("Kesintisiz kalite", "Seamless quality"),
    OzKalite => ("Kaliteyi değiştirdiğinizde görüntü kararmaz ya da atlamaz. Seçiminiz bir sonraki yayında da hatırlanır.", "Changing quality never blacks out or skips the picture. Your choice is remembered for the next stream too."),
    OzSohbetBaslik => ("Canlı sohbet", "Live chat"),
    OzSohbet => ("Mesajlara yanıt verin; sizden bahsedilince yeşille vurgulanır. Emoteler, rozetler ve yavaş mod geri sayımı.", "Reply to messages; the ones that mention you are highlighted in green. Emotes, badges and a slow mode countdown."),
    OzTakipBaslik => ("Takip ettiklerin", "Your follows"),
    OzTakip => ("Kick'te takip ettiğiniz kanallar, canlı durumları ve izleyici sayılarıyla sol panelde.", "The channels you follow on Kick, with live status and viewer counts, in the side panel."),
    OzGirisBaslik => ("Güvenli giriş", "Safe sign-in"),
    OzGiris => ("Giriş Kick'in kendi sayfasında yapılır; şifreniz uygulamaya hiç girmez. Giriş penceresi işi bitince tamamen kapanır.", "You sign in on Kick's own page; your password never enters the app. The sign-in window closes completely when it is done."),
    OzSesBaslik => ("Ses modu", "Audio mode"),
    OzSes => ("Yalnızca sesi dinleyin: görüntü indirilmez, işlemci ve internet kotası korunur.", "Listen to audio only: no video is downloaded, saving CPU and data."),
    OzKisiselBaslik => ("Size göre", "Made for you"),
    OzKisisel => ("Üç tema, ayarlanabilir arayüz ölçeği ve altı arayüz dili.", "Three themes, adjustable interface scale and six interface languages."),
    OzMini => ("Yayını hep üstte duran küçük bir pencereye alın; başka işlerle uğraşırken izlemeye devam edin.", "Move the stream to a small always-on-top window and keep watching while you do other things."),
    BaglantiDepo => ("Kaynak kodu", "Source code"),
    BaglantiSurumNotlari => ("Sürüm notları", "Release notes"),
    BaglantiSorunBildir => ("Sorun bildir", "Report an issue"),
    SistemBilgisiKopyala => ("Sistem bilgisini kopyala", "Copy system info"),
    SistemBilgisiAciklama => ("Sorun bildirirken eklemeniz için ayrıntılı bir tanılama raporunu panoya kopyalar: uygulama ve Windows sürümü, mimari, Rust derleyicisi, bileşen sürümleri, bağlantı durumları ve temel ayarlar. Hesap adı, bilgisayar adı ya da klasör yolu içermez.", "Copies a detailed diagnostic report to the clipboard, to include when reporting an issue: app and Windows version, architecture, Rust compiler, component versions, connection status and basic settings. Contains no account name, computer name or folder paths."),
    SistemBilgisiKopyalandi => ("Sistem bilgisi panoya kopyalandı", "System info copied to clipboard"),
    HakkindaBagimsiz => ("RustKicket bağımsız bir projedir; Kick ile bağlantılı değildir ve Kick tarafından onaylanmamıştır. Kick, sahibinin ticari markasıdır.", "RustKicket is an independent project; it is not affiliated with or endorsed by Kick. Kick is a trademark of its owner."),
    Kaynak => ("Kaynak", "Source"),
    Sabitle => ("Başa sabitle", "Pin to top"),
    SabitlemeyiKaldir => ("Sabitlemeyi kaldır", "Unpin"),
    SonIzlenenler => ("Son İzlenenler", "Recently Watched"),
    IzlemeGecmisi => ("İzleme Geçmişi", "Watch History"),
    IzlemeGecmisiAciklama => ("İzlediğiniz yayınların geçmişe kaydedilmesini kontrol edin. Bu seçenek kapatıldığında izleme geçmişiniz kaydedilmez ve Son İzlenenler bölümü gizlenir.", "Control whether the streams you watch are saved to your history. When this is off, your watch history is not saved and the Recently Watched section is hidden."),
    KisiIzliyor => ("kişi izliyor", "watching"),
    Hakkinda => ("Hakkında", "About"),
    TakipYukleniyor => ("Canlı durumlar yükleniyor…", "Loading live status…"),
    Bin => ("B", "K"),
    Milyon => ("Mn", "M"),
    OauthTamamBaslik => ("Giriş tamamlandı", "Signed in"),
    OauthTamamMetin => ("Bu sekmeyi kapatıp RustKicket'e dönebilirsiniz.", "You can close this tab and return to RustKicket."),
    OauthHataBaslik => ("Giriş tamamlanamadı", "Sign-in failed"),
    OauthHataMetin => ("RustKicket'e dönüp tekrar deneyin.", "Return to RustKicket and try again."),
    YerelFavoriler => ("Yerel Favoriler", "Local Favorites"),
    YerelFavoriNot => ("Bu bilgisayarda saklanır · giriş gerekmez", "Saved on this computer · no sign-in needed"),
    FavoriBos => ("Henüz favori kanalın yok", "No favorite channels yet"),
    FavoriBosBilgi => ("Bir kanalın sayfasındaki ya da kartındaki yıldız düğmesiyle favorilere ekleyin. Kick hesabıyla giriş yapmanız gerekmez.", "Add channels with the star button on a channel page or card. No Kick sign-in needed."),
    FavoriyeEkle => ("Favorilere ekle", "Add to favorites"),
    FavoriyeEkleIpucu => ("Favorilere ekle (giriş gerekmez)", "Add to favorites (no sign-in needed)"),
    FavoridenCikar => ("Favorilerden çıkar", "Remove from favorites"),
    FavoriyeEklendi => ("Favorilere eklendi", "Added to favorites"),
    FavoridenCikarildi => ("Favorilerden çıkarıldı", "Removed from favorites"),
    FavoriKaydedilemedi => ("Favoriler kaydedilemedi", "Could not save favorites"),
    GuncellemeBaslik => ("Güncellemeler", "Updates"),
    GuncellemeDenetle => ("Güncellemeleri denetle", "Check for updates"),
    GuncellemeDenetleniyor => ("Güncellemeler denetleniyor…", "Checking for updates…"),
    GuncellemeGuncel => ("En son sürümü kullanıyorsunuz.", "You're using the latest version."),
    GuncellemeYeni => ("Yeni sürüm hazır:", "New version available:"),
    GuncellemeNotlar => ("Bu sürümde neler var", "What's new"),
    GuncellemeSayfa => ("Sürüm sayfasını aç", "Open release page"),
    GuncellemeIndiriliyor => ("İndiriliyor", "Downloading"),
    GuncellemePaketYok => ("Bu sürüm için Windows paketi bulunamadı. Sürüm sayfasından indirebilirsiniz.", "No Windows package was found for this version. You can download it from the release page."),
    GuncellemeHataAg => ("Güncellemeler denetlenemedi: GitHub'a bağlanılamadı.", "Could not check for updates: GitHub could not be reached."),
    GuncellemeHataSunucu => ("Güncellemeler denetlenemedi: GitHub beklenmeyen bir yanıt verdi. Biraz sonra yeniden deneyin.", "Could not check for updates: GitHub gave an unexpected response. Try again a little later."),
    GuncellemeHataDogrulama => ("İndirilen paket doğrulanamadı; güvenliğiniz için kurulmadı.", "The downloaded package could not be verified, so it was not installed for your safety."),
    GuncellemeVar => ("Yeni sürüm var", "New version available"),
    GuncellemeVarMetin => ("Yeni sürüm indirilip kuruluyor. Ayarlarınız ve oturumunuz korunur.", "The new version is being downloaded and installed. Your settings and session are kept."),
    GuncellemeSonra => ("Şimdi değil", "Not now"),
    GuncellemeErtelendi => ("Güncelleme ertelendi. RustKicket'i yeniden açtığınızda tekrar sorulur.", "Update postponed. RustKicket will ask again the next time it starts."),
    GuncellemeDogrulaniyor => ("Doğrulanıyor", "Verifying"),
    GuncellemeHazirlaniyor => ("Hazırlanıyor", "Preparing"),
    GuncellemeYenidenBaslatiliyor => ("Yeniden başlatılıyor", "Restarting"),
    GuncellemeYenidenDenenecek => ("Bağlantı kesildi, yeniden deneniyor…", "Connection lost, trying again…"),
    GuncellemeTekrarDene => ("Tekrar dene", "Try again"),
    GuncellemeHataIndirme => ("Güncelleme indirilemedi. İnternet bağlantınızı kontrol edip tekrar deneyin.", "The update could not be downloaded. Check your internet connection and try again."),
    GuncellemeHataKurulum => ("Güncelleme hazırlanamadı; kullandığınız sürüm olduğu gibi duruyor. Tekrar deneyin ya da yeni sürümü sürüm sayfasından kurun.", "The update could not be prepared; the version you have is untouched. Try again, or install the new version from the release page."),
    GuncellemeHataYarimKaldi => ("Güncelleme tamamlanamadı, eski sürümünüz geri yüklendi. Tekrar deneyin ya da yeni sürümü sürüm sayfasından kurun.", "The update could not be completed and your previous version was restored. Try again, or install the new version from the release page."),
    GuncellemeYazilamaz => ("RustKicket kurulu olduğu klasöre yazamadığı için kendini güncelleyemiyor. Yeni sürümü sürüm sayfasından indirip kurun.", "RustKicket can't update itself because it can't write to its own folder. Download and install the new version from the release page."),
    GuncellemeElle => ("Bu bir geliştirme sürümü; kendini güncellemez. Yeni sürümü sürüm sayfasından indirebilirsiniz.", "This is a development build; it does not update itself. You can download the new version from the release page."),
    GuncellemeGizlilik => ("Her açılışta GitHub'dan yalnızca son sürümün numarası ve notları alınır; hakkınızda hiçbir bilgi gönderilmez. Yeni sürüm varsa indirilir, doğrulanır ve kurulur.", "At every start only the latest version number and notes are fetched from GitHub; nothing about you is sent. A new version is downloaded, verified and installed."),
    GuncellemeYapildi => ("RustKicket güncellendi:", "RustKicket was updated:"),
}

/// Seçili dile göre metni döndürür.
pub fn t(dil: Dil, m: M) -> &'static str {
    match dil {
        Dil::Turkce => turkce(m),
        Dil::English => ingilizce(m),
        Dil::Espanol => es::ceviri(m),
        Dil::Portugues => pt::ceviri(m),
        Dil::Rusca => ru::ceviri(m),
        Dil::Arapca => rtl::arayuz(m),
    }
}

/// İşletim sistemine verilecek (egui dışı, ör. pencere başlığı) metin: Arapça şekillendirilmeden, mantıksal sırada.
pub fn sistem_metni(m: M) -> &'static str {
    match aktif_dil() {
        Dil::Arapca => ar::ceviri(m),
        d => t(d, m),
    }
}

/// Gözat dil filtresinde önce gösterilen diller
pub const YAYGIN_DILLER: &[&str] = &["tr", "en", "es", "de", "fr", "pt", "ar", "ru", "it", "pl", "nl", "az"];

/// Dil kodunun (BCP 47, ör. "tr", "pt-BR") arayüz dilindeki adı. Bilinmeyen kod olduğu gibi gösterilir.
pub fn dil_adi(arayuz: Dil, kod: &str) -> String {
    // Bazı Kick uçları (kanal/canlı durum) kod yerine İngilizce ad verir ("Turkish"): önce koda çevrilir
    let k = ingilizce_addan_kod(kod).map(str::to_string).unwrap_or_else(|| kod.to_ascii_lowercase());
    let kok = k.split(['-', '_']).next().unwrap_or("");
    let (tr, en) = match kok {
        "tr" => ("Türkçe", "Turkish"),
        "en" => ("İngilizce", "English"),
        "es" => ("İspanyolca", "Spanish"),
        "de" => ("Almanca", "German"),
        "fr" => ("Fransızca", "French"),
        "pt" => ("Portekizce", "Portuguese"),
        "ar" => ("Arapça", "Arabic"),
        "ru" => ("Rusça", "Russian"),
        "it" => ("İtalyanca", "Italian"),
        "pl" => ("Lehçe", "Polish"),
        "nl" => ("Felemenkçe", "Dutch"),
        "az" => ("Azerbaycan dili", "Azerbaijani"),
        "ja" => ("Japonca", "Japanese"),
        "ko" => ("Korece", "Korean"),
        "zh" => ("Çince", "Chinese"),
        "sv" => ("İsveççe", "Swedish"),
        "no" | "nb" => ("Norveççe", "Norwegian"),
        "da" => ("Danca", "Danish"),
        "fi" => ("Fince", "Finnish"),
        "el" => ("Yunanca", "Greek"),
        "cs" => ("Çekçe", "Czech"),
        "ro" => ("Romence", "Romanian"),
        "hu" => ("Macarca", "Hungarian"),
        "uk" => ("Ukraynaca", "Ukrainian"),
        "hi" => ("Hintçe", "Hindi"),
        "id" => ("Endonezce", "Indonesian"),
        "th" => ("Tayca", "Thai"),
        "vi" => ("Vietnamca", "Vietnamese"),
        "he" => ("İbranice", "Hebrew"),
        "fa" => ("Farsça", "Persian"),
        "bg" => ("Bulgarca", "Bulgarian"),
        "sr" => ("Sırpça", "Serbian"),
        "hr" => ("Hırvatça", "Croatian"),
        "ka" => ("Gürcüce", "Georgian"),
        "ku" => ("Kürtçe", "Kurdish"),
        _ => return kod.to_string(),
    };
    match arayuz {
        Dil::Turkce => tr.to_string(),
        Dil::English => en.to_string(),
        // Diğer arayüz dillerinde yaygın diller kendi dillerinde; geri kalanı İngilizce
        d => match yaygin_dil_adi(d, kok) {
            Some(a) if d == Dil::Arapca => rtl::gorsel(a),
            Some(a) => a.to_string(),
            None => en.to_string(),
        },
    }
}

/// İngilizce dil adının ("Turkish", "english") kodu; ad değilse None
fn ingilizce_addan_kod(ad: &str) -> Option<&'static str> {
    const KODLAR: &[&str] = &[
        "tr", "en", "es", "de", "fr", "pt", "ar", "ru", "it", "pl", "nl", "az", "ja", "ko", "zh", "sv", "no", "da", "fi", "el", "cs", "ro", "hu", "uk", "hi",
        "id", "th", "vi", "he", "fa", "bg", "sr", "hr", "ka", "ku",
    ];
    if ad.len() <= 3 {
        return None;
    }
    KODLAR.iter().copied().find(|k| dil_adi(Dil::English, k).eq_ignore_ascii_case(ad.trim()))
}

/// Gözat filtresinde en sık görülen dillerin İspanyolca/Portekizce/Rusça/Arapça adları
fn yaygin_dil_adi(arayuz: Dil, kok: &str) -> Option<&'static str> {
    const KODLAR: [&str; 10] = ["tr", "en", "es", "de", "fr", "pt", "ar", "ru", "it", "pl"];
    let i = KODLAR.iter().position(|k| *k == kok)?;
    let tablo: [&str; 10] = match arayuz {
        Dil::Espanol => ["Turco", "Inglés", "Español", "Alemán", "Francés", "Portugués", "Árabe", "Ruso", "Italiano", "Polaco"],
        Dil::Portugues => ["Turco", "Inglês", "Espanhol", "Alemão", "Francês", "Português", "Árabe", "Russo", "Italiano", "Polonês"],
        Dil::Rusca => ["Турецкий", "Английский", "Испанский", "Немецкий", "Французский", "Португальский", "Арабский", "Русский", "Итальянский", "Польский"],
        Dil::Arapca => ["التركية", "الإنجليزية", "الإسبانية", "الألمانية", "الفرنسية", "البرتغالية", "العربية", "الروسية", "الإيطالية", "البولندية"],
        _ => return None,
    };
    Some(tablo[i])
}

#[cfg(test)]
mod testler {
    use super::*;

    #[test]
    fn tum_metinler_dolu() {
        for d in Dil::TUMU {
            for m in M::TUMU {
                assert!(!t(*d, *m).trim().is_empty(), "{d:?} dilinde {m:?} boş");
            }
        }
    }

    #[test]
    fn ingilizce_turkce_karakter_icermez() {
        for m in M::TUMU {
            let e = t(Dil::English, *m);
            assert!(!e.chars().any(|c| "çğıöşüÇĞİÖŞÜ".contains(c)), "İngilizce metinde Türkçe karakter: {m:?} = {e}");
        }
    }

    #[test]
    fn turkce_karakterler_korunuyor() {
        assert_eq!(t(Dil::Turkce, M::TamEkrandanCik), "Tam ekrandan çık (Esc)");
        assert!(t(Dil::Turkce, M::ResmiOlmayanBaslik).contains('î'));
        assert_eq!(t(Dil::English, M::Gozat), "Browse");
    }

    #[test]
    fn ingilizce_dil_adi_cevrilir() {
        assert_eq!(dil_adi(Dil::Turkce, "Turkish"), "Türkçe");
        assert_eq!(dil_adi(Dil::Turkce, "english"), "İngilizce");
        assert_eq!(dil_adi(Dil::Turkce, "tr"), "Türkçe");
        assert_eq!(dil_adi(Dil::Espanol, "Turkish"), "Turco");
        assert_eq!(dil_adi(Dil::Turkce, "Klingon"), "Klingon");
    }

    #[test]
    fn dil_adlari() {
        assert_eq!(dil_adi(Dil::Turkce, "tr"), "Türkçe");
        assert_eq!(dil_adi(Dil::English, "pt-BR"), "Portuguese");
        assert_eq!(dil_adi(Dil::English, "xx"), "xx");
    }
}
