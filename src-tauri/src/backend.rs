use crate::model::Track;
use crate::player::{Fade, Player, Preload, mpv_async, mpv_cmd, spawn_mpv};
use std::path::PathBuf;

use serde_json::json;

/// Abstraction over audio playback backends.
pub(crate) trait PlayerBackend: Send + Sync {
    fn start_playback(&mut self, track: &Track, start: f64, volume: f32) -> std::io::Result<()>;
    fn toggle(&mut self) -> std::io::Result<()>;
    fn stop(&mut self) -> std::io::Result<()>;
    fn next(&mut self) -> std::io::Result<()>;
    fn prev(&mut self) -> std::io::Result<()>;
    fn seek(&mut self, seconds: f64) -> std::io::Result<()>;
    fn set_volume(&mut self, volume: f32) -> std::io::Result<()>;
    fn position(&self) -> std::io::Result<f64>;
    fn duration(&self) -> std::io::Result<f64>;
    fn is_playing(&self) -> bool;
    fn finish_fade(&mut self);
}

/// Desktop implementation: mpv process via IPC socket.
pub(crate) struct DesktopBackend {
    pub(crate) child: Option<Player>,
    pub(crate) sock: Option<PathBuf>,
    pub(crate) preload: Option<Preload>,
    pub(crate) fade: Option<Fade>,
    pub(crate) sock_n: u32,
}

impl DesktopBackend {
    pub fn new() -> Self {
        Self {
            child: None,
            sock: None,
            preload: None,
            fade: None,
            sock_n: 0,
        }
    }

    fn new_sock(&mut self) -> PathBuf {
        self.sock_n += 1;
        std::env::temp_dir().join(format!(
            "ytm-iced-{}-{}",
            std::process::id(),
            self.sock_n
        ))
    }

    fn kill_all(&mut self) {
        if let Some(p) = self.child.take() {
            p.kill();
        }
        if let Some(pre) = self.preload.take() {
            pre.player.kill();
        }
        if let Some(f) = self.fade.take() {
            f.out.kill();
        }
    }
}

#[cfg(not(target_os = "android"))]
impl PlayerBackend for DesktopBackend {
    fn start_playback(&mut self, track: &Track, start: f64, volume: f32) -> std::io::Result<()> {
        self.kill_all();
        let sock = self.new_sock();
        match spawn_mpv(&sock, track, volume, start, false) {
            Ok(child) => {
                self.child = Some(Player { child, sock });
                Ok(())
            }
            Err(e) => Err(e),
        }
    }

    fn toggle(&mut self) -> std::io::Result<()> {
        self.finish_fade();
        if let Some(sock) = self.child.as_ref().map(|c| c.sock.clone()) {
            mpv_async(sock, json!(["cycle", "pause"]));
        }
        Ok(())
    }

    fn stop(&mut self) -> std::io::Result<()> {
        self.kill_all();
        Ok(())
    }

    fn next(&mut self) -> std::io::Result<()> {
        Ok(()) // Handled by engine.go_next()
    }

    fn prev(&mut self) -> std::io::Result<()> {
        Ok(()) // Handled by engine.prev()
    }

    fn seek(&mut self, seconds: f64) -> std::io::Result<()> {
        if let Some(sock) = self.child.as_ref().map(|c| c.sock.clone()) {
            mpv_async(sock, json!(["seek", seconds.max(0.0), "absolute"]));
        }
        Ok(())
    }

    fn set_volume(&mut self, volume: f32) -> std::io::Result<()> {
        if let Some(sock) = self.child.as_ref().map(|c| c.sock.clone()) {
            mpv_async(sock, json!(["set_property", "volume", volume]));
        }
        Ok(())
    }

    fn position(&self) -> std::io::Result<f64> {
        if let Some(sock) = self.child.as_ref().map(|c| c.sock.clone()) {
            if let Ok(v) = mpv_cmd(&sock, json!(["get_property", "time-pos"])) {
                if let Some(p) = v.as_f64() {
                    return Ok(p);
                }
            }
        }
        Ok(0.0)
    }

    fn duration(&self) -> std::io::Result<f64> {
        if let Some(sock) = self.child.as_ref().map(|c| c.sock.clone()) {
            if let Ok(v) = mpv_cmd(&sock, json!(["get_property", "duration"])) {
                if let Some(d) = v.as_f64() {
                    return Ok(d);
                }
            }
        }
        Ok(0.0)
    }

    fn is_playing(&self) -> bool {
        false // TODO: track playing state
    }

    fn finish_fade(&mut self) {}
}

impl Default for DesktopBackend {
    fn default() -> Self {
        Self::new()
    }
}

/// Android implementation: mpv via FFI.
#[cfg(target_os = "android")]
pub struct AndroidBackend {
    player: Option<crate::player::android_player::AndroidPlayer>,
}

#[cfg(target_os = "android")]
impl AndroidBackend {
    pub fn new() -> Self {
        Self { player: None }
    }
}

#[cfg(target_os = "android")]
impl PlayerBackend for AndroidBackend {
    fn start_playback(&mut self, track: &Track, start: f64, volume: f32) -> std::io::Result<()> {
        if self.player.is_none() {
            self.player = Some(crate::player::android_player::AndroidPlayer::new()?);
        }
        self.player.as_mut().unwrap().start_playback(track, start, volume)
    }
    fn toggle(&mut self) -> std::io::Result<()> {
        if let Some(p) = &mut self.player {
            p.toggle()
        } else {
            Err(std::io::Error::new(std::io::ErrorKind::NotConnected, "No player"))
        }
    }
    fn stop(&mut self) -> std::io::Result<()> {
        if let Some(p) = &mut self.player {
            p.stop()
        } else {
            Ok(())
        }
    }
    fn next(&mut self) -> std::io::Result<()> {
        if let Some(p) = &mut self.player {
            p.next()
        } else {
            Err(std::io::Error::new(std::io::ErrorKind::NotConnected, "No player"))
        }
    }
    fn prev(&mut self) -> std::io::Result<()> {
        if let Some(p) = &mut self.player {
            p.prev()
        } else {
            Err(std::io::Error::new(std::io::ErrorKind::NotConnected, "No player"))
        }
    }
    fn seek(&mut self, seconds: f64) -> std::io::Result<()> {
        if let Some(p) = &mut self.player {
            p.seek(seconds)
        } else {
            Err(std::io::Error::new(std::io::ErrorKind::NotConnected, "No player"))
        }
    }
    fn set_volume(&mut self, volume: f32) -> std::io::Result<()> {
        if let Some(p) = &mut self.player {
            p.set_volume(volume)
        } else {
            Err(std::io::Error::new(std::io::ErrorKind::NotConnected, "No player"))
        }
    }
    fn position(&self) -> std::io::Result<f64> {
        if let Some(p) = &self.player {
            p.position()
        } else {
            Ok(0.0)
        }
    }
    fn duration(&self) -> std::io::Result<f64> {
        if let Some(p) = &self.player {
            p.duration()
        } else {
            Ok(0.0)
        }
    }
    fn is_playing(&self) -> bool {
        if let Some(p) = &self.player {
            p.is_playing()
        } else {
            false
        }
    }
    fn finish_fade(&mut self) {}
}