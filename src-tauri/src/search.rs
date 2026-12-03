use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::model::{Track, PAGE_SIZE, SEARCH_CACHE_TTL_SECS};
use crate::util::cache_dir;

/// Bump when the parsing/metadata changes so old cached pages are ignored.
const CACHE_VERSION: &str = "v2";

// ───────────────────────── search cache ─────────────────────────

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
    Some(dir.join(format!(
        "{source}-{CACHE_VERSION}-{:016x}-{page}.json",
        query_hash(query)
    )))
}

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
async fn ytdlp_json_flat(target: String, end: u32, timeout_secs: u64) -> Result<Value, String> {
    let ytdlp_path = crate::util::find_yt_dlp().map_err(|e| format!("{e}"))?;
    let mut cmd = tokio::process::Command::new(ytdlp_path);
    cmd.args(["--flat-playlist", "-J", "--no-warnings", "--socket-timeout", "10", "--force-ipv4"])
        .args(["--playlist-end", &end.to_string()])
        .arg(target)
        .kill_on_drop(true);

    let out = tokio::time::timeout(Duration::from_secs(timeout_secs), cmd.output())
        .await
        .map_err(|_| format!("timed out after {timeout_secs}s"))?
        .map_err(|e| format!("could not run yt-dlp: {e}"))?;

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

fn str_field(v: &Value) -> Option<&str> {
    v.as_str()
        .or_else(|| v.get("name").and_then(|n| n.as_str()))
}

/// Best-effort artist from the many shapes yt-dlp returns across extractors.
fn artist_of(e: &Value) -> Option<String> {
    for key in ["channel", "uploader", "artist", "creator", "album_artist"] {
        if let Some(raw) = str_field(&e[key]) {
            let cleaned = raw.trim().trim_end_matches(" - Topic").trim();
            if !cleaned.is_empty() && !cleaned.eq_ignore_ascii_case("unknown") {
                return Some(cleaned.to_string());
            }
        }
    }
    None
}

pub(crate) fn parse_tracks(json: &Value) -> Vec<Track> {
    json["entries"]
        .as_array()
        .map(|entries| {
            entries
                .iter()
                .filter_map(|e| {
                    Some(Track {
                        id: e["id"].as_str()?.to_string(),
                        title: e["title"].as_str()?.to_string(),
                        artist: artist_of(e).unwrap_or_default(),
                        duration: e["duration"].as_f64(),
                        is_video: false,
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

fn http() -> Option<&'static reqwest::Client> {
    static CLIENT: OnceLock<Option<reqwest::Client>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::Client::builder()
                // Bind to IPv4 only (broken IPv6 routes to YouTube are common).
                .local_address(IpAddr::V4(Ipv4Addr::UNSPECIFIED))
                .timeout(Duration::from_secs(6))
                .build()
                .ok()
        })
        .as_ref()
}

/// Ask YouTube's oEmbed endpoint for the channel name when the flat search
/// JSON omitted it (this is why some results showed "Unknown").
async fn oembed_artist(id: &str) -> Option<String> {
    let client = http()?;
    let url = format!(
        "https://www.youtube.com/oembed?url=https://www.youtube.com/watch?v={id}&format=json"
    );
    let v: Value = client
        .get(url)
        .send()
        .await
        .ok()?
        .error_for_status()
        .ok()?
        .json()
        .await
        .ok()?;
    let name = v
        .get("author_name")?
        .as_str()?
        .trim()
        .trim_end_matches(" - Topic")
        .trim();
    if name.is_empty() {
        None
    } else {
        Some(name.to_string())
    }
}

/// Fill in artists the flat search JSON omitted. Never blocks a search for
/// long: the whole pass is capped, and anything unresolved becomes "Unknown".
async fn enrich_artists(tracks: &mut [Track]) {
    let _ = tokio::time::timeout(Duration::from_secs(5), fill_artists(tracks)).await;
    for t in tracks.iter_mut() {
        if t.artist.trim().is_empty() {
            t.artist = "Unknown".to_string();
        }
    }
}

async fn fill_artists(tracks: &mut [Track]) {
    use tokio::task::JoinSet;
    let mut set: JoinSet<(usize, Option<String>)> = JoinSet::new();
    for (i, t) in tracks.iter().enumerate() {
        if t.artist.trim().is_empty() {
            let id = t.id.clone();
            set.spawn(async move { (i, oembed_artist(&id).await) });
        }
    }
    while let Some(joined) = set.join_next().await {
        if let Ok((i, Some(name))) = joined {
            if let Some(t) = tracks.get_mut(i) {
                t.artist = name;
            }
        }
    }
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

/// Slice one page out of a flat-playlist JSON result.
fn page_of(json: &Value, page: usize) -> Vec<Track> {
    parse_tracks(json)
        .into_iter()
        .skip(page * PAGE_SIZE)
        .take(PAGE_SIZE)
        .collect()
}

/// Search **YouTube Music** for a page of songs. `page` is 0-based.
/// Falls back to a regular YouTube search if the Music endpoint fails or
/// returns nothing, so a search never silently comes up empty.
pub(crate) async fn search_audio(query: String, page: usize) -> Result<Vec<Track>, String> {
    if let Some(cached) = load_cached("audio", &query, page) {
        return Ok(cached);
    }
    let end = (page + 1) * PAGE_SIZE;
    let music_url = format!(
        "https://music.youtube.com/search?q={}#songs",
        urlencode(query.trim())
    );
    let mut page_tracks = match ytdlp_json_flat(music_url, end as u32, 30).await {
        Ok(json) => page_of(&json, page),
        Err(_) => Vec::new(),
    };
    if page_tracks.is_empty() {
        let json = ytdlp_json_flat(format!("ytsearch{end}:{}", query.trim()), end as u32, 30).await?;
        page_tracks = page_of(&json, page);
    }
    for t in page_tracks.iter_mut() {
        t.is_video = false;
    }
    enrich_artists(&mut page_tracks).await;
    store_cached("audio", &query, page, &page_tracks);
    Ok(page_tracks)
}

/// Search **regular YouTube** for a page of videos.
pub(crate) async fn search_video(query: String, page: usize) -> Result<Vec<Track>, String> {
    if let Some(cached) = load_cached("video", &query, page) {
        return Ok(cached);
    }
    let end = (page + 1) * PAGE_SIZE;
    let json = ytdlp_json_flat(format!("ytsearch{end}:{}", query.trim()), end as u32, 30).await?;
    let mut page_tracks: Vec<Track> = parse_tracks(&json)
        .into_iter()
        .skip(page * PAGE_SIZE)
        .take(PAGE_SIZE)
        .map(|mut t| {
            t.is_video = true;
            t
        })
        .collect();
    enrich_artists(&mut page_tracks).await;
    store_cached("video", &query, page, &page_tracks);
    Ok(page_tracks)
}

/// Generated queue: YouTube's "Mix" (radio) playlist for a seed video.
pub(crate) async fn radio(seed_id: String, seed_is_video: bool) -> Result<Vec<Track>, String> {
    let url = format!("https://www.youtube.com/watch?v={seed_id}&list=RD{seed_id}");
    let json = ytdlp_json_flat(url, 30, 45).await?;
    let mut tracks: Vec<Track> = parse_tracks(&json)
        .into_iter()
        .filter(|t| t.id != seed_id)
        .map(|mut t| {
            t.is_video = seed_is_video;
            t
        })
        .collect();
    enrich_artists(&mut tracks).await;
    if tracks.is_empty() {
        Err("no related tracks found".into())
    } else {
        Ok(tracks)
    }
}
