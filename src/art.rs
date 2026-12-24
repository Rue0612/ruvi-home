//! What the start screen looks like at one moment: the big r and cursor in
//! half-block pixels, the name `ruvi` as plain text with its cursor, and the
//! tagline, then the command hints. Every color is a view style, so the
//! theme picks the real colors.

use serde::Serialize;

use crate::hints::Hints;

/// One big cell of the icon: terminal columns, and pixels down (two per row).
const BIG_COLS: usize = 8;
const BIG_PIXELS: usize = 16;
/// The icon is two big cells side by side: the r, then the cursor.
const ICON_COLS: usize = 2 * BIG_COLS;
const ICON_ROWS: usize = BIG_PIXELS / 2;

/// The brand guide's r on the icon grid ('#': text color).
const R_GLYPH: [&str; BIG_PIXELS] = [
    "........", "........", "........", "........", "........", "........", ".######.", ".##..##.",
    ".##...#.", ".##.....", ".##.....", ".##.....", "........", "........", "........", "........",
];
/// The cursor's foot: the V facet in the dark brand color ('d'); every other
/// pixel of the cursor is the brand color.
const V_FOOT: [&str; 4] = ["d......d", "dd....dd", "ddd..ddd", "dddddddd"];

/// The name, typed letter by letter under the icon.
pub const NAME: &str = "ruvi";
/// Columns before the name: the name (not its cursor) sits under the icon's
/// middle, like the brand guide's start screen.
const NAME_LEFT: usize = (ICON_COLS - NAME.len()) / 2;
/// Columns before the tagline: its longest phrase is centered under the icon.
const TAGLINE_LEFT: usize = 1;

const FULL: &str = "█";
const UPPER: &str = "▀";
const LOWER: &str = "▄";

/// How the cursor looks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cursor {
    /// Dark: the blink's off half.
    Hidden,
    /// The terminal's plain block.
    Plain,
    /// Ruvi's cursor, with the V facet at its foot. A one-cell cursor cannot
    /// show the V, so the small cursor under the icon stays a plain block.
    Faceted,
}

/// The start screen at one moment.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Screen {
    /// Letters of [`NAME`] typed so far.
    pub typed: usize,
    pub cursor: Cursor,
    /// The tagline as it reads now, or `None` when it is turned off.
    pub tagline: Option<String>,
    /// The command hints are showing (they come once the cursor stops
    /// blinking).
    pub hints: bool,
}

/// One span of a view line (`:help plugin-api`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Span {
    pub text: String,
    pub style: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bg: Option<&'static str>,
}

/// A pixel of the icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Px {
    Background,
    Text,
    Brand,
    BrandDark,
}

impl Px {
    const fn style(self) -> &'static str {
        match self {
            Self::Background | Self::Text => "normal",
            Self::Brand => "brand",
            Self::BrandDark => "brand-dark",
        }
    }
}

/// Rows taken by the core brand mark: the icon, a blank line, and the name.
const CORE_ROWS: usize = ICON_ROWS + 2;
/// Rows added by the tagline: a blank line and the tagline itself.
const TAGLINE_ROWS: usize = 2;

impl Screen {
    /// The view's lines, every frame the same height and width so nothing
    /// moves: Ruvi centers the block by its widest line, so hidden hints
    /// are rows of spaces as wide as the shown ones.
    ///
    /// When `max_rows` cannot fit every section, the tagline is omitted first
    /// and then the hints so the icon and name remain visible.
    #[must_use]
    pub fn lines(
        &self,
        tagline_style: &'static str,
        hints: &Hints,
        max_rows: Option<usize>,
    ) -> Vec<Vec<Span>> {
        let (show_tagline, show_hints) =
            fit_sections(self.tagline.is_some(), hints.rows.len(), max_rows);
        let hints_width = if show_hints { hints.width } else { 0 };
        let icon_left = hints_width.saturating_sub(ICON_COLS) / 2;
        let hints_left = ICON_COLS.saturating_sub(hints_width) / 2;
        let pixels = self.icon_pixels();
        let mut lines: Vec<Vec<Span>> = (0..ICON_ROWS)
            .map(|row| half_blocks(&pixels[2 * row], &pixels[2 * row + 1]))
            .collect();
        lines.push(Vec::new());
        lines.push(self.name_line());
        if show_tagline && let Some(tagline) = &self.tagline {
            lines.push(Vec::new());
            lines.push(vec![span(
                format!("{}{tagline}", " ".repeat(TAGLINE_LEFT)),
                tagline_style,
                None,
            )]);
        }
        for line in &mut lines {
            indent(line, icon_left);
        }
        if show_hints {
            lines.push(Vec::new());
            for row in &hints.rows {
                let mut line = if self.hints {
                    row.clone()
                } else {
                    vec![span(" ".repeat(hints.width), "normal", None)]
                };
                indent(&mut line, hints_left);
                lines.push(line);
            }
        }
        lines
    }

