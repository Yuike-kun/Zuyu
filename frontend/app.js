/* ytm-iced web frontend: studio hardware direction. */

const TAURI = window.__TAURI__ || null;
const invoke = (cmd, args = {}) =>
  TAURI ? TAURI.core.invoke(cmd, args) : Promise.reject(new Error("Tauri not available"));
const listen = (ev, cb) => (TAURI ? TAURI.event.listen(ev, cb) : Promise.resolve());

const ICONS = {
  home: '<rect x="3" y="3" width="18" height="18" rx="2" ry="2"/><polyline points="3 12 12 21 21 12"/>',
  music: '<path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/>',
  video: '<polygon points="23 7 16 12 23 17 23 7"/><rect x="1" y="5" width="15" height="14" rx="2"/>',
  radio: '<circle cx="12" cy="12" r="2"/><path d="M16.24 7.76a6 6 0 0 1 0 8.49"/><path d="M20.12 4.88a10 10 0 0 1 0 14.24"/>',
  library: '<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M7 12h10"/>',
  playlist: '<path d="M3 3h18v18H3z"/><path d="M7 7h6M7 12h6M7 17h6M12 7h6M12 12h6M12 17h6M17 7h1M17 12h1M17 17h1"/>',
  playlist: '<path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/><path d="M3 8h4M3 12h4M3 16h4"/>',
  settings: '<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.6 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.6a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/>',
  play: '<polygon points="5 3 19 12 5 21 5 3"/>',
  pause: '<rect x="6" y="4" width="4" height="16"/><rect x="14" y="4" width="4" height="16"/>',
  prev: '<polygon points="19 20 9 12 19 4 19 20"/><line x1="5" y1="19" x2="5" y2="5"/>',
  next: '<polygon points="5 4 15 12 5 20 5 4"/><line x1="19" y1="5" x2="19" y2="19"/>',
  stop: '<rect x="7" y="7" width="10" height="10" rx="1"/>',
  volume: '<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/>',
  search: '<circle cx="11" cy="11" r="8"/><line x1="21" y1="21" x2="16.65" y2="16.65"/>',
  activity: '<path d="M22 12h-4l-3 9L9 3l-3 9H2"/>',
  cpu: '<rect x="4" y="4" width="16" height="16" rx="2"/><rect x="9" y="9" width="6" height="6"/><path d="M9 2v2M15 2v2M9 20v2M15 20v2M2 9h2M2 15h2M20 9h2M20 15h2"/>',
  clock: '<circle cx="12" cy="12" r="10"/><polyline points="12 6 12 12 16 14"/>',
  memory: '<rect x="4" y="7" width="16" height="10" rx="2"/><path d="M8 7v10M12 7v10M16 7v10"/>',
  gpu: '<rect x="2" y="6" width="20" height="12" rx="2"/><circle cx="8" cy="12" r="1.6"/><path d="M14 10h6M14 14h6"/>',
  "panel-left": '<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M9 3v18"/>',
  "panel-top": '<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M3 9h18"/>',
  "chevron-left": '<polyline points="15 18 9 12 15 6"/>',
  "chevron-right": '<polyline points="9 18 15 12 9 6"/>',
  x: '<line x1="18" y1="6" x2="6" y2="18"/><line x1="6" y1="6" x2="18" y2="18"/>',
  notes: '<path d="M4 4h11l5 5v11H4z"/><path d="M15 4v5h5"/><path d="M8 12h8M8 16h6"/>',
};
function svg(name) {
  return `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${ICONS[name] || ""}</svg>`;
}

const TABS = [
  { id: "home", label: "Home", icon: "home" },
  { id: "audio", label: "Audio", icon: "music" },
  { id: "video", label: "Video", icon: "video" },
  { id: "library", label: "Library", icon: "library" },
  { id: "playlists", label: "Playlists", icon: "playlist" },
  { id: "settings", label: "Settings", icon: "settings" },
  { id: "changelog", label: "Patch Notes", icon: "notes" },
  { id: "debug", label: "Debug", icon: "activity" },
];

const THEMES = [
  { id: "system", name: "System", desc: "Follow the OS setting" },
  { id: "graphite", name: "Graphite", desc: "Dark surfaces, amber accent" },
  { id: "paper", name: "Paper", desc: "Warm light surfaces" },
  { id: "midnight", name: "Midnight", desc: "Near-black, low light" },
];

const EMPTY = {
  radio: { icon: "radio", title: "Radio and discovery", body: "Play a track and a related queue is built from it automatically." },
  library: { icon: "library", title: "Library", body: "Saved tracks, albums and artists appear here once saving is wired up." },
  playlists: { icon: "playlist", title: "Playlists", body: "Personal playlists will be managed here." },
};

const THEME_KEY = "ytm-theme";
const NAV_KEY = "ytm-nav-v2";
const RIGHT_KEY = "ytm-right-min-v2";
const UI_BUILD = "ui-2026-12-19";
const systemMq = window.matchMedia("(prefers-color-scheme: light)");

const state = {
  tab: "home",
  query: "",
  audio: [],
  video: [],
  queue: [],
  queuePos: null,
  playing: false,
  position: 0,
  duration: 0,
  volume: 70,
  crossfade: 5,
  status: "",
  radioLoading: false,
  loading: false,
  exhausted: { audio: false, video: false },
  page: { audio: 0, video: 0 },
  seeking: false,
  metrics: null,
  theme: "system",
  nav: "left",
  rightMin: false,
  localStatusUntil: 0,
  changelog: null,
  changelogLoading: false,
  searchHistory: [],
  recentlyPlayed: [],
  audioFormat: "mp3",
  audioBitrate: "192k",
};

let $ = {};

/* ───────── helpers ───────── */
const esc = (s) =>
  String(s == null ? "" : s).replace(/[&<>"']/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" }[c]));

const coverUrl = (id) => `https://i.ytimg.com/vi/${encodeURIComponent(id)}/mqdefault.jpg`;

function fmtTime(sec) {
  sec = Math.max(0, Number(sec) || 0);
  const m = Math.floor(sec / 60);
  const s = Math.floor(sec % 60);
  return `${m}:${String(s).padStart(2, "0")}`;
}
const fmtDur = (d) => (d == null ? "" : fmtTime(d));

const currentTrack = () =>
  state.queuePos != null && state.queue[state.queuePos] ? state.queue[state.queuePos] : null;
const activeId = () => (currentTrack() ? currentTrack().id : null);

