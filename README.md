# ruvi-home

[![CI](https://img.shields.io/github/actions/workflow/status/Rue0612/ruvi-home/ci.yml?branch=main&style=flat-square&label=CI)](https://github.com/Rue0612/ruvi-home/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Rue0612/ruvi-home?style=flat-square&label=Release)](https://github.com/Rue0612/ruvi-home/releases)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square)](./Cargo.toml)
[![GitHub Sponsors](https://img.shields.io/github/sponsors/Rue0612?style=flat-square&logo=githubsponsors&logoColor=white&color=ea4aaa&label=Sponsor)](https://github.com/sponsors/Rue0612)

The **start screen** of the [Ruvi](https://github.com/Rue0612/ruvi) editor: the ruvi icon in half-blocks, the name typed under it and a short tagline, shown when Ruvi starts without a file. It is a plain Ruvi plugin, so you can swap it for another home or turn it off.

> **Early stage:** like Ruvi itself, ruvi-home is under active development — expect rough edges and breaking changes.

![Demo GIF: Ruvi starts without a file, the cursor blinks, ruvi is typed under the big r and cursor, the tagline types made by rue, made with rust and made with love, the cursor stays lit with its V; pressing i opens the empty buffer and the home goes away](./docs/demo.gif)

*Recorded from a real run of Ruvi and this plugin in a terminal (tmux), with the default timings.*

## Why ruvi-home?

- **Never slows Ruvi down:** Ruvi draws its first frame before any plugin starts; the home is painted right after ([decision 0019](https://github.com/Rue0612/ruvi/blob/main/docs/decisions/0019-home-screen-is-a-plugin.md)).
- **0% CPU when idle:** the cursor blinks a few times and then stays lit, so once the animation ends the plugin sends nothing.
- **Gets out of your way:** it never takes the keyboard. Open a file, type or enter Insert mode and the home is gone.
- **Your theme's colors:** the icon uses the theme's `plugin_brand_fg` and `plugin_brand_dark_fg`, the text uses the editor's text color and the tagline a theme style of your choice. The plugin never picks a color itself.
- **Nothing to build:** Ruvi installs a prebuilt executable from the GitHub release and checks its SHA-256 against `packages.lock` ([decision 0014](https://github.com/Rue0612/ruvi/blob/main/docs/decisions/0014-plugins-ship-prebuilt-executables.md)).

## Install

A fresh Ruvi already ships this in its `config.toml`, so there is nothing to
do. To add it to a `config.toml` you already have:

```toml
home = "ruvi-home"

[plugin.ruvi-home]
url     = "https://github.com/Rue0612/ruvi-home"
version = "0.1"
allow   = ["ui"]
```

Then run `ruvi --sync` (or install it from `:Packages`). Ruvi downloads the
prebuilt executable for your platform from the release, checks its SHA-256
and records it in `packages.lock`; you do not need Rust.

To turn the home off, set `home = ""`. To use another home, set `home` to
that plugin's name (`:help home` in Ruvi).

## Settings

Every setting is optional and goes in the plugin's `config` table. The
defaults are the timings of the ruvi brand guide:

```toml
[plugin.ruvi-home]
url     = "https://github.com/Rue0612/ruvi-home"
version = "0.1"
allow   = ["ui"]

[plugin.ruvi-home.config]
type_ms          = 140      # per letter of "ruvi"
blink_ms         = 600      # the cursor is lit, then dark, this long in each blink (GTK's pace)
start_ms         = 300      # the cursor's last pause before "ruvi" is typed
blinks           = 3        # blinks with the V before the cursor stays lit (0 to 20)
tagline          = true     # false hides the tagline
tagline_type_ms  = 90       # per letter typed
tagline_erase_ms = 45       # per letter erased
tagline_hold_ms  = 900      # a finished phrase stays this long before it is erased
tagline_style    = "muted"  # a view style; the theme gives its color
hints            = ["help", "Packages", "Harness", "q"]  # command hints; [] turns them off
hint_key_style   = "key"    # style of the commands (`:help`)
hint_style       = "muted"  # style of their descriptions
```

`hints` lists up to 10 commands, without the `:`. A hint shows only when
Ruvi says the command exists, so `:Harness` shows only when `ruvi-harness`
is installed; its description is the one `:` completion shows.

Times are milliseconds, from 1 to 10000. The styles are each one of `normal`,
`title`, `muted`, `accent`, `key`, `ok`, `warn`, `error`, `info`, `brand` or
`brand-dark` (`:help plugin-api` in Ruvi). If the table has a mistake, Ruvi
shows a warning once and the plugin uses the defaults.

## How it looks

- **The icon:** the lowercase r and Ruvi's block cursor, two cells of 8 × 8
  terminal cells drawn in half-blocks (`▀`, `▄`, `█`). Before the r is typed,
  the big cursor sits where the r will go; the big r shows up with the small
  one.
- **The name:** `ruvi`, ordinary one-cell text, typed letter by letter, with
  a plain block cursor after it. Both cursors end on the right.
- **The blink:** the first blink is the terminal's plain block; from the
  second on, the big cursor shows the V facet at its foot in the darker brand
  color. After `blinks` blinks it stays lit. A one-cell cursor cannot show
  the V, so the small cursor stays a plain block.
- **The tagline:** types `made by rue`, erases back to `made `, types
  `with rust`, erases back to `made with `, types `love`, and stops there.
- **The hints:** once the cursor stops blinking, a few commands show under
  the tagline, like Neovim's intro: `:help`, `:Packages`, `:Harness` (when
  installed) and `:q`, each with what it does.

The home needs 16 columns and 12 rows (10 without the tagline), plus one
row and one more per hint, as wide as the widest hint (about 35 columns and
16 rows with the default hints and no `ruvi-harness`); in a smaller window
Ruvi does not draw it.

## Platforms

Releases ship executables for Linux (x86_64 and aarch64, static) and macOS
(Apple silicon and Intel).

## Development

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
RUSTDOCFLAGS="-D warnings" cargo doc --no-deps --locked --document-private-items
cargo test --locked
cargo deny --locked check
```

`tests/binary.rs` runs the real binary, driven by a fake Ruvi over stdio.

To try a change in Ruvi, pin the plugin to a commit with `rev = "<full
hash>"` instead of `version`: Ruvi then installs the source only, and you
build it in place with `cargo build --release --locked` in
`~/.local/share/ruvi/plugins/ruvi-home/source` (`:help plugin-release`).

## Releasing

Bump `version` in both `Cargo.toml` and `ruvi-plugin.toml`, merge, then push a
signed tag such as `v0.2.0`. `.github/workflows/release.yml` runs the full CI,
builds the four executables listed in `[release.assets]`, checks that the
tag matches both versions and that every listed asset was built, and
publishes them with `SHA256SUMS` on the GitHub release.

### Release profile & binary size

`ruvi-home` keeps its dependency graph minimal (`serde` and `serde_json` only;
11 locked external crates, 0 duplicates) and compiles release assets with a
size-focused `[profile.release]` (`lto = "fat"`, `codegen-units = 1`,
`opt-level = "z"`, `panic = "abort"`, `strip = "symbols"`):

- **`lto = "fat"`, `codegen-units = 1`, `strip = "symbols"`:** maximize
  cross-crate dead-code elimination and strip symbol tables from shipped
  executables.
- **`opt-level = "z"`:** minimizes code size without affecting user-visible
  responsiveness, because animation frames are precomputed once on `home/show`
  and drawn on timer intervals.
- **`panic = "abort"`:** drops unwinding tables; safe because `ruvi-home` has
  **zero production `impl Drop` implementations** and owns no terminal or
  external resources that rely on stack unwinding (Ruvi owns the terminal).
  Revisit this setting if a production `Drop` guard is ever introduced.

## Transparency & Sponsorship

ruvi-home is built with the same rules as Ruvi: `unsafe` forbidden, files
under 500 lines, `clippy::pedantic` and tests against the real binary. If it
saves you time, consider supporting development via
**[GitHub Sponsors](https://github.com/sponsors/Rue0612)**.

## License

Licensed under either of [Apache License, Version 2.0](LICENSE-APACHE) or
[MIT license](LICENSE-MIT), at your option.
