<div align="center">

<h1>
  <picture>
    <source media="(prefers-color-scheme: light)" srcset="docs/images/logo-light.png">
    <img alt="RustKicket" src="docs/images/logo-dark.png" width="200">
  </picture>
</h1>

**A lightweight, fast and privacy-respecting Windows desktop client for Kick.**

**English** · [Türkçe](README.tr.md) · [Español](README.es.md) · [Português](README.pt.md) · [Русский](README.ru.md) · [العربية](README.ar.md)

![Platform](https://img.shields.io/badge/platform-Windows%2010%20%7C%2011-0078D6?logo=windows)
![Language](https://img.shields.io/badge/language-Rust-B7410E?logo=rust)
![License](https://img.shields.io/badge/license-MIT-green)
![Telemetry](https://img.shields.io/badge/telemetry-none-brightgreen)

[Features](#features) · [Screenshots](#screenshots) · [Installation](#installation) · [Account options](#account-options-optional) ·
[Privacy & security](#privacy--security) · [Building](#building-from-source)

</div>

https://github.com/user-attachments/assets/5e5dd6bb-17c6-4648-be42-80ede45722f1

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/showcase-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/showcase-light.png">
  <img alt="RustKicket: a lightweight, fast and privacy-respecting desktop client for Kick. No account needed, zero telemetry, 100% Rust, open source." src="docs/images/showcase-dark.png" width="100%">
</picture>

> [!NOTE]
> RustKicket is an independent project. It is not an official Kick product and is not affiliated with Kick.

## Why RustKicket?

- **No account needed.** Open a stream and watch. Signing up, signing in or configuring anything is never required.
- **Lightweight.** Written entirely in Rust; no browser engine runs inside the main app. Memory use is typically 200–220 MB and generally stays under 250 MB, depending on stream quality and your system.
- **No ads, no telemetry.** The app only talks to Kick's servers (plus GitHub for updates), and every test run checks this automatically.
- **Your password never enters the app.** If you choose to sign in, you do it on Kick's own page, in a separate window.
- **Low latency.** By default you watch about 3–4 seconds behind the broadcast, close to Kick's own web player. [How it works](#live-latency)

## Features

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/features-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/features-light.png">
  <img alt="Features: browse, watch, read chat, local favorites, themes and six languages work without an account; sending messages and the Kick follow list need an optional sign-in." src="docs/images/features-dark.png" width="100%">
</picture>

| Area | What you get | Account needed? |
|---|---|---|
| **Browse** | Live streams and categories, channel search, language filter, sorting, live preview on cards | No |
| **Watch** | Quality selection, theater mode, fullscreen, Stable / Low latency mode, audio-only mode, channel info with followers and viewers | No |
| **Mini player** | Move the stream to a small, always-on-top window (picture-in-picture) that you can drag and resize; keep browsing or minimize the main window while it plays | No |
| **Cinematic lighting** | A soft glow around the video that follows the colors of the stream and reaches the left panel, the chat and the top menu. On by default; switch it off in Settings → Appearance or in the player menu | No |
| **Recommended channels** | Suggestions in the left panel follow your region and language. The region is read from your Windows settings and is never sent anywhere | No |
| **Top menu** | Home, Browse and Search in the center; labels collapse to icons in narrow windows | No |
| **Read chat** | Badges, emotes, chat rules; closing chat fully disconnects it | No |
| **Local favorites** | Save channels with the star button; the list is kept only on this computer | No |
| **Send chat messages** | Chat with your Kick account | Yes ([optional](#account-options-optional)) |
| **Kick follow list** | Channels you follow on Kick and their live status; follow / unfollow with Kick's own button | Yes ([optional](#account-options-optional)) |
| **Appearance** | Three themes (AMOLED Black, Dark, Light), 70–130% interface scale | No |
| **Languages** | English, Türkçe, Español, Português, Русский, العربية | No |

Kick makes some categories (for example Slots & Casino) unavailable on some connections. RustKicket tells you when that happens and does not bypass it.

**Do my views count?** As far as we can tell, watching in RustKicket does not currently add to a channel's viewer count. Kick's website reports its viewers over a connection of its own, and we know of no official way for third-party apps to do the same. Imitating the website could look like a view bot, so RustKicket doesn't do it. We will add support once Kick allows it. Until then, if you want to be counted, watch on Kick's website.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/themes-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/themes-light.png">
  <img alt="Themes and languages: AMOLED Black, Dark and Light themes, 70–130% interface size, six languages." src="docs/images/themes-dark.png" width="100%">
</picture>

## Live latency

In **Low latency** mode (the default), RustKicket usually plays about **3–4 seconds** behind the broadcast. A standard HLS player starts three target durations back, which is about 18 seconds on Kick.

- **Starts at the live edge.** Kick's playlists announce upcoming video segments in advance (`EXT-X-PREFETCH`), and standard players ignore those lines. RustKicket uses them: playback starts in the segment that is still being produced, and the data is played as it arrives.
- **Opens quickly.** On a fast connection the buffer is filled from segments that are already finished, and the surplus is skipped before playback starts, so the stream opens sooner without falling further behind. You can change this in Settings → Video.
- **A buffer that adapts.** It starts at 3 seconds. If your connection stalls, it grows in steps up to 8 seconds, then shrinks again and returns to the live edge.
- **Measured, not estimated.** The delay is calculated from the broadcast timestamps in the stream and shown live in the player bar.
- **Picture quality is not traded for speed.** Quality is never lowered automatically, and it is the same in both modes. **Stable** mode plays further back, for unreliable connections.

**Compared with Kick's web player:** in a side-by-side test on one stream (December 2026), RustKicket ran about 1.5 seconds behind it. Much of that is deliberate: RustKicket keeps about 3 seconds of video ready, Kick's player about 2, which leaves more room to absorb short network hiccups. Results vary with the stream and your connection.

## Screenshots

Real screenshots of the app with the English interface. Click an image to see it in full size. Streams, names and chat messages belong to their owners.

<p align="center">
  <a href="docs/images/screenshots/watch.webp"><img src="docs/images/screenshots/watch.webp" alt="Watching with cinematic lighting" width="100%"></a><br>
  <sub><b>Watching with cinematic lighting</b></sub>
</p>

<table>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/home.webp"><img src="docs/images/screenshots/home.webp" alt="Home" width="100%"></a><br><sub><b>Home</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/categories.webp"><img src="docs/images/screenshots/categories.webp" alt="Browse: categories" width="100%"></a><br><sub><b>Browse: categories</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/category.webp"><img src="docs/images/screenshots/category.webp" alt="Category page" width="100%"></a><br><sub><b>Category page</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/player-menu.webp"><img src="docs/images/screenshots/player-menu.webp" alt="Player menu: quality, audio mode, cinematic lighting" width="100%"></a><br><sub><b>Player menu: quality, audio mode, cinematic lighting</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/theater.webp"><img src="docs/images/screenshots/theater.webp" alt="Theater mode" width="100%"></a><br><sub><b>Theater mode</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/theme-dark.webp"><img src="docs/images/screenshots/theme-dark.webp" alt="Dark theme" width="100%"></a><br><sub><b>Dark theme</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/theme-light.webp"><img src="docs/images/screenshots/theme-light.webp" alt="Light theme" width="100%"></a><br><sub><b>Light theme</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-general.webp"><img src="docs/images/screenshots/settings-general.webp" alt="Settings: General" width="100%"></a><br><sub><b>Settings: General</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-appearance.webp"><img src="docs/images/screenshots/settings-appearance.webp" alt="Settings: Appearance" width="100%"></a><br><sub><b>Settings: Appearance</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-video.webp"><img src="docs/images/screenshots/settings-video.webp" alt="Settings: Video" width="100%"></a><br><sub><b>Settings: Video</b></sub></td>
  </tr>
  <tr>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-account.webp"><img src="docs/images/screenshots/settings-account.webp" alt="Settings: Account" width="100%"></a><br><sub><b>Settings: Account</b></sub></td>
    <td width="50%" align="center"><a href="docs/images/screenshots/settings-about.webp"><img src="docs/images/screenshots/settings-about.webp" alt="Settings: About" width="100%"></a><br><sub><b>Settings: About</b></sub></td>
  </tr>
</table>

## Installation

**Requirements:** Windows 10 or 11 (64-bit). Signing in with a Kick account also needs Microsoft Edge WebView2,
which comes preinstalled on Windows 11.

1. Download `RustKicket-<version>-setup.exe` from the [Releases](../../releases) page.
2. Run it. No administrator rights are needed; it installs to your user folder and adds Desktop and Start menu
   shortcuts.

**Portable version:** download `RustKicket-<version>-windows-x64.zip` instead, extract it to any folder and run
`rustkicket.exe`.

The GStreamer components needed for video are included in both. To uninstall, use Windows Settings → Apps; for the
portable version, simply delete the folder. To remove your personal data as well, see
[Where is data stored?](#where-is-data-stored)

## Account options (optional)

RustKicket has three levels of use. The default needs no account; the other two are entirely optional and can be
turned on or off at any time.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/account-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/account-light.png">
  <img alt="Account options: Guest (default), Kick account (optional) and your own developer app (advanced), plus how Kick sign-in works in a separate window." src="docs/images/account-dark.png" width="100%">
</picture>

### 1. Without an account (default)

Nothing to set up. Browsing, search, watching, reading chat, local favorites and all settings work without an
account. At this level no session data is stored on your computer.

### 2. Sign in with your Kick account

**What it adds:** sending chat messages, your Kick follow list, following / unfollowing on Kick.

**How it works:**

- When you click **Sign in with your Kick account**, Kick's real sign-in page opens in a separate window. You type
  your password and two-factor code directly into Kick.
- Once you are signed in, that window and the browser process behind it close completely.
- The app only receives the session key Kick issues after sign-in. It is stored encrypted in Windows Credential
  Manager.
- When you **Sign out**, the session key, the sign-in window's cookies and the local copy of your follow list are
  deleted.

### 3. Your own developer app (advanced)

Most users don't need this. If you have created your own Kick developer app, you can enter its details to load
lists from Kick's official API and sign in through official OAuth.

1. Create a developer app on Kick and set its redirect URL to:
   `http://localhost:53682/callback`
2. In RustKicket, open **Settings → Account**, expand the **Advanced** section and enter your **Client ID** and
   **Client Secret**.

| Detail | Value |
|---|---|
| Sign-in method | OAuth 2.1 (Authorization Code + PKCE) |
| Requested scopes | `user:read`, `chat:write` |
| Client Secret | Kept in Windows Credential Manager; never written to the settings file or logs |
| Access token | Memory only; the refresh token is kept in Credential Manager |

You can remove these details at any time from **Settings → Account**; the app goes back to working without an
account.

## Privacy & security

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/privacy-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/privacy-light.png">
  <img alt="Privacy and security: RustKicket connects only to Kick's servers, with no analytics, ads, crash reports or trackers, and the privacy tests check this on every run." src="docs/images/privacy-dark.png" width="100%">
</picture>

- **No telemetry.** No analytics, crash reporting, ads or tracking code. Every `cargo test` run checks the
  dependencies and every network address in the source code ([app/tests/gizlilik.rs](app/tests/gizlilik.rs)).
- **Kick only.** The app connects only to Kick's servers (including its video and image servers). The one exception is updates: at every start the app asks GitHub for the latest version, and downloads and installs it if there is a new one. Nothing about you is sent.
- **No passwords.** Sign-in happens on Kick's own page, in a separate process.
- **Secrets stay protected.** Session keys and the Client Secret are stored only in Windows Credential Manager;
  they are never written to the settings file, logs or error messages.
- **Access protections are respected.** No attempt is made to bypass Kick's bot or access protections (Cloudflare,
  Kasada). Protected actions are performed on Kick's own page.
- **No embedded keys.** The source code contains no API keys. Your own developer app details stay on your computer.

If you find a security issue, please report it privately to the repository owner instead of opening a public issue.

### Where is data stored?

| Location | Contents |
|---|---|
| `%APPDATA%\RustKicket` | Settings and local database (favorites, local copy of the follow list) |
| `%APPDATA%\RustKicket\gunlukler` | Logs (last 7 days) and `cokme.log` (crash log) |
| `%LOCALAPPDATA%\RustKicket` | Image cache (up to 40 MB) |
| Windows Credential Manager | Entries named `RustKicket/…`: session key, Client Secret (only if used) |

> [!TIP]
> You can attach a log file when reporting a bug. Take a look before sharing it: it contains the names of the
> channels you watched.

### Advanced configuration

Some internal addresses on Kick's website can change without notice. If that happens, they can be updated without
rebuilding the app by using a `%APPDATA%\RustKicket\uclar.json` file. The file is optional; only the fields that
change need to be written, and addresses outside Kick are ignored:

```json
{ "mesaj_gonder": "/api/v3/messages/send/{oda}" }
```

## Building from source

**Requirements:** Rust (MSVC), Visual Studio Build Tools (C++) and the GStreamer development files.
This script installs whatever is missing:

```powershell
.\tools\setup-dev.ps1
```

| Command | What it does |
|---|---|
| `cargo run` | Runs the development build |
| `cargo test` | Unit tests and the privacy check |
| `cargo build --release` | `target\release\rustkicket.exe` |
| `cargo build --release --no-default-features` | Build without video (no GStreamer needed) |
| `.\tools\build.ps1 -Test -Paket` | Test + build + distribution package (`dist\*.zip`) |

The developer documentation and source code comments are in Turkish.
More: [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) · Code structure: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) ·
Contributing: [CONTRIBUTING.md](CONTRIBUTING.md) · Changelog: [CHANGELOG.md](CHANGELOG.md)

### Project layout

```
app/          Main application (src: source, tests: tests, assets: fonts and icon)
login-helper/ Sign-in window helper (separate program; runs only while signing in)
tools/        Build, packaging and measurement scripts
docs/         Documentation and test results
```

## License

The source code is licensed under [MIT](LICENSE). Bundled components (GStreamer, FFmpeg, fonts and others) are
subject to their own licenses: [docs/THIRD-PARTY-LICENSES.md](docs/THIRD-PARTY-LICENSES.md).
