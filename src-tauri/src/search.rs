use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::model::{Track, PAGE_SIZE, SEARCH_CACHE_TTL_SECS};
use crate::util::cache_dir;

/// Bump when the parsing/metadata changes so old cached pages are ignored.
const CACHE_VERSION: &str = "v4";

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
    let cached: CachedPage = CachedPage {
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

// ───────────────────────── YouTube HTTP client ─────────────────────────

fn http() -> Option<&'static reqwest::Client> {
    static CLIENT: OnceLock<Option<reqwest::Client>> = OnceLock::new();
    CLIENT
        .get_or_init(|| {
            reqwest::Client::builder()
                .local_address(IpAddr::V4(Ipv4Addr::UNSPECIFIED))
                .timeout(Duration::from_secs(15))
                .user_agent(
                    "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36",
                )
                .build()
                .ok()
        })
        .as_ref()
}

/// Percent-encode a query string for a URL (space → `+`).
fn urlencode(s: &str) -> String {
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

// ───────────────────────── YouTube innerTube search API ─────────────────────────

/// Call YouTube's innerTube search API and return parsed Track vec.
/// `endpoint`: "music" for YouTube Music, "regular" for regular YouTube.
async fn youtubei_search(query: &str, endpoint: &str) -> Result<Vec<Track>, String> {
    let client = http().ok_or("HTTP client unavailable")?;

    let (url, origin, referer, client_name, client_version) = if endpoint == "music" {
        (
            "https://www.youtube.com/youtubei/v1/search",
            "https://music.youtube.com",
            "https://music.youtube.com/",
            "WEB_REMIX",        // YouTube Music web client
            "2.20240718.00.00",
        )
    } else {
        (
            "https://www.youtube.com/youtubei/v1/search",
            "https://www.youtube.com",
            "https://www.youtube.com/",
            "WEB",
            "2.20240718.00.00",
        )
    };

    let body = serde_json::json!({
        "query": query,
        "context": {
            "client": {
                "clientName": client_name,
                "clientVersion": client_version,
                "hl": "en",
                "gl": "US",
            },
            "user": {},
        },
    });

    let resp = client
        .post(url)
        .header("Content-Type", "application/json")
        .header("X-Youtube-Client-Name", "1")
        .header("X-Youtube-Client-Version", client_version)
        .header("Origin", origin)
        .header("Referer", referer)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("request failed: {e}"))?;

    let status = resp.status();
    let body_text = resp.text().await.map_err(|e| format!("read failed: {e}"))?;

    if !status.is_success() {
        return Err(format!("HTTP {}", status));
    }

    let json: Value = serde_json::from_str(&body_text).map_err(|e| format!("parse failed: {e}"))?;

    // Check for YouTube error responses
    if let Some(error) = json.get("error") {
        return Err(format!("YouTube error: {error}"));
    }

    let tracks = parse_youtubei_response(&json)?;
    eprintln!("[ytm] youtubei_search ({}): {} tracks extracted", endpoint, tracks.len());
    if !tracks.is_empty() {
        return Ok(tracks);
    }

    // innerTube returned empty, fall back to HTML scraping
    eprintln!("[ytm] innerTube returned empty, falling back to HTML scrape");
    youtube_html_search(query).await
}

/// Fetch YouTube HTML search results and extract ytInitialData.
/// Fallback when innerTube API returns empty results.
async fn youtube_html_search(query: &str) -> Result<Vec<Track>, String> {
    let client = http().ok_or("HTTP client unavailable")?;
    let url = format!(
        "https://www.youtube.com/results?search_query={}",
        urlencode(query.trim())
    );

    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| format!("request failed: {e}"))?;

    let status = resp.status();
    let html = resp.text().await.map_err(|e| format!("read failed: {e}"))?;

    if !status.is_success() {
        return Err(format!("HTTP {}", status));
    }

    // Find ytInitialData
    let marker = "var ytInitialData = ";
    let start = html.find(marker).ok_or("no ytInitialData in HTML")?;
    let start = start + marker.len();

    // Find matching closing brace
    let mut depth = 0u32;
    let mut in_string = false;
    let mut escape = false;
    let mut end = start;
    for (i, ch) in html[start..].char_indices() {
        if escape {
            escape = false;
            continue;
        }
        if in_string {
            if ch == '\\' {
                escape = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    end = start + i + 1;
                    break;
                }
            }
            _ => {}
        }
    }
    if depth != 0 {
        return Err("no ytInitialData closing brace".into());
    }

    let json_str = &html[start..end];
    let json: Value = serde_json::from_str(json_str).map_err(|e| format!("parse failed: {e}"))?;
    // HTML scrape is fallback for regular YouTube, don't filter by Topic
    parse_youtubei_response(&json)
}

