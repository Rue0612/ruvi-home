//! The protocol loop, driven with a channel instead of stdin.

use std::io::BufReader;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

use super::*;

/// Output shared with the test while the loop runs in its own thread.
#[derive(Clone, Default)]
struct Shared(Arc<Mutex<Vec<u8>>>);

impl Write for Shared {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().write(bytes)
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Shared {
    fn messages(&self) -> Vec<Value> {
        let bytes = self.0.lock().unwrap().clone();
        let mut reader = BufReader::new(bytes.as_slice());
        std::iter::from_fn(|| read_message(&mut reader).unwrap()).collect()
    }
}

/// Fast valid timings so the whole animation finishes quickly in tests.
fn fast(tagline: bool) -> Value {
    json!({
        "type_ms": 1, "blink_ms": 167, "start_ms": 1, "blinks": 0, "tagline": tagline,
        "tagline_type_ms": 1, "tagline_erase_ms": 1, "tagline_hold_ms": 1
    })
}

fn start(config: &Value) -> (Sender<Value>, Shared, thread::JoinHandle<io::Result<()>>) {
    start_with(config, || false)
}

fn start_with(
    config: &Value,
    env_reduced_motion: fn() -> bool,
) -> (Sender<Value>, Shared, thread::JoinHandle<io::Result<()>>) {
    let (sender, inbox) = mpsc::channel();
    let out = Shared::default();
    let writer = out.clone();
    let handle = thread::spawn(move || serve_with(&inbox, writer, env_reduced_motion));
    let init = json!({ "protocolVersion": 1, "name": "ruvi-home", "granted": ["ui"],
                       "dataDir": "/tmp", "config": config });
    sender
        .send(json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": init }))
        .unwrap();
    sender
        .send(json!({ "jsonrpc": "2.0", "method": "initialized" }))
        .unwrap();
    (sender, out, handle)
}

fn notify(method: &str, params: &Value) -> Value {
    json!({ "jsonrpc": "2.0", "method": method, "params": params })
}

fn finish(sender: &Sender<Value>, handle: thread::JoinHandle<io::Result<()>>) {
    sender.send(notify("exit", &Value::Null)).unwrap();
    handle.join().unwrap().unwrap();
}

fn calls<'a>(messages: &'a [Value], method: &str) -> Vec<&'a Value> {
    messages.iter().filter(|m| m["method"] == method).collect()
}

fn wait_for_updates(out: &Shared, expected: usize) {
    let deadline = Instant::now() + Duration::from_secs(3);
    while Instant::now() < deadline {
        if calls(&out.messages(), "ui/update").len() >= expected {
            return;
        }
        thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn it_answers_initialize_then_draws_the_whole_animation_on_home_show() {
    let (sender, out, handle) = start(&fast(true));
    sender.send(notify("home/show", &json!({}))).unwrap();
    let expected = frames(&Config::from_value(&fast(true)).0, false).len() - 1;
    wait_for_updates(&out, expected);
    finish(&sender, handle);
    let messages = out.messages();
    assert_eq!(messages[0]["result"], json!({ "protocolVersion": 1 }));
    let opens = calls(&messages, "ui/open");
    assert_eq!(opens.len(), 1);
    assert_eq!(opens[0]["params"]["kind"], "home");
    assert_eq!(opens[0]["params"]["lines"].as_array().unwrap().len(), 12);
    let updates = calls(&messages, "ui/update");
    assert_eq!(
        updates.len(),
        expected,
        "one update per frame after the first"
    );
    let last = &updates.last().unwrap()["params"];
    assert_eq!(last["view"], 0);
    assert_eq!(last["kind"], "home");
    assert_eq!(last["lines"][11][0]["text"], " made with love");
}

#[test]
fn nothing_is_drawn_before_home_show_and_ui_closed_stops_the_animation() {
    let slow = json!({ "blink_ms": 200 });
    let (sender, out, handle) = start(&slow);
    thread::sleep(Duration::from_millis(50));
    assert_eq!(calls(&out.messages(), "ui/open").len(), 0);
    sender.send(notify("home/show", &json!({}))).unwrap();
    sender
        .send(notify("ui/closed", &json!({ "view": 0 })))
        .unwrap();
    thread::sleep(Duration::from_millis(400));
    finish(&sender, handle);
    let messages = out.messages();
    assert_eq!(calls(&messages, "ui/open").len(), 1);
    assert_eq!(calls(&messages, "ui/update").len(), 0);
}

#[test]
fn a_failed_open_stops_the_animation() {
    let (sender, out, handle) = start(&json!({ "blink_ms": 200 }));
    sender.send(notify("home/show", &json!({}))).unwrap();
    let error = json!({ "code": -32602, "message": "no home here" });
    sender
        .send(json!({ "jsonrpc": "2.0", "id": 1, "error": error }))
        .unwrap();
    thread::sleep(Duration::from_millis(400));
    finish(&sender, handle);
    assert_eq!(calls(&out.messages(), "ui/update").len(), 0);
}

#[test]
fn a_bad_config_is_reported_once_and_the_defaults_are_used() {
    let (sender, out, handle) = start(&json!({ "type_ms": "fast" }));
    thread::sleep(Duration::from_millis(50));
    finish(&sender, handle);
    let messages = out.messages();
    let notes = calls(&messages, "ui/notify");
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0]["params"]["level"], "warn");
    assert!(
        notes[0]["params"]["message"]
            .as_str()
            .unwrap()
            .contains("plugin.ruvi-home.config")
    );
}

