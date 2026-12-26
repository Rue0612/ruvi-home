//! Drawing one moment of the start screen.

use super::*;
use crate::hints::{Command, DEFAULT_MAX_WIDTH, Hints};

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
    let lines = screen(4, Cursor::Faceted).lines("muted", &Hints::default(), None);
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
    let lines = screen(4, Cursor::Faceted).lines("muted", &Hints::default(), None);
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
    let lines = screen(0, Cursor::Plain).lines("muted", &Hints::default(), None);
    assert_eq!(text(&lines[0]), "████████        ");
    assert_eq!(text(&lines[9]), "      █");
    let dark = screen(0, Cursor::Hidden).lines("muted", &Hints::default(), None);
    assert!(dark[..8].iter().all(|l| text(l).trim().is_empty()));
}

#[test]
fn every_frame_has_the_same_height_and_the_icon_rows_the_same_width() {
    for typed in 0..=NAME.len() {
        for cursor in [Cursor::Hidden, Cursor::Plain, Cursor::Faceted] {
            let lines = screen(typed, cursor).lines("muted", &Hints::default(), None);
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
    assert_eq!(off.lines("muted", &Hints::default(), None).len(), 10);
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
    Hints::new(
        &["Packages".to_owned()],
        &commands,
        &[],
        "key",
        "muted",
        DEFAULT_MAX_WIDTH,
    )
}

fn width(line: &[Span]) -> usize {
    text(line).chars().count()
}

#[test]
fn hidden_hints_keep_the_same_size_so_nothing_moves() {
    let hints = wide_hints();
    let hidden = screen(4, Cursor::Hidden).lines("muted", &hints, None);
    let shown = Screen {
        hints: true,
        ..screen(4, Cursor::Faceted)
    }
    .lines("muted", &hints, None);
    assert_eq!(hidden.len(), shown.len());
    let widest = |lines: &[Vec<Span>]| lines.iter().map(|l| width(l)).max();
    assert_eq!(widest(&hidden), widest(&shown));
    assert_eq!(text(hidden.last().unwrap()).trim(), "");
    assert_eq!(text(shown.last().unwrap()), ":Packages  Manage packages");
}

#[test]
fn the_icon_stays_centered_over_wider_hints() {
    let hints = wide_hints();
    let lines = screen(4, Cursor::Faceted).lines("muted", &hints, None);
    // 26 columns of hints, 16 of icon: the icon moves 5 columns right.
    assert_eq!(hints.width, 26);
    assert!(text(&lines[0]).starts_with("     "));
    assert_eq!(width(&lines[ICON_ROWS - 1]), 5 + ICON_COLS);
}

#[test]
fn compact_height_omits_tagline_first_then_hints_keeping_icon_and_name() {
    let commands = vec![
        Command {
            name: "help".to_owned(),
            desc: "Open the help".to_owned(),
        },
        Command {
            name: "q".to_owned(),
            desc: "Quit".to_owned(),
        },
    ];
    let hints = Hints::new(
        &["help".to_owned(), "q".to_owned()],
        &commands,
        &[],
        "key",
        "muted",
        80,
    );
    let full = Screen {
        hints: true,
        ..screen(4, Cursor::Faceted)
    };
    // Full height: 10 (core) + 2 (tagline) + 3 (blank + 2 hints) = 15 lines.
    let all = full.lines("muted", &hints, Some(15));
    assert_eq!(all.len(), 15);
    assert!(all.iter().any(|l| text(l).contains("made with love")));
    assert!(all.iter().any(|l| text(l).contains(":help")));

    // 13 rows: tagline is omitted first, hints remain (10 + 3 = 13 lines).
    let no_tagline = full.lines("muted", &hints, Some(13));
    assert_eq!(no_tagline.len(), 13);
    assert!(
        !no_tagline
            .iter()
            .any(|l| text(l).contains("made with love"))
    );
    assert!(no_tagline.iter().any(|l| text(l).contains(":help")));

    // 12 rows: hints are also omitted so core icon + name stay visible (10 lines).
    let core_only = full.lines("muted", &hints, Some(12));
    assert_eq!(core_only.len(), 10);
    assert!(!core_only.iter().any(|l| text(l).contains("made with love")));
    assert!(!core_only.iter().any(|l| text(l).contains(":help")));
    assert_eq!(width(&core_only[0]), ICON_COLS);
}

#[test]
fn nine_default_hints_fit_on_24_row_terminal_and_degrade_gracefully() {
    let wanted: Vec<String> = (1..=9).map(|i| format!("c{i}")).collect();
    let commands: Vec<Command> = wanted
        .iter()
        .map(|name| Command {
            name: name.clone(),
            desc: "Action".to_owned(),
        })
        .collect();
    let hints = Hints::new(&wanted, &commands, &[], "key", "muted", 80);
    let full = Screen {
        hints: true,
        ..screen(4, Cursor::Faceted)
    };
    // 24-row terminal -> 22 editor rows: 10 (core) + 2 (tagline) + 10 (blank + 9 hints) = 22.
    let standard = full.lines("muted", &hints, Some(22));
    assert_eq!(standard.len(), 22);
    assert!(standard.iter().any(|l| text(l).contains("made with love")));
    assert!(standard.iter().any(|l| text(l).contains(":c9")));

    // 20 editor rows: tagline dropped first, all 9 hints remain (10 + 10 = 20).
    let tight = full.lines("muted", &hints, Some(20));
    assert_eq!(tight.len(), 20);
    assert!(!tight.iter().any(|l| text(l).contains("made with love")));
    assert!(tight.iter().any(|l| text(l).contains(":c9")));

    // 19 editor rows: hints also dropped, keeping icon + name (10 rows).
    let tiny = full.lines("muted", &hints, Some(19));
    assert_eq!(tiny.len(), 10);
    assert!(!tiny.iter().any(|l| text(l).contains(":c1")));
}
