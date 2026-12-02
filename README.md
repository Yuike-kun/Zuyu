# ytm-iced (prototype v0.3)

A native YouTube Music client in Rust with an [iced](https://iced.rs) UI. No webview.

- **UI:** iced 0.14 (Nightfly — black/blue)
- **Search / queue generation:** `yt-dlp`
- **Playback:** `mpv`, controlled over its JSON IPC socket (audio-only for audio tracks, video enabled for video tracks)
- **Covers:** thumbnails from `i.ytimg.com`, cached in `~/.cache/ytm-iced/covers`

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
- **Infinite scroll:** each tab loads 20 results at a time; scrolling near the bottom fetches the next page. Search pages are cached on disk (`~/.cache/ytm-iced/search`, 24 h TTL) so repeat searches are instant.
- **Generated queue:** play any result and a queue of related tracks (YouTube's Mix/radio for
  that song) is built automatically. It tops itself up when fewer than ~3 tracks remain, so it
  keeps going. See the **Queue** tab; click any item to jump to it.
- **Album covers:** shown in the result list, the queue and the player bar.
- **Continue session:** the query, results, queue, position and volume are saved to
  `~/.local/state/ytm-iced/session.json` (every few seconds and on close). On the next launch the
  app restores them, paused. Press ▶ to resume from the saved position.
- **Crossfade:** the slider in the top-right sets 0-12 s (0 = off, default 5 s). About 15 s
  before the fade point the next track is loaded in a second mpv, paused and silent. At the fade
  point it is unpaused and both tracks are ramped with an equal-power curve (constant loudness),
  then the old one is stopped. Pressing next while the next track is already loaded does a short
  (max 3 s) crossfade instead of a hard cut. If the preload fails, it falls back to a normal cut.
- Play/pause, stop, previous/next, volume, seek (drag the progress slider; releases when you let go), auto-advance.
- **Mini player:** the `▾` button on the player bar collapses it to a slim row (cover, title/artist, prev, play/pause, next); `▴` expands it again.
- Closing the window stops mpv and saves the session.

## Known limitations

- Audio results come from YouTube Music search (songs); covers are video thumbnails
  (center-cropped), not square album art
- The generated queue is YouTube's Mix, not YT Music's own radio
- Crossfade only happens when the next track is already in the queue and loaded in time;
  jumping to a track by clicking it is a hard cut
- No login / library / playlists, no MPRIS media keys yet
- Keep `yt-dlp` updated; YouTube breaks it regularly
- Everything forces IPv4 (search, covers, mpv's yt-dlp hook) because broken IPv6 routes are common

## Next steps

1. Square album art and YT Music radio (search already uses YouTube Music)
2. MPRIS media keys and now-playing (`souvlaki`)
3. Persist the mini-player state and window size
4. Library and playlists via cookie auth
# Zuyu
