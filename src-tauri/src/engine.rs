use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::mpsc;
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use serde_json::json;
use tauri::{AppHandle, Emitter, Manager};

use crate::backend::{DesktopBackend, PlayerBackend};
use crate::model::{Playlist, Session, Track, DEFAULT_CROSSFADE};
#[cfg(target_os = "linux")]
use crate::mpris::{MediaCmd, MprisCommand};
use crate::player::{
    crossfade_action, CfAction, Fade,
};
use crate::util;

#[cfg(target_os = "linux")]
type MprisTx = Option<mpsc::Sender<MprisCommand>>;

#[cfg(not(target_os = "linux"))]
type MprisTx = Option<()>;

pub struct AppState {
    pub inner: Mutex<Inner>,
    pub metrics: Mutex<crate::metrics::MetricsCollector>,
}

#[derive(Serialize, Clone)]
pub struct Snapshot {
    pub query: String,
    pub audio_results: Vec<Track>,
    pub video_results: Vec<Track>,
    pub queue: Vec<Track>,
    pub queue_pos: Option<usize>,
    pub playlists: Vec<Playlist>,
    pub recently_played: Vec<Track>,
    pub audio_format: String,
    pub audio_bitrate: String,
    pub playing: bool,
    pub position: f64,
    pub duration: f64,
    pub volume: f32,
    pub crossfade: f32,
    pub status: String,
    pub radio_loading: bool,
}

pub struct Inner {
    pub query: String,
    pub audio_results: Vec<Track>,
    pub video_results: Vec<Track>,
    pub queue: Vec<Track>,
    pub queue_pos: Option<usize>,
    pub playlists: Vec<Playlist>,
    pub recently_played: Vec<Track>,
    pub audio_format: String,
    pub audio_bitrate: String,
    pub playing: bool,
    pub position: f64,
    pub duration: f64,
    pub volume: f32,
    pub crossfade: f32,
    pub sock_n: u32,
    pub radio_gen: u64,
    pub radio_loading: bool,
    pub wait_next: bool,
    pub status: String,
    pub mpris_tx: MprisTx,
    pub backend: Box<dyn PlayerBackend>,
    pub preload_failed: Option<()>,
    pub fade: Option<Fade>,
}

impl Inner {
    pub fn new() -> Self {
        Self {
            query: String::new(),
            audio_results: Vec::new(),
            video_results: Vec::new(),
            queue: Vec::new(),
            recently_played: Vec::new(),
            audio_format: "mp3".to_string(),
            audio_bitrate: "192k".to_string(),
            playing: false,
            position: 0.0,
            duration: 0.0,
            volume: 70.0,
            crossfade: DEFAULT_CROSSFADE,
            queue_pos: None,
            playlists: Vec::new(),
            sock_n: 0,
            radio_gen: 0,
            radio_loading: false,
            wait_next: false,
            status: String::new(),
            mpris_tx: None,
            backend: Box::new(DesktopBackend::new()),
            preload_failed: None,
            fade: None,
        }
    }

    pub fn set_mpris(&mut self, tx: mpsc::Sender<MprisCommand>) {
        self.mpris_tx = Some(tx);
    }

    pub fn apply_session(&mut self, s: Session) {
        self.query = s.query;
        self.audio_results = s.audio_results;
        self.video_results = s.video_results;
        self.queue = s.queue;
        self.queue_pos = s.queue_pos.filter(|i| *i < self.queue.len());
        self.playlists = s.playlists;
        self.recently_played = s.recently_played;
        self.audio_format = if s.audio_format.is_empty() {
            "mp3".to_string()
        } else {
            s.audio_format
        };
        self.audio_bitrate = if s.audio_bitrate.is_empty() {
            "192k".to_string()
        } else {
            s.audio_bitrate
        };
        self.position = s.position;
        self.volume = s.volume.unwrap_or(self.volume);
        self.crossfade = s.crossfade.unwrap_or(self.crossfade);
        self.duration = self
            .queue_pos
            .and_then(|i| self.queue.get(i))
            .and_then(|t| t.duration)
            .unwrap_or(0.0);
        self.status = "Session restored. Press play to continue.".into();
        self.update_mpris();
    }

    pub fn snapshot(&self) -> Snapshot {
        Snapshot {
            query: self.query.clone(),
            audio_results: self.audio_results.clone(),
            video_results: self.video_results.clone(),
            queue: self.queue.clone(),
            queue_pos: self.queue_pos,
            playlists: self.playlists.clone(),
            recently_played: self.recently_played.clone(),
            audio_format: self.audio_format.clone(),
            audio_bitrate: self.audio_bitrate.clone(),
            playing: self.playing,
            position: self.position,
            duration: self.duration,
            volume: self.volume,
            crossfade: self.crossfade,
            status: self.status.clone(),
            radio_loading: self.radio_loading,
        }
    }

