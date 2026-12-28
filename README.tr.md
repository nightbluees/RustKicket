<div align="center">

<h1>
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="docs/images/logo-light.png">
    <img alt="RustKicket" src="docs/images/logo-dark.png" width="200">
  </picture>
</h1>

**Kick için hafif, hızlı ve gizliliğe saygılı Windows masaüstü istemcisi.**

[English](README.md) · **Türkçe** · [Español](README.es.md) · [Português](README.pt.md) · [Русский](README.ru.md) · [العربية](README.ar.md)

![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?logo=windows)
![Dil](https://img.shields.io/badge/dil-Rust-B7410E?logo=rust)
![Lisans](https://img.shields.io/badge/lisans-MIT-green)
![Telemetri](https://img.shields.io/badge/telemetri-yok-brightgreen)

[Özellikler](#özellikler) · [Ekran görüntüleri](#ekran-görüntüleri) · [Kurulum](#kurulum) · [Hesap seçenekleri](#hesap-seçenekleri-isteğe-bağlı) ·
[Gizlilik ve güvenlik](#gizlilik-ve-güvenlik) · [Derleme](#kaynaktan-derleme)

</div>

https://github.com/user-attachments/assets/5e5dd6bb-17c6-4648-be42-80ede45722f1

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/showcase-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/showcase-light.png">
  <img alt="RustKicket: Kick için hafif, hızlı ve gizliliğe saygılı masaüstü istemcisi. Hesap gerekmez, telemetri yok, tamamen Rust, açık kaynak." src="docs/images/showcase-dark.png" width="100%">
</picture>

> [!NOTE]
> RustKicket bağımsız bir projedir; resmî bir Kick ürünü değildir ve Kick ile bağlantısı yoktur.

## Neden RustKicket?

- **Hesap gerekmez.** Yayınları açın ve izleyin; kayıt, giriş ya da ayar zorunlu değildir.
- **Hafif.** Tamamen Rust ile yazıldı; tarayıcı motoru ana uygulamada çalışmaz. Bellek (RAM) kullanımı genellikle 130–170 MB arasındadır ve çoğunlukla 200 MB'ın altında kalır; yayın kalitesine ve bilgisayara göre değişebilir.
- **Reklamsız ve telemetrisiz.** Uygulama yalnızca Kick'in sunucularıyla (ve güncellemeler için GitHub'la) konuşur. Bunu her test çalıştırması otomatik denetler.
- **Şifreniz uygulamaya girmez.** İsterseniz giriş, Kick'in kendi sayfasında, ayrı bir pencerede yapılır.
- **Düşük gecikme.** Yayını varsayılan olarak yaklaşık 3–4 saniye geriden, Kick'in kendi web oynatıcısına yakın bir gecikmeyle izlersiniz. [Nasıl çalışıyor?](#canlı-yayın-gecikmesi)

## Özellikler

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/features-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/features-light.png">
  <img alt="Özellikler: gözat, izle, sohbet okuma, yerel favoriler, temalar ve altı dil hesap gerektirmez; sohbete yazma ve Kick takip listesi isteğe bağlı giriş ister." src="docs/images/features-dark.png" width="100%">
</picture>

| Alan | Neler var | Hesap gerekir mi? |
|---|---|---|
| **Gözat** | Canlı yayınlar ve kategoriler, kanal arama, dil filtresi, sıralama, kart üzerinde canlı önizleme | Hayır |
| **İzle** | Kalite seçimi, tiyatro modu, tam ekran, Kararlı / Düşük gecikme modu, yalnızca ses modu, takipçi ve izleyici sayısıyla kanal bilgisi | Hayır |
| **Mini oynatıcı** | Yayını hep üstte duran, taşınabilen ve boyutlandırılabilen küçük bir pencereye alın (resim içinde resim); o oynarken uygulamada gezinin ya da ana pencereyi küçültün | Hayır |
| **Sinematik ışıklandırma** | Videonun çevresinde, yayının renklerini izleyen yumuşak bir ışık; sol panele, sohbete ve üst menüye de yayılır. Açık gelir; Ayarlar → Görünüm'den ya da oynatıcı menüsünden kapatılabilir | Hayır |
| **Önerilen kanallar** | Sol paneldeki öneriler bölgenize ve dilinize göre gelir. Bölge Windows ayarlarınızdan okunur ve hiçbir yere gönderilmez | Hayır |
| **Üst menü** | Ortada Ana Sayfa, Gözat ve Ara; dar pencerede yazılar simgeye iner | Hayır |
| **Sohbet okuma** | Rozetler, emote'lar, sohbet kuralları; sohbet kapatılınca bağlantı tamamen kesilir | Hayır |
| **Yerel favoriler** | Kanalları yıldızla kaydedin; liste yalnızca bu bilgisayarda tutulur | Hayır |
| **Sohbete yazma** | Kick hesabınızla mesaj gönderme | Evet ([isteğe bağlı](#hesap-seçenekleri-isteğe-bağlı)) |
| **Kick takip listesi** | Kick'te takip ettiğiniz kanallar ve canlı durumları; Kick'in kendi düğmesiyle takip et / bırak | Evet ([isteğe bağlı](#hesap-seçenekleri-isteğe-bağlı)) |
| **Görünüm** | Üç tema (AMOLED Siyah, Siyah, Beyaz), %70–%130 arayüz boyutu | Hayır |
| **Diller** | English, Türkçe, Español, Português, Русский, العربية | Hayır |

Kick bazı kategorileri (ör. Slots & Casino) bazı bağlantılara kapatıyor. RustKicket böyle bir durumda bunu açıkça yazar, kısıtı aşmaz.

**İzlemem sayılıyor mu?** Görebildiğimiz kadarıyla RustKicket'tan izlemek şu an kanalın izleyici sayısına eklenmiyor. Kick'in sitesi izleyicilerini kendine ait bir bağlantıyla bildiriyor; üçüncü taraf uygulamalar için bildiğimiz resmî bir yol yok. Siteyi taklit etmek izleyici botu gibi görünebileceği için RustKicket bunu yapmaz. Kick izin verdiğinde bu desteği ekleyeceğiz. O zamana kadar izleyici sayısına katılmak isterseniz yayını Kick'in sitesinden izleyebilirsiniz.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/themes-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/themes-light.png">
  <img alt="Temalar ve diller: AMOLED Siyah, Siyah ve Beyaz tema, %70–%130 arayüz boyutu, altı dil." src="docs/images/themes-dark.png" width="100%">
</picture>

## Canlı yayın gecikmesi

**Düşük gecikme** modunda (varsayılan) RustKicket yayını genellikle yaklaşık **3–4 saniye** geriden oynatır. Standart bir HLS oynatıcısı üç hedef süre geriden başlar; bu, Kick'te yaklaşık 18 saniye eder.

- **Canlı uçtan başlar.** Kick'in yayın listeleri sıradaki video parçalarını önceden bildirir (`EXT-X-PREFETCH`); standart oynatıcılar bu satırları yok sayar. RustKicket bunları kullanır: oynatma, hâlâ üretilmekte olan parçadan başlar ve veri geldikçe oynatılır.
- **Çabuk açılır.** Hızlı bağlantıda tampon, hazır parçalardan doldurulur ve fazlası oynatma başlamadan atlanır; yayın canlıdan daha geride kalmadan daha çabuk açılır. Ayarlar → Video'dan değiştirilebilir.
- **Bağlantıya uyum sağlayan tampon.** 3 saniyeyle başlar. Bağlantı takılırsa kademe kademe 8 saniyeye kadar büyür, sonra yeniden küçülür ve canlı uca döner.
- **Tahmin değil, ölçüm.** Gecikme, yayının içindeki zaman damgalarından hesaplanır ve oynatıcı çubuğunda canlı olarak gösterilir.
- **Hız için görüntü kalitesinden ödün verilmez.** Kalite hiçbir zaman otomatik düşürülmez ve iki modda da aynıdır. **Kararlı** mod, zayıf bağlantılar için daha geriden oynatır.

**Kick'in web oynatıcısıyla karşılaştırma:** Tek bir yayında yapılan yan yana testte (Aralık 2026) RustKicket yaklaşık 1,5 saniye geriden geldi. Bu farkın büyük bölümü bilinçli bir tercihtir: RustKicket yaklaşık 3 saniyelik, Kick'in oynatıcısı ise yaklaşık 2 saniyelik görüntüyü hazır tutar; böylece kısa bağlantı dalgalanmalarına daha çok pay kalır. Sonuç, yayına ve bağlantınıza göre değişir.

## Ekran görüntüleri

Uygulamanın İngilizce arayüzle alınmış gerçek görüntüleri. Tam boyut için görüntüye tıklayın. Yayınlar, adlar ve sohbet mesajları sahiplerine aittir.

<p align="center">
  <a href="docs/images/screenshots/watch.webp"><img src="docs/images/screenshots/watch.webp" alt="Sinematik ışıklandırmayla izleme" width="100%"></a><br>
  <sub><b>Sinematik ışıklandırmayla izleme</b></sub>
</p>

<table>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/home.webp"><img src="docs/images/screenshots/home.webp" alt="Ana Sayfa" width="100%"></a><br><sub><b>Ana Sayfa</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/categories.webp"><img src="docs/images/screenshots/categories.webp" alt="Gözat: kategoriler" width="100%"></a><br><sub><b>Gözat: kategoriler</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/category.webp"><img src="docs/images/screenshots/category.webp" alt="Kategori sayfası" width="100%"></a><br><sub><b>Kategori sayfası</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/player-menu.webp"><img src="docs/images/screenshots/player-menu.webp" alt="Oynatıcı menüsü: kalite, ses modu, sinematik ışıklandırma" width="100%"></a><br><sub><b>Oynatıcı menüsü: kalite, ses modu, sinematik ışıklandırma</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/theater.webp"><img src="docs/images/screenshots/theater.webp" alt="Tiyatro modu" width="100%"></a><br><sub><b>Tiyatro modu</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/theme-dark.webp"><img src="docs/images/screenshots/theme-dark.webp" alt="Siyah tema" width="100%"></a><br><sub><b>Siyah tema</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/theme-light.webp"><img src="docs/images/screenshots/theme-light.webp" alt="Beyaz tema" width="100%"></a><br><sub><b>Beyaz tema</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-general.webp"><img src="docs/images/screenshots/settings-general.webp" alt="Ayarlar: Genel" width="100%"></a><br><sub><b>Ayarlar: Genel</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-appearance.webp"><img src="docs/images/screenshots/settings-appearance.webp" alt="Ayarlar: Görünüm" width="100%"></a><br><sub><b>Ayarlar: Görünüm</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-video.webp"><img src="docs/images/screenshots/settings-video.webp" alt="Ayarlar: Video" width="100%"></a><br><sub><b>Ayarlar: Video</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-account.webp"><img src="docs/images/screenshots/settings-account.webp" alt="Ayarlar: Hesap" width="100%"></a><br><sub><b>Ayarlar: Hesap</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-about.webp"><img src="docs/images/screenshots/settings-about.webp" alt="Ayarlar: Hakkında" width="100%"></a><br><sub><b>Ayarlar: Hakkında</b></sub></td>
  </tr>
</table>

## Kurulum

**Gereksinimler:** Windows 10 veya 11 (64 bit). Kick hesabıyla giriş için ayrıca Microsoft Edge WebView2 gerekir;
Windows 11'de hazır gelir.

1. [Releases](../../releases) sayfasından `RustKicket-<sürüm>-setup.exe` dosyasını indirin.
2. Çalıştırın. Yönetici izni gerekmez; kullanıcı klasörünüze kurulur, Masaüstü ve Başlat menüsü kısayolları eklenir.

**Taşınabilir sürüm:** bunun yerine `RustKicket-<sürüm>-windows-x64.zip` dosyasını indirin, istediğiniz klasöre çıkarın ve
`rustkicket.exe` dosyasını çalıştırın.

Video için gereken GStreamer bileşenleri ikisinde de vardır. Kaldırmak için Windows Ayarlar → Uygulamalar'ı kullanın;
taşınabilir sürümde klasörü silmeniz yeterlidir. Kişisel verilerinizi de silmek isterseniz
[Veriler nerede saklanır?](#veriler-nerede-saklanır)
bölümüne bakın.

## Hesap seçenekleri (isteğe bağlı)

RustKicket'in üç kullanım düzeyi vardır. Varsayılan düzey hesapsızdır; diğer ikisi tamamen isteğe bağlıdır ve
istediğiniz zaman açılıp kapatılabilir.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/account-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/account-light.png">
  <img alt="Hesap seçenekleri: misafir (varsayılan), Kick hesabı (isteğe bağlı) ve kendi geliştirici uygulamanız (gelişmiş); ayrıca Kick girişinin ayrı pencerede nasıl yapıldığı." src="docs/images/account-dark.png" width="100%">
</picture>

### 1. Hesapsız kullanım (varsayılan)

Hiçbir şey yapmanız gerekmez. Gözat, arama, izleme, sohbet okuma, yerel favoriler ve tüm ayarlar hesap olmadan
çalışır. Bu düzeyde bilgisayarınızda hiçbir oturum bilgisi saklanmaz.

### 2. Kick hesabıyla giriş

**Ne kazandırır:** sohbete yazma, Kick'teki takip listeniz, Kick'te takip etme / takibi bırakma.

**Nasıl çalışır:**

- **Giriş Yap**'a bastığınızda Kick'in gerçek giriş sayfası ayrı bir pencerede açılır. Şifrenizi ve iki adımlı
  doğrulama kodunuzu doğrudan Kick'e yazarsınız.
- Giriş bitince bu pencere ve arkasında çalışan tarayıcı süreci tamamen kapanır.
- Uygulama yalnızca Kick'in verdiği oturum anahtarını alır. Anahtar Windows Kimlik Bilgisi Yöneticisi'nde şifreli
  olarak saklanır.
- **Çıkış Yap** dediğinizde oturum anahtarı, giriş penceresinin çerezleri ve takip listesinin yerel kopyası silinir.

### 3. Kendi geliştirici uygulamanız (gelişmiş)

Çoğu kullanıcı için gerekli değildir. Kick'te kendi geliştirici uygulamanızı oluşturduysanız, onun bilgilerini
girerek listeleri Kick'in resmî API'sinden alabilir ve resmî OAuth yoluyla giriş yapabilirsiniz.

1. Kick'te bir geliştirici uygulaması oluşturun ve yönlendirme adresi olarak şunu girin:
   `http://localhost:53682/callback`
2. RustKicket'te **Ayarlar → Hesap** sekmesindeki **Gelişmiş** bölümüne **Client ID** ve **Client Secret** değerlerini girin.

| Ayrıntı | Değer |
|---|---|
| Giriş yöntemi | OAuth 2.1 (Authorization Code + PKCE) |
| İstenen izinler | `user:read`, `chat:write` |
| Client Secret | Windows Kimlik Bilgisi Yöneticisi'nde; ayar dosyasına ve günlüklere yazılmaz |
| Erişim anahtarı | Yalnızca bellekte; yenileme anahtarı Kimlik Bilgisi Yöneticisi'nde |

Bu bilgileri **Ayarlar → Hesap** sekmesinden istediğiniz zaman silebilirsiniz; uygulama hesapsız kullanıma döner.

## Gizlilik ve güvenlik

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/privacy-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/privacy-light.png">
  <img alt="Gizlilik ve güvenlik: RustKicket yalnızca Kick'in sunucularına bağlanır; analitik, reklam, hata raporlama ve izleme yoktur, gizlilik testleri bunu her çalıştırmada denetler." src="docs/images/privacy-dark.png" width="100%">
</picture>

- **Telemetri yok.** Analitik, hata raporlama, reklam ya da izleme kodu yoktur. `cargo test` her çalıştığında
  bağımlılıkları ve kaynak koddaki tüm ağ adreslerini denetler ([app/tests/gizlilik.rs](app/tests/gizlilik.rs)).
- **Tek muhatap Kick.** Uygulama yalnızca Kick'in sunucularına (video ve görsel sunucuları dahil) bağlanır. Tek istisna güncellemelerdir: uygulama her açılışta GitHub'dan son sürümü sorar, yeni sürüm varsa indirip kurar. Hakkınızda hiçbir şey gönderilmez.
- **Şifre alınmaz.** Giriş, Kick'in kendi sayfasında ve ayrı bir süreçte yapılır.
- **Gizli bilgiler korunur.** Oturum anahtarları ve Client Secret yalnızca Windows Kimlik Bilgisi Yöneticisi'nde
  saklanır; ayar dosyasına, günlüklere ve hata iletilerine yazılmaz.
- **Erişim korumalarına dokunulmaz.** Kick'in bot ve erişim korumaları (Cloudflare, Kasada) aşılmaya çalışılmaz.
  Korumalı işlemler, Kick'in kendi sayfasında yapılır.
- **Kaynak kodda gömülü anahtar yoktur.** Kendi geliştirici uygulamanızın bilgileri de yalnızca sizin bilgisayarınızda
  kalır.

Bir güvenlik açığı bulursanız lütfen herkese açık bir konu (issue) açmak yerine depo sahibine özel olarak bildirin.

### Veriler nerede saklanır?

| Konum | İçerik |
|---|---|
| `%APPDATA%\RustKicket` | Ayarlar ve yerel veritabanı (favoriler, takip listesinin yerel kopyası) |
| `%APPDATA%\RustKicket\gunlukler` | Günlükler (son 7 gün) ve `cokme.log` |
| `%LOCALAPPDATA%\RustKicket` | Resim önbelleği (en fazla 40 MB) |
| Windows Kimlik Bilgisi Yöneticisi | `RustKicket/…` adlı kayıtlar: oturum anahtarı, Client Secret (yalnızca kullanıldıysa) |

> [!TIP]
> Hata bildirirken günlük dosyasını ekleyebilirsiniz. Paylaşmadan önce göz atın: izlediğiniz kanalların adları
> günlükte yazılıdır.

### Gelişmiş yapılandırma

Kick'in web sitesindeki bazı iç adresler haber verilmeden değişebilir. Böyle bir durumda uygulamayı yeniden
derlemeden `%APPDATA%\RustKicket\uclar.json` dosyasıyla bu adresler güncellenebilir. Dosya isteğe bağlıdır;
yalnızca değişen alanlar yazılır, Kick dışındaki adresler yok sayılır:

```json
{ "mesaj_gonder": "/api/v3/messages/send/{oda}" }
```

## Kaynaktan derleme

**Gerekenler:** Rust (MSVC), Visual Studio Build Tools (C++) ve GStreamer geliştirme dosyaları.
Eksik olanları şu betik kurar:

```powershell
.\tools\setup-dev.ps1
```

| Komut | Ne yapar |
|---|---|
| `cargo run` | Geliştirme sürümünü çalıştırır |
| `cargo test` | Birim testleri ve gizlilik denetimi |
| `cargo build --release` | `target\release\rustkicket.exe` |
| `cargo build --release --no-default-features` | Videosuz sürüm (GStreamer gerekmez) |
| `.\tools\build.ps1 -Test -Paket` | Test + derleme + dağıtım paketi (`dist\*.zip`) |

Ayrıntılar: [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) · Kod yapısı: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) ·
Katkı: [CONTRIBUTING.md](CONTRIBUTING.md) · Değişiklikler: [CHANGELOG.md](CHANGELOG.md)

### Proje yapısı

```
app/          Ana uygulama (src: kaynak, tests: testler, assets: yazı tipleri ve simge)
login-helper/ Giriş penceresi yardımcısı (ayrı program; yalnızca giriş sırasında çalışır)
tools/        Derleme, paketleme ve ölçüm betikleri
docs/         Belgeler ve test sonuçları
```

## Lisans

Kaynak kod [MIT](LICENSE) lisanslıdır. Birlikte dağıtılan bileşenler (GStreamer, FFmpeg, yazı tipleri ve diğerleri)
kendi lisanslarına tabidir: [docs/THIRD-PARTY-LICENSES.md](docs/THIRD-PARTY-LICENSES.md).
