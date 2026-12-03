/* ytm-iced web frontend */

const TAURI = window.__TAURI__ || null;
const invoke = (cmd, args = {}) =>
  TAURI ? TAURI.core.invoke(cmd, args) : Promise.reject(new Error("Tauri not available"));
const listen = (ev, cb) => (TAURI ? TAURI.event.listen(ev, cb) : Promise.resolve());

/* ───────── icons (Lucide-style paths) ───────── */
const ICONS = {
  music: '<path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/>',
  video: '<polygon points="23 7 16 12 23 17 23 7"/><rect x="1" y="5" width="15" height="14" rx="2"/>',
  radio: '<circle cx="12" cy="12" r="2"/><path d="M16.24 7.76a6 6 0 0 1 0 8.49"/><path d="M20.12 4.88a10 10 0 0 1 0 14.24"/>',
  library: '<rect x="3" y="3" width="18" height="18" rx="2"/><path d="M7 12h10"/>',
  playlist: '<path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/><path d="M3 8h4M3 12h4M3 16h4"/>',
  settings: '<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09A1.65 1.65 0 0 0 9 19.4a1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06A1.65 1.65 0 0 0 4.6 15a1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09A1.65 1.65 0 0 0 4.6 9a1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06A1.65 1.65 0 0 0 9 4.6a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06A1.65 1.65 0 0 0 19.4 9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/>',
  play: '<polygon points="5 3 19 12 5 21 5 3"/>',
  pause: '<rect x="6" y="4" width="4" height="16"/><rect x="14" y="4" width="4" height="16"/>',
  prev: '<polygon points="19 20 9 12 19 4 19 20"/><line x1="5" y1="19" x2="5" y2="5"/>',
  next: '<polygon points="5 4 15 12 5 20 5 4"/><line x1="19" y1="5" x2="19" y2="19"/>',
  stop: '<circle cx="12" cy="12" r="10"/><rect x="9" y="9" width="6" height="6"/>',
  menu: '<line x1="3" y1="12" x2="21" y2="12"/><line x1="3" y1="6" x2="21" y2="6"/><line x1="3" y1="18" x2="21" y2="18"/>',
  volume: '<polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/>',
  search: '<circle cx="11" cy="11" r="8"/><line x1="21" y1="21" x2="16.65" y2="16.65"/>',
  activity: '<path d="M22 12h-4l-3 9L9 3l-3 9H2"/>',
  cpu: '<rect x="4" y="4" width="16" height="16" rx="2"/><rect x="9" y="9" width="6" height="6"/><path d="M9 2v2M15 2v2M9 20v2M15 20v2M2 9h2M2 15h2M20 9h2M20 15h2"/>',
  memory: '<rect x="4" y="7" width="16" height="10" rx="2"/><path d="M8 7v10M12 7v10M16 7v10"/>',
  gpu: '<rect x="2" y="6" width="20" height="12" rx="2"/><circle cx="8" cy="12" r="1.6"/><path d="M14 10h6M14 14h6"/>',
};
function svg(name) {
  return `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${ICONS[name] || ""}</svg>`;
}

const TABS = [
  { id: "audio", label: "Audio", icon: "music" },
  { id: "video", label: "Video", icon: "video" },
  { id: "radio", label: "Radio", icon: "radio" },
  { id: "library", label: "Library", icon: "library" },
  { id: "playlists", label: "Playlists", icon: "playlist" },
  { id: "settings", label: "Settings", icon: "settings" },
  { id: "debug", label: "Debug", icon: "activity" },
];

const THEMES = [
  { id: "dark", name: "Dark", desc: "Midnight blue (default)" },
  { id: "light", name: "Light", desc: "Clean and bright" },
  { id: "midnight", name: "Midnight", desc: "Pure black / AMOLED" },
  { id: "nord", name: "Nord", desc: "Arctic cool tones" },
];
const THEME_KEY = "ytm-theme";

const EMPTY = {
  radio: { title: "Radio & Discover", body: "Generate endless mixes from any song, artist, or genre. Play a track and a related queue is built automatically." },
  library: { title: "Your Library", body: "Saved tracks, albums, and artists will appear here." },
  playlists: { title: "Playlists", body: "Create and manage your personal playlists." },
  settings: { title: "Settings", body: "Appearance, playback, network, and privacy options." },
};

