# ytm-iced (prototype v0.4)

A native YouTube Music client in Rust. Two front-ends share the same engine (yt-dlp search, mpv playback, MPRIS, crossfade):

- **`frontend/` + `src-tauri/`** — the **new web UI** (Tauri v2 + HTML/CSS/JS). This is the polished, modern interface.
- **`src/`** — the original iced 0.14 desktop UI (kept for reference).

Engine: `yt-dlp` (search + Mix/radio queue), `mpv` over JSON IPC (audio-only for songs, video for videos), covers from `i.ytimg.com`.

## Web UI (Tauri) — recommended

A desktop music app with a "studio hardware" direction: graphite surfaces, one warm amber accent, and a humanist sans. The app opens on **Home**, a welcome screen with quick actions. Tabs sit on the left by default and can be moved to a top bar from Settings (or the button at the bottom of the nav). The right panel holds now-playing, transport, volume, crossfade and the queue, and can be minimized to a slim rail. Themes: *System* (follows the OS), *Graphite*, *Paper*, *Midnight*, saved locally.

There's also a **Debug** tab (`Ctrl+Shift+D`) with live resource usage: CPU (this app + system), RAM (this app + system), and GPU (busy % + VRAM) read from `/proc`, `nvidia-smi`, or the DRM sysfs (`amdgpu`/`i915`).

**Playlists:** create playlists, add tracks from search results, and play tracks from any playlist. Playlists persist in your session.

**Search history:** recent searches are saved locally and shown as chips on the Home tab.

**Patch Notes** is a changelog tab. It currently reads the bundled `frontend/changelog-data.js`. To switch to live updates later, set `CHANGELOG_URL` in `app.js` to a hosted JSON file with the same shape; the bundled file stays as the offline fallback.

### Linux prerequisites (Debian/Ubuntu)

```bash
sudo apt install -y build-essential curl wget file pkg-config libssl-dev \
  libwebkit2gtk-4.1-dev libgtk-3-dev libayatana-appindicator3-dev librsvg2-dev
```

(Arch: `sudo pacman -S --needed base-devel webkit2gtk-4.1 gtk3 libappindicator-gtk3 librsvg`.)

### Windows prerequisites

- **mpv** and **yt-dlp** are downloaded automatically on first run if not found on `PATH`. No manual installation required.

### Run

```bash
cd src-tauri
cargo run --release
```

The frontend is embedded from `../frontend` at compile time, so no Node/npm or dev server is needed.

### Bundle

Linux (AppImage, .deb):

```bash
cargo install tauri-cli --version "^2"
cd src-tauri
cargo tauri build          # produces AppImage, .deb
```

Windows (MSI, NSIS):

```bash
cargo install tauri-cli --version "^2"
cd src-tauri
cargo tauri build          # produces .msi and .exe installer
```

### Layout

```
frontend/
  index.html   markup
  app.js       rendering + Tauri IPC (invoke/listen)
  changelog-data.js  bundled Patch Notes data (offline fallback)
  css/
    tokens.css      colour/spacing tokens + themes (graphite/paper/midnight)
    base.css        reset + document defaults
    controls.css    buttons, ranges, scrollbars, spinner/load bar, focus rings
    components.css  brand, tabs, lists, panels, settings, debug, modal
    layout.css      app grid, nav, main/right placement, responsive
src-tauri/
  src/main.rs      Tauri setup, managed state, engine/MPRIS threads
  src/commands.rs  #[tauri::command] endpoints (search, play, seek, …)
  src/engine.rs    playback engine: queue, crossfade, progress loop
  src/player.rs    mpv process + IPC + crossfade math
  src/search.rs    yt-dlp search + YouTube Mix queue + disk cache
  src/mpris.rs     media keys / now-playing (souvlaki)
  src/util.rs      paths + session persistence
  tauri.conf.json  window, bundle, frontendDist
  capabilities/    permissions (core:default)
```

The CSS files are plain CSS, loaded by `index.html` in that order. No build step.

## Original iced UI (v0.3)

## Dependencies (Arch Linux)

```bash
sudo pacman -S --needed base-devel rustup mpv yt-dlp deno \
  vulkan-icd-loader fontconfig libxkbcommon wayland openssl
rustup default stable
```

You also need a Vulkan driver for your GPU. No GPU / Vulkan problems? `ICED_BACKEND=tiny-skia cargo run`.

## Run

```bash
cargo run --release
```

## Project layout

