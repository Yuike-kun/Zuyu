use serde::{Deserialize, Serialize};

/// How many seconds before the crossfade starts the next track is loaded (paused, silent).
pub(crate) const PRELOAD_LEAD: f64 = 15.0;
pub(crate) const DEFAULT_CROSSFADE: f32 = 5.0;

/// How many search results to fetch per page.
pub(crate) const PAGE_SIZE: usize = 20;
/// How long a cached search page stays valid (24 h).
pub(crate) const SEARCH_CACHE_TTL_SECS: u64 = 24 * 60 * 60;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Track {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub duration: Option<f64>,
    #[serde(default)]
    pub is_video: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Playlist {
    pub id: String,
    pub name: String,
    pub tracks: Vec<Track>,
}

/// Everything needed to pick up where the user left off.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Session {
    pub query: String,
    pub audio_results: Vec<Track>,
    pub video_results: Vec<Track>,
    pub queue: Vec<Track>,
    pub queue_pos: Option<usize>,
    pub position: f64,
    pub volume: Option<f32>,
    pub crossfade: Option<f32>,
    pub playlists: Vec<Playlist>,
    pub recently_played: Vec<Track>,
    pub audio_format: String,
    pub audio_bitrate: String,
}
