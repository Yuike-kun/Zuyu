use std::path::PathBuf;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::model::{Track, PAGE_SIZE, SEARCH_CACHE_TTL_SECS};
use crate::util::cache_dir;

// ───────────────────────── search cache ─────────────────────────

/// A cached page of search results, with the time it was stored (unix seconds).
#[derive(Serialize, Deserialize)]
struct CachedPage {
    saved_at: u64,
    tracks: Vec<Track>,
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn query_hash(q: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    q.hash(&mut h);
    h.finish()
}

fn cache_path(source: &str, query: &str, page: usize) -> Option<PathBuf> {
    let dir = cache_dir()?.join("search");
    Some(dir.join(format!("{source}-{:016x}-{page}.json", query_hash(query))))
}

/// Return a cached page if present and not older than the TTL.
fn load_cached(source: &str, query: &str, page: usize) -> Option<Vec<Track>> {
    let path = cache_path(source, query, page)?;
    let data = std::fs::read(&path).ok()?;
    let cached: CachedPage = serde_json::from_slice(&data).ok()?;
    if now_secs().saturating_sub(cached.saved_at) <= SEARCH_CACHE_TTL_SECS {
        Some(cached.tracks)
    } else {
        None
    }
}

fn store_cached(source: &str, query: &str, page: usize, tracks: &[Track]) {
    let Some(path) = cache_path(source, query, page) else {
        return;
    };
    let Some(dir) = path.parent() else { return };
    let _ = std::fs::create_dir_all(dir);
    let cached = CachedPage {
        saved_at: now_secs(),
        tracks: tracks.to_vec(),
    };
    if let Ok(json) = serde_json::to_vec(&cached) {
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, json).is_ok() {
            let _ = std::fs::rename(tmp, &path);
        }
    }
}

/// Run yt-dlp in flat-playlist mode and return its JSON.
/// Fast, but entries lack channel/metadata (so classification must happen elsewhere).
async fn ytdlp_json_flat(target: String, end: u32, timeout_secs: u64) -> Result<Value, String> {
    let mut cmd = tokio::process::Command::new("yt-dlp");
    cmd.args(["--flat-playlist", "-J", "--no-warnings", "--socket-timeout", "10", "--force-ipv4"])
        .args(["--playlist-end", &end.to_string()])
        .arg(target)
        .kill_on_drop(true);

    let out = tokio::time::timeout(Duration::from_secs(timeout_secs), cmd.output())
        .await
        .map_err(|_| format!("timed out after {timeout_secs}s"))?
        .map_err(|e| format!("could not run yt-dlp: {e} (is it installed?)"))?;

    if !out.status.success() {
        return Err(format!(
            "yt-dlp failed: {}",
            String::from_utf8_lossy(&out.stderr)
                .lines()
                .last()
                .unwrap_or("unknown error")
        ));
    }
    serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())
}

pub(crate) fn parse_tracks(json: &Value) -> Vec<Track> {
    json["entries"]
        .as_array()
        .map(|entries| {
            entries
                .iter()
                .filter_map(|e| {
                    let channel = e["channel"]
                        .as_str()
                        .or_else(|| e["uploader"].as_str())
                        .unwrap_or("");
                    let artist = if channel.is_empty() {
                        e["artist"].as_str().unwrap_or("Unknown").to_string()
                    } else {
                        channel.trim_end_matches(" - Topic").to_string()
                    };
                    Some(Track {
                        id: e["id"].as_str()?.to_string(),
                        title: e["title"].as_str()?.to_string(),
                        artist,
                        duration: e["duration"].as_f64(),
                        // Callers set the audio/video kind based on the source.
                        is_video: false,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Percent-encode a query string for a URL (space → `+`).
pub(crate) fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// Search **YouTube Music** for a page of songs (`PAGE_SIZE` items). `page` is 0-based.
/// Results are always treated as audio (they're songs), regardless of channel naming.
/// Cached on disk so repeat searches are instant.
pub(crate) async fn search_audio(query: String, page: usize) -> Result<Vec<Track>, String> {
    if let Some(cached) = load_cached("audio", &query, page) {
        return Ok(cached);
    }
    let end = (page + 1) * PAGE_SIZE;
    // `#songs` restricts YouTube Music search to song results.
    let url = format!(
        "https://music.youtube.com/search?q={}#songs",
        urlencode(query.trim())
    );
    let json = ytdlp_json_flat(url, end as u32, 30).await?;
    let page_tracks: Vec<Track> = parse_tracks(&json)
        .into_iter()
        .skip(page * PAGE_SIZE)
        .take(PAGE_SIZE)
        .map(|mut t| {
            t.is_video = false;
            t
        })
        .collect();
    store_cached("audio", &query, page, &page_tracks);
    Ok(page_tracks)
}

/// Search **regular YouTube** for a page of videos (`PAGE_SIZE` items). `page` is 0-based.
/// Cached on disk so repeat searches are instant.
pub(crate) async fn search_video(query: String, page: usize) -> Result<Vec<Track>, String> {
    if let Some(cached) = load_cached("video", &query, page) {
        return Ok(cached);
    }
    let end = (page + 1) * PAGE_SIZE;
    let json = ytdlp_json_flat(format!("ytsearch{end}:{}", query.trim()), end as u32, 30).await?;
    let page_tracks: Vec<Track> = parse_tracks(&json)
        .into_iter()
        .skip(page * PAGE_SIZE)
        .take(PAGE_SIZE)
        .map(|mut t| {
            t.is_video = true;
            t
        })
        .collect();
    store_cached("video", &query, page, &page_tracks);
    Ok(page_tracks)
}

/// Generated queue: YouTube's "Mix" (radio) playlist for a seed video.
/// Flat mode (fast); entries inherit the seed's audio/video kind.
pub(crate) async fn radio(seed_id: String, seed_is_video: bool) -> Result<Vec<Track>, String> {
    let url = format!("https://www.youtube.com/watch?v={seed_id}&list=RD{seed_id}");
    let json = ytdlp_json_flat(url, 30, 45).await?;
    let tracks: Vec<Track> = parse_tracks(&json)
        .into_iter()
        .filter(|t| t.id != seed_id)
        .map(|mut t| {
            t.is_video = seed_is_video;
            t
        })
        .collect();
    if tracks.is_empty() {
        Err("no related tracks found".into())
    } else {
        Ok(tracks)
    }
}
