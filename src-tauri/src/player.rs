use std::f32::consts::FRAC_PI_2;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
#[cfg(unix)]
use std::time::Duration;
use std::time::Instant;

use serde_json::{json, Value};

use crate::model::{Track, PRELOAD_LEAD};

/// Platform-agnostic IPC stream type for mpv communication.
#[cfg(unix)]
type IpcStream = std::os::unix::net::UnixStream;

#[cfg(windows)]
type IpcStream = std::fs::File;

#[cfg(unix)]
fn ipc_connect(sock: &Path) -> std::io::Result<IpcStream> {
    IpcStream::connect(sock)
}

#[cfg(windows)]
fn ipc_connect(sock: &Path) -> std::io::Result<IpcStream> {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(sock)
}

/// One mpv process (and its IPC socket/pipe).
pub(crate) struct Player {
    pub(crate) child: Child,
    pub(crate) sock: PathBuf,
}

impl Player {
    pub(crate) fn kill(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        #[cfg(unix)]
        let _ = std::fs::remove_file(&self.sock);
    }
}

/// The next track, already loading in a second mpv: paused and silent.
pub(crate) struct Preload {
    pub(crate) idx: usize,
    pub(crate) player: Player,
}

/// A crossfade in progress: `out` is the old track fading away.
pub(crate) struct Fade {
    pub(crate) started: Instant,
    pub(crate) secs: f32,
    pub(crate) out: Player,
}

// ───────────────────────── crossfade logic (pure) ─────────────────────────

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum CfAction {
    Wait,
    Preload,
    Begin,
}

pub(crate) fn crossfade_action(remaining: f64, crossfade: f64, preloaded: bool) -> CfAction {
    if crossfade < 0.5 {
        return CfAction::Wait;
    }
    if preloaded {
        if remaining <= crossfade {
            CfAction::Begin
        } else {
            CfAction::Wait
        }
    } else if remaining <= crossfade + PRELOAD_LEAD {
        CfAction::Preload
    } else {
        CfAction::Wait
    }
}

/// Equal-power crossfade curve: returns (incoming gain, outgoing gain) for progress 0..=1.
pub(crate) fn fade_gains(p: f32) -> (f32, f32) {
    let p = p.clamp(0.0, 1.0);
    ((p * FRAC_PI_2).sin(), (p * FRAC_PI_2).cos())
}

/// Start mpv for a track. `paused` + volume 0 is how the next track is preloaded for crossfade.
/// Resolves the YouTube video ID to a direct stream URL so mpv doesn't need ytdl_hook (no Python).
pub(crate) fn spawn_mpv(
    sock: &Path,
    track: &Track,
    volume: f32,
    start: f64,
    paused: bool,
) -> std::io::Result<Child> {
    #[cfg(unix)]
    let _ = std::fs::remove_file(sock);

    // Resolve YouTube video ID to a direct stream URL (no ytdl_hook / no Python needed).
    let rt = tokio::runtime::Runtime::new().map_err(|e| {
        std::io::Error::new(std::io::ErrorKind::Other, format!("tokio runtime: {e}"))
    })?;
    let stream_url = rt
        .block_on(crate::search::resolve_youtube_stream(&track.id))
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

    let mut args: Vec<String> = vec![
        "--no-terminal".into(),
        format!("--volume={volume}"),
        format!("--input-ipc-server={}", sock.display()),
    ];
    if track.is_video {
        // Video: let mpv create its own window for video output.
    } else {
        // Audio: no video.
        args.push("--no-video".into());
    }
    #[cfg(target_os = "windows")]
    args.push("--ao=wasapi".into());
    #[cfg(not(target_os = "windows"))]
    args.push("--ao=pulse".into());
    if paused {
        args.push("--pause=yes".into());
    }
    if start > 1.0 {
        args.push(format!("--start={start:.1}"));
    }
    args.push(stream_url);

    let mpv_path = crate::util::find_mpv()?;
    Command::new(mpv_path)
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
}

/// Send one JSON IPC command to mpv and return its `data` field (blocking, up to ~400 ms).
pub(crate) fn mpv_cmd(sock: &Path, command: Value) -> std::io::Result<Value> {
    let mut stream = ipc_connect(sock)?;
    #[cfg(unix)]
    {
        stream.set_read_timeout(Some(Duration::from_millis(400)))?;
        stream.set_write_timeout(Some(Duration::from_millis(400)))?;
    }

    let req = json!({ "command": command, "request_id": 42 });
    writeln!(stream, "{req}")?;

    let reader = BufReader::new(stream);
    for line in reader.lines() {
        let line = line?;
        if let Ok(v) = serde_json::from_str::<Value>(&line) {
            if v["request_id"] == 42 {
                return Ok(v["data"].clone());
            }
        }
    }
    Err(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "no reply"))
}

/// Fire-and-forget IPC command (runs on a detached thread so UI callers never block).
pub(crate) fn mpv_async(sock: PathBuf, command: Value) {
    std::thread::spawn(move || {
        let _ = mpv_cmd(&sock, command);
    });
}