/// Parse the innerTube search response JSON into Track vec.
fn parse_youtubei_response(data: &Value) -> Result<Vec<Track>, String> {
    let mut tracks = Vec::new();

    // Strategy 1: Standard path via contents.twoColumnSearchResultsRenderer
    if let Some(two_col) = data
        .get("contents")
        .and_then(|c| c.get("twoColumnSearchResultsRenderer"))
    {
        eprintln!("[ytm] parse: found twoColumnSearchResultsRenderer");
        if let Some(primary) = two_col.get("primaryContents") {
            eprintln!("[ytm] parse: found primaryContents");
            if let Some(section_list) = primary.get("sectionListRenderer").and_then(|c| c.get("contents")).and_then(|c| c.as_array()) {
                eprintln!("[ytm] parse: found sectionListRenderer with {} sections", section_list.len());
                for section in section_list {
                    if let Some(items) = section.get("itemSectionRenderer").and_then(|s| s.get("contents")).and_then(|c| c.as_array()) {
                        eprintln!("[ytm] parse: found itemSectionRenderer with {} items", items.len());
                        for item in items {
                            if let Some(track) = extract_video_renderer(item) {
                                tracks.push(track);
                            }
                        }
                    }
                }
            } else {
                eprintln!("[ytm] parse: sectionListRenderer contents not found");
            }
        } else {
            eprintln!("[ytm] parse: primaryContents not found");
        }
    } else {
        eprintln!("[ytm] parse: twoColumnSearchResultsRenderer not found");
    }

    // Strategy 2: Fallback — recursively find all videoRenderer objects anywhere in JSON
    if tracks.is_empty() {
        eprintln!("[ytm] parse: trying recursive fallback");
        collect_video_renderers_recursive(data, &mut tracks);
    }

    eprintln!("[ytm] parse: total tracks extracted: {}", tracks.len());
    if tracks.is_empty() {
        return Err("no video results in response".into());
    }

    Ok(tracks)
}

/// Extract a Track from a videoRenderer object, or None if not a valid video.
fn extract_video_renderer(item: &Value) -> Option<Track> {
    let vr = item.get("videoRenderer")?;
    extract_video_renderer_from_vr(vr)
}

/// Extract a Track from a videoRenderer Value.
fn extract_video_renderer_from_vr(vr: &Value) -> Option<Track> {
    let id = vr.get("videoId")?.as_str()?.to_string();
    if id.is_empty() {
        return None;
    }

    let title = vr
        .get("title")
        .and_then(|t| t.get("runs"))
        .and_then(|r| r.as_array())
        .and_then(|r| r.first())
        .and_then(|r| r.get("text"))
        .and_then(|t| t.as_str())
        .unwrap_or_default()
        .to_string();

    let artist = vr
        .get("longBylineText")
        .and_then(|b| b.get("runs"))
        .and_then(|r| r.as_array())
        .and_then(|r| r.first())
        .and_then(|r| r.get("text"))
        .and_then(|t| t.as_str())
        .unwrap_or_default()
        .to_string();

    let duration = vr
        .get("lengthText")
        .and_then(|l| l.get("simpleText"))
        .and_then(|t| t.as_str())
        .and_then(|t| parse_duration(t));

    Some(Track {
        id,
        title,
        artist,
        duration,
        is_video: false,
    })
}

/// Recursively walk the JSON tree and collect all videoRenderer objects.
fn collect_video_renderers_recursive(value: &Value, tracks: &mut Vec<Track>) {
    match value {
        Value::Object(map) => {
            // If this object has a videoRenderer key, extract it
            if let Some(vr) = map.get("videoRenderer") {
                if let Some(track) = extract_video_renderer_from_vr(vr) {
                    tracks.push(track);
                }
            }
            // Recurse into all values
            for v in map.values() {
                collect_video_renderers_recursive(v, tracks);
            }
        }
        Value::Array(arr) => {
            for v in arr {
                collect_video_renderers_recursive(v, tracks);
            }
        }
        _ => {}
    }
}

fn parse_duration(s: &str) -> Option<f64> {
    // Formats: "3:33", "1:02:45", "33"
    let parts: Vec<&str> = s.split(':').collect();
    let mut total = 0.0;
    match parts.len() {
        3 => {
            total += parts[0].trim().parse::<f64>().ok()? * 3600.0;
            total += parts[1].trim().parse::<f64>().ok()? * 60.0;
            total += parts[2].trim().parse::<f64>().ok()?;
        }
        2 => {
            total += parts[0].trim().parse::<f64>().ok()? * 60.0;
            total += parts[1].trim().parse::<f64>().ok()?;
        }
        1 => {
            total += parts[0].trim().parse::<f64>().ok()?;
        }
        _ => return None,
    }
    Some(total)
}

