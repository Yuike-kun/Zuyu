use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use iced::widget::{
    button, column, container, image, row, scrollable, slider, stack, text, text_input, Space,
};
use iced::{Alignment, Color, ContentFit, Element, Length, Subscription, Task, Theme};
use serde_json::json;

use crate::model::{
    Msg, Session, Tab, Track, DEFAULT_CROSSFADE, PAGE_SIZE, SIDEBAR_BREAKPOINT, SIDEBAR_WIDTH,
};
use crate::player::{
    crossfade_action, fade_gains, mpv_cmd, mpv_task, spawn_mpv, CfAction, Fade, Player, Preload,
};
use crate::search::{radio, search_audio, search_video};
use crate::util::{fetch_cover, fmt_time, load_session, state_dir};

pub(crate) struct App {
    query: String,
    audio_results: Vec<Track>,
    video_results: Vec<Track>,
    search_gen: u64,
    audio_offset: usize,
    video_offset: usize,
    audio_searching: bool,
    video_searching: bool,
    audio_exhausted: bool,
    video_exhausted: bool,
    status: String,
    tab: Tab,

    queue: Vec<Track>,
    queue_pos: Option<usize>,
    radio_gen: u64,
    radio_loading: bool,
    wait_next: bool,

    playing: bool,
    position: f64,
    duration: f64,
    seek_preview: Option<f64>,
    volume: f32,
    crossfade: f32,
    ticks: u32,

    covers: HashMap<String, image::Handle>,
    covers_requested: HashSet<String>,

    current: Option<Player>,
    preload: Option<Preload>,
    preload_failed: Option<usize>,
    fade: Option<Fade>,
    sock_n: u32,

    window_width: f32,
    sidebar_open: bool,
    mini: bool,
}

// ───────────────────────── app ─────────────────────────

impl App {
    pub(crate) fn new() -> (Self, Task<Msg>) {
        let mut app = Self {
            query: String::new(),
            audio_results: Vec::new(),
            video_results: Vec::new(),
            search_gen: 0,
            audio_offset: 0,
            video_offset: 0,
            audio_searching: false,
            video_searching: false,
            audio_exhausted: false,
            video_exhausted: false,
            status: "Type something and press Enter.".into(),
            tab: Tab::Audio,
            queue: Vec::new(),
            queue_pos: None,
            radio_gen: 0,
            radio_loading: false,
            wait_next: false,
            playing: false,
            position: 0.0,
            duration: 0.0,
            seek_preview: None,
            volume: 70.0,
            crossfade: DEFAULT_CROSSFADE,
            ticks: 0,
            covers: HashMap::new(),
            covers_requested: HashSet::new(),
            current: None,
            preload: None,
            preload_failed: None,
            fade: None,
            sock_n: 0,
            window_width: 1000.0,
            sidebar_open: false,
            mini: false,
        };

        let mut task = Task::none();
        if let Some(s) = load_session() {
            app.query = s.query;
            app.audio_results = s.audio_results;
            app.video_results = s.video_results;
            app.queue = s.queue;
            app.queue_pos = s.queue_pos.filter(|i| *i < app.queue.len());
            app.position = s.position;
            app.volume = s.volume.unwrap_or(70.0);
            app.crossfade = s.crossfade.unwrap_or(DEFAULT_CROSSFADE);
            app.tab = s.tab;
            app.duration = app.current_track().and_then(|t| t.duration).unwrap_or(0.0);
            if let Some(t) = app.current_track() {
                app.status = format!("Session restored: “{}”. Press ▶ to continue.", t.title);
            } else if !app.audio_results.is_empty() || !app.video_results.is_empty() {
                app.status = "Session restored.".into();
            }
            let all: Vec<Track> = app
                .queue
                .iter()
                .chain(app.audio_results.iter())
                .chain(app.video_results.iter())
                .cloned()
                .collect();
            task = app.want_covers(&all);
        }
        (app, task)
    }

    pub(crate) fn theme(&self) -> Theme {
        Theme::Nightfly
    }

    pub(crate) fn subscription(&self) -> Subscription<Msg> {
        let close = iced::window::close_requests().map(|_| Msg::CloseRequested);
        let tick = if self.current.is_some() {
            iced::time::every(Duration::from_millis(500)).map(|_| Msg::Tick)
        } else {
            Subscription::none()
        };
        let fade = if self.fade.is_some() {
            iced::time::every(Duration::from_millis(100)).map(|_| Msg::FadeTick)
        } else {
            Subscription::none()
        };
        let resize = iced::window::resize_events()
            .map(|(_id, size)| Msg::WindowResized(size.width));
        Subscription::batch([close, tick, fade, resize])
    }

    fn current_track(&self) -> Option<&Track> {
        self.queue_pos.and_then(|i| self.queue.get(i))
    }

    fn current_sock(&self) -> Option<PathBuf> {
        self.current.as_ref().map(|c| c.sock.clone())
    }