/* ───────── preferences ───────── */
function resolveTheme(pref) {
  if (pref === "system") return systemMq.matches ? "paper" : "graphite";
  return pref;
}
function applyThemePref(pref) {
  if (!THEMES.some((t) => t.id === pref)) pref = "system";
  state.theme = pref;
  document.documentElement.dataset.theme = resolveTheme(pref);
  try {
    localStorage.setItem(THEME_KEY, pref);
  } catch (_) {
    /* ignore */
  }
}
function initTheme() {
  let pref = "system";
  try {
    pref = localStorage.getItem(THEME_KEY) || "system";
  } catch (_) {
    /* ignore */
  }
  applyThemePref(pref);
  systemMq.addEventListener("change", () => {
    if (state.theme === "system") {
      document.documentElement.dataset.theme = resolveTheme("system");
    }
  });
}

function applyLayout() {
  document.body.dataset.nav = state.nav;
  document.body.dataset.right = state.rightMin ? "min" : "open";
  if ($.layoutIcon) {
    $.layoutIcon.innerHTML = svg(state.nav === "left" ? "panel-top" : "panel-left");
  }
  if ($.layoutBtn) {
    $.layoutBtn.title = state.nav === "left" ? "Move tabs to the top bar" : "Move tabs to the left";
  }
}
function initLayout() {
  try {
    state.nav = localStorage.getItem(NAV_KEY) === "top" ? "top" : "left";
  } catch (_) {
    state.nav = "left";
  }
  try {
    state.rightMin = localStorage.getItem(RIGHT_KEY) === "1";
  } catch (_) {
    state.rightMin = false;
  }
  loadSearchHistory();
  applyLayout();
}
function setNav(pos) {
  state.nav = pos === "top" ? "top" : "left";
  applyLayout();
  try {
    localStorage.setItem(NAV_KEY, state.nav);
  } catch (_) {
    /* ignore */
  }
}
function setRightMin(min) {
  state.rightMin = !!min;
  applyLayout();
  try {
    localStorage.setItem(RIGHT_KEY, state.rightMin ? "1" : "0");
  } catch (_) {
    /* ignore */
  }
}

/* ───────── search history ───────── */
const SEARCH_HISTORY_KEY = "ytm-search-history";
const MAX_SEARCH_HISTORY = 20;

function loadSearchHistory() {
  try {
    const raw = localStorage.getItem(SEARCH_HISTORY_KEY);
    if (raw) {
      state.searchHistory = JSON.parse(raw).slice(0, MAX_SEARCH_HISTORY);
    }
  } catch (_) {
    state.searchHistory = [];
  }
}

function saveSearchHistory() {
  try {
    localStorage.setItem(SEARCH_HISTORY_KEY, JSON.stringify(state.searchHistory));
  } catch (_) {
    /* ignore */
  }
}

function addSearchHistory(q) {
  const qTrimmed = q.trim();
  if (!qTrimmed) return;
  state.searchHistory = state.searchHistory.filter((x) => x !== qTrimmed);
  state.searchHistory.unshift(qTrimmed);
  if (state.searchHistory.length > MAX_SEARCH_HISTORY) {
    state.searchHistory = state.searchHistory.slice(0, MAX_SEARCH_HISTORY);
  }
  saveSearchHistory();
}

function removeSearchHistory(q) {
  state.searchHistory = state.searchHistory.filter((x) => x !== q);
  saveSearchHistory();
}

/* ───────── render: tabs ───────── */
function renderTabs() {
  const btn = (t) =>
    `<button class="tab ${t.id === state.tab ? "active" : ""}" data-tab="${t.id}" type="button" title="${t.label}" aria-label="${t.label}">${svg(t.icon)}<span class="tab-label">${t.label}</span></button>`;
  const utilIds = ["settings", "changelog", "debug"];
  const media = TABS.filter((t) => !utilIds.includes(t.id));
  const util = TABS.filter((t) => utilIds.includes(t.id));
  $.tabs.innerHTML =
    media.map(btn).join("") +
    `<div class="tab-divider" role="separator" aria-hidden="true"></div>` +
    util.map(btn).join("");
}

/* ───────── render: now playing ───────── */
let lastNowId = undefined;
function renderNowPlaying() {
  const t = currentTrack();
  const id = t ? t.id : null;
  if (id === lastNowId) return;
  lastNowId = id;
  if (t) {
    const src = coverUrl(t.id);
    $.npCover.src = src;
    $.npCover.onerror = () => { $.npCover.removeAttribute("src"); };
    $.npTitle.textContent = t.title;
    $.npArtist.textContent = t.artist || "";
    $.railCover.src = src;
    $.railCover.onerror = () => { $.railCover.removeAttribute("src"); };
    const badgeEl = document.getElementById("npBadges");
    if (badgeEl) {
      const kbps = parseInt(state.audioBitrate.replace("k", ""), 10) || 192;
      const fmtMult = { mp3: 0.72, m4a: 0.80, ogg: 0.78, flac: 1.00 }[state.audioFormat] || 1.0;
      const sizeMB = ((kbps * 1000 / 8) * fmtMult * t.duration) / (1024 * 1024);
      badgeEl.innerHTML = `
        <span class="badge badge-format">${state.audioFormat.toUpperCase()}</span>
        <span class="badge badge-bitrate">${state.audioBitrate}</span>
        <span class="badge badge-size">${sizeMB.toFixed(1)} MB</span>
      `;
    }
  } else {
    $.npCover.removeAttribute("src");
    $.npTitle.textContent = "Nothing playing";
    $.npArtist.textContent = "";
    $.railCover.removeAttribute("src");
    const badgeEl = document.getElementById("npBadges");
    if (badgeEl) badgeEl.innerHTML = "";
  }
}

/* ───────── render: queue ───────── */
function renderQueue() {
  $.queueCount.textContent = String(state.queue.length);
  if (!state.queue.length) {
    $.queue.innerHTML = `<div class="queue-empty">Play a track to build a queue from it.</div>`;
    return;
  }
  const aid = activeId();
  $.queue.innerHTML = state.queue
    .map((t, i) => {
      const active = t.id === aid && state.queuePos === i;
      return `<div class="q-item ${active ? "active" : ""}" data-index="${i}" role="button" tabindex="0">
        <img class="cover" src="${coverUrl(t.id)}" loading="lazy" onerror="this.style.visibility='hidden'">
        <div class="q-main">
          <div class="q-title">${esc(t.title)}</div>
          <div class="q-artist">${esc(t.artist)}</div>
        </div>
      </div>`;
    })
    .join("");
}