// ───────────────────────── Resolve direct stream URL for playback ─────────────────────────

/// Resolve a YouTube video ID to a direct stream URL using youtubei/v1/player.
/// Returns a direct stream URL that mpv can play without ytdl_hook.
pub(crate) async fn resolve_youtube_stream(video_id: &str) -> Result<String, String> {
    let client = http().ok_or("HTTP client unavailable")?;

    let body = serde_json::json!({
        "videoId": video_id,
        "context": {
            "client": {
                "clientName": "WEB",
                "clientVersion": "2.20240718.00.00",
                "hl": "en",
                "gl": "US",
            },
            "user": {},
        },
    });

    let resp = client
        .post("https://www.youtube.com/youtubei/v1/player")
        .header("Content-Type", "application/json")
        .header("X-Youtube-Client-Name", "1")
        .header("X-Youtube-Client-Version", "2.20240718.00.00")
        .header("Origin", "https://www.youtube.com")
        .header("Referer", "https://www.youtube.com/")
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("request failed: {e}"))?;

    let status = resp.status();
    let body_text = resp.text().await.map_err(|e| format!("read failed: {e}"))?;

    if !status.is_success() {
        return Err(format!("HTTP {}", status));
    }

    let json: Value = serde_json::from_str(&body_text).map_err(|e| format!("parse failed: {e}"))?;

    if let Some(error) = json.get("error") {
        return Err(format!("YouTube error: {error}"));
    }

    // Check playability status — YouTube may refuse to serve a stream
    if let Some(playability) = json.get("playabilityStatus") {
        if let Some(status_str) = playability.get("status").and_then(|s| s.as_str()) {
            if status_str != "OK" {
                let reason = playability
                    .get("reason")
                    .and_then(|r| r.as_str())
                    .unwrap_or("unknown");
                return Err(format!("YouTube playability: {status_str} ({reason})"));
            }
        }
    }

    let streaming_data = json
        .get("streamingData")
        .ok_or("no streamingData in response")?;

    // Try adaptiveFormats first (separate audio/video), then formats
    let formats = streaming_data
        .get("adaptiveFormats")
        .and_then(|f| f.as_array())
        .or_else(|| streaming_data.get("formats").and_then(|f| f.as_array()))
        .ok_or("no formats in streamingData")?;

    for fmt in formats {
        let url = fmt
            .get("url")
            .and_then(|u| u.as_str())
            .unwrap_or("");
        if !url.is_empty() {
            return Ok(url.to_string());
        }
    }

    Err("no stream URL found".into())
}

// ───────────────────────── search ─────────────────────────

/// Search **YouTube** for a page of songs. `page` is 0-based.
pub(crate) async fn search_audio(query: String, page: usize) -> Result<Vec<Track>, String> {
    if let Some(cached) = load_cached("audio", &query, page) {
        eprintln!("[ytm] search_audio: cache hit, {} tracks", cached.len());
        return Ok(cached);
    }
    let tracks = youtubei_search(&query, "music").await?;
    eprintln!("[ytm] search_audio: youtubei_search returned {} tracks", tracks.len());
    // Slice to the requested page
    let start = page * PAGE_SIZE;
    let end = (start + PAGE_SIZE).min(tracks.len());
    let mut page_tracks = if start < tracks.len() {
        tracks[start..end].to_vec()
    } else {
        Vec::new()
    };
    eprintln!("[ytm] search_audio: page {} slice = {} tracks (start={}, end={})", page, page_tracks.len(), start, end);
    for t in page_tracks.iter_mut() {
        t.is_video = false;
    }
    store_cached("audio", &query, page, &page_tracks);
    Ok(page_tracks)
}

/// Search **YouTube** for a page of videos.
pub(crate) async fn search_video(query: String, page: usize) -> Result<Vec<Track>, String> {
    if let Some(cached) = load_cached("video", &query, page) {
        return Ok(cached);
    }
    let tracks = youtubei_search(&query, "regular").await?;
    let start = page * PAGE_SIZE;
    let end = (start + PAGE_SIZE).min(tracks.len());
    let mut page_tracks = if start < tracks.len() {
        tracks[start..end].to_vec()
    } else {
        Vec::new()
    };
    for t in page_tracks.iter_mut() {
        t.is_video = true;
    }
    store_cached("video", &query, page, &page_tracks);
    Ok(page_tracks)
}

/// Generated queue: YouTube's "Mix" (radio) playlist for a seed video.
pub(crate) async fn radio(seed_id: String, _seed_is_video: bool) -> Result<Vec<Track>, String> {
    let tracks = youtubei_search(&format!("related:{}", seed_id), "regular").await?;
    if tracks.is_empty() {
        Err("no related tracks found".into())
    } else {
        Ok(tracks)
    }
}
