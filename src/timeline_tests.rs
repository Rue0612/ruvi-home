//! The animation's frames.

use super::*;

fn total_ms(frames: &[Frame]) -> u64 {
    frames.iter().filter_map(|f| f.ms).sum()
}

#[test]
fn the_animation_ends_with_the_lit_faceted_cursor_after_ruvi_and_love() {
    let frames = frames(&Config::default(), false);
    let last = frames.last().unwrap();
    assert_eq!(last.ms, None, "the last frame stays for good");
    assert!(frames[..frames.len() - 1].iter().all(|f| f.ms.is_some()));
    assert_eq!(last.screen.typed, NAME.len());
    assert_eq!(last.screen.cursor, Cursor::Faceted);
    assert_eq!(last.screen.tagline.as_deref(), Some("made with love"));
}

#[test]
fn the_name_starts_with_two_blinks_then_types_one_letter_per_type_ms() {
    let config = Config::default();
    let frames = frames(&config, false);
    let screens: Vec<(usize, Cursor, Option<u64>)> = frames
        .iter()
        .take(6)
        .map(|f| (f.screen.typed, f.screen.cursor, f.ms))
        .collect();
    assert_eq!(
        screens,
        [
            (0, Cursor::Plain, Some(config.blink_ms)),
            (0, Cursor::Hidden, Some(config.blink_ms)),
            (0, Cursor::Plain, Some(config.start_ms)),
            (1, Cursor::Plain, Some(config.type_ms)),
            (2, Cursor::Plain, Some(config.type_ms)),
            (3, Cursor::Plain, Some(config.type_ms)),
        ]
    );
}

#[test]
fn the_v_shows_from_the_second_blink_on() {
    let config = Config::default();
    let cursors: Vec<Cursor> = frames(&config, false)
        .iter()
        .filter(|f| f.screen.typed == NAME.len())
        .map(|f| f.screen.cursor)
        .collect::<Vec<_>>()
        .chunk_by(|a, b| a == b)
        .map(|run| run[0])
        .collect();
    let mut expected = vec![Cursor::Plain, Cursor::Hidden];
    for _ in 0..config.blinks {
        expected.extend([Cursor::Faceted, Cursor::Hidden]);
    }
    expected.push(Cursor::Faceted);
    assert_eq!(cursors, expected);
}

#[test]
fn the_tagline_types_erases_and_stops_on_love() {
    let config = Config::default();
    let mut seen: Vec<String> = Vec::new();
    for frame in frames(&config, false) {
        let text = frame.screen.tagline.unwrap();
        if seen.last() != Some(&text) {
            seen.push(text);
        }
    }
    assert_eq!(seen.first().map(String::as_str), Some(""));
    for phrase in TAGLINE {
        assert!(seen.iter().any(|s| s == phrase), "{phrase} is shown");
    }
    let made_by = seen.iter().position(|s| s == "made by rue").unwrap();
    let made = made_by + seen[made_by..].iter().position(|s| s == "made ").unwrap();
    assert_eq!(
        made - made_by,
        "by rue".len(),
        "erased one letter at a time"
    );
    assert_eq!(seen.last().map(String::as_str), Some("made with love"));
    assert!(
        !seen
            .iter()
            .any(|s| s.starts_with("made by ") && s.len() > "made by rue".len())
    );
}

#[test]
fn the_tagline_waits_until_the_name_is_typed() {
    let config = Config::default();
    let frames = frames(&config, false);
    let first_letter = frames
        .iter()
        .position(|f| f.screen.tagline.as_deref() == Some("m"))
        .unwrap();
    assert_eq!(frames[first_letter].screen.typed, NAME.len());
    let before = total_ms(&frames[..first_letter]);
    assert_eq!(
        before,
        config.blink_ms * 2 + config.start_ms + config.type_ms * 4
    );
}

#[test]
fn without_the_tagline_there_is_no_tagline_and_the_name_track_is_the_same() {
    let off = Config {
        tagline: false,
        ..Config::default()
    };
    let frames_off = frames(&off, false);
    assert!(frames_off.iter().all(|f| f.screen.tagline.is_none()));
    let on: Vec<(usize, Cursor)> = frames(&Config::default(), false)
        .iter()
        .map(|f| (f.screen.typed, f.screen.cursor))
        .collect::<Vec<_>>()
        .chunk_by(|a, b| a == b)
        .map(|run| run[0])
        .collect();
    let off: Vec<(usize, Cursor)> = frames_off
        .iter()
        .map(|f| (f.screen.typed, f.screen.cursor))
        .collect();
    assert_eq!(on, off);
}

#[test]
fn timings_come_from_the_config() {
    let fast = Config {
        type_ms: 10,
        blink_ms: 167,
        start_ms: 5,
        blinks: 0,
        tagline: false,
        ..Config::default()
    };
    let frames = frames(&fast, false);
    // 2 blinks, the pause, 4 letters, then one plain blink (lit and dark).
    assert_eq!(total_ms(&frames), 167 * 2 + 5 + 10 * 4 + 167 * 2);
}

#[test]
fn the_hints_show_up_immediately_on_frame_zero() {
    let config = Config::default();
    let frames = frames(&config, true);
    assert!(frames.iter().all(|f| f.screen.hints));
    assert_eq!(frames.last().unwrap().ms, None);
}

#[test]
fn without_hints_no_frame_shows_them() {
    assert!(
        frames(&Config::default(), false)
            .iter()
            .all(|f| !f.screen.hints)
    );
}

#[test]
fn animate_false_returns_a_single_static_final_frame_with_hints() {
    let config = Config {
        animate: false,
        ..Config::default()
    };
    let shown = frames(&config, true);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].ms, None);
    assert_eq!(shown[0].screen.typed, NAME.len());
    assert_eq!(shown[0].screen.cursor, Cursor::Faceted);
    assert_eq!(shown[0].screen.tagline.as_deref(), Some("made with love"));
    assert!(shown[0].screen.hints);
}

#[test]
fn reduced_motion_returns_a_single_static_final_frame() {
    let config = Config {
        reduced_motion: true,
        ..Config::default()
    };
    let shown = frames(&config, true);
    assert_eq!(shown.len(), 1);
    assert_eq!(shown[0].ms, None);
    assert_eq!(shown[0].screen.typed, NAME.len());
    assert_eq!(shown[0].screen.cursor, Cursor::Faceted);
    assert_eq!(shown[0].screen.tagline.as_deref(), Some("made with love"));
    assert!(shown[0].screen.hints);

    let no_tagline = Config {
        tagline: false,
        ..config
    };
    let hidden = frames(&no_tagline, false);
    assert_eq!(hidden.len(), 1);
    assert_eq!(hidden[0].ms, None);
    assert_eq!(hidden[0].screen.tagline, None);
    assert!(!hidden[0].screen.hints);
}

#[test]
fn slow_configs_are_capped_at_five_seconds_and_end_on_the_final_frame() {
    let slow = Config {
        blink_ms: 1_000,
        blinks: 10,
        tagline_hold_ms: 3_000,
        ..Config::default()
    };
    let frames = frames(&slow, true);
    assert_eq!(total_ms(&frames), MAX_DURATION_MS);
    let last = frames.last().unwrap();
    assert_eq!(last.ms, None);
    assert!(frames[..frames.len() - 1].iter().all(|f| f.ms.is_some()));
    assert_eq!(last.screen.typed, NAME.len());
    assert_eq!(last.screen.cursor, Cursor::Faceted);
    assert_eq!(last.screen.tagline.as_deref(), Some("made with love"));
    assert!(last.screen.hints);
}