/* ───────── render: content ───────── */
function renderContent() {
  const prevScroll = $.content.scrollTop;
  const tab = state.tab;
  if (tab === "debug") {
    renderDebug();
    return;
  }
  if (tab === "settings") {
    renderSettings();
    return;
  }
  if (tab === "changelog") {
    renderChangelog();
    return;
  }
  if (tab === "home") {
    renderHome();
    return;
  }
  if (tab === "playlists") {
    renderPlaylists();
    return;
  }
  if (tab === "audio" || tab === "video") {
    const list = tab === "video" ? state.video : state.audio;
    console.log("[ytm] renderContent: tab=", tab, "list.length=", list.length, "state.audio=", state.audio.length, "state.video=", state.video.length);
    if (!list.length) {
      if (!state.query.trim()) {
        $.content.innerHTML = emptyState(
          tab === "video" ? "video" : "music",
          "Find something to play",
          tab === "video"
            ? "Search YouTube for videos. Video opens in its own mpv window."
            : "Search YouTube Music for songs. Audio plays audio-only."
        );
      } else if (state.loading) {
        $.content.innerHTML = loadingRow();
      } else {
        $.content.innerHTML = emptyState("search", "No results", "Try a different search term.");
      }
      return;
    }
    const aid = activeId();
    const rows = list
      .map((t, i) => {
        const active = t.id === aid;
        const sourceBadge = tab === "video" ? "📺" : "🎵";
        return `<div class="track ${active ? "active" : ""}" data-index="${i}" data-source="${tab}" role="button" tabindex="0">
          <img class="cover" src="${coverUrl(t.id)}" loading="lazy" onerror="this.style.visibility='hidden'">
          <div class="track-main">
            <div class="track-title">${esc(t.title)}</div>
            <div class="track-artist">${esc(t.artist)}</div>
          </div>
          <button class="btn-icon add-to-pl" data-index="${i}" data-source="${tab}" title="Add to playlist">${svg("playlist")}</button>
          <span class="playing-dot" aria-hidden="true"></span>
          <div class="track-dur">${fmtDur(t.duration)}</div>
          <span class="source-badge">${sourceBadge}</span>
        </div>`;
      })
      .join("");
    const more = state.loading ? loadingRow() : "";
    $.content.innerHTML = `<div class="list">${rows}</div>${more}`;
    $.content.scrollTop = prevScroll;
    return;
  }

  const e = EMPTY[tab];
  if (e) {
    $.content.innerHTML = emptyState(e.icon, e.title, e.body);
  }
}

/** Toggle the active highlight without rebuilding the list (keeps scroll). */
function updateActive() {
  const aid = activeId();
  document.querySelectorAll(".track").forEach((el) => {
    const idx = Number(el.dataset.index);
    const list = state.tab === "video" ? state.video : state.audio;
    const t = list[idx];
    el.classList.toggle("active", !!t && t.id === aid);
  });
}

function loadingRow() {
  return `<div class="loading-row"><span class="spinner"></span> Loading…</div>`;
}

function emptyState(iconName, title, body) {
  return `<div class="empty-state">
    <span class="big">${svg(iconName)}</span>
    <h2>${esc(title)}</h2>
    <p>${esc(body)}</p>
  </div>`;
}

/* ───────── render: settings ───────── */
function renderSettings() {
  $.content.innerHTML = `
    <div class="settings">
      <section class="settings-section">
        <h2>Appearance</h2>
        <div class="settings-sub">Theme</div>
        <div class="theme-grid">
          ${THEMES.map(
            (t) => `
            <button class="theme-card ${state.theme === t.id ? "selected" : ""}" data-theme-id="${t.id}" type="button">
              <span class="swatch swatch-${t.id}"><span class="sw-dot"></span></span>
              <span class="theme-name">${esc(t.name)}</span>
              <span class="theme-desc">${esc(t.desc)}</span>
            </button>`
          ).join("")}
        </div>
      </section>
      <section class="settings-section">
        <h2>Layout</h2>
        <div class="settings-sub">Tabs</div>
        <div class="seg">
          <button class="seg-btn ${state.nav !== "top" ? "active" : ""}" data-set-nav="left" type="button">Left sidebar</button>
          <button class="seg-btn ${state.nav === "top" ? "active" : ""}" data-set-nav="top" type="button">Top bar</button>
        </div>
        <p class="settings-note">Narrow windows switch to the top bar automatically.</p>
        <div class="settings-sub">Right panel</div>
        <div class="seg">
          <button class="seg-btn ${state.rightMin ? "" : "active"}" data-set-right="open" type="button">Expanded</button>
          <button class="seg-btn ${state.rightMin ? "active" : ""}" data-set-right="min" type="button">Minimized</button>
        </div>
      </section>
      <section class="settings-section">
        <h2>Playback</h2>
        <p class="settings-note">Volume and crossfade live in the right panel next to the queue.</p>
      </section>
      <section class="settings-section">
        <h2>Audio Format</h2>
        <div class="settings-sub">Format</div>
        <div class="seg">
          <button class="seg-btn ${state.audioFormat === 'mp3' ? 'active' : ''}" data-format="mp3" type="button">MP3</button>
          <button class="seg-btn ${state.audioFormat === 'm4a' ? 'active' : ''}" data-format="m4a" type="button">M4A</button>
          <button class="seg-btn ${state.audioFormat === 'ogg' ? 'active' : ''}" data-format="ogg" type="button">OGG</button>
          <button class="seg-btn ${state.audioFormat === 'flac' ? 'active' : ''}" data-format="flac" type="button">FLAC</button>
        </div>
        <div class="format-desc">${formatDesc(state.audioFormat)}</div>
        <div class="settings-sub">Bitrate</div>
        <div class="seg">
          <button class="seg-btn ${state.audioBitrate === '64k' ? 'active' : ''}" data-bitrate="64k" type="button">64k</button>
          <button class="seg-btn ${state.audioBitrate === '128k' ? 'active' : ''}" data-bitrate="128k" type="button">128k</button>
          <button class="seg-btn ${state.audioBitrate === '192k' ? 'active' : ''}" data-bitrate="192k" type="button">192k</button>
          <button class="seg-btn ${state.audioBitrate === '256k' ? 'active' : ''}" data-bitrate="256k" type="button">256k</button>
          <button class="seg-btn ${state.audioBitrate === '320k' ? 'active' : ''}" data-bitrate="320k" type="button">320k</button>
        </div>
        <div class="bitrate-desc">${bitrateDesc(state.audioBitrate)}</div>
        <div class="format-warning">
          ⚠️ Higher bitrates use more data and require a stable internet connection. FLAC is lossless but files are much larger than MP3/M4A/OGG.
        </div>
      </section>
      <section class="settings-section">
        <h2>About</h2>
        <p class="settings-note">Interface build ${UI_BUILD}</p>
      </section>
    </div>`;
}

/* ───────── render: playlists ───────── */

