# NFS Heat Music Player

A floating music player for macOS that sits on top of Need for Speed Heat (via Heroic / CrossOver), so you can play your own soundtrack while you race.

<!-- Screenshots go here once the app is running over the game -->

## What it does

- **Floating panel** — transparent window that stays on top of fullscreen games, street-racing themed UI
- **Your music** — reads MP3, M4A, FLAC, WAV, and OGG from `~/Music/NFS Heat Music Player` and any folders you add
- **Playback** — play, pause, previous, next, volume, with audio running in Rust (not the webview)
- **Reorder** — click the ≡ handle to pick up a song, click again to drop it somewhere else; arrow keys work too
- **Follows the game** — starts playing when NFS Heat opens, fades out when it closes
- **Shift+L** — fades out and pauses your music while racing, press again to fade back in (only active while the game is running)
- **Numpad 2** — the game's skip-track key also skips the music player's current song (passive listener, the game still gets the key)
- **Shift+K** — toggles the panel, **Esc** — closes it

## Keyboard shortcuts

| Key        | Action                                           |
| ---------- | ------------------------------------------------ |
| Shift+K    | Show / hide the panel                            |
| Esc        | Close the panel (or leave folder view)           |
| Shift+L    | Fade pause / resume (only while game is running) |
| Numpad 2   | Skip to next track (only while game is running)  |
| Arrow keys | Navigate the playlist                            |
| Enter      | Play the focused song                            |
| Home / End | Jump to first / last song                        |

## Setup

Requires [Rust](https://rustup.rs/) and [Node.js](https://nodejs.org/) (22+).

```bash
npm install
npx tauri dev
```

Put your music files in `~/Music/NFS Heat Music Player`, or use the **Add folder** button in the app.

### Permissions

- **Input Monitoring** — needed for the Numpad 2 passive listener. macOS will prompt on first launch.
- **NFS_PROCESS_NAME** — set this env var to override the default process name (`NeedForSpeedHeat`) for testing game detection:
  ```bash
  NFS_PROCESS_NAME=Safari npx tauri dev
  ```

## Stack

- [Tauri 2](https://tauri.app/) — Rust backend + webview frontend
- [React](https://react.dev/) + TypeScript + Vite
- [rodio](https://github.com/RustAudio/rodio) + [symphonia](https://github.com/pdeljanov/Symphonia) — audio playback
- [Barlow Condensed](https://fonts.google.com/specimen/Barlow+Condensed) — the street-racing font

## Building

```bash
npx tauri build
```

The `.dmg` ends up in `src-tauri/target/release/bundle/dmg/`.