#[test]
fn shutdown_is_answered_and_unknown_requests_get_method_not_found() {
    let (sender, out, handle) = start(&json!({}));
    sender
        .send(json!({ "jsonrpc": "2.0", "id": 7, "method": "command/run", "params": {} }))
        .unwrap();
    sender
        .send(json!({ "jsonrpc": "2.0", "id": 8, "method": "shutdown" }))
        .unwrap();
    thread::sleep(Duration::from_millis(50));
    finish(&sender, handle);
    let messages = out.messages();
    let by_id = |id: u64| {
        messages
            .iter()
            .find(|m| m["id"] == id && m.get("method").is_none())
            .unwrap()
    };
    assert_eq!(by_id(7)["error"]["code"], METHOD_NOT_FOUND);
    assert_eq!(by_id(8)["result"], Value::Null);
}

#[test]
fn the_loop_ends_when_ruvi_closes_the_input() {
    let (sender, _out, handle) = start(&json!({}));
    drop(sender);
    handle.join().unwrap().unwrap();
}

#[test]
fn home_show_commands_become_hints_that_show_immediately() {
    // `Harness` is in the default `hints` but not in Ruvi's list: that
    // plugin is not installed, so it gets no hint.
    let (sender, out, handle) = start(&fast(false));
    let commands = json!({ "commands": [
        { "name": "help", "desc": "Open the help" },
        { "name": "q", "desc": "Quit" }
    ] });
    sender.send(notify("home/show", &commands)).unwrap();
    let expected = frames(&Config::from_value(&fast(false)).0, true).len() - 1;
    wait_for_updates(&out, expected);
    finish(&sender, handle);
    let messages = out.messages();
    let text = |params: &Value| -> String {
        params["lines"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|line| line.as_array().unwrap().iter())
            .map(|span| span["text"].as_str().unwrap().to_owned())
            .collect()
    };
    let first = text(&calls(&messages, "ui/open")[0]["params"]);
    assert!(first.contains(":help") && first.contains("Open the help") && first.contains(":q"));
    assert!(!first.contains("Harness"));
    let last = text(&calls(&messages, "ui/update").last().unwrap()["params"]);
    assert!(last.contains(":help") && last.contains("Open the help") && last.contains(":q"));
    assert!(!last.contains("Harness"));
}