function renderPlaylists() {
  const pls = state.playlists || [];
  if (!pls.length) {
    $.content.innerHTML = `
      <div class="empty-state">
        <span class="big">${svg("playlist")}</span>
        <h2>No playlists yet</h2>
        <p>Create your first playlist from the search results.</p>
      </div>
    `;
    return;
  }
  $.content.innerHTML = `
    <div class="playlists">
      <h2>Playlists</h2>
      <div class="playlist-grid">
        ${pls
          .map(
            (p, i) => `
          <div class="playlist-card" data-playlist="${i}">
            <div class="playlist-cover">${svg("playlist")}</div>
            <div class="playlist-info">
              <div class="playlist-name">${esc(p.name)}</div>
              <div class="playlist-count">${p.tracks.length} track${p.tracks.length !== 1 ? "s" : ""}</div>
            </div>
            <button class="btn-icon delete-pl" data-playlist="${i}" title="Delete playlist">${svg("x")}</button>
          </div>
        `
          )
          .join("")}
      </div>
    </div>
  `;
}

function renderPlaylistDetail(idx) {
  const pl = (state.playlists || [])[idx];
  if (!pl) return;
  $.content.innerHTML = `
    <div class="playlist-detail">
      <div class="pd-header">
        <button class="btn-icon" type="button" onclick="selectTab('playlists')">${svg("chevron-left")}</button>
        <h1>${esc(pl.name)}</h1>
        <div class="playlist-count">${pl.tracks.length} track${pl.tracks.length !== 1 ? "s" : ""}</div>
      </div>
      <div class="pd-list">
        ${pl.tracks
          .map(
            (t, i) => `
          <div class="track ${t.id === activeId() && state.queuePos !== null ? "active" : ""}" data-playlist="${idx}" data-track="${i}" role="button" tabindex="0">
            <img class="cover" src="${coverUrl(t.id)}" loading="lazy" onerror="this.style.visibility='hidden'">
            <div class="track-main">
              <div class="track-title">${esc(t.title)}</div>
              <div class="track-artist">${esc(t.artist)}</div>
            </div>
            <button class="btn-icon remove-from-pl" data-playlist="${idx}" data-track="${i}" title="Remove from playlist">${svg("x")}</button>
            <div class="track-dur">${fmtDur(t.duration)}</div>
          </div>
        `
          )
          .join("")}
      </div>
    </div>
  `;
}

/* ───────── render: patch notes ───────── */

// Set this to a hosted JSON URL to switch Patch Notes to live updates.
// The bundled changelog-data.js remains the offline fallback.
const CHANGELOG_URL = "";

async function loadChangelog() {
  if (CHANGELOG_URL) {
    try {
      const res = await fetch(CHANGELOG_URL, { cache: "no-store" });
      if (res.ok) {
        const data = await res.json();
        return { ...data, source: "live" };
      }
    } catch (_) {
      /* fall back to the bundled data */
    }
  }
  return window.CHANGELOG_DATA || null;
}

const changeLabel = (type) =>
  type === "feature" ? "New" : type === "fix" ? "Fix" : "Change";

const formatDesc = (f) => {
  switch (f) {
    case "mp3": return "Most compatible, smaller files, lossy compression. Works everywhere.";
    case "m4a": return "Better quality than MP3 at the same bitrate. Apple standard (AAC).";
    case "ogg": return "Open-source, good quality, but less device support.";
    case "flac": return "Lossless, no quality loss, but much larger files and higher CPU use.";
    default: return "";
  }
};

const bitrateDesc = (b) => {
  switch (b) {
    case "64k": return "Low quality, smallest files. Good for slow connections.";
    case "128k": return "Standard quality, good balance of size and clarity.";
    case "192k": return "Good quality, suitable for most listeners. Default.";
    case "256k": return "High quality, larger files, clearer detail.";
    case "320k": return "Maximum quality, largest files, most data usage.";
    default: return "";
  }
};

async function renderChangelog() {
  if (!state.changelog) {
    if (state.changelogLoading) {
      $.content.innerHTML = `<div class="changelog">${loadingRow()}</div>`;
      return;
    }
    state.changelogLoading = true;
    $.content.innerHTML = `<div class="changelog">${loadingRow()}</div>`;
    state.changelog = await loadChangelog();
    state.changelogLoading = false;
    if (state.tab !== "changelog") return;
  }

  const data = state.changelog;
  if (!data || !Array.isArray(data.entries) || !data.entries.length) {
    $.content.innerHTML = emptyState("notes", "No patch notes", "There is no changelog bundled with this build.");
    return;
  }

  const entries = data.entries
    .map((e) => {
      const changes = (e.changes || [])
        .map((c) => {
          const type = typeof c === "string" ? "change" : c.type;
          const text = typeof c === "string" ? c : c.text;
          return `<li class="change"><span class="tag ${type === "feature" ? "feature" : ""}">${esc(changeLabel(type))}</span><span>${esc(text)}</span></li>`;
        })
        .join("");
      return `<section class="entry">
        <div class="entry-head">
          <span class="entry-ver">${esc(e.version)}</span>
          <span class="entry-date">${esc(e.date || "")}</span>
        </div>
        ${e.title ? `<div class="entry-title">${esc(e.title)}</div>` : ""}
        <ul class="changes">${changes}</ul>
      </section>`;
    })
    .join("");

  const sourceLabel = data.source === "live" ? "Live changelog" : "Bundled with this build";
  $.content.innerHTML = `<div class="changelog">${entries}<div class="changelog-foot">${esc(sourceLabel)}</div></div>`;
  $.content.scrollTop = 0;
}

/* ───────── render: home ───────── */

