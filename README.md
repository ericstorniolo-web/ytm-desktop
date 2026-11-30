# YTM Desktop

A small desktop app for YouTube Music (Windows, macOS and Linux), built with [Tauri](https://tauri.app). It opens the official
music.youtube.com player in its own window, using the WebView2 engine that ships with Windows, so
the installer stays around 5 MB.

## Features (v0.1)

- Own window that remembers its size and position, and keeps you signed in.
- Closing the window hides it to the tray. Music keeps playing. Quit from the tray menu.
- Tray menu: show, mini player, play/pause, next, previous, quit. Left-click the tray icon to open.
- Mini player: small always-on-top window with cover art, track, artist, progress and controls.
  Drag it anywhere.
- Keyboard media keys and the Windows media overlay come from WebView2's built-in media support.
- Opening the app a second time brings the existing window forward.

No ad blocking. Use YouTube Music Premium for an ad-free experience.

## Getting the installer

Every push to `main` runs the **Build installers** workflow on GitHub Actions. Open the latest
run under the Actions tab and download the one for your system:

- `ytm-desktop-windows`: `.exe` installer.
- `ytm-desktop-macos`: `.dmg` (Apple Silicon and Intel). The app is unsigned, so macOS may say it
  is damaged. Run `xattr -cr "/Applications/YTM Desktop.app"` once after copying it in.
- `ytm-desktop-linux`: `.deb` for Debian/Ubuntu, or the `.AppImage` for anything else
  (`chmod +x` it first). The tray icon needs AppIndicator support in your desktop.
 Tagging a commit `v*`
(for example `v0.1.0`) also attaches the installer to a GitHub release.

## Building locally

Needs Node 22+, Rust (stable) and the Visual Studio C++ build tools.

```
npm install
npm run dev     # run with hot reload
npm run build   # make the installer in src-tauri/target/release/bundle/nsis
```

## Layout

- `src-tauri/src/lib.rs`: windows, tray, close-to-tray, commands.
- `src-tauri/src/inject.js`: runs in the YouTube Music page; reports the current track and clicks
  the page's own player buttons.
- `src/mini.html`: the mini player.
