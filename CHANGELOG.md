# Changelog

All notable changes to RustKicket are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and version numbers follow
[Semantic Versioning](https://semver.org/). Each version's section is copied as-is into the GitHub release notes.

New changes go under `## [Unreleased]`, in the matching section: **Added**, **Changed**, **Fixed**, **Removed**,
**Security**. A line describing a change that breaks earlier behaviour starts with `**BREAKING:**`. Making a release:
[docs/DEVELOPMENT.md](docs/DEVELOPMENT.md#sürüm-çıkarma).

## [Unreleased]

## [0.13.0] — 2026-12-31 — Keyboard shortcuts and full language filter

### Added

- Keyboard shortcuts while watching: F for full screen, M to mute or unmute, F5 to reload only the stream (chat stays
  connected). Space, M and F5 also work in the mini player. They are ignored while you type and when a key is held down.
- The language filter in Browse now offers all 55 languages that Kick has, in alphabetical order, with your own languages at
  the top. Search in the list ignores accents ("cin" finds "Çince").
- Settings > Shortcuts lists every keyboard shortcut and what it does.
- "Support the developer" card in Settings > About, with a Buy Me a Coffee button that opens in your browser. RustKicket
  contacts nothing until you click it and never handles payment details.

### Changed

- Space pauses and resumes the stream again.
- Pointing at LIVE or the delay in the player now explains in plain words how far behind the live stream you are, using the
  measured delay.
- Player button tooltips show their shortcut key.
- Settings > About shows the current app logo, with the version neatly aligned next to the name.

### Fixed

- Ctrl+Alt+Q no longer closes the app.
- Filtering by English (India) showed no streams.

### Removed

- The version number at the bottom of the Settings sidebar. It is still shown in Settings > About.

## [0.12.0] — 2026-12-29 — Chat replies, mentions and slow mode

### Added

- Reply to chat messages: point at a message for Reply, Mention and Copy, or double-click it to reply. Replies in chat show
  the original message above them; click it to jump to the original.
- Messages that mention you or reply to you are highlighted in green.
- Slow mode status above the message box, with a countdown on the send button. You can keep typing while you wait.
- "Latest messages" button with a new-message count when the chat is scrolled up.

### Changed

- Pausing and resuming is done only with the on-screen play/pause button, in both the main and the mini player.
- The sign in the middle of a paused stream is now a pause icon.
- Followed channels show who is live much sooner after startup: live status now comes with the follow list instead of a
  separate request per channel. The regular refresh also sends far fewer requests to Kick.
- Chat no longer moves while you are scrolled up or using a message's buttons.
- The "Signed in" and "Kick follow list loaded" notices no longer appear on every startup, only when you sign in or refresh
  the list yourself.
- The highlights in Settings → About now include the mini player and the new chat features.

### Fixed

- Clicking the video no longer pauses the stream, and double-clicking goes straight to full screen without interrupting
  playback.
- A quick second click after closing a menu or panel, or on the control bar, no longer switches to full screen by accident.
- Double-clicking the mini player to return to the main window no longer pauses the stream when its controls were hidden.
- The slow mode countdown now follows live interval changes, skips moderators and broadcasters, and starts when Kick rejects
  a message for being sent too fast.

### Removed

- The Space shortcut for play/pause.

## [0.11.0] — 2026-12-28 — Full-area theater mode, lighter audio mode

### Changed

- New stream loading screen: a single smooth ring with the real progress in the middle, and no explanatory text. The
  percentage comes from what has actually happened (channel found, quality list received, connected, first data, buffer
  filling), so it stops when the connection stalls and shows 100% only once the first picture is on screen. The mini player
  shows the same ring, and if a stream stalls while playing, the ring shows how much of the buffer has refilled.
- The live latency setting now explains both modes in plain language: how far behind live each one plays (about 3-5 seconds
  for Low latency, about 20-30 seconds for Stable), why, and what to expect in return. How the modes work has not changed.
- Theater mode now shows only the video, filling the whole area next to the chat like on the Kick website. The channel info
  and follow button below the video are back when you leave theater mode (T or Esc).

### Fixed

- The loading indicator no longer disappears for a moment, leaving a black picture, just before the stream starts.
- Opening a stream in audio mode no longer decodes the hidden picture on the graphics card.

## [0.10.0] — 2026-12-27 — Mini player

### Added

- Mini player (picture-in-picture): the new button in the player controls moves the stream to a small window that stays on
  top of other apps. It can be dragged and resized, keeps the video's shape, and has pause, mute, "back to main window" and
  close buttons that hide by themselves. You can keep browsing in the main window, or minimize it, while the stream plays.
  The same video is moved between the windows, so the stream is not reopened and does not use extra memory.

### Fixed

- A category that Kick has made unavailable on your connection (for example Slots & Casino in some places) now says so,
  instead of claiming that nobody is live.
- Searching categories with one or two letters no longer shows an error; the most watched categories are searched by name.

## [0.9.2] — 2026-12-25 — Simpler top menu

### Removed

- The "Followed Channels" tab was removed from the top menu because it cluttered the menu.

## [0.9.1] — 2026-12-24 — New logo, faster startup, end-to-end optimization

### Changed

- New RustKicket logo in the app icon, the installer and the project page.
- Starting the app uses far less processor time: a Windows component that scans every installed program is no longer loaded
  until the first stream or card preview is prepared. In that case start-up went from about 2.5 s of processor time to 0.7 s
  on the test machine.
- Loading spinners no longer redraw the whole window at the monitor's refresh rate.
- Video frames reuse their memory instead of allocating several megabytes for each one, and the ambient light is computed
  almost three times faster.

### Fixed

- Sound no longer goes silent after switching from audio mode back to video. Each stream now controls its own volume instead of
  sharing the audio device's setting, so opening or closing one no longer mutes the other.
- Switching back to video, or reconnecting, no longer fails at random when Kick reports a slightly different bitrate for the
  source quality.
- Fonts for Japanese, Korean, emoji and other characters missing from the built-in font are now looked up in the background
  instead of pausing the window the first time they appear.
- The window no longer freezes for about a tenth of a second when the first stream is opened right after the app starts.

## [0.9.0] — 2026-12-22 — Continuous audio mode and new settings

### Changed

- Switching between video and audio mode no longer interrupts the sound. Turning the picture off is immediate and keeps the
  same connection; it used to restart the stream and go silent for up to four seconds. Turning it back on prepares the
  picture in the background while the sound keeps playing.
- Settings has a new design: a wider panel with a sidebar, related options grouped in one card, a short description under each
  playback and latency choice, a single control for the interface scale, and account and update status in one row each.
- Settings now closes with Esc or by clicking outside it. The interface scale slider also works with the arrow keys.
- On/off switches and drop-down arrows respond more smoothly.

### Fixed

- Video qualities in the player menu are listed from highest to lowest; 720p60 could appear above 1080p.
- The text in the chat message box is vertically centered again.
- The live dot in the collapsed side panel is green like everywhere else, instead of red.
- Arabic text that wraps onto several lines now reads from top to bottom. The end of the sentence used to appear on the
  first line, for example in Settings, the side panel, information cards, long stream titles and chat messages.
- Channels you follow no longer disappear from the side panel, and pinned ones no longer lose their pin, when Kick does not
  answer for some of them at startup. The list now comes from a few requests instead of one more request per channel.
- A followed channel that is live is no longer shown as offline for two minutes after a single failed request.
- If Kick briefly refuses to give a channel's information, the stream is retried up to three times before an error is shown.
- You stay signed in when Kick can't confirm your account at startup because of a temporary block.
- The Kick channel page (follow, subscribe) is no longer closed after five and a half minutes; it stays open up to 15 minutes.
- Leaving a stream while it was buffering could keep its connections open for eight more seconds.
- Chat emotes no longer all turn into text at once and reload in chats with many different emotes.
- The Arabic word "الله" was drawn as an empty space.
- Interface scale percentages and the live latency value now follow the number format of the selected language.
- Log files saved under the app's old name are now cleaned up after seven days like the others.
- Japanese, Korean, Chinese, Thai and other scripts, symbols and emoji were drawn as empty space in chat, stream titles and
  names. They are now shown, emoji in color, using the fonts that come with Windows.
- In the White theme the offline channel card and audio mode no longer fade to gray, and the shading behind the player
  controls no longer sticks out of the rounded corners.
- Short notifications no longer cover the chat message box and its Send button.

## [0.8.0] — 2026-12-21 — Tasarım iyileştirmeleri ve gizlilik seçenekleri

### Added

- Watch History switch in Settings → General, on by default. When it is off, the streams you watch are not saved and the
  Recently Watched section disappears; the channels saved earlier come back when you turn it on again.
- The theme picker in Settings → Appearance shows a small preview of each theme.

### Changed

- Refreshed interface in all three themes: one set of buttons, menus, cards and icons with the same corners, spacing and
  hover, pressed, selected and keyboard focus states everywhere.
- Sorting and the language filter are now two compact buttons next to the page title. The filter button shows how many
  languages are selected.
- Settings are grouped into cards, each with its own description and control.

### Fixed

- Clearing Recently Watched now also removes the saved profile picture addresses of those channels.
- A thin black line under the top menu in the light theme.

## [0.7.0] — 2026-12-21

### Added

- Automatic updates: RustKicket checks for a new version every time it starts. If there is one, an update screen shows
  the release notes and live download progress, then installs the new version and restarts the app by itself.
- A small indicator in the bottom right corner while RustKicket checks for updates; the app opens without waiting.
- `updater.log` in the log folder records every step of an update with a timestamp.

### Changed

- A new version is now installed without asking first. The X on the update screen postpones it; the screen returns at every
  start until the app is updated. If GitHub can't be reached, the app keeps working as usual.

### Removed

- The "Skip this version" option and the switch that turned off the update check.

### Fixed

- Updates could not be downloaded while GitHub's request limit was reached.
- If an update can't be installed, the previous version is restored, the app says so and offers to try again.
- Arabic text was drawn with the letters of each word in reverse order.

### Security

- A downloaded package is checked against its SHA-256 digest and test-run before any installed file is changed.

## [0.6.0] — 2026-12-20

### Added

- Cinematic lighting: a soft glow around the video that follows the colors of the stream and reaches the left panel, the
  chat and the top menu. On by default; the switch is in Settings → Appearance and in the player's settings menu.

### Changed

- Recommended channels now follow your region and language: someone in Turkey sees featured Turkish channels instead of
  the most watched streams worldwide. The region comes from your Windows settings and is never sent anywhere; Kick is
  only asked for streams in that language.
- New top menu with its own icon set: Home, Following, Browse and Search in the center. Labels collapse to icons in
  narrow windows, and the same links were removed from the left panel.
- Channel info under the video: followers and viewers now sit next to each other below the channel name, and the stream
  title, category and tags have their own card. Long titles are shown in full.

### Fixed

- The follower count of a channel was missing because Kick changed how it sends the number.

## [0.5.0] — 2026-12-17

### Changed

- Design improvements.

## [0.4.1] — 2026-12-15

### Fixed

- Stability improvements.

## [0.4.0] — 2026-12-15

### Changed

- Performance improvements.

## [0.3.1] — 2026-12-14

### Fixed

- Bug fixes and stability improvements.

## [0.3.0] — 2026-12-13

### Added

- Windows installer: each release now also ships `RustKicket-X.Y.Z-setup.exe`. It needs no administrator rights,
  installs to your user folder, adds Desktop and Start menu shortcuts and appears in Installed apps. Installing over an
  earlier version keeps your settings and sign-in. When you uninstall, it asks whether to also delete your settings
  and sign-in data. The zip package is still available.
- Settings → About has action buttons under the header. Release notes, Source code and Report an issue open in your
  default browser. "Copy system info" copies a detailed diagnostic report for bug reports: app version and build,
  install type, Windows version, architecture, Rust compiler, GStreamer and WebView2 versions, display, memory use,
  connection status (Kick account, stream list, chat, video, update check) and basic settings. The report contains no
  account name, computer name or folder paths.
- The Kick cookie banner no longer appears in the sign-in and channel page windows. It is hidden, not accepted.

### Changed

- Settings → About is tidier: the "Check for updates" button lines up with the text above and below it and looks like
  a button, the green strip above the header card is gone, the last highlight card spans the full width, the section
  heading reads "Overview", and the description is shorter and more factual.
- The version number now appears only in the About header badge and the update card; it was removed from the
  Settings footer and the legal note.
- Settings → Appearance is tidier: the three theme buttons have the same width, theme descriptions sit in a neat card
  with aligned rows, the AMOLED Black description is clearer, the redundant "Applied immediately and remembered" note
  is gone, and the interface scale card's value, badge and −/+ buttons line up.
- The Settings window is more polished and consistent: a narrower side menu gives the content more room, the title bar
  is more compact, every tab uses the same card style, corner radius and section spacing, description text is easier
  to read, unselected choice buttons have a subtle outline, the interface scale slider is slimmer with a solid green
  handle, the scroll bar is thinner, and the window shrinks to fit small screens and large interface scales.
- The update card in Settings → About has more space between the status line, the button and the checkbox.
  "Check for updates" now has a refresh icon.
- Settings icons are more consistent: General uses a gear and Video a play icon. About sits in its own group, apart
  from the settings tabs.

### Removed

- The Close bar at the bottom of the Settings window; close it with the × button in the top-right corner. The freed
  space goes to the settings content.

### Fixed

- The bottom of every Settings tab is no longer cut off, and cards no longer touch the scroll bar.
