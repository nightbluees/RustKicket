# Geliştirme

## Ortam

```powershell
.\tools\setup-dev.ps1
```

Visual Studio Build Tools (C++), Rust (stable-msvc) ve GStreamer geliştirme dosyalarını winget ile kurar; kurulu olanı
atlar. GStreamer'ın `bin` klasörünü kullanıcı PATH'ine ekler (kaynak koddan çalıştırmak için gerekir).

## Komutlar

| Komut | Ne yapar |
|---|---|
| `cargo run` | Geliştirme sürümü; günlük konsolda da görünür |
| `cargo test` | Birim testleri ve gizlilik denetimi |
| `cargo build --release` | Optimize, konsolsuz `target\release\rustkicket.exe` |
| `cargo build --release --no-default-features` | Videosuz (GStreamer gerekmez) |
| `.\tools\build.ps1 -Test -Paket` | Test + derleme + `dist\RustKicket-<sürüm>-windows-x64.zip` |
| `.\tools\build.ps1 -Paket -Kur` | `uygulama\` klasörünü günceller, kısayolları oluşturur |
| `.\tools\test-update.ps1` | Otomatik güncellemeyi yerel sunucuyla baştan sona dener |
| `.\tools\measure-performance.ps1 -Exe <exe>` | Bellek/işlemci ölçümü |

Derleyici çıktıları `raporlar\derleme\`, ölçümler `raporlar\olcumler\` klasörüne yazılır.

## Son kullanıcı paketi

`build.ps1 -Paket` yalnızca gerekenleri toplar: iki exe, kullanılan GStreamer eklentileri, bunların bağımlı DLL'leri
(`dumpbin` ile bulunur), VC++ çalışma zamanı ve lisanslar. Koda yeni bir GStreamer öğesi eklenirse betikteki
`$Eklentiler` listesine de eklenmelidir.

## Sürüm çıkarma

Sürüm numaraları [SemVer](https://semver.org/lang/tr/) kurallarına uyar: `BÜYÜK.KÜÇÜK.YAMA`. Tek kaynak kök
`Cargo.toml` → `[workspace.package] version`; uygulama bunu `env!("CARGO_PKG_VERSION")` ile okur.

**Her değişiklikte:** kullanıcının fark edeceği her değişiklik aynı commit'te `CHANGELOG.md` → `## [Unreleased]`
altına, sade bir **İngilizce** cümleyle yazılır (Added / Changed / Fixed / Removed / Security). Eski davranışı bozan
satır `**BREAKING:**` ile başlar. Sürümü elle değiştirmeyin; betik değiştirir.

**Sürüm çıkarırken:**

```powershell
.\tools\release.ps1 -Kuru      # ne olacağını gösterir
.\tools\release.ps1 -Gonder    # sürümü yükseltir, commit + vX.Y.Z etiketi, GitHub'a gönderir
```

| CHANGELOG'daki madde | Otomatik düzey |
|---|---|
| `**BREAKING:**` | BÜYÜK (1.0.0 öncesinde KÜÇÜK) |
| Added, Changed, Removed | KÜÇÜK |
| Yalnızca Fixed, Security | YAMA |

Sürüme `-Ad "Kısa ad"` ile ad verilebilir; GitHub'daki başlık `RustKicket X.Y.Z - Kısa ad` olur.
Düzey `-Tur yama|kucuk|buyuk`, sürüm `-Surum 1.0.0-rc.1` ile elle verilebilir. Hiç etiket yokken ilk sürüm
`Cargo.toml`'daki sürümdür. Betik `main` dışında ve commit edilmemiş değişiklik varken çalışmaz.

**GitHub tarafı (`.github/workflows/release.yml`):** `vX.Y.Z` etiketi gelince etiket ile `Cargo.toml` sürümünün aynı
olduğunu denetler, sabit sürümlü GStreamer'ı (özeti doğrulanarak) ve gerekirse Inno Setup'ı kurar,
`build.ps1 -Test -Paket -Kurulum` çalıştırır ve GitHub Release'i oluşturur: başlık `RustKicket X.Y.Z`, notlar
`CHANGELOG.md`'deki o sürümün bölümü, ekler `RustKicket-X.Y.Z-setup.exe` ve `RustKicket-X.Y.Z-windows-x64.zip`.
Release önce taslak açılır; dosya adları ve GitHub'ın özetleri denetlendikten sonra yayımlanır.
Ayrı `.sha256` dosyası yüklenmez: özetler notlarda yazar, güncelleyici GitHub'ın her dosya için verdiği özeti
(`digest`) kullanır. Tireli sürümler (`-rc.1`) ön sürüm olarak yayımlanır; uygulama
bunları önermez. İlerleme: GitHub → Actions → Sürüm.

## Otomatik güncelleme

Kod: `app/src/guncelleme/`, ekran: `app/src/ui/guncelleme.rs`. Güncelleme kendiliğinden başlar.
Ekrandaki çarpı onu yalnızca o oturum için erteler (indirme bırakılır, hiçbir şey kurulmaz ve diske yazılmaz); ekran
güncellenene kadar her açılışta yeniden gelir. Ertelendikten sonra Ayarlar → Hakkında'daki elle denetim de ekranı açar.

1. **Denetim.** Her açılışta `github.com/nightbluees/RustKicket/releases/latest` adresinin yönlendiği etiket, çalışan
   sürümle SemVer'e göre karşılaştırılır (bu istek GitHub API sınırını harcamaz). Uygulama
   beklemeden açılır; denetim sürerken sağ altta küçük bir gösterge görünür, internet ya da GitHub yoksa bir şey
   olmaz. Yeni sürüm varsa notlar ve özet API'den, API sınırı dolmuşsa sürüm sayfasının dosya listesinden alınır.
