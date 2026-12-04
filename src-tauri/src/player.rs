use std::f32::consts::FRAC_PI_2;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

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
pub(crate) fn spawn_mpv(
    sock: &Path,
    track: &Track,
    volume: f32,
    start: f64,
    paused: bool,
) -> std::io::Result<Child> {
    #[cfg(target_os = "android")]
    {
        return Err(std::io::Error::new(
            std::io::ErrorKind::Unavailable,
            "mpv CLI not available on Android - use libmpv instead",
        ));
    }
    #[cfg(not(target_os = "android"))]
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
        // Audio: no video.
        args.push("--no-video".into());
        args.push("--ytdl-format=bestaudio/best".into());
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
    args.push(format!("https://www.youtube.com/watch?v={}", track.id));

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

/// Android implementation: libmpv via FFI.
#[cfg(target_os = "android")]
pub(crate) mod android_player {
    use std::os::raw::{c_char, c_int};
    use std::path::PathBuf;

    use serde_json::Value;
    use std::ffi::CString;
    use std::sync::Arc;

    pub(crate) struct AndroidPlayer {
        lib: libloading::Library,
        ctx: *mut libmpv::mpv_context,
    }

    #[allow(dead_code)]
    pub(crate) mod libmpv {
        use std::os::raw::{c_char, c_int};

        #[repr(C)]
        pub struct mpv_context;

        pub type mpv_event_id = u32;

        pub const MPV_EVENT_PROPERTY_CHANGE: mpv_event_id = 1;
        pub const MPV_EVENT_START_FILE: mpv_event_id = 4;
        pub const MPV_EVENT_END_FILE: mpv_event_id = 5;
        pub const MPV_EVENT_IDLE: mpv_event_id = 6;

        pub const MPV_FORMAT_INT64: i32 = 1;
        pub const MPV_FORMAT_INT: i32 = 2;
        pub const MPV_FORMAT_DOUBLE: i32 = 3;
        pub const MPV_FORMAT_STRING: i32 = 7;
        pub const MPV_FORMAT_FLAG: i32 = 8;

        extern "C" {
            pub fn mpv_create() -> *mut mpv_context;
            pub fn mpv_destroy(ctx: *mut mpv_context);
            pub fn mpv_set_option(ctx: *mut mpv_context, name: *const c_char, value: *const c_char) -> c_int;
            pub fn mpv_command(ctx: *mut mpv_context, args: *const *const c_char) -> c_int;
            pub fn mpv_command_async(ctx: *mut mpv_context, args: *const *const c_char, data: *mut c_void) -> c_int;
            pub fn mpv_get_property(ctx: *mut mpv_context, name: *const c_char, format: i32, val: *mut c_void) -> c_int;
            pub fn mpv_get_property_string(ctx: *mut mpv_context, name: *const c_char, val: *mut *mut c_char) -> c_int;
            pub fn mpv_wakeup(ctx: *mut mpv_context);
        }
    }

    impl AndroidPlayer {
        pub(crate) fn new() -> std::io::Result<Self> {
            let lib_path = std::env::var("MPV_LIBRARY_PATH")
                .map(|p| std::path::PathBuf::from(p).join("libmpv.so"))
                .unwrap_or_else(|_| std::path::PathBuf::from("libmpv.so"));

            let lib = libloading::Library::new(&lib_path)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::NotFound, format!("libmpv not found: {e}")))?;

            unsafe {
                let mpv_create: libloading::Symbol<unsafe extern "C" fn() -> *mut libmpv::mpv_context> =
                    lib.get(b"mpv_create\0").map_err(|e| {
                        std::io::Error::new(std::io::ErrorKind::NotFound, format!("mpv_create not found: {e}"))
                    })?;

                let ctx = mpv_create();

                if ctx.is_null() {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::Other,
                        "mpv_create returned null",
                    ));
                }

                Ok(Self { lib, ctx })
            }
        }

        fn call_command(&self, args: &[&str]) -> std::io::Result<()> {
            let c_args: Vec<CString> = args
                .iter()
                .map(|s| CString::new(s.as_str()))
                .collect::<Result<_, _>>()?;
            let c_args: Vec<*const c_char> = c_args.iter().map(|c| c.as_ptr()).collect();

            unsafe {
                let result = crate::player::android_player::libmpv::mpv_command(
                    self.ctx,
                    c_args.as_ptr(),
                );
                if result != 0 {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::Other,
                        format!("mpv command failed: {args:?}"),
                    ));
                }
            }
            Ok(())
        }

        pub(crate) fn start_playback(&mut self, track: &crate::model::Track, start: f64, volume: f32) -> std::io::Result<()> {
            self.call_command(&["loadfile", &format!("{}", track.id)])?;
            self.call_command(&["set-property", "start", &format!("{}", start)])?;
            self.call_command(&["set-property", "volume", &format!("{}", volume)])?;
            self.call_command(&["set-property", "pause", "no"])?;
            Ok(())
        }

        pub(crate) fn toggle(&mut self) -> std::io::Result<()> {
            self.call_command(&["cycle", "pause"])
        }

        pub(crate) fn stop(&mut self) -> std::io::Result<()> {
            self.call_command(&["stop"])
        }

        pub(crate) fn next(&mut self) -> std::io::Result<()> {
            self.call_command(&["playlist-next"])
        }

        pub(crate) fn prev(&mut self) -> std::io::Result<()> {
            self.call_command(&["playlist-prev"])
        }

        pub(crate) fn seek(&mut self, seconds: f64) -> std::io::Result<()> {
            self.call_command(&["seek", &seconds.to_string(), "absolute"])
        }

        pub(crate) fn set_volume(&mut self, volume: f32) -> std::io::Result<()> {
            self.call_command(&["set-property", "volume", &volume.to_string()])
        }

        pub(crate) fn position(&self) -> std::io::Result<f64> {
            unsafe {
                let mut pos: f64 = 0.0;
                let result = crate::player::android_player::libmpv::mpv_get_property(
                    self.ctx,
                    b"time-pos\0".as_ptr() as *const c_char,
                    crate::player::android_player::libmpv::MPV_FORMAT_DOUBLE,
                    &mut pos as *mut f64 as *mut c_void,
                );
                if result != 0 {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::Other,
                        "Failed to get position",
                    ));
                }
                Ok(pos)
            }
        }

        pub(crate) fn duration(&self) -> std::io::Result<f64> {
            unsafe {
                let mut dur: f64 = 0.0;
                let result = crate::player::android_player::libmpv::mpv_get_property(
                    self.ctx,
                    b"duration\0".as_ptr() as *const c_char,
                    crate::player::android_player::libmpv::MPV_FORMAT_DOUBLE,
                    &mut dur as *mut f64 as *mut c_void,
                );
                if result != 0 {
                    return Ok(0.0);
                }
                Ok(dur)
            }
        }

        pub(crate) fn is_playing(&self) -> bool {
            unsafe {
                let mut paused: i32 = 1;
                let result = crate::player::android_player::libmpv::mpv_get_property(
                    self.ctx,
                    b"pause\0".as_ptr() as *const c_char,
                    crate::player::android_player::libmpv::MPV_FORMAT_INT,
                    &mut paused as *mut i32 as *mut c_void,
                );
                result == 0 && paused == 0
            }
        }
    }

    impl Drop for AndroidPlayer {
        fn drop(&mut self) {
            unsafe {
                crate::player::android_player::libmpv::mpv_destroy(self.ctx);
            }
        }
    }
}