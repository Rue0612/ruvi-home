//! Drawing one moment of the start screen.

use ruvi_plugin_sdk::protocol::HomeCommand;

use super::*;
use crate::hints::{DEFAULT_MAX_WIDTH, Hints};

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
    let lines = screen(4, Cursor::Faceted).lines(Style::Muted, &Hints::default(), None);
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
    assert_eq!(lines[11][0].style, Style::Muted);
}

#[test]
fn the_v_facet_uses_brand_dark_under_brand() {
    let lines = screen(4, Cursor::Faceted).lines(Style::Muted, &Hints::default(), None);
    // Rows 6 and 7 hold the cursor's last four pixel rows: the V.
    let row = |index: usize| -> Vec<(Style, Option<Style>, String)> {
        lines[index]
            .iter()
            .map(|s| (s.style, s.bg, s.text.clone()))
            .collect()
    };
    assert_eq!(
        row(6),
        [
            (Style::Normal, None, " ".repeat(8)),
            (Style::BrandDark, None, "█".to_owned()),
            (Style::Brand, Some(Style::BrandDark), "▀".to_owned()),
            (Style::Brand, None, "████".to_owned()),
            (Style::Brand, Some(Style::BrandDark), "▀".to_owned()),
            (Style::BrandDark, None, "█".to_owned()),
        ]
    );
    assert_eq!(
        row(7)[2],
        (Style::Brand, Some(Style::BrandDark), "▀▀".to_owned()),
        "the V's point"
    );
    for line in &lines {
        for span in line {
            assert!(matches!(
                span.style,
                Style::Normal | Style::Brand | Style::BrandDark | Style::Muted
            ));
            assert!(matches!(
                span.bg,
                None | Some(Style::Brand | Style::BrandDark)
            ));
        }
    }
}

#[test]
fn before_the_r_the_big_cursor_takes_the_rs_place() {
    let lines = screen(0, Cursor::Plain).lines(Style::Muted, &Hints::default(), None);
    assert_eq!(text(&lines[0]), "████████        ");
    assert_eq!(text(&lines[9]), "      █");
    let dark = screen(0, Cursor::Hidden).lines(Style::Muted, &Hints::default(), None);
    assert!(dark[..8].iter().all(|l| text(l).trim().is_empty()));
}

