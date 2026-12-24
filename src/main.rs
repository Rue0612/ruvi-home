//! `ruvi-home`: the ruvi start screen, a home plugin for the Ruvi editor.
//!
//! Ruvi starts it when `home = "ruvi-home"` in `config.toml` and Ruvi was
//! started without a file (`:help home`).

mod art;
mod config;
mod framing;
mod hints;
mod plugin;
mod timeline;
mod width;

use std::process::ExitCode;

const USAGE: &str = "\
ruvi-home: the ruvi start screen, drawn when Ruvi starts without a file.

Usage:
  ruvi-home              plugin mode (Ruvi starts this)
  ruvi-home --version | --help
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let code = match args.first().map(String::as_str) {
        None => match plugin::run() {
            Ok(()) => ExitCode::SUCCESS,
            Err(err) => {
                eprintln!("ruvi-home: {err}");
                ExitCode::FAILURE
            }
        },
        Some("--version" | "-V") => {
            println!("ruvi-home {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Some("--help" | "-h") => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Some(other) => {
            eprint!("ruvi-home: unknown argument {other}\n\n{USAGE}");
            ExitCode::FAILURE
        }
    };
    // Exit at once: the thread blocked reading stdin must not keep the
    // process alive.
    std::process::exit(i32::from(code != ExitCode::SUCCESS));
}
