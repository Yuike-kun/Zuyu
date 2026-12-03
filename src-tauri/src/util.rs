use std::path::PathBuf;

use crate::model::Session;

fn home() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

pub(crate) fn state_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|| home().map(|h| h.join(".local/state")))
        .map(|p| p.join("ytm-iced"))
}

pub(crate) fn cache_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_CACHE_HOME")
        .map(PathBuf::from)
        .or_else(|| home().map(|h| h.join(".cache")))
        .map(|p| p.join("ytm-iced"))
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
        if std::fs::write(&tmp, json).is_ok() {
            let _ = std::fs::rename(tmp, dir.join("session.json"));
        }
    }
}
