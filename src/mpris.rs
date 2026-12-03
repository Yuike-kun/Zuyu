use std::sync::mpsc;
use std::time::Duration;

use souvlaki::{MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig, SeekDirection};

use crate::model::Msg;

/// Commands sent from the app to the MPRIS thread.
pub(crate) enum MprisCommand {
    /// Update now-playing metadata.
    SetMetadata {
        title: String,
        artist: String,
        album: String,
        duration: Option<Duration>,
        position: Duration,
        playing: bool,
    },
    /// Clear metadata (stopped state).
    Clear,
}

/// Spawn the MPRIS handler thread.
/// Returns a sender for commands from the app, and a receiver for events from MPRIS.
pub(crate) fn spawn_mpris() -> (mpsc::Sender<MprisCommand>, mpsc::Receiver<Msg>) {
    let (cmd_tx, cmd_rx) = mpsc::channel();
    let (evt_tx, evt_rx) = mpsc::channel();

    std::thread::spawn(move || {
        let (mpris_evt_tx, mpris_evt_rx) = mpsc::channel();
        let mut player = match MediaControls::new(PlatformConfig {
            display_name: "ytm-iced",
            dbus_name: "ytm-iced",
            hwnd: None,
        }) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("MPRIS init failed: {e}");
                return;
            }
        };

        // Attach event handler
        if let Err(e) = player.attach(move |event| {
            let _ = mpris_evt_tx.send(event);
        }) {
            eprintln!("MPRIS attach failed: {e}");
            return;
        }

        loop {
            // Handle commands from app (metadata updates)
            while let Ok(cmd) = cmd_rx.try_recv() {
                match cmd {
                    MprisCommand::SetMetadata { title, artist, album, duration, position, playing } => {
                        let metadata = MediaMetadata {
                            title: Some(&title),
                            artist: Some(&artist),
                            album: Some(&album),
                            cover_url: None,
                            duration,
                        };
                        let _ = player.set_metadata(metadata);
                        let playback = if playing {
                            MediaPlayback::Playing { progress: Some(MediaPosition(position)) }
                        } else {
                            MediaPlayback::Paused { progress: Some(MediaPosition(position)) }
                        };
                        let _ = player.set_playback(playback);
                    }
                    MprisCommand::Clear => {
                        let metadata = MediaMetadata {
                            title: Some("ytm-iced"),
                            artist: Some(""),
                            album: Some(""),
                            cover_url: None,
                            duration: None,
                        };
                        let _ = player.set_metadata(metadata);
                        let _ = player.set_playback(MediaPlayback::Stopped);
                    }
                }
            }

            // Handle events from MPRIS (user pressed media keys, etc.)
            while let Ok(event) = mpris_evt_rx.try_recv() {
                if let Some(msg) = handle_mpris_event(event) {
                    let _ = evt_tx.send(msg);
                }
            }

            std::thread::sleep(Duration::from_millis(50));
        }
    });

    (cmd_tx, evt_rx)
}

fn handle_mpris_event(event: MediaControlEvent) -> Option<Msg> {
    use MediaControlEvent::*;
    match event {
        Play | Pause | Toggle => Some(Msg::Toggle),
        Stop => Some(Msg::Stop),
        Next => Some(Msg::Next),
        Previous => Some(Msg::Prev),
        Seek(dir) => match dir {
            SeekDirection::Forward => Some(Msg::SeekPreview(10.0)),
            SeekDirection::Backward => Some(Msg::SeekPreview(-10.0)),
        },
        SeekBy(dir, dur) => match dir {
            SeekDirection::Forward => Some(Msg::SeekPreview(dur.as_secs_f64())),
            SeekDirection::Backward => Some(Msg::SeekPreview(-(dur.as_secs_f64()))),
        },
        SetPosition(pos) => Some(Msg::SeekPreview(pos.0.as_secs_f64())),
        SetVolume(vol) => Some(Msg::Volume(vol as f32 * 100.0)),
        _ => None,
    }
}