```
src/
  main.rs     entry point + module wiring
  model.rs    data types (Track, Tab, Session, Msg) and constants
  app.rs      App state, update() logic, view/sidebar rendering
  search.rs   yt-dlp search (YouTube Music / YouTube), radio queue, on-disk cache
  player.rs   mpv process control + crossfade logic
  util.rs     paths (state/cache dirs), time formatting, HTTP client, cover fetch
  tests.rs    unit tests
```

## Features

- **Audio / Video tabs:** search results are split into two independent sources — **Audio** searches **YouTube Music** (`music.youtube.com/search?q=…#songs`) for songs, and **Video** searches YouTube (`ytsearch`, videos only). Audio tracks play audio-only (`--no-video`, `bestaudio`); video tracks play with video output (`best`).
- **Radio / Discover:** generates endless YouTube Mix queues from any song, artist, or genre.
- **Library & Playlists:** tabs ready for your saved tracks, albums, artists, and personal playlists (UI scaffolded).
- **Settings:** dedicated tab for appearance, playback, network, and privacy options.
- **Infinite scroll:** each tab loads 20 results at a time; scrolling near the bottom fetches the next page. Search pages are cached on disk (`~/.cache/ytm-iced/search`, 24 h TTL) so repeat searches are instant.
- **Generated queue:** play any result and a queue of related tracks (YouTube's Mix/radio for
  that song) is built automatically. It tops itself up when fewer than ~3 tracks remain, so it
  keeps going. The queue lives in the left sidebar; click any item to jump to it.
- **Now-playing sidebar:** the left sidebar shows the current track (cover, title, artist) at the
  top with the queue listed beneath it. On narrow windows it slides in as an overlay via the ☰ button.
- **Album covers:** shown in the result list, the sidebar (now-playing + queue) and the player bar.
- **Continue session:** the query, results, queue, position and volume are saved to
  `~/.local/state/ytm-iced/session.json` (every few seconds and on close). On the next launch the
  app restores them, paused. Press ▶ to resume from the saved position.
- **Crossfade:** the slider at the bottom of the sidebar sets 0-12 s (0 = off, default 5 s). About 15 s
  before the fade point the next track is loaded in a second mpv, paused and silent. At the fade
  point it is unpaused and both tracks are ramped with an equal-power curve (constant loudness),
  then the old one is stopped. Pressing next while the next track is already loaded does a short
  (max 3 s) crossfade instead of a hard cut. If the preload fails, it falls back to a normal cut.
- **Controls:** play/pause, stop, previous/next, volume, seek (drag the progress slider; releases when you let go), auto-advance — all using **Lucide SVG icons** (no icon font).
- **Mini player:** the `▾` button on the player bar collapses it to a slim row (cover, title/artist, prev, play/pause, next); `▴` expands it again.
- **MPRIS integration:** appears in system media controls (GNOME Shell, KDE Plasma, etc.), responds to media keys (Play/Pause, Next, Prev, Stop, Seek, Volume), shows now-playing with cover art.
- **AppImage:** single-file download that runs on any Linux distro (glibc ≥ 2.31). No install needed — just `chmod +x` and run.
- Closing the window stops mpv and saves the session.

## Known limitations

- Audio results come from YouTube Music search (songs); covers are video thumbnails
  (center-cropped), not square album art
- The generated queue is YouTube's Mix, not YT Music's own radio
- Crossfade only happens when the next track is already in the queue and loaded in time;
  jumping to a track by clicking it is a hard cut
- Library / Playlists / Settings tabs are UI scaffolds — persistence not yet implemented
- Keep `yt-dlp` updated; YouTube breaks it regularly
- Everything forces IPv4 (search, covers, mpv's yt-dlp hook) because broken IPv6 routes are common

## Installation

### AppImage (recommended, any distro)
```bash
# Download latest release from GitHub Releases
chmod +x ytm-iced-*.AppImage
./ytm-iced-*.AppImage
```
Optionally integrate with your desktop:
```bash
./ytm-iced-*.AppImage --appimage-install
```

### From source
```bash
git clone https://github.com/yourusername/ytm-iced
cd ytm-iced
cargo run --release
```

### Requirements
- **mpv** — audio/video playback backend
- **yt-dlp** — YouTube/YouTube Music extraction
- **Vulkan** GPU (or set `ICED_BACKEND=tiny-skia` for CPU rendering)
- **FUSE** (for AppImage) — usually pre-installed

## Next steps

1. Square album art and YT Music radio (search already uses YouTube Music)
2. Persist Library / Playlists / Settings data (SQLite + cookie auth)
3. Persist the mini-player state and window size
4. MPRIS cover art via `org.mpris.MediaPlayer2.Player.GetIcon`
# Zuyu