#[test]
fn every_frame_has_the_same_height_and_the_icon_rows_the_same_width() {
    for typed in 0..=NAME.len() {
        for cursor in [Cursor::Hidden, Cursor::Plain, Cursor::Faceted] {
            let lines = screen(typed, cursor).lines(Style::Muted, &Hints::default(), None);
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
    assert_eq!(off.lines(Style::Muted, &Hints::default(), None).len(), 10);
}

#[test]
fn spans_serialize_like_ruvis_view_spans() {
    let span = Span {
        text: "▀".to_owned(),
        style: Style::Brand,
        bg: Some(Style::BrandDark),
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
    let commands = vec![HomeCommand {
        name: "Packages".to_owned(),
        desc: "Manage packages".to_owned(),
    }];
    Hints::new(
        &["Packages".to_owned()],
        &commands,
        &[],
        Style::Key,
        Style::Muted,
        DEFAULT_MAX_WIDTH,
    )
}

fn width(line: &[Span]) -> usize {
    text(line).chars().count()
}

#[test]
fn hidden_hints_keep_the_same_size_so_nothing_moves() {
    let hints = wide_hints();
    let hidden = screen(4, Cursor::Hidden).lines(Style::Muted, &hints, None);
    let shown = Screen {
        hints: true,
        ..screen(4, Cursor::Faceted)
    }
    .lines(Style::Muted, &hints, None);
    assert_eq!(hidden.len(), shown.len());
    let widest = |lines: &[Vec<Span>]| lines.iter().map(|l| width(l)).max();
    assert_eq!(widest(&hidden), widest(&shown));
    assert_eq!(text(hidden.last().unwrap()).trim(), "");
    assert_eq!(text(shown.last().unwrap()), ":Packages  Manage packages");
}

#[test]
fn the_icon_stays_centered_over_wider_hints() {
    let hints = wide_hints();
    let lines = screen(4, Cursor::Faceted).lines(Style::Muted, &hints, None);
    // 26 columns of hints, 16 of icon: the icon moves 5 columns right.
    assert_eq!(hints.width, 26);
    assert!(text(&lines[0]).starts_with("     "));
    assert_eq!(width(&lines[ICON_ROWS - 1]), 5 + ICON_COLS);
}

#[test]
fn compact_height_omits_tagline_first_then_hints_keeping_icon_and_name() {
    let commands = vec![
        HomeCommand {
            name: "help".to_owned(),
            desc: "Open the help".to_owned(),
        },
        HomeCommand {
            name: "q".to_owned(),
            desc: "Quit".to_owned(),
        },
    ];
    let hints = Hints::new(
        &["help".to_owned(), "q".to_owned()],
        &commands,
        &[],
        Style::Key,
        Style::Muted,
        80,
    );
    let full = Screen {
        hints: true,
        ..screen(4, Cursor::Faceted)
    };
    // Full height: 10 (core) + 2 (tagline) + 3 (blank + 2 hints) = 15 lines.
    let all = full.lines(Style::Muted, &hints, Some(15));
    assert_eq!(all.len(), 15);
    assert!(all.iter().any(|l| text(l).contains("made with love")));
    assert!(all.iter().any(|l| text(l).contains(":help")));

    // 13 rows: tagline is omitted first, hints remain (10 + 3 = 13 lines).
    let no_tagline = full.lines(Style::Muted, &hints, Some(13));
    assert_eq!(no_tagline.len(), 13);
    assert!(
        !no_tagline
            .iter()
            .any(|l| text(l).contains("made with love"))
    );
    assert!(no_tagline.iter().any(|l| text(l).contains(":help")));

    // 12 rows: only the first hint fits (10 + 2 = 12 lines).
    let one = full.lines(Style::Muted, &hints, Some(12));
    assert_eq!(one.len(), 12);
    assert!(one.iter().any(|l| text(l).contains(":help")));

    // 11 rows: no hint fits, so the core icon + name stay (10 lines).
    let core_only = full.lines(Style::Muted, &hints, Some(11));
    assert_eq!(core_only.len(), 10);
    assert!(!core_only.iter().any(|l| text(l).contains(":help")));
    assert_eq!(width(&core_only[0]), ICON_COLS);
}

#[test]
fn a_short_terminal_keeps_the_first_hints_that_fit() {
    let wanted: Vec<String> = (1..=9).map(|i| format!("c{i}")).collect();
    let commands: Vec<HomeCommand> = wanted
        .iter()
        .map(|name| HomeCommand {
            name: name.clone(),
            desc: "Action".to_owned(),
        })
        .collect();
    let hints = Hints::new(&wanted, &commands, &[], Style::Key, Style::Muted, 80);
    let full = Screen {
        hints: true,
        ..screen(4, Cursor::Faceted)
    };
    // 24-row terminal -> 22 editor rows: 10 (core) + 2 (tagline) + 10 (blank + 9 hints) = 22.
    let standard = full.lines(Style::Muted, &hints, Some(22));
    assert_eq!(standard.len(), 22);
    assert!(standard.iter().any(|l| text(l).contains("made with love")));
    assert!(standard.iter().any(|l| text(l).contains(":c9")));

    // 20 editor rows: tagline dropped first, all 9 hints remain (10 + 10 = 20).
    let tight = full.lines(Style::Muted, &hints, Some(20));
    assert_eq!(tight.len(), 20);
    assert!(!tight.iter().any(|l| text(l).contains("made with love")));
    assert!(tight.iter().any(|l| text(l).contains(":c9")));

    // 15 editor rows: the first hints that fit stay.
    let short = full.lines(Style::Muted, &hints, Some(15));
    assert_eq!(short.len(), 15);
    assert!(short.iter().any(|l| text(l).contains(":c4")));
    assert!(!short.iter().any(|l| text(l).contains(":c5")));

    // 11 editor rows: no room for a hint, so icon and name alone (10 rows).
    let tiny = full.lines(Style::Muted, &hints, Some(11));
    assert_eq!(tiny.len(), 10);
    assert!(!tiny.iter().any(|l| text(l).contains(":c1")));
}