    fn current_track(&self) -> Option<&Track> {
        self.queue_pos.and_then(|i| self.queue.get(i))
    }

    fn new_sock(&mut self) -> PathBuf {
        self.sock_n += 1;
        #[cfg(unix)]
        {
            std::env::temp_dir().join(format!(
                "ytm-iced-{}-{}.sock",
                std::process::id(),
                self.sock_n
            ))
        }
        #[cfg(not(unix))]
        {
            PathBuf::from(format!(
                "ytm-iced-{}-{}",
                std::process::id(),
                self.sock_n
            ))
        }
    }

    fn kill_all(&mut self) {
        self.backend.stop();
    }

    pub fn save_session(&self) {
        let session = Session {
            query: self.query.clone(),
            audio_results: self.audio_results.clone(),
            video_results: self.video_results.clone(),
            queue: self.queue.clone(),
            queue_pos: self.queue_pos,
            position: self.position,
            volume: Some(self.volume),
            crossfade: Some(self.crossfade),
            playlists: self.playlists.clone(),
            recently_played: self.recently_played.clone(),
            audio_format: self.audio_format.clone(),
            audio_bitrate: self.audio_bitrate.clone(),
        };
        util::save_session(&session);
    }

    pub fn update_mpris(&self) {
        #[cfg(target_os = "linux")]
        {
            let Some(tx) = &self.mpris_tx else { return };
            let Some(track) = self.current_track() else {
                let _ = tx.send(MprisCommand::Clear);
                return;
            };
            let pos = Duration::from_secs_f64(self.position.clamp(0.0, self.duration.max(0.0)));
            let dur = track.duration.map(Duration::from_secs_f64);
            let _ = tx.send(MprisCommand::SetMetadata {
                title: track.title.clone(),
                artist: track.artist.clone(),
                album: "YouTube Music".to_string(),
                duration: dur,
                position: pos,
                playing: self.playing,
            });
        }
    }

    pub fn start_playback(&mut self, idx: usize, start: f64) {
        let Some(track) = self.queue.get(idx).cloned() else {
            return;
        };
        self.kill_all();
        self.preload_failed = None;
        match self.backend.start_playback(&track, start, self.volume) {
            Ok(()) => {
                self.queue_pos = Some(idx);
                self.playing = true;
                self.position = start;
                self.duration = track.duration.unwrap_or(0.0);
                self.status = format!("Playing: {}", track.title);
                self.add_to_recently_played(track.clone());
            }
            Err(e) => {
                self.status = format!("Could not start playback: {e}");
                return;
            }
        }
        self.update_mpris();
        self.save_session();
    }

    fn finish_fade(&mut self) {
        self.backend.finish_fade();
    }

    pub fn toggle(&mut self) {
        self.finish_fade();
        self.playing = !self.playing;
        self.backend.seek(self.position);
        self.update_mpris();
        self.save_session();
    }

    pub fn stop(&mut self) {
        self.kill_all();
        self.playing = false;
        self.position = 0.0;
        self.update_mpris();
        self.save_session();
    }

    pub fn go_next(&mut self) {
        match self.queue_pos {
            Some(i) if i + 1 < self.queue.len() => self.start_playback(i + 1, 0.0),
            Some(_) => {
                self.wait_next = true;
                self.status = "Generating more tracks…".into();
            }
            None => {}
        }
    }

    pub fn prev(&mut self) {
        if let Some(i) = self.queue_pos {
            if i > 0 {
                self.start_playback(i - 1, 0.0);
            }
        }
    }

    pub fn seek_to(&mut self, secs: f64) {
        self.position = secs.max(0.0);
        if let Err(e) = self.backend.seek(secs.max(0.0)) {
            self.status = format!("Seek failed: {e}");
        }
        self.update_mpris();
    }

    pub fn set_volume(&mut self, v: f32) {
        self.volume = v.clamp(0.0, 100.0);
        if let Err(e) = self.backend.set_volume(self.volume) {
            self.status = format!("Set volume failed: {e}");
        }
        self.update_mpris();
    }

    pub fn set_crossfade(&mut self, v: f32) {
        self.crossfade = v.clamp(0.0, 12.0);
        if self.crossfade < 0.5 {
            self.backend.stop();
        }
    }

    pub fn list_playlists(&self) -> Vec<Playlist> {
        self.playlists.clone()
    }

    pub fn list_recently_played(&self) -> Vec<Track> {
        self.recently_played.clone()
    }

