use std::path::PathBuf;

use crate::model::Session;

fn data_home() -> Option<PathBuf> {
    #[cfg(unix)]
    return std::env::var_os("XDG_STATE_HOME").map(PathBuf::from);
    #[cfg(windows)]
    return std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(target_os = "android")]
    return std::env::var_os("HOME").map(PathBuf::from);
}

fn cache_home() -> Option<PathBuf> {
    #[cfg(unix)]
    return std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from);
    #[cfg(windows)]
    return std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(target_os = "android")]
    return std::env::var_os("HOME").map(PathBuf::from);
}

pub(crate) fn state_dir() -> Option<PathBuf> {
    data_home().map(|p| p.join("ytm-iced"))
}

pub(crate) fn cache_dir() -> Option<PathBuf> {
    cache_home().map(|p| p.join("ytm-iced").join("cache"))
}

pub(crate) fn load_session() -> Option<Session> {
    let data = std::fs::read(state_dir()?.join("session.json")).ok()?;
    serde_json::from_slice(&data).ok()
}

pub(crate) fn save_session(session: &Session) {
    let Some(dir) = state_dir() else { return };
    let _ = std::fs::create_dir_all(&dir);
    if let Ok(json) = serde_json::to_vec(session) {
        let tmp = dir.join("session.json.tmp");
        let target = dir.join("session.json");
        if std::fs::write(&tmp, json).is_ok() {
            let _ = std::fs::remove_file(&target); // Windows: rename fails if dest exists
            let _ = std::fs::rename(&tmp, &target);
        }
    }
}

/// Directory for bundled/downloaded binaries (mpv, yt-dlp).
pub(crate) fn bin_dir() -> Option<PathBuf> {
    state_dir().map(|d| d.join("bin"))
}

/// Ensure a required binary exists, downloading it if needed.
/// Returns the path to the executable.
pub(crate) async fn ensure_binary(name: &str, url: &str) -> std::io::Result<PathBuf> {
    // 1. Check if it's already on PATH
    if which::which(name).is_ok() {
        return which::which(name).map_err(|e| std::io::Error::new(std::io::ErrorKind::NotFound, e));
    }

    // 2. Check the bundled bin dir
    if let Some(dir) = bin_dir() {
        let exe_path = if cfg!(windows) {
            dir.join(format!("{name}.exe"))
        } else {
            dir.join(name)
        };
        if exe_path.exists() {
            return Ok(exe_path);
        }

        // 3. Download from GitHub releases
        let _ = std::fs::create_dir_all(&dir);
        let tmp_path = dir.join(format!("{name}.tmp"));
        let client = reqwest::Client::new();
        let resp = client.get(url).send().await.map_err(|e| {
            std::io::Error::new(std::io::ErrorKind::Other, format!("download failed: {e}"))
        })?;
        let mut file = std::fs::File::create(&tmp_path).map_err(|e| {
            std::io::Error::new(std::io::ErrorKind::Other, format!("create file failed: {e}"))
        })?;
        use std::io::Write as _;
        let content = resp.bytes().await.map_err(|e| {
            std::io::Error::new(std::io::ErrorKind::Other, format!("download read failed: {e}"))
        })?;
        file.write_all(&content).map_err(|e| {
            std::io::Error::new(std::io::ErrorKind::Other, format!("write failed: {e}"))
        })?;
        drop(file);

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&tmp_path, std::fs::Permissions::from_mode(0o755));
        }

        let _ = std::fs::rename(&tmp_path, &exe_path);
        Ok(exe_path)
    } else {
        Err(std::io::Error::new(std::io::ErrorKind::NotFound, "cannot determine state dir"))
    }
}

/// Find mpv binary: check PATH first, then bin dir.
pub(crate) fn find_mpv() -> std::io::Result<PathBuf> {
    if let Ok(p) = which::which("mpv") {
        return Ok(p);
    }
    if let Some(dir) = bin_dir() {
        #[cfg(windows)]
        {
            let p = dir.join("mpv.exe");
            if p.exists() {
                return Ok(p);
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let p = dir.join("mpv");
            if p.exists() {
                return Ok(p);
            }
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        "mpv not found. Install mpv or run the app once to auto-download it.",
    ))
}

/// Find yt-dlp binary: check PATH first, then bin dir.
pub(crate) fn find_yt_dlp() -> std::io::Result<PathBuf> {
    if let Ok(p) = which::which("yt-dlp") {
        return Ok(p);
    }
    if let Some(dir) = bin_dir() {
        #[cfg(windows)]
        {
            let p = dir.join("yt-dlp.exe");
            if p.exists() {
                return Ok(p);
            }
        }
        #[cfg(not(target_os = "windows"))]
        {
            let p = dir.join("yt-dlp");
            if p.exists() {
                return Ok(p);
            }
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::NotFound,
        "yt-dlp not found. Install yt-dlp or run the app once to auto-download it.",
    ))
}

/// Ensure mpv is available, downloading if needed.
pub(crate) async fn ensure_mpv() -> std::io::Result<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        ensure_binary("mpv", "https://github.com/mpv-player/mpv/releases/latest/download/mpv-x86_64-20240626-git-6e35c19.7z").await
    }
    #[cfg(target_os = "android")]
    {
        ensure_binary("mpv", "https://github.com/mpv-player/mpv/releases/latest/download/mpv-android-arm64.tar.xz").await
    }
    #[cfg(not(target_os = "windows"))]
    {
        ensure_binary("mpv", "https://github.com/mpv-player/mpv/releases/latest/download/mpv").await
    }
}

/// Ensure yt-dlp is available, downloading if needed.
pub(crate) async fn ensure_yt_dlp() -> std::io::Result<PathBuf> {
    #[cfg(target_os = "android")]
    {
        ensure_binary("yt-dlp", "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp_android").await
    }
    #[cfg(not(target_os = "android"))]
    {
        ensure_binary("yt-dlp", "https://github.com/yt-dlp/yt-dlp/releases/latest/download/yt-dlp").await
    }
}
