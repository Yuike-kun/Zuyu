use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

use iced::widget::image;

use crate::model::Session;

// ───────────────────────── helpers ─────────────────────────

pub(crate) fn fmt_time(secs: f64) -> String {
    let s = secs.max(0.0) as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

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

fn http() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            // Bind to IPv4 only (broken IPv6 routes to YouTube are common).
            .local_address(IpAddr::V4(Ipv4Addr::UNSPECIFIED))
            .timeout(Duration::from_secs(15))
            .build()
            .expect("failed to build HTTP client")
    })
}

/// Album art / thumbnail, cached on disk so restarts are instant.
pub(crate) async fn fetch_cover(id: String) -> Option<image::Handle> {
    let dir = cache_dir()?.join("covers");
    let path = dir.join(format!("{id}.jpg"));
    if let Ok(bytes) = tokio::fs::read(&path).await {
        return Some(image::Handle::from_bytes(bytes));
    }
    let url = format!("https://i.ytimg.com/vi/{id}/mqdefault.jpg");
    let bytes = http()
        .get(url)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .bytes()
        .await
        .ok()?;
    let _ = tokio::fs::create_dir_all(&dir).await;
    let _ = tokio::fs::write(&path, &bytes).await;
    Some(image::Handle::from_bytes(bytes))
}
