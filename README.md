# YTM Desktop

A small desktop app for YouTube Music (Windows, macOS and Linux), built with [Tauri](https://tauri.app). It opens the official
music.youtube.com player in its own window, using the system's own web engine (WebView2 on
Windows, WebKit on macOS and Linux), so the installers stay small.

## Features

- Own window that remembers its size and position, and keeps you signed in.
- Closing the window hides it to the tray. Music keeps playing. Quit from the tray menu.
- Tray menu: show, mini player, play/pause, next, previous, quit. Left-click the tray icon to open.
- Mini player: small always-on-top window with cover art, track, artist, progress and controls.
  Drag it anywhere.
- Media keys and the system's now-playing controls, through the web engine's media support.
- Opening the app a second time brings the existing window forward.

No ad blocking. Use YouTube Music Premium for an ad-free experience.

## Getting the installer

Download the latest version from the repository's **Releases** page. Builds of every push to
`main` are also under the Actions tab (**Build installers** workflow). Pick the one for your system:

- Windows: the `.exe` installer. SmartScreen may warn because it is unsigned: More info, Run anyway.
- macOS: the `.dmg` (Apple Silicon and Intel). The app is unsigned, so macOS may say it
  is damaged. Run `xattr -cr "/Applications/YTM Desktop.app"` once after copying it in.
- Linux: the `.deb` for Debian/Ubuntu, or the `.AppImage` for anything else
  (`chmod +x` it first). The tray icon needs AppIndicator support in your desktop.

## Making a release

1. Update the version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json`,
   and add a section to `CHANGELOG.md`.
2. On GitHub, go to Releases, then Draft a new release. Pick or create a tag (for example
   `v1.0.0`), write the notes, and publish.
3. The workflow builds all three platforms and attaches every installer to that release in about
   15 minutes.

To attach installers to a release that already exists, open Actions, pick **Build installers**,
click Run workflow, and enter the release's tag.

## Building locally

Needs Node 22+ and Rust (stable), plus the Visual Studio C++ build tools on Windows, Xcode
command line tools on macOS, or the WebKitGTK and AppIndicator dev packages on Linux.

```
npm install
npm run dev     # run with hot reload
npm run build   # make installers in src-tauri/target/release/bundle/
```

## Layout

- `src-tauri/src/lib.rs`: windows, tray, close-to-tray, commands.
- `src-tauri/src/inject.js`: runs in the YouTube Music page; reports the current track and clicks
  the page's own player buttons.
- `src/mini.html`: the mini player.
- `src-tauri/icons/app-icon-source.png`: source for the icon set (`npx tauri icon <file>`).
