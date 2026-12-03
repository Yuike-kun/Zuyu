use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::path::PathBuf;
use std::time::Duration;

use crate::model::Track;

/// Abstraction over audio playback backends.
/// Desktop: spawns an external mpv process via IPC socket.
/// Android: embeds libmpv library directly.
pub trait PlayerBackend: Send + Sync {
    /// Start playback of a track at a given position (seconds).
    fn start_playback(&mut self, track: &Track, start: f64, volume: f32) -> std::io::Result<()>;
    /// Pause/resume playback.
    fn toggle(&mut self) -> std::io::Result<()>;
    /// Stop playback.
    fn stop(&mut self) -> std::io::Result<()>;
    /// Skip to next track.
    fn next(&mut self) -> std::io::Result<()>;
    /// Go to previous track.
    fn prev(&mut self) -> std::io::Result<()>;
    /// Seek to an absolute position (seconds).
    fn seek(&mut self, seconds: f64) -> std::io::Result<()>;
    /// Set volume (0-100).
    fn set_volume(&mut self, volume: f32) -> std::io::Result<()>;
    /// Get current playback position (seconds).
    fn position(&self) -> std::io::Result<f64>;
    /// Get track duration (seconds).
    fn duration(&self) -> std::io::Result<f64>;
    /// Check if currently playing.
    fn is_playing(&self) -> bool;
}

/// Abstraction over search backends.
/// Desktop: calls yt-dlp CLI.
/// Android: runs bundled yt-dlp binary or alternative.
pub trait SearchBackend: Send + Sync {
    /// Search YouTube Music for a page of songs.
    fn search_audio(&self, query: &str, page: usize) -> std::io::Result<Vec<Track>>;
    /// Search YouTube for a page of videos.
    fn search_video(&self, query: &str, page: usize) -> std::io::Result<Vec<Track>>;
    /// Generate a radio queue from a seed track.
    fn radio(&self, seed_id: &str, seed_is_video: bool) -> std::io::Result<Vec<Track>>;
}

/// Desktop implementation: mpv via Unix socket + yt-dlp CLI.
pub struct DesktopBackend;

impl DesktopBackend {
    pub fn new() -> Self {
        Self
    }
}

impl PlayerBackend for DesktopBackend {
    fn start_playback(&mut self, track: &Track, start: f64, volume: f32) -> std::io::Result<()> {
        // Desktop-specific spawn logic goes here (moved from player.rs)
        unimplemented!()
    }
    fn toggle(&mut self) -> std::io::Result<()> {
        unimplemented!()
    }
    fn stop(&mut self) -> std::io::Result<()> {
        unimplemented!()
    }
    fn next(&mut self) -> std::io::Result<()> {
        unimplemented!()
    }
    fn prev(&mut self) -> std::io::Result<()> {
        unimplemented!()
    }
    fn seek(&mut self, seconds: f64) -> std::io::Result<()> {
        unimplemented!()
    }
    fn set_volume(&mut self, volume: f32) -> std::io::Result<()> {
        unimplemented!()
    }
    fn position(&self) -> std::io::Result<f64> {
        Ok(0.0)
    }
    fn duration(&self) -> std::io::Result<f64> {
        Ok(0.0)
    }
    fn is_playing(&self) -> bool {
        false
    }
}

impl SearchBackend for DesktopBackend {
    fn search_audio(&self, query: &str, page: usize) -> std::io::Result<Vec<Track>> {
        unimplemented!()
    }
    fn search_video(&self, query: &str, page: usize) -> std::io::Result<Vec<Track>> {
        unimplemented!()
    }
    fn radio(&self, seed_id: &str, seed_is_video: bool) -> std::io::Result<Vec<Track>> {
        unimplemented!()
    }
}

/// Android implementation: libmpv embedded + bundled yt-dlp.
pub struct AndroidBackend;

impl PlayerBackend for AndroidBackend {
    fn start_playback(&mut self, _track: &Track, _start: f64, _volume: f32) -> std::io::Result<()> {
        unimplemented!() // Requires libmpv Android binding
    }
    fn toggle(&mut self) -> std::io::Result<()> {
        unimplemented!()
    }
    fn stop(&mut self) -> std::io::Result<()> {
        unimplemented!()
    }
    fn next(&mut self) -> std::io::Result<()> {
        unimplemented!()
    }
    fn prev(&mut self) -> std::io::Result<()> {
        unimplemented!()
    }
    fn seek(&mut self, _seconds: f64) -> std::io::Result<()> {
        unimplemented!()
    }
    fn set_volume(&mut self, _volume: f32) -> std::io::Result<()> {
        unimplemented!()
    }
    fn position(&self) -> std::io::Result<f64> {
        Ok(0.0)
    }
    fn duration(&self) -> std::io::Result<f64> {
        Ok(0.0)
    }
    fn is_playing(&self) -> bool {
        false
    }
}

impl SearchBackend for AndroidBackend {
    fn search_audio(&self, _query: &str, _page: usize) -> std::io::Result<Vec<Track>> {
        unimplemented!()
    }
    fn search_video(&self, _query: &str, _page: usize) -> std::io::Result<Vec<Track>> {
        unimplemented!()
    }
    fn radio(&self, _seed_id: &str, _seed_is_video: bool) -> std::io::Result<Vec<Track>> {
        unimplemented!()
    }
}

/// Select the appropriate backend at compile time.
#[cfg(target_os = "android")]
pub type Backend = AndroidBackend;

#[cfg(not(target_os = "android"))]
pub type Backend = DesktopBackend;