    pub(crate) fn update(&mut self, msg: Msg) -> Task<Msg> {
        match msg {
            Msg::QueryChanged(q) => {
                self.query = q;
                Task::none()
            }
            Msg::Search => {
                let q = self.query.trim().to_string();
                if q.is_empty() {
                    return Task::none();
                }
                // New search: invalidate any in-flight results and reset both tabs.
                self.search_gen += 1;
                let gen = self.search_gen;
                self.audio_results.clear();
                self.video_results.clear();
                self.audio_offset = 0;
                self.video_offset = 0;
                self.audio_searching = true;
                self.video_searching = true;
                self.audio_exhausted = false;
                self.video_exhausted = false;
                self.status = format!("Searching “{q}”…");
                // Two independent sources: YouTube Music (audio) + YouTube (video).
                let audio_q = q.clone();
                Task::batch([
                    Task::perform(search_audio(audio_q, 0), move |r| {
                        Msg::AudioSearched(gen, 0, r)
                    }),
                    Task::perform(search_video(q, 0), move |r| {
                        Msg::VideoSearched(gen, 0, r)
                    }),
                ])
            }
            Msg::AudioSearched(gen, page, res) => {
                if gen != self.search_gen {
                    return Task::none(); // stale: a newer search superseded this
                }
                self.audio_searching = false;
                match res {
                    Ok(tracks) => {
                        let count = tracks.len();
                        let mut seen: HashSet<String> =
                            self.audio_results.iter().map(|t| t.id.clone()).collect();
                        let fresh: Vec<Track> = tracks
                            .into_iter()
                            .filter(|t| seen.insert(t.id.clone()))
                            .collect();
                        let added = fresh.len();
                        self.audio_results.extend(fresh);
                        self.audio_offset = page + 1;
                        if count < PAGE_SIZE || added == 0 {
                            self.audio_exhausted = true;
                        }
                        self.status = format!(
                            "{} audio · {} video",
                            self.audio_results.len(),
                            self.video_results.len()
                        );
                        self.save_session();
                        let list = self.audio_results.clone();
                        self.want_covers(&list)
                    }
                    Err(e) => {
                        self.audio_exhausted = true;
                        self.status = e;
                        Task::none()
                    }
                }
            }
            Msg::VideoSearched(gen, page, res) => {
                if gen != self.search_gen {
                    return Task::none(); // stale
                }
                self.video_searching = false;
                match res {
                    Ok(tracks) => {
                        let count = tracks.len();
                        let mut seen: HashSet<String> =
                            self.video_results.iter().map(|t| t.id.clone()).collect();
                        let fresh: Vec<Track> = tracks
                            .into_iter()
                            .filter(|t| seen.insert(t.id.clone()))
                            .collect();
                        let added = fresh.len();
                        self.video_results.extend(fresh);
                        self.video_offset = page + 1;
                        if count < PAGE_SIZE || added == 0 {
                            self.video_exhausted = true;
                        }
                        self.status = format!(
                            "{} audio · {} video",
                            self.audio_results.len(),
                            self.video_results.len()
                        );
                        self.save_session();
                        let list = self.video_results.clone();
                        self.want_covers(&list)
                    }
                    Err(e) => {
                        self.video_exhausted = true;
                        self.status = e;
                        Task::none()
                    }
                }
            }
            Msg::Scrolled(viewport) => {
                // Trigger load-more only when the list actually overflows the viewport
                // and we're within ~200px of the bottom. Requiring content > viewport
                // prevents an infinite load loop when the list is shorter than the view.
                let bounds = viewport.bounds();
                let content = viewport.content_bounds();
                if content.height > bounds.height + 1.0 {
                    let offset_y = viewport.absolute_offset().y;
                    if content.height - bounds.height - offset_y < 200.0 {
                        return match self.tab {
                            Tab::Audio => self.load_more_audio(),
                            Tab::Video => self.load_more_video(),
                            Tab::Queue => Task::none(),
                        };
                    }
                }
                Task::none()
            }
            Msg::PlayResult(i) => {
                let track = match self.tab {
                    Tab::Video => self.video_results.get(i).cloned(),
                    _ => self.audio_results.get(i).cloned(),
                };
                let Some(track) = track else {
                    return Task::none();
                };
                // New seed → new generated queue.
                self.radio_gen += 1;
                self.radio_loading = false;
                self.wait_next = false;
                self.queue = vec![track];
                self.start_playback(0, 0.0)
            }
            Msg::PlayQueue(i) => self.start_playback(i, 0.0),
            Msg::Toggle => {
                // Pausing mid-crossfade: just finish the fade first.
                let finish = self.finish_fade();
                if let Some(sock) = self.current_sock() {
                    self.playing = !self.playing;
                    self.save_session();
                    return Task::batch([finish, mpv_task(sock, json!(["cycle", "pause"]))]);
                }
                // Nothing running (e.g. just restored the session): resume where we were.
                if let Some(i) = self.queue_pos {
                    let start = self.position;
                    return self.start_playback(i, start);
                }
                Task::none()
            }
            Msg::Stop => {
                self.stop();
                self.save_session();
                Task::none()
            }
            Msg::Next => {
                // If the next track is already preloaded, blend into it with a short fade.
                if self.crossfade >= 0.5 && self.fade.is_none() && self.playing {
                    if let (Some(pos), Some(pre)) = (self.queue_pos, self.preload.as_mut()) {
                        let alive = matches!(pre.player.child.try_wait(), Ok(None));
                        if alive && pre.idx == pos + 1 {
                            return self.begin_crossfade(self.crossfade.min(3.0));
                        }
                    }
                }
                self.go_next()
            }
            Msg::Prev => match self.queue_pos {
                Some(i) if i > 0 => self.start_playback(i - 1, 0.0),
                _ => Task::none(),
            },
            Msg::Volume(v) => {
                self.volume = v;
                // During a fade the fade ticks drive the volume.
                if self.fade.is_none() {
                    if let Some(sock) = self.current_sock() {
                        return mpv_task(sock, json!(["set_property", "volume", v]));
                    }
                }
                Task::none()
            }
            Msg::Crossfade(v) => {
                self.crossfade = v;
                if v < 0.5 {
                    if let Some(pre) = self.preload.take() {
                        pre.player.kill();
                    }
                }
                Task::none()
            }
            Msg::SeekPreview(v) => {
                // While dragging, show the previewed position and don't let ticks fight it.
                self.seek_preview = Some(v);
                self.position = v;
                Task::none()
            }
            Msg::SeekCommit => {
                let Some(v) = self.seek_preview.take() else {
                    return Task::none();
                };
                self.position = v;
                match self.current_sock() {
                    Some(sock) => mpv_task(sock, json!(["seek", v, "absolute"])),
                    None => Task::none(),
                }
            }
            Msg::Tick => {
                self.ticks += 1;

                let exited = match self.current.as_mut() {
                    Some(cur) => matches!(cur.child.try_wait(), Ok(Some(_))),
                    None => false,
                };
                if exited {
                    if let Some(p) = self.current.take() {
                        p.kill();
                    }
                    self.playing = false;
                    if self.position > 1.0 {
                        // Played properly and finished → next track.
                        self.position = 0.0;
                        return self.go_next();
                    }
                    // mpv died before playback ever started: don't skip through the queue.
                    self.status =
                        "Playback failed. Check that mpv and yt-dlp work and are up to date."
                            .into();
                    return Task::none();
                }

                if self.ticks % 10 == 0 {
                    self.save_session();
                }

                let Some(sock) = self.current_sock() else {
                    return Task::none();
                };
                Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            let pos = mpv_cmd(&sock, json!(["get_property", "time-pos"]))
                                .ok()
                                .and_then(|v| v.as_f64());
                            let dur = mpv_cmd(&sock, json!(["get_property", "duration"]))
                                .ok()
                                .and_then(|v| v.as_f64());
                            (sock, pos, dur)
                        })
                        .await
                        .unwrap_or_else(|_| (PathBuf::new(), None, None))
                    },
                    |(s, p, d)| Msg::Progress(s, p, d),
                )
            }
            Msg::FadeTick => {
                let Some(fade) = self.fade.as_ref() else {
                    return Task::none();
                };
                let p = (fade.started.elapsed().as_secs_f32() / fade.secs).clamp(0.0, 1.0);
                let (gain_in, gain_out) = fade_gains(p);
                let out_sock = fade.out.sock.clone();

                let mut tasks = vec![mpv_task(
                    out_sock,
                    json!(["set_property", "volume", self.volume * gain_out]),
                )];
                if let Some(sock) = self.current_sock() {
                    tasks.push(mpv_task(
                        sock,
                        json!(["set_property", "volume", self.volume * gain_in]),
                    ));
                }
                if p >= 1.0 {
                    if let Some(f) = self.fade.take() {
                        f.out.kill();
                    }
                    self.save_session();
                }
                Task::batch(tasks)
            }
            Msg::Progress(sock, pos, dur) => {
                // Ignore replies from a player that is no longer the current one.
                if self.current.as_ref().map(|c| c.sock != sock).unwrap_or(true) {
                    return Task::none();
                }
                // Don't clobber the position while the user is dragging the seek bar.
                if let Some(p) = pos {
                    if self.seek_preview.is_none() {
                        self.position = p;
                    }
                }
                if let Some(d) = dur {
                    self.duration = d;
                }
                Task::batch([self.crossfade_step(), self.ensure_queue()])
            }
            Msg::Radio(gen, _seed_is_video, res) => {
                if gen != self.radio_gen {
                    return Task::none(); // result for a queue that no longer exists
                }
                self.radio_loading = false;
                match res {
                    Ok(tracks) => {
                        let mut seen: HashSet<String> =
                            self.queue.iter().map(|t| t.id.clone()).collect();
                        let new: Vec<Track> = tracks
                            .into_iter()
                            .filter(|t| seen.insert(t.id.clone()))
                            .collect();
                        let added = new.len();
                        self.queue.extend(new.iter().cloned());
                        self.save_session();

                        let covers = self.want_covers(&new);
                        if self.wait_next {
                            self.wait_next = false;
                            if let Some(i) = self.queue_pos {
                                if i + 1 < self.queue.len() {
                                    return Task::batch([covers, self.start_playback(i + 1, 0.0)]);
                                }
                            }
                            self.status = "No more tracks to play.".into();
                        } else if added > 0 {
                            self.status = format!("Queue extended (+{added})");
                        }
                        covers
                    }
                    Err(e) => {
                        self.wait_next = false;
                        self.status = format!("Couldn't generate queue: {e}");
                        Task::none()
                    }
                }
            }
            Msg::Cover(id, handle) => {
                if let Some(h) = handle {
                    self.covers.insert(id, h);
                }
                Task::none()
            }
            Msg::ShowTab(tab) => {
                self.tab = tab;
                // Lazily fetch this tab if it's empty and a query is already entered.
                match tab {
                    Tab::Audio if self.audio_results.is_empty() => self.load_more_audio(),
                    Tab::Video if self.video_results.is_empty() => self.load_more_video(),
                    _ => Task::none(),
                }
            }
            Msg::CloseRequested => {
                self.save_session();
                self.kill_all();
                iced::exit()
            }
            Msg::Ignored => Task::none(),
            Msg::WindowResized(w) => {
                self.window_width = w;
                Task::none()
            }
            Msg::SidebarToggle => {
                self.sidebar_open = !self.sidebar_open;
                Task::none()
            }
            Msg::ToggleMini => {
                self.mini = !self.mini;
                Task::none()
            }
        }
    }

    fn new_sock(&mut self) -> PathBuf {
        self.sock_n += 1;
        std::env::temp_dir().join(format!("ytm-iced-{}-{}.sock", std::process::id(), self.sock_n))
    }

    /// Hard-start the queue item at `idx` (resuming at `start` seconds). Cancels any crossfade.
    fn start_playback(&mut self, idx: usize, start: f64) -> Task<Msg> {
        let Some(track) = self.queue.get(idx).cloned() else {
            return Task::none();
        };
        self.kill_all();
        self.preload_failed = None;
        self.seek_preview = None;
        let sock = self.new_sock();

        match spawn_mpv(&sock, &track, self.volume, start, false) {
            Ok(child) => {
                self.current = Some(Player { child, sock });
                self.queue_pos = Some(idx);
                self.playing = true;
                self.position = start;
                self.duration = track.duration.unwrap_or(0.0);
                self.status = format!("Playing: {}", track.title);
            }
            Err(e) => {
                self.status = format!("Could not start mpv: {e} (is mpv installed?)");
                return Task::none();
            }
        }
        self.save_session();
        // Defer queue generation until playback is actually up, so the extra yt-dlp
        // call doesn't compete with mpv's own extraction during the initial load.
        Task::none()
    }

    /// Decide whether to preload the next track or start the crossfade. Runs on every progress update.
    fn crossfade_step(&mut self) -> Task<Msg> {
        if self.crossfade < 0.5
            || self.fade.is_some()
            || !self.playing
            || self.current.is_none()
            || self.duration <= 0.0
        {
            return Task::none();
        }
        let Some(pos) = self.queue_pos else {
            return Task::none();
        };
        let next_idx = pos + 1;
        if next_idx >= self.queue.len() {
            return Task::none();
        }

        // Drop a preload that died (stream failed to load) or no longer matches the next track.
        let (stale, died) = match self.preload.as_mut() {
            Some(pre) => (
                pre.idx != next_idx,
                matches!(pre.player.child.try_wait(), Ok(Some(_))),
            ),
            None => (false, false),
        };
        if stale || died {
            if let Some(pre) = self.preload.take() {
                if died {
                    self.preload_failed = Some(pre.idx);
                }
                pre.player.kill();
            }
        }

        let remaining = self.duration - self.position;
        match crossfade_action(remaining, self.crossfade as f64, self.preload.is_some()) {
            CfAction::Wait => Task::none(),
            CfAction::Begin => self.begin_crossfade(self.crossfade),
            CfAction::Preload => {
                if self.preload_failed == Some(next_idx) {
                    return Task::none(); // don't retry a stream that already failed
                }
                let track = self.queue[next_idx].clone();
                let sock = self.new_sock();
                if let Ok(child) = spawn_mpv(&sock, &track, 0.0, 0.0, true) {
                    self.preload = Some(Preload {
                        idx: next_idx,
                        player: Player { child, sock },
                    });
                }
                Task::none()
            }
        }
    }

    /// Promote the preloaded track to current and fade the old one out.
    fn begin_crossfade(&mut self, secs: f32) -> Task<Msg> {
        if self.preload.is_none() || self.current.is_none() || self.fade.is_some() {
            return Task::none();
        }
        let (Some(pre), Some(out)) = (self.preload.take(), self.current.take()) else {
            return Task::none();
        };
        let Some(track) = self.queue.get(pre.idx).cloned() else {
            pre.player.kill();
            self.current = Some(out);
            return Task::none();
        };

        let sock_in = pre.player.sock.clone();
        self.current = Some(pre.player);
        self.queue_pos = Some(pre.idx);
        self.preload_failed = None;
        self.playing = true;
        self.position = 0.0;
        self.duration = track.duration.unwrap_or(0.0);
        self.status = format!("Playing: {}", track.title);
        self.fade = Some(Fade {
            started: Instant::now(),
            secs: secs.max(0.5),
            out,
        });
        self.save_session();

        let unpause = mpv_task(sock_in, json!(["set_property", "pause", false]));
        Task::batch([unpause, self.ensure_queue()])
    }

    /// End a crossfade right now: stop the old track and put the new one at full volume.
    fn finish_fade(&mut self) -> Task<Msg> {
        let Some(f) = self.fade.take() else {
            return Task::none();
        };
        f.out.kill();
        match self.current_sock() {
            Some(sock) => mpv_task(sock, json!(["set_property", "volume", self.volume])),
            None => Task::none(),
        }
    }

    /// Load the next page of Audio (YouTube Music) search results.
    fn load_more_audio(&mut self) -> Task<Msg> {
        if self.audio_searching || self.audio_exhausted || self.query.trim().is_empty() {
            return Task::none();
        }
        let q = self.query.trim().to_string();
        let page = self.audio_offset;
        let gen = self.search_gen;
        self.audio_searching = true;
        Task::perform(search_audio(q, page), move |r| Msg::AudioSearched(gen, page, r))
    }

    /// Load the next page of Video (YouTube) search results.
    fn load_more_video(&mut self) -> Task<Msg> {
        if self.video_searching || self.video_exhausted || self.query.trim().is_empty() {
            return Task::none();
        }
        let q = self.query.trim().to_string();
        let page = self.video_offset;
        let gen = self.search_gen;
        self.video_searching = true;
        Task::perform(search_video(q, page), move |r| Msg::VideoSearched(gen, page, r))
    }

    /// True while either tab is loading search results.
    fn any_searching(&self) -> bool {
        self.audio_searching || self.video_searching
    }

    /// Keep the queue topped up: when few tracks remain, generate more from the current one.
    fn ensure_queue(&mut self) -> Task<Msg> {
        let Some(pos) = self.queue_pos else {
            return Task::none();
        };
        let remaining = self.queue.len().saturating_sub(pos + 1);
        if remaining > 3 || self.radio_loading {
            return Task::none();
        }
        let Some(seed_track) = self.queue.get(pos) else {
            return Task::none();
        };
        let seed_id = seed_track.id.clone();
        let seed_is_video = seed_track.is_video;
        self.radio_loading = true;
        let gen = self.radio_gen;
        Task::perform(
            radio(seed_id, seed_is_video),
            move |r| Msg::Radio(gen, seed_is_video, r),
        )
    }

    fn go_next(&mut self) -> Task<Msg> {
        match self.queue_pos {
            Some(i) if i + 1 < self.queue.len() => self.start_playback(i + 1, 0.0),
            Some(_) => {
                self.wait_next = true;
                self.status = "Generating more tracks…".into();
                self.ensure_queue()
            }
            None => Task::none(),
        }
    }

    fn kill_all(&mut self) {
        if let Some(p) = self.current.take() {
            p.kill();
        }
        if let Some(pre) = self.preload.take() {
            pre.player.kill();
        }
        if let Some(f) = self.fade.take() {
            f.out.kill();
        }
    }

    fn stop(&mut self) {
        self.kill_all();
        self.playing = false;
        self.position = 0.0;
    }

    fn want_covers(&mut self, tracks: &[Track]) -> Task<Msg> {
        let mut tasks = Vec::new();
        for t in tracks {
            if self.covers.contains_key(&t.id) || !self.covers_requested.insert(t.id.clone()) {
                continue;
            }
            let id = t.id.clone();
            tasks.push(Task::perform(fetch_cover(id.clone()), move |h| {
                Msg::Cover(id.clone(), h)
            }));
        }
        Task::batch(tasks)
    }

    fn save_session(&self) {
        let session = Session {
            query: self.query.clone(),
            audio_results: self.audio_results.clone(),
            video_results: self.video_results.clone(),
            queue: self.queue.clone(),
            queue_pos: self.queue_pos,
            position: self.position,
            volume: Some(self.volume),
            crossfade: Some(self.crossfade),
            tab: self.tab,
        };
        let Some(dir) = state_dir() else { return };
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(json) = serde_json::to_vec(&session) {
            let tmp = dir.join("session.json.tmp");
            if std::fs::write(&tmp, json).is_ok() {
                let _ = std::fs::rename(tmp, dir.join("session.json"));
            }
        }
    }

    /// Navigation sidebar: shown inline on wide viewports, as an overlay on narrow ones.
    fn sidebar<'a>(&'a self) -> Element<'a, Msg> {
        let active_color = Color::from_rgb(0.51, 0.67, 1.0);
        let is_mobile = self.window_width < SIDEBAR_BREAKPOINT;

        let nav_button = |label: Element<'a, Msg>, tab: Tab, active: bool| -> Element<'a, Msg> {
            button(label)
                .padding([12, 16])
                .width(Length::Fill)
                .on_press(Msg::ShowTab(tab))
                .style(move |theme: &Theme, _status| {
                    let bg = theme.extended_palette().background.base.color;
                    button::Style {
                        background: if active {
                            Some(active_color.into())
                        } else {
                            Some(Color::from_rgba(bg.r, bg.g, bg.b, 0.3).into())
                        },
                        text_color: if active {
                            Color::from_rgb(0.1, 0.1, 0.1)
                        } else {
                            theme.palette().text
                        },
                        border: iced::Border {
                            radius: 0.0.into(),
                            width: 0.0,
                            color: Color::TRANSPARENT,
                        },
                        shadow: Default::default(),
                        snap: false,
                    }
                })
                .into()
        };

        let audio_label = text(format!("Audio ({})", self.audio_results.len()));
        let video_label = text(format!("Video ({})", self.video_results.len()));
        let queue_label = text(format!("Queue ({})", self.queue.len()));

        let crossfade_label = if self.crossfade < 0.5 {
            String::from("Off")
        } else {
            format!("{}s", self.crossfade as u32)
        };

        let crossfade_section = column![
            text("Crossfade").size(12).color(Color::from_rgb(0.55, 0.62, 0.75)),
            slider(0.0..=12.0, self.crossfade, Msg::Crossfade)
                .step(1.0_f32)
                .width(Length::Fill),
            text(crossfade_label)
                .size(11)
                .color(Color::from_rgb(0.48, 0.55, 0.68)),
        ]
        .spacing(4);

        let header = if is_mobile {
            row![
                text("ytm-iced").size(18).color(active_color).width(Length::Fill),
                button(text("×"))
                    .on_press(Msg::SidebarToggle)
                    .padding([4, 8])
                    .style(|theme: &Theme, _status| {
                        button::Style {
                            background: None,
                            text_color: theme.palette().text,
                            border: iced::Border::default(),
                            shadow: Default::default(),
                            snap: false,
                        }
                    }),
            ]
            .spacing(4)
            .align_y(Alignment::Center)
            .width(Length::Fill)
        } else {
            row![text("ytm-iced").size(18).color(active_color)]
                .spacing(4)
                .width(Length::Fill)
        };

        container(
            column![
                header,
                Space::new().height(Length::Fixed(24.0)),
                nav_button(audio_label.into(), Tab::Audio, self.tab == Tab::Audio),
                nav_button(video_label.into(), Tab::Video, self.tab == Tab::Video),
                nav_button(queue_label.into(), Tab::Queue, self.tab == Tab::Queue),
                Space::new().height(Length::Fill),
                container(crossfade_section).padding(16.0),
                container(
                    text("v0.3.0").size(10).color(Color::from_rgb(0.35, 0.42, 0.55))
                )
                .padding(16.0),
            ]
            .spacing(0)
            .width(Length::Fill),
        )
        .width(Length::Fixed(SIDEBAR_WIDTH))
        .padding(12.0)
        .style(|theme: &Theme| {
            let bg = theme.extended_palette().background.base.color;
            container::Style {
                background: Some(Color::from_rgba(bg.r, bg.g, bg.b, 0.9).into()),
                text_color: Some(theme.palette().text),
                border: iced::Border {
                    radius: 0.0.into(),
                    width: 1.0,
                    color: Color::from_rgb(0.18, 0.24, 0.35),
                },
                shadow: Default::default(),
                snap: false,
            }
        })
        .into()
    }

    // ───────────────────────── view ─────────────────────────

    fn cover<'a>(&'a self, id: &str, size: f32) -> Element<'a, Msg> {
        match self.covers.get(id) {
            Some(handle) => image(handle.clone())
                .width(size)
                .height(size)
                .content_fit(ContentFit::Cover)
                .into(),
            None => container(Space::new())
                .width(size)
                .height(size)
                .style(container::rounded_box)
                .into(),
        }
    }

    fn track_row<'a>(&'a self, t: &'a Track, active: bool, msg: Msg) -> Element<'a, Msg> {
        use iced::widget::button::{self, Status};

        let title_text = if active {
            text(&t.title).size(14).color(Color::from_rgb(0.51, 0.67, 1.0))
        } else {
            text(&t.title).size(14)
        };

        let content = row![
            self.cover(&t.id, 44.0),
            column![
                title_text,
                text(&t.artist).size(12).color(Color::from_rgb(0.55, 0.63, 0.78)),
            ]
            .spacing(1)
            .width(Length::FillPortion(5)),
            text(t.duration.map(fmt_time).unwrap_or_default())
                .size(12)
                .color(Color::from_rgb(0.48, 0.55, 0.68)),
        ]
        .spacing(12)
        .align_y(Alignment::Center);

        button(content)
            .on_press(msg)
            .width(Length::Fill)
            .padding([6, 12])
            .style(move |theme: &Theme, status: Status| {
                let bg = theme.extended_palette().background.base.text;
                if active {
                    button::Style {
                        background: Some(Color::from_rgba(0.51, 0.67, 1.0, 0.10).into()),
                        text_color: Color::from_rgb(0.51, 0.67, 1.0),
                        border: iced::Border {
                            radius: 4.0.into(),
                            width: 1.0,
                            color: Color::from_rgba(0.51, 0.67, 1.0, 0.25),
                        },
                        shadow: Default::default(),
                        snap: false,
                    }
                } else {
                    match status {
                        Status::Hovered => button::Style {
                            background: Some(Color::from_rgba(1.0, 1.0, 1.0, 0.04).into()),
                            text_color: bg,
                            border: iced::Border {
                                radius: 4.0.into(),
                                width: 0.0,
                                color: Color::TRANSPARENT,
                            },
                            shadow: Default::default(),
                            snap: false,
                        },
                        _ => button::Style {
                            background: None,
                            text_color: bg,
                            border: iced::Border {
                                radius: 4.0.into(),
                                width: 0.0,
                                color: Color::TRANSPARENT,
                            },
                            shadow: Default::default(),
                            snap: false,
                        },
                    }
                }
            })
            .into()
    }

    /// The now-playing bar. Full controls normally; a slim "mini player" when toggled.
    fn player_bar<'a>(&'a self) -> Element<'a, Msg> {
        let (now_title, now_artist, now_id) = match self.current_track() {
            Some(t) => (t.title.clone(), t.artist.clone(), Some(t.id.clone())),
            None => ("Nothing playing".to_string(), String::new(), None),
        };

        let play_label = if self.playing { "pause" } else { "play" };

        // Shared panel styling for both variants.
        let panel_style = |theme: &Theme| {
            let bg = theme.extended_palette().background.base.color;
            container::Style {
                background: Some(Color::from_rgba(bg.r, bg.g, bg.b, 0.85).into()),
                text_color: Some(theme.palette().text),
                border: iced::Border {
                    radius: 10.0.into(),
                    width: 1.0,
                    color: Color::from_rgb(0.18, 0.24, 0.35),
                },
                shadow: Default::default(),
                snap: false,
            }
        };

        if self.mini {
            // Compact single row: cover · title/artist · prev · play/pause · next · expand.
            let cover: Element<'_, Msg> = match &now_id {
                Some(id) => self.cover(id, 40.0),
                None => container(Space::new())
                    .width(40)
                    .height(40)
                    .style(container::rounded_box)
                    .into(),
            };

            let inner = row![
                cover,
                column![
                    text(now_title).size(13).color(Color::from_rgb(0.80, 0.85, 0.95)),
                    text(now_artist).size(11).color(Color::from_rgb(0.50, 0.57, 0.70)),
                ]
                .spacing(1)
                .width(Length::Fill),
                button(text("prev")).on_press(Msg::Prev).padding([5, 9]),
                button(text(play_label)).on_press(Msg::Toggle).padding([5, 12]),
                button(text("next")).on_press(Msg::Next).padding([5, 9]),
                button(text("▴"))
                    .on_press(Msg::ToggleMini)
                    .padding([5, 9]),
            ]
            .spacing(8)
            .align_y(Alignment::Center);

            container(inner)
                .padding([8, 12])
                .width(Length::Fill)
                .style(panel_style)
                .into()
        } else {
            // Full player: seek bar + transport + volume, with a collapse button.
            let seek_max = self.duration.max(1.0);
            let seek_value = self.position.clamp(0.0, seek_max);

            let cover: Element<'_, Msg> = match &now_id {
                Some(id) => self.cover(id, 64.0),
                None => container(Space::new())
                    .width(64)
                    .height(64)
                    .style(container::rounded_box)
                    .into(),
            };

            let inner = column![
                row![
                    text(format!(
                        "{} / {}",
                        fmt_time(self.position),
                        fmt_time(self.duration)
                    ))
                    .size(11)
                    .color(Color::from_rgb(0.45, 0.52, 0.65)),
                    slider(0.0..=seek_max, seek_value, Msg::SeekPreview)
                        .on_release(Msg::SeekCommit)
                        .width(Length::Fill),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
                row![
                    cover,
                    column![
                        text(now_title).size(14).color(Color::from_rgb(0.80, 0.85, 0.95)),
                        text(now_artist).size(12).color(Color::from_rgb(0.50, 0.57, 0.70)),
                    ]
                    .spacing(2)
                    .width(Length::FillPortion(3)),
                    row![
                        button(text("prev")).on_press(Msg::Prev).padding([6, 10]),
                        button(text(play_label)).on_press(Msg::Toggle).padding([6, 14]),
                        button(text("stop")).on_press(Msg::Stop).padding([6, 10]),
                        button(text("next")).on_press(Msg::Next).padding([6, 10]),
                        button(text("▾"))
                            .on_press(Msg::ToggleMini)
                            .padding([6, 10]),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                    row![
                        text("vol").size(11).color(Color::from_rgb(0.45, 0.52, 0.65)),
                        slider(0.0..=100.0, self.volume, Msg::Volume).width(100),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center)
                    .width(Length::Fixed(130.0)),
                ]
                .spacing(16)
                .align_y(Alignment::Center),
            ]
            .spacing(8);

            container(inner)
                .padding(14)
                .width(Length::Fill)
                .style(panel_style)
                .into()
        }
    }

    pub(crate) fn view(&self) -> Element<'_, Msg> {
        let is_desktop = self.window_width >= SIDEBAR_BREAKPOINT;

        // ── Search ──────────────────────────────────────────────
        let search_container = container(
            row![
                text_input("Search songs, artists…", &self.query)
                    .on_input(Msg::QueryChanged)
                    .on_submit(Msg::Search)
                    .padding([8, 12]),
                button(text(if self.any_searching() { "…" } else { "Search" }))
                    .on_press(Msg::Search)
                    .padding([8, 16]),
            ]
            .spacing(10)
            .align_y(Alignment::Center),
        )
        .padding(14)
        .style(|theme: &Theme| {
            let bg = theme.extended_palette().background.base.color;
            container::Style {
                background: Some(Color::from_rgba(bg.r, bg.g, bg.b, 0.6).into()),
                text_color: Some(theme.palette().text),
                border: iced::Border {
                    radius: 8.0.into(),
                    width: 1.0,
                    color: Color::from_rgb(0.22, 0.28, 0.42),
                },
                shadow: Default::default(),
                snap: false,
            }
        });

        // ── Top bar: search plus hamburger (narrow) or queue status ──
        let generating = if self.radio_loading {
            text("generating queue...")
                .size(12)
                .color(Color::from_rgb(0.48, 0.55, 0.68))
        } else {
            text("")
                .size(12)
                .color(Color::from_rgb(0.48, 0.55, 0.68))
        };

        let top_bar: Element<'_, Msg> = if is_desktop {
            row![search_container, generating]
                .spacing(10)
                .align_y(Alignment::Center)
                .into()
        } else {
            row![
                button(text("☰"))
                    .on_press(Msg::SidebarToggle)
                    .padding([8, 14])
                    .style(|theme: &Theme, _status| {
                        let bg = theme.extended_palette().background.base.color;
                        button::Style {
                            background: Some(Color::from_rgba(bg.r, bg.g, bg.b, 0.8).into()),
                            text_color: theme.palette().text,
                            border: iced::Border {
                                radius: 6.0.into(),
                                width: 1.0,
                                color: Color::from_rgb(0.18, 0.24, 0.35),
                            },
                            shadow: Default::default(),
                            snap: false,
                        }
                    }),
                search_container.width(Length::Fill),
            ]
            .spacing(10)
            .align_y(Alignment::Center)
            .into()
        };

        // ── Body ────────────────────────────────────────────────
        let current_id = self.current_track().map(|t| t.id.as_str());

        let body: Element<'_, Msg> = match self.tab {
            Tab::Audio => {
                if self.audio_results.is_empty() {
                    container(text("Search for songs. Audio results come from YouTube Music."))
                        .padding(20)
                        .into()
                } else {
                    let list = self.audio_results.iter().enumerate().fold(
                        column![].spacing(2),
                        |col, (i, t)| {
                            col.push(self.track_row(
                                t,
                                current_id == Some(t.id.as_str()),
                                Msg::PlayResult(i),
                            ))
                        },
                    );
                    let col = if self.audio_searching {
                        column![
                            list,
                            text("Loading…")
                                .size(11)
                                .color(Color::from_rgb(0.45, 0.52, 0.65))
                                .width(Length::Fill),
                        ]
                        .spacing(4)
                    } else {
                        column![list].spacing(4)
                    };
                    scrollable(col)
                        .on_scroll(|vp| Msg::Scrolled(vp))
                        .height(Length::Fill)
                        .width(Length::Fill)
                        .into()
                }
            }
            Tab::Video => {
                if self.video_results.is_empty() {
                    container(text("Search for videos. Video results come from YouTube."))
                        .padding(20)
                        .into()
                } else {
                    let list = self.video_results.iter().enumerate().fold(
                        column![].spacing(2),
                        |col, (i, t)| {
                            col.push(self.track_row(
                                t,
                                current_id == Some(t.id.as_str()),
                                Msg::PlayResult(i),
                            ))
                        },
                    );
                    let col = if self.video_searching {
                        column![
                            list,
                            text("Loading…")
                                .size(11)
                                .color(Color::from_rgb(0.45, 0.52, 0.65))
                                .width(Length::Fill),
                        ]
                        .spacing(4)
                    } else {
                        column![list].spacing(4)
                    };
                    scrollable(col)
                        .on_scroll(|vp| Msg::Scrolled(vp))
                        .height(Length::Fill)
                        .width(Length::Fill)
                        .into()
                }
            }
            Tab::Queue => {
                if self.queue.is_empty() {
                    container(text(
                        "The queue is empty. Play a song and similar tracks are added automatically.",
                    ))
                    .padding(20)
                    .style(|theme: &Theme| {
                        let text_color = theme.extended_palette().secondary.base.text;
                        container::Style {
                            background: None,
                            text_color: Some(text_color),
                            border: iced::Border::default(),
                            shadow: Default::default(),
                            snap: false,
                        }
                    })
                    .into()
                } else {
                    let list = self.queue.iter().enumerate().fold(
                        column![].spacing(2),
                        |col, (i, t)| {
                            col.push(self.track_row(
                                t,
                                self.queue_pos == Some(i),
                                Msg::PlayQueue(i),
                            ))
                        },
                    );
                    scrollable(list).height(Length::Fill).width(Length::Fill).into()
                }
            }
        };

        // ── Player ──────────────────────────────────────────────
        let player = self.player_bar();

        // ── Status (muted) ──────────────────────────────────────
        let status_text = text(&self.status)
            .size(11)
            .color(Color::from_rgb(0.35, 0.42, 0.55));

        let sidebar_el = self.sidebar();
        let main_content = column![top_bar, status_text, body, player]
            .spacing(12)
            .padding(16)
            .width(Length::Fill)
            .height(Length::Fill);

        // ── Compose ─────────────────────────────────────────────
        if is_desktop {
            row![
                container(sidebar_el).height(Length::Fill),
                main_content,
            ]
            .spacing(0)
            .height(Length::Fill)
            .into()
        } else {
            if self.sidebar_open {
                stack![
                    main_content,
                    container(sidebar_el)
                        .height(Length::Fill)
                        .width(Length::Fixed(SIDEBAR_WIDTH))
                        .align_x(Alignment::Start)
                ]
                .height(Length::Fill)
                .into()
            } else {
                main_content.into()
            }
        }
    }
}
