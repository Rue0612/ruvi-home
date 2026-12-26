//! The plugin's side of Ruvi's plugin protocol: answer `initialize`, wait for
//! `home/show`, open the home view and play the animation with `ui/update`
//! until it ends or the home goes away.

use std::ffi::OsStr;
use std::io::{self, BufReader, Write};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use ruvi_plugin_sdk::framing::{read_message, write_message};
use serde_json::{Value, json};

use crate::art::Screen;
use crate::config::Config;
use crate::hints::{DEFAULT_MAX_WIDTH, Hints, ShowParams};
use crate::timeline::{Frame, frames};

/// Plugin protocol version this plugin speaks.
pub const PROTOCOL_VERSION: u32 = 1;
/// JSON-RPC error code for a method nobody implements.
const METHOD_NOT_FOUND: i64 = -32601;
/// The home view's id (`:help plugin-api`, "Home screen").
const HOME_VIEW: u64 = 0;
/// Maximum unread JSON-RPC frames buffered between stdin and the main loop.
const MAX_PENDING_RPC_FRAMES: usize = 64;

mod methods {
    pub const INITIALIZE: &str = "initialize";
    pub const INITIALIZED: &str = "initialized";
    pub const SHUTDOWN: &str = "shutdown";
    pub const EXIT: &str = "exit";
    pub const HOME_SHOW: &str = "home/show";
    pub const UI_OPEN: &str = "ui/open";
    pub const UI_UPDATE: &str = "ui/update";
    pub const UI_CLOSED: &str = "ui/closed";
    pub const UI_NOTIFY: &str = "ui/notify";
}

/// The animation being played.
struct Playing {
    frames: Vec<Frame>,
    /// Index of the frame on screen.
    at: usize,
    /// When the next frame is due.
    due: Instant,
}

/// The plugin's state between messages.
struct Plugin<W: Write> {
    out: W,
    next_id: u64,
    config: Config,
    problem: Option<String>,
    playing: Option<Playing>,
    /// The home was shown once; later `home/show` messages update its viewport.
    shown: bool,
    /// The home was closed; ignore any late `home/show` messages.
    closed: bool,
    /// The command hints, from `home/show`.
    hints: Hints,
    /// Available editor area height from `home/show`, when known.
    max_rows: Option<usize>,
    /// The last screen sent to Ruvi, so resizes can re-render immediately.
    current_screen: Option<Screen>,
    /// Reads whether reduced motion is requested by environment variables.
    env_reduced_motion: fn() -> bool,
}

/// Runs the plugin on stdin and stdout until Ruvi says `exit` or closes
/// stdin.
pub fn run() -> io::Result<()> {
    let (sender, inbox) = mpsc::sync_channel(MAX_PENDING_RPC_FRAMES);
    // A thread reads stdin so the main loop can wait for the next frame and
    // for Ruvi's messages at the same time.
    thread::spawn(move || {
        let mut input = BufReader::new(io::stdin().lock());
        while let Ok(Some(message)) = read_message(&mut input) {
            if sender.send(message).is_err() {
                break;
            }
        }
    });
    serve(&inbox, io::stdout().lock())
}

/// The main loop, over any message source and output (the tests use this).
pub fn serve<W: Write>(inbox: &Receiver<Value>, out: W) -> io::Result<()> {
    serve_with(inbox, out, env_reduced_motion)
}

fn serve_with<W: Write>(
    inbox: &Receiver<Value>,
    out: W,
    env_reduced_motion: fn() -> bool,
) -> io::Result<()> {
    let mut plugin = Plugin {
        out,
        next_id: 1,
        config: Config::default(),
        problem: None,
        playing: None,
        shown: false,
        closed: false,
        hints: Hints::default(),
        max_rows: None,
        current_screen: None,
        env_reduced_motion,
    };
    loop {
        let message = match plugin.playing.as_ref().map(|p| p.due) {
            Some(due) => match inbox.recv_timeout(due.saturating_duration_since(Instant::now())) {
                Ok(message) => Some(message),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return Ok(()),
            },
            None => match inbox.recv() {
                Ok(message) => Some(message),
                Err(_) => return Ok(()),
            },
        };
        match message {
            Some(message) => {
                if !plugin.handle(&message)? {
                    return Ok(());
                }
            }
            None => plugin.next_frame()?,
        }
    }
}

