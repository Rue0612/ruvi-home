//! The plugin's settings, from its `[plugin.ruvi-home.config]` table in Ruvi's
//! `config.toml`. Every key is optional; the defaults are the brand guide's
//! timings.

use ruvi_plugin_sdk::protocol::Style;
use serde::Deserialize;
use serde_json::Value;

/// Where these settings live in Ruvi's `config.toml`, as error messages name it.
const CONFIG_TABLE: &str = "plugin.ruvi-home.config";
/// Shortest and longest accepted time, in milliseconds.
const MIN_MS: u64 = 1;
/// Shortest accepted blink half-cycle, in milliseconds (< 3 Hz flash rate).
const MIN_BLINK_MS: u64 = 167;
const MAX_MS: u64 = 10_000;
/// Most blinks with the V before the cursor stays lit.
const MAX_BLINKS: u32 = 20;
/// Most command hints, so the home stays small enough to be drawn.
const MAX_HINTS: usize = 10;

/// Styles a tagline may use: the view styles of Ruvi's plugin API, each one a
/// key of the active theme (`:help plugin-api`).
pub const STYLES: &[&str] = &[
    "normal",
    "title",
    "muted",
    "accent",
    "key",
    "ok",
    "warn",
    "error",
    "info",
    "brand",
    "brand-dark",
];

/// Timings and switches of the start screen.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    /// Time per letter while the name `ruvi` is typed.
    pub type_ms: u64,
    /// How long the cursor stays lit, and then dark, in one blink.
    pub blink_ms: u64,
    /// How long the cursor stays lit just before the name is typed.
    pub start_ms: u64,
    /// Blinks with the V after the first plain blink; then the cursor stays
    /// lit, so an idle Ruvi uses no CPU.
    pub blinks: u32,
    /// Shows the tagline (`made by rue` ... `made with love`).
    pub tagline: bool,
    /// Time per letter while the tagline is typed.
    pub tagline_type_ms: u64,
    /// Time per letter while the tagline is erased.
    pub tagline_erase_ms: u64,
    /// How long a finished phrase stays before it is erased.
    pub tagline_hold_ms: u64,
    /// View style of the tagline; its color comes from the theme.
    pub tagline_style: String,
    /// Keybinding actions and Ex commands (without `:`) shown as hints under
    /// the name. Only those Ruvi says exist show, so disabled keymaps and
    /// uninstalled plugin commands are omitted. `[]` turns the hints off.
    pub hints: Vec<String>,
    /// View style of the hinted keybindings and commands (`<Space>sf`, `:help`).
    pub hint_key_style: String,
    /// View style of the hints' descriptions.
    pub hint_style: String,
    /// Plays the startup animation; `false` shows the finished screen at once.
    pub animate: bool,
    /// Skips the animation and shows the finished screen right away.
    pub reduced_motion: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            type_ms: 140,
            // GTK's cursor blink, lit and then dark.
            blink_ms: 600,
            start_ms: 300,
            blinks: 1,
            tagline: true,
            tagline_type_ms: 55,
            tagline_erase_ms: 30,
            tagline_hold_ms: 400,
            tagline_style: "muted".to_owned(),
            hints: [
                "picker.files",
                "picker.grep",
                "file_tree.toggle",
                "edit",
                "help",
                "Packages",
                "Harness",
                "Mcp",
                "q",
            ]
            .map(str::to_owned)
            .to_vec(),
            hint_key_style: "key".to_owned(),
            hint_style: "muted".to_owned(),
            animate: true,
            reduced_motion: false,
        }
    }
}

impl Config {
    /// Reads the `config` object Ruvi sends in `initialize`. A bad table
    /// gives the defaults and a message for the user.
    #[must_use]
    pub fn from_value(value: &Value) -> (Self, Option<String>) {
        match Self::deserialize(value)
            .map_err(|err| err.to_string())
            .and_then(Self::checked)
        {
            Ok(config) => (config, None),
            Err(err) => (
                Self::default(),
                Some(format!("bad [{CONFIG_TABLE}]: {err}; using the defaults")),
            ),
        }
    }

    fn checked(self) -> Result<Self, String> {
        let times = [
            ("type_ms", self.type_ms),
            ("start_ms", self.start_ms),
            ("tagline_type_ms", self.tagline_type_ms),
            ("tagline_erase_ms", self.tagline_erase_ms),
            ("tagline_hold_ms", self.tagline_hold_ms),
        ];
        for (key, ms) in times {
            if !(MIN_MS..=MAX_MS).contains(&ms) {
                return Err(format!("{key} must be {MIN_MS} to {MAX_MS}"));
            }
        }
        if !(MIN_BLINK_MS..=MAX_MS).contains(&self.blink_ms) {
            return Err(format!("blink_ms must be {MIN_BLINK_MS} to {MAX_MS}"));
        }
        if self.blinks > MAX_BLINKS {
            return Err(format!("blinks must be 0 to {MAX_BLINKS}"));
        }
        if self.hints.len() > MAX_HINTS {
            return Err(format!("hints may list at most {MAX_HINTS} commands"));
        }
        let styles = [
            ("tagline_style", &self.tagline_style),
            ("hint_key_style", &self.hint_key_style),
            ("hint_style", &self.hint_style),
        ];
        for (key, style) in styles {
            if !STYLES.contains(&style.as_str()) {
                return Err(format!("{key} must be one of {}", STYLES.join(", ")));
            }
        }
        Ok(self)
    }

    /// The canonical [`Style`] named `name`, or `fallback` when it is not
    /// one (never, once [`Config::from_value`] checked it).
    #[must_use]
    pub fn style(name: &str, fallback: Style) -> Style {
        match name {
            "normal" => Style::Normal,
            "title" => Style::Title,
            "muted" => Style::Muted,
            "accent" => Style::Accent,
            "key" => Style::Key,
            "ok" => Style::Ok,
            "warn" => Style::Warn,
            "error" => Style::Error,
            "info" => Style::Info,
            "brand" => Style::Brand,
            "brand-dark" => Style::BrandDark,
            _ => fallback,
        }
    }
}

#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;
