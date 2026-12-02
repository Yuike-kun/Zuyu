#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::model::{Session, Tab, Track};
    use crate::player::{crossfade_action, fade_gains, CfAction};
    use crate::search::{parse_tracks, urlencode};
    use crate::util::fmt_time;

    #[test]
    fn parses_flat_playlist_entries() {
        let json = json!({
            "entries": [
                {"id": "AZMr2EC1O8M", "title": "Song A", "channel": "Artist A - Topic", "duration": 211},
                {"id": "7THYN-y_Z7o", "title": "Song B", "uploader": "Artist B", "duration": null},
                {"title": "no id, skipped"}
            ]
        });
        let tracks = parse_tracks(&json);
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].artist, "Artist A");
        assert_eq!(tracks[0].duration, Some(211.0));
        assert_eq!(tracks[1].artist, "Artist B");
        assert_eq!(tracks[1].duration, None);
    }

    #[test]
    fn urlencode_escapes_query() {
        assert_eq!(urlencode("hello world"), "hello+world");
        assert_eq!(urlencode("a&b=c"), "a%26b%3Dc");
        assert_eq!(urlencode("safe-_.~"), "safe-_.~");
    }

    #[test]
    fn session_round_trips() {
        let t = Track { id: "abc".into(), title: "T".into(), artist: "A".into(), duration: Some(60.0), is_video: false };
        let s = Session {
            query: "q".into(),
            audio_results: vec![t.clone()],
            video_results: vec![],
            queue: vec![t],
            queue_pos: Some(0),
            position: 12.5,
            volume: Some(55.0),
            crossfade: Some(8.0),
            tab: Tab::Queue,
        };
        let back: Session = serde_json::from_slice(&serde_json::to_vec(&s).unwrap()).unwrap();
        assert_eq!(back.queue_pos, Some(0));
        assert_eq!(back.position, 12.5);
        assert_eq!(back.crossfade, Some(8.0));
        assert_eq!(back.tab, Tab::Queue);
        assert_eq!(back.audio_results.len(), 1);
    }

    #[test]
    fn old_session_without_crossfade_still_loads() {
        let s: Session = serde_json::from_str(r#"{"query":"x"}"#).unwrap();
        assert_eq!(s.query, "x");
        assert!(s.queue.is_empty());
        assert!(s.audio_results.is_empty());
        assert!(s.video_results.is_empty());
        assert_eq!(s.crossfade, None);
    }

    #[test]
    fn formats_time() {
        assert_eq!(fmt_time(125.4), "2:05");
        assert_eq!(fmt_time(-3.0), "0:00");
    }

    #[test]
    fn crossfade_decisions() {
        // Off → never does anything.
        assert_eq!(crossfade_action(1.0, 0.0, true), CfAction::Wait);
        // Far from the end: wait.
        assert_eq!(crossfade_action(120.0, 5.0, false), CfAction::Wait);
        // Within fade + lead: preload the next track (silently).
        assert_eq!(crossfade_action(19.0, 5.0, false), CfAction::Preload);
        // Preloaded but not yet at the fade point: wait.
        assert_eq!(crossfade_action(10.0, 5.0, true), CfAction::Wait);
        // Preloaded and at the fade point: begin.
        assert_eq!(crossfade_action(5.0, 5.0, true), CfAction::Begin);
        // Never begin a fade without a preloaded track.
        assert_eq!(crossfade_action(2.0, 5.0, false), CfAction::Preload);
    }

    #[test]
    fn fade_is_equal_power() {
        let (i0, o0) = fade_gains(0.0);
        assert!(i0.abs() < 1e-6 && (o0 - 1.0).abs() < 1e-6);
        let (i1, o1) = fade_gains(1.0);
        assert!((i1 - 1.0).abs() < 1e-6 && o1.abs() < 1e-6);
        for k in 0..=10 {
            let (i, o) = fade_gains(k as f32 / 10.0);
            assert!((i * i + o * o - 1.0).abs() < 1e-5, "power not constant at {k}");
        }
        // Out-of-range progress is clamped.
        assert_eq!(fade_gains(2.0), fade_gains(1.0));
    }
}