function renderHome() {
  const current = currentTrack();
  let nowPlayingHtml = "";
  if (current) {
    nowPlayingHtml = `
      <div class="home-now">
        <div class="home-now-cover">
          <img class="cover" src="${coverUrl(current.id)}" loading="lazy" onerror="this.style.visibility='hidden'">
        </div>
        <div class="home-now-info">
          <div class="micro">Now playing</div>
          <div class="home-now-title">${esc(current.title)}</div>
          <div class="home-now-artist">${esc(current.artist)}</div>
        </div>
        <button class="btn-icon" type="button" onclick="control('toggle')" title="${state.playing ? "Pause" : "Play"}">
          ${svg(state.playing ? "pause" : "play")}
        </button>
      </div>
    `;
  }

  $.content.innerHTML = `
    <div class="home">
      ${nowPlayingHtml}
      <section class="home-hero">
        <h1>Welcome back.</h1>
        <p>Search for songs, artists or videos to start playing.</p>
      </section>
      <section class="home-actions">
        <button class="btn btn-primary" type="button" onclick="selectTab('audio'); document.getElementById('search').focus();">
          ${svg("music")} <span>Search Audio</span>
        </button>
        <button class="btn btn-outline" type="button" onclick="selectTab('video'); document.getElementById('search').focus();">
          ${svg("video")} <span>Search Video</span>
        </button>
      </section>
      ${state.recentlyPlayed && state.recentlyPlayed.length
        ? `
      <section class="home-actions">
        <div class="settings-sub">Last played</div>
        <div class="home-history">
          ${state.recentlyPlayed
            .map(
              (t) => `
            <button class="chip" type="button" onclick="invoke('play_recently_played', { idx: ${i} })">${esc(t.title)}</button>
          `
            )
            .join("")}
        </div>
      </section>
      `
        : ""
      }
      ${state.searchHistory && state.searchHistory.length
        ? `
      <section class="home-actions">
        <div class="settings-sub">Recent searches</div>
        <div class="home-history">
          ${state.searchHistory
            .map(
              (q) => `
            <button class="chip" type="button" onclick="runSearch('${esc(q)}')">${esc(q)}</button>
          `
            )
            .join("")}
          <button class="chip chip-clear" type="button" onclick="clearSearchHistory()">Clear</button>
        </div>
      </section>
      `
        : ""
      }
    </div>
  `;
}

/* ───────── render: debug ───────── */
const clampPct = (v) => Math.max(0, Math.min(100, Number(v) || 0));
const fmtPct = (v) => (v == null ? "n/a" : `${Number(v).toFixed(0)}%`);
const fmtMb = (v) => (v == null ? "n/a" : `${Number(v).toFixed(0)} MB`);
const gauge = (cls, pct) =>
  `<div class="gauge"><div class="gauge-fill ${cls}" style="width:${clampPct(pct)}%"></div></div>`;

function renderDebug() {
  const m = state.metrics;
  if (!m) {
    $.content.innerHTML = `<div class="empty-state"><span class="big">${svg("activity")}</span><h2>Debug</h2><p>Collecting metrics.</p></div>`;
    return;
  }
  const g = m.gpu || {};
  const gpuBody = g.available
    ? `${gauge("alt", g.busy_percent)}
       <div class="debug-row"><span>Busy</span><b>${fmtPct(g.busy_percent)}</b></div>
       <div class="debug-row"><span>VRAM</span><b>${fmtMb(g.mem_used_mb)} / ${fmtMb(g.mem_total_mb)}</b></div>
       <div class="debug-row"><span>Source</span><b>${esc(g.source || "")}</b></div>
       ${g.name ? `<div class="debug-row"><span>Device</span><b>${esc(g.name)}</b></div>` : ""}`
    : `<div class="debug-note">GPU usage unavailable. No reading from nvidia-smi or the DRM sysfs.</div>`;

  $.content.innerHTML = `
    <div class="debug-grid">
      <div class="debug-card">
        <div class="debug-head">${svg("cpu")}<span>CPU</span></div>
        ${gauge("", m.cpu_process)}
        <div class="debug-row"><span>This app</span><b>${fmtPct(m.cpu_process)}</b></div>
        ${gauge("alt", m.cpu_system)}
        <div class="debug-row"><span>System</span><b>${fmtPct(m.cpu_system)}</b></div>
      </div>
      <div class="debug-card">
        <div class="debug-head">${svg("memory")}<span>Memory</span></div>
        ${gauge("", m.ram_total_mb ? (m.ram_used_mb / m.ram_total_mb) * 100 : 0)}
        <div class="debug-row"><span>System</span><b>${fmtMb(m.ram_used_mb)} / ${fmtMb(m.ram_total_mb)}</b></div>
        <div class="debug-row"><span>This app</span><b>${fmtMb(m.ram_process_mb)}</b></div>
      </div>
      <div class="debug-card">
        <div class="debug-head">${svg("gpu")}<span>GPU</span></div>
        ${gpuBody}
      </div>
    </div>
    <div class="debug-foot">Samples every second while this tab is open.</div>`;
}

let debugTimer = null;
function startDebug() {
  stopDebug();
  const tick = async () => {
    try {
      state.metrics = await invoke("system_metrics");
      if (state.tab === "debug") renderDebug();
    } catch (_) {
      /* ignore */
    }
  };
  tick();
  debugTimer = setInterval(tick, 1000);
}
function stopDebug() {
  if (debugTimer) {
    clearInterval(debugTimer);
    debugTimer = null;
  }
}

/* ───────── render: player / progress ───────── */
let lastPlaying = null;
function renderPlayer() {
  if (lastPlaying !== state.playing) {
    lastPlaying = state.playing;
    const icon = svg(state.playing ? "pause" : "play");
    $.playBtn.innerHTML = icon;
    $.railPlay.innerHTML = icon;
  }
}

function renderProgress() {
  const dur = state.duration > 0 ? state.duration : 1;
  if (!state.seeking) {
    $.seek.max = dur;
    $.seek.value = Math.min(state.position, dur);
    $.curTime.textContent = fmtTime(state.position);
  }
  $.durTime.textContent = state.duration > 0 ? fmtTime(state.duration) : "0:00";
}

function setStatus(s) {
  state.status = s || "";
  $.status.textContent = state.status;
}

/// Show a message that the periodic backend state events must not overwrite.
function setLocalStatus(msg, holdMs) {
  state.localStatusUntil = Date.now() + holdMs;
  setStatus(msg);
}

function setLoadingUI(on) {
  if ($.searchBtn) {
    $.searchBtn.disabled = on;
    $.searchBtn.innerHTML = on ? '<span class="spinner"></span>' : "Search";
  }
  document.body.classList.toggle("loading", on);
}

function showIntro() {
  const el = document.getElementById("intro");
  if (!el) return;
  el.classList.add("open");
  const btn = document.getElementById("introClose");
  if (btn) btn.focus();
}

function hideIntro() {
  const el = document.getElementById("intro");
  if (el) el.classList.remove("open");
}

/* ───────── snapshot application ───────── */
let last = { tab: null, audioLen: -1, videoLen: -1, active: null, queueLen: -1, queuePos: null };

