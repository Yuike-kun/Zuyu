/* Local changelog data. Loaded before app.js.
   To switch to live updates later, point CHANGELOG_URL (in app.js) at a hosted
   JSON file with the same shape; this file remains the offline fallback. */
window.CHANGELOG_DATA = {
  source: "bundled",
  entries: [
    {
      version: "ui-2026-12-08",
      date: "2026-12-08",
      title: "Patch Notes",
      changes: [
        { type: "feature", text: "New Patch Notes tab with the project changelog." },
        { type: "change", text: "CSS split into tokens, base, controls, components and layout files." },
        { type: "change", text: "Tailwind removed; the stylesheet is plain CSS again." },
      ],
    },
    {
      version: "ui-2026-12-07",
      date: "2026-12-07",
      title: "CSS cleanup",
      changes: [
        { type: "change", text: "Replaced the Tailwind pipeline with organised plain CSS." },
        { type: "fix", text: "Mobile-only buttons no longer show on desktop." },
      ],
    },
    {
      version: "ui-2026-12-05",
      date: "2026-12-05",
      title: "Launch disclaimer",
      changes: [
        { type: "feature", text: "A note from the dev appears on launch and can be dismissed." },
      ],
    },
    {
      version: "ui-2026-12-04",
      date: "2026-12-04",
      title: "Search and metadata",
      changes: [
        { type: "fix", text: "Search no longer fails silently; missing helpers were restored." },
        { type: "feature", text: "Loading indicator, status hold and a 45s search timeout." },
        { type: "feature", text: "Debounced live search while typing." },
        { type: "fix", text: "Artists are filled from oEmbed when the search JSON omits the channel." },
        { type: "fix", text: "Audio search falls back to YouTube if the Music endpoint returns nothing." },
      ],
    },
    {
      version: "ui-2026-12-03",
      date: "2026-12-03",
      title: "Layout and themes",
      changes: [
        { type: "feature", text: "Tabs can sit on the left or in a top bar." },
        { type: "feature", text: "Right panel holds now playing and the queue, and can be minimised." },
        { type: "feature", text: "Themes: system, graphite, paper and midnight." },
        { type: "feature", text: "Debug tab with CPU, memory and GPU readings." },
      ],
    },
    {
      version: "0.4.0",
      date: "2026-12-01",
      title: "Tauri rewrite",
      changes: [
        { type: "feature", text: "New web UI on Tauri, reusing the Rust engine." },
        { type: "feature", text: "Search, queue generation, crossfade, MPRIS and session restore ported." },
      ],
    },
    {
      version: "0.3.0",
      date: "2026-11-28",
      title: "iced UI",
      changes: [
        { type: "feature", text: "Audio and Video tabs, infinite scroll, radio queue." },
        { type: "feature", text: "Crossfade, mini player and seek." },
      ],
    },
  ],
};