#[test]
fn reduced_motion_config_and_env_emit_one_static_frame_with_no_updates() {
    for (config, env_flag) in [
        (json!({ "animate": false }), (|| false) as fn() -> bool),
        (
            json!({ "reduced_motion": true }),
            (|| false) as fn() -> bool,
        ),
        (json!({}), (|| true) as fn() -> bool),
    ] {
        let (sender, out, handle) = start_with(&config, env_flag);
        sender.send(notify("home/show", &json!({}))).unwrap();
        thread::sleep(Duration::from_millis(100));
        finish(&sender, handle);
        let messages = out.messages();
        let opens = calls(&messages, "ui/open");
        assert_eq!(opens.len(), 1);
        assert_eq!(
            opens[0]["params"]["lines"][11][0]["text"],
            " made with love"
        );
        assert_eq!(calls(&messages, "ui/update").len(), 0);
    }
}

#[test]
fn subsequent_home_show_updates_layout_for_resized_viewport() {
    let (sender, out, handle) = start(&json!({ "animate": false }));
    let commands = json!([
        { "name": "help", "desc": "Open the help" },
        { "name": "Harness", "desc": "x".repeat(150) }
    ]);
    sender
        .send(notify(
            "home/show",
            &json!({ "commands": commands, "cols": 80, "rows": 22 }),
        ))
        .unwrap();
    sender
        .send(notify(
            "home/show",
            &json!({ "commands": commands, "cols": 40, "rows": 12 }),
        ))
        .unwrap();
    wait_for_updates(&out, 1);
    finish(&sender, handle);
    let messages = out.messages();
    let opens = calls(&messages, "ui/open");
    assert_eq!(opens.len(), 1);
    assert_eq!(opens[0]["params"]["lines"].as_array().unwrap().len(), 15);
    let updates = calls(&messages, "ui/update");
    assert_eq!(updates.len(), 1);
    // At 12 rows, tagline and hints are omitted so the 10-row core remains visible.
    assert_eq!(updates[0]["params"]["lines"].as_array().unwrap().len(), 10);
}

#[test]
fn reduced_motion_env_flags_match_reduced_motion_and_no_color() {
    assert!(!reduced_motion_from_env(None, None));
    assert!(!reduced_motion_from_env(Some(OsStr::new("")), None));
    assert!(!reduced_motion_from_env(Some(OsStr::new("0")), None));
    assert!(reduced_motion_from_env(Some(OsStr::new("1")), None));
    assert!(reduced_motion_from_env(Some(OsStr::new("true")), None));
    assert!(!reduced_motion_from_env(None, Some(OsStr::new(""))));
    assert!(reduced_motion_from_env(None, Some(OsStr::new("1"))));
    assert!(reduced_motion_from_env(None, Some(OsStr::new("0"))));
}

#[test]
fn home_show_renders_live_keymaps_edit_and_installed_mcp() {
    let (sender, out, handle) = start(&json!({ "animate": false }));
    let payload = json!({
        "commands": [
            { "name": "edit", "desc": "Edit a file" },
            { "name": "help", "desc": "Open the help" },
            { "name": "Mcp", "desc": "Manage MCP servers" },
            { "name": "q", "desc": "Close the window or quit" }
        ],
        "keymaps": [
            { "action": "picker.files", "keys": "<Space>sf", "desc": "[S]earch [F]iles" },
            { "action": "picker.grep", "keys": "<Space>sg", "desc": "[S]earch by [G]rep" },
            { "action": "file_tree.toggle", "keys": "\\", "desc": "Toggle file tree" }
        ],
        "cols": 80,
        "rows": 22
    });
    sender.send(notify("home/show", &payload)).unwrap();
    thread::sleep(Duration::from_millis(100));
    finish(&sender, handle);
    let messages = out.messages();
    let open = &calls(&messages, "ui/open")[0]["params"];
    let rendered: String = open["lines"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|line| line.as_array().unwrap().iter())
        .map(|span| span["text"].as_str().unwrap().to_owned())
        .collect();
    assert!(rendered.contains("<Space>sf"));
    assert!(rendered.contains("<Space>sg"));
    assert!(rendered.contains("Toggle file tree"));
    assert!(rendered.contains(":edit"));
    assert!(rendered.contains(":Mcp"));
    assert!(rendered.contains(":help"));
    assert!(rendered.contains(":q"));
    assert!(!rendered.contains(":Harness"));
}
