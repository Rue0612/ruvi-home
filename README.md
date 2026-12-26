# ruvi-home

[![CI](https://img.shields.io/github/actions/workflow/status/Rue0612/ruvi-home/ci.yml?branch=main&style=flat-square&label=CI)](https://github.com/Rue0612/ruvi-home/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Rue0612/ruvi-home?style=flat-square&label=Release)](https://github.com/Rue0612/ruvi-home/releases)
[![License: MIT OR Apache-2.0](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue?style=flat-square)](./Cargo.toml)
[![GitHub Sponsors](https://img.shields.io/github/sponsors/Rue0612?style=flat-square&logo=githubsponsors&logoColor=white&color=ea4aaa&label=Sponsor)](https://github.com/sponsors/Rue0612)

The start screen of [Ruvi](https://github.com/Rue0612/ruvi). The cursor blinks, `ruvi` is typed under it, and it's gone the moment you start working.

> **Early stage:** expect rough edges and breaking changes.

![Demo GIF: Ruvi starts without a file, the cursor blinks, ruvi is typed under the big r and cursor, then the tagline; pressing i opens the empty buffer and the home goes away](./docs/demo.gif)

## Why ruvi-home?

The start screen is a plugin, not a part of Ruvi, so it's your choice:

- **Don't want it?** Set `home = ""`, and Ruvi opens on an empty file. Do it if you don't like animations, or want nothing extra running.
- **Want another?** Any plugin that draws a home can be it: put its name in `home`. One day that could be [ruvi-harness](https://github.com/Rue0612/ruvi-harness), opening straight on your agents. It has no home screen yet.
- **Want your own?** Write a plugin that draws one. The steps are in `:help plugin-api`, under "Home screen", and this repository is a working example.

If you keep this one:

- **It doesn't get in the way.** It never takes the keyboard. Type, open a file or enter Insert mode, and it's gone.
- **It stops by itself.** Ruvi draws its first frame before it starts, and once the animation ends it sends nothing.
- **It uses your theme's colors.**

## Install

A new Ruvi already has it. To add it to your own `~/.config/ruvi/config.toml`, then run `ruvi --sync`:

```toml
home = "ruvi-home"

[plugin.ruvi-home]
url     = "https://github.com/Rue0612/ruvi-home"
version = "0.1"
allow   = ["ui"]
```

On macOS, and on Linux with neither Landlock nor bubblewrap, Ruvi has no sandbox for plugins. The home then starts only with `allow_unsandboxed = true` in its table (`:help allow_unsandboxed`).

To remove it, set `home = ""` and delete the `[plugin.ruvi-home]` table, so Ruvi doesn't download it. Releases have binaries for Linux and macOS, x86_64 and aarch64.

## Configuration

Everything is optional. These are the defaults:

```toml
[plugin.ruvi-home.config]
type_ms          = 140      # per letter of "ruvi"
blink_ms         = 600      # lit, then dark, this long in each blink
start_ms         = 300      # the last pause before "ruvi" is typed
blinks           = 1        # blinks before the cursor stays lit, 0 to 20
tagline          = true
tagline_type_ms  = 55       # per letter typed
tagline_erase_ms = 30       # per letter erased
tagline_hold_ms  = 400      # how long a finished phrase stays
tagline_style    = "muted"
hints            = ["picker.files", "picker.grep", "file_tree.toggle", "edit", "help", "Packages", "Harness", "Mcp", "q"]  # up to 10 keymaps or commands, [] for none
hint_key_style   = "key"    # the keybindings and commands
hint_style       = "muted"  # their descriptions
animate          = true     # false opens straight on the final static screen
reduced_motion   = false    # true also skips the animation (or set REDUCED_MOTION=1)
```

- Times go from 1 to 10000 ms.
- Styles: `normal`, `title`, `muted`, `accent`, `key`, `ok`, `warn`, `error`, `info`, `brand` and `brand-dark`. The theme gives their colors.
- A hint shows only if the keybinding or command exists, so `:Harness` needs `ruvi-harness` and `:Mcp` needs `ruvi-mcp`.
- With a mistake in the table, Ruvi warns you once and the defaults are used.
- A short window shows only the first hints that fit.
- In a window too small for it, the home isn't drawn.

## Development

```sh
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo deny --locked check
```

- **Try a change in Ruvi:** use `rev = "<full hash>"` instead of `version`, then run `cargo build --release --locked` in `~/.local/share/ruvi/plugins/ruvi-home/source`.
- **Release:** bump `version` in `Cargo.toml` and `ruvi-plugin.toml`, merge, then push a signed tag like `v0.2.0`.

## Sponsor

Sponsorships pay for the AI and API costs of building Ruvi and its plugins.

[![Sponsor @Rue0612 on GitHub Sponsors](https://img.shields.io/badge/Sponsor-%40Rue0612-ea4aaa?style=for-the-badge&logo=githubsponsors&logoColor=white)](https://github.com/sponsors/Rue0612)

## License

[Apache-2.0](./LICENSE-APACHE) or [MIT](./LICENSE-MIT), at your option.
