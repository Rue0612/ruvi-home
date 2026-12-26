//! Picking and laying out the command hints.

use super::*;

fn commands() -> Vec<HomeCommand> {
    [
        ("help", "Open the help"),
        ("q", "Close the window or quit"),
        ("Harness", "Agents"),
    ]
    .iter()
    .map(|(name, desc)| HomeCommand {
        name: (*name).to_owned(),
        desc: (*desc).to_owned(),
    })
    .collect()
}

fn wanted(names: &[&str]) -> Vec<String> {
    names.iter().map(|n| (*n).to_owned()).collect()
}

fn text(row: &[Span]) -> String {
    row.iter().map(|s| s.text.as_str()).collect()
}

#[test]
fn only_listed_commands_that_ruvi_knows_show_in_the_config_order() {
    // `Packages` is not in Ruvi's list here, so it is skipped: a plugin's
    // command shows only when that plugin is installed.
    let hints = Hints::new(
        &wanted(&["q", "Packages", "help"]),
        &commands(),
        &[],
        Style::Key,
        Style::Muted,
        DEFAULT_MAX_WIDTH,
    );
    let keys: Vec<&str> = hints.rows.iter().map(|r| r[0].text.as_str()).collect();
    assert_eq!(keys, [":q", ":help"]);
}

#[test]
fn descriptions_line_up_and_every_row_has_the_block_width() {
    let hints = Hints::new(
        &wanted(&["help", "q"]),
        &commands(),
        &[],
        Style::Key,
        Style::Muted,
        DEFAULT_MAX_WIDTH,
    );
    let rows: Vec<String> = hints.rows.iter().map(|r| text(r)).collect();
    assert_eq!(rows[0], ":help  Open the help           ");
    assert_eq!(rows[1], ":q     Close the window or quit");
    assert!(rows.iter().all(|r| display_width(r) == hints.width));
    assert_eq!(
        (hints.rows[0][0].style, hints.rows[0][1].style),
        (Style::Key, Style::Muted)
    );
}

#[test]
fn no_commands_from_ruvi_means_no_hints() {
    // An older Ruvi sends `home/show` with `{}`.
    let params: ShowParams = serde_json::from_value(serde_json::json!({})).unwrap();
    assert_eq!((params.base.cols, params.base.rows), (None, None));
    assert_eq!(params.keymaps, []);
    let hints = Hints::new(
        &wanted(&["help"]),
        &params.base.commands,
        &params.keymaps,
        Style::Key,
        Style::Muted,
        DEFAULT_MAX_WIDTH,
    );
    assert_eq!(hints, Hints::default());
}

#[test]
fn long_descriptions_truncate_with_ellipsis_to_fit_max_width() {
    let long_desc = "x".repeat(150);
    let commands = vec![
        HomeCommand {
            name: "Packages".to_owned(),
            desc: "Manage packages".to_owned(),
        },
        HomeCommand {
            name: "Harness".to_owned(),
            desc: long_desc,
        },
    ];
    let hints = Hints::new(
        &wanted(&["Packages", "Harness"]),
        &commands,
        &[],
        Style::Key,
        Style::Muted,
        80,
    );
    assert!(hints.width <= 80, "width was {}", hints.width);
    let rows: Vec<String> = hints.rows.iter().map(|r| text(r)).collect();
    assert!(rows[1].trim_end().ends_with('…'), "row was {:?}", rows[1]);
    assert!(rows.iter().all(|r| display_width(r) == hints.width));
}

#[test]
fn wide_cjk_emoji_and_combining_marks_measure_by_display_width() {
    let commands = vec![
        HomeCommand {
            name: "help".to_owned(),
            desc: "🚀 日本語テスト 한글 ＡＢＣ café\u{0301} extra words here".to_owned(),
        },
        HomeCommand {
            name: "q".to_owned(),
            desc: "Quit".to_owned(),
        },
    ];
    let hints = Hints::new(
        &wanted(&["help", "q"]),
        &commands,
        &[],
        Style::Key,
        Style::Muted,
        24,
    );
    assert!(hints.width <= 24, "width was {}", hints.width);
    let rows: Vec<String> = hints.rows.iter().map(|r| text(r)).collect();
    assert!(rows[0].trim_end().ends_with('…'), "row was {:?}", rows[0]);
    for row in &rows {
        assert_eq!(display_width(row), hints.width, "misaligned row: {row:?}");
    }
}