    /// The icon follows the name: before the r is typed, the big cursor sits
    /// where the r will go; the big r shows up with the small one.
    fn icon_pixels(&self) -> Vec<[Px; ICON_COLS]> {
        let mut pixels = vec![[Px::Background; ICON_COLS]; BIG_PIXELS];
        let cursor_at = if self.typed == 0 {
            0
        } else {
            paint(&mut pixels, 0, &R_GLYPH);
            BIG_COLS
        };
        if self.cursor != Cursor::Hidden {
            for row in &mut pixels {
                row[cursor_at..cursor_at + BIG_COLS].fill(Px::Brand);
            }
        }
        if self.cursor == Cursor::Faceted {
            paint(&mut pixels[BIG_PIXELS - V_FOOT.len()..], cursor_at, &V_FOOT);
        }
        pixels
    }

    fn name_line(&self) -> Vec<Span> {
        let mut line = vec![span(
            format!("{}{}", " ".repeat(NAME_LEFT), &NAME[..self.typed]),
            "normal",
            None,
        )];
        if self.cursor != Cursor::Hidden {
            line.push(span(FULL.to_owned(), Px::Brand.style(), None));
        }
        line
    }
}

/// Chooses which optional sections (`tagline`, `hints`) fit inside `max_rows`:
/// omit the tagline first, then the hints, so the icon and name stay visible.
const fn fit_sections(
    has_tagline: bool,
    hint_count: usize,
    max_rows: Option<usize>,
) -> (bool, bool) {
    let has_hints = hint_count > 0;
    let Some(limit) = max_rows else {
        return (has_tagline, has_hints);
    };
    let tagline_rows = if has_tagline { TAGLINE_ROWS } else { 0 };
    let hints_rows = if has_hints { 1 + hint_count } else { 0 };
    if CORE_ROWS + tagline_rows + hints_rows <= limit {
        (has_tagline, has_hints)
    } else if has_hints && CORE_ROWS + hints_rows <= limit {
        (false, true)
    } else {
        (false, false)
    }
}

/// Moves `line` right by `columns` (an empty line stays empty).
fn indent(line: &mut Vec<Span>, columns: usize) {
    if columns > 0 && !line.is_empty() {
        line.insert(0, span(" ".repeat(columns), "normal", None));
    }
}

/// Paints `art` (`#` text, `d` dark brand, anything else left as it is) on
/// `pixels` from column `left`.
fn paint(pixels: &mut [[Px; ICON_COLS]], left: usize, art: &[&str]) {
    for (row, art_row) in pixels.iter_mut().zip(art) {
        for (col, mark) in art_row.chars().enumerate() {
            let px = match mark {
                '#' => Px::Text,
                'd' => Px::BrandDark,
                _ => continue,
            };
            row[left + col] = px;
        }
    }
}

/// Two pixel rows as one row of terminal cells, with neighbours of the same
/// colors merged into one span.
fn half_blocks(top: &[Px], bottom: &[Px]) -> Vec<Span> {
    let mut line: Vec<Span> = Vec::new();
    for (&up, &down) in top.iter().zip(bottom) {
        let cell = match (up, down) {
            (Px::Background, Px::Background) => span(" ".to_owned(), "normal", None),
            (up, down) if up == down => span(FULL.to_owned(), up.style(), None),
            (up, Px::Background) => span(UPPER.to_owned(), up.style(), None),
            (Px::Background, down) => span(LOWER.to_owned(), down.style(), None),
            (up, down) => span(UPPER.to_owned(), up.style(), Some(down.style())),
        };
        match line.last_mut() {
            Some(last) if last.style == cell.style && last.bg == cell.bg => {
                last.text.push_str(&cell.text);
            }
            _ => line.push(cell),
        }
    }
    line
}

fn span(text: String, style: &'static str, bg: Option<&'static str>) -> Span {
    Span { text, style, bg }
}

#[cfg(test)]
#[path = "art_tests.rs"]
mod tests;