impl<W: Write> Plugin<W> {
    /// Handles one message from Ruvi. Answers `false` on `exit`.
    fn handle(&mut self, message: &Value) -> io::Result<bool> {
        let id = message.get("id").cloned();
        let Some(method) = message.get("method").and_then(Value::as_str) else {
            // An answer to one of our calls: a failed `ui/open` or
            // `ui/update` means the home is gone, so stop drawing.
            if message.get("error").is_some() {
                self.playing = None;
                self.closed = true;
            }
            return Ok(true);
        };
        let params = message.get("params").cloned().unwrap_or(Value::Null);
        match method {
            methods::INITIALIZE => {
                let config = params.get("config").cloned().unwrap_or_else(|| json!({}));
                (self.config, self.problem) = Config::from_value(&config);
                self.answer(id, &json!({ "protocolVersion": PROTOCOL_VERSION }))?;
            }
            methods::INITIALIZED => {
                if let Some(problem) = self.problem.take() {
                    self.call(
                        methods::UI_NOTIFY,
                        &json!({ "message": problem, "level": "warn" }),
                    )?;
                }
            }
            methods::HOME_SHOW => {
                let params: ShowParams = serde_json::from_value(params).unwrap_or_default();
                self.show(&params)?;
            }
            methods::UI_CLOSED => {
                if params.get("view").and_then(Value::as_u64) == Some(HOME_VIEW) {
                    self.playing = None;
                    self.closed = true;
                }
            }
            methods::SHUTDOWN => self.answer(id, &Value::Null)?,
            methods::EXIT => return Ok(false),
            _ => {
                if let Some(id) = id {
                    let error = json!({ "code": METHOD_NOT_FOUND, "message": "method not found" });
                    self.send(&json!({ "jsonrpc": "2.0", "id": id, "error": error }))?;
                }
            }
        }
        Ok(true)
    }

    /// Opens the home view with the first frame and starts the clock, or
    /// re-renders the current frame when Ruvi sends updated viewport bounds.
    fn show(&mut self, params: &ShowParams) -> io::Result<()> {
        if self.closed {
            return Ok(());
        }
        let max_width = params.cols.map_or(DEFAULT_MAX_WIDTH, usize::from);
        self.max_rows = params.rows.map(usize::from);
        self.hints = Hints::new(
            &self.config.hints,
            &params.commands,
            &params.keymaps,
            Config::style(&self.config.hint_key_style, "key"),
            Config::style(&self.config.hint_style, "muted"),
            max_width,
        );
        if self.shown {
            if let Some(mut screen) = self.current_screen.clone() {
                screen.hints = !self.hints.is_empty();
                self.current_screen = Some(screen.clone());
                let mut update = self.view(&screen);
                update["view"] = json!(HOME_VIEW);
                self.call(methods::UI_UPDATE, &update)?;
            }
            return Ok(());
        }
        self.shown = true;
        let mut config = self.config.clone();
        if !config.reduced_motion && (self.env_reduced_motion)() {
            config.reduced_motion = true;
        }
        let frames = frames(&config, !self.hints.is_empty());
        self.current_screen = Some(frames[0].screen.clone());
        let view = self.view(&frames[0].screen);
        self.call(methods::UI_OPEN, &view)?;
        self.playing = frames[0].ms.map(|ms| Playing {
            due: Instant::now() + Duration::from_millis(ms),
            frames,
            at: 0,
        });
        Ok(())
    }

    /// Shows the next frame; after the last one, nothing is left to do.
    fn next_frame(&mut self) -> io::Result<()> {
        let Some(mut playing) = self.playing.take() else {
            return Ok(());
        };
        playing.at += 1;
        let frame = &playing.frames[playing.at];
        let mut screen = frame.screen.clone();
        screen.hints = screen.hints && !self.hints.is_empty();
        self.current_screen = Some(screen.clone());
        let mut update = self.view(&screen);
        update["view"] = json!(HOME_VIEW);
        self.call(methods::UI_UPDATE, &update)?;
        if let Some(ms) = frame.ms {
            // From the previous due time, so the pace never drifts.
            playing.due += Duration::from_millis(ms);
            self.playing = Some(playing);
        }
        Ok(())
    }

    fn view(&self, screen: &Screen) -> Value {
        let style = Config::style(&self.config.tagline_style, "muted");
        json!({ "kind": "home", "lines": screen.lines(style, &self.hints, self.max_rows) })
    }

    fn call(&mut self, method: &str, params: &Value) -> io::Result<()> {
        let id = self.next_id;
        self.next_id += 1;
        self.send(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }))
    }

    fn answer(&mut self, id: Option<Value>, result: &Value) -> io::Result<()> {
        let id = id.unwrap_or(Value::Null);
        self.send(&json!({ "jsonrpc": "2.0", "id": id, "result": result }))
    }

    fn send(&mut self, message: &Value) -> io::Result<()> {
        write_message(&mut self.out, message)
    }
}

fn env_reduced_motion() -> bool {
    let reduced_motion = std::env::var_os("REDUCED_MOTION");
    let no_color = std::env::var_os("NO_COLOR");
    reduced_motion_from_env(reduced_motion.as_deref(), no_color.as_deref())
}

fn reduced_motion_from_env(reduced_motion: Option<&OsStr>, no_color: Option<&OsStr>) -> bool {
    reduced_motion.is_some_and(|v| !v.is_empty() && v != "0")
        || no_color.is_some_and(|v| !v.is_empty())
}

#[cfg(test)]
#[path = "plugin_tests.rs"]
mod tests;
