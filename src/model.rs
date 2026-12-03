use std::path::PathBuf;

use iced::widget::image;
use serde::{Deserialize, Serialize};

/// How many seconds before the crossfade starts the next track is loaded (paused, silent).
pub(crate) const PRELOAD_LEAD: f64 = 15.0;
pub(crate) const DEFAULT_CROSSFADE: f32 = 5.0;

/// Viewport width at which the sidebar switches from overlay (mobile) to inline (desktop).
pub(crate) const SIDEBAR_BREAKPOINT: f32 = 800.0;
pub(crate) const SIDEBAR_WIDTH: f32 = 250.0;

/// How many search results to fetch per page.
pub(crate) const PAGE_SIZE: usize = 20;
/// How long a cached search page stays valid (24 h).
pub(crate) const SEARCH_CACHE_TTL_SECS: u64 = 24 * 60 * 60;

/// Design tokens for consistent spacing, radii, and motion.
pub(crate) mod design {
    use iced::{Background, Border, Color, Theme};

    /// Spacing scale (multiples of 4).
    pub const SPACE_1: f32 = 4.0;
    pub const SPACE_2: f32 = 8.0;
    pub const SPACE_3: f32 = 12.0;
    pub const SPACE_4: f32 = 16.0;
    pub const SPACE_6: f32 = 24.0;

    /// Border radius scale.
    pub const RADIUS_SM: f32 = 4.0;
    pub const RADIUS_MD: f32 = 8.0;
    pub const RADIUS_FULL: f32 = 999.0;

    /// Common border styles.
    pub fn border_subtle() -> Border {
        Border {
            radius: RADIUS_MD.into(),
            width: 1.0,
            color: Color::from_rgb(0.18, 0.24, 0.35),
        }
    }

    pub fn border_focus() -> Border {
        Border {
            radius: RADIUS_MD.into(),
            width: 2.0,
            color: Color::from_rgb(0.51, 0.67, 1.0),
        }
    }

    /// Subtle background overlay for cards/panels.
    pub fn card_bg(theme: &Theme) -> Background {
        let bg = theme.extended_palette().background.base.color;
        Color::from_rgba(bg.r, bg.g, bg.b, 0.7).into()
    }

    /// Hover background for interactive rows.
    pub fn hover_bg(_theme: &Theme) -> Background {
        Color::from_rgba(1.0, 1.0, 1.0, 0.04).into()
    }

    /// Active/playing row background.
    pub fn active_bg() -> Background {
        Color::from_rgba(0.51, 0.67, 1.0, 0.10).into()
    }
}

// ───────────────────────── data ─────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Track {
    pub(crate) id: String,
    pub(crate) title: String,
    pub(crate) artist: String,
    pub(crate) duration: Option<f64>,
    #[serde(default)]
    pub(crate) is_video: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub(crate) enum Tab {
    #[default]
    Audio,
    Video,
    Queue,
    Library,
    Playlists,
    Radio,
    Settings,
}

/// Everything needed to pick up where the user left off.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Session {
    pub(crate) query: String,
    pub(crate) audio_results: Vec<Track>,
    pub(crate) video_results: Vec<Track>,
    pub(crate) queue: Vec<Track>,
    pub(crate) queue_pos: Option<usize>,
    pub(crate) position: f64,
    pub(crate) volume: Option<f32>,
    pub(crate) crossfade: Option<f32>,
    pub(crate) tab: Tab,
}

#[derive(Debug, Clone)]
pub(crate) enum Msg {
    QueryChanged(String),
    Search,
    AudioSearched(u64, usize, Result<Vec<Track>, String>),
    VideoSearched(u64, usize, Result<Vec<Track>, String>),
    Scrolled(iced::widget::scrollable::Viewport),
    PlayResult(usize),
    PlayQueue(usize),
    Toggle,
    Stop,
    Next,
    Prev,
    Volume(f32),
    Crossfade(f32),
    SeekPreview(f64),
    SeekCommit,
    Tick,
    FadeTick,
    Progress(PathBuf, Option<f64>, Option<f64>),
    Radio(u64, bool, Result<Vec<Track>, String>),
    Cover(String, Option<image::Handle>),
    ShowTab(Tab),
    CloseRequested,
    Ignored,
    WindowResized(f32),
    SidebarToggle,
    ToggleMini,
}
