//! The connector as an AI program starts it: another process, with JSON lines in both directions.

use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, ExitStatus, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const LONG: Duration = Duration::from_secs(20);

fn example() -> PathBuf {
    let mut path = std::env::current_exe().unwrap();
    path.pop();
    if path.ends_with("deps") {
        path.pop();
    }
    path.push("examples");
    path.push(format!("stdio{}", std::env::consts::EXE_SUFFIX));
    assert!(
        path.exists(),
        "build it first: cargo build -p library-mcp --example stdio"
    );
    path
}

struct Connector {
    process: Child,
    input: Option<ChildStdin>,
    lines: Receiver<String>,
}

impl Connector {
    fn start() -> Connector {
        let mut process = Command::new(example())
            .arg("--write")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let output = BufReader::new(process.stdout.take().unwrap());
        let (send, lines) = channel();
        thread::spawn(move || {
            for line in output.lines() {
                if send.send(line.unwrap()).is_err() {
                    break;
                }
            }
        });
        Connector {
            input: process.stdin.take(),
            process,
            lines,
        }
    }

    fn say(&mut self, line: &str) {
        let input = self.input.as_mut().unwrap();
        writeln!(input, "{line}").unwrap();
        input.flush().unwrap();
    }

    fn hear(&self) -> Value {
        let line = self.lines.recv_timeout(LONG).unwrap();
        let message: Value =
            serde_json::from_str(&line).unwrap_or_else(|_| panic!("not JSON: {line:?}"));
        assert_eq!(message["jsonrpc"], "2.0", "{line}");
        message
    }

    /// Closes the input and gives back what was left to hear.
    fn end(mut self) -> (ExitStatus, Vec<Value>, Duration) {
        let start = Instant::now();
        self.input = None;
        let mut rest = Vec::new();
        while let Ok(line) = self.lines.recv_timeout(LONG) {
            rest.push(serde_json::from_str(&line).unwrap());
        }
        let status = loop {
            match self.process.try_wait().unwrap() {
                Some(status) => break status,
                None if start.elapsed() > LONG => {
                    self.process.kill().unwrap();
                    panic!("it did not end");
                }
                None => thread::sleep(Duration::from_millis(10)),
            }
        };
        (status, rest, start.elapsed())
    }
}

fn hello() -> String {
    json!({
        "jsonrpc": "2.0", "id": 1, "method": "initialize",
        "params": { "protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": { "name": "by hand", "version": "1" } },
    })
    .to_string()
}

fn call(id: u32, tool: &str, arguments: Value) -> String {
    json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": tool, "arguments": arguments } })
        .to_string()
}

#[test]
fn only_the_protocol_goes_out_and_it_ends_with_the_input() {
    let mut connector = Connector::start();
    connector.say(&hello());
    let hello = connector.hear();
    assert_eq!(
        (&hello["id"], &hello["result"]["protocolVersion"]),
        (&json!(1), &json!("2025-06-18"))
    );
    connector.say(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }).to_string());

    connector.say(&json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }).to_string());
    assert_eq!(
        connector.hear()["result"]["tools"]
            .as_array()
            .unwrap()
            .len(),
        7
    );

    // Nonsense does not end the conversation.
    connector.say("this is not JSON");
    connector.say("{\"jsonrpc\":\"2.0\"}");
    connector.say(
        &json!({ "jsonrpc": "2.0", "id": 3, "method": "files/delete", "params": {} }).to_string(),
    );
    connector.say(&call(
        4,
        "get_item",
        json!({ "id": "mine/prompts/meeting-minutes" }),
    ));
    let got = loop {
        let message = connector.hear();
        if message["id"] == 4 {
            break message;
        }
        assert!(message["error"].is_object(), "{message}");
    };
    let text = got["result"]["content"][0]["text"].as_str().unwrap();
    let item: Value = serde_json::from_str(text).unwrap();
    assert_eq!(item["ask_the_user_for"], json!(["notes"]));

    let (status, rest, took) = connector.end();
    assert!(status.success());
    assert!(rest.is_empty(), "{rest:?}");
    assert!(took < Duration::from_secs(4), "{took:?}");
}

#[test]
fn what_was_asked_before_closing_is_answered() {
    let mut connector = Connector::start();
    connector.say(&hello());
    connector.say(&call(2, "list_libraries", json!({})));
    let (status, rest, _) = connector.end();
    assert!(status.success());
    let ids: Vec<&Value> = rest.iter().map(|m| &m["id"]).collect();
    assert_eq!(ids, [1, 2]);
}

#[test]
fn it_ends_in_silence_if_nobody_speaks() {
    let (status, rest, _) = Connector::start().end();
    assert!(status.success());
    assert!(rest.is_empty());
}
