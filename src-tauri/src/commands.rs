use std::collections::HashSet;

use tauri::{AppHandle, Emitter, State};

use crate::engine::{kick_radio, AppState, Snapshot};
use crate::model::Track;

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
