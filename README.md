# NFS Heat Music Player

A floating music player for macOS that sits on top of Need for Speed Heat (via Heroic / CrossOver), so you can play your own soundtrack while you race.

<!-- Screenshots go here once the app is running over the game -->

## What it does

- **Floating panel** — transparent window that stays on top of the fullscreen game without minimizing it, street-racing themed UI
- **Your music** — reads MP3, M4A, FLAC, WAV, and OGG (Vorbis, not Opus) from `~/Music/NFS Heat Music Player` and any folders you add; songs it cannot decode are skipped
- **Playback** — play, pause, previous, next, volume, and song progress, with audio running in Rust (not the webview)
- **Reorder** — click the ≡ handle to pick up a song, click again to drop it somewhere else; arrow keys work too
- **Shuffle** — randomizes the list and restarts the current song at the top; turn it off to get your order back
- **Repeat** — starts the playlist over after the last song; with it on, skipping past the last song also goes back to the top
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

While the panel is open over the game, the arrow keys, Enter, Esc, Home, and End go to the panel instead of the game. They go back to normal when you close the panel or switch to another app.

### Known limits

- Folder changes (added or removed) and playlist order are not saved; they reset when the app restarts.
- **Add folder** opens a macOS dialog, which takes focus and may minimize the game. Add folders before you start playing.
- Over the game, holding an arrow key moves one row only.

## Download

Get the `.dmg` from the [latest release](https://github.com/iagojsilva/nfs-heat-music-player/releases/latest), open it, and drag the app to Applications. It needs a Mac with Apple silicon.

The app is not notarized, so macOS blocks it the first time. Open it once, then go to System Settings → Privacy & Security and click **Open Anyway**.

## Development

Requires [Rust](https://rustup.rs/) and [Node.js](https://nodejs.org/) (22+).

```bash
npm install
npx tauri dev
```

Put your music files in `~/Music/NFS Heat Music Player`, or use the **Add folder** button in the app.

### Permissions

**Input Monitoring** is needed for the Numpad 2 passive listener. macOS will prompt on first launch. The other shortcuts need no permission.

### Testing without the game

Set `NFS_PROCESS_NAME` to treat another app as the game (the default is `NeedForSpeedHeat`):

```bash
NFS_PROCESS_NAME=Safari npx tauri dev
```

### Checks

CI runs these on every pull request:

```bash
npm run format:check && npm run lint && npm test && npm run build
```

```bash
cd src-tauri && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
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