function applySnapshot(s, force = false) {
  if (!s) return;
  if (typeof s.query === "string") state.query = s.query;
  state.audio = s.audio_results || [];
  state.video = s.video_results || [];
  state.queue = s.queue || [];
  state.queuePos = s.queue_pos ?? null;
  state.playlists = s.playlists || [];
  state.recentlyPlayed = s.recently_played || [];
  state.audioFormat = s.audio_format || "mp3";
  state.audioBitrate = s.audio_bitrate || "192k";
  state.playing = !!s.playing;
  state.duration = s.duration || 0;
  if (!state.seeking) state.position = s.position || 0;
  state.volume = s.volume ?? state.volume;
  state.crossfade = s.crossfade ?? state.crossfade;
  state.radioLoading = !!s.radio_loading;
  // Do not let the periodic backend snapshot clobber a local message
  // ("Searching...", an error, etc.).
  if (Date.now() >= (state.localStatusUntil || 0)) {
    setStatus(s.status);
  }

  renderNowPlaying();
  renderPlayer();
  renderProgress();
  if (document.activeElement !== $.search) {
    if (!$.search.value) $.search.value = state.query;
  }
  $.xfadeVal.textContent = state.crossfade < 0.5 ? "Off" : `${Math.round(state.crossfade)}s`;
  if (document.activeElement !== $.volume) $.volume.value = state.volume;
  if (document.activeElement !== $.crossfade) $.crossfade.value = state.crossfade;

  const a = activeId();
  const contentChanged =
    force ||
    last.tab !== state.tab ||
    last.audioLen !== state.audio.length ||
    last.videoLen !== state.video.length;
  const queueChanged =
    last.queueLen !== state.queue.length ||
    last.queuePos !== state.queuePos ||
    last.active !== a;

  if (contentChanged) renderContent();
  else updateActive();
  if (queueChanged) renderQueue();
  last = { tab: state.tab, audioLen: state.audio.length, videoLen: state.video.length, active: a, queueLen: state.queue.length, queuePos: state.queuePos };
}

/* ───────── actions ───────── */
function withTimeout(promise, ms, message) {
  return new Promise((resolve, reject) => {
    const t = setTimeout(() => reject(new Error(message)), ms);
    promise.then(
      (v) => { clearTimeout(t); resolve(v); },
      (e) => { clearTimeout(t); reject(e); }
    );
  });
}

let searchSeq = 0;
let searchTimer = null;

function submitSearch() {
  if (searchTimer) {
    clearTimeout(searchTimer);
    searchTimer = null;
  }
  const q = $.search.value.trim();
  if (!q) {
    setLocalStatus("Type something to search.", 4000);
    return;
  }
  addSearchHistory(q);
  state.query = q;
  document.getElementById("searchHistoryDropdown").classList.remove("open");
  // Always show the results view, even if the user was on Settings/Debug.
  if (state.tab !== "audio" && state.tab !== "video") {
    state.tab = "audio";
    renderTabs();
  }
  const source = state.tab;
  console.log("[ytm] submitSearch: tab=", state.tab, "source=", source);
  state.exhausted = { audio: false, video: false };
  state.page = { audio: 0, video: 0 };
  setLocalStatus(`Searching "${q}"…`, 120000);
  doSearch(source, 0);
}

async function doSearch(tab, page) {
  const q = state.query.trim();
  if (!q) return;
  if (page > 0 && (state.loading || state.exhausted[tab])) return;
  const seq = ++searchSeq;
  state.loading = true;
  setLoadingUI(true);
  if (page === 0) {
    state.exhausted[tab] = false;
    state.page[tab] = 0;
  }
  try {
    renderContent();
    const before = tab === "video" ? state.video.length : state.audio.length;
    const snap = await withTimeout(
      invoke("search", { query: q, source: tab, page }),
      45000,
      "search timed out"
    );
    if (seq !== searchSeq) return;
    state.localStatusUntil = 0;
    applySnapshot(snap, true);
    const after = tab === "video" ? state.video.length : state.audio.length;
    state.page[tab] = page;
    if (after - before < 20) state.exhausted[tab] = true;
  } catch (err) {
    if (seq === searchSeq) {
      setLocalStatus(String(err && err.message ? err.message : err), 15000);
    }
  } finally {
    if (seq === searchSeq) {
      state.loading = false;
      setLoadingUI(false);
      renderContent();
      if (page === 0) $.content.scrollTop = 0;
    }
  }
}

function runSearch(q) {
  q = q.trim();
  if (!q) return;
  $.search.value = q;
  state.query = q;
  selectTab("audio");
  doSearch("audio", 0);
}

function clearSearchHistory() {
  state.searchHistory = [];
  saveSearchHistory();
  renderHome();
}

/* ───────── search history dropdown ───────── */
function renderSearchHistoryDropdown() {
  const el = document.getElementById("searchHistoryDropdown");
  if (!el) return;
  const q = $.search.value.trim();
  const filtered = state.searchHistory.filter((h) =>
    q ? h.toLowerCase().includes(q.toLowerCase()) : true
  );
  if (!filtered.length) {
    el.classList.remove("open");
    return;
  }
  el.innerHTML = filtered
    .map(
      (h) => `
      <div class="sh-h-item" data-h="${esc(h)}" role="button" tabindex="0">
        <span class="sh-h-icon">${svg("clock")}</span>
        <span>${esc(h)}</span>
      </div>
    `
    )
    .join("");
  el.classList.add("open");
}

function selectHistoryItem(h) {
  $.search.value = h;
  state.query = h;
  document.getElementById("searchHistoryDropdown").classList.remove("open");
  runSearch(h);
}

/* ───────── add-to-playlist modal ───────── */
let addToPlCtx = null; // { index, source }

function openAddToPlModal(index, source) {
  addToPlCtx = { index, source };
  const el = document.getElementById("addToPlModal");
  const list = document.getElementById("plModalList");
  const input = document.getElementById("plModalNewName");
  input.value = "";
  const pls = state.playlists || [];
  list.innerHTML = pls
    .map(
      (p, i) => `
      <div class="pl-modal-item" data-playlist="${i}">
        <span class="pl-modal-name">${esc(p.name)}</span>
        <span class="pl-modal-count">${p.tracks.length}</span>
      </div>
    `
    )
    .join("");
  list.innerHTML += `
    <div class="pl-modal-item pl-modal-create" style="border-top:1px solid var(--line);padding-top:8px;margin-top:8px;">
      ${svg("playlist")} <span style="margin-left:6px;">Create new playlist</span>
    </div>
  `;
  el.classList.add("open");
  document.getElementById("plModalNewName").focus();
}

function closeAddToPlModal() {
  const el = document.getElementById("addToPlModal");
  if (el) el.classList.remove("open");
  addToPlCtx = null;
}

async function addSelectedToPlaylist(playlistIdx) {
  if (!addToPlCtx) return;
  const { index, source } = addToPlCtx;
  await invoke("add_to_playlist", { playlist_idx: playlistIdx, source, track_index: index });
  closeAddToPlModal();
  const snap = await invoke("init_state");
  applySnapshot(snap);
}

