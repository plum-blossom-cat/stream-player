<p align="center">
  <img src="app-icon.svg" width="96" height="96" alt="Stream Player logo" />
</p>

# Stream Player

A player for Windows, macOS, Android phones and Android TV for HLS, DASH and IPTV playlists, with custom request headers and ClearKey / Widevine / PlayReady configuration. Built with Tauri 2, SvelteKit (Svelte 5) and Shaka Player.

> **Credits.** This is a rebuild of [**sirat-o/stream_player**](https://github.com/sirat-o/stream_player) by Sirat, which is itself a modified version of [**MirazMac/Media-Stream-Player**](https://github.com/MirazMac/Media-Stream-Player). The stream, header, DRM and M3U handling build on their work. This version adds a new interface, a rewritten player and the fixes listed below. Released under the original MIT license; see [LICENSE](LICENSE).

## Screenshots

![Workspace: paste a stream URL, add headers and DRM keys, then play](docs/screenshots/workspace.png)

| Player | Multiple audio tracks |
| --- | --- |
| ![Player with custom controls](docs/screenshots/player.jpg) | ![Audio track menu listing every language and codec](docs/screenshots/audio-tracks.png) |
| **Playlist channels** | **Library** |
| ![Channel browser with search and group filters](docs/screenshots/channels.png) | ![Saved profiles and playback history](docs/screenshots/library.png) |
| **Settings** | **Light theme** |
| ![Settings with theme and playback options](docs/screenshots/settings.png) | ![Workspace in the light theme](docs/screenshots/workspace-light.png) |

<sub>Shown with public test streams from Mux and the Shaka Player demo assets.</sub>

## Download

All downloads are on the [latest release](../../releases/latest) page.

### Windows

Get `stream-player.exe`. It's a single standalone file, so there's nothing to install: put it anywhere and run it.

- Needs the Microsoft **WebView2 Runtime**. It's built into Windows 11 and most up-to-date Windows 10 PCs. If the app doesn't open, install the [Evergreen WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).
- The exe isn't code-signed, so Windows SmartScreen may warn on first run. Choose **More info → Run anyway**, or build it yourself (below).
- Your profiles, history, playlists and settings are stored in `%LOCALAPPDATA%\com.mas.player`, not in the exe, so replacing the exe keeps them.

### macOS

Get `stream-player-<version>-macos-universal.dmg`. It runs natively on Apple Silicon and Intel Macs with macOS 11 Big Sur or newer. Open the disk image and drag **Stream Player** into Applications.

The app isn't notarized by Apple, so the first launch is blocked:

1. Open Stream Player once. macOS says it can't verify the developer; click **Done**.
2. Open **System Settings → Privacy & Security**, scroll down, and click **Open Anyway** next to Stream Player.

If macOS instead says the app "is damaged and can't be opened", that's the same quarantine check. Run this in Terminal, then open the app normally:

```sh
xattr -dr com.apple.quarantine "/Applications/Stream Player.app"
```

Encrypted streams on macOS: the built-in browser engine (WebKit) has no ClearKey module, so the app decrypts ClearKey streams itself (see below). Widevine and PlayReady don't work on macOS.

### Android phones and Android TV

Get `stream-player-<version>-android.apk`. The same app runs on phones, tablets and Android TV (Android 7 or newer, 64-bit and 32-bit ARM, and x86_64). For a phone you can take the smaller `stream-player-<version>-android-arm64.apk` instead; it fits almost every phone from the last several years.

- **Phone or tablet:** open the APK on the device and allow installing from that source when Android asks.
- **Android TV:** copy the APK to a USB stick and open it with a file manager, or sideload it from a computer with `adb install stream-player-<version>-android.apk`. It appears in the TV launcher with its own banner.

On phones the app has its own touch layout: a link bar docked at the bottom, a tab bar, and sheets for stream options. Streams open fullscreen in landscape; Back closes the player. Press Home while a stream plays, or tap the picture-in-picture button, to keep watching in a floating window (Android 8 or newer).

On TV, use the remote: the D-pad moves between buttons, **OK** selects (on a text field it opens the keyboard), **Back** closes the player or goes back. In the player, OK pauses, left and right seek, down brings up the controls, and the remote's play/pause, fast-forward, rewind and channel up/down keys work too.

The app uses Android's system WebView. On old devices whose WebView is no longer updated, playback still works but a few layout details may look slightly off.

## Updates

The app looks for a new [release](https://github.com/plum-blossom-cat/stream-player/releases) when it opens and shows a notice if there is one. Update from **Settings, App updates**; you can turn the check off there too.

- **Windows:** downloads the new exe, puts it in place of the old one and restarts.
- **Android:** downloads the right APK and opens Android's installer. The first time, Android asks you to allow installs from Stream Player.
- **macOS:** opens the release page, where you download the new `.dmg`.

Downloads come only from this repository and must match the SHA-256 checksum GitHub lists for the file. Versions up to 2.0.5 don't have the updater, so install the next one by hand.

## Build it yourself

### 1. Install the tools (once)

| Tool | Why | Get it |
| --- | --- | --- |
| **Node.js 20 or newer** (LTS) | Builds the interface | <https://nodejs.org> |
| **Rust** (stable, via rustup) | Builds the desktop app | <https://rustup.rs> |
| **Microsoft C++ Build Tools** | Rust needs the MSVC linker on Windows | [Visual Studio Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/), choose the **Desktop development with C++** workload |
| **WebView2 Runtime** | Renders the app (Windows only) | Already on Windows 11; see the link above for Windows 10 |
| **Xcode Command Line Tools** | Compiler and linker (macOS only, replaces the C++ Build Tools) | Run `xcode-select --install` in Terminal |
| **Android Studio** | Android SDK, NDK and a JDK (Android builds only) | <https://developer.android.com/studio>; in SDK Manager add **NDK (Side by side)** |
| **Git** | Gets the source | <https://git-scm.com> |

Tauri's [prerequisites guide](https://v2.tauri.app/start/prerequisites/) covers the same steps with screenshots.

### 2. Get the code and dependencies

```sh
git clone https://github.com/plum-blossom-cat/stream-player.git
cd stream-player
npm install
```

### 3. Run or build

```sh
npm run tauri dev                      # run the app with hot reload while you edit
npm run tauri build -- --no-bundle     # build the standalone exe
npm run tauri build                    # build installers (.msi and setup .exe)
```

| Command | Output |
| --- | --- |
| `npm run tauri build -- --no-bundle` | `src-tauri/target/release/stream-player.exe` |
| `npm run tauri build` | `src-tauri/target/release/bundle/msi/*.msi` and `src-tauri/target/release/bundle/nsis/*-setup.exe` |

On a Mac, `npm run tauri build` produces `Stream Player.app` and a `.dmg` in `src-tauri/target/release/bundle/`. For one app that runs on both Apple Silicon and Intel:

```sh
rustup target add aarch64-apple-darwin x86_64-apple-darwin
npm run tauri build -- --target universal-apple-darwin
```

Every published release gets its macOS build from [`.github/workflows/macos.yml`](.github/workflows/macos.yml), which runs this on a GitHub-hosted Mac and attaches the `.dmg` to the release.

The first build downloads and compiles the Rust dependencies and takes a few minutes. Later builds take well under a minute.

#### Android

The Android project lives in `src-tauri/gen/android`. Point the build at Android Studio's tools first (Windows paths shown; adjust the NDK version to the one you installed):

```powershell
$env:JAVA_HOME    = "C:\Program Files\Android\Android Studio\jbr"
$env:ANDROID_HOME = "$env:LOCALAPPDATA\Android\Sdk"
$env:NDK_HOME     = "$env:ANDROID_HOME
dk.3.13750724"
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
```

```sh
npm run tauri android dev                                         # run on a connected device or emulator
npm run tauri android build -- --apk                              # release APK for all CPU types
npm run tauri android build -- --apk --target aarch64 armv7 x86_64 # the same set the releases use
```

The APK lands in `src-tauri/gen/android/app/build/outputs/apk/universal/release/`. To sign release builds, create a keystore and add `src-tauri/gen/android/keystore.properties` (ignored by git) with `storeFile`, `storePassword`, `keyAlias` and `keyPassword`; without it the release APK is unsigned and Android won't install it. Debug builds (`--debug`) are always signed with Android's debug key.

### Other useful commands

```sh
npm run dev                    # interface only, in a browser at http://localhost:1420
npm run check                  # type-check the Svelte code
npx tauri icon app-icon.svg    # regenerate every app icon after editing app-icon.svg
```

In a plain browser, Referer, Origin, Cookie and User-Agent headers can't be sent and servers must allow CORS. The desktop and Android apps route requests through Rust, so neither limit applies there.

## What's new in this version

### Player
- **Fullscreen works properly.** The original player asked an element inside a transformed `<dialog>` to go fullscreen. Inside WebView2 that only fills the webview, so the app resized the window afterwards; the two raced, and the transparent shadowed window left a frame with rounded corners. Now the window itself goes fullscreen (shadow off first) and the player covers it. Browsers use the standard Fullscreen API. See `src/lib/player/fullscreen.js`.
- Esc leaves fullscreen first and only closes the player on the next press.
- New custom controls: seek bar with buffered range and hover time, live badge with "Go live", volume (mouse wheel works), quality, audio track, subtitles, speed, picture in picture and stream stats.
- **Multiple audio tracks.** Every audio track is listed separately: language, label, role, stereo or 5.1, and codec. Switch with the audio button or the A key. The app remembers your language for the next stream.
- Channel up / down while watching a playlist (N / P, Page Up / Page Down).
- Adaptive bitrate is on by default (the original locked streams to one quality).
- Errors explain what went wrong and offer Try again and Edit stream.

### ClearKey without a DRM module
ClearKey streams include their keys, so when the system's browser engine has no ClearKey support (WebKit on macOS) the app decrypts the video itself. Each fragmented-MP4 segment is decrypted with WebCrypto and rewritten to look unencrypted before playback. It supports the `cenc`, `cbcs` and `cbc1` schemes, inline `kid:key` pairs and ClearKey license servers, in DASH and HLS. Encrypted WebM and MPEG-TS segments still need the engine's own ClearKey. Stream stats (I) show which path is used. See `src/lib/player/clearkey.js`.

### Fixes
- Widevine / PlayReady certificate URLs were passed as raw bytes; they now use `serverCertificateUri`.
- Inline ClearKey accepted only one `kid:key` pair; several now work.
- URLs pasted with leading spaces failed with "unsupported scheme"; URLs are now cleaned on paste and before playing.
- Error text from servers was injected as raw HTML.
- The Tauri HTTP loader was registered for `blob:` URLs, which it can't fetch.
- The Rust and npm versions of the HTTP plugin were mismatched, which blocked `tauri build`.

### Interface
- New "instrument panel" design on true black (AMOLED), with a single yellow action colour, plus a light theme.
- Navigation lives in the custom title bar.
- Workspace: one large stream field that understands pasted cURL commands and `url|referer=…&drmScheme=clearkey&drmLicense=…` links, with headers, DRM and Shaka config below.
- Library: profiles and history together, with filter, edit, save-from-history and delete.
- Playlists: add by URL, open a file, or drop an `.m3u` onto the window. The channel browser has search, group filters and channel numbers, and handles large lists.

## Keyboard shortcuts in the player

| Key | Action |
| --- | --- |
| Space or K | Play or pause |
| F, F11 or double-click | Fullscreen |
| Esc | Leave fullscreen, then close |
| ← → | Back or forward 10 s |
| ↑ ↓ | Volume |
| M | Mute |
| A | Next audio track |
| C | Subtitles |
| N / P | Next or previous channel |
| I | Stream stats |

## Project layout

```
src/
  lib/
    player/
      engine.js            Shaka setup, headers, DRM, error messages
      fullscreen.js        Window or element fullscreen
      audio.js             Audio track naming and remembered choice
      player.svelte.js     Global player state and channel queue
    components/
      PlayerStage.svelte   Video, controls, menus, shortcuts
      TitleBar.svelte      Window chrome and navigation
      Logo.svelte          App mark
    stream.js              Stream model, validation, paste parsing, storage
    m3uParser.js           M3U / KODIPROP / EXTVLCOPT / EXTHTTP parsing (from the original project)
    TauriFetchLoader.js    Shaka network plugin over the Tauri HTTP client (from the original project)
  routes/                  Workspace, Library, Playlists, Settings
src-tauri/                 Rust shell and app icons
app-icon.svg               Source for every app icon
```

## License

MIT. The original copyright notice from [sirat-o/stream_player](https://github.com/sirat-o/stream_player) is kept in [LICENSE](LICENSE).
