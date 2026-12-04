#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backend;
mod commands;
mod engine;
mod metrics;
mod model;
#[cfg(target_os = "linux")]
mod mpris;
mod player;
mod search;
mod util;

use std::sync::Mutex;

use engine::{spawn_engine_loop, AppState, Inner};
#[cfg(target_os = "linux")]
use engine::handle_mpris_loop;
use metrics::MetricsCollector;
use tauri::Manager;

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            #[cfg(target_os = "linux")]
            let (mpris_tx, mpris_rx) = mpris::spawn_mpris();

            let mut inner = Inner::new();
            #[cfg(target_os = "linux")]
            {
                inner.set_mpris(mpris_tx);
            }
            if let Some(session) = util::load_session() {
                inner.apply_session(session);
            }

            app.manage(AppState {
                inner: Mutex::new(inner),
                metrics: Mutex::new(MetricsCollector::new()),
            });

            // Download mpv and yt-dlp on first run if missing
            let app_handle = app.handle().clone();
            std::thread::spawn(move || {
                let rt = tokio::runtime::Runtime::new().unwrap();
                rt.block_on(async {
                    if let Err(e) = util::ensure_mpv().await {
                        eprintln!("Failed to download mpv: {e}");
                    }
                    if let Err(e) = util::ensure_yt_dlp().await {
                        eprintln!("Failed to download yt-dlp: {e}");
                    }
                });
            });

            spawn_engine_loop(app.handle().clone());
            #[cfg(target_os = "linux")]
            {
                handle_mpris_loop(app.handle().clone(), mpris_rx);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::init_state,
            commands::search,
            commands::play_result,
            commands::play_queue,
            commands::toggle,
            commands::stop,
            commands::next,
            commands::prev,
            commands::seek,
            commands::set_volume,
            commands::set_crossfade,
            commands::system_metrics,
            commands::list_playlists,
            commands::create_playlist,
            commands::list_recently_played,
            commands::play_playlist,
            commands::rename_playlist,
            commands::delete_playlist,
            commands::add_to_playlist,
            commands::remove_from_playlist,
            commands::set_audio_format,
            commands::set_audio_bitrate,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}