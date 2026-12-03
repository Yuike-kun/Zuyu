use std::sync::mpsc;
use std::time::Duration;

use souvlaki::{
    MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig,
    SeekDirection,
};

/// Commands sent from the engine to the MPRIS thread.
pub(crate) enum MprisCommand {
    SetMetadata {
        title: String,
        artist: String,
        album: String,
        duration: Option<Duration>,
        position: Duration,
        playing: bool,
    },
    Clear,
}

/// Media-control actions coming from the OS (media keys, desktop widgets).
#[derive(Debug, Clone)]
pub(crate) enum MediaCmd {
    Toggle,
    Stop,
    Next,
    Prev,
    Seek(f64),
    Volume(f32),
}

/// Spawn the MPRIS handler thread.
/// Returns a sender for metadata updates and a receiver for media-control events.
pub(crate) fn spawn_mpris() -> (mpsc::Sender<MprisCommand>, mpsc::Receiver<MediaCmd>) {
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

        if let Err(e) = player.attach(move |event| {
            let _ = mpris_evt_tx.send(event);
        }) {
            eprintln!("MPRIS attach failed: {e}");
            return;
        }

        loop {
            while let Ok(cmd) = cmd_rx.try_recv() {
                match cmd {
                    MprisCommand::SetMetadata {
                        title,
                        artist,
                        album,
                        duration,
                        position,
                        playing,
                    } => {
                        let _ = player.set_metadata(MediaMetadata {
                            title: Some(&title),
                            artist: Some(&artist),
                            album: Some(&album),
                            cover_url: None,
                            duration,
                        });
                        let playback = if playing {
                            MediaPlayback::Playing { progress: Some(MediaPosition(position)) }
                        } else {
                            MediaPlayback::Paused { progress: Some(MediaPosition(position)) }
                        };
                        let _ = player.set_playback(playback);
                    }
                    MprisCommand::Clear => {
                        let _ = player.set_metadata(MediaMetadata {
                            title: Some("ytm-iced"),
                            artist: Some(""),
                            album: Some(""),
                            cover_url: None,
                            duration: None,
                        });
                        let _ = player.set_playback(MediaPlayback::Stopped);
                    }
                }
            }

            while let Ok(event) = mpris_evt_rx.try_recv() {
                if let Some(cmd) = handle_event(event) {
                    let _ = evt_tx.send(cmd);
                }
            }

            std::thread::sleep(Duration::from_millis(50));
        }
    });

    (cmd_tx, evt_rx)
}

fn handle_event(event: MediaControlEvent) -> Option<MediaCmd> {
    use MediaControlEvent::*;
    match event {
        Play | Pause | Toggle => Some(MediaCmd::Toggle),
        Stop => Some(MediaCmd::Stop),
        Next => Some(MediaCmd::Next),
        Previous => Some(MediaCmd::Prev),
        Seek(dir) => Some(MediaCmd::Seek(match dir {
            SeekDirection::Forward => 10.0,
            SeekDirection::Backward => -10.0,
        })),
        SeekBy(dir, dur) => {
            let s = dur.as_secs_f64();
            Some(MediaCmd::Seek(match dir {
                SeekDirection::Forward => s,
                SeekDirection::Backward => -s,
            }))
        }
        SetPosition(pos) => Some(MediaCmd::Seek(pos.0.as_secs_f64())),
        SetVolume(vol) => Some(MediaCmd::Volume(vol as f32 * 100.0)),
        _ => None,
    }
}
