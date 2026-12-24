//! End to end: a fake Ruvi drives the real `ruvi-home` binary over stdio.

use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

struct FakeRuvi {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl FakeRuvi {
    fn start(envs: &[(&str, &str)]) -> Self {
        let mut command = Command::new(env!("CARGO_BIN_EXE_ruvi-home"));
        command
            .env_remove("REDUCED_MOTION")
            .env_remove("NO_COLOR")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped());
        for &(key, value) in envs {
            command.env(key, value);
        }
        let mut child = command.spawn().unwrap();
        let input = child.stdin.take().unwrap();
        let output = BufReader::new(child.stdout.take().unwrap());
        Self {
            child,
            input,
            output,
        }
    }

    fn send(&mut self, message: &Value) {
        let body = serde_json::to_vec(message).unwrap();
        write!(self.input, "Content-Length: {}\r\n\r\n", body.len()).unwrap();
        self.input.write_all(&body).unwrap();
        self.input.flush().unwrap();
    }

    fn read(&mut self) -> Value {
        let mut length = 0;
        loop {
            let mut line = String::new();
            assert!(
                self.output.read_line(&mut line).unwrap() > 0,
                "plugin closed stdout"
            );
            let line = line.trim_end();
            if line.is_empty() {
                break;
            }
            if let Some(value) = line.strip_prefix("Content-Length: ") {
                length = value.parse().unwrap();
            }
        }
        let mut body = vec![0; length];
        self.output.read_exact(&mut body).unwrap();
        serde_json::from_slice(&body).unwrap()
    }
}

#[test]
fn the_binary_draws_the_home_and_stops_on_its_last_frame() {
    let mut ruvi = FakeRuvi::start(&[]);
    let config = json!({ "type_ms": 5, "blink_ms": 167, "start_ms": 5, "blinks": 0,
                         "tagline_type_ms": 2, "tagline_erase_ms": 2, "tagline_hold_ms": 5 });
    ruvi.send(
        &json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
        "protocolVersion": 1, "ruviVersion": "0.1.0", "name": "ruvi-home",
        "granted": ["ui"], "dataDir": "/tmp", "config": config } }),
    );
    assert_eq!(ruvi.read()["result"]["protocolVersion"], 1);
    ruvi.send(&json!({ "jsonrpc": "2.0", "method": "initialized" }));
    ruvi.send(&json!({ "jsonrpc": "2.0", "method": "home/show", "params": {} }));

    let open = ruvi.read();
    assert_eq!(open["method"], "ui/open");
    assert_eq!(open["params"]["kind"], "home");
    ruvi.send(&json!({ "jsonrpc": "2.0", "id": open["id"], "result": { "view": 0 } }));

    let deadline = Instant::now() + Duration::from_secs(10);
    let last = loop {
        assert!(Instant::now() < deadline, "the animation never ended");
        let update = ruvi.read();
        assert_eq!(update["method"], "ui/update");
        ruvi.send(&json!({ "jsonrpc": "2.0", "id": update["id"], "result": null }));
        if update["params"]["lines"][11][0]["text"] == " made with love"
            && update["params"]["lines"][9][1]["text"] == "█"
        {
            break update;
        }
    };
    assert_eq!(last["params"]["view"], 0);

    ruvi.send(&json!({ "jsonrpc": "2.0", "id": 2, "method": "shutdown" }));
    assert_eq!(
        ruvi.read()["id"],
        2,
        "nothing is drawn after the last frame"
    );
    ruvi.send(&json!({ "jsonrpc": "2.0", "method": "exit" }));
    assert!(ruvi.child.wait().unwrap().success());
}

#[test]
fn reduced_motion_and_no_color_env_vars_skip_animation() {
    for env in [[("REDUCED_MOTION", "1")], [("NO_COLOR", "1")]] {
        let mut ruvi = FakeRuvi::start(&env);
        ruvi.send(
            &json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": 1, "ruviVersion": "0.1.0", "name": "ruvi-home",
            "granted": ["ui"], "dataDir": "/tmp", "config": {} } }),
        );
        assert_eq!(ruvi.read()["result"]["protocolVersion"], 1);
        ruvi.send(&json!({ "jsonrpc": "2.0", "method": "initialized" }));
        ruvi.send(&json!({ "jsonrpc": "2.0", "method": "home/show", "params": {} }));

        let open = ruvi.read();
        assert_eq!(open["method"], "ui/open");
        assert_eq!(open["params"]["lines"][11][0]["text"], " made with love");
        ruvi.send(&json!({ "jsonrpc": "2.0", "id": open["id"], "result": { "view": 0 } }));

        ruvi.send(&json!({ "jsonrpc": "2.0", "id": 2, "method": "shutdown" }));
        assert_eq!(ruvi.read()["id"], 2, "no ui/update should be sent");
        ruvi.send(&json!({ "jsonrpc": "2.0", "method": "exit" }));
        assert!(ruvi.child.wait().unwrap().success());
    }
}

#[test]
fn animate_false_config_opens_final_frame_with_hints_and_no_updates() {
    let mut ruvi = FakeRuvi::start(&[]);
    ruvi.send(
        &json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
        "protocolVersion": 1, "ruviVersion": "0.1.0", "name": "ruvi-home",
        "granted": ["ui"], "dataDir": "/tmp", "config": { "animate": false } } }),
    );
    assert_eq!(ruvi.read()["result"]["protocolVersion"], 1);
    ruvi.send(&json!({ "jsonrpc": "2.0", "method": "initialized" }));
    ruvi.send(
        &json!({ "jsonrpc": "2.0", "method": "home/show", "params": {
        "cols": 80,
        "rows": 22,
        "commands": [
            { "name": "help", "desc": "Open the help" },
            { "name": "Harness", "desc": "Start and manage coding agents" }
        ]
    } }),
    );

    let open = ruvi.read();
    assert_eq!(open["method"], "ui/open");
    let lines = open["params"]["lines"].as_array().unwrap();
    let tagline_line: String = lines[11]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["text"].as_str().unwrap())
        .collect();
    assert!(
        tagline_line.ends_with(" made with love"),
        "{tagline_line:?}"
    );
    let joined: String = lines
        .iter()
        .flat_map(|l| l.as_array().unwrap().iter())
        .map(|s| s["text"].as_str().unwrap())
        .collect();
    assert!(joined.contains(":help") && joined.contains(":Harness"));
    ruvi.send(&json!({ "jsonrpc": "2.0", "id": open["id"], "result": { "view": 0 } }));

    ruvi.send(&json!({ "jsonrpc": "2.0", "id": 2, "method": "shutdown" }));
    assert_eq!(ruvi.read()["id"], 2, "no ui/update should be sent");
    ruvi.send(&json!({ "jsonrpc": "2.0", "method": "exit" }));
    assert!(ruvi.child.wait().unwrap().success());
}

#[test]
fn version_and_help_work_without_ruvi() {
    let bin = env!("CARGO_BIN_EXE_ruvi-home");
    let version = Command::new(bin).arg("--version").output().unwrap();
    assert!(String::from_utf8_lossy(&version.stdout).starts_with("ruvi-home "));
    let unknown = Command::new(bin).arg("--nope").output().unwrap();
    assert!(!unknown.status.success());
}
