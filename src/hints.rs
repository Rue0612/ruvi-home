//! The command hints under the name, like Neovim's intro screen: the
//! commands the config lists (`hints`) that Ruvi says the user can type
//! (`home/show`, Ruvi decision 0024), each with its description. A plugin's
//! command, like `:harness`, so shows only when that plugin is installed.

use ruvi_plugin_sdk::protocol::{HomeCommand, HomeShowParams, Span, Style};
use serde::Deserialize;

use crate::width::{display_width, truncate_to_width};

/// What the user types before a command.
const PROMPT: &str = ":";
/// Columns between the command column and the descriptions.
const GAP: usize = 2;
/// Safe fallback maximum column width when Ruvi omits viewport `cols`.
pub const DEFAULT_MAX_WIDTH: usize = 76;

/// One Normal-mode keybinding Ruvi lists in `home/show`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Keymap {
    pub action: String,
    pub keys: String,
    #[serde(default)]
    pub desc: String,
}

/// `home/show`'s params, extending [`HomeShowParams`] with optional `keymaps`.
/// An older Ruvi sends `{}`: no commands, no keymaps, no hints.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShowParams {
    #[serde(flatten)]
    pub base: HomeShowParams,
    #[serde(default)]
    pub keymaps: Vec<Keymap>,
}

/// The hints as rows of one block, every row the same width.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hints {
    pub rows: Vec<Vec<Span>>,
    pub width: usize,
}

impl Hints {
    /// The keybindings and commands of `wanted` that are in `keymaps` or
    /// `commands`, in `wanted`'s order: keybindings (without `:`) and Ex
    /// commands (with `:`) in `key_style`, descriptions in `text_style`,
    /// aligned in columns and capped to `max_width` terminal columns.
    #[must_use]
    pub fn new(
        wanted: &[String],
        commands: &[HomeCommand],
        keymaps: &[Keymap],
        key_style: Style,
        text_style: Style,
        max_width: usize,
    ) -> Self {
        if max_width == 0 {
            return Self::default();
        }
        let found: Vec<(String, &str)> = wanted
            .iter()
            .filter_map(|name| {
                if let Some(keymap) = keymaps.iter().find(|k| &k.action == name) {
                    let key = truncate_to_width(&keymap.keys, max_width);
                    Some((key, keymap.desc.as_str()))
                } else {
                    let command = find(commands, name)?;
                    let key = truncate_to_width(&format!("{PROMPT}{}", command.name), max_width);
                    Some((key, command.desc.as_str()))
                }
            })
            .collect();
        if found.is_empty() {
            return Self::default();
        }
        let key_width = found
            .iter()
            .map(|(key, _)| display_width(key))
            .max()
            .unwrap_or(0);
        let desc_budget = max_width.saturating_sub(key_width + GAP);
        if desc_budget == 0 {
            let rows = found
                .into_iter()
                .map(|(key, _)| {
                    let after = key_width - display_width(&key);
                    let mut row = vec![span(key, key_style)];
                    if after > 0 {
                        row.push(span(" ".repeat(after), text_style));
                    }
                    row
                })
                .collect();
            return Self {
                rows,
                width: key_width,
            };
        }
        let formatted: Vec<(String, String)> = found
            .into_iter()
            .map(|(key, desc)| (key, truncate_to_width(desc, desc_budget)))
            .collect();
        let width = formatted
            .iter()
            .map(|(_, desc)| key_width + GAP + display_width(desc))
            .max()
            .unwrap_or(0);
        let rows = formatted
            .into_iter()
            .map(|(key, desc)| {
                // Spaces after the command line the descriptions up; spaces
                // after the description give every row the block's width.
                let before = key_width + GAP - display_width(&key);
                let after = width - key_width - GAP - display_width(&desc);
                let text = format!("{}{desc}{}", " ".repeat(before), " ".repeat(after));
                vec![span(key, key_style), span(text, text_style)]
            })
            .collect();
        Self { rows, width }
    }

    /// Whether there is nothing to show.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

/// The command `name` means: Ruvi runs commands typed in any case (its
/// decision 0055), so the config may write them in any. An exact name wins.
fn find<'a>(commands: &'a [HomeCommand], name: &str) -> Option<&'a HomeCommand> {
    commands
        .iter()
        .find(|c| c.name == name)
        .or_else(|| commands.iter().find(|c| c.name.eq_ignore_ascii_case(name)))
}

fn span(text: String, style: Style) -> Span {
    Span {
        text,
        style,
        bg: None,
    }
}

#[cfg(test)]
#[path = "hints_tests.rs"]
mod tests;