const state = {
  tab: "audio",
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
  theme: "dark",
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
function fmtDur(d) {
  return d == null ? "" : fmtTime(d);
}

const currentTrack = () =>
  state.queuePos != null && state.queue[state.queuePos] ? state.queue[state.queuePos] : null;
const activeId = () => (currentTrack() ? currentTrack().id : null);

/* ───────── render: tabs ───────── */
function renderTabs() {
  $.tabs.innerHTML = TABS.map(
    (t) =>
      `<button class="tab ${t.id === state.tab ? "active" : ""}" data-tab="${t.id}">${svg(t.icon)}<span>${t.label}</span></button>`
  ).join("");
}

/* ───────── render: now playing ───────── */
let lastNowId = undefined;
function renderNowPlaying() {
  const t = currentTrack();
  const id = t ? t.id : null;
  if (id === lastNowId) return;
  lastNowId = id;
  if (t) {
    $.npCover.src = coverUrl(t.id);
    $.npCover.onerror = () => { $.npCover.style.opacity = "0"; };
    $.npCover.style.opacity = "1";
    $.npTitle.textContent = t.title;
    $.npArtist.textContent = t.artist || "";
    $.pCover.src = coverUrl(t.id);
    $.pTitle.textContent = t.title;
    $.pArtist.textContent = t.artist || "";
  } else {
    $.npCover.removeAttribute("src");
    $.npTitle.textContent = "Nothing playing";
    $.npArtist.textContent = "";
    $.pCover.removeAttribute("src");
    $.pTitle.textContent = "Nothing playing";
    $.pArtist.textContent = "";
  }
}

/* ───────── render: queue ───────── */
function renderQueue() {
  $.queueCount.textContent = String(state.queue.length);
  if (!state.queue.length) {
    $.queue.innerHTML = `<div class="queue-empty">Play a song and similar tracks are added automatically.</div>`;
    return;
  }
  const aid = activeId();
  $.queue.innerHTML = state.queue
    .map((t, i) => {
      const active = t.id === aid && state.queuePos === i;
      return `<div class="q-item ${active ? "active" : ""}" data-index="${i}">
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
  if (tab === "audio" || tab === "video") {
    const list = tab === "video" ? state.video : state.audio;
    if (!list.length) {
      if (!state.query.trim()) {
        $.content.innerHTML = emptyState(
          tab === "video" ? "video" : "music",
          "Find something to play",
          tab === "video"
            ? "Search YouTube for videos. Video plays in its own mpv window."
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
        return `<div class="track ${active ? "active" : ""}" data-index="${i}">
          <img class="cover" src="${coverUrl(t.id)}" loading="lazy" onerror="this.style.visibility='hidden'">
          <div class="track-main">
            <div class="track-title">${esc(t.title)}</div>
            <div class="track-artist">${esc(t.artist)}</div>
          </div>
          <div class="eq"><span></span><span></span><span></span></div>
          <div class="track-dur">${fmtDur(t.duration)}</div>
        </div>`;
      })
      .join("");
    const more = state.loading ? loadingRow() : "";
    $.content.innerHTML = `<div class="list">${rows}</div>${more}`;
    $.content.scrollTop = prevScroll;
    return;
  }

  const e = EMPTY[tab] || { title: tab, body: "" };
  $.content.innerHTML = emptyState(tab === "radio" ? "radio" : tab, e.title, e.body);
}

/** Toggle the "active" class in place without rebuilding the list (keeps scroll). */
function updateActive() {
  const aid = activeId();
  document.querySelectorAll(".track").forEach((el) => {
    const idx = Number(el.dataset.index);
    const list = state.tab === "video" ? state.video : state.audio;
    const t = list[idx];
    el.classList.toggle("active", !!t && t.id === aid);
  });
}

/* ───────── render: settings ───────── */
function initTheme() {
  let saved = "dark";
  try {
    saved = localStorage.getItem(THEME_KEY) || "dark";
  } catch (_) {
    /* localStorage unavailable */
  }
  if (!THEMES.some((t) => t.id === saved)) saved = "dark";
  state.theme = saved;
  document.documentElement.dataset.theme = saved;
}

function applyTheme(id) {
  if (!THEMES.some((t) => t.id === id)) return;
  state.theme = id;
  document.documentElement.dataset.theme = id;
  try {
    localStorage.setItem(THEME_KEY, id);
  } catch (_) {
    /* ignore */
  }
}

function renderSettings() {
  $.content.innerHTML = `
    <div class="settings">
      <section class="settings-section">
        <h2>Appearance</h2>
        <div class="settings-sub">Theme</div>
        <div class="theme-grid">
          ${THEMES.map(
            (t) => `
            <button class="theme-card ${state.theme === t.id ? "selected" : ""}" data-theme-id="${t.id}">
              <div class="swatch swatch-${t.id}"><span class="sw-dot"></span></div>
              <div class="theme-name">${esc(t.name)}</div>
              <div class="theme-desc">${esc(t.desc)}</div>
            </button>`
          ).join("")}
        </div>
      </section>
      <section class="settings-section">
        <h2>Playback</h2>
        <div class="settings-sub">Controls</div>
        <p class="settings-note">Crossfade is in the sidebar; seek and volume are in the player bar.</p>
      </section>
    </div>`;
}

/* ───────── render: debug ───────── */
const clampPct = (v) => Math.max(0, Math.min(100, Number(v) || 0));
const fmtPct = (v) => (v == null ? "—" : `${Number(v).toFixed(0)}%`);
const fmtMb = (v) => (v == null ? "—" : `${Number(v).toFixed(0)} MB`);
const gauge = (cls, pct) =>
  `<div class="gauge"><div class="gauge-fill ${cls}" style="width:${clampPct(pct)}%"></div></div>`;

function renderDebug() {
  const m = state.metrics;
  if (!m) {
    $.content.innerHTML = `<div class="empty-state"><div class="big">${svg("activity")}</div><h2>Debug</h2><p>Collecting metrics…</p></div>`;
    return;
  }
  const g = m.gpu || {};
  const gpuBody = g.available
    ? `${gauge("alt", g.busy_percent)}
       <div class="debug-row"><span>Busy</span><b>${fmtPct(g.busy_percent)}</b></div>
       <div class="debug-row"><span>VRAM</span><b>${fmtMb(g.mem_used_mb)} / ${fmtMb(g.mem_total_mb)}</b></div>
       <div class="debug-row"><span>Source</span><b>${esc(g.source || "")}</b></div>
       ${g.name ? `<div class="debug-row"><span>Device</span><b>${esc(g.name)}</b></div>` : ""}`
    : `<div class="debug-note">GPU usage unavailable.<br><span class="muted">${esc(g.source || "no sysfs / nvidia-smi")}</span></div>`;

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
    <div class="debug-foot">live · updates every second</div>`;
}

let debugTimer = null;
function startDebug() {
  stopDebug();
  const tick = async () => {
    try {
      const m = await invoke("system_metrics");
      state.metrics = m;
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

function loadingRow() {
  return `<div class="loading-row"><span class="spinner"></span> Loading…</div>`;
}

function emptyState(iconName, title, body) {
  return `<div class="empty-state">
    <div class="big">${svg(iconName)}</div>
    <h2>${esc(title)}</h2>
    <p>${esc(body)}</p>
  </div>`;
}

/* ───────── render: player / progress ───────── */
let lastPlaying = null;
function renderPlayer() {
  if (lastPlaying !== state.playing) {
    lastPlaying = state.playing;
    $.playBtn.innerHTML = svg(state.playing ? "pause" : "play");
  }
  document.body.classList.toggle("paused", !state.playing);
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

/* ───────── snapshot application ───────── */
let last = { tab: null, audioLen: -1, videoLen: -1, active: null, queueLen: -1, queuePos: null };

function applySnapshot(s, force = false) {
  if (!s) return;
  if (typeof s.query === "string") state.query = s.query;
  state.audio = s.audio_results || [];
  state.video = s.video_results || [];
  state.queue = s.queue || [];
  state.queuePos = s.queue_pos ?? null;
  state.playing = !!s.playing;
  state.duration = s.duration || 0;
  if (!state.seeking) state.position = s.position || 0;
  state.volume = s.volume ?? state.volume;
  state.crossfade = s.crossfade ?? state.crossfade;
  state.radioLoading = !!s.radio_loading;
  setStatus(s.status);

  renderNowPlaying();
  renderPlayer();
  renderProgress();
  if (document.activeElement !== $.search) {
    // keep the input in sync unless the user is typing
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
async function doSearch(tab, page) {
  if (!state.query.trim() || state.loading) return;
  if (page > 0 && state.exhausted[tab]) return;
  state.loading = true;
  if (page === 0) {
    state.exhausted[tab] = false;
    state.page[tab] = 0;
  }
  renderContent();
  try {
    const before = tab === "video" ? state.video.length : state.audio.length;
    const snap = await invoke("search", { query: state.query.trim(), source: tab, page });
    applySnapshot(snap, true);
    const after = tab === "video" ? state.video.length : state.audio.length;
    state.page[tab] = page;
    if (after - before < 20) state.exhausted[tab] = true;
  } catch (err) {
    setStatus(String(err));
  } finally {
    state.loading = false;
    renderContent();
    if (page === 0) $.content.scrollTop = 0;
  }
}

function selectTab(id) {
  if (state.tab === id) return;
  state.tab = id;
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
  const tab = state.tab;
  invoke("play_result", { source: tab, index })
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
  $ = {
    tabs: document.getElementById("tabs"),
    content: document.getElementById("content"),
    status: document.getElementById("status"),
    queue: document.getElementById("queue"),
    queueCount: document.getElementById("queueCount"),
    npCover: document.getElementById("npCover"),
    npTitle: document.getElementById("npTitle"),
    npArtist: document.getElementById("npArtist"),
    pCover: document.getElementById("pCover"),
    pTitle: document.getElementById("pTitle"),
    pArtist: document.getElementById("pArtist"),
    playBtn: document.getElementById("playBtn"),
    prevBtn: document.getElementById("prevBtn"),
    nextBtn: document.getElementById("nextBtn"),
    stopBtn: document.getElementById("stopBtn"),
    menuBtn: document.getElementById("menuBtn"),
    seek: document.getElementById("seek"),
    curTime: document.getElementById("curTime"),
    durTime: document.getElementById("durTime"),
    volume: document.getElementById("volume"),
    crossfade: document.getElementById("crossfade"),
    xfadeVal: document.getElementById("xfadeVal"),
    search: document.getElementById("search"),
  };

  $.prevBtn.innerHTML = svg("prev");
  $.nextBtn.innerHTML = svg("next");
  $.stopBtn.innerHTML = svg("stop");
  $.menuBtn.innerHTML = svg("menu");
  $.playBtn.innerHTML = svg("play");
  document.querySelector(".search-ico").innerHTML = svg("search");
  document.getElementById("volIco").innerHTML = svg("volume");

  renderTabs();

  // tabs
  $.tabs.addEventListener("click", (e) => {
    const btn = e.target.closest(".tab");
    if (btn) selectTab(btn.dataset.tab);
  });

  // search
  $.search.addEventListener("keydown", (e) => {
    if (e.key !== "Enter") return;
    state.query = $.search.value;
    if (!state.query.trim()) return;
    state.exhausted = { audio: false, video: false };
    state.page = { audio: 0, video: 0 };
    doSearch(state.tab === "video" ? "video" : "audio", 0);
  });

  // content: theme cards, track click + infinite scroll
  $.content.addEventListener("click", (e) => {
    const themeCard = e.target.closest(".theme-card");
    if (themeCard) {
      applyTheme(themeCard.dataset.themeId);
      if (state.tab === "settings") renderSettings();
      return;
    }
    const row = e.target.closest(".track");
    if (row) playResult(Number(row.dataset.index));
  });
  $.content.addEventListener("scroll", () => {
    if (state.tab !== "audio" && state.tab !== "video") return;
    if (state.loading || state.exhausted[state.tab]) return;
    const c = $.content;
    if (c.scrollTop + c.clientHeight >= c.scrollHeight - 320) {
      doSearch(state.tab, state.page[state.tab] + 1);
    }
  });

  // queue
  $.queue.addEventListener("click", (e) => {
    const item = e.target.closest(".q-item");
    if (item) playQueue(Number(item.dataset.index));
  });

  // transport
  $.playBtn.addEventListener("click", () => control("toggle"));
  $.prevBtn.addEventListener("click", () => control("prev"));
  $.nextBtn.addEventListener("click", () => control("next"));
  $.stopBtn.addEventListener("click", () => control("stop"));

  // seek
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

  // volume (throttled, always sends the latest value)
  let volPending = null;
  let volTimer = null;
  $.volume.addEventListener("input", () => {
    volPending = Number($.volume.value);
    if (volTimer) return;
    volTimer = setTimeout(() => {
      volTimer = null;
      const v = volPending;
      if (v != null) invoke("set_volume", { value: v }).catch(() => {});
    }, 60);
  });

  // crossfade
  $.crossfade.addEventListener("input", () => {
    const v = Number($.crossfade.value);
    $.xfadeVal.textContent = v < 0.5 ? "Off" : `${v}s`;
    invoke("set_crossfade", { value: v }).catch(() => {});
  });

  // mobile sidebar
  $.menuBtn.addEventListener("click", () => document.body.classList.toggle("sidebar-open"));
  $.content.addEventListener("pointerdown", () => document.body.classList.remove("sidebar-open"));

  // Ctrl+Shift+D opens the debug tab
  window.addEventListener("keydown", (e) => {
    if (e.ctrlKey && e.shiftKey && (e.key === "D" || e.key === "d")) {
      e.preventDefault();
      selectTab("debug");
    }
  });

  // events from the backend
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
}

async function boot() {
  initDom();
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
