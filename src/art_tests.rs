//! Drawing one moment of the start screen.

use super::*;
use crate::hints::{Command, Hints};

fn text(line: &[Span]) -> String {
    line.iter().map(|s| s.text.as_str()).collect()
}

fn screen(typed: usize, cursor: Cursor) -> Screen {
    Screen {
        typed,
        cursor,
        tagline: Some("made with love".to_owned()),
        hints: false,
    }
}

#[test]
fn the_finished_screen_has_the_icon_the_name_and_the_tagline() {
    let lines = screen(4, Cursor::Faceted).lines("muted", &Hints::default());
    let rows: Vec<String> = lines.iter().map(|l| text(l)).collect();
    assert_eq!(
        rows,
        [
            "        ████████",
            "        ████████",
            "        ████████",
            " ██▀▀██ ████████",
            " ██   ▀ ████████",
            " ██     ████████",
            "        █▀████▀█",
            "        ███▀▀███",
            "",
            "      ruvi█",
            "",
            " made with love",
        ]
    );
    assert_eq!(lines[11][0].style, "muted");
}

#[test]
fn the_v_facet_uses_brand_dark_under_brand() {
    let lines = screen(4, Cursor::Faceted).lines("muted", &Hints::default());
    // Rows 6 and 7 hold the cursor's last four pixel rows: the V.
    let row = |index: usize| -> Vec<(&str, Option<&str>, String)> {
        lines[index]
            .iter()
            .map(|s| (s.style, s.bg, s.text.clone()))
            .collect()
    };
    assert_eq!(
        row(6),
        [
            ("normal", None, " ".repeat(8)),
            ("brand-dark", None, "█".to_owned()),
            ("brand", Some("brand-dark"), "▀".to_owned()),
            ("brand", None, "████".to_owned()),
            ("brand", Some("brand-dark"), "▀".to_owned()),
            ("brand-dark", None, "█".to_owned()),
        ]
    );
    assert_eq!(
        row(7)[2],
        ("brand", Some("brand-dark"), "▀▀".to_owned()),
        "the V's point"
    );
    for line in &lines {
        for span in line {
            assert!(matches!(
                span.style,
                "normal" | "brand" | "brand-dark" | "muted"
            ));
            assert!(matches!(span.bg, None | Some("brand" | "brand-dark")));
        }
    }
}

#[test]
fn before_the_r_the_big_cursor_takes_the_rs_place() {
    let lines = screen(0, Cursor::Plain).lines("muted", &Hints::default());
    assert_eq!(text(&lines[0]), "████████        ");
    assert_eq!(text(&lines[9]), "      █");
    let dark = screen(0, Cursor::Hidden).lines("muted", &Hints::default());
    assert!(dark[..8].iter().all(|l| text(l).trim().is_empty()));
}

#[test]
fn every_frame_has_the_same_height_and_the_icon_rows_the_same_width() {
    for typed in 0..=NAME.len() {
        for cursor in [Cursor::Hidden, Cursor::Plain, Cursor::Faceted] {
            let lines = screen(typed, cursor).lines("muted", &Hints::default());
            assert_eq!(lines.len(), 12);
            for line in &lines[..8] {
                assert_eq!(text(line).chars().count(), 16);
            }
        }
    }
    let off = Screen {
        tagline: None,
        ..screen(4, Cursor::Plain)
    };
    assert_eq!(off.lines("muted", &Hints::default()).len(), 10);
}

#[test]
fn spans_serialize_like_ruvis_view_spans() {
    let span = Span {
        text: "▀".to_owned(),
        style: "brand",
        bg: Some("brand-dark"),
    };
    assert_eq!(
        serde_json::to_value(&span).unwrap(),
        serde_json::json!({ "text": "▀", "style": "brand", "bg": "brand-dark" })
    );
    let plain = Span { bg: None, ..span };
    assert_eq!(
        serde_json::to_value(&plain).unwrap(),
        serde_json::json!({ "text": "▀", "style": "brand" })
    );
}

fn wide_hints() -> Hints {
    let commands = vec![Command {
        name: "Packages".to_owned(),
        desc: "Manage packages".to_owned(),
    }];
    Hints::new(&["Packages".to_owned()], &commands, "key", "muted")
}

fn width(line: &[Span]) -> usize {
    text(line).chars().count()
}

#[test]
fn hidden_hints_keep_the_same_size_so_nothing_moves() {
    let hints = wide_hints();
    let hidden = screen(4, Cursor::Hidden).lines("muted", &hints);
    let shown = Screen {
        hints: true,
        ..screen(4, Cursor::Faceted)
    }
    .lines("muted", &hints);
    assert_eq!(hidden.len(), shown.len());
    let widest = |lines: &[Vec<Span>]| lines.iter().map(|l| width(l)).max();
    assert_eq!(widest(&hidden), widest(&shown));
    assert_eq!(text(hidden.last().unwrap()).trim(), "");
    assert_eq!(text(shown.last().unwrap()), ":Packages  Manage packages");
}

#[test]
fn the_icon_stays_centered_over_wider_hints() {
    let hints = wide_hints();
    let lines = screen(4, Cursor::Faceted).lines("muted", &hints);
    // 26 columns of hints, 16 of icon: the icon moves 5 columns right.
    assert_eq!(hints.width, 26);
    assert!(text(&lines[0]).starts_with("     "));
    assert_eq!(width(&lines[ICON_ROWS - 1]), 5 + ICON_COLS);
}
