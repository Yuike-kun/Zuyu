use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use std::path::PathBuf;

use crate::model::Track;

/// Bindings to libmpv via dynamic library loading.
pub struct LibMpv {
    lib: libloading::Library,
    ctx: *mut libmpv::mpv_context,
}

/// libmpv FFI bindings.
mod libmpv {
    use std::os::raw::{c_char, c_int, c_void};

    #[repr(C)]
    pub struct mpv_context;

    #[repr(C)]
    pub struct mpv_event {
        pub event_id: mpv_event_id,
        pub data: *mut c_void,
        pub error: i32,
    }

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

impl LibMpv {
    pub fn new() -> std::io::Result<Self> {
        let lib_path = std::env::var("MPV_LIBRARY_PATH")
            .map(|p| std::path::PathBuf::from(p).join("libmpv.so"))
            .unwrap_or_else(|_| std::path::PathBuf::from("libmpv.so"));

        let lib = libloading::Library::new(&lib_path)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::NotFound, format!("libmpv not found at {:?}: {e}", lib_path)))?;

        unsafe {
            let mpv_create: libloading::Symbol<unsafe extern "C" fn() -> *mut libmpv::mpv_context> =
                lib.get(b"mpv_create\0").map_err(|e| {
                    std::io::Error::new(std::io::ErrorKind::NotFound, format!("mpv_create not found: {e}"))
                })?;

                let ctx = mpv_create();

                if ctx.is_null() {
                    return Err(std::io::Error::new(std::io::ErrorKind::Other, "mpv_create returned null"));
                }

                Ok(Self { lib, ctx })
            }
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
                let result = libmpv::mpv_get_property(
                    self.ctx,
                    b"time-pos\0".as_ptr() as *const c_char,
                    crate::player::android_player::libmpv::MPV_FORMAT_DOUBLE,
                    &mut pos as *mut f64 as *mut c_void,
                );
                if result != 0 {
                    return Err(std::io::Error::new(std::io::ErrorKind::Other, "Failed to get position"));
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