    fn add_to_recently_played(&mut self, track: Track) {
        self.recently_played.retain(|t| t.id != track.id);
        self.recently_played.insert(0, track);
        if self.recently_played.len() > 20 {
            self.recently_played.truncate(20);
        }
    }

    pub fn create_playlist(&mut self, name: String) -> usize {
        let id = format!("pl-{}", std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0));
        let idx = self.playlists.len();
        self.playlists.push(Playlist { id, name, tracks: Vec::new() });
        idx
    }

    pub fn rename_playlist(&mut self, playlist_idx: usize, name: String) -> bool {
        if let Some(p) = self.playlists.get_mut(playlist_idx) {
            p.name = name;
            true
        } else {
            false
        }
    }

    pub fn delete_playlist(&mut self, playlist_idx: usize) -> bool {
        if playlist_idx < self.playlists.len() {
            self.playlists.remove(playlist_idx);
            true
        } else {
            false
        }
    }

    pub fn add_to_playlist(&mut self, playlist_idx: usize, source: &str, track_idx: usize) -> bool {
        let track = match source {
            "video" => self.video_results.get(track_idx).cloned(),
            _ => self.audio_results.get(track_idx).cloned(),
        };
        let Some(track) = track else {
            return false;
        };
        if let Some(pl) = self.playlists.get_mut(playlist_idx) {
            if !pl.tracks.iter().any(|t| t.id == track.id) {
                pl.tracks.push(track);
                true
            } else {
                false
            }
        } else {
            false
        }
    }

    pub fn remove_from_playlist(&mut self, playlist_idx: usize, track_idx: usize) -> bool {
        if let Some(pl) = self.playlists.get_mut(playlist_idx) {
            if track_idx < pl.tracks.len() {
                pl.tracks.remove(track_idx);
                true
            } else {
                false
            }
        } else {
            false
        }
    }

    pub fn play_playlist_track(&mut self, playlist_idx: usize, track_idx: usize) -> bool {
        let Some(track) = self.playlists.get(playlist_idx).and_then(|p| p.tracks.get(track_idx)).cloned() else {
            return false;
        };
        self.kill_all();
        self.preload_failed = None;
        match self.backend.start_playback(&track, 0.0, self.volume) {
            Ok(()) => {
                let pl_tracks: Vec<Track> = self.playlists.get(playlist_idx)
                    .map(|p| p.tracks.clone())
                    .unwrap_or_default();
                let start_idx = pl_tracks.iter().position(|t| t.id == track.id).unwrap_or(0);
                let mut new_queue: Vec<Track> = pl_tracks[start_idx..].to_vec();
                new_queue.extend(self.queue.clone());
                self.queue = new_queue;
                self.queue_pos = Some(0);
                self.playing = true;
                self.position = 0.0;
                self.duration = track.duration.unwrap_or(0.0);
                self.status = format!("Playing: {}", track.title);
                self.update_mpris();
                self.save_session();
                true
            }
            Err(e) => {
                self.status = format!("Could not start playback: {e}");
                false
            }
        }
    }

    fn poll_progress(&mut self) {
        match self.backend.position() {
            Ok(p) => self.position = p,
            Err(_) => {}
        }
        if let Ok(d) = self.backend.duration() {
            self.duration = d;
        }
    }

    fn crossfade_step(&mut self) {
        if self.crossfade < 0.5
            || !self.playing
            || self.duration <= 0.0
        {
            return;
        }
        let Some(pos) = self.queue_pos else { return };
        let next_idx = pos + 1;
        if next_idx >= self.queue.len() {
            return;
        }

        let remaining = self.duration - self.position;
        match crossfade_action(remaining, self.crossfade as f64, false) {
            CfAction::Wait => {}
            CfAction::Begin => self.begin_crossfade(self.crossfade),
            CfAction::Preload => {}
        }
    }

    fn begin_crossfade(&mut self, secs: f32) {
        if self.playing {
            self.playing = true;
            self.position = 0.0;
            self.duration = self.current_track()
                .and_then(|t| t.duration)
                .unwrap_or(0.0);
            self.status = format!("Playing: {}", self.current_track()
                .map(|t| t.title.clone())
                .unwrap_or_default());
            self.add_to_recently_played(self.current_track().cloned().unwrap_or_else(|| Track {
                id: String::new(),
                title: "Unknown".to_string(),
                artist: String::new(),
                duration: None,
                is_video: false,
            }));
            if let Some(track) = self.current_track().cloned() {
                self.backend.start_playback(&track, 0.0, self.volume);
            }
        }
    }

    fn fade_step(&mut self) {
        // Fade steps are handled by backend on Android, no-op here
    }
}

