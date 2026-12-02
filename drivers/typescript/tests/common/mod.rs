//! The harness of the driver's integration tests: the real binary on stdio. Any byte on stdout that is not inside a
//! `Content-Length` frame fails the test.
#![allow(dead_code)]

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use std::sync::atomic::{AtomicU32, Ordering};

use serde::Deserialize;
use serde_json::{Value, json};

pub struct Driver {
    child: Child,
    stdin: ChildStdin,
    out: BufReader<ChildStdout>,
    next: u64,
    /// the `initialize` result
    pub init: Value,
}

impl Driver {
    /// Starts the driver, sends `initialize` and `initialized`.
    pub fn start() -> Driver {
        let mut d = Driver::spawn();
        d.init = d
            .request("initialize", json!({ "protocol": 1 }))
            .expect("the handshake works");
        d.notify("initialized", json!({}));
        d
    }

    /// Starts the driver and says nothing to it.
    pub fn spawn() -> Driver {
        let mut child = Command::new(env!("CARGO_BIN_EXE_vnoc-driver-typescript"))
            .env("VNOC_TEST_HOOKS", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let (stdin, out) = (
            child.stdin.take().unwrap(),
            BufReader::new(child.stdout.take().unwrap()),
        );
        Driver {
            child,
            stdin,
            out,
            next: 0,
            init: Value::Null,
        }
    }

    /// True when the driver has closed its stdout without another frame (it stopped).
    pub fn stdout_is_closed(&mut self) -> bool {
        self.out.fill_buf().unwrap().is_empty()
    }

    /// Waits for the driver to end: did it exit with success?
    pub fn exited_cleanly(mut self) -> bool {
        drop(self.stdin);
        self.child.wait().unwrap().success()
    }

    fn send(&mut self, v: Value) {
        let body = serde_json::to_vec(&v).unwrap();
        write!(self.stdin, "Content-Length: {}\r\n\r\n", body.len()).unwrap();
        self.stdin.write_all(&body).unwrap();
        self.stdin.flush().unwrap();
    }

    pub fn notify(&mut self, method: &str, params: Value) {
        self.send(json!({ "jsonrpc": "2.0", "method": method, "params": params }));
    }

    /// Sends a request without waiting for its answer; returns its id. Read the answers with `read_response`, in the order they come.
    pub fn send_request(&mut self, method: &str, params: Value) -> u64 {
        self.next += 1;
        let id = self.next;
        self.send(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        id
    }

    /// The next response, whichever request it answers: `(id, Ok(result) | Err(error object))`.
    pub fn read_response(&mut self) -> (u64, Result<Value, Value>) {
        let msg = self.read_frame();
        let id = msg["id"].as_u64().expect("a response has an id");
        (
            id,
            match msg.get("error") {
                Some(e) => Err(e.clone()),
                None => Ok(msg["result"].clone()),
            },
        )
    }

    pub fn request(&mut self, method: &str, params: Value) -> Result<Value, Value> {
        let id = self.send_request(method, params);
        let (answered, result) = self.read_response();
        assert_eq!(answered, id);
        result
    }

    fn read_frame(&mut self) -> Value {
        let mut line = String::new();
        self.out.read_line(&mut line).unwrap();
        let len: usize = line
            .strip_prefix("Content-Length:")
            .unwrap_or_else(|| panic!("STDOUT GUARD: stray bytes on stdout: {line:?}"))
            .trim()
            .parse()
            .unwrap();
        let mut blank = String::new();
        self.out.read_line(&mut blank).unwrap();
        assert_eq!(
            blank, "\r\n",
            "STDOUT GUARD: no blank line after the header"
        );
        let mut buf = vec![0u8; len];
        self.out.read_exact(&mut buf).unwrap();
        let mut de = serde_json::Deserializer::from_slice(&buf);
        de.disable_recursion_limit();
        Value::deserialize(&mut de).unwrap()
    }

    /// The tree of an entry of `root`: the root node of the answer.
    pub fn tree(&mut self, root: &Path, file: &str, qualname: &str) -> Result<Value, Value> {
        self.tree_of(root, file, qualname, 1, None)
    }

    pub fn tree_of(
        &mut self,
        root: &Path,
        file: &str,
        qualname: &str,
        occurrence: u32,
        depth: Option<u32>,
    ) -> Result<Value, Value> {
        let mut params = json!({ "root": root.to_str().unwrap(), "file": file, "entry": { "qualname": qualname, "occurrence": occurrence } });
        if let Some(depth) = depth {
            params["depth"] = json!(depth);
        }
        self.request("vnoc/callTree", params)
            .map(|r| r["root"].clone())
    }

    /// `{ solves, opens, reuses, refreshes, drops, sessions }` as the worker counts them (the test hooks are on).
    pub fn stats(&mut self) -> Value {
        self.request("vnoc/test/stats", json!({})).unwrap()
    }

    pub fn finish(mut self) {
        self.request("shutdown", Value::Null).unwrap();
        self.notify("exit", Value::Null);
        assert!(
            self.child.wait().unwrap().success(),
            "the driver exits cleanly after shutdown + exit"
        );
    }
}

/// A folder in the temp directory that goes away with the value.
pub struct Project {
    pub root: PathBuf,
}

static COUNTER: AtomicU32 = AtomicU32::new(0);

impl Project {
    pub fn new(files: &[(&str, &str)]) -> Project {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "vnoc-driver-typescript-test-{}-{}-{nanos}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&root).unwrap();
        let p = Project { root };
        for (name, text) in files {
            p.put(name, text);
        }
        p
    }

    /// The absolute path of a name written with `/`, built piece by piece.
    pub fn path(&self, name: &str) -> PathBuf {
        name.split('/')
            .fold(self.root.clone(), |path, piece| path.join(piece))
    }

    /// Writes a file (new, or over an old one: a save).
    pub fn write(&self, name: &str, text: &str) {
        self.put(name, text);
    }

    pub fn remove(&self, name: &str) {
        std::fs::remove_file(self.path(name)).unwrap();
    }

    fn put(&self, name: &str, text: &str) {
        // piece by piece: a name is written with `/`, and a path is never built by gluing strings together (Windows)
        let path = name
            .split('/')
            .fold(self.root.clone(), |path, piece| path.join(piece));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

impl Drop for Project {
    fn drop(&mut self) {
        if std::env::var_os("VNOC_KEEP_TEMP").is_some_and(|v| v == "1") {
            return;
        }
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// The byte offset of an LSP position (0-based line, UTF-16 `character`) in `text`.
pub fn offset(text: &str, position: &Value) -> usize {
    let line = position["line"].as_u64().unwrap() as usize;
    let mut character = position["character"].as_u64().unwrap() as usize;
    let start = std::iter::once(0)
        .chain(text.match_indices('\n').map(|(i, _)| i + 1))
        .nth(line)
        .unwrap_or_else(|| panic!("no line {line}"));
    let mut at = start;
    for c in text[start..].chars() {
        if character == 0 {
            break;
        }
        character = character
            .checked_sub(c.len_utf16())
            .unwrap_or_else(|| panic!("a position inside a character: {position}"));
        at += c.len_utf8();
    }
    at
}

/// A plan's edits applied as an editor would: all in the coordinates of `text`, so they go in from the end.
pub fn apply_edits(text: &str, edits: &Value) -> String {
    let mut edits: Vec<(usize, usize, String)> = edits
        .as_array()
        .expect("`edits` is a list")
        .iter()
        .map(|e| {
            (
                offset(text, &e["range"]["start"]),
                offset(text, &e["range"]["end"]),
                e["newText"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    edits.sort_by_key(|(start, _, _)| std::cmp::Reverse(*start));
    let mut out = text.to_string();
    for (start, end, new) in edits {
        out.replace_range(start..end, &new);
    }
    out
}

/// What `text` reads between the two positions of `range`.
pub fn slice<'a>(text: &'a str, range: &Value) -> &'a str {
    &text[offset(text, &range["start"])..offset(text, &range["end"])]
}

pub fn blake3_hex(text: &str) -> String {
    blake3::hash(text.as_bytes()).to_hex().to_string()
}

/// `vnoc/outline` of a text, as the file `file` (its extension picks the dialect; `None`: no file named).
pub fn outline(d: &mut Driver, text: &str, file: Option<&str>) -> Value {
    let mut params = json!({ "text": text });
    if let Some(file) = file {
        params["file"] = json!(file);
    }
    d.request("vnoc/outline", params)
        .unwrap_or_else(|e| panic!("outline of {file:?} failed: {e}"))
}

pub fn defs(outline: &Value) -> &Vec<Value> {
    outline["defs"].as_array().unwrap()
}

/// `(qualname, kind)` of each def, in the outline's order.
pub fn names(outline: &Value) -> Vec<(&str, &str)> {
    defs(outline)
        .iter()
        .map(|d| (d["qualname"].as_str().unwrap(), d["kind"].as_str().unwrap()))
        .collect()
}

/// `{ qualname, occurrence, id, replace_existing: false }`
pub fn ask(qualname: &str, occurrence: u32, id: &str) -> Value {
    json!({ "qualname": qualname, "occurrence": occurrence, "id": id, "replace_existing": false })
}

/// The names of what a node calls, in order.
pub fn callees(node: &Value) -> Vec<String> {
    node["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["target"]["qualname"].as_str().unwrap().to_string())
        .collect()
}

/// Every mark in a tree, in the order met.
pub fn marks(node: &Value) -> Vec<String> {
    let mut out: Vec<String> = node["marks"]
        .as_array()
        .map(|m| m.iter().map(|x| x.as_str().unwrap().to_string()).collect())
        .unwrap_or_default();
    for child in node["children"].as_array().into_iter().flatten() {
        out.extend(marks(child));
    }
    out
}
