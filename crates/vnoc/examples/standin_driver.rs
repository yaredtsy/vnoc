//! A stand-in for a language whose call trees are slow and run tools (docs/43 §4.2 – §4.4), for the tests and the pictures that need a real process.
//! It is not shipped. `cargo build -p vnoc --example standin_driver`; give the core `target/debug/examples/standin_driver` as a driver.
//!
//! Its files are `*.slow`: a `def name:` at column 0, and a body in which `other()` calls the def `other` of the same file.
//!
//! What it says and does comes from the environment:
//!
//! | variable | |
//! |---|---|
//! | `STANDIN_RUNS_TOOLS=1` | the handshake says `runsTools` |
//! | `STANDIN_CALL_TREE_SECONDS=<n>` | the handshake says `callTreeSeconds`; then a `background` request is answered only after somebody asked for a tree |
//! | `STANDIN_WAIT_MS=<n>` | how long the first call tree takes (the project being loaded); later ones are quick |
//! | `STANDIN_WARNINGS=<a>\|<b>` | the warnings of each tree |
//! | `STANDIN_RECORD=<file>` | every message it is sent, one JSON per line |

use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use serde_json::{Value, json};
use vnoc_driver_protocol::{
    CallMark, CallNode, CallTarget, CallTreeParams, CallTreeResult, Def, DefKind, OutlineParams,
    OutlineResult, PROTOCOL_VERSION, Position, Range,
};

fn variable(name: &str) -> Option<String> {
    std::env::var(name).ok().filter(|v| !v.is_empty())
}

fn number(name: &str) -> Option<u64> {
    variable(name).and_then(|v| v.parse().ok())
}

/// One def of a `.slow` file: its name, its first line and the line after its last.
struct Found {
    name: String,
    first: usize,
    end: usize,
}

fn defs_of(lines: &[&str]) -> Vec<Found> {
    let mut found: Vec<Found> = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        if let Some(name) = line.strip_prefix("def ").and_then(|l| l.split(':').next()) {
            found.push(Found {
                name: name.trim().to_string(),
                first: at,
                end: at + 1,
            });
        } else if !line.trim().is_empty()
            && line.starts_with(' ')
            && let Some(last) = found.last_mut()
        {
            last.end = at + 1;
        }
    }
    found
}

fn range(from: (usize, usize), to: (usize, usize)) -> Range {
    let at = |(line, character): (usize, usize)| Position {
        line: line as u32,
        character: character as u32,
    };
    Range {
        start: at(from),
        end: at(to),
    }
}

/// The calls written in a def's body, in order: the callee's place in `defs`, and where.
fn calls_of(lines: &[&str], defs: &[Found], of: &Found) -> Vec<(usize, Range)> {
    let mut calls = Vec::new();
    for (at, line) in lines.iter().enumerate().take(of.end).skip(of.first + 1) {
        let mut from = 0;
        while let Some(open) = line[from..].find('(').map(|i| from + i) {
            let start = line[..open]
                .rfind(|c: char| !(c.is_alphanumeric() || c == '_'))
                .map_or(0, |i| i + 1);
            if let Some(callee) = defs.iter().position(|d| d.name == line[start..open]) {
                calls.push((callee, range((at, start), (at, open))));
            }
            from = open + 1;
        }
    }
    calls
}

fn node(
    lines: &[&str],
    defs: &[Found],
    file: &str,
    at: usize,
    site: Option<Range>,
    above: &mut Vec<usize>,
    depth: u32,
) -> CallNode {
    let mut marks = Vec::new();
    let mut children = Vec::new();
    if above.contains(&at) {
        marks.push(CallMark::Recursive);
    } else {
        let calls = calls_of(lines, defs, &defs[at]);
        if depth == 0 {
            if !calls.is_empty() {
                marks.push(CallMark::Cut);
            }
        } else {
            above.push(at);
            children = calls
                .into_iter()
                .map(|(callee, site)| {
                    node(lines, defs, file, callee, Some(site), above, depth - 1)
                })
                .collect();
            above.pop();
        }
    }
    CallNode {
        target: CallTarget {
            file: Some(file.to_string()),
            qualname: defs[at].name.clone(),
            occurrence: 1,
            kind: DefKind::Function,
            id: None,
        },
        call_site: site,
        call_site_file: None,
        marks,
        children,
    }
}

