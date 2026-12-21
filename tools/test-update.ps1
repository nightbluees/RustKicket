# RustKicket — otomatik güncellemeyi baştan sona dener (GitHub'a gitmez, kurulu uygulamaya dokunmaz).
#
#   .\tools\test-update.ps1                          bütün senaryolar
#   .\tools\test-update.ps1 -Senaryo tamam,ozet      yalnızca seçilenler
#                                                    (zip'ler hazırsa farklı senaryolar aynı anda ayrı ayrı çalışabilir)
#   .\tools\test-update.ps1 -Derleme                 exe'leri baştan derle (kod değiştiyse gerekir)
#
# Ne yapar: geçici klasörde uygulamanın iki GELİŞTİRME derlemesini hazırlar (biri bu sürüm, diğeri 99.0.0), yerel bir
# "GitHub" sunucusu açar ve eski sürümü RUSTKICKET_TEST_GUNCELLEME ile ona bakacak şekilde çalıştırır. Bu değişken
# yalnızca geliştirme derlemesinde vardır. Sonuç updater.log ve dosya özetlerinden denetlenir. Kitaplıklar
# target\paket\ içindeki son paketten alınır (önce .\tools\build.ps1 -Paket). Deneme sırasında uygulama penceresi
# birkaç kez açılıp kapanır.
param(
    [ValidateSet('tamam', 'api', 'guncel', 'kesik', 'ozet', 'calismaz', 'kilitli', 'cevrimdisi')]
    [string[]] $Senaryo = @('tamam', 'api', 'guncel', 'kesik', 'ozet', 'calismaz', 'kilitli', 'cevrimdisi'),
    [switch] $Derleme
)
$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = [Text.Encoding]::UTF8 } catch {}
$Kok = Split-Path -Parent $PSScriptRoot
$Is = Join-Path $Kok 'target\guncelleme-testi'
$YeniSurum = '99.0.0'
$EskiSurum = [regex]::Match([IO.File]::ReadAllText("$Kok\Cargo.toml"), '(?m)^version = "([^"]+)"').Groups[1].Value
$Utf8 = New-Object Text.UTF8Encoding($false)
$PaketAdi = "RustKicket-$YeniSurum-windows-x64"

$Paket = Get-ChildItem "$Kok\target\paket" -Directory -Filter 'RustKicket-*' -ErrorAction SilentlyContinue | Select-Object -Last 1
if (-not $Paket) { throw 'target\paket boş: önce .\tools\build.ps1 -Paket çalıştırın.' }
New-Item -ItemType Directory -Force $Is | Out-Null

# ---- İki sürümün exe'si (kaynak kopyası: deponun Cargo.toml dosyası değişmez, bağımlılıklar ortak klasörde bir kez derlenir)
function New-Exe([string] $surum) {
    $exe = "$Is\rustkicket-$surum.exe"
    if ((Test-Path $exe) -and -not $Derleme) { return $exe }
    $kaynak = "$Is\kaynak"
    if (Test-Path $kaynak) { Remove-Item -Recurse -Force $kaynak }
    New-Item -ItemType Directory -Force $kaynak | Out-Null
    foreach ($k in 'app', 'login-helper') { Copy-Item "$Kok\$k" "$kaynak\$k" -Recurse }
    Copy-Item "$Kok\Cargo.lock" $kaynak
    $cargo = [IO.File]::ReadAllText("$Kok\Cargo.toml") -replace '(?m)^version = "[^"]+"', "version = `"$surum`""
    [IO.File]::WriteAllText("$kaynak\Cargo.toml", $cargo, $Utf8)
    $gst = @($env:GSTREAMER_1_0_ROOT_MSVC_X86_64, "$env:LOCALAPPDATA\Programs\gstreamer\1.0\msvc_x86_64", 'C:\gstreamer\1.0\msvc_x86_64') |
        Where-Object { $_ -and (Test-Path "$_\lib\pkgconfig\gstreamer-1.0.pc") } | Select-Object -First 1
    if (-not $gst) { throw 'GStreamer geliştirme dosyaları bulunamadı (tools\setup-dev.ps1).' }
    $env:PKG_CONFIG = "$gst\bin\pkg-config.exe"
    $env:PKG_CONFIG_PATH = "$gst\lib\pkgconfig"
    $env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
    Write-Host "Derleniyor: $surum (geliştirme derlemesi)" -ForegroundColor Cyan
    Push-Location $kaynak
    try { cmd /c "cargo build --offline -p rustkicket --target-dir `"$Is\target`" 2>&1" | Select-Object -Last 3 | Out-Host } finally { Pop-Location }
    if ($LASTEXITCODE -ne 0) { throw 'Derleme başarısız' }
    Copy-Item "$Is\target\debug\rustkicket.exe" $exe -Force
    return $exe
}
$EskiExe = New-Exe $EskiSurum
$YeniExe = New-Exe $YeniSurum

