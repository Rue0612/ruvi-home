//! The command hints under the name, like Neovim's intro screen: the
//! commands the config lists (`hints`) that Ruvi says the user can type
//! (`home/show`, Ruvi decision 0024), each with its description. A plugin's
//! command, like `:Harness`, so shows only when that plugin is installed.

use serde::Deserialize;

use crate::art::Span;

/// What the user types before a command.
const PROMPT: &str = ":";
/// Columns between the command column and the descriptions.
const GAP: usize = 2;

/// One command Ruvi lists in `home/show`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Command {
    pub name: String,
    #[serde(default)]
    pub desc: String,
}

/// `home/show`'s params. An older Ruvi sends `{}`: no commands, no hints.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct ShowParams {
    #[serde(default)]
    pub commands: Vec<Command>,
}

/// The hints as rows of one block, every row the same width.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hints {
    pub rows: Vec<Vec<Span>>,
    pub width: usize,
}

impl Hints {
    /// The commands of `wanted` that are in `commands`, in `wanted`'s order:
    /// the command in `key_style`, its description in `text_style`.
    #[must_use]
    pub fn new(
        wanted: &[String],
        commands: &[Command],
        key_style: &'static str,
        text_style: &'static str,
    ) -> Self {
        let found: Vec<(String, &str)> = wanted
            .iter()
            .filter_map(|name| {
                let command = commands.iter().find(|c| &c.name == name)?;
                Some((format!("{PROMPT}{name}"), command.desc.as_str()))
            })
            .collect();
        let key_width = found.iter().map(|(key, _)| columns(key)).max().unwrap_or(0);
        let width = found
            .iter()
            .map(|(_, desc)| key_width + GAP + columns(desc))
            .max()
            .unwrap_or(0);
        let rows = found
            .into_iter()
            .map(|(key, desc)| {
                // Spaces after the command line the descriptions up; spaces
                // after the description give every row the block's width.
                let before = key_width + GAP - columns(&key);
                let after = width - key_width - GAP - columns(desc);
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

fn span(text: String, style: &'static str) -> Span {
    Span {
        text,
        style,
        bg: None,
    }
}

fn columns(text: &str) -> usize {
    text.chars().count()
}

#[cfg(test)]
#[path = "hints_tests.rs"]
mod tests;