fn outline(params: OutlineParams) -> Result<Value, String> {
    let text = match params.text {
        Some(text) => text,
        None => {
            let path =
                Path::new(&params.root.unwrap_or_default()).join(params.file.unwrap_or_default());
            std::fs::read_to_string(path).map_err(|e| e.to_string())?
        }
    };
    let lines: Vec<&str> = text.lines().collect();
    let defs = defs_of(&lines)
        .into_iter()
        .map(|d| Def {
            name: d.name.clone(),
            qualname: d.name,
            kind: DefKind::Function,
            parent: String::new(),
            parent_kind: None,
            range: range((d.first, 0), (d.end - 1, lines[d.end - 1].len())),
            params: Vec::new(),
            id: None,
            syntax_error: false,
        })
        .collect();
    serde_json::to_value(OutlineResult {
        defs,
        ..Default::default()
    })
    .map_err(|e| e.to_string())
}

fn call_tree(params: CallTreeParams) -> Result<Value, String> {
    let text = std::fs::read_to_string(Path::new(&params.root).join(&params.file))
        .map_err(|e| e.to_string())?;
    let lines: Vec<&str> = text.lines().collect();
    let defs = defs_of(&lines);
    let entry = defs
        .iter()
        .position(|d| d.name == params.entry.qualname)
        .ok_or_else(|| format!("no def `{}`", params.entry.qualname))?;
    let warnings = variable("STANDIN_WARNINGS")
        .map(|w| w.split('|').map(str::to_string).collect())
        .unwrap_or_default();
    serde_json::to_value(CallTreeResult {
        root: node(
            &lines,
            &defs,
            &params.file,
            entry,
            None,
            &mut Vec::new(),
            params.depth.unwrap_or(32),
        ),
        warnings,
    })
    .map_err(|e| e.to_string())
}

fn handshake() -> Value {
    let mut said = json!({
        "protocol": PROTOCOL_VERSION,
        "name": "standin",
        "version": env!("CARGO_PKG_VERSION"),
        "capabilities": { "outline": true, "callTree": true },
        "files": { "extensions": ["slow"] },
    });
    if variable("STANDIN_RUNS_TOOLS").is_some() {
        said["runsTools"] = json!(true);
    }
    if let Some(seconds) = number("STANDIN_CALL_TREE_SECONDS") {
        said["callTreeSeconds"] = json!(seconds);
    }
    said
}

fn answer(out: &Mutex<std::io::Stdout>, id: &Value, result: Result<Value, String>) {
    let message = match result {
        Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
        Err(message) => {
            json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32603, "message": message } })
        }
    };
    let body = message.to_string();
    let mut out = out.lock().unwrap();
    let _ = write!(out, "Content-Length: {}\r\n\r\n{body}", body.len());
    let _ = out.flush();
}

fn read(input: &mut impl BufRead) -> Option<Value> {
    let mut length = 0;
    loop {
        let mut line = String::new();
        if input.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some(n) = line.strip_prefix("Content-Length:") {
            length = n.trim().parse().ok()?;
        }
    }
    let mut body = vec![0; length];
    input.read_exact(&mut body).ok()?;
    serde_json::from_slice(&body).ok()
}

fn main() {
    let out = Arc::new(Mutex::new(std::io::stdout()));
    let loaded = Arc::new(AtomicBool::new(false));
    let mut input = std::io::stdin().lock();
    while let Some(message) = read(&mut input) {
        if let Some(record) = variable("STANDIN_RECORD")
            && let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(record)
        {
            let _ = file.write_all(format!("{message}\n").as_bytes());
        }
        let (id, params) = (message["id"].clone(), message["params"].clone());
        match message["method"].as_str() {
            Some("initialize") => answer(&out, &id, Ok(handshake())),
            Some("vnoc/outline") => answer(
                &out,
                &id,
                serde_json::from_value(params)
                    .map_err(|e| e.to_string())
                    .and_then(outline),
            ),
            Some("vnoc/callTree") => {
                let (out, loaded) = (out.clone(), loaded.clone());
                // in a thread of its own: a project that is loading holds up no outline
                std::thread::spawn(move || {
                    let asked: Result<CallTreeParams, String> =
                        serde_json::from_value(params).map_err(|e| e.to_string());
                    let result = asked.and_then(|asked| {
                        let slow = variable("STANDIN_CALL_TREE_SECONDS").is_some();
                        if asked.background && slow && !loaded.load(Ordering::SeqCst) {
                            return Err("the project is not loaded".to_string());
                        }
                        if !loaded.load(Ordering::SeqCst) {
                            let wait = number("STANDIN_WAIT_MS").unwrap_or(0);
                            std::thread::sleep(std::time::Duration::from_millis(wait));
                        }
                        loaded.store(true, Ordering::SeqCst);
                        call_tree(asked)
                    });
                    answer(&out, &id, result);
                });
            }
            _ if !id.is_null() => answer(&out, &id, Err("not a method of the stand-in".into())),
            _ => {}
        }
    }
}
