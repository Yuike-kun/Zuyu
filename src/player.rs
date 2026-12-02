use std::f32::consts::FRAC_PI_2;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use iced::Task;

use crate::model::{Msg, Track, PRELOAD_LEAD};

/// One mpv process (and its IPC socket).
pub(crate) struct Player {
    pub(crate) child: Child,
    pub(crate) sock: PathBuf,
}

impl Player {
    pub(crate) fn kill(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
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

// ───────────────────────── crossfade logic (pure, unit-tested) ─────────────────────────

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
/// Audio tracks: no video, pulse backend.
/// Video tracks: mpv's own video window, default video output.
pub(crate) fn spawn_mpv(
    sock: &Path,
    track: &Track,
    volume: f32,
    start: f64,
    paused: bool,
) -> std::io::Result<Child> {
    let _ = std::fs::remove_file(sock);
    let mut args: Vec<String> = vec![
        "--no-terminal".into(),
        format!("--volume={volume}"),
        "--ytdl-raw-options=force-ipv4=".into(),
        format!("--input-ipc-server={}", sock.display()),
    ];
    if track.is_video {
        // Video: let mpv create its own window for video output.
        args.push("--ytdl-format=best".into());
    } else {
        // Audio: no video, force pulse (pipewire default hangs on this system).
        args.push("--no-video".into());
        args.push("--ytdl-format=bestaudio/best".into());
        args.push("--ao=pulse".into());
    }
    if paused {
        args.push("--pause=yes".into());
    }
    if start > 1.0 {
        args.push(format!("--start={start:.1}"));
    }
    args.push(format!("https://www.youtube.com/watch?v={}", track.id));

    Command::new("mpv")
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
}

/// Send one JSON IPC command to mpv and return its `data` field.
pub(crate) fn mpv_cmd(sock: &Path, command: Value) -> std::io::Result<Value> {
    let mut stream = UnixStream::connect(sock)?;
    stream.set_read_timeout(Some(Duration::from_millis(400)))?;
    stream.set_write_timeout(Some(Duration::from_millis(400)))?;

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

pub(crate) fn mpv_task(sock: PathBuf, command: Value) -> Task<Msg> {
    Task::perform(
        async move {
            let _ = tokio::task::spawn_blocking(move || mpv_cmd(&sock, command)).await;
        },
        |_| Msg::Ignored,
    )
}
