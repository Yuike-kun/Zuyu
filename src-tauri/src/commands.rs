use std::collections::HashSet;

use tauri::{AppHandle, Emitter, State};

use crate::engine::{kick_radio, AppState, Snapshot};
use crate::model::{Playlist, Track};

fn emit(app: &AppHandle, snap: &Snapshot) {
    let _ = app.emit("state", snap.clone());
}

#[tauri::command]
pub fn init_state(state: State<'_, AppState>) -> Snapshot {
    state.inner.lock().unwrap().snapshot()
}

#[tauri::command]
pub async fn search(
    state: State<'_, AppState>,
    app: AppHandle,
    query: String,
    source: String,
    page: usize,
) -> Result<Snapshot, String> {
    let tracks = if source == "video" {
        crate::search::search_video(query.clone(), page).await?
    } else {
        crate::search::search_audio(query.clone(), page).await?
    };
    eprintln!("[ytm] search command: {} tracks returned for '{}' (source={})", tracks.len(), query, source);

    let snap = {
        let mut inner = state.inner.lock().unwrap();
        inner.query = query.clone();
        {
            let list = if source == "video" {
                &mut inner.video_results
            } else {
                &mut inner.audio_results
            };
            if page == 0 {
                list.clear();
            }
            let mut seen: HashSet<String> = list.iter().map(|t| t.id.clone()).collect();
            let fresh: Vec<Track> = tracks
                .into_iter()
                .filter(|t| seen.insert(t.id.clone()))
                .collect();
            list.extend(fresh);
        }
        eprintln!("[ytm] command: audio_results={} video_results={} source={}", inner.audio_results.len(), inner.video_results.len(), source);
        inner.status = format!(
            "{} audio · {} video",
            inner.audio_results.len(),
            inner.video_results.len()
        );
        inner.save_session();
        inner.snapshot()
    };

    emit(&app, &snap);
    Ok(snap)
}

#[tauri::command]
pub fn play_result(
    state: State<'_, AppState>,
    app: AppHandle,
    source: String,
    index: usize,
) -> Snapshot {
    let snap = {
        let mut inner = state.inner.lock().unwrap();
        let track = if source == "video" {
            inner.video_results.get(index).cloned()
        } else {
            inner.audio_results.get(index).cloned()
        };
        if let Some(track) = track {
            inner.radio_gen += 1;
            inner.radio_loading = false;
            inner.wait_next = false;
            inner.queue = vec![track];
            inner.start_playback(0, 0.0);
        }
        inner.snapshot()
    };
    emit(&app, &snap);
    kick_radio(app.clone());
    snap
}

#[tauri::command]
pub fn play_queue(state: State<'_, AppState>, app: AppHandle, index: usize) -> Snapshot {
    let snap = {
        let mut inner = state.inner.lock().unwrap();
        inner.start_playback(index, 0.0);
        inner.snapshot()
    };
    emit(&app, &snap);
    kick_radio(app.clone());
    snap
}

#[tauri::command]
pub fn toggle(state: State<'_, AppState>, app: AppHandle) -> Snapshot {
    let snap = {
        let mut inner = state.inner.lock().unwrap();
        inner.toggle();
        inner.snapshot()
    };
    emit(&app, &snap);
    kick_radio(app.clone());
    snap
}

#[tauri::command]
pub fn stop(state: State<'_, AppState>, app: AppHandle) -> Snapshot {
    let snap = {
        let mut inner = state.inner.lock().unwrap();
        inner.stop();
        inner.snapshot()
    };
    emit(&app, &snap);
    snap
}

#[tauri::command]
pub fn next(state: State<'_, AppState>, app: AppHandle) -> Snapshot {
    let snap = {
        let mut inner = state.inner.lock().unwrap();
        inner.go_next();
        inner.snapshot()
    };
    emit(&app, &snap);
    kick_radio(app.clone());
    snap
}

#[tauri::command]
pub fn prev(state: State<'_, AppState>, app: AppHandle) -> Snapshot {
    let snap = {
        let mut inner = state.inner.lock().unwrap();
        inner.prev();
        inner.snapshot()
    };
    emit(&app, &snap);
    snap
}

#[tauri::command]
pub fn seek(state: State<'_, AppState>, app: AppHandle, seconds: f64) -> Snapshot {
    let snap = {
        let mut inner = state.inner.lock().unwrap();
        inner.seek_to(seconds);
        inner.snapshot()
    };
    emit(&app, &snap);
    snap
}