/// Background loop: poll progress, drive crossfades, auto-advance, keep the queue topped up.
pub fn spawn_engine_loop(app: AppHandle) {
    std::thread::spawn(move || {
        let mut tick: u64 = 0;
        loop {
            std::thread::sleep(Duration::from_millis(100));
            tick += 1;

            let state = app.state::<AppState>();
            let (snap, kick) = {
                let mut inner = state.inner.lock().unwrap();

                let exited = inner
                    .current_track()
                    .map(|_| {
                        // Check if playback still active
                        match inner.backend.position() {
                            Ok(_) => true,
                            Err(_) => false,
                        }
                    })
                    .unwrap_or(false);
                if exited {
                    inner.playing = false;
                    if inner.position > 1.0 {
                        inner.position = 0.0;
                        inner.go_next();
                    } else {
                        inner.status =
                            "Playback failed. Check that mpv and yt-dlp work.".into();
                    }
                }

                if inner.fade.is_some() {
                    inner.fade_step();
                } else if tick % 5 == 0 {
                    inner.poll_progress();
                    inner.crossfade_step();
                }

                let mut kick = false;
                if tick % 5 == 0 {
                    if let Some(pos) = inner.queue_pos {
                        let remaining = inner.queue.len().saturating_sub(pos + 1);
                        if remaining <= 3 && !inner.radio_loading {
                            kick = true;
                        }
                    }
                }
                (inner.snapshot(), kick)
            };

            if tick % 5 == 0 {
                let _ = app.emit(
                    "progress",
                    json!({
                        "position": snap.position,
                        "duration": snap.duration,
                        "playing": snap.playing,
                        "queuePos": snap.queue_pos,
                    }),
                );
            }
            if tick % 10 == 0 {
                let _ = app.emit("state", snap);
            }
            if kick {
                kick_radio(app.clone());
            }
        }
    });
}

/// Generate more queue from the current track when it runs low.
pub(crate) fn kick_radio(app: AppHandle) {
    let (seed_id, is_video, gen) = {
        let state = app.state::<AppState>();
        let mut inner = state.inner.lock().unwrap();
        let Some(pos) = inner.queue_pos else { return };
        let remaining = inner.queue.len().saturating_sub(pos + 1);
        if remaining > 3 || inner.radio_loading {
            return;
        }
        let Some(t) = inner.queue.get(pos) else { return };
        let seed_id = t.id.clone();
        let is_video = t.is_video;
        let gen = inner.radio_gen;
        inner.radio_loading = true;
        (seed_id, is_video, gen)
    };

    tauri::async_runtime::spawn(async move {
        let res = crate::search::radio(seed_id, is_video).await;
        let state = app.state::<AppState>();
        let snap = {
            let mut inner = state.inner.lock().unwrap();
            if gen != inner.radio_gen {
                return;
            }
            inner.radio_loading = false;
            match res {
                Ok(tracks) => {
                    let mut seen: HashSet<String> =
                        inner.queue.iter().map(|t| t.id.clone()).collect();
                    let new: Vec<Track> = tracks
                        .into_iter()
                        .filter(|t| seen.insert(t.id.clone()))
                        .collect();
                    let added = new.len();
                    let had_wait = inner.wait_next;
                    let pos = inner.queue_pos;
                    inner.queue.extend(new);
                    if had_wait {
                        inner.wait_next = false;
                        if let Some(i) = pos {
                            if i + 1 < inner.queue.len() {
                                inner.start_playback(i + 1, 0.0);
                            } else {
                                inner.status = "No more tracks to play.".into();
                            }
                        }
                    } else if added > 0 {
                        inner.status = format!("Queue extended (+{added})");
                    }
                }
                Err(e) => {
                    inner.wait_next = false;
                    inner.status = format!("Couldn't generate queue: {e}");
                }
            }
            inner.snapshot()
        };
        let _ = app.emit("state", snap);
    });
}

/// Apply OS media-key events to the engine.
#[cfg(target_os = "linux")]
pub fn handle_mpris_loop(app: AppHandle, rx: mpsc::Receiver<MediaCmd>) {
    std::thread::spawn(move || {
        while let Ok(cmd) = rx.recv() {
            let state = app.state::<AppState>();
            let snap = {
                let mut inner = state.inner.lock().unwrap();
                match cmd {
                    MediaCmd::Toggle => inner.toggle(),
                    MediaCmd::Stop => inner.stop(),
                    MediaCmd::Next => inner.go_next(),
                    MediaCmd::Prev => inner.prev(),
                    MediaCmd::Seek(d) => {
                        let p = (inner.position + d).max(0.0);
                        inner.seek_to(p);
                    }
                    MediaCmd::Volume(v) => inner.set_volume(v),
                }
                inner.snapshot()
            };
            let _ = app.emit("state", snap);
            kick_radio(app.clone());
        }
    });
}