function New-Zip([string] $exe, [string] $ad) {
    $zip = "$Is\$ad.zip"
    # exe ve paket değişmediyse hazır zip kullanılır
    if ((Test-Path $zip) -and (Get-Item $zip).LastWriteTime -ge (Get-Item $exe).LastWriteTime -and (Get-Item $zip).LastWriteTime -ge $Paket.LastWriteTime) { return $zip }
    if (Test-Path $zip) { Remove-Item -Force $zip }
    $k = "$Is\zip\$PaketAdi"
    if (Test-Path "$Is\zip") { Remove-Item -Recurse -Force "$Is\zip" }
    New-Item -ItemType Directory -Force "$Is\zip" | Out-Null
    Copy-Item $Paket.FullName $k -Recurse
    Copy-Item $exe "$k\rustkicket.exe" -Force
    Compress-Archive -Path $k -DestinationPath $zip -CompressionLevel Fastest
    return $zip
}
$ZipTamam = New-Zip $YeniExe 'tamam'
# Numarası tutmayan paket: içindeki exe hâlâ eski sürüm → kurulmadan önceki denemede yakalanmalı
$ZipCalismaz = New-Zip $EskiExe 'calismaz'

# ---- Yerel "GitHub": releases/latest yönlendirmesi, API, dosya listesi ve paket indirme
$Sunucu = {
    param($port, $zip, $tur, $surum, $paketAdi)
    $dinle = New-Object Net.HttpListener
    $dinle.Prefixes.Add("http://127.0.0.1:$port/")
    $dinle.Start()
    $bayt = [IO.File]::ReadAllBytes($zip)
    $sha = [BitConverter]::ToString([Security.Cryptography.SHA256]::Create().ComputeHash($bayt)).Replace('-', '').ToLowerInvariant()
    if ($tur -eq 'ozet') { $sha = '0' * 64 }
    $kok = "http://127.0.0.1:$port/depo"
    $indirme = 0
    while ($dinle.IsListening) {
        $c = $dinle.GetContext()
        $r = $c.Response
        try {
            $yol = $c.Request.Url.AbsolutePath
            if ($yol -eq '/dur') { $r.Close(); break }
            if ($yol -eq '/hazir') { $r.Close(); continue }
            $govde = $null
            if ($yol -eq '/depo/releases/latest') {
                $r.StatusCode = 302
                $r.RedirectLocation = "$kok/releases/tag/v$surum"
            } elseif ($yol -like '/api/releases/*') {
                if ($tur -eq 'api') { $r.StatusCode = 403 } else {
                    $govde = [Text.Encoding]::UTF8.GetBytes((@{
                        tag_name = "v$surum"; html_url = "$kok/releases/tag/v$surum"; draft = $false; prerelease = $false
                        body = "### Added`n`n- Test release for the updater, with a line long enough to be`n  continued on the next one (Settings → About).`n- Second item`n`n### Fixed`n`n- Third item`n`n---`nhidden"
                        assets = @(@{ name = "$paketAdi.zip"; size = $bayt.Length; digest = "sha256:$sha"; browser_download_url = "$kok/releases/download/v$surum/$paketAdi.zip" })
                    } | ConvertTo-Json -Depth 5))
                }
            } elseif ($yol -like '/depo/releases/expanded_assets/*') {
                $govde = [Text.Encoding]::UTF8.GetBytes("<a href=`"/depo/releases/download/v$surum/$paketAdi.zip`"></a><span>sha256:$sha</span>")
            } elseif ($yol -like '*.zip') {
                $indirme++
                $r.ContentLength64 = $bayt.Length
                # 'kesik': ilk iki indirme yarıda kopar
                $son = if ($tur -eq 'kesik' -and $indirme -le 2) { [int]($bayt.Length / 2) } else { $bayt.Length }
                for ($i = 0; $i -lt $son; $i += 262144) {
                    $r.OutputStream.Write($bayt, $i, [Math]::Min(262144, $son - $i))
                    Start-Sleep -Milliseconds 10
                }
                if ($son -lt $bayt.Length) { $r.Abort(); continue }
            }
            if ($govde) { $r.ContentLength64 = $govde.Length; if ($c.Request.HttpMethod -ne 'HEAD') { $r.OutputStream.Write($govde, 0, $govde.Length) } }
            $r.Close()
        } catch { try { $r.Abort() } catch {} }
    }
}

function Get-Surecler { Get-Process rustkicket -ErrorAction SilentlyContinue | Where-Object { $_.Path -like "$k\*" } }
function Stop-Surecler {
    foreach ($i in 1..20) {
        $s = Get-Surecler
        if (-not $s) { return }
        $s | Stop-Process -Force -ErrorAction SilentlyContinue
        Start-Sleep -Milliseconds 250
    }
}
function Wait-Gunluk([string] $log, [string] $aranan, [int] $sn) {
    $son = (Get-Date).AddSeconds($sn)
    while ((Get-Date) -lt $son) {
        $m = if (Test-Path $log) { [IO.File]::ReadAllText($log) } else { '' }
        if ($m -match $aranan) { return $true }
        # Güncelleme hata ekranında durduysa beklenen satır artık gelmez
        if ($m -match 'güncelleme hazırlanamadı') { return $false }
        Start-Sleep -Milliseconds 250
    }
    return $false
}
function Get-Ozet([string] $yol) { (Get-FileHash $yol -Algorithm SHA256).Hash }

$OzetEski = Get-Ozet $EskiExe
$OzetYeni = Get-Ozet $YeniExe
$sonuclar = @()
$onceki = @{}
foreach ($d in 'APPDATA', 'LOCALAPPDATA', 'RUSTKICKET_TEST_GUNCELLEME') { $onceki[$d] = [Environment]::GetEnvironmentVariable($d) }

foreach ($ad in $Senaryo) {
    Write-Host "`n== $ad" -ForegroundColor Cyan
    # Windows giden bağlantılara 49152 ve üstünü dağıtır: çakışmasın diye altından seçilir
    $port = 47991 + [array]::IndexOf(@('tamam', 'api', 'guncel', 'kesik', 'ozet', 'calismaz', 'kilitli', 'cevrimdisi'), $ad)
    $k = "$Is\calisma\$ad"
    if (Test-Path $k) { Remove-Item -Recurse -Force $k }
    New-Item -ItemType Directory -Force "$k\veri", "$k\yerel" | Out-Null
    Copy-Item $Paket.FullName "$k\uygulama" -Recurse
    $exe = "$k\uygulama\rustkicket.exe"
    Copy-Item $EskiExe $exe -Force
    # Güncellemenin dokunmaması gereken kullanıcı dosyası ve yeni pakette olmayan eski kitaplık
    [IO.File]::WriteAllText("$k\uygulama\notlarim.md", 'kullanici')
    [IO.File]::WriteAllText("$k\uygulama\eski-kitaplik.dll", 'eski')
    $log = "$k\veri\RustKicket\gunlukler\updater.log"

    $sunucuIsi = $null
    if ($ad -ne 'cevrimdisi') {
        $zip = if ($ad -eq 'calismaz') { $ZipCalismaz } else { $ZipTamam }
        $surum = if ($ad -eq 'guncel') { $EskiSurum } else { $YeniSurum }
        $sunucuIsi = Start-Job -ScriptBlock $Sunucu -ArgumentList $port, $zip, $ad, $surum, $PaketAdi
        # Sunucu yanıt verene kadar bekle
        $hazir = $false
        foreach ($i in 1..60) {
            try { [void](Invoke-WebRequest "http://127.0.0.1:$port/hazir" -UseBasicParsing -TimeoutSec 5); $hazir = $true; break } catch { Start-Sleep -Milliseconds 200 }
        }
        if (-not $hazir) { Remove-Job $sunucuIsi -Force; throw "yerel deneme sunucusu açılmadı (port $port)" }
    }
    $kilit = $null
    $hata = $null
    try {
        $env:APPDATA = "$k\veri"; $env:LOCALAPPDATA = "$k\yerel"; $env:RUSTKICKET_TEST_GUNCELLEME = "$port"
        Start-Process $exe -WorkingDirectory "$k\uygulama"
        $bekle = {
            param($aranan, $sn)
            if (-not (Wait-Gunluk $log $aranan $sn)) { throw "updater.log içinde beklenen satır yok: $aranan" }
        }
        switch ($ad) {
            { $_ -in 'tamam', 'api', 'kesik' } {
                & $bekle "v$YeniSurum güncelleme tamamlandı" 180
                & $bekle "v$YeniSurum denetlendi, güncel" 30
                if ((Get-Ozet $exe) -ne $OzetYeni) { throw 'exe değişmemiş' }
                if (Test-Path "$k\uygulama\eski-kitaplik.dll") { throw 'eski kitaplık kalmış' }
                if ($ad -eq 'kesik' -and ([regex]::Matches([IO.File]::ReadAllText($log), 'indirme başarısız').Count -ne 2)) { throw 'iki başarısız deneme bekleniyordu' }
                if ([regex]::Matches([IO.File]::ReadAllText($log), 'uygulama yeniden açıldı').Count -ne 1) { throw 'uygulama bir kez yeniden açılmalıydı' }
                if (-not (Get-Surecler | Where-Object { $_.Path -eq $exe })) { throw 'yeni sürüm açık değil' }
            }
            'guncel' { & $bekle 'denetlendi, güncel' 60 }
            'cevrimdisi' { & $bekle 'denetlenemedi: Ag' 60; Start-Sleep 2; if (-not (Get-Surecler)) { throw 'uygulama açık kalmadı' } }
            'ozet' {
                & $bekle 'güncelleme hazırlanamadı: Dogrulama' 120
                if (Test-Path "$k\yerel\RustKicket\guncelleme") { throw 'geçici dosyalar silinmemiş' }
            }
            'calismaz' { & $bekle 'güncelleme hazırlanamadı: Kurulum' 180 }
            'kilitli' {
                # Uygulama açılmadan kilitlenemez (DLL yüklenir); kullanılmayan bir dosya açık tutulur
                $kilit = [IO.File]::Open("$k\uygulama\BENI-OKU.txt", 'Open', 'Read', 'None')
                & $bekle 'geri alınıyor' 180
                & $bekle 'kurulumu tamamlanamamış, eski sürüm çalışıyor' 60
                Start-Sleep 3
                if ([regex]::Matches([IO.File]::ReadAllText($log), 'güncelleme başladı').Count -ne 1) { throw 'kendiliğinden yeniden denedi (döngü)' }
            }
        }
        if ($ad -notin 'tamam', 'api', 'kesik') {
            if ((Get-Ozet $exe) -ne $OzetEski) { throw 'eski exe bozulmuş' }
            if (-not (Test-Path "$k\uygulama\eski-kitaplik.dll")) { throw 'eski kitaplık kaybolmuş' }
            if (-not (Get-Surecler)) { throw 'uygulama açık değil' }
        }
        if ([IO.File]::ReadAllText("$k\uygulama\notlarim.md") -ne 'kullanici') { throw 'kullanıcı dosyası bozulmuş' }
        $artik = Get-ChildItem "$k\uygulama" -Recurse -File | Where-Object { $_.Extension -in '.eski', '.yeni' }
        if ($artik) { throw "geçici dosya kalmış: $($artik.Name -join ', ')" }
    } catch { $hata = "$_" } finally {
        foreach ($d in $onceki.Keys) { [Environment]::SetEnvironmentVariable($d, $onceki[$d]) }
        if ($kilit) { $kilit.Close() }
        Stop-Surecler
        if ($sunucuIsi) {
            # İstek bekleyen dinleyici Stop-Job ile ~2 dk'da kapanıyor: kendisi çıksın
            try { [void](Invoke-WebRequest "http://127.0.0.1:$port/dur" -UseBasicParsing -TimeoutSec 5) } catch {}
            [void](Wait-Job $sunucuIsi -Timeout 5)
            Remove-Job $sunucuIsi -Force
        }
    }
    if (Test-Path $log) { [IO.File]::ReadAllLines($log) | ForEach-Object { Write-Host "  $_" -ForegroundColor DarkGray } }
    if ($hata) { Write-Host "HATA: $hata" -ForegroundColor Red } else { Write-Host 'TAMAM' -ForegroundColor Green }
    $sonuclar += [pscustomobject]@{ Senaryo = $ad; Sonuc = if ($hata) { "HATA: $hata" } else { 'TAMAM' } }
}
$sonuclar | Format-Table -AutoSize | Out-String | Write-Host
if ($sonuclar | Where-Object { $_.Sonuc -ne 'TAMAM' }) { exit 1 }