#[tauri::command]
pub fn set_volume(state: State<'_, AppState>, value: f32) -> Snapshot {
    let mut inner = state.inner.lock().unwrap();
    inner.set_volume(value);
    inner.snapshot()
}

#[tauri::command]
pub fn set_crossfade(state: State<'_, AppState>, value: f32) -> Snapshot {
    let mut inner = state.inner.lock().unwrap();
    inner.set_crossfade(value);
    inner.snapshot()
}

#[tauri::command]
pub fn system_metrics(state: State<'_, AppState>) -> crate::metrics::Metrics {
    state.metrics.lock().unwrap().collect()
}

#[tauri::command]
pub fn set_audio_format(state: State<'_, AppState>, value: String) -> Snapshot {
    let mut inner = state.inner.lock().unwrap();
    inner.audio_format = value;
    inner.snapshot()
}

#[tauri::command]
pub fn set_audio_bitrate(state: State<'_, AppState>, value: String) -> Snapshot {
    let mut inner = state.inner.lock().unwrap();
    inner.audio_bitrate = value;
    inner.snapshot()
}

#[tauri::command]
pub fn list_playlists(state: State<'_, AppState>) -> Vec<Playlist> {
    state.inner.lock().unwrap().list_playlists()
}

#[tauri::command]
pub fn list_recently_played(state: State<'_, AppState>) -> Vec<Track> {
    state.inner.lock().unwrap().list_recently_played()
}

#[tauri::command]
pub fn create_playlist(state: State<'_, AppState>, app: AppHandle, name: String) -> Snapshot {
    let mut inner = state.inner.lock().unwrap();
    let _ = inner.create_playlist(name);
    let snap = inner.snapshot();
    drop(inner);
    let _ = app.emit("state", snap.clone());
    snap
}

#[tauri::command]
pub fn rename_playlist(state: State<'_, AppState>, app: AppHandle, playlist_idx: usize, name: String) -> Snapshot {
    let mut inner = state.inner.lock().unwrap();
    let ok = inner.rename_playlist(playlist_idx, name);
    let _ = ok;
    let snap = inner.snapshot();
    drop(inner);
    let _ = app.emit("state", snap.clone());
    snap
}

#[tauri::command]
pub fn delete_playlist(state: State<'_, AppState>, app: AppHandle, playlist_idx: usize) -> Snapshot {
    let mut inner = state.inner.lock().unwrap();
    let ok = inner.delete_playlist(playlist_idx);
    let _ = ok;
    let snap = inner.snapshot();
    drop(inner);
    let _ = app.emit("state", snap.clone());
    snap
}

#[tauri::command]
pub fn add_to_playlist(
    state: State<'_, AppState>,
    app: AppHandle,
    playlist_idx: usize,
    source: String,
    track_index: usize,
) -> Snapshot {
    let mut inner = state.inner.lock().unwrap();
    let ok = inner.add_to_playlist(playlist_idx, &source, track_index);
    let _ = ok;
    let snap = inner.snapshot();
    drop(inner);
    let _ = app.emit("state", snap.clone());
    snap
}

#[tauri::command]
pub fn remove_from_playlist(
    state: State<'_, AppState>,
    app: AppHandle,
    playlist_idx: usize,
    track_index: usize,
) -> Snapshot {
    let mut inner = state.inner.lock().unwrap();
    let ok = inner.remove_from_playlist(playlist_idx, track_index);
    let _ = ok;
    let snap = inner.snapshot();
    drop(inner);
    let _ = app.emit("state", snap.clone());
    snap
}

#[tauri::command]
pub fn play_playlist(
    state: State<'_, AppState>,
    app: AppHandle,
    playlist_idx: usize,
    track_index: usize,
) -> Snapshot {
    let mut inner = state.inner.lock().unwrap();
    let ok = inner.play_playlist_track(playlist_idx, track_index);
    let _ = ok;
    let snap = inner.snapshot();
    drop(inner);
    let _ = app.emit("state", snap.clone());
    snap
}

#[tauri::command]
pub fn play_recently_played(state: State<'_, AppState>, app: AppHandle, idx: usize) -> Snapshot {
    let mut inner = state.inner.lock().unwrap();
    let Some(track) = inner.recently_played.get(idx).cloned() else {
        return inner.snapshot();
    };
    inner.queue.insert(0, track.clone());
    inner.queue_pos = Some(0);
    inner.start_playback(0, 0.0);
    let snap = inner.snapshot();
    drop(inner);
    let _ = app.emit("state", snap.clone());
    snap
}