2. **İndirme.** Ana ekran yerine güncelleme ekranı gelir, açık yayın ve sohbet kapatılır. Paket
   `%LOCALAPPDATA%\RustKicket\guncelleme`'ye iner; kesilirse temizlenip iki kez daha denenir. SHA-256 tutmazsa
   kurulmaz.
3. **Sınama.** Paket `tar.exe` ile açılır ve yeni exe `--surum-denetle <sürüm>` ile çalıştırılır: kitaplıkları
   yüklenmiyor ya da sürümü tutmuyorsa eski sürüme dokunulmadan vazgeçilir.
4. **Kurulum.** Uygulama temiz kapanır; yeni exe `--guncelleme-uygula <pid> <klasör>` ile eski süreci bekler, dosyaları
   önce `.yeni` adıyla hedefe yazar, sonra ad değiştirerek yerleştirir. Hata olursa hepsi geri alınır. Sonunda uygulama
   yeniden açılır.
5. **Kurulum tutmazsa** sonraki açılışta kendiliğinden yeniden denenmez (sonsuz döngü olmaz); "Tekrar dene" ve sürüm
   sayfası sunulur.

Her adım `%APPDATA%\RustKicket\gunlukler\updater.log` dosyasına UTC zaman damgasıyla yazılır.

`--guncelleme-uygula` ve `--surum-denetle` başka sürümlerce çağrıldığı için **anlamları değiştirilmez**. Geliştirme
derlemesi (`cargo run`) kendini güncellemez ve durdurulmaz. Depo **herkese açık değilse** GitHub 404 döner ve uygulama
"güncel" sayar.

**Adlandırma standardı** (uymayan sürüm kimseye önerilmez ya da kurulmaz):

| Ne | Biçim | Örnek |
|---|---|---|
| Etiket | `vX.Y.Z` (ön sürüm `vX.Y.Z-rc.1`, önerilmez) | `v0.7.0` |
| Paket | `RustKicket-X.Y.Z-<platform>.zip` | `RustKicket-0.7.0-windows-x64.zip` |
| Platform | `windows-x64`, `windows-arm64` (şu an yalnızca x64 yayımlanır) | |
| Kurulum sihirbazı | `RustKicket-X.Y.Z-setup.exe` (güncelleyici kullanmaz) | `RustKicket-0.7.0-setup.exe` |
| Zip içeriği | tek üst klasör; içinde `rustkicket.exe` ve `lib\rustkicket-giris.exe` | |

**Deneme:** `cargo test` indirme, doğrulama, yeniden deneme, geri alma ve ekran kararlarını denetler.
`.\tools\test-update.ps1` ise uygulamayı geçici klasörde gerçekten günceller:

| Senaryo | Beklenen |
|---|---|
| `tamam` | 99.0.0 iner, kurulur, uygulama yeniden açılır; kullanıcı dosyası kalır, eski kitaplık gider |
| `api` | GitHub API 403 verir; özet dosya listesinden alınır, güncelleme yine kurulur |
| `guncel` | Aynı sürüm: uygulama normal açılır |
| `kesik` | İlk iki indirme yarıda kopar, üçüncüsü tamamlanır |
| `ozet` | SHA-256 tutmaz: kurulmaz, geçici dosyalar silinir, eski sürüm bozulmaz |
| `calismaz` | Paketteki exe yanlış sürümde: kurulumdan önce yakalanır |
| `kilitli` | Bir dosya başka programda açık: geri alınır, eski sürüm açılır, döngüye girmez |
| `cevrimdisi` | Sunucu yok: uygulama açılır |

## Test kancaları

Yalnızca geliştirme içindir; ortam değişkeniyle açılır.

| Değişken | Etki |
|---|---|
| `RUSTKICKET_TEST_GUNCELLEME=<port>` | Güncellemeyi GitHub yerine `127.0.0.1:<port>`'tan alır (yalnızca geliştirme derlemesi) |
| `RUSTKICKET_TEST_SENARYO="<sn>:<adım>;…"` | Arayüzü fare/klavye olaylarıyla dener, `resim <png>` ile ekran görüntüsü alır; adımlar: `app/src/test_senaryosu.rs` (yalnızca geliştirme derlemesi) |
| `RUSTKICKET_TEST_OTURUM=<ad>` | Oturum açılmış gibi davranır; yalnızca `RUSTKICKET_TEST_WEB` `http://127.0.0.1:…` ise (yalnızca geliştirme derlemesi) |
| `RUSTKICKET_TEST_PERF=1` | 10 sn'de bir kare hızı günlüğü; oynatıcı sessiz |
| `RUSTKICKET_TEST_MOD=1` | Yayın açılınca ~45 sn'lik video/ses modu geçiş senaryosu (hızlı geçişler dahil) çalıştırır, sesin en uzun duraklamasını günlüğe yazar |
| `RUSTKICKET_TEST_KANAL=<ad>` ya da `ilk` | Açılışta kanalı açar |
| `RUSTKICKET_TEST_BOLGE=DE` | Önerilen kanallar için Windows bölgesi yerine bu ülke kodu |
| `RUSTKICKET_TEST_AYAR=gorunum` | Ayarları o sekmede açar |
| `RUSTKICKET_TEST_CPU_DONUSTUR=1` | Görüntü dönüşümünü işlemcide yapar |
| `RUSTKICKET_TEST_COKME=panik` ya da `yerel` | Çökme kaydını denemek için bilerek çöker |
