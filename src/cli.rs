//! Streaming subprocess runner for the npm `skills` CLI.

use std::io::{BufRead, BufReader, Read};
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::thread;

use crate::skills::strip_ansi;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CliKind {
    Find,
    Refresh,
}

#[derive(Debug)]
pub enum CliMsg {
    Line(String),
    Done {
        ok: bool,
        text: String,
        kind: CliKind,
    },
}

/// Spawn a command, stream its merged output line by line, then report completion.
pub fn spawn(cmd: Vec<String>, kind: CliKind) -> Receiver<CliMsg> {
    let (tx, rx) = channel();
    thread::spawn(move || {
        let mut command = Command::new(&cmd[0]);
        command
            .args(&cmd[1..])
            .env("npm_config_registry", "https://registry.npmjs.org/")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(err) => {
                let _ = tx.send(CliMsg::Line(format!("errore: {err}")));
                let _ = tx.send(CliMsg::Done {
                    ok: false,
                    text: String::new(),
                    kind,
                });
                return;
            }
        };
        let mut readers = Vec::new();
        if let Some(out) = child.stdout.take() {
            let tx = tx.clone();
            readers.push(thread::spawn(move || drain(out, tx)));
        }
        if let Some(err) = child.stderr.take() {
            let tx = tx.clone();
            readers.push(thread::spawn(move || drain(err, tx)));
        }
        let status = child.wait();
        let mut text = String::new();
        for reader in readers {
            if let Ok(chunk) = reader.join() {
                text.push_str(&chunk);
            }
        }
        let _ = tx.send(CliMsg::Done {
            ok: status.map(|s| s.success()).unwrap_or(false),
            text,
            kind,
        });
    });
    rx
}

fn drain(stream: impl Read, tx: std::sync::mpsc::Sender<CliMsg>) -> String {
    let mut reader = BufReader::new(stream);
    let mut raw = Vec::new();
    let mut text = String::new();
    loop {
        raw.clear();
        match reader.read_until(b'\n', &mut raw) {
            Ok(0) => break,
            Ok(_) => {
                let line = strip_ansi(&String::from_utf8_lossy(&raw))
                    .trim_end()
                    .to_string();
                text.push_str(&line);
                text.push('\n');
                let _ = tx.send(CliMsg::Line(line));
            }
            Err(_) => break,
        }
    }
    text
}
