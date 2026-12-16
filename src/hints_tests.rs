//! Picking and laying out the command hints.

use super::*;

fn commands() -> Vec<Command> {
    [
        ("help", "Open the help"),
        ("q", "Close the window or quit"),
        ("Harness", "Agents"),
    ]
    .iter()
    .map(|(name, desc)| Command {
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
        "key",
        "muted",
    );
    let keys: Vec<&str> = hints.rows.iter().map(|r| r[0].text.as_str()).collect();
    assert_eq!(keys, [":q", ":help"]);
}

#[test]
fn descriptions_line_up_and_every_row_has_the_block_width() {
    let hints = Hints::new(&wanted(&["help", "q"]), &commands(), "key", "muted");
    let rows: Vec<String> = hints.rows.iter().map(|r| text(r)).collect();
    assert_eq!(rows[0], ":help  Open the help           ");
    assert_eq!(rows[1], ":q     Close the window or quit");
    assert!(rows.iter().all(|r| r.chars().count() == hints.width));
    assert_eq!(
        (hints.rows[0][0].style, hints.rows[0][1].style),
        ("key", "muted")
    );
}

#[test]
fn no_commands_from_ruvi_means_no_hints() {
    // An older Ruvi sends `home/show` with `{}`.
    let params: ShowParams = serde_json::from_value(serde_json::json!({})).unwrap();
    let hints = Hints::new(&wanted(&["help"]), &params.commands, "key", "muted");
    assert!(hints.is_empty());
    assert_eq!(hints.width, 0);
}