#[test]
fn very_narrow_viewports_never_exceed_max_width() {
    let hints = Hints::new(
        &wanted(&["help", "q"]),
        &commands(),
        &[],
        Style::Key,
        Style::Muted,
        6,
    );
    assert!(hints.width <= 6);
    for row in &hints.rows {
        assert_eq!(display_width(&text(row)), hints.width);
    }
    let zero = Hints::new(
        &wanted(&["help"]),
        &commands(),
        &[],
        Style::Key,
        Style::Muted,
        0,
    );
    assert_eq!(zero, Hints::default());
}

#[test]
fn keymaps_render_without_colon_aligned_with_ex_commands() {
    let keymaps = vec![
        Keymap {
            action: "picker.files".to_owned(),
            keys: "<Space>sf".to_owned(),
            desc: "[S]earch [F]iles".to_owned(),
        },
        Keymap {
            action: "file_tree.toggle".to_owned(),
            keys: "\\".to_owned(),
            desc: "Toggle file tree".to_owned(),
        },
    ];
    let mut cmds = commands();
    cmds.push(HomeCommand {
        name: "edit".to_owned(),
        desc: "Edit a file".to_owned(),
    });
    let hints = Hints::new(
        &wanted(&[
            "picker.files",
            "picker.grep",
            "file_tree.toggle",
            "edit",
            "help",
            "q",
        ]),
        &cmds,
        &keymaps,
        Style::Key,
        Style::Muted,
        DEFAULT_MAX_WIDTH,
    );
    let rows: Vec<String> = hints.rows.iter().map(|r| text(r)).collect();
    assert_eq!(
        rows,
        [
            "<Space>sf  [S]earch [F]iles        ",
            "\\          Toggle file tree        ",
            ":edit      Edit a file             ",
            ":help      Open the help           ",
            ":q         Close the window or quit",
        ]
    );
    assert!(rows.iter().all(|r| display_width(r) == hints.width));
    assert_eq!(hints.rows[0][0].text, "<Space>sf");
    assert_eq!(hints.rows[1][0].text, "\\");
    assert_eq!(hints.rows[2][0].text, ":edit");
}

#[test]
fn older_host_without_keymaps_falls_back_to_ex_commands() {
    let params: ShowParams = serde_json::from_value(serde_json::json!({
        "commands": [
            { "name": "edit", "desc": "Edit a file" },
            { "name": "help", "desc": "Open the help" },
            { "name": "q", "desc": "Quit" }
        ]
    }))
    .unwrap();
    assert_eq!(params.keymaps, []);
    let hints = Hints::new(
        &wanted(&["picker.files", "file_tree.toggle", "edit", "help", "q"]),
        &params.base.commands,
        &params.keymaps,
        Style::Key,
        Style::Muted,
        DEFAULT_MAX_WIDTH,
    );
    let keys: Vec<&str> = hints.rows.iter().map(|r| r[0].text.as_str()).collect();
    assert_eq!(keys, [":edit", ":help", ":q"]);
}

#[test]
fn a_hint_finds_its_command_in_any_case_and_shows_ruvis_spelling() {
    let commands = [HomeCommand {
        name: "harness".to_owned(),
        desc: "Agents".to_owned(),
    }];
    let hints = Hints::new(
        &["Harness".to_owned()],
        &commands,
        &[],
        Style::Accent,
        Style::Normal,
        DEFAULT_MAX_WIDTH,
    );
    assert_eq!(hints.rows[0][0].text, ":harness");
}