function selectTab(id) {
  if (state.tab === id) return;
  state.tab = id;
  document.title = "ytm-iced [" + id + "]";
  if (id === "debug") startDebug();
  else stopDebug();
  renderTabs();
  renderContent();
  $.content.scrollTop = 0;
  if ((id === "audio" || id === "video") && state.query.trim() && !state.loading) {
    const list = id === "audio" ? state.audio : state.video;
    if (!list.length && !state.exhausted[id]) doSearch(id, 0);
  }
}

function playResult(index) {
  invoke("play_result", { source: state.tab, index })
    .then((snap) => applySnapshot(snap, true))
    .catch((e) => setStatus(String(e)));
}
function playQueue(index) {
  invoke("play_queue", { index })
    .then((snap) => applySnapshot(snap, true))
    .catch((e) => setStatus(String(e)));
}
function control(cmd) {
  invoke(cmd)
    .then((snap) => applySnapshot(snap))
    .catch((e) => setStatus(String(e)));
}

/* ───────── wire up ───────── */
function initDom() {
  initTheme();
  initLayout();

  $ = {
    tabs: document.getElementById("tabs"),
    content: document.getElementById("content"),
    status: document.getElementById("status"),
    queue: document.getElementById("queue"),
    queueCount: document.getElementById("queueCount"),
    npCover: document.getElementById("npCover"),
    npTitle: document.getElementById("npTitle"),
    npArtist: document.getElementById("npArtist"),
    railCover: document.getElementById("railCover"),
    railPlay: document.getElementById("railPlay"),
    playBtn: document.getElementById("playBtn"),
    prevBtn: document.getElementById("prevBtn"),
    nextBtn: document.getElementById("nextBtn"),
    stopBtn: document.getElementById("stopBtn"),
    seek: document.getElementById("seek"),
    curTime: document.getElementById("curTime"),
    durTime: document.getElementById("durTime"),
    volume: document.getElementById("volume"),
    crossfade: document.getElementById("crossfade"),
    xfadeVal: document.getElementById("xfadeVal"),
    search: document.getElementById("search"),
    searchBtn: document.getElementById("searchBtn"),
    layoutBtn: document.getElementById("layoutBtn"),
    layoutIcon: document.getElementById("layoutIcon"),
    minRight: document.getElementById("minRight"),
    railExpand: document.getElementById("railExpand"),
    rightBtn: document.getElementById("rightBtn"),
    rightBtnMobile: document.getElementById("rightBtnMobile"),
  };

  $.prevBtn.innerHTML = svg("prev");
  $.nextBtn.innerHTML = svg("next");
  $.stopBtn.innerHTML = svg("stop");
  $.playBtn.innerHTML = svg("play");
  $.railPlay.innerHTML = svg("play");
  $.minRight.innerHTML = svg("chevron-right");
  $.railExpand.innerHTML = svg("chevron-left");
  $.rightBtn.innerHTML = svg("chevron-left");
  $.rightBtnMobile.innerHTML = svg("x");
  document.querySelector(".search-ico").innerHTML = svg("search");
  document.getElementById("volIco").innerHTML = svg("volume");
  applyLayout();

  renderTabs();

  // Tabs are handled at the document level so a re-render of the tab list
  // can never detach the handler or leave a tab dead.
  document.addEventListener("click", (e) => {
    const btn = e.target.closest ? e.target.closest(".tab[data-tab]") : null;
    if (btn) selectTab(btn.dataset.tab);
  });

  $.search.addEventListener("keydown", (e) => {
    if (e.key === "Enter") {
      e.preventDefault();
      submitSearch();
    }
  });
  $.searchBtn.addEventListener("click", submitSearch);

  // Live search fallback: type and it searches after a short pause.
  $.search.addEventListener("input", () => {
    if (searchTimer) clearTimeout(searchTimer);
    const v = $.search.value.trim();
    if (v.length < 2) return;
    searchTimer = setTimeout(() => {
      searchTimer = null;
      if ($.search.value.trim() === v) submitSearch();
    }, 800);
    renderSearchHistoryDropdown();
  });

  // Show history dropdown on focus / typing
  $.search.addEventListener("focus", () => {
    renderSearchHistoryDropdown();
  });

  // Hide dropdown when clicking outside
  document.addEventListener("click", (e) => {
    const dd = document.getElementById("searchHistoryDropdown");
    if (!dd) return;
    if (!$.search.contains(e.target) && !dd.contains(e.target)) {
      dd.classList.remove("open");
    }
  });

  // Click on a history item → run that search
  document.addEventListener("click", (e) => {
    const item = e.target.closest(".sh-h-item");
    if (!item) return;
    e.stopPropagation();
    selectHistoryItem(item.dataset.h);
  });

  // content: theme cards, layout segments, track rows, playlists
  $.content.addEventListener("click", (e) => {
    const themeCard = e.target.closest(".theme-card");
    if (themeCard) {
      applyThemePref(themeCard.dataset.themeId);
      renderSettings();
      return;
    }
    const navBtn = e.target.closest("[data-set-nav]");
    if (navBtn) {
      setNav(navBtn.dataset.setNav);
      renderSettings();
      return;
    }
    const rightBtn = e.target.closest("[data-set-right]");
    if (rightBtn) {
      setRightMin(rightBtn.dataset.setRight === "min");
      renderSettings();
      return;
    }

    const fmtBtn = e.target.closest("[data-format]");
    if (fmtBtn) {
      invoke("set_audio_format", { value: fmtBtn.dataset.format }).then((snap) => {
        applySnapshot(snap);
        renderSettings();
      });
      return;
    }

    const bitBtn = e.target.closest("[data-bitrate]");
    if (bitBtn) {
      invoke("set_audio_bitrate", { value: bitBtn.dataset.bitrate }).then((snap) => {
        applySnapshot(snap);
        renderSettings();
      });
      return;
    }

    // Add-to-playlist button on track rows
    const addBtn = e.target.closest(".add-to-pl");
    if (addBtn) {
      e.stopPropagation();
      openAddToPlModal(Number(addBtn.dataset.index), addBtn.dataset.source);
      return;
    }

    // Playlist card click → open playlist detail
    const plCard = e.target.closest(".playlist-card");
    if (plCard) {
      selectTab("playlists");
      renderPlaylistDetail(Number(plCard.dataset.playlist));
      return;
    }

    // Delete playlist button
    const delBtn = e.target.closest(".delete-pl");
    if (delBtn) {
      e.stopPropagation();
      invoke("delete_playlist", { playlist_idx: Number(delBtn.dataset.playlist) }).then((snap) => {
        applySnapshot(snap);
        renderPlaylists();
      });
      return;
    }

    // Remove from playlist button
    const rmBtn = e.target.closest(".remove-from-pl");
    if (rmBtn) {
      e.stopPropagation();
      invoke("remove_from_playlist", {
        playlist_idx: Number(rmBtn.dataset.playlist),
        track_index: Number(rmBtn.dataset.track),
      }).then((snap) => {
        applySnapshot(snap);
        renderPlaylistDetail(Number(rmBtn.dataset.playlist));
      });
      return;
    }

    const row = e.target.closest(".track");
    if (row) {
      // Playlist detail track → play from playlist
      if (row.dataset.playlist !== undefined) {
        invoke("play_playlist", {
          playlist_idx: Number(row.dataset.playlist),
          track_index: Number(row.dataset.track),
        }).then((snap) => applySnapshot(snap));
        return;
      }
      playResult(Number(row.dataset.index));
    }
  });
  $.content.addEventListener("keydown", (e) => {
    if (e.key !== "Enter" && e.key !== " ") return;
    const row = e.target.closest(".track");
    if (row) {
      e.preventDefault();
      playResult(Number(row.dataset.index));
    }
  });

  $.content.addEventListener("scroll", () => {
    if (state.tab !== "audio" && state.tab !== "video") return;
    if (state.loading || state.exhausted[state.tab]) return;
    const c = $.content;
    if (c.scrollTop + c.clientHeight >= c.scrollHeight - 320) {
      doSearch(state.tab, state.page[state.tab] + 1);
    }
  });

  $.queue.addEventListener("click", (e) => {
    const item = e.target.closest(".q-item");
    if (item) playQueue(Number(item.dataset.index));
  });
  $.queue.addEventListener("keydown", (e) => {
    if (e.key !== "Enter" && e.key !== " ") return;
    const item = e.target.closest(".q-item");
    if (item) {
      e.preventDefault();
      playQueue(Number(item.dataset.index));
    }
  });

  $.playBtn.addEventListener("click", () => control("toggle"));
  $.railPlay.addEventListener("click", () => control("toggle"));
  $.prevBtn.addEventListener("click", () => control("prev"));
  $.nextBtn.addEventListener("click", () => control("next"));
  $.stopBtn.addEventListener("click", () => control("stop"));

  $.seek.addEventListener("pointerdown", () => (state.seeking = true));
  $.seek.addEventListener("input", () => {
    $.curTime.textContent = fmtTime($.seek.value);
  });
  $.seek.addEventListener("change", () => {
    const v = Number($.seek.value);
    state.position = v;
    state.seeking = false;
    invoke("seek", { seconds: v })
      .then((snap) => applySnapshot(snap))
      .catch((e) => setStatus(String(e)));
  });

  let volPending = null;
  let volTimer = null;
  $.volume.addEventListener("input", () => {
    volPending = Number($.volume.value);
    if (volTimer) return;
    volTimer = setTimeout(() => {
      volTimer = null;
      if (volPending != null) invoke("set_volume", { value: volPending }).catch(() => {});
    }, 60);
  });

  $.crossfade.addEventListener("input", () => {
    const v = Number($.crossfade.value);
    $.xfadeVal.textContent = v < 0.5 ? "Off" : `${v}s`;
    invoke("set_crossfade", { value: v }).catch(() => {});
  });

  // layout + right panel controls
  $.layoutBtn.addEventListener("click", () => setNav(state.nav === "left" ? "top" : "left"));
  $.minRight.addEventListener("click", () => setRightMin(true));
  $.railExpand.addEventListener("click", () => setRightMin(false));
  $.rightBtn.addEventListener("click", () => document.body.classList.toggle("right-open"));
  $.rightBtnMobile.addEventListener("click", () => document.body.classList.remove("right-open"));
  $.content.addEventListener("pointerdown", () => document.body.classList.remove("right-open"));

  window.addEventListener("keydown", (e) => {
    if (e.ctrlKey && e.shiftKey && (e.key === "D" || e.key === "d")) {
      e.preventDefault();
      selectTab("debug");
    }
  });

  // Intro disclaimer
  const introEl = document.getElementById("intro");
  const introClose = document.getElementById("introClose");
  if (introClose) introClose.addEventListener("click", hideIntro);
  if (introEl) {
    introEl.addEventListener("click", (e) => {
      if (e.target === introEl) hideIntro();
    });
  }
  window.addEventListener("keydown", (e) => {
    if (e.key === "Escape") hideIntro();
  });

  listen("state", (e) => applySnapshot(e.payload));
  listen("progress", (e) => {
    const p = e.payload || {};
    if (!state.seeking) state.position = p.position || 0;
    if (typeof p.duration === "number" && p.duration > 0) state.duration = p.duration;
    if (state.playing !== !!p.playing) {
      state.playing = !!p.playing;
      renderPlayer();
    }
    renderProgress();
  });

  // Add-to-playlist modal wiring
  const plModal = document.getElementById("addToPlModal");
  const plModalCancel = document.getElementById("plModalCancel");
  const plModalAdd = document.getElementById("plModalAdd");
  const plModalNewName = document.getElementById("plModalNewName");
  const plModalList = document.getElementById("plModalList");
  if (plModal && plModalCancel && plModalAdd && plModalNewName && plModalList) {
    plModalCancel.addEventListener("click", closeAddToPlModal);
    plModalAdd.addEventListener("click", () => {
      const name = plModalNewName.value.trim();
      if (!name) return;
      invoke("create_playlist", { name }).then((snap) => {
        applySnapshot(snap);
        closeAddToPlModal();
        if (addToPlCtx) {
          const newIdx = (state.playlists || []).length - 1;
          addSelectedToPlaylist(newIdx);
        }
      });
    });
    plModalNewName.addEventListener("keydown", (e) => {
      if (e.key === "Enter") plModalAdd.click();
    });
    plModalList.addEventListener("click", (e) => {
      const item = e.target.closest(".pl-modal-item");
      if (!item) return;
      if (item.classList.contains("pl-modal-create")) {
        plModalNewName.focus();
        return;
      }
      addSelectedToPlaylist(Number(item.dataset.playlist));
    });
    plModal.addEventListener("click", (e) => {
      if (e.target === plModal) closeAddToPlModal();
    });
  }
}

async function boot() {
  initDom();
  showIntro();
  console.log(`ytm-iced ${UI_BUILD}`);
  if (!TAURI) {
    setStatus("Run this inside the Tauri app (no __TAURI__ bridge found).");
    renderContent();
    return;
  }
  try {
    const snap = await invoke("init_state");
    if (snap && snap.query) $.search.value = snap.query;
    applySnapshot(snap, true);
  } catch (e) {
    setStatus(String(e));
    renderContent();
  }
}

window.addEventListener("DOMContentLoaded", boot);
