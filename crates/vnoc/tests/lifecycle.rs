//! The core as a process, spoken to over LSP framing, with the real Python driver behind it.
//! Needs the driver built first: `cd drivers/python && cargo build`.
//!
//! VS-D67 condition 3: unknown notifications and unknown requests plus a full lifecycle, and the core is still alive.

#[path = "common/tasks.rs"]
mod tasks;
#[path = "common/testdir.rs"]
mod testdir;

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use async_lsp::lsp_types::Url;
use serde_json::{Value, json};

fn repo_root() -> PathBuf {
    dunce::canonicalize(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
}

fn driver_path() -> PathBuf {
    std::env::var_os("VNOC_DRIVER")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            repo_root()
                .join("drivers/python/target/debug")
                .join(format!(
                    "vnoc-driver-python{}",
                    std::env::consts::EXE_SUFFIX
                ))
        })
}

/// A copy of the fixtures in a fresh temp folder (a folder inside this repository would be inside its git repo, and ids would carry that path).
fn fixtures(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("vnoc-lifecycle-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    testdir::remove_at_end(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for entry in std::fs::read_dir(repo_root().join("crates/vnoc-domain/tests/fixtures")).unwrap() {
        let entry = entry.unwrap();
        std::fs::copy(entry.path(), dir.join(entry.file_name())).unwrap();
    }
    dir
}

struct Core {
    child: Child,
    stdin: ChildStdin,
    out: BufReader<ChildStdout>,
    next: u64,
    /// notifications that arrived while waiting for a response: (method, params)
    notifications: Vec<(String, Value)>,
    /// How this stand-in editor answers `workspace/applyEdit`: it applies the edits to the file on disk (and says so), or refuses.
    editor_applies_edits: bool,
    /// the `workspace/applyEdit` requests the core made
    edit_requests: Vec<Value>,
}

impl Core {
    /// Starts the core on `root`. `driver`: the path to put in `initializationOptions.driverPath` (None = leave it out).
    fn start(driver: Option<PathBuf>, root: &std::path::Path) -> Core {
        Core::start_with_env(driver, root, &[])
    }

    /// As `start`, with environment variables set for the core (the debug-only switches for tests).
    fn start_with_env(
        driver: Option<PathBuf>,
        root: &std::path::Path,
        env: &[(&str, &str)],
    ) -> Core {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_vnoc"));
        cmd.stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .env_remove("VNOC_DRIVER")
            .envs(env.iter().copied());
        let mut child = cmd.spawn().unwrap();
        let (stdin, out) = (
            child.stdin.take().unwrap(),
            BufReader::new(child.stdout.take().unwrap()),
        );
        let mut core = Core {
            child,
            stdin,
            out,
            next: 0,
            notifications: vec![],
            editor_applies_edits: true,
            edit_requests: vec![],
        };
        let options = driver.map_or(
            json!({ "root": root }),
            |d| json!({ "driverPath": d, "root": root }),
        );
        let init = core.request("initialize", json!({ "processId": null, "rootUri": null, "capabilities": {}, "initializationOptions": options })).expect("initialize answers");
        assert_eq!(init["serverInfo"]["name"], "vnoc");
        core.notify("initialized", json!({}));
        core
    }

    fn send(&mut self, v: Value) {
        let body = serde_json::to_vec(&v).unwrap();
        write!(self.stdin, "Content-Length: {}\r\n\r\n", body.len()).unwrap();
        self.stdin.write_all(&body).unwrap();
        self.stdin.flush().unwrap();
    }

    fn notify(&mut self, method: &str, params: Value) {
        self.send(json!({ "jsonrpc": "2.0", "method": method, "params": params }));
    }

    fn request(&mut self, method: &str, params: Value) -> Result<Value, Value> {
        self.next += 1;
        let id = self.next;
        self.send(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        loop {
            let msg = self.read_frame();
            if let Some(method) = msg["method"].as_str() {
                if msg.get("id").is_some() {
                    self.answer_core_request(&msg);
                } else {
                    self.notifications
                        .push((method.to_string(), msg["params"].clone()));
                }
                continue;
            }
            assert_eq!(msg["id"], json!(id), "{msg}");
            return match msg.get("error") {
                Some(e) => Err(e.clone()),
                None => Ok(msg["result"].clone()),
            };
        }
    }

    /// The core asked the editor for something. Only `workspace/applyEdit` is expected.
    fn answer_core_request(&mut self, request: &Value) {
        assert_eq!(request["method"], "workspace/applyEdit", "{request}");
        self.edit_requests.push(request["params"].clone());
        let applied = self.editor_applies_edits;
        if applied {
            apply_document_changes(&request["params"]["edit"]["documentChanges"]);
        }
        self.send(
            json!({ "jsonrpc": "2.0", "id": request["id"], "result": { "applied": applied } }),
        );
    }

    /// The params of the next `method` notification (reading frames until it comes).
    fn wait_for(&mut self, method: &str) -> Value {
        if let Some(at) = self.notifications.iter().position(|(m, _)| m == method) {
            return self.notifications.remove(at).1;
        }
        loop {
            let msg = self.read_frame();
            match msg["method"].as_str() {
                Some(m) if m == method => return msg["params"].clone(),
                Some(_) if msg.get("id").is_some() => self.answer_core_request(&msg),
                Some(m) => self
                    .notifications
                    .push((m.to_string(), msg["params"].clone())),
                None => panic!("a response nobody asked for: {msg}"),
            }
        }
    }

    /// Panics if stdout holds anything but frames: the core's stdout IS the protocol.
    /// The next frame, or None when the core's output ended.
    fn read_frame_or_end(&mut self) -> Option<Value> {
        let mut line = String::new();
        if self.out.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let len: usize = line.strip_prefix("Content-Length:")?.trim().parse().ok()?;
        self.out.read_line(&mut String::new()).ok()?;
        let mut buf = vec![0u8; len];
        self.out.read_exact(&mut buf).ok()?;
        serde_json::from_slice(&buf).ok()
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
        self.out.read_line(&mut String::new()).unwrap();
        let mut buf = vec![0u8; len];
        self.out.read_exact(&mut buf).unwrap();
        serde_json::from_slice(&buf).unwrap()
    }

    fn finish(mut self) {
        self.request("shutdown", Value::Null).unwrap();
        self.notify("exit", Value::Null);
        assert!(
            self.child.wait().unwrap().success(),
            "the core exits cleanly after shutdown + exit"
        );
    }
}

/// A file's URI as an editor sends it (`file:///C:/…` on Windows: a path glued after `file://` is not one there).
fn file_uri(file: &std::path::Path) -> String {
    Url::from_file_path(file).unwrap().to_string()
}

/// Applies a `documentChanges` list of text edits to the files on disk (ASCII text: a character is a byte).
fn apply_document_changes(changes: &Value) {
    for change in changes.as_array().unwrap() {
        let path = Url::parse(change["textDocument"]["uri"].as_str().unwrap())
            .unwrap()
            .to_file_path()
            .unwrap();
        let mut text = std::fs::read_to_string(&path).unwrap();
        let starts: Vec<usize> = std::iter::once(0)
            .chain(text.match_indices('\n').map(|(i, _)| i + 1))
            .collect();
        let offset = |p: &Value| {
            starts[p["line"].as_u64().unwrap() as usize] + p["character"].as_u64().unwrap() as usize
        };
        for edit in change["edits"].as_array().unwrap().iter().rev() {
            text.insert_str(
                offset(&edit["range"]["start"]),
                edit["newText"].as_str().unwrap(),
            );
        }
        std::fs::write(path, text).unwrap();
    }
}

#[test]
fn unknown_messages_do_not_kill_the_core_and_the_lifecycle_ends_cleanly() {
    let mut core = Core::start(Some(driver_path()), &fixtures("lifecycle"));
    // unknown notifications, one under `$/` and one not (async-lsp's default would stop the loop on the second)
    core.notify("$/somethingNew", json!({}));
    core.notify(
        "workspace/didChangeConfiguration",
        json!({ "settings": {} }),
    );
    core.notify("vnoc/neverHeardOfIt", json!({ "x": 1 }));
    // an unknown request is an error, not silence and not a crash
    assert_eq!(
        core.request("vnoc/nope", json!({})).unwrap_err()["code"],
        -32601
    );
    // and the core still answers
    let pong = core.request("vnoc/ping", Value::Null).unwrap();
    assert_eq!(pong["pong"], true);
    assert_eq!(pong["pid"], json!(core.child.id()));
    // a request that takes nothing must not fail on HOW the client says so: null (above), absent, or [] (what vscode-languageclient sends)
    assert_eq!(core.request("vnoc/ping", json!([])).unwrap()["pong"], true);
    assert_eq!(core.request("vnoc/ping", json!({})).unwrap()["pong"], true);
    core.finish();
}

#[test]
fn the_structure_of_a_folder_comes_from_the_driver() {
    let root = fixtures("structure");
    let mut core = Core::start(Some(driver_path()), &root);
    let r = core
        .request("vnoc/structure", Value::Null)
        .expect("structure answers (is the driver built? `cd drivers/python && cargo build`)");

    let file = &r["root"]["children"][0];
    assert_eq!(r["root"]["kind"], "folder");
    assert_eq!(
        r["git_root"],
        json!(root),
        "no .git above the folder: the folder is the root"
    );
    assert_eq!(
        (file["kind"].as_str(), file["name"].as_str()),
        (Some("file"), Some("nested.py"))
    );
    // 15 definitions in the fixture; the tree nests them: top-level defs and classes under the file
    let top_level: Vec<&str> = file["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["name"].as_str().unwrap())
        .collect();
    assert_eq!(
        top_level,
        vec!["top", "Outer", "top", "cond", "cond", "decorated", "coro"]
    );
    assert_eq!(r["stats"]["files"], 1);
    assert_eq!(r["stats"]["classes"], 3); // Local, Outer, Outer.Nested
    assert_eq!(r["stats"]["functions"], 12);

    // keys (the real LocationKey, from vnoc-domain) are unique even for redefinitions
    let ids: Vec<&str> = file["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ids,
        vec![
            "nested.py::top",
            "nested.py::Outer",
            "nested.py::top#2",
            "nested.py::cond",
            "nested.py::cond#2",
            "nested.py::decorated",
            "nested.py::coro"
        ]
    );
    // nesting through <locals>: top > inner > deepest
    let inner = &file["children"][0]["children"][0];
    assert_eq!(inner["qualname"], "top.<locals>.inner");
    assert_eq!(
        inner["children"][0]["qualname"],
        "top.<locals>.inner.<locals>.deepest"
    );
    assert_eq!(r["truncated"], false);
    assert_eq!(r["failed"], json!([]));

    // the first build announces itself; asking again gives the same answer from the same revision
    assert_eq!(
        core.wait_for("vnoc/indexChanged")["revision"],
        r["revision"]
    );
    let again = core.request("vnoc/structure", Value::Null).unwrap();
    assert_eq!(
        (&again["root"], &again["revision"]),
        (&r["root"], &r["revision"])
    );
    core.finish();
}

#[test]
fn opening_a_subfolder_of_a_repo_keeps_ids_relative_to_the_git_root() {
    let repo = fixtures("subfolder-repo");
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    let sub = repo.join("services/api");
    std::fs::create_dir_all(&sub).unwrap();
    std::fs::rename(repo.join("nested.py"), sub.join("nested.py")).unwrap();

    let mut core = Core::start(Some(driver_path()), &sub);
    let r = core.request("vnoc/structure", Value::Null).unwrap();
    let file = &r["root"]["children"][0];
    assert_eq!(r["git_root"], json!(repo));
    assert_eq!(
        file["path"], "nested.py",
        "the editor opens it below the opened folder"
    );
    assert_eq!(
        file["id"], "services/api/nested.py",
        "the id starts at the git root"
    );
    assert_eq!(file["children"][0]["id"], "services/api/nested.py::top");
    core.finish();
}

#[test]
fn a_changed_file_is_read_again_and_a_new_file_appears() {
    let root = fixtures("changes");
    let mut core = Core::start(Some(driver_path()), &root);
    let first = core.request("vnoc/structure", Value::Null).unwrap();
    assert_eq!(
        core.wait_for("vnoc/indexChanged")["revision"],
        first["revision"]
    );

    // an edit: the editor reports the path, the core reads that file again and says so
    let edited = root.join("nested.py");
    let mut text = std::fs::read_to_string(&edited).unwrap();
    text.push_str("\ndef added_later():\n    pass\n");
    std::fs::write(&edited, text).unwrap();
    core.notify("vnoc/filesChanged", json!({ "paths": [edited] }));
    let changed = core.wait_for("vnoc/indexChanged");
    assert_eq!(
        changed["revision"].as_u64().unwrap(),
        first["revision"].as_u64().unwrap() + 1
    );
    let after = core.request("vnoc/structure", Value::Null).unwrap();
    assert_eq!(after["stats"]["functions"], 13);

    // a new file the editor did not even list (it is found by the walk), and a deleted one
    std::fs::write(root.join("fresh.py"), "def hello():\n    pass\n").unwrap();
    std::fs::remove_file(&edited).unwrap();
    core.notify("vnoc/filesChanged", json!({ "paths": [] }));
    core.wait_for("vnoc/indexChanged");
    let after = core.request("vnoc/structure", Value::Null).unwrap();
    assert_eq!(after["root"]["children"][0]["name"], "fresh.py");
    assert_eq!(
        (
            after["stats"]["files"].as_u64(),
            after["stats"]["functions"].as_u64()
        ),
        (Some(1), Some(1))
    );

    // a rebuild of unchanged code is quiet; two at once are not run twice
    core.notify("vnoc/rebuild", Value::Null);
    core.notify("vnoc/rebuild", Value::Null);
    let still = core.request("vnoc/structure", Value::Null).unwrap();
    assert_eq!(still["revision"], after["revision"]);
    core.finish();
}

/// The ids of a `vnoc/search` answer's node rows.
fn found_ids(answer: &Value) -> Vec<&str> {
    answer["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["id"].as_str().unwrap())
        .collect()
}

#[test]
fn search_answers_from_the_tree_before_and_after_a_change() {
    let root = fixtures("search");
    let mut core = Core::start(Some(driver_path()), &root);

    // asked at once, without waiting for the first build: it answers when the build is done
    let found = core
        .request("vnoc/search", json!({ "query": "method" }))
        .unwrap();
    let structure = core.request("vnoc/structure", Value::Null).unwrap();
    assert_eq!(found["revision"], structure["revision"]);
    let rows = found["nodes"].as_array().unwrap();
    // `Local.method` (a class inside `top`), `Outer.method` twice, `Outer.Nested.method`
    assert_eq!(rows.len(), 4, "{found}");
    for row in rows {
        assert_eq!(row["in_class"], true, "{row}");
        assert_eq!(row["tier"], 0, "{row}");
        assert_eq!(row["match"], json!([[0, 6]]), "{row}");
        assert_eq!(row["kind"], "function", "{row}");
        assert_eq!(row["path"], "nested.py", "{row}");
        assert!(row["line"].is_u64(), "{row}");
    }
    assert_eq!(found["nodes_total"], rows.len());
    assert_eq!(found["docs"], json!([]));
    assert_eq!(found["docs_total"], 0);
    assert_eq!(found["notes"], json!([]));

    // tier 3: the qualified name holds it, the name does not
    let found = core
        .request("vnoc/search", json!({ "query": "outer.meth" }))
        .unwrap();
    assert_eq!(
        found_ids(&found),
        ["nested.py::Outer.method", "nested.py::Outer.method#2"]
    );
    for row in found["nodes"].as_array().unwrap() {
        assert_eq!(row["tier"], 3, "{row}");
        assert_eq!(row["match"], json!([]), "{row}");
    }

    // the limit cuts the rows, not the count
    let found = core
        .request("vnoc/search", json!({ "query": "method", "nodes": 1 }))
        .unwrap();
    assert_eq!(found["nodes"].as_array().unwrap().len(), 1);
    assert!(found["nodes_total"].as_u64().unwrap() > 1, "{found}");

    // nothing typed finds nothing
    let found = core
        .request("vnoc/search", json!({ "query": "  " }))
        .unwrap();
    assert_eq!(
        (found["nodes"].clone(), found["nodes_total"].clone()),
        (json!([]), json!(0))
    );

    // a changed file: the next search is on the new index
    core.wait_for("vnoc/indexChanged");
    let edited = root.join("nested.py");
    let mut text = std::fs::read_to_string(&edited).unwrap();
    text.push_str("\n\ndef added_later(): pass\n");
    std::fs::write(&edited, text).unwrap();
    core.notify("vnoc/filesChanged", json!({ "paths": [edited] }));
    core.wait_for("vnoc/indexChanged");
    let found = core
        .request("vnoc/search", json!({ "query": "added_later" }))
        .unwrap();
    assert_eq!(found_ids(&found), ["nested.py::added_later"]);
    assert_eq!(found["nodes"][0]["tier"], 0);
    assert_eq!(
        found["revision"].as_u64().unwrap(),
        structure["revision"].as_u64().unwrap() + 1
    );
    core.finish();
}

/// The ids `vnoc/searchCards` says the query finds, with its revision.
fn search_cards(core: &mut Core, query: &str, ids: &[&str]) -> (Value, Vec<String>) {
    let answer = core
        .request("vnoc/searchCards", json!({ "query": query, "ids": ids }))
        .unwrap();
    let hits = answer["hits"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| h.as_str().unwrap().to_string())
        .collect();
    (answer["revision"].clone(), hits)
}

#[test]
fn search_cards_says_which_of_the_asked_ids_the_query_finds() {
    let root = fixtures("search-cards");
    let mut core = Core::start(Some(driver_path()), &root);
    // asked at once, before the first build is done: it answers when it is
    let ids = [
        "nested.py::Outer.method#2",
        "nested.py::Outer",
        "nested.py::Outer.method",
        "nested.py::not.a.node",
    ];
    let (revision, hits) = search_cards(&mut core, "outer.meth", &ids);
    assert_eq!(
        hits,
        ["nested.py::Outer.method#2", "nested.py::Outer.method"],
        "the two methods, in the order asked; not the class, not an id that is made up"
    );
    let found = core
        .request("vnoc/search", json!({ "query": "outer.meth" }))
        .unwrap();
    assert_eq!(revision, found["revision"]);

    // a pasted reference keeps its card bright, as it is `exact` in `vnoc/search`
    let (_, hits) = search_cards(&mut core, "nested.py:25", &ids);
    assert!(
        hits.is_empty(),
        "{hits:?}: that line is in `Outer.Nested.method`"
    );
    let (_, hits) = search_cards(
        &mut core,
        "nested.py:25",
        &["nested.py::Outer.Nested.method"],
    );
    assert_eq!(hits, ["nested.py::Outer.Nested.method"]);

    // nothing typed, and a value that means nothing: nothing is found
    assert!(search_cards(&mut core, "", &ids).1.is_empty());
    assert!(search_cards(&mut core, "kind:fnn outer", &ids).1.is_empty());
    // filters only
    let (_, hits) = search_cards(&mut core, "kind:class", &ids);
    assert_eq!(hits, ["nested.py::Outer"]);
    core.finish();
}

#[test]
fn search_filters_narrow_nodes_and_a_value_that_means_nothing_is_a_note() {
    let root = fixtures("search-filters");
    let mut core = Core::start(Some(driver_path()), &root);

    // a value that means nothing keeps no node and says why; it is not an error
    let found = core
        .request("vnoc/search", json!({ "query": "kind:fnn" }))
        .unwrap();
    assert_eq!(found["nodes"], json!([]), "{found}");
    assert_eq!(found["nodes_total"], 0);
    assert_eq!(
        found["notes"],
        json!(["`kind:fnn` is not a kind (folder, file, class, function, method)"])
    );

    // only filters: every node that passes, in reading order, at tier 0
    let found = core
        .request("vnoc/search", json!({ "query": "kind:method" }))
        .unwrap();
    let rows = found["nodes"].as_array().unwrap();
    assert_eq!(rows.len(), 4, "{found}");
    for row in rows {
        assert_eq!(row["in_class"], true, "{row}");
        assert_eq!(row["tier"], 0, "{row}");
        assert_eq!(row["match"], json!([]), "{row}");
    }
    assert_eq!(found["nodes_total"], 4);
    assert_eq!(found["notes"], json!([]));
    let structure = core.request("vnoc/structure", Value::Null).unwrap();
    let mut methods = Vec::new();
    fn walk<'a>(node: &'a Value, parent: &str, out: &mut Vec<&'a str>) {
        for child in node["children"].as_array().unwrap() {
            let kind = child["kind"].as_str().unwrap();
            if kind == "function" && parent == "class" {
                out.push(child["id"].as_str().unwrap());
            }
            walk(child, kind, out);
        }
    }
    walk(&structure["root"], "", &mut methods);
    assert_eq!(found_ids(&found), methods, "the tree's reading order");

    // a filter and a word: the word's tiers, on the nodes that pass
    let found = core
        .request(
            "vnoc/search",
            json!({ "query": "kind:class in:nested.py nested" }),
        )
        .unwrap();
    assert!(!found_ids(&found).is_empty(), "{found}");
    for row in found["nodes"].as_array().unwrap() {
        assert_eq!(row["kind"], "class", "{row}");
        assert_eq!(row["path"], "nested.py", "{row}");
    }
    let found = core
        .request("vnoc/search", json!({ "query": "kind:class in:other/" }))
        .unwrap();
    assert_eq!(found["nodes"], json!([]), "{found}");
    assert_eq!(
        found["notes"],
        json!([]),
        "a filter that keeps nothing is not a note"
    );
    core.finish();
}

/// The first row of a `vnoc/search` answer and how many rows have its id, as `(id, exact, copies)`.
fn first_row(answer: &Value) -> Option<(String, bool, usize)> {
    let rows = answer["nodes"].as_array().unwrap();
    let first = rows.first()?;
    let id = first["id"].as_str().unwrap();
    let copies = rows.iter().filter(|r| r["id"] == id).count();
    Some((id.to_string(), first["exact"].as_bool().unwrap(), copies))
}

/// The ids of the rows that are marked `exact`.
fn exact_ids(answer: &Value) -> Vec<&str> {
    answer["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["exact"] == true)
        .map(|r| r["id"].as_str().unwrap())
        .collect()
}

#[test]
fn a_pasted_reference_finds_its_node_first() {
    let root = fixtures("search-reference");
    let (outer, gone) = ("0000000000000000000000000D", "0000000000000000000000000E");
    let mut core = Core::start(Some(driver_path()), &root);
    let ask = |core: &mut Core, query: &str| {
        core.request("vnoc/search", json!({ "query": query }))
            .unwrap()
    };

    // a file and a line: the innermost def that holds it, else the file (lines are 1-based, as an editor shows them)
    let at = |core: &mut Core, query: &str| {
        let found = core
            .request("vnoc/search", json!({ "query": query }))
            .unwrap();
        (first_row(&found), exact_ids(&found).len())
    };
    let rows: &[(&str, &str)] = &[
        (
            "nested.py:8",
            "nested.py::top.<locals>.inner.<locals>.deepest",
        ),
        ("nested.py:25", "nested.py::Outer.Nested.method"),
        ("nested.py:28", "nested.py::Outer.method#2"),
        ("nested.py:25:9", "nested.py::Outer.Nested.method"),
        ("nested.py:3", "nested.py"),
        ("nested.py:999", "nested.py"),
        ("nested.py:0", "nested.py"),
        ("nested.py::Outer.method#2", "nested.py::Outer.method#2"),
        ("nested.py::Outer.method", "nested.py::Outer.method"),
        ("nested.py::", "nested.py"),
    ];
    for (query, id) in rows {
        let (first, exact_rows) = at(&mut core, query);
        assert_eq!(first, Some((id.to_string(), true, 1)), "{query}");
        assert_eq!(exact_rows, 1, "{query}: only the first row is exact");
    }

    // an absolute path is the same as the path relative to the opened folder
    let absolute = format!("{}:25", root.join("nested.py").display());
    assert_eq!(
        first_row(&ask(&mut core, &absolute)),
        Some(("nested.py::Outer.Nested.method".to_string(), true, 1)),
        "{absolute}"
    );
    let absolute = format!("{}::Outer", root.join("nested.py").display());
    assert_eq!(
        first_row(&ask(&mut core, &absolute)),
        Some(("nested.py::Outer".to_string(), true, 1)),
        "{absolute}"
    );

    // a reference to nothing marks no row, and the words still find what they find
    for query in [
        "nested.py::Nope",
        "other.py:3",
        "../nested.py:3",
        "/not/under/the/folder.py:3",
        "nested.py::Outer.method#9",
    ] {
        let found = ask(&mut core, query);
        assert_eq!(exact_ids(&found), Vec::<&str>::new(), "{query}");
    }
    // as words nothing holds it either: no rows, and no crash
    assert_eq!(ask(&mut core, "nested.py::Nope")["nodes"], json!([]));

    // a bare path is not tried as a reference: the path tiers find it, none is exact
    let found = ask(&mut core, "nested.py");
    assert!(!found_ids(&found).is_empty());
    assert_eq!(exact_ids(&found), Vec::<&str>::new());

    // an ID: a record anchored at `nested.py::Outer`
    write_record(&root, outer, "nested.py", "Outer");
    write_record(&root, gone, "nested.py", "Gone");
    tell_core_about_vnoc(&mut core, &root);
    structure_when(&mut core, |s| {
        fn has(node: &Value, id: &str) -> bool {
            node["node_id"] == id
                || node["children"]
                    .as_array()
                    .is_some_and(|c| c.iter().any(|n| has(n, id)))
        }
        has(&s["root"], outer)
            && s["missing"]
                .as_array()
                .unwrap()
                .iter()
                .any(|m| m["id"] == gone)
    });
    for text in [outer.to_string(), outer.to_lowercase()] {
        let found = ask(&mut core, &text);
        assert_eq!(
            first_row(&found),
            Some(("nested.py::Outer".to_string(), true, 1)),
            "{text}"
        );
    }
    // a Missing ID marks no row, and does not crash; the core still answers
    for text in [gone.to_string(), gone.to_lowercase()] {
        let found = ask(&mut core, &text);
        assert_eq!(exact_ids(&found), Vec::<&str>::new(), "{text}");
    }
    // an ID nobody knows
    let found = ask(&mut core, "0000000000000000000000000Z");
    assert_eq!(exact_ids(&found), Vec::<&str>::new());

    // a reference with a filter: the node is first though the filter would drop it (04 §4, 01 §3)
    let found = ask(&mut core, "nested.py:25 kind:fn");
    assert_eq!(
        exact_ids(&found),
        Vec::<&str>::new(),
        "two tokens are not a reference"
    );
    core.finish();
}

/// `pkg/nested.py` is a file, `pkg/` a folder: a path with a `/` is a reference, so the file or the folder is first, and exact.
#[test]
fn a_pasted_path_puts_its_file_or_folder_first() {
    let root = fixtures("search-bare-path");
    std::fs::create_dir_all(root.join("pkg")).unwrap();
    std::fs::rename(root.join("nested.py"), root.join("pkg/nested.py")).unwrap();
    let mut core = Core::start(Some(driver_path()), &root);
    let mut ask = |query: &str| {
        let found = core
            .request("vnoc/search", json!({ "query": query }))
            .unwrap();
        (first_row(&found), exact_ids(&found).len())
    };
    for (query, id) in [
        ("pkg/nested.py", "pkg/nested.py"),
        ("./pkg/nested.py", "pkg/nested.py"),
        ("pkg/", "pkg"),
        ("pkg/nested.py#L25", "pkg/nested.py::Outer.Nested.method"),
        ("pkg/nested.py:L25", "pkg/nested.py::Outer.Nested.method"),
        (
            "pkg/nested.py#L25-L28",
            "pkg/nested.py::Outer.Nested.method",
        ),
        (
            "File \"pkg/nested.py\", line 25, in method",
            "pkg/nested.py::Outer.Nested.method",
        ),
    ] {
        let (first, exact_rows) = ask(query);
        assert_eq!(first, Some((id.to_string(), true, 1)), "{query}");
        assert_eq!(exact_rows, 1, "{query}");
    }
    // a path that names nothing marks no row
    for query in ["pkg/none.py", "nope/", "pkg/nested.py#Lx"] {
        assert_eq!(ask(query).1, 0, "{query}");
    }
    core.finish();
}

/// A folder below the git root is open: the pasted path is tried relative to it, as a repo path, and with its name dropped; a file name alone
/// needs exactly one file of that name.
#[test]
fn a_pasted_path_is_tried_against_each_base_then_a_file_name() {
    let repo = fixtures("search-bases");
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    let svc = repo.join("svc");
    std::fs::create_dir_all(svc.join("pkg")).unwrap();
    std::fs::create_dir_all(svc.join("other")).unwrap();
    std::fs::rename(repo.join("nested.py"), svc.join("pkg/nested.py")).unwrap();
    std::fs::copy(svc.join("pkg/nested.py"), svc.join("other/nested.py")).unwrap();
    std::fs::write(svc.join("pkg/only_here.py"), "def solo():\n    pass\n").unwrap();
    let mut core = Core::start(Some(driver_path()), &svc);
    let mut ask = |query: &str| {
        let found = core
            .request("vnoc/search", json!({ "query": query }))
            .unwrap();
        (first_row(&found), exact_ids(&found).len())
    };
    let method = "svc/pkg/nested.py::Outer.Nested.method";
    let rows = [
        // relative to the opened folder
        ("pkg/nested.py:25", method),
        // as a repo path, the tree's own ids
        ("svc/pkg/nested.py:25", method),
        ("svc/pkg/nested.py#L25", method),
        ("svc/pkg/nested.py::Outer.Nested.method", method),
        ("svc/pkg/nested.py::Outer", "svc/pkg/nested.py::Outer"),
        ("svc/pkg/nested.py", "svc/pkg/nested.py"),
        ("svc/pkg/", "svc/pkg"),
        // a file name alone, when only one file has it (a bare name is no reference in the box: the path tiers find it)
        ("only_here.py:2", "svc/pkg/only_here.py::solo"),
        ("only_here.py::solo", "svc/pkg/only_here.py::solo"),
    ];
    for (query, id) in rows {
        let (first, exact_rows) = ask(query);
        assert_eq!(first, Some((id.to_string(), true, 1)), "{query}");
        assert_eq!(exact_rows, 1, "{query}");
    }
    // two files have the name: nothing is exact, the words still find
    for query in ["nested.py:25", "nested.py::Outer"] {
        assert_eq!(ask(query).1, 0, "{query}");
    }
    core.finish();
}

/// A reference pasted with the opened folder's own name in front (no git folder, so the root is the opened folder and only that try can find it).
#[test]
fn a_pasted_path_may_start_with_the_opened_folders_name() {
    let root = fixtures("search-folder-name");
    std::fs::create_dir_all(root.join("pkg")).unwrap();
    std::fs::rename(root.join("nested.py"), root.join("pkg/nested.py")).unwrap();
    let name = root.file_name().unwrap().to_str().unwrap().to_string();
    let mut core = Core::start(Some(driver_path()), &root);
    for (query, id) in [
        (
            format!("{name}/pkg/nested.py:25"),
            "pkg/nested.py::Outer.Nested.method",
        ),
        (
            format!("{name}/pkg/nested.py::Outer"),
            "pkg/nested.py::Outer",
        ),
        (format!("{name}/pkg/nested.py"), "pkg/nested.py"),
        (format!("{name}/pkg/"), "pkg"),
    ] {
        let found = core
            .request("vnoc/search", json!({ "query": query }))
            .unwrap();
        assert_eq!(
            first_row(&found),
            Some((id.to_string(), true, 1)),
            "{query}"
        );
    }
    core.finish();
}

/// Lines of `nested.py` that are not a statement of a body, and what the driver's ranges make of them. The rule is the plan's (the innermost def
/// whose range holds the line, else the file), not bent: a def's range starts at its decorator and ends at its last line, so a blank line
/// inside a def belongs to it, and one between two defs, or an `else:`, to the file.
#[test]
fn a_line_that_is_not_in_a_body_gives_what_the_ranges_hold() {
    let root = fixtures("search-reference-lines");
    let mut core = Core::start(Some(driver_path()), &root);
    let rows: &[(u32, &str, &str)] = &[
        (1, "nested.py", "the docstring, before any def"),
        (4, "nested.py", "a blank line before the first def"),
        (5, "nested.py::top", "a `def` line is its def's"),
        (
            9,
            "nested.py::top.<locals>.inner",
            "a blank line inside `inner`, after `deepest` ended",
        ),
        (
            11,
            "nested.py::top",
            "a blank line inside `top`, after `inner` ended",
        ),
        (
            17,
            "nested.py",
            "a blank line after `top` ended, before `Outer`",
        ),
        (
            27,
            "nested.py::Outer.method#2",
            "the line with a comment after the def",
        ),
        (29, "nested.py", "a blank line after `Outer` ended"),
        (31, "nested.py::top#2", "the second `top`"),
        (35, "nested.py", "an `if` line holds no def"),
        (36, "nested.py::cond", "the first twin"),
        (38, "nested.py", "an `else:` line holds no def"),
        (39, "nested.py::cond#2", "the second twin"),
        (42, "nested.py", "a blank line before a decorated def"),
        (
            43,
            "nested.py::decorated",
            "the decorator's line: the range starts there",
        ),
        (
            44,
            "nested.py::decorated",
            "the `def` line under the decorator",
        ),
        (46, "nested.py", "a blank line after `decorated`"),
        (48, "nested.py::coro", "an `async def`"),
        (49, "nested.py::coro", "the last line of the file"),
    ];
    for (line, id, why) in rows {
        let found = core
            .request(
                "vnoc/search",
                json!({ "query": format!("nested.py:{line}") }),
            )
            .unwrap();
        assert_eq!(
            first_row(&found),
            Some((id.to_string(), true, 1)),
            "nested.py:{line}: {why}"
        );
    }
    core.finish();
}

#[test]
fn a_missing_driver_is_a_clear_error_and_the_core_stays_up() {
    let mut core = Core::start(None, &fixtures("nodriver"));
    let e = core.request("vnoc/structure", Value::Null).unwrap_err();
    assert!(
        e["message"]
            .as_str()
            .unwrap()
            .contains("no driver is configured"),
        "{e}"
    );
    core.finish();

    let mut core = Core::start(
        Some(PathBuf::from("/definitely/not/a/driver")),
        &fixtures("baddriver"),
    );
    let e = core.request("vnoc/structure", Value::Null).unwrap_err();
    assert!(
        e["message"]
            .as_str()
            .unwrap()
            .contains("is not at /definitely/not/a/driver"),
        "{e}"
    );
    assert_eq!(
        core.request("vnoc/ping", Value::Null).unwrap()["pong"],
        true,
        "still alive"
    );
    core.finish();
}

#[test]
fn a_folder_that_does_not_exist_is_an_error_not_a_crash() {
    let mut core = Core::start(
        Some(driver_path()),
        std::path::Path::new("/definitely/not/a/folder"),
    );
    let e = core.request("vnoc/structure", Value::Null).unwrap_err();
    assert!(
        e["message"].as_str().unwrap().contains("not a folder"),
        "{e}"
    );
    assert_eq!(
        core.request("vnoc/ping", Value::Null).unwrap()["pong"],
        true
    );
    core.finish();
}

const ORDERS: &str = "class OrderService:\n    def parse_order(self, raw):\n        return raw\n\n    def other(self):\n        pass\n";

/// A project with one file, `orders.py`, opened in a core that is ready.
fn orders_project(label: &str, vnoc_toml: Option<&str>) -> (Core, PathBuf) {
    let root = std::env::temp_dir().join(format!("vnoc-attach-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    testdir::remove_at_end(&root);
    std::fs::create_dir_all(root.join(".vnoc")).unwrap();
    std::fs::write(root.join("orders.py"), ORDERS).unwrap();
    match vnoc_toml {
        Some(text) => std::fs::write(root.join(".vnoc/vnoc.toml"), text).unwrap(),
        None => std::fs::remove_dir_all(root.join(".vnoc")).unwrap(),
    }
    let mut core = Core::start(Some(driver_path()), &root);
    core.request("vnoc/structure", Value::Null).unwrap();
    (core, root)
}

fn attach_params(root: &std::path::Path, key: &str, title: &str, markers: Option<bool>) -> Value {
    let file = root.join("orders.py");
    json!({ "key": key, "title": title, "markers": markers, "document": { "uri": file_uri(&file), "version": 3, "text": std::fs::read_to_string(&file).unwrap() } })
}

#[test]
fn attaching_a_doc_writes_the_id_the_node_and_the_doc() {
    let (mut core, root) = orders_project("full", None);
    assert_eq!(
        core.request("vnoc/projectInfo", Value::Null).unwrap(),
        json!({ "initialized": false, "markers": true })
    );

    let key = "orders.py::OrderService.parse_order";
    let r = core
        .request(
            "vnoc/attach",
            attach_params(&root, key, "Why we parse twice", Some(true)),
        )
        .expect("attach answers");
    let id = r["id"].as_str().unwrap().to_string();
    assert_eq!(
        (r["id_in_code"].as_bool(), r["notice"].is_null()),
        (Some(true), true)
    );

    // the editor was asked once, for a versioned edit of that document
    assert_eq!(core.edit_requests.len(), 1);
    assert_eq!(
        core.edit_requests[0]["edit"]["documentChanges"][0]["textDocument"]["version"],
        3
    );
    // the ID line is in the code, in the docstring that was added
    let code = std::fs::read_to_string(root.join("orders.py")).unwrap();
    assert!(
        code.contains(&format!(
            "def parse_order(self, raw):\n        \"\"\"ID: {id}\"\"\"\n"
        )),
        "{code}"
    );

    // .vnoc/ was set up and the node and doc are where the plan says
    let (shard, node) = (
        &id[24..],
        root.join(".vnoc").join("nodes").join(&id[24..]).join(&id),
    );
    assert!(
        root.join(".vnoc/vnoc.toml").is_file() && root.join(".vnoc/.gitignore").is_file(),
        "{shard}"
    );
    let toml = std::fs::read_to_string(node.join("node.toml")).unwrap();
    assert!(
        toml.contains("path = \"orders.py\"")
            && toml.contains("qualname = \"OrderService.parse_order\"")
            && toml.contains("id_in_code = \"yes\"")
            && toml.contains("kind = \"function\""),
        "{toml}"
    );
    assert_eq!(
        std::path::Path::new(r["doc"].as_str().unwrap()),
        node.join("why-we-parse-twice.md")
    );
    assert!(
        std::fs::read_to_string(node.join("why-we-parse-twice.md"))
            .unwrap()
            .starts_with(&format!(
                "---\nnode: {id}\nhint: {key}\n---\n# Why we parse twice"
            ))
    );
    assert_eq!(
        core.request("vnoc/projectInfo", Value::Null).unwrap(),
        json!({ "initialized": true, "markers": true })
    );

    // a second doc on the same function: same ID, no new edit, no new question
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [root.join("orders.py")] }),
    );
    core.wait_for("vnoc/indexChanged");
    let second = core
        .request("vnoc/attach", attach_params(&root, key, "Edge cases", None))
        .unwrap();
    assert_eq!(second["id"], json!(id));
    assert_eq!(core.edit_requests.len(), 1);
    assert!(second["doc"].as_str().unwrap().ends_with("edge-cases.md"));
    core.finish();
}

/// `vnoc tour …` in the project (the command line, as another process: an agent writing a tour while the core is open), with `stdin` for its body.
fn tour_command(root: &std::path::Path, args: &[&str], stdin: &str) -> (bool, String) {
    let mut child = Command::new(env!("CARGO_BIN_EXE_vnoc"))
        .current_dir(root)
        .env_remove("VNOC_DRIVER")
        .env_remove("VNOC_DRIVERS")
        .arg("--driver")
        .arg(driver_path())
        .arg("tour")
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(stdin.as_bytes());
    let out = child.wait_with_output().unwrap();
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), said)
}

#[test]
fn an_attach_through_the_editor_tells_the_tours_of_the_file_where_their_lines_went() {
    // The editor's sink: the core asks the editor to apply the edit (here a stand-in that writes the file), and after it the tours with a stop in
    // that file get a `rebase` record, so the ID line the core just wrote does not make them stale. (`tests/cli.rs` covers the disk's sink.)
    let (mut core, root) = orders_project("rebase", Some("format = 1\n"));
    let (ok, said) = tour_command(
        &root,
        &[
            "start",
            "--title",
            "orders",
            "--question",
            "what do orders do",
            "--json",
        ],
        "",
    );
    assert!(ok, "{said}");
    let started: Value = serde_json::from_str(&said).unwrap();
    let tour = started["tour"].as_str().unwrap().to_string();
    for (node, text) in [
        (
            "orders.py::OrderService.parse_order",
            "parse_order hands back the raw request unchanged, for now.\n",
        ),
        (
            "orders.py::OrderService.other",
            "other does nothing yet, and is here so there is a second stop after the first.\n",
        ),
    ] {
        let (ok, said) = tour_command(&root, &["add", &tour, node, "--body-file", "-"], text);
        assert!(ok, "{node}: {said}");
    }
    assert!(tour_command(&root, &["check"], "").1.contains("all fresh"));

    let key = "orders.py::OrderService.parse_order";
    core.request("vnoc/attach", attach_params(&root, key, "Why", Some(true)))
        .expect("attach answers");
    assert_eq!(core.edit_requests.len(), 1, "the editor applied the edit");
    let code = std::fs::read_to_string(root.join("orders.py")).unwrap();
    assert_eq!(code.lines().count(), ORDERS.lines().count() + 1, "{code}");

    let file =
        std::fs::read_to_string(root.join(format!(".vnoc/local/tours/{tour}.jsonl"))).unwrap();
    let rebase: Value = serde_json::from_str(
        file.lines()
            .find(|l| l.contains(r#""type":"rebase""#))
            .expect("a rebase record"),
    )
    .unwrap();
    // `parse_order` 2-3 is 2-4 now; `other` moved down by one: 5-6 is 6-7
    assert_eq!(rebase["steps"]["s1"]["lines"], json!([2, 4]));
    assert_eq!(rebase["steps"]["s2"]["lines"], json!([6, 7]));
    let (ok, said) = tour_command(&root, &["check", "--again"], "");
    assert!(ok && said.contains("all fresh"), "{said}");
    core.finish();
}

#[test]
fn a_marker_that_cannot_be_written_does_not_stop_the_attach() {
    let (mut core, root) = orders_project("refused", None);
    core.editor_applies_edits = false; // the document changed meanwhile, or the user undid it
    let r = core
        .request(
            "vnoc/attach",
            attach_params(&root, "orders.py::OrderService.other", "Notes", Some(true)),
        )
        .unwrap();
    assert_eq!(r["id_in_code"], false);
    assert!(
        r["notice"].as_str().unwrap().contains("attached by name"),
        "{r}"
    );
    assert_eq!(
        std::fs::read_to_string(root.join("orders.py")).unwrap(),
        ORDERS,
        "the code is untouched"
    );
    let node = root
        .join(".vnoc/nodes")
        .join(&r["id"].as_str().unwrap()[24..])
        .join(r["id"].as_str().unwrap());
    assert!(
        std::fs::read_to_string(node.join("node.toml"))
            .unwrap()
            .contains("id_in_code = \"no\"")
    );
    assert!(node.join("notes.md").is_file());
    core.finish();
}

#[test]
fn a_project_set_to_no_ids_never_touches_the_code() {
    let (mut core, root) = orders_project("none", Some("format = 1\n[ids]\ndefault = \"none\"\n"));
    let r = core
        .request(
            "vnoc/attach",
            attach_params(&root, "orders.py::OrderService.other", "Notes", None),
        )
        .unwrap();
    assert_eq!(
        (r["id_in_code"].as_bool(), r["notice"].is_null()),
        (Some(false), true),
        "off is a choice, not a failure"
    );
    assert!(core.edit_requests.is_empty());
    assert_eq!(
        std::fs::read_to_string(root.join("orders.py")).unwrap(),
        ORDERS
    );
    core.finish();
}

#[test]
fn attach_refuses_what_is_not_in_the_index_or_not_that_document() {
    let (mut core, root) = orders_project("refuse", None);
    let e = core
        .request(
            "vnoc/attach",
            attach_params(&root, "orders.py::Nope", "x", None),
        )
        .unwrap_err();
    assert!(
        e["message"].as_str().unwrap().contains("not in the index"),
        "{e}"
    );
    let mut wrong = attach_params(&root, "orders.py::OrderService.other", "x", None);
    wrong["document"]["uri"] = json!("file:///somewhere/else.py");
    assert!(
        core.request("vnoc/attach", wrong).unwrap_err()["message"]
            .as_str()
            .unwrap()
            .contains("not the file")
    );
    assert!(
        !root.join(".vnoc").exists(),
        "a refused attach writes nothing"
    );
    core.finish();
}

/// The first node of a tree of `orders.py`: the file's children, by name.
fn def_named<'a>(structure: &'a Value, name: &str) -> &'a Value {
    structure["root"]["children"][0]["children"]
        .as_array()
        .and_then(|nodes| {
            nodes
                .iter()
                .flat_map(|n| {
                    std::iter::once(n).chain(n["children"].as_array().into_iter().flatten())
                })
                .find(|n| n["name"] == name)
        })
        .unwrap_or_else(|| panic!("no node `{name}` in {structure}"))
}

#[test]
fn a_documented_node_is_found_again_after_a_rename_and_a_move() {
    let (mut core, root) = orders_project("refind", None);
    let key = "orders.py::OrderService.parse_order";
    core.request(
        "vnoc/attach",
        attach_params(&root, key, "Why we parse twice", Some(true)),
    )
    .unwrap();
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [root.join("orders.py")] }),
    );

    // the tree shows the id, the count and a marker link
    let shown = loop {
        core.wait_for("vnoc/indexChanged");
        let s = core.request("vnoc/structure", Value::Null).unwrap();
        if def_named(&s, "parse_order")["link"] == "marker" {
            break s;
        }
    };
    let node = def_named(&shown, "parse_order");
    assert_eq!(node["docs"], 1);
    let id = node["node_id"].as_str().unwrap().to_string();
    assert_eq!(def_named(&shown, "other")["docs"], 0);

    // the doc list comes from the files
    let docs = core.request("vnoc/docs", json!({ "id": id })).unwrap();
    assert_eq!(
        (docs[0]["file"].as_str(), docs[0]["title"].as_str()),
        (Some("why-we-parse-twice.md"), Some("Why we parse twice"))
    );

    // rename the function AND move it to another file; the ID line travels with it
    let code = std::fs::read_to_string(root.join("orders.py")).unwrap();
    let moved = code.replace("parse_order", "parse_payload");
    std::fs::write(
        root.join("orders.py"),
        ORDERS.replace(
            "    def parse_order(self, raw):\n        return raw\n\n",
            "",
        ),
    )
    .unwrap();
    let body_start = moved.find("    def parse_payload").unwrap();
    let body_end = moved.find("    def other").unwrap();
    std::fs::write(
        root.join("payments.py"),
        format!("class Payments:\n{}", &moved[body_start..body_end]),
    )
    .unwrap();
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [root.join("orders.py"), root.join("payments.py")] }),
    );
    let after = loop {
        core.wait_for("vnoc/indexChanged");
        let s = core.request("vnoc/structure", Value::Null).unwrap();
        if s["stats"]["files"] == 2 {
            break s;
        }
    };
    let found =
        after["root"]["children"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|f| {
                f["children"].as_array().unwrap().iter().flat_map(|c| {
                    std::iter::once(c).chain(c["children"].as_array().unwrap().iter())
                })
            })
            .find(|n| n["node_id"] == json!(id))
            .expect("the node is still found");
    assert_eq!(
        (
            found["name"].as_str(),
            found["path"].as_str(),
            found["link"].as_str(),
            found["docs"].as_u64()
        ),
        (
            Some("parse_payload"),
            Some("payments.py"),
            Some("marker"),
            Some(1)
        )
    );
    core.finish();
}

/// The first node in the tree (any depth) that `pred` accepts.
fn find_node<'a>(node: &'a Value, pred: &dyn Fn(&Value) -> bool) -> Option<&'a Value> {
    if pred(node) {
        return Some(node);
    }
    node["children"]
        .as_array()?
        .iter()
        .find_map(|child| find_node(child, pred))
}

/// Waits for index changes until the tree satisfies `ready`, and returns that tree.
fn structure_when(core: &mut Core, ready: impl Fn(&Value) -> bool) -> Value {
    loop {
        let s = core.request("vnoc/structure", Value::Null).unwrap();
        if ready(&s) {
            return s;
        }
        core.wait_for("vnoc/indexChanged");
    }
}

#[test]
fn a_file_gets_a_header_comment_and_is_found_again_after_a_rename() {
    let (mut core, root) = orders_project("file", None);
    let r = core
        .request(
            "vnoc/attach",
            attach_params(&root, "orders.py", "About orders", Some(true)),
        )
        .expect("attach answers");
    let id = r["id"].as_str().unwrap().to_string();
    assert_eq!(
        (r["id_in_code"].as_bool(), r["notice"].is_null()),
        (Some(true), true)
    );
    assert_eq!(core.edit_requests.len(), 1, "one edit of the open document");
    assert_eq!(
        std::fs::read_to_string(root.join("orders.py")).unwrap(),
        format!("# FileID: {id}\n{ORDERS}")
    );

    let node = root.join(".vnoc/nodes").join(&id[24..]).join(&id);
    let toml = std::fs::read_to_string(node.join("node.toml")).unwrap();
    assert!(
        toml.contains("path = \"orders.py\"")
            && toml.contains("qualname = \"\"")
            && toml.contains("id_in_code = \"yes\"")
            && toml.contains("kind = \"file\""),
        "{toml}"
    );
    assert!(
        std::fs::read_to_string(node.join("about-orders.md"))
            .unwrap()
            .contains("hint: orders.py\n")
    );

    // saved: the tree shows the file with its doc, found by its marker
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [root.join("orders.py")] }),
    );
    let shown = structure_when(&mut core, |s| s["root"]["children"][0]["link"] == "marker");
    assert_eq!(
        (
            shown["root"]["children"][0]["node_id"].as_str(),
            shown["root"]["children"][0]["docs"].as_u64()
        ),
        (Some(id.as_str()), Some(1))
    );

    // renamed in the terminal: the comment travels with the file
    std::fs::rename(root.join("orders.py"), root.join("billing.py")).unwrap();
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [root.join("orders.py"), root.join("billing.py")] }),
    );
    let after = structure_when(&mut core, |s| {
        s["root"]["children"][0]["name"] == "billing.py"
    });
    let file = &after["root"]["children"][0];
    assert_eq!(
        (
            file["node_id"].as_str(),
            file["link"].as_str(),
            file["docs"].as_u64()
        ),
        (Some(id.as_str()), Some("marker"), Some(1))
    );
    core.finish();
}

#[test]
fn a_folder_gets_a_marker_file_and_is_found_again_after_a_move() {
    let (mut core, root) = orders_project("folder", None);
    std::fs::create_dir_all(root.join("pkg")).unwrap();
    std::fs::write(root.join("pkg/m.py"), "def f():\n    pass\n").unwrap();
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [root.join("pkg/m.py")] }),
    );
    structure_when(&mut core, |s| s["stats"]["files"] == 2);

    let r = core
        .request(
            "vnoc/attach",
            json!({ "key": "pkg", "title": "The pkg folder", "markers": true }),
        )
        .expect("a folder needs no document");
    let id = r["id"].as_str().unwrap().to_string();
    assert_eq!(
        (r["id_in_code"].as_bool(), r["notice"].is_null()),
        (Some(true), true)
    );
    assert!(
        core.edit_requests.is_empty(),
        "the core writes the marker itself"
    );
    let marker = std::fs::read_to_string(root.join("pkg/.vnoc-id")).unwrap();
    assert!(marker.contains(&format!("id = \"{id}\"")), "{marker}");
    let node = root.join(".vnoc/nodes").join(&id[24..]).join(&id);
    assert!(
        std::fs::read_to_string(node.join("node.toml"))
            .unwrap()
            .contains("path = \"pkg\"")
            && std::fs::read_to_string(node.join("node.toml"))
                .unwrap()
                .contains("kind = \"folder\"")
    );

    let shown = structure_when(&mut core, |s| {
        find_node(&s["root"], &|n| n["id"] == "pkg").is_some_and(|n| n["link"] == "marker")
    });
    assert_eq!(
        find_node(&shown["root"], &|n| n["id"] == "pkg").unwrap()["docs"],
        1
    );

    // moved and renamed in the terminal; the marker file went along inside it
    std::fs::create_dir_all(root.join("core")).unwrap();
    std::fs::rename(root.join("pkg"), root.join("core/pkg2")).unwrap();
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [root.join("core/pkg2/.vnoc-id")] }),
    );
    let after = structure_when(&mut core, |s| {
        find_node(&s["root"], &|n| n["id"] == "core/pkg2").is_some()
    });
    let folder = find_node(&after["root"], &|n| n["id"] == "core/pkg2").unwrap();
    assert_eq!(
        (
            folder["node_id"].as_str(),
            folder["link"].as_str(),
            folder["docs"].as_u64()
        ),
        (Some(id.as_str()), Some("marker"), Some(1))
    );

    // a second doc on the same folder reuses its ID and does not touch the marker
    let second = core
        .request(
            "vnoc/attach",
            json!({ "key": "core/pkg2", "title": "More" }),
        )
        .unwrap();
    assert_eq!(second["id"], json!(id));
    core.finish();
}

#[test]
fn a_folder_marker_that_cannot_be_read_is_never_overwritten() {
    let (mut core, root) = orders_project("badmarker", None);
    std::fs::create_dir_all(root.join("pkg")).unwrap();
    std::fs::write(root.join("pkg/m.py"), "x = 1\n").unwrap();
    std::fs::write(root.join("pkg/.vnoc-id"), "id = [").unwrap();
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [root.join("pkg/m.py")] }),
    );
    structure_when(&mut core, |s| s["stats"]["files"] == 2);

    let r = core
        .request(
            "vnoc/attach",
            json!({ "key": "pkg", "title": "Notes", "markers": true }),
        )
        .unwrap();
    assert_eq!(r["id_in_code"], false);
    assert!(r["notice"].as_str().unwrap().contains("cannot read"), "{r}");
    assert_eq!(
        std::fs::read_to_string(root.join("pkg/.vnoc-id")).unwrap(),
        "id = [",
        "the unreadable file is left as it was"
    );
    core.finish();
}

#[test]
fn with_ids_off_a_file_is_attached_by_path_and_goes_missing_when_renamed() {
    let (mut core, root) =
        orders_project("filenone", Some("format = 1\n[ids]\ndefault = \"none\"\n"));
    let r = core
        .request(
            "vnoc/attach",
            attach_params(&root, "orders.py", "Notes", None),
        )
        .unwrap();
    assert_eq!(
        (r["id_in_code"].as_bool(), r["notice"].is_null()),
        (Some(false), true)
    );
    assert!(core.edit_requests.is_empty());
    assert_eq!(
        std::fs::read_to_string(root.join("orders.py")).unwrap(),
        ORDERS
    );

    core.notify("vnoc/filesChanged", json!({ "paths": [] }));
    let shown = structure_when(&mut core, |s| s["root"]["children"][0]["link"] == "name");
    assert_eq!(shown["root"]["children"][0]["docs"], 1, "found by its path");

    std::fs::rename(root.join("orders.py"), root.join("billing.py")).unwrap();
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [root.join("orders.py"), root.join("billing.py")] }),
    );
    let after = structure_when(&mut core, |s| {
        s["root"]["children"][0]["name"] == "billing.py"
    });
    assert_eq!(
        after["root"]["children"][0]["node_id"],
        Value::Null,
        "no marker, so nothing follows the rename: it is Missing"
    );
    core.finish();
}

#[test]
fn attach_to_a_file_needs_its_document() {
    let (mut core, _root) = orders_project("nodocument", None);
    let e = core
        .request("vnoc/attach", json!({ "key": "orders.py", "title": "x" }))
        .unwrap_err();
    assert!(
        e["message"]
            .as_str()
            .unwrap()
            .contains("needs the open document"),
        "{e}"
    );
    core.finish();
}

/// Takes away a file's read permission, so that the driver cannot read it. (A file that is not UTF-8 is read now: the drivers read bad bytes as U+FFFD, as the
/// core does, docs/23 B4c.) Unix only: the callers do it under `cfg!(unix)`.
#[cfg(unix)]
fn lock(path: &Path) {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o000)).unwrap();
}

#[cfg(not(unix))]
fn lock(_: &Path) {}

/// Writes a record by hand: a node folder with a `node.toml` that anchors the node at `path::qualname` (no docs needed to be listed).
fn write_record(root: &std::path::Path, id: &str, path: &str, qualname: &str) {
    let dir = root.join(".vnoc/nodes").join(&id[24..]).join(id);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("node.toml"), format!("path = \"{path}\"\nqualname = \"{qualname}\"\nid_in_code = \"no\"\nkind = \"function\"\n")).unwrap();
    std::fs::write(dir.join("notes.md"), "# Notes\n").unwrap();
}

#[test]
fn structure_lists_missing_nodes_and_problems_and_leaves_unscanned_code_alone() {
    let root = std::env::temp_dir().join(format!("vnoc-missing-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    testdir::remove_at_end(&root);
    std::fs::create_dir_all(root.join("ignored")).unwrap();
    std::fs::write(root.join("orders.py"), ORDERS).unwrap();
    std::fs::write(root.join(".gitignore"), "ignored/\n").unwrap();
    std::fs::write(root.join("ignored/x.py"), "def f():\n    pass\n").unwrap();
    // a file the driver cannot read (no read permission; unix only: a file that is not UTF-8 is read now, bad bytes as U+FFFD)
    std::fs::write(root.join("bad.py"), "def g():\n    pass\n").unwrap();
    if cfg!(unix) {
        lock(&root.join("bad.py"));
    }
    let (gone, ignored, failed) = (
        "0000000000000000000000000A",
        "0000000000000000000000000B",
        "0000000000000000000000000C",
    );
    write_record(&root, gone, "gone.py", "parse_order");
    write_record(&root, ignored, "ignored/x.py", "f");
    write_record(&root, failed, "bad.py", "g");
    std::fs::create_dir_all(root.join(".vnoc/nodes/zz/not-an-id")).unwrap();

    let mut core = Core::start(Some(driver_path()), &root);
    let s = core.request("vnoc/structure", Value::Null).unwrap();
    assert_eq!(
        s["failed"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f["path"].as_str().unwrap())
            .collect::<Vec<_>>(),
        if cfg!(unix) { vec!["bad.py"] } else { vec![] },
        "the driver failed on it"
    );
    assert_eq!(
        s["missing"],
        json!([{ "id": gone, "kind": "function", "path": "gone.py", "qualname": "parse_order", "docs": 1 }]),
        "the others were not looked for"
    );
    let problems = s["problems"].as_array().unwrap();
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert_eq!(
        problems[0]["text"],
        ".vnoc/nodes/zz/not-an-id: the folder name is not a node ID"
    );
    assert_eq!(
        problems[0]["file"],
        json!(
            root.join(".vnoc")
                .join("nodes")
                .join("zz")
                .join("not-an-id")
        )
    );
    assert_eq!(problems[0]["line"], Value::Null);

    // the ignored file goes: now the name was looked for, and the node is Missing
    std::fs::remove_file(root.join("ignored/x.py")).unwrap();
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [root.join("ignored/x.py")] }),
    );
    let after = structure_when(&mut core, |s| s["missing"].as_array().unwrap().len() == 2);
    assert_eq!(
        after["missing"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["path"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["gone.py", "ignored/x.py"]
    );
    core.finish();
}

const R: &str = "0000000000000000000000000R";
const S: &str = "0000000000000000000000000S";

fn relink_params(root: &std::path::Path, id: &str, to: &str) -> Value {
    let file = root.join("orders.py");
    json!({ "id": id, "to": to, "document": { "uri": file_uri(&file), "version": 4, "text": std::fs::read_to_string(&file).unwrap() } })
}

/// The structure once it lists exactly these Missing IDs.
fn missing_is(core: &mut Core, ids: &[&str]) -> Value {
    structure_when(core, |s| {
        s["missing"]
            .as_array()
            .unwrap()
            .iter()
            .map(|m| m["id"].as_str().unwrap())
            .collect::<Vec<_>>()
            == ids
    })
}

fn tell_core_about_vnoc(core: &mut Core, root: &std::path::Path) {
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [root.join(".vnoc/nodes")] }),
    );
}

fn message(error: Result<Value, Value>) -> String {
    error.expect_err("the core refuses")["message"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn relink_writes_the_id_at_the_new_place_then_moves_the_node_and_keeps_what_it_does_not_know() {
    let (mut core, root) = orders_project("relink", Some("format = 1\n"));
    write_record(&root, R, "gone.py", "old");
    let toml = root
        .join(".vnoc/nodes")
        .join(&R[24..])
        .join(R)
        .join("node.toml");
    std::fs::write(
        &toml,
        format!("{}future = 7\n", std::fs::read_to_string(&toml).unwrap()),
    )
    .unwrap();
    tell_core_about_vnoc(&mut core, &root);
    missing_is(&mut core, &[R]);

    let r = core
        .request(
            "vnoc/relink",
            relink_params(&root, R, "orders.py::OrderService.other"),
        )
        .expect("relink answers");
    assert_eq!(
        (r["written"].as_str(), r["notice"].is_null()),
        (Some("id"), true)
    );
    assert_eq!(
        core.edit_requests.len(),
        1,
        "the editor was asked once, as for attach"
    );
    assert!(
        std::fs::read_to_string(root.join("orders.py"))
            .unwrap()
            .contains(&format!("def other(self):\n        \"\"\"ID: {R}\"\"\""))
    );
    let text = std::fs::read_to_string(&toml).unwrap();
    assert!(
        text.contains("path = \"orders.py\"")
            && text.contains("qualname = \"OrderService.other\"")
            && text.contains("kind = \"function\"")
            && text.contains("id_in_code = \"yes\"")
            && text.contains("future = 7"),
        "{text}"
    );

    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [root.join("orders.py")] }),
    );
    // found by name as soon as node.toml moved; by its ID once the saved file is read again
    let s = structure_when(&mut core, |s| {
        find_node(&s["root"], &|n| n["name"] == "other").is_some_and(|n| n["link"] == "marker")
    });
    assert!(s["missing"].as_array().unwrap().is_empty());
    let other = find_node(&s["root"], &|n| n["name"] == "other").unwrap();
    assert_eq!(
        (
            other["node_id"].as_str(),
            other["link"].as_str(),
            other["docs"].as_u64()
        ),
        (Some(R), Some("marker"), Some(1))
    );
    core.finish();
}

#[test]
fn relink_refuses_a_place_with_another_nodes_id_a_node_found_by_name_the_wrong_kind_and_a_node_that_is_not_missing()
 {
    let (mut core, root) = orders_project("refuse", None);
    // X: a documented function with its ID in the code. S: a node found by name at `other`. R: Missing.
    core.request(
        "vnoc/attach",
        attach_params(
            &root,
            "orders.py::OrderService.parse_order",
            "Why",
            Some(true),
        ),
    )
    .unwrap();
    write_record(&root, S, "orders.py", "OrderService.other");
    write_record(&root, R, "gone.py", "old");
    tell_core_about_vnoc(&mut core, &root);
    missing_is(&mut core, &[R]);
    let code = std::fs::read_to_string(root.join("orders.py")).unwrap();
    let edits = core.edit_requests.len();

    let ask = |core: &mut Core, id: &str, to: &str| {
        message(core.request("vnoc/relink", relink_params(&root, id, to)))
    };
    assert_eq!(
        ask(&mut core, R, "orders.py::OrderService.parse_order"),
        "that node already has its own docs",
        "the place carries another ID"
    );
    assert_eq!(
        ask(&mut core, R, "orders.py::OrderService.other"),
        "that node already has its own docs",
        "found by name: no ID in the code to see"
    );
    assert_eq!(
        ask(&mut core, R, "orders.py"),
        "this is a file, and the docs belong to a function"
    );
    assert!(ask(&mut core, S, "orders.py::OrderService").contains("not Missing"));
    assert!(ask(&mut core, R, "nowhere.py::f").contains("not in the index"));

    assert_eq!(
        std::fs::read_to_string(root.join("orders.py")).unwrap(),
        code,
        "a refusal writes nothing into the code"
    );
    assert_eq!(core.edit_requests.len(), edits);
    let record = std::fs::read_to_string(
        root.join(".vnoc/nodes")
            .join(&R[24..])
            .join(R)
            .join("node.toml"),
    )
    .unwrap();
    assert!(
        record.contains("path = \"gone.py\""),
        "and nothing in .vnoc/: {record}"
    );
    core.finish();
}

#[test]
fn relink_with_ids_off_moves_only_the_stored_place() {
    let (mut core, root) =
        orders_project("relinkoff", Some("format = 1\n[ids]\ndefault = \"none\"\n"));
    write_record(&root, R, "gone.py", "old");
    tell_core_about_vnoc(&mut core, &root);
    missing_is(&mut core, &[R]);
    let r = core
        .request(
            "vnoc/relink",
            relink_params(&root, R, "orders.py::OrderService.other"),
        )
        .unwrap();
    assert_eq!(
        (r["written"].as_str(), r["notice"].is_null()),
        (Some("anchorOnly"), true),
        "off is a choice, not a failure"
    );
    assert!(core.edit_requests.is_empty());
    assert_eq!(
        std::fs::read_to_string(root.join("orders.py")).unwrap(),
        ORDERS
    );
    assert!(
        std::fs::read_to_string(
            root.join(".vnoc/nodes")
                .join(&R[24..])
                .join(R)
                .join("node.toml")
        )
        .unwrap()
        .contains("id_in_code = \"no\"")
    );
    core.finish();
}

const T: &str = "0000000000000000000000000T";

fn write_id_params(root: &std::path::Path, key: &str) -> Value {
    let file = root.join("orders.py");
    json!({ "key": key, "document": { "uri": file_uri(&file), "version": 5, "text": std::fs::read_to_string(&file).unwrap() } })
}

/// The structure once `name` is drawn with this `link`.
fn link_of_is(core: &mut Core, name: &str, link: &str) -> Value {
    structure_when(core, |s| {
        find_node(&s["root"], &|n| n["name"] == name).is_some_and(|n| n["link"] == link)
    })
}

fn locate_params(root: &std::path::Path, key: &str, text: &str) -> Value {
    let file = root.join("orders.py");
    json!({ "key": key, "document": { "uri": file_uri(&file), "version": 9, "text": text } })
}

/// The first line of the range `vnoc/locate` answered, or `None` for `null`.
fn located_line(answer: &Value) -> Option<u64> {
    answer["range"]["start"]["line"].as_u64()
}

/// `vnoc/locate` (docs/17-edit-in-canvas.md §6, §11 b): where a node is in the text the editor holds now.
#[test]
fn locate_finds_a_function_where_it_moved_by_name_and_says_null_when_it_is_gone() {
    let (mut core, root) = orders_project("locate-name", None);
    let key = "orders.py::OrderService.parse_order";

    // the same text: the node is where the index has it, on the second line
    let same = core
        .request("vnoc/locate", locate_params(&root, key, ORDERS))
        .unwrap();
    assert_eq!(located_line(&same), Some(1), "{same}");

    // ten lines were added above: it is ten lines down, and the range is as long as it was
    let moved = format!("{}{}", "# pad\n".repeat(10), ORDERS);
    let down = core
        .request("vnoc/locate", locate_params(&root, key, &moved))
        .unwrap();
    assert_eq!(located_line(&down), Some(11), "{down}");
    assert_eq!(
        down["range"]["end"]["line"].as_u64().unwrap() - 11,
        same["range"]["end"]["line"].as_u64().unwrap() - 1
    );

    // a sibling is found by its own name, not by the order of the defs
    let other = core
        .request(
            "vnoc/locate",
            locate_params(&root, "orders.py::OrderService.other", &moved),
        )
        .unwrap();
    assert_eq!(located_line(&other), Some(14), "{other}");

    // deleted: null
    let deleted = "class OrderService:\n    def other(self):\n        pass\n";
    assert_eq!(
        core.request("vnoc/locate", locate_params(&root, key, deleted))
            .unwrap(),
        Value::Null
    );
    // a key the index never had is looked for by name too
    assert_eq!(
        core.request(
            "vnoc/locate",
            locate_params(&root, "orders.py::OrderService.nope", ORDERS)
        )
        .unwrap(),
        Value::Null
    );
    core.finish();
}

#[test]
fn locate_follows_an_id_through_a_rename_and_a_move_and_looks_by_name_when_the_id_is_gone() {
    let (mut core, root) = orders_project("locate-id", None);
    let key = "orders.py::OrderService.parse_order";
    core.request(
        "vnoc/attach",
        attach_params(&root, key, "Parsing", Some(true)),
    )
    .expect("attach answers");
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [root.join("orders.py")] }),
    );
    link_of_is(&mut core, "parse_order", "marker"); // the index has the ID written in the code
    let with_id = std::fs::read_to_string(root.join("orders.py")).unwrap();
    assert!(with_id.contains("ID: "), "{with_id}");

    // renamed and moved down ten lines, the ID still in its docstring: found by the ID, under its new name
    let renamed = format!(
        "{}{}",
        "# pad\n".repeat(10),
        with_id.replace("parse_order", "parse_renamed")
    );
    let found = core
        .request("vnoc/locate", locate_params(&root, key, &renamed))
        .unwrap();
    assert_eq!(located_line(&found), Some(11), "{found}");

    // renamed and its ID line deleted: nothing is left to find it by
    let without_id = |text: &str| -> String {
        text.lines()
            .filter(|l| !l.contains("ID: "))
            .map(|l| format!("{l}\n"))
            .collect()
    };
    assert_eq!(
        core.request(
            "vnoc/locate",
            locate_params(&root, key, &without_id(&renamed))
        )
        .unwrap(),
        Value::Null
    );
    // the same, not renamed: found by name
    let kept_name = without_id(&format!("{}{}", "# pad\n".repeat(10), with_id));
    let by_name = core
        .request("vnoc/locate", locate_params(&root, key, &kept_name))
        .unwrap();
    assert_eq!(located_line(&by_name), Some(11), "{by_name}");
    core.finish();
}

#[test]
fn locate_refuses_a_key_that_is_not_a_definition_and_a_document_that_is_not_its_file() {
    let (mut core, root) = orders_project("locate-refuses", None);
    let message = |e: Value| e["message"].as_str().unwrap_or_default().to_string();
    let file = core.request("vnoc/locate", locate_params(&root, "orders.py", ORDERS));
    assert!(message(file.unwrap_err()).contains("not a function or a class"));
    let other = json!({ "key": "orders.py::OrderService.other", "document": { "uri": file_uri(&root.join("elsewhere.py")), "version": 1, "text": ORDERS } });
    assert!(message(core.request("vnoc/locate", other).unwrap_err()).contains("not the file"));
    core.finish();
}

#[test]
fn write_id_puts_the_id_back_in_the_code_of_a_node_found_by_name() {
    let (mut core, root) = orders_project("writeid", Some("format = 1\n"));
    write_record(&root, S, "orders.py", "OrderService.other");
    let toml = root
        .join(".vnoc/nodes")
        .join(&S[24..])
        .join(S)
        .join("node.toml");
    std::fs::write(
        &toml,
        format!("{}future = 7\n", std::fs::read_to_string(&toml).unwrap()),
    )
    .unwrap();
    tell_core_about_vnoc(&mut core, &root);
    link_of_is(&mut core, "other", "name");

    let r = core
        .request(
            "vnoc/writeId",
            write_id_params(&root, "orders.py::OrderService.other"),
        )
        .expect("writeId answers");
    assert_eq!(
        (r["written"].as_bool(), r["notice"].is_null()),
        (Some(true), true),
        "{r}"
    );
    assert_eq!(core.edit_requests.len(), 1, "the editor was asked once");
    assert!(
        std::fs::read_to_string(root.join("orders.py"))
            .unwrap()
            .contains(&format!("def other(self):\n        \"\"\"ID: {S}\"\"\""))
    );
    let text = std::fs::read_to_string(&toml).unwrap();
    assert!(
        text.contains("path = \"orders.py\"")
            && text.contains("qualname = \"OrderService.other\"")
            && text.contains("id_in_code = \"yes\"")
            && text.contains("future = 7"),
        "{text}"
    );

    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [root.join("orders.py")] }),
    );
    link_of_is(&mut core, "other", "marker");
    core.finish();
}

#[test]
fn write_id_refuses_what_has_no_docs_has_its_id_or_is_not_allowed_one_and_changes_nothing() {
    let (mut core, root) = orders_project("writeidrefuse", None);
    core.request(
        "vnoc/attach",
        attach_params(
            &root,
            "orders.py::OrderService.parse_order",
            "Why",
            Some(true),
        ),
    )
    .unwrap(); // its ID is in the code
    write_record(&root, S, "orders.py", "OrderService.other");
    write_record(&root, T, "orders.py", "OrderService");
    let record = |id: &str| {
        root.join(".vnoc/nodes")
            .join(&id[24..])
            .join(id)
            .join("node.toml")
    };
    std::fs::write(
        record(S),
        std::fs::read_to_string(record(S))
            .unwrap()
            .replace("\"no\"", "\"never\""),
    )
    .unwrap();
    tell_core_about_vnoc(&mut core, &root);
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [root.join("orders.py")] }),
    );
    link_of_is(&mut core, "parse_order", "marker");
    link_of_is(&mut core, "other", "name");
    let (code, edits, s_toml, t_toml) = (
        std::fs::read_to_string(root.join("orders.py")).unwrap(),
        core.edit_requests.len(),
        std::fs::read_to_string(record(S)).unwrap(),
        std::fs::read_to_string(record(T)).unwrap(),
    );

    let ask = |core: &mut Core, key: &str| {
        message(core.request("vnoc/writeId", write_id_params(&root, key)))
    };
    assert!(ask(&mut core, "orders.py::Nope").contains("not in the index"));
    assert_eq!(
        ask(&mut core, "orders.py"),
        "that node has no docs, so there is no ID to write"
    );
    assert_eq!(
        ask(&mut core, "orders.py::OrderService.parse_order"),
        "the ID of that node is already in the code"
    );
    assert_eq!(
        ask(&mut core, "orders.py::OrderService.other"),
        "this node was set to never have an ID in the code"
    );
    std::fs::write(
        root.join(".vnoc/vnoc.toml"),
        "format = 1\n[ids]\ndefault = \"none\"\n",
    )
    .unwrap(); // the settings are read on every call
    assert!(ask(&mut core, "orders.py::OrderService").contains("does not write IDs"));

    assert_eq!(
        std::fs::read_to_string(root.join("orders.py")).unwrap(),
        code
    );
    assert_eq!(
        (
            std::fs::read_to_string(record(S)).unwrap(),
            std::fs::read_to_string(record(T)).unwrap()
        ),
        (s_toml, t_toml)
    );
    assert_eq!(core.edit_requests.len(), edits);
    core.finish();
}

#[test]
fn write_id_that_cannot_write_says_so_and_changes_nothing() {
    let (mut core, root) = orders_project("writeidfail", Some("format = 1\n"));
    write_record(&root, S, "orders.py", "OrderService.other");
    tell_core_about_vnoc(&mut core, &root);
    link_of_is(&mut core, "other", "name");
    core.editor_applies_edits = false;
    let r = core
        .request(
            "vnoc/writeId",
            write_id_params(&root, "orders.py::OrderService.other"),
        )
        .unwrap();
    assert_eq!(r["written"], false);
    assert!(
        r["notice"]
            .as_str()
            .unwrap()
            .contains("could not be written"),
        "{r}"
    );
    assert_eq!(
        std::fs::read_to_string(root.join("orders.py")).unwrap(),
        ORDERS,
        "the code is untouched"
    );
    assert!(
        std::fs::read_to_string(
            root.join(".vnoc/nodes")
                .join(&S[24..])
                .join(S)
                .join("node.toml")
        )
        .unwrap()
        .contains("id_in_code = \"no\"")
    );
    core.finish();
}

#[test]
fn write_id_does_not_take_a_node_whose_id_is_elsewhere_in_the_code_however_old_its_anchor() {
    let (mut core, root) = orders_project("writeidelsewhere", Some("format = 1\n"));
    // S still has its stored anchor at `other`, but its ID is in the code of `parse_order`
    write_record(&root, S, "orders.py", "OrderService.other");
    let moved = ORDERS.replace(
        "def parse_order(self, raw):\n",
        &format!("def parse_order(self, raw):\n        \"\"\"ID: {S}\"\"\"\n"),
    );
    std::fs::write(root.join("orders.py"), &moved).unwrap();
    tell_core_about_vnoc(&mut core, &root);
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [root.join("orders.py")] }),
    );
    structure_when(&mut core, |s| {
        find_node(&s["root"], &|n| n["name"] == "parse_order").is_some_and(|n| n["node_id"] == S)
    });

    let refused = message(core.request(
        "vnoc/writeId",
        write_id_params(&root, "orders.py::OrderService.other"),
    ));
    assert!(refused.contains("has no docs"), "{refused}");
    assert!(core.edit_requests.is_empty());
    assert_eq!(
        std::fs::read_to_string(root.join("orders.py")).unwrap(),
        moved
    );
    core.finish();
}

#[test]
fn relink_keeps_never_and_a_value_it_does_not_know_and_writes_no_id() {
    let (mut core, root) = orders_project("relinknever", Some("format = 1\n"));
    write_record(&root, R, "gone.py", "old");
    write_record(&root, T, "gone.py", "older");
    let toml = |id: &str| {
        root.join(".vnoc/nodes")
            .join(&id[24..])
            .join(id)
            .join("node.toml")
    };
    for (id, value) in [(R, "never"), (T, "sometimes")] {
        std::fs::write(
            toml(id),
            std::fs::read_to_string(toml(id))
                .unwrap()
                .replace("\"no\"", &format!("\"{value}\"")),
        )
        .unwrap();
    }
    tell_core_about_vnoc(&mut core, &root);
    missing_is(&mut core, &[R, T]);

    for (id, to, value) in [
        (R, "orders.py::OrderService.other", "never"),
        (T, "orders.py::OrderService.parse_order", "sometimes"),
    ] {
        let r = core
            .request("vnoc/relink", relink_params(&root, id, to))
            .expect("relink answers");
        assert_eq!(
            (r["written"].as_str(), r["notice"].is_null()),
            (Some("anchorOnly"), true),
            "{r}"
        );
        let text = std::fs::read_to_string(toml(id)).unwrap();
        assert!(
            text.contains(&format!("id_in_code = \"{value}\"")),
            "the field is as it was: {text}"
        );
        assert!(
            text.contains("path = \"orders.py\""),
            "the place moved: {text}"
        );
    }
    assert!(core.edit_requests.is_empty(), "the editor was not asked");
    assert_eq!(
        std::fs::read_to_string(root.join("orders.py")).unwrap(),
        ORDERS,
        "no ID line in the code"
    );
    core.finish();
}

#[test]
fn trash_refuses_a_node_that_is_not_missing_and_remove_then_restore_gives_back_the_same_bytes() {
    let (mut core, root) = orders_project("trash", Some("format = 1\n"));
    write_record(&root, S, "orders.py", "OrderService.other"); // found by name: not Missing
    write_record(&root, R, "gone.py", "old");
    tell_core_about_vnoc(&mut core, &root);
    missing_is(&mut core, &[R]);
    let folder = |id: &str| root.join(".vnoc/nodes").join(&id[24..]).join(id);

    let refused = message(core.request("vnoc/trash", json!({ "id": S })));
    assert!(refused.contains("not Missing"), "{refused}");
    assert!(folder(S).is_dir(), "a refusal changes nothing");

    let before = std::fs::read(folder(R).join("notes.md")).unwrap();
    let plan = core
        .request("vnoc/trash", json!({ "id": R }))
        .expect("a Missing node can be removed");
    let (from, to) = (
        PathBuf::from(plan["from"].as_str().unwrap()),
        PathBuf::from(plan["to"].as_str().unwrap()),
    );
    assert_eq!(from, folder(R));
    assert!(from.is_dir(), "the core only plans: the editor moves");
    std::fs::rename(&from, &to).unwrap(); // what WorkspaceEdit.renameFile does
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [from.join("node.toml")] }),
    );
    missing_is(&mut core, &[]);

    let list = core.request("vnoc/trashList", Value::Null).unwrap();
    assert_eq!(
        (
            list.as_array().unwrap().len(),
            list[0]["id"].as_str(),
            list[0]["docs"].as_u64(),
            list[0]["name"].as_str()
        ),
        (1, Some(R), Some(1), Some("old"))
    );
    let back = core
        .request("vnoc/restorePlan", json!({ "entry": list[0]["entry"] }))
        .unwrap();
    assert_eq!(
        PathBuf::from(back["to"].as_str().unwrap()),
        folder(R),
        "worked out from the ID"
    );
    std::fs::rename(back["from"].as_str().unwrap(), back["to"].as_str().unwrap()).unwrap();
    assert_eq!(
        std::fs::read(folder(R).join("notes.md")).unwrap(),
        before,
        "the same bytes"
    );
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [folder(R).join("node.toml")] }),
    );
    missing_is(&mut core, &[R]);
    assert!(
        core.request("vnoc/trashList", Value::Null)
            .unwrap()
            .as_array()
            .unwrap()
            .is_empty(),
        "the emptied entry is gone"
    );
    assert!(
        message(core.request("vnoc/restorePlan", json!({ "entry": "../../nodes" })))
            .contains("not in the trash")
    );
    core.finish();
}

const CALLS_LIB: &str = "def leaf():\n    return 1\n\n\ndef twice():\n    leaf()\n    leaf()\n";
const CALLS_APP: &str = "import os\n\nfrom lib import leaf, twice\n\n\nclass Box:\n    def __init__(self):\n        leaf()\n\n\ndef main():\n    leaf()\n    twice()\n    leaf()\n    os.getcwd()\n";

/// A folder with `lib.py` and `app.py` (what each calls is above), opened in a core whose first build is done.
fn calls_project(folder: &std::path::Path, open: &std::path::Path) -> Core {
    std::fs::create_dir_all(folder).unwrap();
    std::fs::write(folder.join("lib.py"), CALLS_LIB).unwrap();
    std::fs::write(folder.join("app.py"), CALLS_APP).unwrap();
    let mut core = Core::start(Some(driver_path()), open);
    core.request("vnoc/structure", Value::Null)
        .expect("structure answers");
    core
}

/// `(line, start, end)` of each call site of a call-tree node.
fn sites(node: &Value) -> Vec<(u64, u64, u64)> {
    node["call_sites"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["start"]["line"].as_u64().unwrap(),
                r["start"]["character"].as_u64().unwrap(),
                r["end"]["character"].as_u64().unwrap(),
            )
        })
        .collect()
}

#[test]
fn a_call_tree_comes_back_merged_and_mapped_to_the_structure() {
    let root = std::env::temp_dir().join(format!("vnoc-calltree-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    testdir::remove_at_end(&root);
    let mut core = calls_project(&root, &root);
    let structure = core.request("vnoc/structure", Value::Null).unwrap();
    assert_eq!(
        structure["capabilities"]["callTree"], true,
        "the editor shows its command because the structure says the driver can"
    );

    let result = core
        .request("vnoc/callTree", json!({ "key": "app.py::main" }))
        .expect("the call tree answers (is the driver built? `cd drivers/python && cargo build`)");
    assert_eq!(
        result["revision"], structure["revision"],
        "the keys were mapped against the index the editor shows"
    );

    let main = &result["root"];
    assert_eq!(
        (
            main["key"].as_str(),
            main["name"].as_str(),
            main["qualname"].as_str(),
            main["path"].as_str(),
            main["kind"].as_str()
        ),
        (
            Some("app.py::main"),
            Some("main"),
            Some("main"),
            Some("app.py"),
            Some("function")
        )
    );
    assert_eq!(
        (
            main["call_count"].as_u64(),
            sites(main),
            main["marks"].clone()
        ),
        (Some(1), vec![], json!([]))
    );

    // `main` calls leaf, twice, leaf, and `os.getcwd()`: two nodes (the library call is not in the tree), `leaf` merged from two calls
    let kids = main["children"].as_array().unwrap();
    assert_eq!(
        kids.iter()
            .map(|k| k["name"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["leaf", "twice"]
    );
    let (leaf, twice) = (&kids[0], &kids[1]);
    assert_eq!(
        (
            leaf["key"].as_str(),
            leaf["path"].as_str(),
            leaf["call_count"].as_u64()
        ),
        (Some("lib.py::leaf"), Some("lib.py"), Some(2))
    );
    assert_eq!(
        sites(leaf),
        [(11, 4, 10), (13, 4, 10)],
        "both calls, in app.py, in source order"
    );
    assert_eq!(
        (
            twice["key"].as_str(),
            twice["call_count"].as_u64(),
            sites(twice)
        ),
        (Some("lib.py::twice"), Some(1), vec![(12, 4, 11)])
    );

    // `twice` calls `leaf` twice from lib.py: one node, two sites, in the PARENT's file (lib.py)
    let inner = &twice["children"][0];
    assert_eq!(
        (
            inner["key"].as_str(),
            inner["call_count"].as_u64(),
            sites(inner)
        ),
        (Some("lib.py::leaf"), Some(2), vec![(5, 4, 10), (6, 4, 10)])
    );
    assert_eq!(inner["children"], json!([]));
    core.finish();
}

#[test]
fn a_class_is_the_root_with_what_its_init_calls_and_a_bad_key_is_refused() {
    let root = std::env::temp_dir().join(format!("vnoc-calltree-class-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    testdir::remove_at_end(&root);
    let mut core = calls_project(&root, &root);

    let result = core
        .request("vnoc/callTree", json!({ "key": "app.py::Box" }))
        .unwrap();
    let boxed = &result["root"];
    assert_eq!(
        (
            boxed["key"].as_str(),
            boxed["kind"].as_str(),
            boxed["name"].as_str()
        ),
        (Some("app.py::Box"), Some("class"), Some("Box"))
    );
    let kids = boxed["children"].as_array().unwrap();
    assert_eq!(
        kids.iter()
            .map(|k| k["key"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["lib.py::leaf"],
        "there is no node for __init__ itself"
    );
    assert_eq!(sites(&kids[0]), [(7, 8, 14)]);

    // not a function or a class, or not in the index: INVALID_PARAMS, and the core goes on
    for key in ["app.py", "app.py::nope", "nowhere.py::main", "::"] {
        let error = core
            .request("vnoc/callTree", json!({ "key": key }))
            .unwrap_err();
        assert_eq!(error["code"], -32602, "{key}: {error}");
    }
    assert_eq!(
        core.request("vnoc/callTree", json!({ "key": "app.py::main" }))
            .unwrap()["root"]["children"]
            .as_array()
            .unwrap()
            .len(),
        2
    );
    core.finish();
}

#[test]
fn a_call_tree_of_a_subfolder_has_keys_from_the_git_root_and_paths_from_the_folder() {
    let repo = std::env::temp_dir().join(format!("vnoc-calltree-sub-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&repo);
    testdir::remove_at_end(&repo);
    std::fs::create_dir_all(repo.join(".git")).unwrap();
    let sub = repo.join("services/api");
    let mut core = calls_project(&sub, &sub);

    let result = core
        .request(
            "vnoc/callTree",
            json!({ "key": "services/api/app.py::main" }),
        )
        .unwrap();
    let main = &result["root"];
    assert_eq!(
        (main["key"].as_str(), main["path"].as_str()),
        (Some("services/api/app.py::main"), Some("app.py")),
        "the key starts at the git root, the path at the opened folder"
    );
    let leaf = &main["children"][0];
    assert_eq!(
        (leaf["key"].as_str(), leaf["path"].as_str()),
        (Some("services/api/lib.py::leaf"), Some("lib.py"))
    );
    core.finish();
}

/// `src` and everything under it, copied to `dst`.
fn copy_tree(src: &std::path::Path, dst: &std::path::Path) {
    std::fs::create_dir_all(dst).unwrap();
    for entry in std::fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let to = dst.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &to);
        } else {
            std::fs::copy(entry.path(), to).unwrap();
        }
    }
}

#[test]
fn a_call_site_in_an_inherited_constructor_names_the_base_file() {
    // `class Child(Base)` is in pkg/child.py and has no `__init__`; `Base.__init__` in pkg/base.py calls `a()` from pkg/calc.py
    let folder = std::env::temp_dir().join(format!("vnoc-calltree-inherit-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    testdir::remove_at_end(&folder);
    copy_tree(
        &repo_root().join("drivers/python/tests/fixtures/call_tree"),
        &folder,
    );
    let mut core = Core::start(Some(driver_path()), &folder);
    core.request("vnoc/structure", Value::Null)
        .expect("structure answers");

    let result = core
        .request("vnoc/callTree", json!({ "key": "pkg/child.py::Child" }))
        .expect("the call tree answers (is the driver built? `cd drivers/python && cargo build`)");
    let child = &result["root"];
    assert_eq!(
        (child["path"].as_str(), child["kind"].as_str()),
        (Some("pkg/child.py"), Some("class"))
    );
    let [a] = &child["children"].as_array().unwrap()[..] else {
        panic!("one call: {child}")
    };
    assert_eq!(
        (a["qualname"].as_str(), a["path"].as_str()),
        (Some("a"), Some("pkg/calc.py"))
    );
    let sites = a["call_sites"].as_array().unwrap();
    assert_eq!(sites.len(), 1, "{a}");
    assert_eq!(
        sites[0]["path"], "pkg/base.py",
        "the call is written in the base class's file, not in child.py"
    );
    core.finish();
}

/// A folder with these files, opened in a core whose first build is done.
fn files_project(name: &str, files: &[(&str, String)]) -> Core {
    let folder = std::env::temp_dir().join(format!("vnoc-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    testdir::remove_at_end(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    for (file, text) in files {
        std::fs::write(folder.join(file), text).unwrap();
    }
    let mut core = Core::start(Some(driver_path()), &folder);
    core.request("vnoc/structure", Value::Null)
        .expect("structure answers");
    core
}

/// `main` calls `f0`, which calls `f1`, … down to `f{n-1}`, which calls nothing.
fn chain(n: usize) -> String {
    let mut text = String::from("def main():\n    f0()\n\n\n");
    for i in 0..n - 1 {
        text.push_str(&format!("def f{i}():\n    f{}()\n\n\n", i + 1));
    }
    text.push_str(&format!("def f{}():\n    return 1\n", n - 1));
    text
}

/// The nodes down the only child of each node, from `root`, root first.
fn spine(root: &Value) -> Vec<&Value> {
    let mut nodes = vec![root];
    while let Some(next) = nodes.last().unwrap()["children"]
        .as_array()
        .and_then(|c| c.first())
    {
        nodes.push(next);
    }
    nodes
}

#[test]
fn has_calls_counts_what_opening_would_show_and_nothing_else_leaves_the_core() {
    let root = std::env::temp_dir().join(format!("vnoc-hascalls-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    testdir::remove_at_end(&root);
    let mut core = calls_project(&root, &root);
    let structure = core.request("vnoc/structure", Value::Null).unwrap();

    let count = |core: &mut Core, key: &str| {
        core.request("vnoc/hasCalls", json!({ "key": key }))
            .unwrap_or_else(|e| panic!("{key}: {e}"))
    };
    // main calls leaf twice, twice, leaf again, and os.getcwd(): two nodes, as the tree has them (the library call is not one)
    let main = count(&mut core, "app.py::main");
    assert_eq!(main["count"], 2);
    assert_eq!(
        main["revision"], structure["revision"],
        "the index the keys belong to"
    );
    assert_eq!(
        main.as_object().unwrap().keys().collect::<Vec<_>>(),
        ["count", "revision"],
        "the depth-1 tree's marks and children never leave the core: {main}"
    );
    assert_eq!(
        count(&mut core, "lib.py::twice")["count"],
        1,
        "two calls to one callee are one node"
    );
    assert_eq!(
        count(&mut core, "lib.py::leaf")["count"],
        0,
        "calls nothing"
    );
    assert_eq!(
        count(&mut core, "app.py::Box")["count"],
        1,
        "a class: what its __init__ calls"
    );

    // the same count as opening would show
    let tree = core
        .request("vnoc/callTree", json!({ "key": "app.py::main" }))
        .unwrap();
    assert_eq!(
        tree["root"]["children"].as_array().unwrap().len() as u64,
        main["count"].as_u64().unwrap()
    );

    for key in ["app.py", "app.py::nope", "nowhere.py::main", "::"] {
        let error = core
            .request("vnoc/hasCalls", json!({ "key": key }))
            .unwrap_err();
        assert_eq!(error["code"], -32602, "{key}: {error}");
    }
    core.finish();
}

#[test]
fn a_function_that_calls_only_library_code_has_no_calls() {
    let mut core = files_project("hascalls-library", &[("app.py", "import os\nimport json\n\n\ndef only_library():\n    os.getcwd()\n    json.dumps({})\n    len([])\n".to_string())]);
    assert_eq!(
        core.request("vnoc/hasCalls", json!({ "key": "app.py::only_library" }))
            .unwrap()["count"],
        0
    );
    assert_eq!(
        core.request("vnoc/callTree", json!({ "key": "app.py::only_library" }))
            .unwrap()["root"]["children"],
        json!([]),
        "and the tree agrees"
    );
    core.finish();
}

#[test]
fn a_deep_chain_comes_back_cut_at_the_cap_and_parses_and_opening_the_cut_node_gives_the_rest() {
    // 70 functions: past the ~60 a call tree can nest before the core's JSON reader (limit 128, two levels a node) gives up
    let mut core = files_project("deep-chain", &[("chain.py", chain(70))]);

    let first = core
        .request("vnoc/callTree", json!({ "key": "chain.py::main" }))
        .expect("a deep tree parses: the core asks for a depth cap");
    let down = spine(&first["root"]);
    let last = down.last().unwrap();
    assert!(
        down.len() >= 30 && down.len() <= 34,
        "cut at about 32 levels, not 70: {} nodes deep",
        down.len()
    );
    assert_eq!(
        last["marks"],
        json!(["cut"]),
        "the node at the cap says the walk stopped there"
    );
    assert_eq!(last["children"], json!([]));
    let key = last["key"]
        .as_str()
        .expect("the cut node is a function of the project: it has a key")
        .to_string();
    assert!(
        down.iter().all(|n| n["name"] != "f69"),
        "the end of the chain is not in the first tree"
    );

    // opening the cut node asks for its own tree: it goes on from there, and is cut again (38 more levels are left)
    let second = core
        .request("vnoc/callTree", json!({ "key": key }))
        .expect("the cut node's own tree");
    assert_eq!(second["root"]["key"], json!(key));
    let rest = spine(&second["root"]);
    assert!(rest.len() > 1, "it has calls of its own");
    assert!(
        rest.iter().any(|n| n["name"] == "f69") || rest.last().unwrap()["marks"] == json!(["cut"]),
        "it reaches the end or is cut again"
    );

    // a probe of the chain's head is one level and says one call
    assert_eq!(
        core.request("vnoc/hasCalls", json!({ "key": "chain.py::f0" }))
            .unwrap()["count"],
        1
    );
    core.finish();
}

/// The doc rows of a `vnoc/search` answer for `query`.
fn doc_rows(core: &mut Core, query: &str) -> Vec<Value> {
    let found = core
        .request("vnoc/search", json!({ "query": query }))
        .unwrap();
    found["docs"].as_array().unwrap().clone()
}

/// Asks `vnoc/search` for `query` until it gives a doc row (at most 10 s); the rows when it does, and none when it never does.
fn wait_for_doc_rows(core: &mut Core, query: &str) -> Vec<Value> {
    let until = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        let rows = doc_rows(core, query);
        if !rows.is_empty() || std::time::Instant::now() > until {
            return rows;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

#[test]
fn search_finds_doc_text_and_an_edited_body_neither_moves_the_revision_nor_announces() {
    let root = fixtures("search-docs");
    std::fs::write(root.join("orders.py"), ORDERS).unwrap(); // `attach_params` reads this file; the document is replaced below
    // code the scan does not read, with a doc: its node is neither in the tree nor Missing
    std::fs::create_dir_all(root.join("ignored")).unwrap();
    std::fs::write(root.join(".gitignore"), "ignored/\n").unwrap();
    std::fs::write(root.join("ignored/x.py"), "def f():\n    pass\n").unwrap();
    let mut core = Core::start(Some(driver_path()), &root);
    core.request("vnoc/structure", Value::Null).unwrap();

    // a doc on `Outer`, with a distinctive word in its body
    let mut params = attach_params(&root, "nested.py::Outer", "Zoo notes", Some(false));
    let nested = root.join("nested.py");
    params["document"] = json!({ "uri": file_uri(&nested), "version": 1, "text": std::fs::read_to_string(&nested).unwrap() });
    let attached = core.request("vnoc/attach", params).expect("attach answers");
    let id = attached["id"].as_str().unwrap().to_string();
    let doc = PathBuf::from(attached["doc"].as_str().unwrap());
    let write_body = |word: &str| {
        std::fs::write(
            &doc,
            format!("---\nnode: {id}\nhint: nested.py::Outer\n---\n# Zoo notes\n\nThe animals of {word} are many.\n"),
        )
        .unwrap();
    };
    core.wait_for("vnoc/indexChanged"); // the node and its doc are in `.vnoc/` now
    write_body("zanzibar");
    core.notify("vnoc/filesChanged", json!({ "paths": [&doc] }));
    let rows = wait_for_doc_rows(&mut core, "zanzibar");
    assert_eq!(rows.len(), 1, "{rows:?}");
    let row = &rows[0];
    assert_eq!(row["node"], "nested.py::Outer", "{row}");
    assert_eq!(row["missing"], false, "{row}");
    // a word only a doc of `Outer` holds: `Outer` is a hit for the canvas, its methods are not
    let (_, hits) = search_cards(
        &mut core,
        "zanzibar",
        &["nested.py::Outer.method", "nested.py::Outer"],
    );
    assert_eq!(hits, ["nested.py::Outer"]);
    assert_eq!(
        (
            row["node_id"].as_str(),
            row["node_name"].as_str(),
            row["node_kind"].as_str()
        ),
        (Some(id.as_str()), Some("Outer"), Some("class")),
        "{row}"
    );
    assert_eq!(row["node_path"], "nested.py", "{row}");
    assert_eq!(row["title"], "Zoo notes", "{row}");
    assert_eq!(row["doc_path"], json!(doc), "{row}");
    let snippet = row["snippet"].as_str().unwrap();
    assert!(
        snippet.contains("zanzibar") && !snippet.contains("Zoo notes"),
        "{row}"
    );
    let [start, end] = {
        let m = row["snippet_match"].as_array().unwrap();
        assert_eq!(m.len(), 1, "{row}");
        [
            m[0][0].as_u64().unwrap() as usize,
            m[0][1].as_u64().unwrap() as usize,
        ]
    };
    assert_eq!(&snippet[start..end], "zanzibar", "{row}");
    let found = core
        .request("vnoc/search", json!({ "query": "zanzibar" }))
        .unwrap();
    assert_eq!(found["docs_total"], 1);
    let revision = found["revision"].clone();

    // the body changes on disk: found by its new word, not by the old, under the same revision, and nothing is announced
    core.request("vnoc/ping", Value::Null).unwrap();
    core.notifications.clear();
    write_body("kilimanjaro");
    core.notify("vnoc/filesChanged", json!({ "paths": [&doc] }));
    let rows = wait_for_doc_rows(&mut core, "kilimanjaro");
    assert_eq!(rows.len(), 1, "the new word finds the doc");
    assert!(
        doc_rows(&mut core, "zanzibar").is_empty(),
        "the old word does not"
    );
    let found = core
        .request("vnoc/search", json!({ "query": "kilimanjaro" }))
        .unwrap();
    assert_eq!(
        found["revision"], revision,
        "a body is not a change to the index"
    );
    // an update that announced would have done so right after it stored the text; give it the time, then flush the frames in flight
    std::thread::sleep(std::time::Duration::from_millis(500));
    core.request("vnoc/ping", Value::Null).unwrap();
    let announced: Vec<_> = core
        .notifications
        .iter()
        .filter(|(method, _)| method == "vnoc/indexChanged")
        .collect();
    assert!(announced.is_empty(), "a body edit announced {announced:?}");
    assert_eq!(
        core.request("vnoc/structure", Value::Null).unwrap()["revision"],
        revision
    );

    // a doc of a Missing node: its code is not there, and the doc is found all the same
    let gone = "0000000000000000000000000A";
    write_record(&root, gone, "nested.py", "Gone");
    let notes = root
        .join(".vnoc/nodes")
        .join(&gone[24..])
        .join(gone)
        .join("notes.md");
    std::fs::write(&notes, "# Notes\nthe plains of serengeti\n").unwrap();
    core.notify("vnoc/filesChanged", json!({ "paths": [&notes] }));
    core.wait_for("vnoc/indexChanged");
    let rows = wait_for_doc_rows(&mut core, "serengeti");
    assert_eq!(rows.len(), 1, "{rows:?}");
    let row = &rows[0];
    assert_eq!(
        (row["missing"].clone(), row["node"].clone()),
        (json!(true), Value::Null),
        "{row}"
    );
    assert_eq!(
        (
            row["node_id"].as_str(),
            row["node_name"].as_str(),
            row["node_kind"].as_str(),
            row["node_path"].as_str()
        ),
        (
            Some(gone),
            Some("Gone"),
            Some("function"),
            Some("nested.py")
        ),
        "{row}"
    );
    assert_eq!(
        std::path::Path::new(row["doc_path"].as_str().unwrap()),
        notes,
        "{row}"
    );

    // a doc of a node whose code is not read (ignored): no node, and not Missing
    let unread = "0000000000000000000000000B";
    write_record(&root, unread, "ignored/x.py", "f");
    let hush = root
        .join(".vnoc/nodes")
        .join(&unread[24..])
        .join(unread)
        .join("notes.md");
    std::fs::write(&hush, "# Hush\nthe savannah of tanganyika\n").unwrap();
    core.notify("vnoc/filesChanged", json!({ "paths": [&hush] }));
    let rows = wait_for_doc_rows(&mut core, "tanganyika");
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(
        (rows[0]["missing"].clone(), rows[0]["node"].clone()),
        (json!(false), Value::Null),
        "{}",
        rows[0]
    );
    assert_eq!(rows[0]["node_id"], unread, "{}", rows[0]);
    assert_eq!(rows[0]["node_path"], "ignored/x.py", "{}", rows[0]);

    // `kind:` and `in:` narrow the docs by their node
    write_body("zanzibar");
    core.notify("vnoc/filesChanged", json!({ "paths": [&doc] }));
    assert_eq!(wait_for_doc_rows(&mut core, "zanzibar").len(), 1);
    assert_eq!(doc_rows(&mut core, "kind:class zanzibar").len(), 1);
    assert!(doc_rows(&mut core, "kind:fn zanzibar").is_empty());
    assert_eq!(doc_rows(&mut core, "in:nested.py zanzibar").len(), 1);
    assert!(doc_rows(&mut core, "in:other/ zanzibar").is_empty());
    core.finish();
}

#[test]
fn structure_carries_the_lost_marker_of_the_sample_and_only_it() {
    // `tests/sample/` (a copy of it, outside this repository): `rate_for`'s record says its ID is in the code, and the code has none
    let root = std::env::temp_dir().join(format!("vnoc-lifecycle-lost-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    testdir::remove_at_end(&root);
    copy_tree(&repo_root().join("crates/vnoc/tests/sample"), &root);
    let mut core = Core::start(Some(driver_path()), &root);
    let s = core.request("vnoc/structure", Value::Null).unwrap();
    assert_eq!(
        s["lost_markers"],
        json!([{
            "id": "4KF02248CHCTYAG49B0KKZ5SD7",
            "key": "billing/tax.py::rate_for",
            "kind": "function",
            "path": "billing/tax.py",
            "qualname": "rate_for"
        }]),
        "{s}"
    );
    // the Missing node is Missing, not lost, and the nodes found by their marker are not in it
    assert_eq!(s["missing"].as_array().unwrap().len(), 1);
    core.finish();
}

#[test]
fn a_doc_made_by_the_command_shows_in_a_running_core_and_the_editors_attach_still_makes_a_second_file_for_one_title()
 {
    // a started project (`vnoc init` would have written this), and a core running on it
    let (mut core, root) = orders_project("by-command", Some("format = 1\n"));
    let key = "orders.py::OrderService.parse_order";

    // the command attaches a doc, in another process, while the core runs
    let out = Command::new(env!("CARGO_BIN_EXE_vnoc"))
        .current_dir(&root)
        .env_remove("VNOC_DRIVER")
        .stdin(Stdio::null())
        .arg("--driver")
        .arg(driver_path())
        .args(["doc", "new", key, "--title", "Made by a command"])
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );

    // the watcher says what changed (`.vnoc/**` and `*.py`): the file the command wrote the ID line into, and the doc it made
    let said = String::from_utf8_lossy(&out.stdout).into_owned();
    let doc = said
        .lines()
        .find_map(|l| l.strip_prefix("created      "))
        .unwrap();
    let doc = root.join(doc.split("   ").next().unwrap());
    assert!(doc.is_file(), "{said}");
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [root.join("orders.py"), doc] }),
    );
    // the core's tree has the node, found by the ID line the command wrote, with one doc
    let shown = structure_when(&mut core, |s| {
        find_node(&s["root"], &|n| n["id"] == key).is_some_and(|n| n["docs"] == 1)
    });
    let node = find_node(&shown["root"], &|n| n["id"] == key).unwrap();
    assert_eq!(node["link"], "marker");
    let id = node["node_id"].as_str().unwrap().to_string();
    let docs = core.request("vnoc/docs", json!({ "id": id })).unwrap();
    assert_eq!(docs[0]["file"], "made-by-a-command.md");
    assert_eq!(docs[0]["title"], "Made by a command");

    // the extension's attach (the editor sink, `again`) with the same title makes a second file, as it always did, with no new edit
    let second = core
        .request(
            "vnoc/attach",
            attach_params(&root, key, "Made by a command", None),
        )
        .expect("attach answers");
    assert_eq!(second["id"], json!(id));
    assert!(
        second["doc"]
            .as_str()
            .unwrap()
            .ends_with("made-by-a-command-2.md"),
        "{second}"
    );
    assert!(
        core.edit_requests.is_empty(),
        "the ID was in the code already"
    );
    core.finish();
}

/// A doc's file with this frontmatter between its `---` lines (what a person or an agent writes by hand) and the title `# <title>` after it.
fn write_doc_with(doc: &std::path::Path, id: &str, extra: &str, title: &str) {
    std::fs::write(
        doc,
        format!("---\nnode: {id}\nhint: orders.py::OrderService.parse_order\n{extra}---\n# {title}\n\nA note.\n"),
    )
    .unwrap();
}

#[test]
fn vnoc_docs_and_the_search_rows_carry_the_tags_and_the_author_of_a_doc() {
    let (mut core, root) = orders_project("tags-wire", Some("format = 1\n"));
    let key = "orders.py::OrderService.parse_order";
    let plain = core
        .request("vnoc/attach", attach_params(&root, key, "Plain", None))
        .expect("attach answers");
    let id = plain["id"].as_str().unwrap().to_string();
    core.wait_for("vnoc/indexChanged");
    let tagged = core
        .request("vnoc/attach", attach_params(&root, key, "Tagged", None))
        .expect("attach answers");
    let doc = PathBuf::from(tagged["doc"].as_str().unwrap());
    write_doc_with(
        &doc,
        &id,
        "author: claude-code\ntags: [plan, billing]\n",
        "Tagged",
    );
    core.notify("vnoc/filesChanged", json!({ "paths": [&doc] }));

    // `vnoc/docs`: each doc says its tags and author; a doc with none says so (an empty list, null)
    let docs = core.request("vnoc/docs", json!({ "id": id })).unwrap();
    let docs = docs.as_array().unwrap();
    let by_file = |file: &str| docs.iter().find(|d| d["file"] == file).unwrap();
    assert_eq!(by_file("tagged.md")["tags"], json!(["plan", "billing"]));
    assert_eq!(by_file("tagged.md")["author"], "claude-code");
    assert_eq!(by_file("plain.md")["tags"], json!([]));
    assert_eq!(by_file("plain.md")["author"], Value::Null);

    // `vnoc/search`: a query of a tag alone is a doc row, with the tags and the author; `kind:fn` alone is none
    let rows = wait_for_doc_rows(&mut core, "tag:plan");
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0]["title"], "Tagged");
    assert_eq!(rows[0]["tags"], json!(["plan", "billing"]));
    assert_eq!(rows[0]["author"], "claude-code");
    assert_eq!(rows[0]["node"], key);
    assert!(
        rows[0]["snippet"].as_str().unwrap().starts_with("A note."),
        "the start of the body: {}",
        rows[0]
    );
    assert_eq!(rows[0]["title_match"], json!([]));
    assert!(doc_rows(&mut core, "kind:fn").is_empty());
    assert_eq!(doc_rows(&mut core, "author:Claude-Code").len(), 1);
    assert!(doc_rows(&mut core, "tag:plan author:somebody-else").is_empty());
    // the nodes of that query: the function that has such a doc
    let found = core
        .request("vnoc/search", json!({ "query": "tag:plan" }))
        .unwrap();
    assert_eq!(found["nodes"].as_array().unwrap().len(), 1);
    assert_eq!(found["nodes"][0]["id"], key);
    assert!(found["notes"].as_array().unwrap().is_empty());
    core.finish();
}

#[test]
fn a_doc_whose_tags_were_edited_by_hand_is_found_by_the_new_tag_with_no_index_changed() {
    // IDs off: the attach writes no line into the code, so only the doc's own text changes below
    let (mut core, root) = orders_project(
        "tags-by-hand",
        Some("format = 1\n\n[ids]\ndefault = \"none\"\n"),
    );
    let key = "orders.py::OrderService.parse_order";
    let made = core
        .request("vnoc/attach", attach_params(&root, key, "Zoo notes", None))
        .expect("attach answers");
    let id = made["id"].as_str().unwrap().to_string();
    let doc = PathBuf::from(made["doc"].as_str().unwrap());
    // the attach's own update has landed when the tree shows the doc (an `indexChanged` already waiting may be the first build's)
    let shown = structure_when(&mut core, |s| {
        find_node(&s["root"], &|n| n["id"] == key).is_some_and(|n| n["docs"] == 1)
    });
    assert!(doc_rows(&mut core, "tag:plan").is_empty(), "no tags yet");
    let revision = shown["revision"].clone();

    // a person writes `tags: [plan]` by hand
    core.request("vnoc/ping", Value::Null).unwrap();
    core.notifications.clear();
    write_doc_with(&doc, &id, "tags: [plan]\n", "Zoo notes");
    core.notify("vnoc/filesChanged", json!({ "paths": [&doc] }));
    let rows = wait_for_doc_rows(&mut core, "tag:plan");
    assert_eq!(rows.len(), 1, "found by the new tag");
    assert_eq!(rows[0]["tags"], json!(["plan"]));

    // then another, in the YAML block form, in capitals: read lower case, the old one is gone
    write_doc_with(&doc, &id, "tags:\n  - Billing\n  - draft\n", "Zoo notes");
    core.notify("vnoc/filesChanged", json!({ "paths": [&doc] }));
    let rows = wait_for_doc_rows(&mut core, "tag:billing");
    assert_eq!(rows.len(), 1, "the block form is read");
    assert_eq!(rows[0]["tags"], json!(["billing", "draft"]));
    assert!(
        doc_rows(&mut core, "tag:plan").is_empty(),
        "the old tag does not"
    );
    assert!(doc_rows(&mut core, "-tag:draft").is_empty());

    // the tags are not a change to the index: the same revision, and nothing announced
    assert_eq!(
        core.request("vnoc/structure", Value::Null).unwrap()["revision"],
        revision
    );
    std::thread::sleep(std::time::Duration::from_millis(500));
    core.request("vnoc/ping", Value::Null).unwrap();
    let announced: Vec<_> = core
        .notifications
        .iter()
        .filter(|(method, _)| method == "vnoc/indexChanged")
        .collect();
    assert!(announced.is_empty(), "a tag edit announced {announced:?}");
    core.finish();
}

// ---------------------------------------------------------------------------------------------------------------------------------- tours (TR15a)
//
// The core answers the extension for tours (docs/26-tours/03-core.md §8): the requests, the notifications, and what a path of `vnoc/filesChanged` is to a tour. The
// agent and the reader are other processes here: `vnoc tour …` commands, as in life.

/// A copy of the sample project outside this repository, symlinks resolved (the paths the editor sends are under the folder it opened).
fn tour_project(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("vnoc-tours-core-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    testdir::remove_at_end(&dir);
    copy_tree(&repo_root().join("crates/vnoc/tests/sample"), &dir);
    dunce::canonicalize(dir).unwrap()
}

/// `vnoc <args>` in the project, as another process, with `input` on its standard input.
fn vnoc_tour(root: &Path, args: &[&str], input: &str) -> std::process::Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_vnoc"))
        .current_dir(root)
        .env_remove("VNOC_DRIVER")
        .env_remove("VNOC_DRIVERS")
        .arg("--driver")
        .arg(driver_path())
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

fn vnoc_ok(root: &Path, args: &[&str], input: &str) -> String {
    let out = vnoc_tour(root, args, input);
    assert!(
        out.status.success(),
        "vnoc {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

const RETRY: &str = "billing/charge.py::retry_charge";

const RETRY_BODY: &str = "retry_charge calls the gateway and tries again when the call drops, up to a fixed number of attempts, then gives up with an error that names the order.

## 14-15 One attempt, as a function
one_try is the single charge call; keeping it in a function lets the loop below treat \"charge\" as one thing that either returns or raises.

### 15 The call itself
This is the only line that talks to the gateway, so it is the only place a dropped connection can come from.

## 17-22 Try, and try again
Only a dropped connection is retried: any other error leaves the loop at once. When every attempt drops, the function raises ChargeError.
";

/// A tour started in the project by another process; its id.
fn start_tour(root: &Path) -> String {
    let out = vnoc_ok(
        root,
        &["tour", "start", "--title", "retry_charge", "--json"],
        "",
    );
    serde_json::from_str::<Value>(&out).unwrap()["tour"]
        .as_str()
        .unwrap()
        .to_string()
}

fn add_retry(root: &Path, tour: &str) {
    vnoc_ok(
        root,
        &["tour", "add", tour, RETRY, "--body-file", "-"],
        RETRY_BODY,
    );
}

fn tour_file(root: &Path, id: &str) -> PathBuf {
    root.join(format!(".vnoc/local/tours/{id}.jsonl"))
}

fn state_file(root: &Path, id: &str) -> PathBuf {
    root.join(format!(".vnoc/local/tour-state/{id}.json"))
}

/// A core on the project with its first build done: the index revision it has.
fn ready_core(root: &Path) -> (Core, u64) {
    let mut core = Core::start(Some(driver_path()), root);
    let structure = core.request("vnoc/structure", Value::Null).unwrap();
    let revision = structure["revision"].as_u64().unwrap();
    core.wait_for("vnoc/indexChanged"); // the first build's: what comes after is a change
    (core, revision)
}

impl Core {
    /// Waits long enough for anything the core was going to send about what it was just told, then drains what arrived: `notifications` is complete.
    fn settle(&mut self) {
        std::thread::sleep(std::time::Duration::from_millis(500));
        self.request("vnoc/ping", Value::Null).unwrap();
    }

    fn saw(&self, method: &str) -> usize {
        self.notifications
            .iter()
            .filter(|(m, _)| m == method)
            .count()
    }

    /// The tour as the stage has it.
    fn tour(&mut self, id: &str) -> Value {
        self.request("vnoc/tour", json!({ "id": id })).unwrap()
    }
}

#[test]
fn tours_lists_a_tour_started_in_another_process() {
    let root = tour_project("list");
    let (mut core, _) = ready_core(&root);
    let empty = core.request("vnoc/tours", Value::Null).unwrap();
    assert_eq!(empty["tours"], json!([]));
    let id = start_tour(&root);
    // a request with no `check` and one with the id: both answer, `null` params too
    for params in [json!({}), json!({ "check": [id] }), Value::Null] {
        let listed = core.request("vnoc/tours", params).unwrap();
        let rows = listed["tours"].as_array().unwrap();
        assert_eq!(rows.len(), 1, "{listed}");
        assert_eq!(rows[0]["id"], json!(id));
        assert_eq!(rows[0]["state"], "writing");
        assert_eq!(rows[0]["quiet"], false);
        assert_eq!(rows[0]["place"], Value::Null, "nobody has opened it: new");
        assert_eq!(rows[0]["root"], Value::Null, "no stop yet");
    }
    // the row asked for has its freshness; a tour with nothing written is fresh
    let listed = core
        .request("vnoc/tours", json!({ "check": [id] }))
        .unwrap();
    assert_eq!(listed["tours"][0]["check"], "fresh");
    assert_eq!(
        core.request("vnoc/tours", json!({ "check": ["no such tour"] }))
            .unwrap_err()["code"],
        -32602
    );
    core.finish();
}

#[test]
fn an_add_is_tours_changed_and_never_index_changed_and_a_batch_of_tour_paths_starts_no_update() {
    let root = tour_project("add");
    let (mut core, revision) = ready_core(&root);
    let id = start_tour(&root);
    // a file the core was never told about: an index update would find it (a walk reads what is new), and announce it
    std::fs::write(root.join("unlisted.py"), "def unlisted():\n    pass\n").unwrap();

    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [tour_file(&root, &id)] }),
    );
    assert_eq!(core.wait_for("vnoc/toursChanged"), json!({ "ids": [id] }));
    add_retry(&root, &id);
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [
            tour_file(&root, &id),
            root.join(".vnoc/local/tours.lock"),
            root.join(".vnoc/local/tours"),
        ] }),
    );
    core.settle();
    // everything one `add` caused, from the tour's file, the lock and the folder the watcher named: one word, and not the index's
    assert_eq!(
        core.notifications,
        [("vnoc/toursChanged".to_string(), json!({ "ids": [id] }))]
    );
    assert_eq!(core.saw("vnoc/indexChanged"), 0, "a tour is not the index");
    let structure = core.request("vnoc/structure", Value::Null).unwrap();
    assert_eq!(structure["revision"].as_u64().unwrap(), revision);
    let names: Vec<&str> = structure["root"]["children"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|c| c["name"].as_str())
        .collect();
    assert!(!names.contains(&"unlisted.py"), "no update ran: {names:?}");
    // the tour is there, with its stop
    let listed = core.request("vnoc/tours", json!({})).unwrap();
    assert_eq!(listed["tours"][0]["written"], 1);
    assert_eq!(listed["tours"][0]["root"]["name"], "retry_charge");

    // a mixed batch updates for the other path only; an empty batch is "look again", as it was
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [tour_file(&root, &id), root.join("unlisted.py")] }),
    );
    core.wait_for("vnoc/toursChanged");
    let changed = core.wait_for("vnoc/indexChanged");
    assert_eq!(changed["revision"].as_u64().unwrap(), revision + 1);
    core.finish();
}

#[test]
fn vnoc_tour_twice_reads_the_stops_files_once_and_a_change_to_one_of_them_is_tours_changed() {
    let root = tour_project("memory");
    let (mut core, _) = ready_core(&root);
    let id = start_tour(&root);
    add_retry(&root, &id);
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [tour_file(&root, &id)] }),
    );
    core.wait_for("vnoc/toursChanged");

    let first = core.tour(&id);
    assert_eq!(first["check"]["fresh"], true, "{first}");
    assert_ne!(first["check"]["from"], "memory");
    let recorded = std::fs::read(state_file(&root, &id)).unwrap();
    // the stop's file is gone from the disk, and nobody told the core: an answer from memory does not know, a read would
    let source = root.join("billing/charge.py");
    let text = std::fs::read_to_string(&source).unwrap();
    std::fs::remove_file(&source).unwrap();
    let second = core.tour(&id);
    assert_eq!(second["check"]["from"], "memory", "{second}");
    assert_eq!(second["check"]["fresh"], true);
    assert_eq!(second["stops"], first["stops"]);
    assert_eq!(
        std::fs::read(state_file(&root, &id)).unwrap(),
        recorded,
        "nothing was recorded again: nothing was read"
    );

    // told, the core drops it and says so; the next ask reads again and finds the stop gone
    core.notify("vnoc/filesChanged", json!({ "paths": [source] }));
    assert_eq!(core.wait_for("vnoc/toursChanged"), json!({ "ids": [id] }));
    let third = core.tour(&id);
    assert_eq!(third["check"]["from"], "check");
    assert_eq!(third["check"]["gone"], 1);
    assert_eq!(third["stops"][0]["check"], "gone");

    // the file is back, changed in the lines the stop was about: the stop is changed
    std::fs::write(
        &source,
        text.replacen("def retry_charge", "def retry_charge_v2", 1),
    )
    .unwrap();
    core.notify("vnoc/filesChanged", json!({ "paths": [source] }));
    core.wait_for("vnoc/toursChanged");
    let fourth = core.tour(&id);
    assert_eq!(fourth["check"]["from"], "check");
    assert_ne!(fourth["stops"][0]["check"], Value::Null, "{fourth}");
    core.finish();
}

#[test]
fn a_change_to_another_file_is_not_tours_changed_and_the_answer_is_kept() {
    let root = tour_project("other");
    let (mut core, _) = ready_core(&root);
    let id = start_tour(&root);
    add_retry(&root, &id);
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [tour_file(&root, &id)] }),
    );
    core.wait_for("vnoc/toursChanged");
    core.tour(&id);

    let other = root.join("orders/status.py");
    let mut text = std::fs::read_to_string(&other).unwrap();
    text.push_str("\n\ndef added_later():\n    pass\n");
    std::fs::write(&other, text).unwrap();
    core.notify("vnoc/filesChanged", json!({ "paths": [other] }));
    core.wait_for("vnoc/indexChanged"); // the index is the source's
    core.settle();
    assert_eq!(core.saw("vnoc/toursChanged"), 0);
    assert_eq!(core.tour(&id)["check"]["from"], "memory");
    core.finish();
}

#[test]
fn tour_go_writes_the_state_file_and_does_not_echo_but_another_process_does() {
    let root = tour_project("go");
    let (mut core, _) = ready_core(&root);
    let id = start_tour(&root);
    add_retry(&root, &id);

    // the core's own move: the place is written, the answer is the place
    let place = core
        .request("vnoc/tourGo", json!({ "id": id, "move": "next" }))
        .unwrap();
    assert_eq!(place["at"], "s1");
    assert_eq!(place["by"], "reader");
    // the answer has the current stop and the numbers of "stop 1 of N · 1 of M": made from the tour, not kept in the state file
    assert_eq!(place["stop"], "s1");
    assert_eq!(place["position"]["stop"], 1);
    assert_eq!(place["position"]["step"], 1);
    assert!(
        place["position"]["of"].as_u64().unwrap() >= 1
            && place["position"]["steps"].as_u64().unwrap() >= 1
    );
    let written: Value =
        serde_json::from_slice(&std::fs::read(state_file(&root, &id)).unwrap()).unwrap();
    assert_eq!(written["place"]["at"], "s1");
    assert!(
        written["place"].get("stop").is_none() && written["place"].get("position").is_none(),
        "the state file keeps the place only"
    );
    // the watcher reports the write: it is the core's own, and not a move
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [state_file(&root, &id)] }),
    );
    core.settle();
    assert_eq!(core.saw("vnoc/tourPlaceChanged"), 0, "an echo");
    assert_eq!(core.saw("vnoc/indexChanged"), 0);

    // another process moves it
    vnoc_ok(&root, &["tour", "go", &id, "s1.b1"], "");
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [state_file(&root, &id)] }),
    );
    let moved = core.wait_for("vnoc/tourPlaceChanged");
    assert_eq!(moved["id"], json!(id));
    assert_eq!(moved["place"]["at"], "s1.b1");
    assert_eq!(moved["place"]["by"], "command");
    assert_eq!(moved["place"]["stop"], "s1");
    assert_eq!(moved["place"]["position"]["step"], 2);

    // the same state file rewritten for a check (a change to the stop's file, then the next ask) is no move: the place is the one told
    let source = root.join("billing/charge.py");
    let text = std::fs::read_to_string(&source).unwrap();
    std::fs::write(&source, format!("{text}\n\ndef added_later():\n    pass\n")).unwrap();
    core.notify("vnoc/filesChanged", json!({ "paths": [source] }));
    core.wait_for("vnoc/indexChanged");
    assert_eq!(core.tour(&id)["check"]["from"], "check");
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [state_file(&root, &id)] }),
    );
    core.settle();
    assert_eq!(
        core.saw("vnoc/tourPlaceChanged"),
        0,
        "a check recorded is not a move"
    );
    // and the view has the place the reader is at
    let shown = core.tour(&id);
    assert_eq!(shown["place"]["at"], "s1.b1");
    assert_eq!(shown["place"]["stop"], "s1");
    assert_eq!(shown["writing"], Value::Null);
    // the list says each row's second line, and `tourOpen` answers a place with its stop too
    let row = core.request("vnoc/tours", json!({})).unwrap()["tours"][0].clone();
    assert!(
        row["words"].as_str().unwrap().starts_with("1 stop"),
        "{row}"
    );
    // the one word `words` starts with is a field of its own
    assert_eq!(row["state_word"], "writing", "{row}");
    let opened = core
        .request("vnoc/tourOpen", json!({ "id": id, "open": true }))
        .unwrap();
    assert_eq!(
        (opened["open"].clone(), opened["stop"].clone()),
        (json!(true), json!("s1"))
    );
    core.finish();
}

#[test]
fn tour_go_refuses_what_the_command_refuses_and_tour_open_sets_open() {
    let root = tour_project("open");
    let (mut core, _) = ready_core(&root);
    let id = start_tour(&root);
    add_retry(&root, &id);
    let nope = core
        .request("vnoc/tourGo", json!({ "id": id, "move": "s9" }))
        .unwrap_err();
    assert_eq!(nope["code"], -32602);
    assert!(nope["message"].as_str().unwrap().contains("no stop s9"));
    let nope = core
        .request("vnoc/tourGo", json!({ "id": id, "move": "sideways" }))
        .unwrap_err();
    assert_eq!(nope["code"], -32602);
    assert_eq!(
        core.request(
            "vnoc/tourGo",
            json!({ "id": "no-such-0000", "move": "next" })
        )
        .unwrap_err()["code"],
        -32602
    );

    let opened = core
        .request("vnoc/tourOpen", json!({ "id": id, "open": true }))
        .unwrap();
    assert_eq!(opened["open"], true);
    assert_eq!(opened["at"], "cover");
    let where_ = vnoc_ok(&root, &["tour", "where", &id, "--json"], "");
    assert_eq!(
        serde_json::from_str::<Value>(&where_).unwrap()["open"],
        true
    );
    let closed = core
        .request("vnoc/tourOpen", json!({ "id": id, "open": false }))
        .unwrap();
    assert_eq!(closed["open"], false);
    core.finish();
}

#[test]
fn tour_halt_and_then_an_add_from_the_command_is_refused_as_stopped() {
    let root = tour_project("halt");
    let (mut core, _) = ready_core(&root);
    let id = start_tour(&root);
    let halted = core.request("vnoc/tourHalt", json!({ "id": id })).unwrap();
    assert_eq!(halted, json!({ "halt": "written", "state": "stopping" }));
    let out = vnoc_tour(
        &root,
        &["tour", "add", &id, RETRY, "--body-file", "-"],
        RETRY_BODY,
    );
    assert!(!out.status.success(), "the add is refused");
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    )
    .to_lowercase();
    assert!(said.contains("stopped"), "{said}");
    let again = core.request("vnoc/tourHalt", json!({ "id": id })).unwrap();
    assert_eq!(again["halt"], "already");
    core.finish();
}

#[test]
fn an_answer_of_vnoc_tour_has_the_steps_the_place_and_what_the_row_says() {
    let root = tour_project("view");
    let (mut core, _) = ready_core(&root);
    let id = start_tour(&root);
    add_retry(&root, &id);
    let shown = core.tour(&id);
    let stop = &shown["stops"][0];
    let steps: Vec<(&str, u64)> = stop["reading"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| (s["id"].as_str().unwrap(), s["depth"].as_u64().unwrap()))
        .collect();
    assert_eq!(steps, [("s1", 0), ("s1.b1", 1), ("s1.b2", 2), ("s1.b3", 1)]);
    assert_eq!(stop["reading"][2]["parent"], "s1.b1");
    assert!(
        stop["reading"]
            .as_array()
            .unwrap()
            .iter()
            .all(|s| s["fresh"] == "fresh")
    );
    assert_eq!(shown["place"]["at"], "cover");
    assert_eq!(shown["minutes"], 2);
    // being written with no plan: the size is not known (`null`, not left out), and the file was just written: not quiet
    assert_eq!(shown["of"], Value::Null);
    assert_eq!(shown["quiet"], false);
    // the file untouched for five minutes: the view says no news, and the row says the same
    let file = std::fs::File::options()
        .write(true)
        .open(tour_file(&root, &id))
        .unwrap();
    file.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(6 * 60))
        .unwrap();
    drop(file);
    let shown = core.tour(&id);
    assert_eq!(shown["quiet"], true, "{shown}");
    let row = core.request("vnoc/tours", json!({})).unwrap()["tours"][0].clone();
    assert_eq!(row["quiet"], true);
    assert!(
        row["words"].as_str().unwrap().starts_with("1 stop"),
        "{row}"
    );
    assert_eq!(row["state_word"], "no news", "{row}");
    let row = core.request("vnoc/tours", json!({})).unwrap()["tours"][0].clone();
    assert_eq!(
        row["root"],
        json!({ "kind": "function", "name": "retry_charge" })
    );
    assert_eq!(row["place"], Value::Null);
    core.request("vnoc/tourGo", json!({ "id": id, "move": "s1.b3" }))
        .unwrap();
    let row = core.request("vnoc/tours", json!({})).unwrap()["tours"][0].clone();
    // the last step of the only stop: it has been read
    assert_eq!(row["place"], json!({ "stop": 1, "at": "step", "seen": 1 }));
    core.finish();
}

// ---------------------------------------------------------------------------------------------------------------------------------- tours (TR15b)
//
// Tours on a node, a stop as written, and the count for a node (docs/26-tours/03-core.md §6, §8).

const PARSE: &str = "orders/service.py::OrderService.parse_order";
const PLACE: &str = "orders/service.py::OrderService.place";
/// A stop that is one step: one paragraph, so no blocks are asked for.
const ONE_STEP: &str = "It does one small thing, and the code around it relies on that: read it as a single step, with nothing hidden behind a second paragraph of explanation.\n";

fn git_in(root: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .expect("git is installed");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// The sample project as a git repository with everything committed, so a finished tour is pinned.
fn tour_git_project(label: &str) -> PathBuf {
    let root = tour_project(label);
    git_in(&root, &["init", "-q"]);
    // a local identity: the core's own `git commit` (Commit and Pin) must work on a machine with no global one, as CI
    git_in(&root, &["config", "user.name", "t"]);
    git_in(&root, &["config", "user.email", "t@t"]);
    git_in(&root, &["config", "commit.gpgsign", "false"]);
    git_in(&root, &["add", "-A"]);
    git_in(&root, &["commit", "-qm", "sample"]);
    root
}

/// A finished tour with these stops (each one step); its id.
fn finished_tour(root: &Path, title: &str, stops: &[&str]) -> String {
    let out = vnoc_ok(root, &["tour", "start", "--title", title, "--json"], "");
    let id = serde_json::from_str::<Value>(&out).unwrap()["tour"]
        .as_str()
        .unwrap()
        .to_string();
    for (n, stop) in stops.iter().enumerate() {
        // a node said again is a second visit to the first stop on it (`--same-as`), as a tour says it: a second stop beside it is refused
        let first = stops.iter().position(|s| s == stop).unwrap();
        let same = format!("s{}", first + 1);
        let mut args = vec!["tour", "add", &id, stop, "--body-file", "-"];
        if first < n {
            args.extend(["--same-as", &same]);
        }
        vnoc_ok(root, &args, ONE_STEP);
    }
    vnoc_ok(root, &["tour", "finish", &id, "--no-ids"], "");
    id
}

fn on_rows(core: &mut Core, node: &str) -> Vec<Value> {
    core.request("vnoc/tours", json!({ "on": node })).unwrap()["tours"]
        .as_array()
        .unwrap()
        .clone()
}

fn tell_tour_changed(core: &mut Core, root: &Path, id: &str) {
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [tour_file(root, id)] }),
    );
    core.wait_for("vnoc/toursChanged");
}

#[test]
fn tours_on_a_node_lists_the_tours_through_it_with_line_2_and_a_file_lists_those_with_stops_in_it()
{
    let root = tour_git_project("on");
    let (mut core, _) = ready_core(&root);
    let first = finished_tour(&root, "parse first", &[PARSE]);
    let second = finished_tour(&root, "place then parse", &[PLACE, PARSE]);
    let apart = finished_tour(&root, "elsewhere", &["billing/charge.py::refund"]);
    for id in [&first, &second, &apart] {
        tell_tour_changed(&mut core, &root, id);
    }

    let rows = on_rows(&mut core, PARSE);
    let said: Vec<(&str, &str, &str)> = rows
        .iter()
        .map(|r| {
            (
                r["id"].as_str().unwrap(),
                r["on"]["how"].as_str().unwrap(),
                r["on"]["words"].as_str().unwrap(),
            )
        })
        .collect();
    // the same order as the list, and only the tours that pass through the function
    let all = core.request("vnoc/tours", json!({})).unwrap()["tours"]
        .as_array()
        .unwrap()
        .clone();
    let order: Vec<&str> = all
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .filter(|id| *id != apart)
        .collect();
    assert_eq!(said.iter().map(|s| s.0).collect::<Vec<_>>(), order);
    for (id, how, words) in &said {
        if *id == first {
            assert_eq!((*how, *words), ("starts", "starts here"));
        } else {
            assert_eq!((*how, *words), ("stops", "stop 2 of 2"), "{id}");
        }
    }
    assert_eq!(rows.len(), 2);
    assert!(rows[0]["on"]["of"].as_u64().unwrap() >= 1);

    // the command says the same words for the same node
    let listed = vnoc_ok(&root, &["tour", "list", "--on", PARSE, "--json"], "");
    let listed: Value = serde_json::from_str(&listed).unwrap();
    let by_command: Vec<(String, String)> = listed["tours"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            (
                r["id"].as_str().unwrap().to_string(),
                r["on"]["words"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    let by_request: Vec<(String, String)> = rows
        .iter()
        .map(|r| {
            (
                r["id"].as_str().unwrap().to_string(),
                r["on"]["words"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(by_request, by_command);

    // a file: the tours with stops in it, the stops inside it said
    let in_file = on_rows(&mut core, "orders/service.py");
    let words: Vec<(&str, &str)> = in_file
        .iter()
        .map(|r| {
            (
                r["on"]["how"].as_str().unwrap(),
                r["on"]["words"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(in_file.len(), 2, "{in_file:?}");
    assert!(words.contains(&("inside", "1 stop inside")), "{words:?}");
    assert!(words.contains(&("inside", "2 stops inside")), "{words:?}");
    // a node nothing passes through, a node that is not there, and the root
    assert!(on_rows(&mut core, "api/app.py").is_empty());
    assert_eq!(
        core.request("vnoc/tours", json!({ "on": "no/such.py" }))
            .unwrap_err()["code"],
        -32602
    );
    let structure = core.request("vnoc/structure", Value::Null).unwrap();
    let root_key = structure["root"]["id"].as_str().unwrap().to_string();
    let refused = core
        .request("vnoc/tours", json!({ "on": root_key }))
        .unwrap_err();
    assert_eq!(
        refused["message"],
        "the project's root folder is every tour's: name a folder in it"
    );
    core.finish();
}

#[test]
fn tour_counts_counts_tours_not_stops_by_the_key_of_structure_and_a_tour_write_never_moves_the_revision()
 {
    let root = tour_git_project("counts");
    let (mut core, revision) = ready_core(&root);
    let empty = core.request("vnoc/tourCounts", Value::Null).unwrap();
    assert_eq!(empty, json!({ "counts": {} }));

    let one = finished_tour(&root, "one", &[PARSE, PARSE]);
    tell_tour_changed(&mut core, &root, &one);
    let counts = core.request("vnoc/tourCounts", Value::Null).unwrap();
    // two stops on one function are one tour; the file and the class that hold it count the tour too
    assert_eq!(counts["counts"][PARSE], 1, "{counts}");
    assert_eq!(counts["counts"]["orders/service.py"], 1, "{counts}");
    assert_eq!(
        counts["counts"]["orders/service.py::OrderService"], 1,
        "{counts}"
    );
    assert!(counts["counts"].get(PLACE).is_none(), "{counts}");
    // the key is the one `vnoc/structure` gives a node
    let structure = core.request("vnoc/structure", Value::Null).unwrap();
    let service = structure["root"]["children"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "orders")
        .unwrap()["children"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "service.py")
        .unwrap()
        .clone();
    assert_eq!(service["id"], "orders/service.py");

    let two = finished_tour(&root, "two", &[PARSE]);
    tell_tour_changed(&mut core, &root, &two);
    let counts = core.request("vnoc/tourCounts", Value::Null).unwrap();
    assert_eq!(counts["counts"][PARSE], 2, "{counts}");
    println!("tourCounts: {counts}");

    // one is deleted; the watcher says so; the count is 1
    vnoc_ok(&root, &["tour", "delete", &two], "");
    tell_tour_changed(&mut core, &root, &two);
    let counts = core.request("vnoc/tourCounts", Value::Null).unwrap();
    assert_eq!(counts["counts"][PARSE], 1, "{counts}");

    core.settle();
    assert_eq!(core.saw("vnoc/indexChanged"), 0, "a tour is not the index");
    let structure = core.request("vnoc/structure", Value::Null).unwrap();
    assert_eq!(structure["revision"].as_u64().unwrap(), revision);
    core.finish();
}

/// More requests waiting than the core has request slots: every one is answered, and so is a `vnoc/ping` sent after them. (The editor's pages ask for many things at once while the first
/// build runs.) With `async-lsp`'s `ConcurrencyLayer` at its default, the request that finds every slot taken waits for a free one in a place where the requests already running are not polled
/// and nothing is read from the editor: the slots never free, the core answers nothing more, and it does not even see its editor go away.
#[test]
fn more_requests_waiting_than_there_are_request_slots_are_all_answered_and_so_is_a_ping() {
    let root = tour_git_project("flood");
    let mut core = Core::start_with_env(
        Some(driver_path()),
        &root,
        &[
            ("VNOC_WAIT_LIMIT_MS", "1500"),
            ("VNOC_HOLD_FIRST_BUILD_MS", "3000"),
        ],
    );
    // a core that is stuck is killed after 40 s, so that the test fails instead of hanging
    let pid = core.child.id().to_string();
    let done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let watch = {
        let done = done.clone();
        std::thread::spawn(move || {
            for _ in 0..80 {
                if done.load(std::sync::atomic::Ordering::Relaxed) {
                    return;
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
            }
            let _ = Command::new("kill").arg(&pid).status();
        })
    };
    let slots = std::thread::available_parallelism().map_or(8, |n| n.get());
    let asked = slots * 4;
    for i in 0..asked {
        core.send(json!({ "jsonrpc": "2.0", "id": 1000 + i, "method": "vnoc/tourCounts" }));
    }
    core.send(json!({ "jsonrpc": "2.0", "id": 9999, "method": "vnoc/ping" }));
    let mut answered = std::collections::BTreeSet::new();
    while answered.len() < asked + 1 {
        let frame = core.read_frame_or_end();
        let Some(frame) = frame else { break };
        if frame["method"].is_null() {
            answered.insert(frame["id"].as_u64().unwrap());
        }
    }
    done.store(true, std::sync::atomic::Ordering::Relaxed);
    watch.join().unwrap();
    assert!(
        answered.contains(&9999),
        "the ping was never answered ({} of {} were)",
        answered.len(),
        asked + 1
    );
    assert_eq!(answered.len(), asked + 1, "every request is answered");
    core.finish();
}

/// A request that waits for a first build longer than the wait limit is refused with the words and `data.askAgain`; once the build is done the same request is
/// answered on its merits, and that refusal (an id that is not a tour) has no flag.
#[test]
fn a_request_that_waits_too_long_for_the_first_build_is_refused_with_the_ask_again_flag() {
    let root = tour_git_project("ask-again");
    let mut core = Core::start_with_env(
        Some(driver_path()),
        &root,
        &[
            ("VNOC_WAIT_LIMIT_MS", "300"),
            ("VNOC_HOLD_FIRST_BUILD_MS", "2500"),
        ],
    );
    let refused = core
        .request("vnoc/tourCalls", json!({ "id": "t-nope" }))
        .unwrap_err();
    println!("refusal: {refused}");
    assert_eq!(refused["code"], -32803, "{refused}");
    assert_eq!(refused["data"], json!({ "askAgain": true }), "{refused}");
    assert!(refused["message"].as_str().unwrap().ends_with("ask again"));
    let mut answered = None;
    for _ in 0..40 {
        match core.request("vnoc/tourCalls", json!({ "id": "t-nope" })) {
            Err(e) if e["data"]["askAgain"] == json!(true) => {
                std::thread::sleep(std::time::Duration::from_millis(100))
            }
            other => {
                answered = Some(other);
                break;
            }
        }
    }
    let e = answered.expect("the build ended").unwrap_err();
    assert_eq!(e["code"], -32602, "{e}");
    assert!(e.get("data").is_none() || e["data"].is_null(), "{e}");
    core.finish();
}

/// The count is made by a task of its own, and a request that is not answered in a moment says to ask again (it is not a failure): ask again.
fn tour_calls(core: &mut Core, id: &str) -> Value {
    for _ in 0..40 {
        match core.request("vnoc/tourCalls", json!({ "id": id })) {
            Ok(answer) => return answer,
            Err(e)
                if e["message"]
                    .as_str()
                    .is_some_and(|m| m.ends_with("ask again")) =>
            {
                std::thread::sleep(std::time::Duration::from_millis(100))
            }
            Err(e) => panic!("tourCalls: {e}"),
        }
    }
    panic!("the calls of {id} were never counted")
}

#[test]
fn tour_calls_counts_the_callees_that_are_not_stops_once_each_and_keeps_the_answer_until_a_stop_file_changes()
 {
    let root = tour_git_project("calls");
    let (mut core, _) = ready_core(&root);
    // `place` calls `parse_order`; `parse_order` calls `Line` and `Order`
    let alone = finished_tour(&root, "place alone", &[PLACE]);
    let both = finished_tour(&root, "place then parse", &[PLACE, PARSE]);
    let file = finished_tour(&root, "a file", &["orders/service.py"]);
    for id in [&alone, &both, &file] {
        tell_tour_changed(&mut core, &root, id);
    }
    // the callee is not a stop: counted
    let answer = tour_calls(&mut core, &alone);
    println!("tourCalls: {answer}");
    assert_eq!(answer, json!({ "off": { "s1": 1 } }));
    // the callee is a stop of the tour: not counted; the stop that calls two more is
    assert_eq!(tour_calls(&mut core, &both), json!({ "off": { "s2": 2 } }));
    // a file is not a function or a class
    assert_eq!(tour_calls(&mut core, &file), json!({ "off": {} }));
    // an id that is not a tour
    assert_eq!(
        core.request("vnoc/tourCalls", json!({ "id": "t-nope" }))
            .unwrap_err()["code"],
        -32602
    );

    // a second ask is the core's memory: the source was edited behind its back, and the answer is the one it gave
    let service = root.join("orders/service.py");
    let text = std::fs::read_to_string(&service).unwrap();
    std::fs::write(
        &service,
        text.replace("order = self.parse_order(raw)", "order = raw"),
    )
    .unwrap();
    assert_eq!(tour_calls(&mut core, &alone), json!({ "off": { "s1": 1 } }));
    // the editor says the file changed: the answer is dropped (and the tour is told of it), and asked anew
    core.notify("vnoc/filesChanged", json!({ "paths": [service] }));
    core.wait_for("vnoc/toursChanged");
    assert_eq!(tour_calls(&mut core, &alone), json!({ "off": {} }));
    core.finish();
}

#[test]
fn tour_calls_leaves_out_a_stop_whose_driver_ask_fails_and_keeps_the_count_all_the_same() {
    let root = tour_git_project("calls-fails");
    let (mut core, _) = ready_core(&root);
    // `place` calls `parse_order`; `apply_tax` is in a file that will not be readable by the driver
    let id = finished_tour(
        &root,
        "one that fails",
        &[PLACE, "billing/tax.py::apply_tax"],
    );
    tell_tour_changed(&mut core, &root, &id);
    // the file is broken behind the core's back: the index still has `apply_tax`, and the driver cannot read it
    let tax = root.join("billing/tax.py");
    let whole = std::fs::read_to_string(&tax).unwrap();
    std::fs::write(&tax, "def apply_tax(amount, country:\n").unwrap();
    let answer = tour_calls(&mut core, &id);
    println!("tourCalls: {answer}");
    // the stop that failed is left out; the other one is counted
    assert_eq!(answer, json!({ "off": { "s1": 1 } }));
    // and the count was kept: with the file whole again the answer is the same one, at once (a count made anew would have `apply_tax`'s two)
    std::fs::write(&tax, whole).unwrap();
    let again = core
        .request("vnoc/tourCalls", json!({ "id": id }))
        .expect("kept: answered at once, not 'ask again'");
    assert_eq!(again, json!({ "off": { "s1": 1 } }));
    core.finish();
}

#[test]
fn tour_code_gives_the_old_lines_of_a_pinned_tour_and_null_when_there_are_none_to_give() {
    let root = tour_git_project("code");
    let (mut core, _) = ready_core(&root);
    let id = finished_tour(&root, "parse", &[PARSE]);
    tell_tour_changed(&mut core, &root, &id);
    let shown = core.tour(&id);
    assert_eq!(shown["pinned"], true, "finish pinned it: {shown}");

    // not changed yet: any stop of a pinned tour has its code as written
    let now = core
        .request("vnoc/tourCode", json!({ "id": id, "stop": "s1" }))
        .unwrap();
    assert_eq!(now["path"], "orders/service.py");
    assert_eq!(now["lines"], json!([10, 13]));
    assert_eq!(now["lit"], json!([[10, 13]]));
    assert_eq!(now["commit"].as_str().unwrap().len(), 7);
    let written_first = now["code"][0].as_str().unwrap().to_string();
    assert_eq!(written_first, "    def parse_order(self, raw):");

    // the function is edited and committed: the stop is changed, and the code as written is still the old lines
    let path = root.join("orders/service.py");
    let text = std::fs::read_to_string(&path).unwrap();
    std::fs::write(
        &path,
        text.replace("raw[\"number\"], lines", "raw[\"number\"], list(lines)"),
    )
    .unwrap();
    git_in(&root, &["commit", "-qam", "edit parse_order"]);
    let old = core
        .request("vnoc/tourCode", json!({ "id": id, "stop": "s1" }))
        .unwrap();
    assert_eq!(
        old["code"], now["code"],
        "the commit's lines, not the file's"
    );
    assert!(old["code"].as_array().unwrap().iter().any(|l| {
        l.as_str()
            .unwrap()
            .ends_with("Order(raw[\"number\"], lines)")
    }));
    assert_eq!(old, now);

    // a stop the tour does not have is the request's mistake, in the words `go` uses
    let bad = core
        .request("vnoc/tourCode", json!({ "id": id, "stop": "s9" }))
        .unwrap_err();
    assert_eq!(bad["code"], -32602);
    assert_eq!(bad["message"], "no stop s9 in this tour");
    assert_eq!(
        core.request("vnoc/tourCode", json!({ "id": id, "stop": "nonsense" }))
            .unwrap_err()["code"],
        -32602
    );

    // not pinned: a tour still being written
    let writing = start_tour(&root);
    add_retry(&root, &writing);
    tell_tour_changed(&mut core, &root, &writing);
    let none = core
        .request("vnoc/tourCode", json!({ "id": writing, "stop": "s1" }))
        .unwrap();
    assert_eq!(none, Value::Null);

    // pinned to a commit this repository does not have
    let file = tour_file(&root, &id);
    let record = std::fs::read_to_string(&file).unwrap();
    let pinned: Value = record
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l).ok())
        .find(|r| r["type"] == "pin")
        .unwrap();
    let commit = pinned["commit"].as_str().unwrap();
    std::fs::write(&file, record.replace(commit, &"a".repeat(40))).unwrap();
    tell_tour_changed(&mut core, &root, &id);
    let missing = core
        .request("vnoc/tourCode", json!({ "id": id, "stop": "s1" }))
        .unwrap();
    assert_eq!(missing, Value::Null);
    core.finish();
}

#[test]
fn tour_code_says_where_each_step_was_at_the_commit_the_intro_and_each_block_and_detail() {
    let root = tour_git_project("code-steps");
    let (mut core, _) = ready_core(&root);
    let id = vnoc_ok(
        &root,
        &["tour", "start", "--title", "two stops", "--json"],
        "",
    );
    let id = serde_json::from_str::<Value>(&id).unwrap()["tour"]
        .as_str()
        .unwrap()
        .to_string();
    vnoc_ok(
        &root,
        &["tour", "add", &id, RETRY, "--body-file", "-"],
        RETRY_BODY,
    );
    vnoc_ok(
        &root,
        &["tour", "add", &id, PARSE, "--body-file", "-"],
        ONE_STEP,
    );
    vnoc_ok(&root, &["tour", "finish", &id, "--no-ids"], "");
    tell_tour_changed(&mut core, &root, &id);
    assert_eq!(core.tour(&id)["pinned"], true);

    // a stop with blocks and a detail: the intro is the stop's lines, each block and the detail its own, at the commit
    let blocks = core
        .request("vnoc/tourCode", json!({ "id": id, "stop": "s1" }))
        .unwrap();
    eprintln!("tourCode s1: {blocks}");
    let [first, last] = [
        blocks["lines"][0].as_u64().unwrap(),
        blocks["lines"][1].as_u64().unwrap(),
    ];
    assert_eq!(
        blocks["steps"],
        json!({ "s1": [first, last], "s1.b1": [14, 15], "s1.b2": [15, 15], "s1.b3": [17, 22] }),
        "{blocks}"
    );
    assert_eq!(blocks["lit"], json!([[14, 15], [15, 15], [17, 22]]));

    // a stop with no blocks: the intro is the whole stop
    let whole = core
        .request("vnoc/tourCode", json!({ "id": id, "stop": "s2" }))
        .unwrap();
    assert_eq!(
        whole["steps"],
        json!({ "s2": whole["lines"] }),
        "the intro is the stop's lines: {whole}"
    );
    core.finish();
}

// ---------------------------------------------------------------------------------------------------------------------------------- tours (TR15c)
//
// The user's actions as requests (docs/26-tours/03-core.md §8): each is the function of the command, and says what the command says.

/// A change to the file of the tour that git has not been told of, and one to a file the tour does not touch.
fn leave_uncommitted(root: &Path) {
    let service = root.join("orders/service.py");
    let text = std::fs::read_to_string(&service).unwrap();
    std::fs::write(
        &service,
        format!("{text}\n# a note added after the last commit\n"),
    )
    .unwrap();
    let tax = root.join("billing/tax.py");
    let text = std::fs::read_to_string(&tax).unwrap();
    std::fs::write(&tax, format!("{text}\n# not the tour's\n")).unwrap();
    std::fs::write(root.join("scratch.py"), "x = 1\n").unwrap();
}

fn git_out(root: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .unwrap();
    String::from_utf8(out.stdout).unwrap()
}

fn set_tour_setting(core: &mut Core, key: &str, value: &str) -> Value {
    core.request("vnoc/tourSettings", json!({ key: value }))
        .unwrap()
}

/// Every file under `.vnoc`, by path, with its bytes: a dry pin must leave them as they were.
fn vnoc_files(root: &Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    fn walk(dir: &Path, base: &Path, into: &mut std::collections::BTreeMap<String, Vec<u8>>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, base, into);
            } else {
                into.insert(
                    path.strip_prefix(base).unwrap().display().to_string(),
                    std::fs::read(&path).unwrap_or_default(),
                );
            }
        }
    }
    let mut found = std::collections::BTreeMap::new();
    walk(&root.join(".vnoc"), root, &mut found);
    found
}

#[test]
fn a_dry_tour_pin_answers_pinned_when_it_would_and_writes_nothing() {
    let root = tour_git_project("pin-dry");
    let (mut core, _) = ready_core(&root);
    let id = finished_tour(&root, "parse", &[PARSE]);
    // `finish` pinned it: take the pin record off, so it is a tour that can be pinned
    let file = tour_file(&root, &id);
    let record = std::fs::read_to_string(&file).unwrap();
    let without: String = record
        .lines()
        .filter(|l| !l.contains("\"type\":\"pin\""))
        .map(|l| format!("{l}\n"))
        .collect();
    assert_ne!(record, without, "the tour had a pin record");
    std::fs::write(&file, &without).unwrap();
    tell_tour_changed(&mut core, &root, &id);
    let before = vnoc_files(&root);
    let status = git_out(&root, &["status", "--porcelain"]);

    let dry = core
        .request("vnoc/tourPin", json!({ "id": id, "dry": true }))
        .unwrap();
    println!("tourPin dry: {dry}");
    let head = git_out(&root, &["rev-parse", "HEAD"]).trim().to_string();
    assert_eq!(dry["state"], "pinned", "it would be pinned: {dry}");
    assert_eq!(dry["commit"], json!(head));
    assert!(dry.get("committed").is_none(), "{dry}");
    // and nothing was written: the tour's file has no pin record, no file under `.vnoc` changed, git has nothing new
    assert_eq!(std::fs::read_to_string(&file).unwrap(), without);
    assert_eq!(vnoc_files(&root), before, "a dry pin writes no file");
    assert_eq!(git_out(&root, &["status", "--porcelain"]), status);
    assert_eq!(git_out(&root, &["log", "--oneline"]).lines().count(), 1);
    let row = &core.request("vnoc/tours", json!({})).unwrap()["tours"][0];
    assert_eq!(row["pinned"], false, "still not pinned: {row}");

    // a dry pin that also commits is not a thing
    let both = core
        .request(
            "vnoc/tourPin",
            json!({ "id": id, "dry": true, "commit": {} }),
        )
        .unwrap_err();
    assert_eq!(both["code"], -32602, "{both}");

    // the real one then pins it
    let pinned = core.request("vnoc/tourPin", json!({ "id": id })).unwrap();
    assert_eq!(pinned["state"], "pinned", "{pinned}");
    assert!(
        std::fs::read_to_string(&file)
            .unwrap()
            .contains("\"type\":\"pin\""),
        "the pin record is written by the real pin"
    );
    core.finish();
}

#[test]
fn a_dry_tour_pin_on_uncommitted_work_names_the_files_in_the_cores_words_and_stages_and_commits_nothing()
 {
    let root = tour_git_project("pin-dry-ask");
    let (mut core, _) = ready_core(&root);
    leave_uncommitted(&root);
    let id = finished_tour(&root, "parse", &[PARSE]);
    tell_tour_changed(&mut core, &root, &id);
    let before = vnoc_files(&root);
    let status = git_out(&root, &["status", "--porcelain"]);

    let dry = core
        .request("vnoc/tourPin", json!({ "id": id, "dry": true }))
        .unwrap();
    println!("tourPin dry: {dry}");
    // a dry pin writes nothing: no file of `.vnoc` changed (the real pin below does write: it records its check, with the second it was made in)
    assert_eq!(vnoc_files(&root), before);
    // the same answer as the real one (`tourPin` with no commit says `not_pinned`: `ask` is the answer of a `finish` that is to ask), with each reason in words
    let real = core.request("vnoc/tourPin", json!({ "id": id })).unwrap();
    assert_eq!(dry["state"], real["state"]);
    assert_eq!(dry["state"], "not_pinned");
    assert_eq!(dry["reasons"][0]["code"], "uncommitted");
    assert_eq!(
        dry["reasons"][0]["files"],
        json!([{ "status": " M", "path": "orders/service.py" }])
    );
    assert_eq!(
        dry["reasons"][0]["words"],
        "1 file has changes that are not committed"
    );
    assert_eq!(real["reasons"][0]["words"], dry["reasons"][0]["words"]);
    assert!(dry.get("commit").is_none(), "{dry}");
    // nothing was staged or committed, and no file of `.vnoc` changed
    assert_eq!(git_out(&root, &["diff", "--cached", "--name-only"]), "");
    assert_eq!(git_out(&root, &["status", "--porcelain"]), status);
    assert_eq!(git_out(&root, &["log", "--oneline"]).lines().count(), 1);
    core.finish();
}

#[test]
fn tour_pin_on_uncommitted_work_is_refused_with_the_files_and_with_commit_commits_exactly_those() {
    let root = tour_git_project("pin");
    let (mut core, _) = ready_core(&root);
    leave_uncommitted(&root);
    // the editor tells the core of the edits, as it does in life: a pin of a file the core was not told of reads it first (and that is an index change)
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [
            root.join("orders/service.py"),
            root.join("billing/tax.py"),
            root.join("scratch.py"),
        ] }),
    );
    core.wait_for("vnoc/indexChanged");
    let revision = core.request("vnoc/structure", Value::Null).unwrap()["revision"]
        .as_u64()
        .unwrap();
    core.settle();
    let told = core.saw("vnoc/indexChanged");
    let id = finished_tour(&root, "parse", &[PARSE]);
    tell_tour_changed(&mut core, &root, &id);
    let row = &core.request("vnoc/tours", json!({})).unwrap()["tours"][0];
    assert_eq!(row["pinned"], false, "{row}");

    let refused = core.request("vnoc/tourPin", json!({ "id": id })).unwrap();
    println!("tourPin refusal: {refused}");
    assert_eq!(refused["state"], "not_pinned");
    assert_eq!(refused["reasons"][0]["code"], "uncommitted");
    assert_eq!(
        refused["reasons"][0]["files"],
        json!([{ "status": " M", "path": "orders/service.py" }])
    );
    assert!(refused.get("commit").is_none());
    assert_eq!(
        git_out(&root, &["log", "--oneline"]).lines().count(),
        1,
        "nothing was committed"
    );

    // with `commit`: exactly the tour's file, and the pin is made at the new commit
    let pinned = core
        .request(
            "vnoc/tourPin",
            json!({ "id": id, "commit": { "message": "Code for the parse tour" } }),
        )
        .unwrap();
    assert_eq!(pinned["state"], "pinned", "{pinned}");
    assert_eq!(pinned["committed"]["files"], json!(["orders/service.py"]));
    assert_eq!(pinned["committed"]["message"], "Code for the parse tour");
    let head = git_out(&root, &["rev-parse", "HEAD"]).trim().to_string();
    assert_eq!(pinned["commit"], json!(head));
    let shown = git_out(&root, &["show", "--stat", "--format=%s", "HEAD"]);
    assert!(shown.contains("Code for the parse tour"), "{shown}");
    assert!(shown.contains("orders/service.py"), "{shown}");
    assert!(
        !shown.contains("tax.py") && !shown.contains("scratch.py"),
        "{shown}"
    );
    let status = git_out(&root, &["status", "--porcelain"]);
    assert!(
        status.contains("billing/tax.py") && status.contains("scratch.py"),
        "{status}"
    );
    tell_tour_changed(&mut core, &root, &id);
    let row = &core.request("vnoc/tours", json!({})).unwrap()["tours"][0];
    assert_eq!(row["pinned"], true, "{row}");

    // pinned and HEAD has the commit behind it: nothing to do
    let again = core.request("vnoc/tourPin", json!({ "id": id })).unwrap();
    assert_eq!(
        (again["already"].clone(), again["state"].clone()),
        (json!(true), json!("pinned"))
    );
    // a tour that is not there
    assert_eq!(
        core.request("vnoc/tourPin", json!({ "id": "no-such-tour" }))
            .unwrap_err()["code"],
        -32602
    );
    // a pin, or a commit for it, is not the index changing
    core.settle();
    assert_eq!(core.saw("vnoc/indexChanged"), told);
    let structure = core.request("vnoc/structure", Value::Null).unwrap();
    assert_eq!(structure["revision"].as_u64().unwrap(), revision);
    core.finish();
}

#[test]
fn tour_ids_writes_the_id_lines_and_the_tour_stays_fresh_because_the_edit_rebased_it() {
    let root = tour_git_project("ids");
    let (mut core, _) = ready_core(&root);
    let id = finished_tour(&root, "place", &[PLACE]);
    tell_tour_changed(&mut core, &root, &id);
    let before = std::fs::read_to_string(root.join("orders/service.py")).unwrap();
    assert!(!before.contains("def place(self, raw):\n        \"\"\"ID:"));

    let written = core.request("vnoc/tourIds", json!({ "id": id })).unwrap();
    assert_eq!(
        written["changed"],
        json!(["orders/service.py"]),
        "{written}"
    );
    assert_eq!(written["stops"][0]["state"], "written");
    assert_eq!(written["recorded"], true);
    assert_eq!(
        written["words"], "ID written for 1 stop in 1 file.",
        "{written}"
    );
    let after = std::fs::read_to_string(root.join("orders/service.py")).unwrap();
    assert!(
        after.contains("def place(self, raw):\n        \"\"\"ID: "),
        "{after}"
    );
    assert!(
        core.edit_requests.is_empty(),
        "the edit is on disk, as the command's"
    );

    // the files the extension's watcher would report
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [
            root.join("orders/service.py"),
            tour_file(&root, &id),
            root.join(".vnoc/nodes"),
        ] }),
    );
    core.wait_for("vnoc/toursChanged");
    core.wait_for("vnoc/indexChanged");
    let shown = core.tour(&id);
    assert_eq!(
        shown["check"]["fresh"], true,
        "the edit rebased the tour: {shown}"
    );
    assert!(
        shown["stops"][0]["node"].as_str().is_some(),
        "the stop has its ID now: {shown}"
    );
    // asked again, there is nothing to write
    let again = core.request("vnoc/tourIds", json!({ "id": id })).unwrap();
    assert_eq!(again["changed"], json!([]), "{again}");
    assert_eq!(again["recorded"], false);
    assert_eq!(again["words"], "Every stop already has an ID.", "{again}");
    core.finish();
}

#[test]
fn tour_ids_on_stops_whose_ids_are_recorded_and_whose_lines_are_gone_says_so_not_that_every_stop_has_one()
 {
    let root = tour_git_project("ids-lost");
    let (mut core, _) = ready_core(&root);
    let id = finished_tour(&root, "lost lines", &[PLACE]);
    tell_tour_changed(&mut core, &root, &id);
    core.request("vnoc/tourIds", json!({ "id": id })).unwrap();
    let service = root.join("orders/service.py");
    let watcher = |core: &mut Core| {
        core.notify(
            "vnoc/filesChanged",
            json!({ "paths": [service.clone(), tour_file(&root, &id), root.join(".vnoc/nodes")] }),
        );
        core.wait_for("vnoc/indexChanged");
    };
    watcher(&mut core);
    // the `ID:` line goes (an edit by hand, a merge): `node.toml` still says the ID is in the code
    let text = std::fs::read_to_string(&service).unwrap();
    let cut: Vec<&str> = text.lines().filter(|l| !l.contains("\"\"\"ID: ")).collect();
    assert!(cut.len() < text.lines().count(), "the ID line was written");
    std::fs::write(&service, cut.join("\n") + "\n").unwrap();
    watcher(&mut core);
    let again = core.request("vnoc/tourIds", json!({ "id": id })).unwrap();
    assert_eq!(again["changed"], json!([]), "{again}");
    assert_eq!(
        again["words"], "1 stop's ID is lost from the code: see Needs Attention.",
        "{again}"
    );
    core.finish();
}

#[test]
fn a_stop_that_was_given_an_id_is_found_under_its_new_name_after_a_rename() {
    let root = tour_git_project("ids-rename");
    let (mut core, _) = ready_core(&root);
    let id = finished_tour(&root, "with an id", &[PLACE]);
    tell_tour_changed(&mut core, &root, &id);
    core.request("vnoc/tourIds", json!({ "id": id })).unwrap();
    let service = root.join("orders/service.py");
    let watcher = |core: &mut Core| {
        core.notify(
            "vnoc/filesChanged",
            json!({ "paths": [service.clone(), tour_file(&root, &id), root.join(".vnoc/nodes")] }),
        );
        core.wait_for("vnoc/indexChanged");
    };
    watcher(&mut core);
    // `place` is renamed in the source
    let text = std::fs::read_to_string(&service).unwrap();
    std::fs::write(&service, text.replace("def place(", "def place_order(")).unwrap();
    watcher(&mut core);
    let found = core.tour(&id);
    assert_ne!(found["stops"][0]["check"], "gone", "{found}");
    assert_eq!(
        found["stops"][0]["now"]["qualname"], "OrderService.place_order",
        "found by its ID, under its new name: {found}"
    );
    core.finish();
}

#[test]
fn tour_edit_and_tour_share_there_and_back_and_tour_delete_then_restore_gives_the_same_file() {
    let root = tour_git_project("edit");
    let (mut core, revision) = ready_core(&root);
    let id = finished_tour(&root, "parse", &[PARSE]);
    tell_tour_changed(&mut core, &root, &id);

    let edited = core
        .request(
            "vnoc/tourEdit",
            json!({ "id": id, "title": "  How an order is parsed  ", "question": "why twice?" }),
        )
        .unwrap();
    assert_eq!(edited["title"], "How an order is parsed");
    assert_eq!(
        edited["words"], "Renamed to “How an order is parsed”, and its question was changed.",
        "{edited}"
    );
    let only_title = core
        .request(
            "vnoc/tourEdit",
            json!({ "id": id, "title": "How an order is parsed" }),
        )
        .unwrap();
    assert_eq!(
        only_title["words"], "Renamed to “How an order is parsed”.",
        "{only_title}"
    );
    tell_tour_changed(&mut core, &root, &id);
    let row = &core.request("vnoc/tours", json!({})).unwrap()["tours"][0];
    assert_eq!(
        (row["title"].clone(), row["question"].clone()),
        (json!("How an order is parsed"), json!("why twice?"))
    );
    // the command's own words for a title it refuses
    let bad = core
        .request("vnoc/tourEdit", json!({ "id": id, "title": "two\nlines" }))
        .unwrap_err();
    assert_eq!(bad["code"], -32602);
    // and a title that is only where the tour is
    let place = core
        .request(
            "vnoc/tourEdit",
            json!({ "id": id, "title": "orders/service.py::OrderService.parse_order" }),
        )
        .unwrap_err();
    assert_eq!(place["code"], -32602);
    assert!(
        place["message"].as_str().unwrap().contains(
            "--title: say what the tour explains, not where it is (\"How checkout survives a payment timeout\")"
        ),
        "{place}"
    );
    let by_command = vnoc_tour(&root, &["tour", "edit", &id, "--title", "two\nlines"], "");
    let said = String::from_utf8_lossy(&by_command.stderr).to_string();
    assert!(
        said.contains(bad["message"].as_str().unwrap().lines().next().unwrap()),
        "{said} / {bad}"
    );

    // share, and back
    let private = tour_file(&root, &id);
    let project_file = root.join(format!(".vnoc/tours/{id}.jsonl"));
    assert!(private.is_file() && !project_file.exists());
    let shared = core
        .request("vnoc/tourShare", json!({ "id": id, "share": true }))
        .unwrap();
    assert_eq!(shared["folder"], "project");
    assert_eq!(shared["path"], format!(".vnoc/tours/{id}.jsonl"));
    // pinned (the files were committed when it was finished): the short sentence
    assert_eq!(shared["pinned"], true, "{shared}");
    assert_eq!(
        shared["words"], "Moved to `.vnoc/tours/`. Commit it to share it.",
        "{shared}"
    );
    assert!(!private.exists() && project_file.is_file());
    let refused = core
        .request("vnoc/tourShare", json!({ "id": id, "share": true }))
        .unwrap_err();
    assert_eq!(refused["code"], -32602, "already the project's: {refused}");
    let back = core
        .request("vnoc/tourShare", json!({ "id": id, "share": false }))
        .unwrap();
    assert_eq!(back["folder"], "private");
    assert_eq!(
        back["words"], "Moved to `.vnoc/local/tours/`. It is private again.",
        "{back}"
    );
    assert!(private.is_file() && !project_file.exists());

    // delete, then restore: the same file, and its state with it
    core.request("vnoc/tourGo", json!({ "id": id, "move": "s1" }))
        .unwrap();
    let file_before = std::fs::read(&private).unwrap();
    let state_before = std::fs::read(state_file(&root, &id)).unwrap();
    let gone = core
        .request("vnoc/tourDelete", json!({ "id": id }))
        .unwrap();
    let token = gone["token"].as_str().unwrap().to_string();
    assert_eq!(gone["words"], "Deleted “How an order is parsed”.", "{gone}");
    assert!(!private.exists() && !state_file(&root, &id).exists());
    let restored = core
        .request("vnoc/tourRestore", json!({ "token": token }))
        .unwrap();
    assert_eq!(restored, json!({ "tour": id, "folder": "private" }));
    assert_eq!(std::fs::read(&private).unwrap(), file_before);
    assert_eq!(std::fs::read(state_file(&root, &id)).unwrap(), state_before);
    assert_eq!(
        core.request("vnoc/tourRestore", json!({ "token": token }))
            .unwrap_err()["code"],
        -32602,
        "the entry is not in the trash any more"
    );
    // a tour being written is not deleted: the command's rule
    let writing = start_tour(&root);
    assert_eq!(
        core.request("vnoc/tourDelete", json!({ "id": writing }))
            .unwrap_err()["code"],
        -32602
    );
    core.settle();
    assert_eq!(core.saw("vnoc/indexChanged"), 0);
    let structure = core.request("vnoc/structure", Value::Null).unwrap();
    assert_eq!(structure["revision"].as_u64().unwrap(), revision);
    core.finish();
}

#[test]
fn tour_delete_finished_takes_the_private_finished_tours_only_and_each_comes_back_with_its_token() {
    let root = tour_git_project("delete-finished");
    let (mut core, _) = ready_core(&root);
    let a = finished_tour(&root, "a", &[PARSE]);
    std::thread::sleep(std::time::Duration::from_millis(1100)); // ids are made from the clock
    let b = finished_tour(&root, "b", &[PLACE]);
    std::thread::sleep(std::time::Duration::from_millis(1100));
    // work that is not committed: this tour cannot be pinned, and sharing it says what teammates will see
    let service = root.join("orders/service.py");
    let text = std::fs::read_to_string(&service).unwrap();
    std::fs::write(&service, format!("{text}\n# not committed\n")).unwrap();
    let shared = finished_tour(&root, "shared", &[PARSE]);
    let moved = core
        .request("vnoc/tourShare", json!({ "id": shared, "share": true }))
        .unwrap();
    assert_eq!(moved["pinned"], false, "{moved}");
    assert_eq!(
        moved["words"],
        "Moved to `.vnoc/tours/`. Commit it to share it. It is not pinned: teammates will see changed stops without the old code.",
        "{moved}"
    );
    let writing = start_tour(&root);
    tell_tour_changed(&mut core, &root, &a);

    let done = core
        .request("vnoc/tourDeleteFinished", Value::Null)
        .unwrap();
    assert_eq!(done["words"], "Deleted 2 finished tours.", "{done}");
    let mut ids: Vec<String> = done["deleted"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["id"].as_str().unwrap().to_string())
        .collect();
    ids.sort();
    let mut want = vec![a.clone(), b.clone()];
    want.sort();
    assert_eq!(ids, want, "{done}");
    assert!(!tour_file(&root, &a).exists() && !tour_file(&root, &b).exists());
    assert!(
        root.join(format!(".vnoc/tours/{shared}.jsonl")).is_file(),
        "a shared tour stays"
    );
    assert!(
        tour_file(&root, &writing).is_file(),
        "a tour being written stays"
    );

    // one Undo for all: each token puts its tour back
    for d in done["deleted"].as_array().unwrap() {
        core.request("vnoc/tourRestore", json!({ "token": d["token"] }))
            .unwrap();
    }
    assert!(tour_file(&root, &a).is_file() && tour_file(&root, &b).is_file());

    // nothing left of that kind: said in words, nothing deleted
    core.request("vnoc/tourDeleteFinished", Value::Null)
        .unwrap();
    let none = core
        .request("vnoc/tourDeleteFinished", Value::Null)
        .unwrap();
    assert_eq!(none["deleted"], json!([]), "{none}");
    assert_eq!(
        none["words"], "There are no finished tours of yours to delete.",
        "{none}"
    );
    core.finish();
}

#[test]
fn tour_settings_reads_with_no_param_and_changes_only_the_key_it_is_given() {
    let root = tour_git_project("settings");
    let (mut core, _) = ready_core(&root);
    let toml = root.join(".vnoc/vnoc.toml");
    let before = std::fs::read_to_string(&toml).unwrap();
    for params in [Value::Null, json!({})] {
        let read = core.request("vnoc/tourSettings", params).unwrap();
        assert_eq!(read["ids"]["from"], "default", "{read}");
        assert_eq!(read["commit"]["from"], "default");
        assert!(read.get("changed").is_none());
    }
    assert_eq!(
        std::fs::read_to_string(&toml).unwrap(),
        before,
        "a read writes nothing"
    );

    let set = set_tour_setting(&mut core, "commit", "always");
    assert_eq!(
        set["commit"],
        json!({ "value": "always", "from": "file" }),
        "{set}"
    );
    assert_eq!(set["ids"]["from"], "default");
    assert_eq!(set["changed"], json!(["commit"]));
    let after = std::fs::read_to_string(&toml).unwrap();
    assert!(
        after.starts_with(&before),
        "nothing that was there moved: {after}"
    );
    assert!(
        after.contains("commit = \"always\"") && !after.contains("ids ="),
        "{after}"
    );

    let both = set_tour_setting(&mut core, "ids", "never");
    assert_eq!(both["commit"]["value"], "always");
    assert_eq!(both["ids"], json!({ "value": "never", "from": "file" }));
    // the command reads what the request wrote
    let by_command: Value =
        serde_json::from_str(&vnoc_ok(&root, &["tour", "settings", "--json"], "")).unwrap();
    assert_eq!(by_command["ids"], both["ids"]);
    assert_eq!(by_command["commit"], both["commit"]);

    let now = std::fs::read_to_string(&toml).unwrap();
    let bad = core
        .request("vnoc/tourSettings", json!({ "commit": "sometimes" }))
        .unwrap_err();
    assert_eq!(bad["code"], -32602);
    assert_eq!(std::fs::read_to_string(&toml).unwrap(), now, "{bad}");
    core.finish();
}

#[test]
fn offers_are_the_ids_and_the_files_only_under_ask_and_only_for_a_finished_tour() {
    let root = tour_git_project("offers");
    let (mut core, _) = ready_core(&root);
    leave_uncommitted(&root);
    // `place` has no ID; `parse_order` has one
    let id = finished_tour(&root, "both", &[PARSE, PLACE]);
    let writing = start_tour(&root);
    add_retry(&root, &writing);
    for t in [&id, &writing] {
        tell_tour_changed(&mut core, &root, t);
    }
    let offers = |core: &mut Core, tour: &str| -> (Value, Value) {
        let row = core.request("vnoc/tours", json!({})).unwrap()["tours"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["id"] == tour)
            .unwrap()["offers"]
            .clone();
        (row, core.tour(tour)["offers"].clone())
    };

    set_tour_setting(&mut core, "ids", "ask");
    set_tour_setting(&mut core, "commit", "ask");
    let (row, view) = offers(&mut core, &id);
    println!("offers: {row}");
    assert_eq!(row, json!({ "ids": 1, "commit": ["orders/service.py"] }));
    assert_eq!(row, view, "the row and the view say the same");
    // a tour that is still being written offers nothing
    assert_eq!(offers(&mut core, &writing), (Value::Null, Value::Null));

    // "always" was done at `finish`, and "never" is not offered
    set_tour_setting(&mut core, "ids", "always");
    assert_eq!(
        offers(&mut core, &id).0,
        json!({ "ids": 0, "commit": ["orders/service.py"] })
    );
    set_tour_setting(&mut core, "commit", "always");
    assert_eq!(offers(&mut core, &id), (Value::Null, Value::Null));
    set_tour_setting(&mut core, "ids", "never");
    set_tour_setting(&mut core, "commit", "never");
    assert_eq!(offers(&mut core, &id), (Value::Null, Value::Null));

    // ask again; the files are committed (pinned): only the IDs are left to offer
    set_tour_setting(&mut core, "ids", "ask");
    set_tour_setting(&mut core, "commit", "ask");
    core.request("vnoc/tourPin", json!({ "id": id, "commit": {} }))
        .unwrap();
    tell_tour_changed(&mut core, &root, &id);
    assert_eq!(offers(&mut core, &id).0, json!({ "ids": 1, "commit": [] }));
    // written, the IDs are not offered any more
    core.request("vnoc/tourIds", json!({ "id": id })).unwrap();
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [root.join("orders/service.py"), tour_file(&root, &id)] }),
    );
    core.wait_for("vnoc/toursChanged");
    assert_eq!(offers(&mut core, &id), (Value::Null, Value::Null));
    core.finish();
}

#[test]
fn tour_delete_words_name_the_title_the_root_only_without_a_title_and_the_id_when_unreadable() {
    let root = tour_git_project("delete-words");
    let (mut core, _) = ready_core(&root);
    let a = finished_tour(&root, "How the shop checks out", &[PARSE]);
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let b = finished_tour(&root, "Second", &[PLACE]);
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let unreadable = "zz-broken-0001";
    std::fs::write(
        root.join(format!(".vnoc/local/tours/{unreadable}.jsonl")),
        "not a tour\n",
    )
    .unwrap();
    for id in [&a, &b] {
        tell_tour_changed(&mut core, &root, id);
    }
    let gone = core.request("vnoc/tourDelete", json!({ "id": a })).unwrap();
    assert_eq!(
        gone["words"], "Deleted “How the shop checks out”.",
        "{gone}"
    );
    let broken = core
        .request("vnoc/tourDelete", json!({ "id": unreadable }))
        .unwrap();
    assert_eq!(
        broken["words"],
        format!("Deleted the tour {unreadable}."),
        "{broken}"
    );
    // one finished tour left (`b`): named; the sentence for several is a count
    let one = core
        .request("vnoc/tourDeleteFinished", Value::Null)
        .unwrap();
    assert_eq!(one["words"], "Deleted “Second”.", "{one}");
    core.finish();
}

#[test]
fn tour_export_is_what_the_command_prints_and_import_replace_gives_the_same_tour_back() {
    let root = tour_git_project("export-import");
    let (mut core, _) = ready_core(&root);
    let id = finished_tour(&root, "parse and place", &[PARSE, PLACE]);
    tell_tour_changed(&mut core, &root, &id);
    core.request("vnoc/tourGo", json!({ "id": id, "move": "s2" }))
        .unwrap();

    let exported = core
        .request("vnoc/tourExport", json!({ "id": id }))
        .unwrap();
    let text = exported["text"].as_str().unwrap().to_string();
    assert_eq!(text, vnoc_ok(&root, &["tour", "export", &id], ""));
    println!("{}", text.lines().take(15).collect::<Vec<_>>().join("\n"));
    assert!(text.starts_with("{\n  \"schema\": 1,\n  \"title\": \"parse and place\""));

    // nothing edited: the same tour, with its ids, and the reader's place where it was
    let before = core.tour(&id);
    let same = core
        .request("vnoc/tourImport", json!({ "text": text, "replace": id }))
        .unwrap();
    assert_eq!(same["id"], json!(id), "{same}");
    assert!(
        same["words"]
            .as_str()
            .unwrap()
            .starts_with("Replaced “parse and place”: 2 stops (2 kept, 0 new, 0 gone)."),
        "{same}"
    );
    assert_eq!(vnoc_ok(&root, &["tour", "export", &id], ""), text);
    tell_tour_changed(&mut core, &root, &id);
    let after = core.tour(&id);
    assert_eq!(after["stops"], before["stops"]);
    assert_eq!(after["place"], before["place"], "the place was kept");

    // one text edited
    let edited = text.replace("It does one small thing", "It does one SMALL thing");
    assert_ne!(edited, text);
    core.request("vnoc/tourImport", json!({ "text": edited, "replace": id }))
        .unwrap();
    assert!(vnoc_ok(&root, &["tour", "export", &id], "").contains("one SMALL thing"));

    // the same document as a new tour: another id, the command reads it
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let new = core
        .request("vnoc/tourImport", json!({ "text": text }))
        .unwrap();
    assert_ne!(new["id"], json!(id));
    assert!(
        new["words"]
            .as_str()
            .unwrap()
            .starts_with("Imported “parse and place”: 2 stops."),
        "{new}"
    );
    let new_id = new["id"].as_str().unwrap();
    assert!(tour_file(&root, new_id).is_file());

    // a tour that is not there, and one being written
    assert_eq!(
        core.request(
            "vnoc/tourImport",
            json!({ "text": text, "replace": "no-such-tour" })
        )
        .unwrap_err()["code"],
        -32602
    );
    let writing = start_tour(&root);
    let refused = core
        .request(
            "vnoc/tourImport",
            json!({ "text": text, "replace": writing }),
        )
        .unwrap_err();
    assert_eq!(refused["code"], -32602);
    assert!(
        refused["message"]
            .as_str()
            .unwrap()
            .contains("is being written"),
        "{refused}"
    );
    core.finish();
}

#[test]
fn a_document_that_is_refused_answers_every_refusal_with_its_place_and_line_and_writes_nothing() {
    let root = tour_git_project("import-refused");
    let (mut core, _) = ready_core(&root);
    let id = finished_tour(&root, "parse", &[PARSE]);
    tell_tour_changed(&mut core, &root, &id);
    let text = core
        .request("vnoc/tourExport", json!({ "id": id }))
        .unwrap()["text"]
        .as_str()
        .unwrap()
        .to_string();
    let file_before = std::fs::read(tour_file(&root, &id)).unwrap();

    // a text too long and a title that is empty, in one document: both are said, each at its line
    let long = "x".repeat(900);
    let bad = text
        .replace("It does one small thing", &long)
        .replace("\"title\": \"parse\"", "\"title\": \"\"");
    let answer = core
        .request("vnoc/tourImport", json!({ "text": bad, "replace": id }))
        .unwrap();
    println!("{}", answer.to_string().replace(&long, "xxx…"));
    let refused = answer["refused"].as_array().expect("refusals as data");
    let places: Vec<&str> = refused
        .iter()
        .map(|r| r["place"].as_str().unwrap())
        .collect();
    assert!(
        places.contains(&"title") && places.contains(&"stops[0].text"),
        "{places:?}"
    );
    for (place, key) in [("title", "\"title\""), ("stops[0].text", "\"text\"")] {
        let r = refused.iter().find(|r| r["place"] == place).unwrap();
        let line = r["line"].as_u64().expect("the line is known") as usize;
        assert!(
            bad.lines().nth(line - 1).unwrap().contains(key),
            "{place} at line {line}"
        );
    }
    // and a node that is not there
    let nowhere = text.replace(
        "orders/service.py::OrderService.parse_order",
        "orders/service.py::nowhere",
    );
    let answer = core
        .request("vnoc/tourImport", json!({ "text": nowhere }))
        .unwrap();
    println!("{answer}");
    let node = &answer["refused"][0];
    assert_eq!(node["place"], "stops[0].node", "{answer}");
    assert_eq!(
        node["words"],
        "stops[0].node: no node at orders/service.py::nowhere"
    );
    assert!(
        nowhere
            .lines()
            .nth(node["line"].as_u64().unwrap() as usize - 1)
            .unwrap()
            .contains("\"node\"")
    );
    assert_eq!(std::fs::read(tour_file(&root, &id)).unwrap(), file_before);

    // text that is not JSON: the parser's line
    let broken = core
        .request(
            "vnoc/tourImport",
            json!({ "text": "{\n  \"schema\": 1,\n  oops\n}" }),
        )
        .unwrap();
    assert_eq!(broken["refused"][0]["place"], "document", "{broken}");
    assert_eq!(broken["refused"][0]["line"], 3, "{broken}");
    // the words are the command's: the same sentence for the same document
    let by_command = vnoc_tour(&root, &["tour", "import", "-"], &bad);
    let said = String::from_utf8_lossy(&by_command.stderr).to_string();
    for r in refused {
        assert!(said.contains(r["words"].as_str().unwrap()), "{said}");
    }
    core.finish();
}

#[test]
fn check_all_checks_every_tour_anew_and_a_row_says_what_the_check_found() {
    let root = tour_git_project("check-all");
    let (mut core, _) = ready_core(&root);
    let a = finished_tour(&root, "parse", &[PARSE]);
    let b = finished_tour(&root, "place", &[PLACE]);
    for id in [&a, &b] {
        tell_tour_changed(&mut core, &root, id);
    }
    let checks = |listed: &Value| -> Vec<(String, Value)> {
        listed["tours"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| (r["id"].as_str().unwrap().to_string(), r["check"].clone()))
            .collect()
    };
    let plain = core.request("vnoc/tours", json!({})).unwrap();
    assert!(
        checks(&plain)
            .iter()
            .all(|(_, c)| c.is_null() || c == "fresh"),
        "{plain}"
    );
    // the code of `parse_order` changes under the tour: the core is told, as the editor would
    let service = root.join("orders/service.py");
    let text = std::fs::read_to_string(&service).unwrap();
    std::fs::write(
        &service,
        text.replace("def parse_order", "def parse_order_now"),
    )
    .unwrap();
    core.notify("vnoc/filesChanged", json!({ "paths": [service] }));
    core.wait_for("vnoc/indexChanged");
    let all = core
        .request("vnoc/tours", json!({ "check_all": true }))
        .unwrap();
    let found = checks(&all);
    assert_eq!(found.len(), 2, "{all}");
    let of = |id: &str| found.iter().find(|(i, _)| i == id).unwrap().1.clone();
    assert_eq!(of(&a), "changed", "{all}");
    assert_eq!(of(&b), "fresh", "{all}");
    core.finish();
}

#[test]
fn tour_ask_is_the_sentence_with_the_nodes_address_or_waits_for_one_and_a_row_asks_again() {
    let root = tour_git_project("ask");
    let (mut core, _) = ready_core(&root);
    let with = core
        .request("vnoc/tourAsk", json!({ "key": PARSE }))
        .unwrap();
    assert_eq!(with["text"], format!("Walk me through {PARSE}"), "{with}");
    assert_eq!(with["words"], "Copied. Paste it to your agent.", "{with}");
    // a node has the size of each depth 0 to 6, in the words of `vnoc tour route`: one stop at 0, never fewer as the depth grows
    let sizes = with["sizes"].as_array().expect("a node has sizes");
    assert_eq!(sizes.len(), 7, "{with}");
    for (depth, size) in sizes.iter().enumerate() {
        assert_eq!(size["depth"], depth, "{with}");
        let stops = size["stops"].as_u64().unwrap();
        assert!(stops >= 1 && (depth == 0 || stops >= sizes[depth - 1]["stops"].as_u64().unwrap()));
        let minutes = size["minutes"].as_u64().unwrap();
        let unit = if stops == 1 { "stop" } else { "stops" };
        assert_eq!(
            size["words"],
            format!("{stops} {unit} · about {minutes} min"),
            "{with}"
        );
    }
    assert_eq!(sizes[0]["words"], "1 stop · about 1 min", "{with}");
    for params in [Value::Null, json!({})] {
        let without = core.request("vnoc/tourAsk", params).unwrap();
        assert_eq!(
            without,
            json!({ "text": "Walk me through ", "words": "Add what you want explained." })
        );
    }
    // the tree's own key says the same as the reference
    let structure = core.request("vnoc/structure", Value::Null).unwrap();
    let file = structure["root"]["children"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["name"] == "orders")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let folder = core
        .request("vnoc/tourAsk", json!({ "key": file }))
        .unwrap();
    assert_eq!(folder["text"], "Walk me through orders", "{folder}");
    // a folder's depths are what it holds: the folder alone at 0, more below
    let held = folder["sizes"].as_array().expect("a folder has sizes");
    assert_eq!(held[0]["stops"], 1, "{folder}");
    assert!(held[1]["stops"].as_u64().unwrap() > 1, "{folder}");
    // the form's parts: the node, a question, how far, how much
    let parts = core
        .request(
            "vnoc/tourAsk",
            json!({
                "key": PARSE,
                "question": "why does it retry twice?",
                "depth": 2,
                "detail": "quick",
            }),
        )
        .unwrap();
    assert_eq!(
        parts["text"],
        format!(
            "Walk me through {PARSE}: why does it retry twice? Cover it and what it calls, 2 levels deep. Make it a quick tour."
        ),
        "{parts}"
    );
    assert_eq!(parts["words"], "Copied. Paste it to your agent.", "{parts}");
    assert_eq!(parts["sizes"].as_array().unwrap().len(), 7, "{parts}");
    // depth 0 is only that; a folder is worded by what it holds
    let only = core
        .request("vnoc/tourAsk", json!({ "key": PARSE, "depth": 0 }))
        .unwrap();
    assert_eq!(
        only["text"],
        format!("Walk me through {PARSE}. Cover only that."),
        "{only}"
    );
    let held = core
        .request("vnoc/tourAsk", json!({ "key": file, "depth": 1 }))
        .unwrap();
    assert_eq!(
        held["text"], "Walk me through orders. Cover it one level deep.",
        "{held}"
    );
    // a question alone, and nothing at all (the depth and the detail have nothing to be about)
    let only_question = core
        .request(
            "vnoc/tourAsk",
            json!({ "question": "how does checkout end?" }),
        )
        .unwrap();
    assert_eq!(
        only_question,
        json!({ "text": "Walk me through how does checkout end?", "words": "Copied. Paste it to your agent." })
    );
    let nothing = core
        .request("vnoc/tourAsk", json!({ "depth": 1, "detail": "quick" }))
        .unwrap();
    assert_eq!(
        nothing,
        json!({ "text": "Walk me through ", "words": "Add what you want explained." })
    );
    // a depth past 6 is a bad request
    assert_eq!(
        core.request("vnoc/tourAsk", json!({ "key": PARSE, "depth": 7 }))
            .unwrap_err()["code"],
        -32602
    );
    assert_eq!(
        core.request("vnoc/tourAsk", json!({ "key": "no/such.py" }))
            .unwrap_err()["code"],
        -32602
    );
    // a row's Ask for a New Tour: the root, the question, the depth
    let out = vnoc_ok(
        &root,
        &[
            "tour",
            "start",
            "--title",
            "parse",
            "--question",
            "why twice?",
            "--detail",
            "quick",
            "--json",
        ],
        "",
    );
    let id = serde_json::from_str::<Value>(&out).unwrap()["tour"]
        .as_str()
        .unwrap()
        .to_string();
    vnoc_ok(
        &root,
        &["tour", "add", &id, PARSE, "--body-file", "-"],
        ONE_STEP,
    );
    vnoc_ok(&root, &["tour", "finish", &id, "--no-ids"], "");
    tell_tour_changed(&mut core, &root, &id);
    let again = core.request("vnoc/tourAsk", json!({ "tour": id })).unwrap();
    assert_eq!(
        again["text"],
        format!("Walk me through {PARSE}: why twice? Make it a quick tour."),
        "{again}"
    );
    // what the tour gave, for the form to show
    assert_eq!(
        again["filled"],
        json!({ "key": PARSE, "question": "why twice?", "detail": "quick" }),
        "{again}"
    );
    // the other keys override the tour's: a question of its own, a depth, a detail
    let changed = core
        .request(
            "vnoc/tourAsk",
            json!({ "tour": id, "key": PARSE, "question": "why retry", "depth": 1, "detail": "detailed" }),
        )
        .unwrap();
    assert_eq!(
        changed["text"],
        format!(
            "Walk me through {PARSE}: why retry. Cover it and what it calls, one level deep. Make it a detailed tour."
        ),
        "{changed}"
    );
    // a depth with only the tour: its root is the node, so the depth is worded by its kind and has its sizes (without a depth the tour's root has none)
    let by_tour = core
        .request("vnoc/tourAsk", json!({ "tour": id, "depth": 1 }))
        .unwrap();
    assert_eq!(
        by_tour["text"],
        format!(
            "Walk me through {PARSE}: why twice? Cover it and what it calls, one level deep. Make it a quick tour."
        ),
        "{by_tour}"
    );
    assert_eq!(
        by_tour["sizes"].as_array().map(Vec::len),
        Some(7),
        "{by_tour}"
    );
    assert!(again.get("sizes").is_none(), "{again}");
    // `agent` says nothing, even where the tour said quick; an empty question takes the tour's away
    let plain = core
        .request(
            "vnoc/tourAsk",
            json!({ "tour": id, "question": "", "detail": "agent" }),
        )
        .unwrap();
    assert_eq!(plain["text"], format!("Walk me through {PARSE}"), "{plain}");
    core.finish();
}

#[test]
fn tours_first_on_a_node_lists_every_tour_with_the_ones_on_it_first() {
    let root = tour_git_project("first-on");
    let (mut core, _) = ready_core(&root);
    let first = finished_tour(&root, "elsewhere", &["billing/charge.py::refund"]);
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let second = finished_tour(&root, "parse", &[PARSE]);
    for id in [&first, &second] {
        tell_tour_changed(&mut core, &root, id);
    }
    let plain: Vec<String> = core.request("vnoc/tours", json!({})).unwrap()["tours"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(plain, [second.clone(), first.clone()], "newest first");
    // the newest is the one on the node: the order shows nothing; the other way round it does
    let rows = core
        .request(
            "vnoc/tours",
            json!({ "first_on": "billing/charge.py::refund" }),
        )
        .unwrap();
    let ids: Vec<&str> = rows["tours"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, [first.as_str(), second.as_str()], "{rows}");
    assert!(rows["tours"][0]["on"]["words"].is_string());
    assert!(rows["tours"][1]["on"].is_null());
    core.finish();
}

// ---------------------------------------------------------------------------------------------------------------------------------- T0g: a check never mixes an old index with a new file

const SHAPES: &str =
    "def keep():\n    return 1\n\n\ndef gone():\n    return 2\n\n\ndef after():\n    return 3\n";
const SHAPES_WITHOUT_GONE: &str = "def keep():\n    return 1\n\n\ndef after():\n    return 3\n";

/// What the core answers to `vnoc/tour` when it is not told to ask again: the stops' words, `None` for "ask again". Any other refusal is a failure.
fn asked_tour(core: &mut Core, id: &str) -> Option<Vec<(String, String)>> {
    match core.request("vnoc/tour", json!({ "id": id })) {
        Ok(shown) => Some(
            shown["stops"]
                .as_array()
                .unwrap()
                .iter()
                .map(|s| {
                    (
                        s["id"].as_str().unwrap().to_string(),
                        s["check"].as_str().unwrap_or("fresh").to_string(),
                    )
                })
                .collect(),
        ),
        Err(e) if e["data"]["askAgain"] == true => None,
        Err(e) => panic!("vnoc/tour refused: {e}"),
    }
}

/// Every stop the state file records as not fresh (a check's word), by stop id.
fn recorded_words(root: &Path, id: &str) -> Vec<(String, String)> {
    let Ok(text) = std::fs::read_to_string(state_file(root, id)) else {
        return Vec::new();
    };
    let state: Value = serde_json::from_str(&text).unwrap();
    state["check"]["stops"]
        .as_object()
        .map(|o| {
            o.iter()
                .map(|(k, v)| (k.clone(), v.as_str().unwrap_or("?").to_string()))
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn a_check_made_on_an_old_index_is_never_answered_or_recorded_and_the_file_is_read_first() {
    let root = tour_git_project("behind");
    std::fs::write(root.join("shapes.py"), SHAPES).unwrap();
    git_in(&root, &["add", "-A"]);
    git_in(&root, &["commit", "-qm", "shapes"]);
    let id = finished_tour(
        &root,
        "shapes",
        &["shapes.py::keep", "shapes.py::gone", "shapes.py::after"],
    );
    let (mut core, _) = ready_core(&root);

    // `gone` is deleted and the core is told nothing
    std::thread::sleep(std::time::Duration::from_millis(1100));
    std::fs::write(root.join("shapes.py"), SHAPES_WITHOUT_GONE).unwrap();
    let mut answers = Vec::new();
    answers.push(asked_tour(&mut core, &id));
    // then it is told, and the index has read the file
    core.notify(
        "vnoc/filesChanged",
        json!({ "paths": [root.join("shapes.py")] }),
    );
    core.wait_for("vnoc/toursChanged");
    answers.push(asked_tour(&mut core, &id));
    answers.push(asked_tour(&mut core, &id));

    let words = |stops: &[(String, String)], at: usize| stops[at].1.clone();
    for (n, answer) in answers.iter().enumerate() {
        if let Some(stops) = answer {
            assert_eq!(words(stops, 1), "gone", "answer {n}: s2 {stops:?}");
            assert!(
                words(stops, 2) != "changed" && words(stops, 2) != "gone",
                "answer {n}: s3 {stops:?}"
            );
        }
        // whatever the state file holds after an answer is true of the new file
        let recorded = recorded_words(&root, &id);
        assert!(
            recorded.iter().all(|(_, w)| w != "changed"),
            "after answer {n}: the state file says {recorded:?}"
        );
    }
    assert!(
        answers.iter().any(Option::is_some),
        "every answer was `ask again`"
    );
    core.finish();
}

// ---------------------------------------------------------------------------------------------------------------------------------- T0g: Write IDs reads the tour's files first

#[test]
fn tour_ids_for_a_file_the_core_was_told_nothing_of_writes_both_ids() {
    let root = tour_git_project("ids-new-file");
    let (mut core, _) = ready_core(&root);
    // a new file, and a tour on its functions made by the command (its own index sees the file); the core is told nothing
    std::fs::write(
        root.join("late.py"),
        "def one():\n    return 1\n\n\ndef two():\n    return 2\n",
    )
    .unwrap();
    git_in(&root, &["add", "-A"]);
    git_in(&root, &["commit", "-qm", "late"]);
    let id = finished_tour(&root, "late", &["late.py::one", "late.py::two"]);

    let written = core.request("vnoc/tourIds", json!({ "id": id })).unwrap();
    assert_eq!(written["stops"][0]["state"], "written", "{written}");
    assert_eq!(written["stops"][1]["state"], "written", "{written}");
    let after = std::fs::read_to_string(root.join("late.py")).unwrap();
    assert!(after.contains("def one():\n    \"\"\"ID: "), "{after}");
    assert!(after.contains("def two():\n    \"\"\"ID: "), "{after}");
    core.finish();
}

#[test]
fn tour_ids_after_an_edit_that_moved_the_functions_puts_each_id_line_on_its_function() {
    let root = tour_git_project("ids-moved");
    std::fs::write(root.join("shapes.py"), SHAPES).unwrap();
    git_in(&root, &["add", "-A"]);
    git_in(&root, &["commit", "-qm", "shapes"]);
    let (mut core, _) = ready_core(&root);
    let id = finished_tour(&root, "shapes", &["shapes.py::keep", "shapes.py::after"]);
    // lines are added above both functions and the core is told nothing: what it holds of their lines is old
    std::fs::write(
        root.join("shapes.py"),
        format!("import os\n\n# a note\n# another\n\n{SHAPES}"),
    )
    .unwrap();

    let written = core.request("vnoc/tourIds", json!({ "id": id })).unwrap();
    assert_eq!(written["stops"][0]["state"], "written", "{written}");
    assert_eq!(written["stops"][1]["state"], "written", "{written}");
    let after = std::fs::read_to_string(root.join("shapes.py")).unwrap();
    assert!(after.contains("def keep():\n    \"\"\"ID: "), "{after}");
    assert!(after.contains("def after():\n    \"\"\"ID: "), "{after}");
    assert!(
        after.starts_with("import os\n\n# a note\n# another\n\n"),
        "{after}"
    );
    core.finish();
}

// ---------------------------------------------------------------------------------------------------------------------------------- T0h: an import pins after it lets its locks go

#[test]
fn an_import_with_ids_and_commit_always_writes_both_ids_and_pins_the_tour() {
    let root = tour_git_project("import-always");
    let (mut core, _) = ready_core(&root);
    // a tour on two functions with no ID, made by the command, and its text
    let first = finished_tour(&root, "parse and place", &[PARSE, PLACE]);
    let text = vnoc_ok(&root, &["tour", "export", &first], "");
    set_tour_setting(&mut core, "ids", "always");
    set_tour_setting(&mut core, "commit", "always");
    // the settings are the project's file: commit it, so what is left uncommitted is what the import writes
    git_in(&root, &["add", "-A"]);
    git_in(&root, &["commit", "-qm", "settings"]);

    std::thread::sleep(std::time::Duration::from_millis(1100));
    let new = core
        .request("vnoc/tourImport", json!({ "text": text }))
        .unwrap();
    let words = new["words"].as_str().unwrap();
    println!("import words: {words}");
    let service = std::fs::read_to_string(root.join("orders/service.py")).unwrap();
    assert!(
        service.contains("def parse_order(self, raw):\n        \"\"\"ID: ")
            || service.matches("ID: ").count() >= 2,
        "both IDs are in the code: {service}"
    );
    assert_eq!(service.matches("\"\"\"ID: ").count(), 2, "{service}");
    assert!(words.contains("Pinned at "), "{words}");
    assert!(!words.contains("could not be pinned"), "{words}");
    let new_id = new["id"].as_str().unwrap();
    let state = std::fs::read_to_string(tour_file(&root, new_id)).unwrap();
    assert!(
        state.contains("\"type\":\"pin\""),
        "the tour holds a pin record"
    );
    core.finish();
}

// ---------------------------------------------------------------------------------------------------------------------------------- T0i: the place is read last

/// A folder holding a `git` that waits while the file `gate` exists (it makes `started` when it begins to wait) and then runs the real one: the PATH to give a core, the
/// gate and the file that says git is waiting.
#[cfg(unix)]
fn git_that_waits(label: &str) -> (String, PathBuf, PathBuf) {
    use std::os::unix::fs::PermissionsExt;
    let real = String::from_utf8(
        Command::new("sh")
            .args(["-c", "command -v git"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap();
    let dir =
        std::env::temp_dir().join(format!("vnoc-lifecycle-{label}-bin-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    testdir::remove_at_end(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (gate, started) = (dir.join("gate"), dir.join("started"));
    let script = dir.join("git");
    std::fs::write(
        &script,
        format!(
            "#!/bin/sh\nif [ -e '{gate}' ]; then\n  : > '{started}'\n  while [ -e '{gate}' ]; do sleep 0.02; done\nfi\nexec '{real}' \"$@\"\n",
            gate = gate.display(),
            started = started.display(),
            real = real.trim(),
        ),
    )
    .unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = format!(
        "{}:{}",
        dir.display(),
        std::env::var("PATH").unwrap_or_default()
    );
    (path, gate, started)
}

/// `vnoc/tour` is asked, the core's git is busy with it, and `vnoc/tourGo` is answered meanwhile: the place in the answer to the read is the one the core has when it
/// sends it, so it says s1. (Before: the place was read before git ran, and the answer said the cover, after the move's answer.)
#[cfg(unix)]
#[test]
fn a_read_of_the_tour_answered_after_a_move_has_the_place_of_the_move() {
    let root = tour_git_project("place-last");
    std::fs::write(root.join("shapes.py"), SHAPES).unwrap();
    git_in(&root, &["add", "-A"]);
    git_in(&root, &["commit", "-qm", "shapes"]);
    let id = finished_tour(&root, "two", &["shapes.py::keep", "shapes.py::after"]);
    let (path, gate, started) = git_that_waits("place-last");
    let mut core = Core::start_with_env(Some(driver_path()), &root, &[("PATH", &path)]);
    core.request("vnoc/structure", Value::Null).unwrap();
    core.wait_for("vnoc/indexChanged");

    std::fs::write(&gate, "").unwrap();
    let (read, go) = (core.next + 1, core.next + 2);
    core.next += 2;
    core.send(
        json!({ "jsonrpc": "2.0", "id": read, "method": "vnoc/tour", "params": { "id": id } }),
    );
    let begun = std::time::Instant::now();
    while !started.exists() {
        assert!(
            begun.elapsed().as_secs() < 20,
            "git was never asked for the read"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    core.send(json!({ "jsonrpc": "2.0", "id": go, "method": "vnoc/tourGo", "params": { "id": id, "move": "s1" } }));
    let mut answers = std::collections::BTreeMap::new();
    let mut released = false;
    while answers.len() < 2 {
        let msg = core.read_frame();
        if msg["method"].is_string() {
            continue;
        }
        let at = msg["id"].as_u64().unwrap();
        assert!(msg.get("error").is_none(), "{msg}");
        answers.insert(at, msg["result"].clone());
        if at == go && !released {
            released = true;
            std::fs::remove_file(&gate).unwrap();
        }
    }
    assert_eq!(
        answers[&go]["stop"],
        json!("s1"),
        "the move itself: {}",
        answers[&go]
    );
    assert_eq!(
        answers[&read]["place"]["stop"],
        json!("s1"),
        "the read was answered after the move, and says where the core was before it: {}",
        answers[&read]["place"]
    );
    core.finish();
}

// ---------------------------------------------------------------------------------------------------------------------------------- tasks (TK21)

/// Miniblog in a temp repository outside this one (its own `git init`, so that the store is in its `.git`), with no plan yet.
fn tasks_project(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("vnoc-tasks-core-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    testdir::remove_at_end(&dir);
    tasks::miniblog_copy(
        &dir,
        &repo_root().join("crates/vnoc/tests/fixtures/miniblog"),
    );
    // the project is started as a person starts it: `vnoc init` writes the six kinds into `.vnoc/vnoc.toml`
    let init = Command::new(env!("CARGO_BIN_EXE_vnoc"))
        .current_dir(&dir)
        .arg("init")
        .output()
        .unwrap();
    assert!(init.status.success(), "{}", String::from_utf8_lossy(&init.stderr));
    dunce::canonicalize(dir).unwrap()
}

/// `vnoc task <args>` in the project, as another process; `agent`: the session of an agent (else `--as you`).
fn vnoc_task(root: &Path, args: &[&str], input: &str, agent: Option<&str>) -> std::process::Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_vnoc"));
    command
        .current_dir(root)
        .env("VNOC_NOW", TASKS_NOW)
        .env_remove("VNOC_DRIVERS")
        .env_remove("CLAUDECODE")
        .env_remove("AI_AGENT")
        .env_remove("VNOC_AGENT")
        .env_remove("CLAUDE_CODE_SESSION_ID")
        .arg("--driver")
        .arg(driver_path())
        .arg("task")
        .args(args);
    match agent {
        Some(session) => {
            command
                .env("CLAUDECODE", "1")
                .env("CLAUDE_CODE_SESSION_ID", session);
        }
        None if !matches!(args.first(), Some(&("show" | "list" | "turn" | "outline"))) => {
            command.args(["--as", "you"]);
        }
        None => {}
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    child.wait_with_output().unwrap()
}

fn plan_file(name: &str) -> String {
    std::fs::read_to_string(
        repo_root()
            .join("crates/vnoc/tests/fixtures/miniblog-plan")
            .join(name),
    )
    .unwrap()
}

/// Plans one file of the fixture (its `TOP` is the project task). Gives the ids it made, each as `<file>:<key>`.
fn plan_one(root: &Path, file: &str, top: &str, agent: Option<&str>) -> Vec<(String, String)> {
    let body = plan_file(&format!("{file}.toml")).replace("\"TOP\"", &format!("\"{top}\""));
    let out = vnoc_task(root, &["plan", "--file", "-", "--json"], &body, agent);
    assert!(
        out.status.success(),
        "plan {file}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    value["answer"]["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            (
                format!("{file}:{}", t["key"].as_str().unwrap_or("")),
                t["id"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

/// The whole of Miniblog's plan, as `task.rs` makes it: the top task, likes by you (approved), follows and rename by an agent (proposed). The ids, each as `<file>:<key>`.
fn plan_miniblog(root: &Path) -> Vec<(String, String)> {
    let mut ids = plan_one(root, "miniblog", "", None);
    let top = ids[0].1.clone();
    ids.extend(plan_one(root, "likes", &top, None));
    ids.extend(plan_one(root, "follows", &top, Some("session-b")));
    ids.extend(plan_one(root, "rename", &top, Some("session-b")));
    ids
}

fn id_of<'a>(ids: &'a [(String, String)], name: &str) -> &'a str {
    &ids.iter()
        .find(|(n, _)| n == name)
        .unwrap_or_else(|| panic!("no task {name}"))
        .1
}

/// A core on the project with its first build done, looking at the store every 100 ms.
/// The time now for the tasks' tests: a view says how long ago, and `fix_times` sets the plans' times to 09:30 of this day.
const TASKS_NOW: &str = "2026-12-01T12:00:00Z";

fn tasks_core(root: &Path) -> (Core, u64) {
    let mut core = Core::start_with_env(
        Some(driver_path()),
        root,
        &[("VNOC_TASKS_POLL_MS", "100"), ("VNOC_NOW", TASKS_NOW)],
    );
    let structure = core.request("vnoc/structure", Value::Null).unwrap();
    let revision = structure["revision"].as_u64().unwrap();
    core.wait_for("vnoc/indexChanged");
    (core, revision)
}

impl Core {
    /// Waits for `vnoc/tasksChanged` until one says the store is at `rev` (a plan is several writes: each is a move, and a poll may see any of them).
    fn wait_for_tasks_rev(&mut self, rev: u64) -> u64 {
        loop {
            let told = self.wait_for("vnoc/tasksChanged")["rev"].as_u64().unwrap();
            if told >= rev {
                return told;
            }
        }
    }
}

fn store_rev(root: &Path) -> u64 {
    std::fs::read_to_string(tasks::store_dir(root).join("rev"))
        .unwrap()
        .trim()
        .parse()
        .unwrap()
}

/// The lines of the rows, as a page draws them: depth, mark, number, role, line, right.
fn tree_lines(tree: &Value) -> Vec<String> {
    tree["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            format!(
                "{}{} {} {} {}{}",
                "  ".repeat(r["depth"].as_u64().unwrap() as usize),
                r["mark"].as_str().unwrap(),
                r["number"].as_str().unwrap_or(""),
                r["role"].as_str().unwrap_or(""),
                r["line"].as_str().unwrap(),
                r["right"]["text"]
                    .as_str()
                    .map_or(String::new(), |t| format!("   [{t}]")),
            )
        })
        .collect()
}

/// Miniblog planned, with the work a few leaves have by hand (a review, a claim and a question, a handoff); every time fixed.
fn tasks_planned(label: &str) -> (PathBuf, Vec<(String, String)>) {
    let root = tasks_project(label);
    let ids = plan_miniblog(&root);
    tasks::fix_times(&root);
    tasks::the_work_by_hand(
        &root,
        id_of(&ids, "likes:like"),
        id_of(&ids, "likes:save"),
        id_of(&ids, "likes:count"),
    );
    (root, ids)
}

#[test]
fn tasks_with_no_store_is_no_rows_and_makes_no_folder_and_a_plan_from_another_process_is_tasks_changed_and_never_index_changed()
 {
    let root = tasks_project("tree");
    let (mut core, revision) = tasks_core(&root);
    let none = core.request("vnoc/tasks", Value::Null).unwrap();
    assert_eq!(none["store"], false);
    assert_eq!(none["rows"], json!([]));
    assert!(none["message"].as_str().unwrap().contains("vnoc task plan"));
    let nobody = core.request("vnoc/task", json!({ "id": "abcd" })).unwrap();
    assert_eq!(nobody["store"], false);
    assert_eq!(nobody["task"], Value::Null);
    core.settle();
    assert!(!root.join(".git/vnoc").exists(), "a read makes no folder");
    assert_eq!(core.saw("vnoc/tasksChanged"), 0);

    // a plan, in another process
    plan_miniblog(&root);
    let told = core.wait_for_tasks_rev(store_rev(&root));
    assert!(told >= 1);
    core.settle();
    let tree = core.request("vnoc/tasks", Value::Null).unwrap();
    assert_eq!(tree["store"], true);
    assert_eq!(tree["rev"].as_u64().unwrap(), store_rev(&root));
    let tops: Vec<String> = tree_lines(&tree)
        .into_iter()
        .filter(|l| !l.starts_with(' '))
        .collect();
    assert_eq!(
        tops,
        [
            "⊘ 1  Add likes",
            "◇ 2  Follow users   [proposed]",
            "◇ 3  Rename Post.body to text   [proposed]",
        ]
    );
    // the store moved and nothing else did: not the index's revision, and no update
    assert_eq!(core.saw("vnoc/indexChanged"), 0, "a task is not the index");
    let structure = core.request("vnoc/structure", Value::Null).unwrap();
    assert_eq!(structure["revision"].as_u64().unwrap(), revision);
    core.finish();
}

/// A leaf an agent finished with a failing check is `done`, and its row and its panel say `check ✗`.
#[test]
fn a_finished_leaf_whose_check_failed_says_so_on_its_row_and_in_its_panel() {
    let root = tasks_project("check-failed");
    let ids = plan_miniblog(&root);
    let like = id_of(&ids, "likes:like").to_string();
    tasks::patch_task(&root, &like, |t| {
        let mut doc: toml_edit::DocumentMut = t.parse().unwrap();
        doc["check"] = toml_edit::value("echo 1 failed&& exit 1");
        doc.to_string()
    });
    for args in [
        &["take", like.as_str()][..],
        &["finish", "--changed", "built it"][..],
    ] {
        let out = vnoc_task(&root, args, "", Some("one"));
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let mut core = list_core(&root, "2026-12-15");
    let tree = core.request("vnoc/tasks", Value::Null).unwrap();
    let row = tree["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == like.as_str())
        .expect("its row");
    assert_eq!(
        row["right"],
        json!({ "kind": "check", "text": "check ✗ 1 failed" })
    );
    let panel = core.request("vnoc/task", json!({ "id": like })).unwrap();
    assert_eq!(
        panel["task"]["sections"]["check_failed"], "check ✗ 1 failed",
        "{panel}"
    );
    core.finish();
}

#[test]
fn an_idea_under_the_top_task_is_a_row_of_the_tree_and_every_view_groups_by_the_children_of_its_focus() {
    let (root, ids) = tasks_planned("by-the-focus");
    let top = id_of(&ids, "miniblog:miniblog").to_string();
    let likes = id_of(&ids, "likes:likes").to_string();
    let mut core = list_core(&root, "2026-12-15");
    // an idea: a draft under the top task. The tree is the tree from the top, every task: the idea has a row, at the level of the plans
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "add", "id": top, "title": "Comments can be edited" }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    let tree = core.request("vnoc/tasks", Value::Null).unwrap();
    let rows = tree["rows"].as_array().unwrap();
    let idea = rows
        .iter()
        .find(|r| r["line"] == "Comments can be edited")
        .expect("an idea under the top task has a row in the tree");
    assert_eq!((idea["depth"].as_u64(), idea["kind"].as_str()), (Some(0), Some("leaf")));
    assert_eq!(idea["state"], "draft");
    assert_eq!(idea["parent"], Value::Null, "the top task is no row: its children are the top of the tree");
    let heads: Vec<&str> = rows
        .iter()
        .filter(|r| r["depth"] == 0)
        .map(|r| r["line"].as_str().unwrap())
        .collect();
    assert_eq!(
        heads,
        ["Add likes", "Follow users", "Rename Post.body to text", "Comments can be edited"]
    );
    // the Overview focused on a task: its children are the work, one row each
    let overview = core
        .request("vnoc/tasksOverview", json!({ "focus": likes }))
        .unwrap();
    let work: Vec<&str> = overview["work"]["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["line"].as_str().unwrap())
        .collect();
    assert_eq!(work, ["Store likes", "Show them"]);
    // the Board focused on a task: a card is a child of it
    let board = core
        .request("vnoc/tasksBoard", json!({ "focus": likes }))
        .unwrap();
    let mut cards: Vec<(&str, &str)> = board_cards(&board)
        .iter()
        .map(|c| (c["number"].as_str().unwrap(), c["line"].as_str().unwrap()))
        .collect();
    cards.sort();
    assert_eq!(cards, [("1.1", "Store likes"), ("1.2", "Show them")]);
    assert!(board_cards(&board).iter().all(|c| c["kind"] == "parent"));
    // the Order focused on a task: a lane is a child of it
    let order = core
        .request("vnoc/tasksOrder", json!({ "focus": likes }))
        .unwrap();
    let lanes: Vec<&str> = order["lanes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["line"].as_str().unwrap())
        .collect();
    assert_eq!(lanes, ["Store likes", "Show them"]);
    // the Backlog focused on a task: the list of its children
    let backlog = core
        .request("vnoc/tasksBacklog", json!({ "focus": likes }))
        .unwrap();
    assert_eq!(backlog["lists"][0]["owner"]["id"], likes.as_str());
    // the List at the top has the idea too, among the tasks under the top
    let list = core.request("vnoc/tasksList", json!({})).unwrap();
    assert!(
        list_rows(&list).iter().any(|r| r["line"] == "Comments can be edited"),
        "the List has a row for the idea"
    );
    core.finish();
}

/// A part under `top` with `n` leaves that each create a function of their own, and `rest` on the part.
fn limit_part(top: &str, key: &str, title: &str, n: usize, rest: &str) -> String {
    let mut text = format!(
        "[[task]]\nkey = \"{key}\"\nunder = \"{top}\"\ntitle = \"{title}\"\ndescription = \"{title}, one small thing after the other\"\n{rest}\n"
    );
    for i in 0..n {
        text += &format!(
            "[[task]]\nunder = \"{key}\"\ncreates = \"blog/lim/{key}.py::{key}_step_{i}\"\nnode-kind = \"function\"\ndescription = \"make the step number {i} of {title}\"\n\n"
        );
    }
    text
}

#[test]
fn a_parent_outside_its_limit_has_a_quiet_count_in_the_tree_and_the_list_and_a_list_parent_and_a_parent_inside_have_none() {
    let root = tasks_project("children-mark");
    let settings = root.join(".vnoc/vnoc.toml");
    let file = std::fs::read_to_string(&settings).unwrap();
    std::fs::write(&settings, format!("{file}\n[tasks.kind.backlog]\nchildren = \"any\"\n")).unwrap();
    let ids = plan_miniblog(&root);
    let top = id_of(&ids, "miniblog:miniblog").to_string();
    // a part with six leaves (one more than five), a part of the kind `backlog`, the project's own, with six, a part with one, and one with three
    for body in [
        limit_part(&top, "wide", "Fix the feed", 6, ""),
        limit_part(&top, "users", "Update every user", 6, "kind = \"backlog\"\n"),
    ] {
        let out = vnoc_task(&root, &["plan", "--file", "-", "--json"], &body, None);
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    }
    let single = limit_part(&top, "one", "Tidy the store", 1, "");
    let out = vnoc_task(&root, &["plan", "--file", "-", "--json"], &single, None);
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let (mut core, _) = tasks_core(&root);
    let tree = core.request("vnoc/tasks", Value::Null).unwrap();
    let mark = |view: &Value, line: &str| -> (Option<u64>, Option<String>, Option<String>) {
        let row = view["rows"].as_array().unwrap().iter().find(|r| r["line"] == line).unwrap_or_else(|| panic!("no row {line}"));
        (
            row["children"]["count"].as_u64(),
            row["children"]["situation"].as_str().map(str::to_string),
            row["children"]["words"].as_str().map(str::to_string),
        )
    };
    assert_eq!(
        mark(&tree, "Fix the feed"),
        (Some(6), Some("wide".to_string()), Some("6 children: the limit is 2–5".to_string())),
        "the tree has the count, quiet, with its words"
    );
    assert_eq!(
        mark(&tree, "Tidy the store"),
        (Some(1), Some("single".to_string()), Some("1 child: the limit is 2–5".to_string()))
    );
    assert_eq!(mark(&tree, "Update every user"), (None, None, None), "six under a backlog parent: `children = \"any\"`");
    // Add likes has two parts and six leaves under them: inside
    assert_eq!(mark(&tree, "Add likes"), (None, None, None));
    // the List has the same rows with the same mark
    let list = core.request("vnoc/tasksList", json!({})).unwrap();
    let row = |line: &str| list_rows(&list).into_iter().find(|r| r["line"] == line).unwrap_or_else(|| panic!("no List row {line}")).clone();
    assert_eq!(row("Fix the feed")["children"], json!({ "count": 6, "situation": "wide", "words": "6 children: the limit is 2–5" }));
    assert_eq!(row("Tidy the store")["children"]["situation"], "single");
    assert!(row("Update every user").get("children").is_none());
    // the top has no row of its own: the head's name carries its count (three plans and three parts under it: six)
    assert_eq!(list["project_children"], json!({ "count": 6, "situation": "wide", "words": "6 children: the limit is 2–5" }));
    let overview = core.request("vnoc/tasksOverview", json!({})).unwrap();
    assert_eq!(overview["project_children"]["count"], 6);
    // the panel says the line of a parent outside the built-in limit, and of one whose kind writes a limit, each with where it is from
    let id = |line: &str| tree["rows"].as_array().unwrap().iter().find(|r| r["line"] == line).unwrap()["id"].as_str().unwrap().to_string();
    // built in: no kind is said. A kind that writes the limit is named
    for (line, limit) in [
        ("Fix the feed", json!({ "value": "6 children · the limit is 2–5 (built in)", "from": null })),
        ("Update every user", json!({ "value": "6 children · the limit is any number", "from": null, "kind": "backlog" })),
    ] {
        let answer = core.request("vnoc/task", json!({ "id": id(line) })).unwrap();
        let panel = &answer["task"];
        assert_eq!(panel["brief"]["children_limit"], limit, "{line}");
        let lines = panel["sections"]["fields"]["lines"].as_array().unwrap();
        let shown = lines.iter().find(|l| l["name"] == "children").unwrap_or_else(|| panic!("{line}: {lines:?}"));
        assert_eq!((&shown["text"], &shown["kind"]), (&limit["value"], &limit["kind"]), "{line}");
    }
    core.finish();
}

#[test]
fn the_tree_is_the_plans_each_with_its_parts_and_its_leaves() {
    let (root, _) = tasks_planned("rows");
    let (mut core, _) = tasks_core(&root);
    let tree = core.request("vnoc/tasks", Value::Null).unwrap();
    let lines = tree_lines(&tree);
    let likes: Vec<&String> = lines.iter().take_while(|l| !l.starts_with("◇ 2")).collect();
    assert_eq!(
        likes,
        [
            "◎ 1  Add likes",
            "  ◎ 1.1  Store likes",
            "    ◎ 1.1.1 + Like",
            "    ◐ 1.1.2 + save_like   [claude-A]",
            "    ○ 1.1.3 + count_likes",
            "  ⊘ 1.2  Show them",
            "    ⊘ 1.2.1 + like_post   [needs 1.1.2]",
            "    ⊘ 1.2.2 ✎ rank_posts   [needs 1.1.3]",
            "    ○ 1.2.3 ⊕ create_app",
        ]
    );
    let rows = tree["rows"].as_array().unwrap();
    let of = |line: &str| rows.iter().find(|r| r["line"] == line).unwrap();
    assert_eq!(of("Add likes")["kind"], "parent");
    assert_eq!(of("Store likes")["kind"], "parent");
    assert_eq!(of("save_like")["kind"], "leaf");
    assert_eq!(of("Store likes")["parent"], of("Add likes")["id"]);
    assert_eq!(of("Add likes")["parent"], Value::Null);
    assert_eq!(of("Store likes")["has_children"], true);
    assert_eq!(of("save_like")["has_children"], false);
    assert_eq!(of("like_post")["has_children"], false);
    assert_eq!(
        (&of("Add likes")["done"], &of("Add likes")["all"]),
        (&json!(0), &json!(6))
    );
    core.finish();
}

#[test]
fn task_gives_every_part_of_the_brief_that_show_json_gives_and_its_log_oldest_first() {
    let (root, ids) = tasks_planned("panel");
    let (mut core, _) = tasks_core(&root);
    for name in [
        "likes:likes",
        "likes:store",
        "likes:save",
        "likes:router",
        "likes:count",
    ] {
        let id = id_of(&ids, name);
        let panel = core.request("vnoc/task", json!({ "id": id })).unwrap();
        assert_eq!(panel["store"], true);
        let task = &panel["task"];
        assert_eq!(task["row"]["id"], json!(id), "{name}");
        let shown = vnoc_task(&root, &["show", id, "--json"], "", None);
        assert!(
            shown.status.success(),
            "{name}: {}",
            String::from_utf8_lossy(&shown.stderr)
        );
        let mut said: Value = serde_json::from_slice(&shown.stdout).unwrap();
        let object = said.as_object_mut().unwrap();
        object.remove("schema");
        object.remove("command");
        assert_eq!(
            task["brief"], said,
            "{name}: the panel's brief is `show --json`"
        );
        // the size at *As the agent reads it*, in the core's words, and the text it is the size of
        let size = format!("{} tokens (est.)", task["brief"]["size"]);
        assert_eq!(task["agent_size"], json!(size), "{name}");
        assert!(task["agent_brief"].as_str().unwrap().contains(&format!(" size        {size}")), "{name}");
        assert_eq!((&task["sections"]["proposed"], &task["sections"]["started"]), (&json!([]), &Value::Null), "{name}");
        assert_eq!(
            task["handover"],
            format!("Work on task {id}: run `vnoc task show {id}` first")
        );
    }
    // a leaf: its sections are data, in the panel's order; a leaf with no plan.md has its description and no plan
    let save = core
        .request("vnoc/task", json!({ "id": id_of(&ids, "likes:save") }))
        .unwrap();
    let sections = &save["task"]["sections"];
    assert_eq!(
        sections["description"], "keep one like, a second from the same user does nothing",
        "a leaf with no plan.md is its description"
    );
    assert!(sections["description_from"].is_null(), "its own");
    assert!(sections["documents"]["docs"].as_array().unwrap().iter().all(|d| d["at"] != "plan.md"), "no plan.md: no such file is listed");
    assert!(save["task"].get("parts").is_none() && save["task"].get("words").is_none());
    assert_eq!(
        sections["write"][0]["node"]["address"],
        "blog/store/likes.py::save_like"
    );
    let log: Vec<(&str, &str)> = save["task"]["log"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| (e["kind"].as_str().unwrap(), e["by"].as_str().unwrap()))
        .collect();
    assert_eq!(log, [("made", "you"), ("ask", "claude-A")]);
    assert_eq!(
        save["task"]["log"][1]["text"],
        "may a user like their own post?"
    );
    // the two notices: a title an agent proposes for what it holds, and a leaf another name started
    let like = id_of(&ids, "likes:register");
    for (session, args) in [
        ("first", vec!["take", like]),
        ("second", vec!["take", like, "--over"]),
        ("second", vec!["edit", like, "--title", "register the router"]),
    ] {
        let out = vnoc_task(&root, &args, "", Some(session));
        assert!(out.status.success(), "{args:?}: {}", String::from_utf8_lossy(&out.stderr));
    }
    let noticed = core.request("vnoc/task", json!({ "id": like })).unwrap();
    let sections = &noticed["task"]["sections"];
    let started = sections["started"].as_str().unwrap_or_else(|| panic!("{sections}"));
    assert!(started.starts_with("claude-") && started.ends_with("and did not finish it: look at what is written before you write"), "{started}");
    let proposed = sections["proposed"][0].as_str().unwrap_or_else(|| panic!("{sections}"));
    assert!(proposed.starts_with("proposed: "), "{proposed}");
    let text = noticed["task"]["agent_brief"].as_str().unwrap();
    assert!(text.contains(&format!(" {started}\n")) && text.contains(&format!(" {proposed}\n")), "{text}");
    // a part: its children as rows
    let store = core
        .request("vnoc/task", json!({ "id": id_of(&ids, "likes:store") }))
        .unwrap();
    let kids: Vec<&str> = store["task"]["children"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["line"].as_str().unwrap())
        .collect();
    assert_eq!(kids, ["Like", "save_like", "count_likes"]);
    assert_eq!(store["task"]["dropped"], json!([]));
    assert_eq!(store["task"]["under"], "Miniblog › 1 Add likes");
    // an id that is no task
    let none = core.request("vnoc/task", json!({ "id": "zzzz" })).unwrap();
    assert_eq!(
        (none["store"].clone(), none["task"].clone()),
        (json!(true), Value::Null)
    );
    core.finish();
}

#[test]
fn a_drop_in_another_process_is_tasks_changed_the_rows_go_and_the_parent_counts_them() {
    let (root, ids) = tasks_planned("drop");
    let (mut core, _) = tasks_core(&root);
    let before = core.request("vnoc/tasks", Value::Null).unwrap();
    assert_eq!(tree_lines(&before).len(), 20);
    let follows = id_of(&ids, "follows:follows");
    let out = vnoc_task(
        &root,
        &["drop", id_of(&ids, "follows:test"), "not needed"],
        "",
        None,
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    core.wait_for_tasks_rev(store_rev(&root));
    let after = core.request("vnoc/tasks", Value::Null).unwrap();
    let lines = tree_lines(&after);
    assert_eq!(lines.len(), 19, "{lines:?}");
    assert!(lines.iter().all(|l| !l.contains("test_feed_follows")));
    let unit = after["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == json!(follows))
        .unwrap();
    assert_eq!((&unit["dropped"], &unit["all"]), (&json!(1), &json!(2)));
    // the panel of the parent lists what was dropped under it
    let panel = core.request("vnoc/task", json!({ "id": follows })).unwrap();
    let gone: Vec<&str> = panel["task"]["dropped"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["line"].as_str().unwrap())
        .collect();
    assert_eq!(gone, ["test_feed_follows"]);
    assert_eq!(panel["task"]["dropped"][0]["mark"], "✕");
    // a dropped task is no row, and the tree says how many
    let out = vnoc_task(
        &root,
        &["drop", id_of(&ids, "rename:rename"), "later"],
        "",
        None,
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    core.wait_for_tasks_rev(store_rev(&root));
    let tree = core.request("vnoc/tasks", Value::Null).unwrap();
    assert_eq!(tree["dropped"], 1);
    assert!(tree_lines(&tree).iter().all(|l| !l.contains("Rename Post")));
    core.finish();
}

#[test]
fn asking_twice_reads_no_store_file_when_rev_did_not_move_and_a_read_writes_nothing() {
    let (root, ids) = tasks_planned("kept");
    let before = tasks::snapshot(&root);
    let (mut core, _) = tasks_core(&root);
    let likes = id_of(&ids, "likes:likes");
    let first = core.request("vnoc/tasks", Value::Null).unwrap();
    let panel = core.request("vnoc/task", json!({ "id": likes })).unwrap();
    assert_eq!(
        tasks::snapshot(&root),
        before,
        "a read writes nothing to the store"
    );
    // a task file changed by hand, and `rev` left as it was: the answers are the ones made from the files as they were
    tasks::patch_task(&root, likes, |t| {
        t.replace("title = \"Add likes\"", "title = \"Add LIKES\"")
    });
    assert_eq!(core.request("vnoc/tasks", Value::Null).unwrap(), first);
    assert_eq!(
        core.request("vnoc/task", json!({ "id": likes })).unwrap(),
        panel
    );
    core.settle();
    assert_eq!(core.saw("vnoc/tasksChanged"), 0, "nothing moved");
    // `rev` moved: the files are read again, and the editor is told
    std::fs::write(
        tasks::store_dir(&root).join("rev"),
        (store_rev(&root) + 1).to_string(),
    )
    .unwrap();
    core.wait_for("vnoc/tasksChanged");
    let second = core.request("vnoc/tasks", Value::Null).unwrap();
    assert_eq!(second["rows"][0]["line"], "Add LIKES");
    assert_eq!(second["rev"].as_u64().unwrap(), store_rev(&root));
    let again = core.request("vnoc/task", json!({ "id": likes })).unwrap();
    assert_eq!(again["task"]["row"]["line"], "Add LIKES");
    core.settle();
    assert_eq!(core.saw("vnoc/tasksChanged"), 0, "told once for one move");
    core.finish();
}

#[test]
fn a_look_at_the_core_by_another_asker_does_not_take_a_change_from_the_page() {
    let (root, _) = tasks_planned("told");
    // a poll slow enough that the look comes first: the store moves, another asker looks, and only then does the poll
    let mut core = Core::start_with_env(
        Some(driver_path()),
        &root,
        &[("VNOC_TASKS_POLL_MS", "1500")],
    );
    core.request("vnoc/structure", Value::Null).unwrap();
    core.wait_for("vnoc/indexChanged");
    core.request("vnoc/tasks", Value::Null).unwrap();
    std::fs::write(
        tasks::store_dir(&root).join("rev"),
        (store_rev(&root) + 1).to_string(),
    )
    .unwrap();
    let looked = core.request("vnoc/tasks", Value::Null).unwrap();
    assert_eq!(looked["rev"].as_u64().unwrap(), store_rev(&root));
    core.request("vnoc/tasksTurn", Value::Null).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(2500));
    core.request("vnoc/ping", Value::Null).unwrap();
    assert_eq!(
        core.saw("vnoc/tasksChanged"),
        1,
        "the poll's next look told the page"
    );
    // with no change, nothing is sent
    core.request("vnoc/tasks", Value::Null).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(2500));
    core.request("vnoc/ping", Value::Null).unwrap();
    assert_eq!(core.saw("vnoc/tasksChanged"), 1, "told once for one move");
    core.finish();
}

/// Ids as the goldens have them: `<file>:<key>`, wherever the id stands as a word.
fn stable_ids(text: &str, ids: &[(String, String)]) -> String {
    let mut out = String::new();
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    'next: while i < chars.len() {
        for (name, id) in ids {
            let n = id.chars().count();
            let word = |c: Option<&char>| c.is_some_and(|c| c.is_alphanumeric());
            if i + n <= chars.len()
                && chars[i..i + n].iter().collect::<String>() == *id
                && !word(i.checked_sub(1).and_then(|j| chars.get(j)))
                && !word(chars.get(i + n))
            {
                out.push_str(name);
                i += n;
                continue 'next;
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn golden(name: &str, view: &Value, ids: &[(String, String)]) {
    let path = repo_root().join("crates/vnoc/tests/golden").join(name);
    let actual = stable_ids(&(serde_json::to_string_pretty(view).unwrap() + "\n"), ids);
    if std::env::var_os("VNOC_BLESS").is_some() {
        std::fs::write(&path, &actual).unwrap();
    }
    let expected = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("tests/golden/{name} (VNOC_BLESS=1 writes it)"));
    assert_eq!(
        actual, expected,
        "`{name}` changed: bless it on purpose (VNOC_BLESS=1), read it, and say so in the commit"
    );
}

#[test]
fn the_tree_and_the_panels_are_the_golden_files() {
    let (root, ids) = tasks_planned("golden");
    let (mut core, _) = tasks_core(&root);
    let mut tree = core.request("vnoc/tasks", Value::Null).unwrap();
    tree["rev"] = json!(0); // the number of writes is not what is kept
    golden("task-tree.json", &tree, &ids);
    // the focus on *Add likes*: its two parts at the top, and the path to it
    let likes = id_of(&ids, "likes:likes");
    let mut focused = core
        .request("vnoc/tasks", json!({ "focus": likes }))
        .unwrap();
    focused["rev"] = json!(0);
    golden("task-tree-focus.json", &focused, &ids);
    // the whole tree is kept apart from the one under a focus
    let mut again = core.request("vnoc/tasks", Value::Null).unwrap();
    again["rev"] = json!(0);
    assert_eq!(again, tree);
    assert!(
        core.request("vnoc/tasks", json!({ "focus": "not an id" }))
            .is_err()
    );
    for (file, name) in [
        ("task-panel.json", "likes:rank"),
        ("task-panel-waited.json", "likes:count"),
        ("task-panel-parent.json", "likes:store"),
        ("task-panel-list.json", "rename:users"),
    ] {
        let panel = core
            .request("vnoc/task", json!({ "id": id_of(&ids, name) }))
            .unwrap();
        golden(file, &panel, &ids);
    }
    core.finish();
}

/// The words of a node as a section has them: `+ ƒ`-less, as the page would say them: role, kind, address, file, place.
fn touch_line(t: &Value) -> String {
    format!(
        "{} {} {} {} · {}",
        t["mark"].as_str().unwrap(),
        t["node"]["kind"].as_str().unwrap(),
        t["node"]["address"].as_str().unwrap(),
        t["file"].as_str().unwrap_or("-"),
        t["place"]["text"].as_str().unwrap()
    )
}

fn relation_line(r: &Value) -> String {
    format!(
        "{} {} · {}{}",
        r["row"]["number"].as_str().unwrap(),
        r["row"]["line"].as_str().unwrap(),
        r["reason"]["words"].as_str().unwrap(),
        r["reason"]["node"]
            .get("name")
            .and_then(Value::as_str)
            .map_or(String::new(), |n| format!(" {n}"))
    )
}

#[test]
fn the_panel_of_a_leaf_is_its_sections_and_the_agents_brief_is_what_show_prints() {
    let root = tasks_project("sections");
    let ids = plan_miniblog(&root);
    let (mut core, _) = tasks_core(&root);
    let save = id_of(&ids, "likes:save");
    let answer = core.request("vnoc/task", json!({ "id": save })).unwrap();
    let panel = &answer["task"];
    let s = &panel["sections"];
    // its write (a function that is planned, in its file), apart from what it reads (a class that 1.1.1 plans, so this one waits for it)
    let touched = |block: &str| -> Vec<String> {
        s[block].as_array().unwrap().iter().map(touch_line).collect()
    };
    assert_eq!(
        touched("write"),
        ["+ function blog/store/likes.py::save_like blog/store/likes.py · planned"]
    );
    assert_eq!(
        touched("reads"),
        ["· class blog/models/like.py::Like blog/models/like.py · planned 1.1.1 · waits for it"]
    );
    assert_eq!(s["write"][0]["word"], "creates");
    assert!(s["about"].as_array().unwrap().is_empty());
    assert!(!s.as_object().unwrap().contains_key("touches"), "one list no more");
    // what it waits for, as `vnoc task show` has them, each with why; and who waits for it
    let waits: Vec<String> = s["waits_for"]["flat"]
        .as_array()
        .unwrap()
        .iter()
        .map(relation_line)
        .collect();
    assert_eq!(waits, ["1.1.1 Like · reads Like"]);
    let by: Vec<String> = s["waited_for_by"]["flat"]
        .as_array()
        .unwrap()
        .iter()
        .map(relation_line)
        .collect();
    assert_eq!(by, ["1.2.1 like_post · reads save_like"]);
    let shown = &panel["brief"]["waits"];
    assert_eq!(
        shown.as_array().unwrap().len(),
        waits.len(),
        "the same tasks `show --json` says it waits for"
    );
    // nothing of the agent's only is among them
    let keys: Vec<&str> = s.as_object().unwrap().keys().map(String::as_str).collect();
    assert!(
        keys.iter()
            .all(|k| !["leave", "more", "context"].contains(k)),
        "{keys:?}"
    );
    assert!(panel.get("parts").is_none(), "the panel's `parts` went");
    // the agent's brief is `vnoc task show`'s text, byte for byte
    let shown = vnoc_task(&root, &["show", save], "", None);
    assert!(shown.status.success());
    let text = String::from_utf8(shown.stdout).unwrap();
    assert_eq!(panel["agent_brief"].as_str().unwrap(), text);
    assert!(text.contains(" LEAVE ") && text.contains(" MORE "));
    // a part's bar adds up to its `done/all`, in every row of the tree
    let tree = core.request("vnoc/tasks", Value::Null).unwrap();
    for row in tree["rows"].as_array().unwrap() {
        if row["all"].is_null() {
            assert!(row["bar"].as_array().unwrap().is_empty());
            continue;
        }
        let sum: u64 = row["bar"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["count"].as_u64().unwrap())
            .sum();
        assert_eq!(Some(sum), row["all"].as_u64(), "{}", row["line"]);
    }
    assert_eq!(tree["legend"]["marks"].as_array().unwrap().len(), 9);
    assert_eq!(tree["legend"]["roles"].as_array().unwrap().len(), 5);
    core.finish();
}

// ---------------------------------------------------------------------------------------------------------------------------------- tasks (TK24)

/// Miniblog's three plans, all by an agent: three plans that nobody approved. The ids, each as `<file>:<key>`.
fn plan_proposed(root: &Path) -> Vec<(String, String)> {
    let mut ids = plan_one(root, "miniblog", "", None);
    let top = ids[0].1.clone();
    for file in ["likes", "follows", "rename"] {
        ids.extend(plan_one(root, file, &top, Some("session-b")));
    }
    // the top task is approved (it holds words and rules), so that each plan under it is what waits for a yes: *Your turn* has each topmost proposed task, and approving a task
    // approves what is proposed under it
    let file = tasks::task_dir(root, &top).join("task.toml");
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, text.replace("state = \"proposed\"", "state = \"todo\"")).unwrap();
    ids
}

fn tasks_proposed(label: &str) -> (PathBuf, Vec<(String, String)>) {
    let root = tasks_project(label);
    let ids = plan_proposed(&root);
    tasks::fix_times(&root);
    (root, ids)
}

/// The verbs of the buttons a panel or a row has.
fn verbs_of(buttons: &Value) -> Vec<String> {
    buttons
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["verb"].as_str().unwrap().to_string())
        .collect()
}

fn stored_state(root: &Path, id: &str) -> String {
    std::fs::read_to_string(tasks::task_dir(root, id).join("task.toml"))
        .unwrap()
        .lines()
        .find_map(|l| l.strip_prefix("state = "))
        .map(|s| s.trim_matches('"').to_string())
        .unwrap_or_default()
}

#[test]
fn your_turn_lists_the_three_plans_with_their_buttons_and_the_panel_of_a_proposed_unit_has_its_summary_and_its_verbs()
 {
    let (root, ids) = tasks_proposed("turn");
    let (mut core, _) = tasks_core(&root);
    let mut turn = core.request("vnoc/tasksTurn", Value::Null).unwrap();
    assert_eq!(turn["count"], 3);
    let lines: Vec<&str> = turn["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["line"].as_str().unwrap())
        .collect();
    assert_eq!(
        lines,
        ["Add likes", "Follow users", "Rename Post.body to text"]
    );
    for row in turn["rows"].as_array().unwrap() {
        assert_eq!(row["kind"], "proposed");
        assert_eq!(verbs_of(&row["buttons"]), ["look"]);
        assert_eq!(row["waited"], "2 h", "{row}");
    }
    turn["rev"] = json!(0);
    golden("task-turn.json", &turn, &ids);
    // under a focus: what waits at or under it; the count stays everything that waits
    let under = core
        .request(
            "vnoc/tasksTurn",
            json!({ "focus": id_of(&ids, "likes:likes") }),
        )
        .unwrap();
    assert_eq!(under["count"], 3);
    assert_eq!(under["rows"].as_array().unwrap().len(), 1);
    assert_eq!(under["rows"][0]["line"], "Add likes");
    assert_eq!(
        core.request("vnoc/tasksTurn", Value::Null).unwrap()["rows"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
    // the panel of a proposed task: its summary, its verbs in the order they are drawn
    let likes = core
        .request("vnoc/task", json!({ "id": id_of(&ids, "likes:likes") }))
        .unwrap();
    let panel = &likes["task"];
    assert_eq!(
        verbs_of(&panel["buttons"]),
        ["approve", "approve-without", "send-back", "delete", "drop"]
    );
    assert!(
        panel["plan"]["text"]
            .as_str()
            .unwrap()
            .starts_with("6 leaves · changes "),
        "{}",
        panel["plan"]
    );
    let rename = core
        .request("vnoc/task", json!({ "id": id_of(&ids, "rename:rename") }))
        .unwrap();
    assert!(
        rename["task"].get("widest").is_none(),
        "the panel has no list of widest nodes: a side effect is a leaf of its own"
    );
    assert!(
        rename["task"]["plan"]["text"]
            .as_str()
            .unwrap()
            .starts_with("5 leaves · changes 5 nodes"),
        "{}",
        rename["task"]["plan"]
    );
    // a task in the middle of a proposed plan has its own Approve (what is proposed under it), and Delete
    let save = core
        .request("vnoc/task", json!({ "id": id_of(&ids, "likes:save") }))
        .unwrap();
    assert_eq!(
        verbs_of(&save["task"]["buttons"]),
        ["approve", "send-back", "delete", "drop"]
    );
    golden("task-panel-proposed.json", &likes, &ids);
    core.finish();
}

#[test]
fn a_click_is_the_verb_of_the_command_by_you_a_refusal_has_every_reason_and_writes_nothing_and_a_verb_is_tasks_changed_never_index_changed()
 {
    let (root, ids) = tasks_proposed("do");
    let (mut core, revision) = tasks_core(&root);
    let likes = id_of(&ids, "likes:likes");
    let follows = id_of(&ids, "follows:follows");
    let rename = id_of(&ids, "rename:rename");
    core.request("vnoc/tasksTurn", Value::Null).unwrap();
    // a refusal: leaving out a task that is not under the one approved. Every reason, the command's own text, and nothing written
    let before = tasks::snapshot(&root);
    let refused = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "approve", "id": likes, "without": [follows] }),
        )
        .unwrap();
    assert_eq!(refused["ok"], false);
    assert!(
        refused["text"].as_str().unwrap().contains("is not under"),
        "{refused}"
    );
    assert!(
        refused["refusals"][0]["fix"]
            .as_str()
            .unwrap()
            .contains("vnoc task list"),
        "{refused}"
    );
    assert_eq!(tasks::snapshot(&root), before, "a refusal writes nothing");
    // leaving out `1.1 Store likes` is refused with the need that names it
    let store = id_of(&ids, "likes:store");
    let refused = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "approve", "id": likes, "without": [store] }),
        )
        .unwrap();
    assert_eq!(refused["ok"], false);
    assert!(
        refused["text"].as_str().unwrap().contains("save_like"),
        "{refused}"
    );
    assert_eq!(tasks::snapshot(&root), before);
    // leaving out `1.2 Show them` approves the rest
    let show = id_of(&ids, "likes:show");
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "approve-without", "id": likes, "without": [show] }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    assert!(
        done["text"]
            .as_str()
            .unwrap()
            .starts_with("approved: Add likes"),
        "{done}"
    );
    assert_eq!(stored_state(&root, id_of(&ids, "likes:like")), "todo");
    assert_eq!(stored_state(&root, show), "dropped");
    // by you: the log says so
    let log = std::fs::read_to_string(tasks::task_dir(&root, likes).join("log.jsonl")).unwrap();
    assert!(log.contains("\"by\":\"you\""), "{log}");
    core.wait_for_tasks_rev(store_rev(&root));
    let turn = core.request("vnoc/tasksTurn", Value::Null).unwrap();
    assert_eq!(turn["count"], 2, "likes left Your turn");
    // the rename: one click
    let done = core
        .request("vnoc/tasksDo", json!({ "verb": "approve", "id": rename }))
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    core.wait_for_tasks_rev(store_rev(&root));
    assert_eq!(
        core.request("vnoc/tasksTurn", Value::Null).unwrap()["count"],
        1
    );
    // a send-back with its line: it stays proposed, and its panel has the line
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "send-back", "id": follows, "line": "only the posts of users one follows" }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    assert_eq!(stored_state(&root, follows), "proposed");
    let panel = core.request("vnoc/task", json!({ "id": follows })).unwrap();
    let sent = &panel["task"]["sections"]["sent_back"];
    assert_eq!(sent["text"], "only the posts of users one follows");
    assert_eq!(sent["by"], "you");
    // a send-back with no line is refused
    let refused = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "send-back", "id": follows, "line": " " }),
        )
        .unwrap();
    assert_eq!(refused["ok"], false);
    // a drop with its why: the row goes and the parent counts it
    let like = id_of(&ids, "likes:like");
    tasks::set_claim(&root, like, "claude-B");
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "drop", "id": like, "line": "not needed" }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    assert!(
        done["text"].as_str().unwrap().contains("claude-B held"),
        "{done}"
    );
    assert_eq!(stored_state(&root, like), "dropped");
    // a delete of a proposed task: it is in the trash, and `vnoc task restore` in a terminal brings it back. It was held: the button's answer says by whom
    tasks::set_claim(&root, follows, "claude-A");
    let done = core
        .request("vnoc/tasksDo", json!({ "verb": "delete", "id": follows }))
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    let said = done["text"].as_str().unwrap();
    assert!(
        said.contains("claude-A held") && said.contains("Follow users: let go"),
        "{said}"
    );
    let entry = done["text"]
        .as_str()
        .unwrap()
        .split("vnoc task restore ")
        .nth(1)
        .unwrap()
        .lines()
        .next()
        .unwrap()
        .trim()
        .to_string();
    core.wait_for_tasks_rev(store_rev(&root));
    let list = vnoc_task(&root, &["list"], "", None);
    assert!(!String::from_utf8_lossy(&list.stdout).contains("Follow users"));
    let out = vnoc_task(&root, &["restore", &entry], "", None);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    core.wait_for_tasks_rev(store_rev(&root));
    assert_eq!(
        core.request("vnoc/tasksTurn", Value::Null).unwrap()["count"],
        1
    );
    // a plan of one task, made by an agent with `add` under the project's task: it is the top of what is proposed, and it is approved
    let out = vnoc_task(
        &root,
        &[
            "add",
            "Count the likes of a post",
            "--under",
            id_of(&ids, "miniblog:miniblog"),
            "--changes",
            "blog/text.py::clean_text",
            "--description",
            "strip the tags before the count of likes is shown",
            "--json",
        ],
        "",
        Some("session-b"),
    );
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout)
    );
    let added: Value = serde_json::from_slice(&out.stdout).unwrap();
    let one = added["answer"]["tasks"][0]["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(stored_state(&root, &one), "proposed");
    core.wait_for_tasks_rev(store_rev(&root));
    let done = core
        .request("vnoc/tasksDo", json!({ "verb": "approve", "id": one }))
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    assert_eq!(stored_state(&root, &one), "todo");
    // a verb that is not one a button sends
    let refused = core
        .request("vnoc/tasksDo", json!({ "verb": "pass", "id": like }))
        .unwrap();
    assert_eq!(refused["ok"], false);
    // a task is never the index changing
    assert_eq!(
        core.request("vnoc/structure", Value::Null).unwrap()["revision"]
            .as_u64()
            .unwrap(),
        revision
    );
    assert_eq!(core.saw("vnoc/indexChanged"), 0);
    core.finish();
}

#[test]
fn a_proposal_has_accept_and_refuse_on_its_row_and_each_button_is_the_answer_by_you() {
    let (root, ids) = tasks_proposed("answer");
    let (mut core, _) = tasks_core(&root);
    let likes = id_of(&ids, "likes:likes");
    let save = id_of(&ids, "likes:save");
    core.request("vnoc/tasksTurn", Value::Null).unwrap();
    let done = core
        .request("vnoc/tasksDo", json!({ "verb": "approve", "id": likes }))
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    // an agent takes the unit and proposes new words for a task in it
    let agent = |args: &[&str]| {
        let out = vnoc_task(&root, args, "", Some("session-b"));
        assert!(
            out.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    };
    agent(&["take", likes]);
    agent(&["edit", save, "--title", "Keep likes"]);
    core.wait_for_tasks_rev(store_rev(&root));
    let row = |core: &mut Core| {
        core.request("vnoc/tasksTurn", Value::Null).unwrap()["rows"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["kind"] == "proposal")
            .cloned()
    };
    let proposed = row(&mut core).expect("a row");
    assert!(
        proposed["about"]
            .as_str()
            .unwrap()
            .starts_with("a proposal · claude-"),
        "{proposed}"
    );
    let words = proposed["words"][0].as_str().unwrap();
    assert!(
        words.starts_with("title ") && words.ends_with("→ \"Keep likes\""),
        "{words}"
    );
    assert_eq!(
        verbs_of(&proposed["buttons"]),
        ["accept-replanned", "refuse-replanned"]
    );
    assert_eq!(proposed["buttons"][1]["ask"]["kind"], "line");
    let before = std::fs::read_to_string(tasks::task_dir(&root, save).join("task.toml")).unwrap();

    // a no with no line is refused; with one, the row is gone and nothing changed
    let refused = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "refuse-replanned", "id": save, "line": " " }),
        )
        .unwrap();
    assert_eq!(refused["ok"], false, "{refused}");
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "refuse-replanned", "id": save, "line": "the old name says more" }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    assert!(
        done["text"].as_str().unwrap().contains("nothing changed"),
        "{done}"
    );
    assert_eq!(row(&mut core), None);
    assert_eq!(
        before,
        std::fs::read_to_string(tasks::task_dir(&root, save).join("task.toml")).unwrap()
    );

    agent(&["edit", save, "--title", "Keep likes"]);
    core.wait_for_tasks_rev(store_rev(&root));
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "accept-replanned", "id": save }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    assert_eq!(row(&mut core), None);
    let after = std::fs::read_to_string(tasks::task_dir(&root, save).join("task.toml")).unwrap();
    assert!(after.contains("title = \"Keep likes\""), "{after}");
    core.finish();
}

/// The row of the tree that has this id.
fn row_of<'a>(tree: &'a Value, id: &str) -> &'a Value {
    tree["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == id)
        .unwrap_or_else(|| panic!("no row {id}"))
}

/// The row of the tree whose line is this.
fn row_named<'a>(tree: &'a Value, line: &str) -> &'a Value {
    tree["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["line"] == line)
        .unwrap_or_else(|| panic!("no row {line}"))
}

fn tree_now(core: &mut Core) -> Value {
    core.request("vnoc/tasks", Value::Null).unwrap()
}

#[test]
fn a_leaf_or_a_part_added_on_screen_is_a_row_in_the_state_add_gives_it_and_a_leaf_takes_no_child_and_a_refusal_writes_nothing()
 {
    let (root, ids) = tasks_proposed("add");
    let (mut core, revision) = tasks_core(&root);
    let store = id_of(&ids, "likes:store");
    let show = id_of(&ids, "likes:show");
    let like = id_of(&ids, "likes:like");
    // what each row allows is the core's: a part takes a child, a leaf writes and does not
    let tree = tree_now(&mut core);
    assert_eq!(row_of(&tree, store)["allows"]["add"], true);
    assert_eq!(
        row_of(&tree, store)["allows"]["why"],
        false,
        "a part reads nothing: it has no why to edit"
    );
    assert_eq!(
        row_of(&tree, store)["allows"]["description"],
        true,
        "a part has a description"
    );
    assert_eq!(row_of(&tree, like)["allows"]["add"], false);
    assert_eq!(
        row_of(&tree, like)["allows"]["description"],
        true,
        "a leaf has a description"
    );
    assert_eq!(
        row_of(&tree, like)["allows"]["why"],
        true,
        "a leaf that reads a node has its why to edit"
    );
    assert_eq!(row_of(&tree, like)["allows"]["moves"], true);
    // a leaf with its description, under `1.1`: by you, so the state `add` gives it
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "add", "id": store, "role": "creates", "node": "blog/store/likes.py::unlike",
                    "node_kind": "function", "description": "undo a like: take a user's mark off a post" }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    assert!(
        done["text"].as_str().unwrap().starts_with("planned: "),
        "{done}"
    );
    core.wait_for_tasks_rev(store_rev(&root));
    let tree = tree_now(&mut core);
    let unlike = row_named(&tree, "unlike");
    assert_eq!(unlike["parent"], store);
    assert_eq!(unlike["number"], "1.1.4");
    let unlike_id = unlike["id"].as_str().unwrap().to_string();
    assert_eq!(
        stored_state(&root, &unlike_id),
        "todo",
        "your plan is your approval (model/01 §2)"
    );
    let log =
        std::fs::read_to_string(tasks::task_dir(&root, &unlike_id).join("log.jsonl")).unwrap();
    assert!(log.contains("\"by\":\"you\""), "{log}");
    // a part with a title only is added the same way: a draft
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "add", "id": show, "title": "Rate limits" }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    core.wait_for_tasks_rev(store_rev(&root));
    let tree = tree_now(&mut core);
    let part = row_named(&tree, "Rate limits");
    assert_eq!(
        (part["parent"].clone(), part["mark"].clone()),
        (json!(show), json!("◌"))
    );
    assert_eq!(stored_state(&root, part["id"].as_str().unwrap()), "draft");
    // a description left empty: refused with the rule, and nothing is written
    let before = tasks::snapshot(&root);
    let refused = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "add", "id": store, "role": "creates", "node": "blog/store/likes.py::unlike_all",
                    "node_kind": "function", "description": "" }),
        )
        .unwrap();
    assert_eq!(refused["ok"], false);
    assert!(
        refused["text"]
            .as_str()
            .unwrap()
            .contains("the description: it is empty"),
        "{refused}"
    );
    assert_eq!(tasks::snapshot(&root), before, "a refusal writes nothing");
    // nothing hangs on a leaf: the rule of `agents/02` §4, with the part to use
    let refused = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "add", "id": like, "title": "a child" }),
        )
        .unwrap();
    assert_eq!(refused["ok"], false);
    assert!(
        refused["text"].as_str().unwrap().contains("is a leaf"),
        "{refused}"
    );
    assert_eq!(tasks::snapshot(&root), before);
    // a task is never the index changing
    assert_eq!(
        core.request("vnoc/structure", Value::Null).unwrap()["revision"]
            .as_u64()
            .unwrap(),
        revision
    );
    assert_eq!(core.saw("vnoc/indexChanged"), 0);
    core.finish();
}

/// A task with a removal after the leaves that name the node it removes, planned by you under the project's task.
const RETIRE: &str = r#"
[[task]]
key = "retire"
title = "Retire rank_posts"
under = "TOP"

[[task]]
key = "feed"
under = "retire"
changes = "blog/feed.py::build_feed"
description = "build the feed without ranking by length"

[[task]]
key = "file"
under = "retire"
changes = "tests/test_feed.py"
description = "the test file stops importing rank_posts"

[[task]]
key = "test"
under = "retire"
changes = "tests/test_feed.py::test_rank_posts"
description = "the test stops calling rank_posts"

[[task]]
key = "removal"
under = "retire"
removes = "blog/feed.py::rank_posts"
description = "nothing ranks posts by length any more"
"#;

#[test]
fn a_title_a_description_the_why_of_a_read_and_a_plan_edited_on_screen_are_logged_by_you_and_a_move_renumbers_and_a_removal_moved_before_its_callers_is_not_refused()
 {
    let (root, ids) = tasks_proposed("edit");
    let (mut core, _) = tasks_core(&root);
    let (likes, show, like) = (
        id_of(&ids, "likes:likes"),
        id_of(&ids, "likes:show"),
        id_of(&ids, "likes:like"),
    );
    let (save, count) = (id_of(&ids, "likes:save"), id_of(&ids, "likes:count"));
    let store = id_of(&ids, "likes:store");
    // the editor has been given the tree: from then on it is told when the store moves
    tree_now(&mut core);
    // the title of `1.2` is the row's new line
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "edit", "id": show, "title": "Show the counts" }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    core.wait_for_tasks_rev(store_rev(&root));
    assert_eq!(
        row_of(&tree_now(&mut core), show)["line"],
        "Show the counts"
    );
    // a leaf with none of its own has its part's, said from above: editing it gives the leaf its own
    let panel = core.request("vnoc/task", json!({ "id": like })).unwrap();
    assert_eq!(
        panel["task"]["sections"]["description"],
        "where a like lives, and how it is counted"
    );
    assert_eq!(
        panel["task"]["sections"]["description_from"]["id"], store,
        "from the part above it"
    );
    assert_eq!(
        panel["task"]["row"]["description_from"]["title"], "Store likes",
        "the row has it too"
    );
    let description = "one user's one mark on one post, kept once";
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "edit", "id": like, "description": description }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    let panel = core.request("vnoc/task", json!({ "id": like })).unwrap();
    assert_eq!(panel["task"]["sections"]["description"], description);
    assert!(panel["task"]["sections"]["description_from"].is_null());
    assert_eq!(panel["task"]["sections"]["write"][0]["role"], "creates");
    assert!(
        panel["task"]["sections"]["write"][0]["why"].is_null(),
        "a write has no why"
    );
    // the why of a read is edited on its touch
    let why = "a like points at a post by its id, and keeps nothing else of it";
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "edit", "id": like, "why": why, "touch": "blog/models/post.py::Post" }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    let panel = core.request("vnoc/task", json!({ "id": like })).unwrap();
    assert_eq!(panel["task"]["sections"]["reads"][0]["why"], why);
    assert_eq!(panel["task"]["sections"]["reads"][0]["role"], "reads");
    // a why on the write is refused: it is no read, and nothing is said of a key that is gone
    let before = tasks::snapshot(&root);
    let refused = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "edit", "id": like, "why": "a why a write does not have", "touch": "blog/models/like.py::Like" }),
        )
        .unwrap();
    assert_eq!(refused["ok"], false);
    assert!(
        refused["text"].as_str().unwrap().contains("is not a read"),
        "{refused}"
    );
    // a why with no touch to say whose it is: refused too, with the command that works
    let refused = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "edit", "id": show, "why": "a why for a part" }),
        )
        .unwrap();
    assert_eq!(refused["ok"], false);
    assert!(
        refused["text"].as_str().unwrap().contains("--touch"),
        "{refused}"
    );
    assert_eq!(tasks::snapshot(&root), before);
    // the plan.md of likes, written as a document: the panel's DOCUMENTS has it among its own, after the lines and the page (it has no line), and its log has the record
    let text = "People can like a post.\n\nA like is kept once per user.\n";
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "edit", "id": likes, "doc": "plan.md", "text": text }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    let panel = core.request("vnoc/task", json!({ "id": likes })).unwrap();
    let plan = panel["task"]["sections"]["documents"]["docs"].as_array().unwrap().iter().find(|d| d["at"] == "plan.md").unwrap();
    assert_eq!((plan["kind"].as_str(), plan["text"].as_str(), plan["doc"].as_str()), (Some("file"), Some(text), Some("plan.md")));
    assert!(panel["task"]["brief"]["documents"]["files"].as_array().unwrap().iter().any(|f| f["file"] == "plan.md"));
    let entry = panel["task"]["log"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    assert_eq!(
        (entry["by"].clone(), entry["kind"].clone()),
        (json!("you"), json!("note"))
    );
    assert_eq!(entry["text"], "edited plan.md");
    // a page for people (`.html`), written the same way: the panel says it is one, and has its words for the tab that opens it; the brief names it and never has them
    let page = "<p>the path of a like</p><script>document.title = 'x'</script>";
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "edit", "id": likes, "doc": "map.html", "text": page, "always": true }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    let panel = core.request("vnoc/task", json!({ "id": likes })).unwrap();
    let files = panel["task"]["sections"]["documents"]["docs"].as_array().unwrap();
    let map = files.iter().find(|f| f["at"] == "map.html").unwrap_or_else(|| panic!("{files:?}"));
    assert_eq!((map["page"].as_bool(), map["text"].as_str(), map["always"].as_bool()), (Some(true), Some(page), Some(true)), "{map}");
    assert!(files.iter().filter(|f| f["at"] != "map.html" && f["at"] != "likes-flow.html").all(|f| f["page"] == false), "{files:?}");
    assert!(!panel["task"]["agent_brief"].as_str().unwrap().contains("document.title"), "the brief never has a page's words");
    // a leaf under it has the page named in its panel's links, as a page, with Open's task: the one it is from
    let leaf = core.request("vnoc/task", json!({ "id": count })).unwrap();
    let file = leaf["task"]["sections"]["documents"]["docs"].as_array().unwrap().iter().find(|l| l["at"] == "map.html");
    let from = file.map(|f| f["from"]["id"].clone()).unwrap_or_else(|| panic!("{leaf}"));
    assert_eq!(from, json!(likes), "a page marked always reaches the leaf, from the task it is of");
    assert!(!leaf["task"]["agent_brief"].as_str().unwrap().contains("document.title"));
    // `1.1.3` before `1.1.2`: the numbers follow
    let tree = tree_now(&mut core);
    assert_eq!(
        (
            row_of(&tree, save)["number"].clone(),
            row_of(&tree, count)["number"].clone()
        ),
        (json!("1.1.2"), json!("1.1.3"))
    );
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "move", "id": count, "before": save }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    core.wait_for_tasks_rev(store_rev(&root));
    let tree = tree_now(&mut core);
    assert_eq!(
        (
            row_of(&tree, count)["number"].clone(),
            row_of(&tree, save)["number"].clone()
        ),
        (json!("1.1.2"), json!("1.1.3"))
    );
    // a leaf cannot go under a leaf, and a task cannot go under what hangs on it: refused with the reason
    for (id, under) in [(show, like), (id_of(&ids, "likes:store"), count)] {
        let refused = core
            .request(
                "vnoc/tasksDo",
                json!({ "verb": "move", "id": id, "under": under }),
            )
            .unwrap();
        assert_eq!(refused["ok"], false, "{refused}");
    }
    // a removal is a write like any other: placed before the leaves that name its node, it is moved, and nothing is refused
    let top = id_of(&ids, "miniblog:miniblog");
    let out = vnoc_task(
        &root,
        &["plan", "--file", "-", "--json"],
        &RETIRE.replace("TOP", top),
        None,
    );
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout)
    );
    let planned: Value = serde_json::from_slice(&out.stdout).unwrap();
    let find = |n: usize| {
        planned["answer"]["tasks"][n]["id"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let (test, removal) = (find(3), find(4));
    core.wait_for_tasks_rev(store_rev(&root));
    let moved = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "move", "id": removal, "before": test }),
        )
        .unwrap();
    assert_eq!(moved["ok"], true, "{moved}");
    assert_eq!(core.saw("vnoc/indexChanged"), 0);
    core.finish();
}

#[test]
fn a_deleted_unit_is_listed_in_the_trash_newest_first_and_restored_with_its_rows_and_a_read_of_the_trash_writes_nothing()
 {
    let (root, ids) = tasks_proposed("restore");
    let (mut core, _) = tasks_core(&root);
    let (follows, rename) = (id_of(&ids, "follows:follows"), id_of(&ids, "rename:rename"));
    tree_now(&mut core);
    let empty = core.request("vnoc/tasksTrash", Value::Null).unwrap();
    assert_eq!(
        (empty["store"].clone(), empty["message"].clone()),
        (json!(true), json!("the trash is empty"))
    );
    for unit in [follows, rename] {
        let done = core
            .request("vnoc/tasksDo", json!({ "verb": "delete", "id": unit }))
            .unwrap();
        assert_eq!(done["ok"], true, "{done}");
        // the entry's name has the second it went: two deletes in one second would be refused
        std::thread::sleep(std::time::Duration::from_millis(1100));
    }
    core.wait_for_tasks_rev(store_rev(&root));
    let before = tasks::snapshot(&root);
    let trash = core.request("vnoc/tasksTrash", Value::Null).unwrap();
    assert_eq!(tasks::snapshot(&root), before, "a read writes nothing");
    let rows = trash["rows"].as_array().unwrap();
    assert_eq!(
        rows.iter()
            .map(|r| r["line"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["Rename Post.body to text", "Follow users"],
        "newest first"
    );
    assert_eq!(
        (rows[1]["tasks"].clone(), rows[1]["id"].clone()),
        (json!(4), json!(follows))
    );
    assert_eq!(rows[1]["when"], "just now", "{trash}");
    // restored from the menu: its rows are back
    let entry = rows[1]["entry"].as_str().unwrap().to_string();
    let done = core
        .request("vnoc/tasksDo", json!({ "verb": "restore", "id": entry }))
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    assert!(
        done["text"]
            .as_str()
            .unwrap()
            .starts_with("restored: Follow users"),
        "{done}"
    );
    core.wait_for_tasks_rev(store_rev(&root));
    let tree = tree_now(&mut core);
    assert_eq!(row_of(&tree, follows)["line"], "Follow users");
    assert!(
        tree_lines(&tree).iter().any(|l| l.contains("build_feed")),
        "its leaves came with it"
    );
    // once back it is no entry: a second restore is refused with what the trash holds, and writes nothing
    let before = tasks::snapshot(&root);
    let refused = core
        .request("vnoc/tasksDo", json!({ "verb": "restore", "id": entry }))
        .unwrap();
    assert_eq!(refused["ok"], false);
    assert!(
        refused["refusals"][0]["fix"]
            .as_str()
            .unwrap()
            .contains("in the trash"),
        "{refused}"
    );
    assert_eq!(tasks::snapshot(&root), before);
    assert_eq!(
        core.request("vnoc/tasksTrash", Value::Null).unwrap()["rows"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(core.saw("vnoc/indexChanged"), 0);
    core.finish();
}

#[test]
fn your_turn_with_no_store_is_no_row_and_a_verb_with_no_store_is_refused_and_neither_makes_a_folder()
 {
    let root = tasks_project("turn-none");
    let (mut core, _) = tasks_core(&root);
    let turn = core.request("vnoc/tasksTurn", Value::Null).unwrap();
    assert_eq!(
        (turn["store"].clone(), turn["count"].clone()),
        (json!(false), json!(0))
    );
    assert!(turn["rows"].as_array().unwrap().is_empty());
    assert!(turn["message"].as_str().unwrap().contains("vnoc task plan"));
    let refused = core
        .request("vnoc/tasksDo", json!({ "verb": "approve", "id": "abcd" }))
        .unwrap();
    assert_eq!(refused["ok"], false);
    assert!(
        refused["text"]
            .as_str()
            .unwrap()
            .contains("no store of tasks"),
        "{refused}"
    );
    assert!(!tasks::store_dir(&root).exists(), "neither made a folder");
    // a plan with nothing waiting for you says so in words
    let ids = plan_miniblog(&root);
    core.wait_for_tasks_rev(store_rev(&root));
    let turn = core.request("vnoc/tasksTurn", Value::Null).unwrap();
    assert_eq!(turn["count"], 2, "follows and rename");
    for unit in ["follows:follows", "rename:rename"] {
        let done = core
            .request(
                "vnoc/tasksDo",
                json!({ "verb": "approve", "id": id_of(&ids, unit) }),
            )
            .unwrap();
        assert_eq!(done["ok"], true, "{done}");
    }
    core.wait_for_tasks_rev(store_rev(&root));
    let turn = core.request("vnoc/tasksTurn", Value::Null).unwrap();
    assert_eq!(
        (turn["count"].clone(), turn["message"].clone()),
        (json!(0), json!("nothing waits for you"))
    );
    core.finish();
}

// ---------------------------------------------------------------------------------------------------------------------------------- the List (TK33b)

/// A core on the project with its first build done, a day fixed, and the poll slow (a List test does not wait for a change).
fn list_core(root: &Path, today: &str) -> Core {
    let mut core = Core::start_with_env(
        Some(driver_path()),
        root,
        &[("VNOC_TASKS_POLL_MS", "100"), ("VNOC_TODAY", today), ("VNOC_NOW", TASKS_NOW)],
    );
    core.request("vnoc/structure", Value::Null).unwrap();
    core.wait_for("vnoc/indexChanged");
    core
}

/// The rows of a List as a page reads them: `number line`, with the depth as two spaces each.
fn list_lines(view: &Value) -> Vec<String> {
    view["groups"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|g| g["rows"].as_array().unwrap().iter())
        .map(|r| {
            format!(
                "{}{} {}",
                "  ".repeat(r["depth"].as_u64().unwrap() as usize),
                r["number"].as_str().unwrap_or(""),
                r["line"].as_str().unwrap()
            )
        })
        .collect()
}

fn list_rows(view: &Value) -> Vec<&Value> {
    view["groups"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|g| g["rows"].as_array().unwrap().iter())
        .collect()
}

fn list_row<'a>(view: &'a Value, number: &str) -> &'a Value {
    list_rows(view)
        .into_iter()
        .find(|r| r["number"] == number)
        .unwrap_or_else(|| panic!("no row {number} in {:?}", list_lines(view)))
}

fn list_numbers(view: &Value) -> Vec<String> {
    list_rows(view)
        .iter()
        .map(|r| r["number"].as_str().unwrap_or("").to_string())
        .collect()
}

#[test]
fn the_list_at_all_tasks_has_every_task_of_the_three_units_in_the_plans_order_and_focus_goes_in_one_level()
 {
    let (root, ids) = tasks_planned("list-all");
    let mut core = list_core(&root, "2026-12-15");
    let tree = core.request("vnoc/tasks", Value::Null).unwrap();
    let view = core.request("vnoc/tasksList", json!({})).unwrap();
    assert_eq!(view["store"], true);
    assert_eq!(view["focus"], Value::Null);
    assert_eq!(view["crumbs"], json!([]));
    assert_eq!(
        view["project"], "Miniblog",
        "the head at the top says the top task's title"
    );
    // every task the tree has, in its order, each at its depth
    let as_tree: Vec<String> = tree["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            format!(
                "{}{} {}",
                "  ".repeat(r["depth"].as_u64().unwrap() as usize),
                r["number"].as_str().unwrap_or(""),
                r["line"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(list_lines(&view), as_tree);
    assert_eq!(view["total"].as_u64().unwrap() as usize, as_tree.len());
    assert_eq!(
        view["summary"], "14 leaves · 1 doing · 1 review · 2 ready · 2 waiting · 8 proposed",
        "{}",
        view["summary"]
    );
    // a row is TK38's row, with more columns
    let save = list_row(&view, "1.1.2");
    assert_eq!(save["line"], "save_like");
    assert_eq!(save["role"], "+");
    assert_eq!(save["size"]["text"], "blog/store");
    assert_eq!(save["state"], "doing");
    assert_eq!(save["allows"]["description"], true);
    assert_eq!(
        save["allows"]["why"], true,
        "save_like reads Like: its why is editable"
    );
    let tops: Vec<&str> = list_rows(&view)
        .iter()
        .filter(|r| r["depth"] == 0)
        .map(|r| r["line"].as_str().unwrap())
        .collect();
    assert_eq!(
        tops,
        ["Add likes", "Follow users", "Rename Post.body to text"]
    );

    // focused on likes: only its tasks, one level down, and the way from the top
    let likes = id_of(&ids, "likes:likes");
    let focused = core
        .request("vnoc/tasksList", json!({ "focus": likes }))
        .unwrap();
    assert_eq!(focused["focus"], likes);
    let crumbs: Vec<&str> = focused["crumbs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["text"].as_str().unwrap())
        .collect();
    assert_eq!(crumbs.join(" › "), "Miniblog › 1 Add likes");
    assert_eq!(focused["crumbs"][0]["project"], true);
    assert_eq!(focused["crumbs"][1]["project"], false);
    let numbers = list_numbers(&focused);
    assert!(numbers.iter().all(|n| n.starts_with("1.")), "{numbers:?}");
    assert!(
        !numbers.contains(&"1".to_string()),
        "the focus is the head of the page, not a row"
    );
    assert_eq!(
        list_rows(&focused)[0]["depth"],
        0,
        "depth is from the focus"
    );
    assert_eq!(
        focused["summary"], "6 leaves · 1 doing · 1 review · 2 ready · 2 waiting",
        "{}",
        focused["summary"]
    );
    // a part: its leaves
    let store_part = id_of(&ids, "likes:store");
    let part = core
        .request("vnoc/tasksList", json!({ "focus": store_part }))
        .unwrap();
    assert_eq!(
        list_numbers(&part)
            .iter()
            .filter(|n| n.matches('.').count() == 2)
            .count(),
        list_rows(&part).len()
    );
    // a task that is not there any more: the list is at All tasks, and says the focus is gone
    let gone = core
        .request("vnoc/tasksList", json!({ "focus": "zzzz" }))
        .unwrap();
    assert_eq!(gone["focus"], Value::Null);
    assert_eq!(gone["focus_gone"], "zzzz");
    assert_eq!(list_lines(&gone), as_tree);
    // a word that is not one of the ways is refused with the ways there are
    let refused = core.request("vnoc/tasksList", json!({ "group": "colour" }));
    assert!(refused.is_err(), "{refused:?}");
    core.finish();
}

#[test]
fn show_leaves_is_the_fourteen_leaves_and_no_part_and_a_group_by_file_holds_what_is_written_in_it()
{
    let (root, ids) = tasks_planned("list-leaves");
    let mut core = list_core(&root, "2026-12-15");
    let leaves = core
        .request("vnoc/tasksList", json!({ "show": "leaves" }))
        .unwrap();
    let rows = list_rows(&leaves);
    assert_eq!(rows.len(), 14, "{:?}", list_lines(&leaves));
    assert!(rows.iter().all(|r| r["kind"] == "leaf" && r["depth"] == 0));
    // grouped by the node's file
    let by_file = core
        .request("vnoc/tasksList", json!({ "group": "file" }))
        .unwrap();
    let group = by_file["groups"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["key"] == "blog/store/likes.py")
        .expect("a group for blog/store/likes.py");
    let held: Vec<String> = group["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            format!(
                "{} {}",
                r["number"].as_str().unwrap(),
                r["line"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(
        group["count"], 2,
        "no task creates the file: its leaves are the two that write into it"
    );
    assert!(
        held.iter().any(|h| h.ends_with("save_like"))
            && held.iter().any(|h| h.ends_with("count_likes")),
        "{held:?}"
    );
    // every leaf is in exactly one group, the heads say how many, and the groups are in the order of their files
    let total: u64 = by_file["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["count"].as_u64().unwrap())
        .sum();
    assert_eq!(total, 14);
    let keys: Vec<&str> = by_file["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["key"].as_str().unwrap())
        .collect();
    let mut sorted = keys.clone();
    sorted.sort();
    assert_eq!(keys, sorted);
    // by state: what needs a look first
    let by_state = core
        .request("vnoc/tasksList", json!({ "group": "state" }))
        .unwrap();
    let titles: Vec<&str> = by_state["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles.first(), Some(&"review"), "{titles:?}");
    assert_eq!(titles.last(), Some(&"proposed"), "{titles:?}");
    // by who: a claim names who, the others are nobody's
    let by_who = core
        .request("vnoc/tasksList", json!({ "group": "who" }))
        .unwrap();
    let who: Vec<&str> = by_who["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["title"].as_str().unwrap())
        .collect();
    assert_eq!(who.last(), Some(&"nobody"), "{who:?}");
    // by kind: the task's word, and its leaves with it
    let by_kind = core
        .request("vnoc/tasksList", json!({ "group": "kind" }))
        .unwrap();
    assert_eq!(
        by_kind["groups"][0]["title"], "feature",
        "{}",
        by_kind["groups"]
    );
    let _ = ids;
    core.finish();
}

#[test]
fn search_keeps_what_it_finds_and_the_tasks_above_it_and_sort_goes_inside_each_parent() {
    let (root, ids) = tasks_planned("list-search");
    let mut core = list_core(&root, "2026-12-15");
    let found = core
        .request("vnoc/tasksList", json!({ "search": "count" }))
        .unwrap();
    let numbers = list_numbers(&found);
    assert!(numbers.contains(&"1.1.3".to_string()), "{numbers:?}");
    // its parents are kept, and are not themselves a find
    assert!(numbers.contains(&"1.1".to_string()) && numbers.contains(&"1".to_string()));
    assert_eq!(list_row(&found, "1.1")["matched"], false);
    assert_eq!(list_row(&found, "1.1.3")["matched"], true);
    assert!(
        !list_rows(&found).iter().any(|r| r["line"] == "build_feed"),
        "{:?}",
        list_lines(&found)
    );
    assert!(found["found"].as_u64().unwrap() < found["total"].as_u64().unwrap());
    // a number finds the task and what is under it; an id finds the task
    let by_number = core
        .request("vnoc/tasksList", json!({ "search": "1.1" }))
        .unwrap();
    assert!(list_numbers(&by_number).contains(&"1.1.2".to_string()));
    let by_id = core
        .request(
            "vnoc/tasksList",
            json!({ "search": id_of(&ids, "likes:save") }),
        )
        .unwrap();
    assert_eq!(by_id["found"], 1);
    // a search for nothing is no row, and says so by its count
    let none = core
        .request("vnoc/tasksList", json!({ "search": "qqqqq" }))
        .unwrap();
    assert_eq!(
        (none["found"].clone(), list_rows(&none).len()),
        (json!(0), 0)
    );

    // sorted by number, descending, inside each parent: the tasks, and each task's parts, and each part's leaves, the last first
    let plain = core.request("vnoc/tasksList", json!({})).unwrap();
    let down = core
        .request(
            "vnoc/tasksList",
            json!({ "sort": { "by": "number", "desc": true } }),
        )
        .unwrap();
    let units = |v: &Value| -> Vec<String> {
        list_rows(v)
            .iter()
            .filter(|r| r["depth"] == 0)
            .map(|r| r["number"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(units(&plain), ["1", "2", "3"]);
    assert_eq!(units(&down), ["3", "2", "1"]);
    let likes_parts = |v: &Value| -> Vec<String> {
        list_rows(v)
            .iter()
            .filter(|r| r["depth"] == 1 && r["number"].as_str().unwrap().starts_with("1."))
            .map(|r| r["number"].as_str().unwrap().to_string())
            .collect()
    };
    let mut reversed = likes_parts(&plain);
    reversed.reverse();
    assert_eq!(likes_parts(&down), reversed);
    // a row still sits under its own parent: depth first
    let lines = list_lines(&down);
    let at = |text: &str| lines.iter().position(|l| l.trim() == text).unwrap();
    assert!(
        at("3 Rename Post.body to text") < at("2 Follow users")
            && at("2 Follow users") < at("1 Add likes"),
        "{lines:?}"
    );
    // sorted by task: the titles, a to z; flat over all
    let by_task = core
        .request(
            "vnoc/tasksList",
            json!({ "show": "leaves", "sort": { "by": "task" } }),
        )
        .unwrap();
    let names: Vec<String> = list_rows(&by_task)
        .iter()
        .map(|r| r["line"].as_str().unwrap().to_lowercase())
        .collect();
    let mut sorted = names.clone();
    sorted.sort();
    assert_eq!(names, sorted);
    core.finish();
}

#[test]
fn a_units_size_counts_its_distinct_nodes_once_and_a_date_is_shown_where_it_is_written_and_below_it_only_when_late()
 {
    let (root, ids) = tasks_planned("list-due");
    let likes = id_of(&ids, "likes:likes").to_string();
    // a date, by you, on the task: written as `edit --due` writes it
    let out = vnoc_task(&root, &["edit", &likes, "--due", "2026-12-20"], "", None);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut core = list_core(&root, "2026-12-15");
    let view = core.request("vnoc/tasksList", json!({})).unwrap();
    let unit = list_row(&view, "1");
    assert_eq!(unit["due"]["day"], "2026-12-20");
    assert_eq!(unit["due"]["short"], "20 Dec");
    assert_eq!(unit["due"]["mark"], "due soon");
    assert!(unit["due"]["from"].is_null(), "the unit carries it itself");
    let leaf = list_row(&view, "1.1.2");
    assert!(
        leaf["due"].is_null(),
        "below the unit, a date is shown only when late: {leaf}"
    );
    // the size of a task: its leaves, the distinct nodes they write, the files they are in
    let size = &unit["size"];
    assert_eq!(size["leaves"], 6);
    let nodes = size["nodes"].as_u64().unwrap();
    let files = size["files"].as_u64().unwrap();
    assert!(nodes >= 6 && files >= 3 && files <= nodes, "{size}");
    assert_eq!(size["text"], format!("{nodes} nodes · {files} files"));
    // a part's nodes are in its task's, and the task's are the union: no node twice
    let sum: u64 = ["1.1", "1.2"]
        .iter()
        .filter_map(|n| list_rows(&view).into_iter().find(|r| r["number"] == *n))
        .map(|r| r["size"]["nodes"].as_u64().unwrap())
        .sum();
    assert!(
        nodes <= sum,
        "the unit counts a node once: {nodes} of {sum}"
    );
    core.finish();
    // the same plan on the 21st: the task and its open leaves are late; a done leaf is not
    tasks::set_state(&root, id_of(&ids, "likes:like"), "done");
    let mut core = list_core(&root, "2026-12-21");
    let view = core.request("vnoc/tasksList", json!({})).unwrap();
    assert_eq!(list_row(&view, "1")["due"]["mark"], "late");
    let leaf = list_row(&view, "1.1.3");
    assert_eq!(leaf["due"]["mark"], "late", "{leaf}");
    assert_eq!(leaf["due"]["from"], "Add likes");
    assert!(
        list_row(&view, "1.1.1")["due"].is_null(),
        "a done leaf is never late: {}",
        list_row(&view, "1.1.1")
    );
    // by due: late first
    let by_due = core
        .request("vnoc/tasksList", json!({ "group": "due" }))
        .unwrap();
    let heads: Vec<&str> = by_due["groups"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| g["title"].as_str().unwrap())
        .collect();
    assert_eq!(heads.first(), Some(&"late"), "{heads:?}");
    assert_eq!(heads.last(), Some(&"none"), "{heads:?}");
    core.finish();
}

#[test]
fn the_head_says_the_top_task_and_with_several_tops_the_folder() {
    let root = tasks_project("list-head");
    let plan = "[[task]]\nkey = \"u\"\ntitle = \"Solo\"\ndescription = \"one unit, on its own\"\n\n[[task]]\nkey = \"l\"\nunder = \"u\"\ntitle = \"Make f\"\ncreates = \"blog/gen/solo.py::f\"\nnode-kind = \"function\"\ndescription = \"makes the one function the solo unit is for\"\n";
    let out = vnoc_task(&root, &["plan", "--file", "-"], plan, None);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut core = list_core(&root, "2026-12-15");
    // the only task with no parent, and tasks under it: it is the top, and the project's name is its title
    let view = core.request("vnoc/tasksList", json!({})).unwrap();
    assert!(view["top"].is_string(), "a plan of one task has it for its top");
    assert_eq!(view["project"], "Solo");
    core.finish();
    // two tasks with no parent: no top task, and the folder's name
    let other = "[[task]]\nkey = \"o\"\ntitle = \"Other\"\ndescription = \"another plan, on its own\"\n\n[[task]]\nkey = \"m\"\nunder = \"o\"\ntitle = \"Make g\"\ncreates = \"blog/gen/other.py::g\"\nnode-kind = \"function\"\ndescription = \"makes the one function the other plan is for\"\n";
    let out = vnoc_task(&root, &["plan", "--file", "-"], other, None);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut core = list_core(&root, "2026-12-15");
    let view = core.request("vnoc/tasksList", json!({})).unwrap();
    assert_eq!(view["top"], Value::Null, "two tops: no top task");
    assert_eq!(
        view["project"],
        root.file_name().unwrap().to_string_lossy().as_ref()
    );
    core.finish();
}

#[test]
fn a_date_is_said_whole_by_the_core_late_from_above_and_after_its_parents() {
    let (root, ids) = tasks_planned("list-due-words");
    let likes = id_of(&ids, "likes:likes").to_string();
    let save = id_of(&ids, "likes:save").to_string();
    for (task, day) in [(&likes, "2026-12-20"), (&save, "2026-12-30")] {
        let out = vnoc_task(&root, &["edit", task, "--due", day], "", None);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let mut core = list_core(&root, "2026-12-21");
    let view = core.request("vnoc/tasksList", json!({})).unwrap();
    let unit = &list_row(&view, "1")["due"];
    assert_eq!(unit["text"], "20 Dec · late");
    assert_eq!(unit["title"], "due 2026-12-20");
    let own = &list_row(&view, "1.1.2")["due"];
    assert_eq!(
        own["text"], "30 Dec · after Add likes (20 Dec)",
        "a child due after its parent: the core says so, whole"
    );
    assert_eq!(own["title"], "due 2026-12-30");
    let above = &list_row(&view, "1.1.3")["due"];
    assert_eq!(above["text"], "20 Dec · late");
    assert_eq!(above["title"], "due 2026-12-20, from Add likes");
    core.finish();
}

#[test]
fn asking_the_list_again_reads_no_task_file_and_a_change_of_the_store_makes_it_again() {
    let (root, ids) = tasks_planned("list-kept");
    let likes = id_of(&ids, "likes:likes");
    let (mut core, _) = tasks_core(&root);
    let first = core
        .request("vnoc/tasksList", json!({ "group": "state" }))
        .unwrap();
    // a task file changed by hand and `rev` left as it was: the answer is the one made from the files as they were
    tasks::patch_task(&root, likes, |t| {
        t.replace("title = \"Add likes\"", "title = \"Add LIKES\"")
    });
    assert_eq!(
        core.request("vnoc/tasksList", json!({ "group": "state" }))
            .unwrap(),
        first
    );
    // another ask is made from the files as they are now: the answers are kept for each ask, under the one stamp
    let other = core.request("vnoc/tasksList", json!({})).unwrap();
    assert_eq!(other["groups"][0]["rows"][0]["line"], "Add LIKES");
    // `rev` moved: the same ask is made again
    std::fs::write(
        tasks::store_dir(&root).join("rev"),
        (store_rev(&root) + 1).to_string(),
    )
    .unwrap();
    core.wait_for("vnoc/tasksChanged");
    let again = core
        .request("vnoc/tasksList", json!({ "group": "state" }))
        .unwrap();
    assert_ne!(again["rev"], first["rev"]);
    core.finish();
}

#[test]
fn the_list_of_a_folder_with_no_store_is_one_line_and_makes_no_folder() {
    let root = tasks_project("list-none");
    let (mut core, _) = tasks_core(&root);
    let view = core.request("vnoc/tasksList", json!({})).unwrap();
    assert_eq!(view["store"], false);
    assert_eq!(
        view["project"],
        root.file_name().unwrap().to_string_lossy().as_ref(),
        "with no store the head says the project's folder"
    );
    assert_eq!(view["groups"], json!([]));
    assert!(
        view["message"].as_str().unwrap().contains("no tasks yet"),
        "{view}"
    );
    assert_eq!(
        view["plan_hint"]["copy"],
        "Plan this as tasks: run `vnoc guide task` first"
    );
    assert_eq!(view["plan_hint"]["lines"].as_array().unwrap().len(), 2);
    assert!(!tasks::store_dir(&root).exists(), "a read makes no folder");
    core.finish();
}

/// A plan of ten tasks, ten parts each, ten leaves each (each part writes into a file of its own, which no task creates): about a thousand leaves, and a hundred more tasks above them.
fn thousand_tasks_plan() -> String {
    let mut text = String::from(
        "[[task]]\nkey = \"big\"\ntitle = \"Big\"\ndescription = \"a made-up plan of a thousand tasks\"\n",
    );
    for u in 0..10 {
        text += &format!(
            "\n[[task]]\nkey = \"u{u}\"\nunder = \"big\"\ntitle = \"Unit {u}\"\n"
        );
        for p in 0..10 {
            text += &format!(
                "\n[[task]]\nkey = \"u{u}p{p}\"\nunder = \"u{u}\"\ntitle = \"Part {p}\"\n"
            );
            for l in 0..10 {
                text += &format!(
                    "\n[[task]]\nkey = \"u{u}p{p}l{l}\"\nunder = \"u{u}p{p}\"\ncreates = \"blog/gen/u{u}p{p}.py::step_{u}_{p}_{l}\"\nnode-kind = \"function\"\ndescription = \"makes step {l} of part {p} of unit {u}\"\n"
                );
                // each step builds on the one before it: a chain of ten, made of what each reads
                if l > 0 {
                    text += &format!(
                        "\n[[task.reads]]\nnode = \"blog/gen/u{u}p{p}.py::step_{u}_{p}_{}\"\nwhy = \"builds on the step before it\"\n",
                        l - 1
                    );
                }
            }
        }
    }
    text
}

#[test]
fn a_plan_of_a_thousand_tasks_is_one_answer_in_the_time_a_list_may_take_and_asking_again_reads_no_task_file()
 {
    let root = tasks_project("list-1000");
    let planned = std::time::Instant::now();
    let out = vnoc_task(
        &root,
        &["plan", "--file", "-"],
        &thousand_tasks_plan(),
        None,
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    eprintln!("[measure] plan of the thousand: {:?}", planned.elapsed());
    let count = std::fs::read_dir(tasks::store_dir(&root).join("tasks"))
        .unwrap()
        .count();
    assert!(count >= 1000, "{count} tasks");
    let mut core = list_core(&root, "2026-12-15");
    let started = std::time::Instant::now();
    let first = core.request("vnoc/tasksList", json!({})).unwrap();
    let cold = started.elapsed();
    assert_eq!(
        first["total"].as_u64().unwrap() as usize,
        count - 1,
        "every task but the top one"
    );
    // a different ask is made from the store once more: the same stamp, the files read again
    let started = std::time::Instant::now();
    let grouped = core.request("vnoc/tasksList", json!({ "group": "file", "search": "step_3", "sort": { "by": "changed", "desc": true } })).unwrap();
    let another = started.elapsed();
    assert!(grouped["found"].as_u64().unwrap() > 0);
    // the same ask again: kept
    let started = std::time::Instant::now();
    let again = core.request("vnoc/tasksList", json!({})).unwrap();
    let kept = started.elapsed();
    eprintln!(
        "[measure] {count} tasks: the first answer {cold:?}, another ask {another:?}, the same ask again {kept:?}"
    );
    assert_eq!(again, first);
    // reads no task file: a task file changed by hand under the same `rev` is not seen
    let id = std::fs::read_dir(tasks::store_dir(&root).join("tasks"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .file_name()
        .to_string_lossy()
        .to_string();
    tasks::patch_task(&root, &id, |t| format!("{t}\nunknown_key = 1\n"));
    assert_eq!(core.request("vnoc/tasksList", json!({})).unwrap(), first);
    // the budget of `build/05` TK33b is for the product, a release build; a debug build is several times slower, and only guards against a plan that takes seconds
    let budget = if cfg!(debug_assertions) {
        std::time::Duration::from_secs(5)
    } else {
        std::time::Duration::from_millis(200)
    };
    assert!(
        cold < budget,
        "[measure] one answer for {count} tasks took {cold:?}; the budget is {budget:?}"
    );
    core.finish();
}

#[test]
fn a_deleted_giver_is_said_in_every_view_and_none_of_them_fails() {
    let (root, ids) = tasks_planned("deleted-views");
    let count = id_of(&ids, "likes:count").to_string();
    let rank = id_of(&ids, "likes:rank").to_string();
    let out = vnoc_task(&root, &["delete", &count], "", None);
    let said = String::from_utf8_lossy(&out.stdout).to_string();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    assert!(said.contains("Waiting on it:"), "{said}");
    tasks::fix_times(&root);
    let mut core = list_core(&root, "2026-12-15");
    for (method, params) in [
        ("vnoc/tasks", json!({})),
        ("vnoc/tasksList", json!({})),
        ("vnoc/tasksList", json!({ "group": "state" })),
        ("vnoc/tasksList", json!({ "group": "file" })),
        ("vnoc/tasksList", json!({ "group": "who" })),
        ("vnoc/tasksList", json!({ "group": "kind" })),
        ("vnoc/tasksBoard", json!({})),
        ("vnoc/tasksOrder", json!({})),
    ] {
        core.request(method, params.clone())
            .unwrap_or_else(|e| panic!("{method} {params}: {e:?}"));
    }
    let overview = core.request("vnoc/tasksOverview", json!({})).unwrap().to_string();
    assert!(overview.contains(&format!("needs {count}, which was deleted")), "{overview}");
    let panel = core.request("vnoc/task", json!({ "id": rank })).unwrap();
    assert_eq!(panel["task"]["brief"]["waits"][0]["shown"], "deleted", "{panel}");
    core.finish();
}

#[test]
fn the_list_is_the_golden_file_at_all_tasks_and_grouped_by_file_under_likes() {
    let (root, ids) = tasks_planned("list-golden");
    let likes = id_of(&ids, "likes:likes").to_string();
    let out = vnoc_task(&root, &["edit", &likes, "--due", "2026-12-20"], "", None);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    tasks::fix_times(&root);
    let mut core = list_core(&root, "2026-12-21");
    let mut all = core.request("vnoc/tasksList", json!({})).unwrap();
    all["rev"] = json!(0); // the number of writes is not what is kept
    golden("task-list-view.json", &all, &ids);
    let mut grouped = core
        .request(
            "vnoc/tasksList",
            json!({ "focus": likes, "group": "file", "show": "leaves", "sort": { "by": "task" } }),
        )
        .unwrap();
    grouped["rev"] = json!(0);
    golden("task-list-grouped.json", &grouped, &ids);
    core.finish();
}

// ---------------------------------------------------------------------------------------------------------------------------------- the Overview (TK33c)

fn overview_rows(part: &Value) -> Vec<&Value> {
    part["rows"].as_array().unwrap().iter().collect()
}

fn overview_lines(part: &Value) -> Vec<String> {
    overview_rows(part)
        .iter()
        .map(|r| {
            format!(
                "{} {}",
                r["number"].as_str().unwrap_or(""),
                r["line"].as_str().unwrap()
            )
        })
        .collect()
}

#[test]
fn the_overview_at_the_top_has_the_heads_counts_of_the_list_and_what_waits_for_you() {
    let (root, ids) = tasks_planned("overview-top");
    let mut core = list_core(&root, "2026-12-15");
    let view = core.request("vnoc/tasksOverview", json!({})).unwrap();
    let list = core.request("vnoc/tasksList", json!({})).unwrap();
    let turn = core.request("vnoc/tasksTurn", Value::Null).unwrap();
    assert_eq!(view["store"], true);
    assert_eq!(view["focus"], Value::Null);
    assert_eq!(view["head"]["title"], "Miniblog");
    // the head's counts are the List's
    assert_eq!(view["head"]["bar"], list["bar"]);
    assert_eq!(view["head"]["leaves"], 14);
    assert_eq!(view["head"]["size"], "3 tasks · 14 leaves");
    // your turn is *Your turn*: the same rows, the longest waiting first
    assert_eq!(view["your_turn"]["count"], turn["count"]);
    let yours: Vec<&str> = overview_rows(&view["your_turn"])
        .iter()
        .map(|r| r["id"].as_str().unwrap())
        .collect();
    let theirs: Vec<&str> = turn["rows"]
        .as_array()
        .unwrap()
        .iter()
        .take(yours.len())
        .map(|r| r["id"].as_str().unwrap())
        .collect();
    assert_eq!(yours, theirs);
    assert!(view["your_turn"]["count"].as_u64().unwrap() >= 2);
    // the work: a card for each task, in work first, then the proposed
    let cards: Vec<String> = overview_rows(&view["work"])
        .iter()
        .map(|r| {
            format!(
                "{} {}",
                r["line"].as_str().unwrap(),
                r["state"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(cards.len(), 3, "{cards:?}");
    assert!(cards[0].starts_with("Add likes"), "{cards:?}");
    assert!(
        cards[1].ends_with("proposed") && cards[2].ends_with("proposed"),
        "{cards:?}"
    );
    assert!(view["work"]["drafts"].is_null());
    // busy nodes: where two open tasks meet, any role
    let busy: Vec<(String, u64)> = overview_rows(&view["busy"])
        .iter()
        .map(|b| {
            (
                b["node"]["name"].as_str().unwrap().to_string(),
                b["count"].as_u64().unwrap(),
            )
        })
        .collect();
    assert!(busy.contains(&("rank_posts".to_string(), 2)), "{busy:?}");
    // `Post`: the rename changes it, follows 2.2 reads it, and likes 1.1.1 reads it (likes.toml): three, where build/05 says two
    assert!(busy.contains(&("Post".to_string(), 3)), "{busy:?}");
    // a part with nothing says so in the core's words; late · due soon has no row without a date
    assert_eq!(view["due"]["count"], 0);
    assert_eq!(view["legend"]["marks"].as_array().unwrap().len(), 9);
    // the same ask again is kept: the same answer
    assert_eq!(core.request("vnoc/tasksOverview", json!({})).unwrap(), view);
    let _ = ids;
    core.finish();
}

#[test]
fn next_up_has_the_ready_leaves_of_what_is_approved_the_most_waited_for_first_and_stuck_has_what_waits()
 {
    let (root, ids) = tasks_planned("overview-next");
    for unit in ["follows:follows", "rename:rename"] {
        let out = vnoc_task(&root, &["approve", id_of(&ids, unit)], "", None);
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let mut core = list_core(&root, "2026-12-15");
    let view = core.request("vnoc/tasksOverview", json!({})).unwrap();
    let next = overview_rows(&view["next_up"]);
    assert!(!next.is_empty(), "{view}");
    // every row is a ready leaf, and the one most others wait for comes first
    let waited: Vec<u64> = next
        .iter()
        .map(|r| r["waited_by"].as_u64().unwrap())
        .collect();
    assert!(waited.windows(2).all(|w| w[0] >= w[1]), "{waited:?}");
    assert!(
        next.iter()
            .all(|r| r["state"] == "ready" && r["kind"] == "leaf")
    );
    for row in &next {
        let n = row["waited_by"].as_u64().unwrap();
        let words = row["words"].as_str().unwrap();
        assert_eq!(words.is_empty(), n == 0, "{row}");
    }
    // stuck is what will not move unless someone acts: on Miniblog's plans every leaf that waits waits for one that can move (no need between tasks before TK14), so nothing is
    assert_eq!(view["stuck"]["count"], 0, "{}", view["stuck"]);
    assert_eq!(view["stuck"]["empty"], "nothing is stuck");
    let waiting: u64 = view["head"]["bar"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["state"] == "waiting")
        .map(|p| p["count"].as_u64().unwrap())
        .sum();
    assert!(waiting > 0, "{}", view["head"]);
    assert_eq!(
        view["next_up"]["count"].as_u64().unwrap()
            + waiting
            + view["head"]["bar"]
                .as_array()
                .unwrap()
                .iter()
                .filter(
                    |p| ["doing", "review", "needs you", "done", "proposed", "draft"]
                        .contains(&p["state"].as_str().unwrap())
                )
                .map(|p| p["count"].as_u64().unwrap())
                .sum::<u64>(),
        14
    );
    core.finish();
}

#[test]
fn focused_on_likes_the_overview_has_only_likes_parts_and_a_date_is_late_the_day_after_it() {
    let (root, ids) = tasks_planned("overview-focus");
    let likes = id_of(&ids, "likes:likes").to_string();
    let mut core = list_core(&root, "2026-12-15");
    let view = core
        .request("vnoc/tasksOverview", json!({ "focus": likes }))
        .unwrap();
    assert_eq!(view["focus"], likes);
    assert_eq!(view["head"]["title"], "Add likes");
    assert_eq!(view["head"]["leaves"], 6);
    let crumbs: Vec<&str> = view["crumbs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["text"].as_str().unwrap())
        .collect();
    assert_eq!(crumbs, ["Miniblog", "1 Add likes"]);
    // its parts are the cards: only what is under likes
    let cards = overview_lines(&view["work"]);
    assert!(cards.iter().all(|c| c.starts_with("1.")), "{cards:?}");
    assert!(cards.len() >= 2, "{cards:?}");
    // nothing of the other tasks is in any part
    for part in ["your_turn", "next_up", "stuck", "busy", "lately"] {
        for row in overview_rows(&view[part]) {
            let text = row.to_string();
            assert!(
                !text.contains("Follow users") && !text.contains("Rename Post.body"),
                "{part}: {text}"
            );
        }
    }
    core.finish();
    // a task with a date six days ahead is due soon, and late the day after it
    let out = vnoc_task(&root, &["edit", &likes, "--due", "2026-12-21"], "", None);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut core = list_core(&root, "2026-12-15");
    let view = core.request("vnoc/tasksOverview", json!({})).unwrap();
    assert_eq!(view["due"]["soon"], 1, "{}", view["due"]);
    assert_eq!(view["due"]["rows"][0]["line"], "Add likes");
    assert_eq!(view["due"]["rows"][0]["when"], "due soon");
    assert_eq!(view["due"]["rows"][0]["due"]["text"], "21 Dec · due soon");
    core.finish();
    let mut core = list_core(&root, "2026-12-22");
    let view = core.request("vnoc/tasksOverview", json!({})).unwrap();
    assert_eq!(
        (view["due"]["late"].clone(), view["due"]["soon"].clone()),
        (json!(1), json!(0))
    );
    assert_eq!(view["due"]["rows"][0]["when"], "late");
    core.finish();
}

/// A plan the test writes, from text: the ids of its tasks, each as `<key>`.
fn plan_text(root: &Path, body: &str, agent: Option<&str>) -> Vec<(String, String)> {
    let out = vnoc_task(root, &["plan", "--file", "-", "--json"], body, agent);
    assert!(
        out.status.success(),
        "plan: {}{}",
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout)
    );
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    value["answer"]["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            (
                t["key"].as_str().unwrap_or("").to_string(),
                t["id"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

#[test]
fn on_miniblogs_plans_a_leaf_that_reads_what_a_proposed_unit_changes_is_not_stuck_and_nothing_is() {
    let (root, ids) = tasks_planned("overview-stuck-miniblog");
    // follows is approved; rename, which changes `Post`, is still proposed
    let out = vnoc_task(
        &root,
        &["approve", id_of(&ids, "follows:follows")],
        "",
        None,
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut core = list_core(&root, "2026-12-15");
    let feed = id_of(&ids, "follows:feed").to_string();
    // the leaf of follows that reads `Post`, which the proposed rename changes, has no need on it (no need between tasks before TK14): it is ready, and not stuck
    let list = core
        .request(
            "vnoc/tasksList",
            json!({ "focus": id_of(&ids, "follows:follows"), "show": "leaves" }),
        )
        .unwrap();
    let state = list_rows(&list)
        .into_iter()
        .find(|r| r["id"] == feed.as_str())
        .map(|r| r["state"].clone());
    assert_eq!(state, Some(json!("ready")), "{list}");
    let view = core.request("vnoc/tasksOverview", json!({})).unwrap();
    assert_eq!(view["stuck"]["count"], 0, "{}", view["stuck"]);
    assert_eq!(view["stuck"]["rows"], json!([]));
    assert_eq!(view["stuck"]["empty"], "nothing is stuck");
    core.finish();
}

#[test]
fn a_leaf_that_waits_for_a_unit_nobody_approved_is_stuck_with_the_yes_it_needs_and_is_not_once_it_is_approved_or_when_its_giver_is_dropped_it_says_so()
 {
    let root = tasks_project("overview-stuck");
    let top = plan_text(
        &root,
        "[[task]]\nkey = \"shop\"\ntitle = \"Shop\"\ndescription = \"a shop\"\n",
        None,
    )[0]
    .1
    .clone();
    // Tag posts, by an agent: proposed. Its leaf creates `Badge`
    let beta = plan_text(
        &root,
        &format!(
            "[[task]]\nkey = \"beta\"\nunder = \"{top}\"\ntitle = \"Tag posts\"\nplan = \'\'\'A post has tags.\'\'\'\n\n[[task]]\nkey = \"tag\"\nunder = \"beta\"\ncreates = \"blog/models/badge.py::Badge\"\nnode-kind = \"class\"\ndescription = \"a badge a post can carry, as a tag\"\n"
        ),
        Some("session-b"),
    );
    let beta_unit = id_of(&beta, "beta").to_string();
    // Count tags, by you: approved. Its leaf reads `Badge`, `from` that task
    let alpha = plan_text(
        &root,
        &format!(
            "[[task]]\nkey = \"alpha\"\nunder = \"{top}\"\ntitle = \"Count tags\"\nplan = \'\'\'How many posts a tag has.\'\'\'\n\n[[task]]\nkey = \"count\"\nunder = \"alpha\"\ncreates = \"blog/tags.py::count_tags\"\nnode-kind = \"function\"\ndescription = \"how many posts a tag has\"\n\n[[task.reads]]\nnode = \"blog/models/badge.py::Badge\"\nwhy = \"what it counts\"\nfrom = \"{beta_unit}\"\n"
        ),
        None,
    );
    let count = id_of(&alpha, "count").to_string();
    tasks::fix_times(&root);
    let mut core = list_core(&root, "2026-12-15");
    let view = core.request("vnoc/tasksOverview", json!({})).unwrap();
    // the golden: a stuck row has every key the page draws
    let mut kept = view.clone();
    kept["rev"] = json!(0);
    scrub_waited(&mut kept);
    let mut names = vec![("shop".to_string(), top.clone())];
    names.extend(beta.iter().map(|(k, id)| (format!("beta:{k}"), id.clone())));
    names.extend(
        alpha
            .iter()
            .map(|(k, id)| (format!("alpha:{k}"), id.clone())),
    );
    golden("task-overview-stuck.json", &kept, &names);
    let stuck = overview_rows(&view["stuck"]);
    assert_eq!(stuck.len(), 1, "{}", view["stuck"]);
    assert_eq!(stuck[0]["id"], count.as_str());
    assert_eq!(stuck[0]["state"], "waiting");
    // what would move it is the topmost task that is proposed and holds what it waits for: here the project's own task is proposed too
    assert_eq!(stuck[0]["text"], "needs your yes on Shop");
    assert_eq!(stuck[0]["waits"]["id"], top.as_str());
    let _ = &beta_unit;
    assert_eq!(view["stuck"]["count"], 1);

    // approved, it can move: nothing is stuck
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "approve", "id": beta_unit }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    core.wait_for_tasks_rev(store_rev(&root));
    let view = core.request("vnoc/tasksOverview", json!({})).unwrap();
    assert_eq!(view["stuck"]["count"], 0, "{}", view["stuck"]);
    core.finish();

    // its giver dropped: it will not move either
    let out = vnoc_task(&root, &["drop", &beta_unit, "not now"], "", None);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut core = list_core(&root, "2026-12-15");
    let view = core.request("vnoc/tasksOverview", json!({})).unwrap();
    let stuck = overview_rows(&view["stuck"]);
    assert_eq!(stuck.len(), 1, "{}", view["stuck"]);
    assert_eq!(stuck[0]["id"], count.as_str());
    let text = stuck[0]["text"].as_str().unwrap();
    assert!(
        text.starts_with("needs ") && text.ends_with(", which was dropped"),
        "{text}"
    );
    assert!(stuck[0]["waits"]["id"].is_string());
    core.finish();
}

#[test]
fn a_chain_of_waiting_leaves_is_not_stuck_and_a_part_has_every_row() {
    // the thousand's plan (the chain of `--big`): every leaf of a part writes one file, so each waits for the one before it, in an approved task
    let root = tasks_project("overview-chain");
    let out = vnoc_task(
        &root,
        &["plan", "--file", "-"],
        &thousand_tasks_plan(),
        None,
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut core = list_core(&root, "2026-12-15");
    let view = core.request("vnoc/tasksOverview", json!({})).unwrap();
    let waiting: u64 = view["head"]["bar"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| p["state"] == "waiting")
        .map(|p| p["count"].as_u64().unwrap())
        .sum();
    assert!(waiting > 100, "{}", view["head"]);
    assert_eq!(view["stuck"]["count"], 0, "{}", view["stuck"]);
    // *lately*: every record, not the first few and a count of the rest
    let lately = &view["lately"];
    assert_eq!(
        lately["rows"].as_array().unwrap().len() as u64,
        lately["count"].as_u64().unwrap()
    );
    assert!(lately["count"].as_u64().unwrap() >= 1, "{lately}");
    assert!(lately.get("more").is_none());
    core.finish();
}

#[test]
fn lately_is_the_newest_records_first_and_a_plan_written_by_another_process_is_in_your_turn_once_the_core_is_told()
 {
    let root = tasks_project("overview-lately");
    let mut core = list_core(&root, "2026-12-15");
    let none = core.request("vnoc/tasksOverview", json!({})).unwrap();
    assert_eq!(none["store"], false);
    assert!(none["message"].as_str().unwrap().contains("no tasks yet"));
    assert_eq!(none["plan_hint"]["lines"].as_array().unwrap().len(), 2);
    let ids = plan_miniblog(&root);
    core.wait_for_tasks_rev(store_rev(&root));
    let view = core.request("vnoc/tasksOverview", json!({})).unwrap();
    assert_eq!(view["your_turn"]["count"], 2, "follows and rename");
    // *lately*: the plans' own records, the newest first, from everyone
    let lately = overview_rows(&view["lately"]);
    let whats: Vec<&str> = lately.iter().map(|r| r["what"].as_str().unwrap()).collect();
    // a plan by you is approved as it is made: it has no `approved` record, and the top task, a draft until it was given tasks, `planned`
    assert!(
        whats.contains(&"proposed") && whats.contains(&"planned") && !whats.contains(&"approved"),
        "{whats:?}"
    );
    let ats: Vec<&str> = lately.iter().map(|r| r["at"].as_str().unwrap()).collect();
    assert!(ats.windows(2).all(|w| w[0] >= w[1]), "{ats:?}");
    // approving is news: the next ask has one record more at the top (a time is to the second: the approval is not in the second the plans were made in)
    let before = view["lately"]["count"].as_u64().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "approve", "id": id_of(&ids, "follows:follows") }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    core.wait_for_tasks_rev(store_rev(&root));
    let view = core.request("vnoc/tasksOverview", json!({})).unwrap();
    assert_eq!(view["your_turn"]["count"], 1);
    assert_eq!(view["lately"]["count"].as_u64().unwrap(), before + 1);
    assert_eq!(view["lately"]["rows"][0]["what"], "approved");
    assert_eq!(view["lately"]["rows"][0]["by"], "you");
    core.finish();
}

#[test]
fn the_overview_is_the_golden_file_at_the_top_and_focused_on_likes() {
    let (root, ids) = tasks_planned("overview-golden");
    let likes = id_of(&ids, "likes:likes").to_string();
    let out = vnoc_task(&root, &["edit", &likes, "--due", "2026-12-20"], "", None);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    tasks::fix_times(&root);
    let mut core = list_core(&root, "2026-12-15");
    let mut top = core.request("vnoc/tasksOverview", json!({})).unwrap();
    top["rev"] = json!(0);
    scrub_waited(&mut top);
    golden("task-overview.json", &top, &ids);
    let mut focused = core
        .request("vnoc/tasksOverview", json!({ "focus": likes }))
        .unwrap();
    focused["rev"] = json!(0);
    scrub_waited(&mut focused);
    golden("task-overview-focused.json", &focused, &ids);
    core.finish();
}

/// How long a thing has waited moves with the clock: the golden holds the times, not the words made from them.
fn scrub_waited(view: &mut Value) {
    match view {
        Value::Object(map) => {
            for (key, value) in map.iter_mut() {
                if key == "waited" && value.is_string() {
                    *value = json!("<waited>");
                } else {
                    scrub_waited(value);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(scrub_waited),
        _ => {}
    }
}

#[test]
fn a_plan_of_a_thousand_tasks_is_one_overview_in_the_time_a_list_may_take_and_asking_again_reads_no_task_file()
 {
    let root = tasks_project("overview-1000");
    let out = vnoc_task(
        &root,
        &["plan", "--file", "-"],
        &thousand_tasks_plan(),
        None,
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let count = std::fs::read_dir(tasks::store_dir(&root).join("tasks"))
        .unwrap()
        .count();
    assert!(count >= 1000, "{count} tasks");
    let mut core = list_core(&root, "2026-12-15");
    let started = std::time::Instant::now();
    let first = core.request("vnoc/tasksOverview", json!({})).unwrap();
    let cold = started.elapsed();
    assert!(
        first["head"]["leaves"].as_u64().unwrap() >= 1000,
        "{}",
        first["head"]
    );
    // another focus is made from the store once more
    let unit = first["work"]["rows"][0]["id"].as_str().unwrap().to_string();
    let started = std::time::Instant::now();
    let inside = core
        .request("vnoc/tasksOverview", json!({ "focus": unit }))
        .unwrap();
    let another = started.elapsed();
    assert_eq!(inside["focus"], unit);
    // the same ask again: kept
    let started = std::time::Instant::now();
    let again = core.request("vnoc/tasksOverview", json!({})).unwrap();
    let kept = started.elapsed();
    eprintln!(
        "[measure] overview of {count} tasks: the first answer {cold:?}, another focus {another:?}, the same ask again {kept:?}"
    );
    assert_eq!(again, first);
    // reads no task file: a task file changed by hand under the same `rev` is not seen
    let id = std::fs::read_dir(tasks::store_dir(&root).join("tasks"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .file_name()
        .to_string_lossy()
        .to_string();
    tasks::patch_task(&root, &id, |t| format!("{t}\nunknown_key = 1\n"));
    assert_eq!(
        core.request("vnoc/tasksOverview", json!({})).unwrap(),
        first
    );
    let budget = if cfg!(debug_assertions) {
        std::time::Duration::from_secs(5)
    } else {
        std::time::Duration::from_millis(200)
    };
    assert!(
        cold < budget,
        "[measure] one overview of {count} tasks took {cold:?}; the budget is {budget:?}"
    );
    core.finish();
}

// ---------------------------------------------------------------------------------------------------------------------------------- tasks on the code (TK25a)

/// The ghosts of an answer of `vnoc/tasksOnCode` as `id <- parent`, in the order given.
fn ghost_lines(view: &Value) -> Vec<String> {
    view["ghosts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| {
            format!(
                "{} <- {}",
                g["id"].as_str().unwrap(),
                g["parent"].as_str().unwrap()
            )
        })
        .collect()
}

fn marks_of<'a>(view: &'a Value, id: &str) -> Option<&'a Value> {
    view["marks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|m| m["id"] == id)
}

fn ghost_of<'a>(view: &'a Value, id: &str) -> Option<&'a Value> {
    view["ghosts"]
        .as_array()
        .unwrap()
        .iter()
        .find(|g| g["id"] == id)
}

/// `number role how` of each line of a node's mark, in the order given.
fn mark_lines(marks: &Value) -> Vec<String> {
    marks["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            format!(
                "{} {} {}",
                t["number"].as_str().unwrap(),
                t["role"].as_str().unwrap(),
                t["how"].as_str().unwrap()
            )
        })
        .collect()
}

#[test]
fn the_ghosts_of_likes_stand_under_their_parents_and_a_real_node_has_its_marks() {
    let (root, ids) = tasks_planned("on-code");
    let mut core = list_core(&root, "2026-12-15");
    let revision = core.request("vnoc/structure", Value::Null).unwrap()["revision"].clone();
    let view = core.request("vnoc/tasksOnCode", json!({})).unwrap();
    assert_eq!(view["store"], true);
    let lines = ghost_lines(&view);
    // the ghosts of likes are under blog/models, blog/store and blog/api; the file is before what is in it
    for want in [
        "blog/models/like.py <- blog/models",
        "blog/models/like.py::Like <- blog/models/like.py",
        "blog/store/likes.py <- blog/store",
        "blog/store/likes.py::save_like <- blog/store/likes.py",
        "blog/store/likes.py::count_likes <- blog/store/likes.py",
        "blog/api/likes.py <- blog/api",
        "blog/api/likes.py::like_post <- blog/api/likes.py",
        "tests/test_feed.py::test_feed_follows <- tests/test_feed.py",
    ] {
        assert!(lines.contains(&want.to_string()), "{want}: {lines:?}");
    }
    assert_eq!(lines.len(), 8, "{lines:?}");
    let at = |id: &str| lines.iter().position(|l| l.starts_with(id)).unwrap();
    assert!(at("blog/store/likes.py <-") < at("blog/store/likes.py::save_like"));
    assert!(
        at("blog/store/likes.py::save_like") < at("blog/store/likes.py::count_likes"),
        "in the plan's order: {lines:?}"
    );
    // what a ghost says of itself
    let file = ghost_of(&view, "blog/store/likes.py").unwrap();
    assert_eq!(file["kind"], "file");
    assert_eq!(file["words"], "created by the first of 1.1.2, 1.1.3");
    assert_eq!(file["implied"], true, "no task creates it");
    assert!(
        file["description"].is_null(),
        "an implied ghost has none: {file}"
    );
    let save = ghost_of(&view, "blog/store/likes.py::save_like").unwrap();
    assert_eq!(save["words"], "planned · 1.1.2 · claude-A");
    assert_eq!(save["who"], "claude-A");
    assert_eq!(save["state"], "planned");
    assert_eq!(save["task"].as_str().unwrap(), id_of(&ids, "likes:save"));
    assert_eq!(save["read_by"], json!(["1.2.1"]), "like_post reads it");
    let like_file = ghost_of(&view, "blog/models/like.py").unwrap();
    assert_eq!(like_file["implied"], true);
    assert_eq!(like_file["words"], "created by 1.1.1");

    // `rank_posts`: likes 1.2.2 changes it, and the rename's leaf 3.2.4 changes it too
    let rank = marks_of(&view, "blog/feed.py::rank_posts").unwrap();
    assert_eq!(rank["count"], 2);
    assert_eq!(
        mark_lines(rank),
        ["1.2.2 changes writes", "3.2.4 changes writes"]
    );
    assert_eq!(
        rank["changes"],
        json!([
            { "mark": "✎", "number": "1.2.2", "task": id_of(&ids, "likes:rank") },
            { "mark": "✎", "number": "3.2.4", "task": id_of(&ids, "rename:rank") }
        ]),
        "each leaf that changes it is said on the node"
    );
    assert_eq!(rank["tasks"][0]["line"], "rank by the count of likes");
    // `Post`: a read of likes 1.1.1, one of follows, a change of the rename; the writer first
    let post = marks_of(&view, "blog/models/post.py::Post").unwrap();
    assert_eq!(post["count"], 3);
    assert_eq!(mark_lines(post)[0], "3.1 changes writes");
    assert!(
        mark_lines(post)[1..].iter().all(|l| l.ends_with(" reads")),
        "{post}"
    );
    // a folder says what is planned in it, and a ghost is never counted as code
    let store = marks_of(&view, "blog/store").unwrap();
    assert_eq!(
        (store["planned"].as_u64(), store["planned_words"].as_str()),
        (Some(1), Some("+1 planned"))
    );
    assert_eq!(store["count"], 0);
    assert_eq!(marks_of(&view, "blog").unwrap()["planned"], 3);
    assert_eq!(
        marks_of(&view, "blog/store/likes.py"),
        None,
        "a ghost has no mark"
    );
    // the code is the code's: the structure says what it did, and no task moved its revision
    let after = core.request("vnoc/structure", Value::Null).unwrap();
    assert_eq!(after["revision"], revision);
    assert_eq!(
        after["stats"]["files"].as_u64(),
        Some(26),
        "no ghost is a file of the structure"
    );
    core.settle();
    assert_eq!(core.saw("vnoc/indexChanged"), 0);
    core.finish();
}

#[test]
fn the_on_code_view_is_the_golden_file_and_a_node_inside_asks_only_for_what_is_in_it() {
    let (root, ids) = tasks_planned("on-code-golden");
    let mut core = list_core(&root, "2026-12-15");
    let mut view = core.request("vnoc/tasksOnCode", json!({})).unwrap();
    view["rev"] = json!(0);
    golden("task-on-code.json", &view, &ids);
    let mut nodes = core
        .request(
            "vnoc/taskNodes",
            json!({ "id": id_of(&ids, "likes:store") }),
        )
        .unwrap();
    nodes["rev"] = json!(0);
    golden("task-nodes.json", &nodes, &ids);
    // under a folder: its ghosts, its marks, and the folder itself
    let under = core
        .request("vnoc/tasksOnCode", json!({ "under": "blog/store" }))
        .unwrap();
    assert_eq!(
        ghost_lines(&under),
        [
            "blog/store/likes.py <- blog/store",
            "blog/store/likes.py::save_like <- blog/store/likes.py",
            "blog/store/likes.py::count_likes <- blog/store/likes.py",
        ]
    );
    let ids_of_marks: Vec<&str> = under["marks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["id"].as_str().unwrap())
        .collect();
    assert!(
        ids_of_marks
            .iter()
            .all(|id| *id == "blog/store" || id.starts_with("blog/store/")),
        "{ids_of_marks:?}"
    );
    assert!(
        ids_of_marks.contains(&"blog/store/base.py::Store"),
        "{ids_of_marks:?}"
    );
    core.finish();
}

#[test]
fn a_dropped_leafs_ghost_is_gone_and_once_the_code_is_written_the_node_is_real_with_its_marks() {
    let (root, ids) = tasks_planned("on-code-moves");
    let mut core = list_core(&root, "2026-12-15");
    let before = core.request("vnoc/tasksOnCode", json!({})).unwrap();
    assert!(ghost_of(&before, "blog/store/likes.py::count_likes").is_some());
    // a drop is a write to the store: the view is made again, the code's revision is the same
    let revision = core.request("vnoc/structure", Value::Null).unwrap()["revision"].clone();
    let out = vnoc_task(
        &root,
        &["drop", id_of(&ids, "likes:count"), "not needed"],
        "",
        None,
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    core.wait_for("vnoc/tasksChanged");
    let after = core.request("vnoc/tasksOnCode", json!({})).unwrap();
    assert!(ghost_of(&after, "blog/store/likes.py::count_likes").is_none());
    assert!(ghost_of(&after, "blog/store/likes.py::save_like").is_some());
    assert_eq!(
        core.request("vnoc/structure", Value::Null).unwrap()["revision"],
        revision
    );

    // `Like` is written: a real node with a mark, and no ghost
    assert!(ghost_of(&after, "blog/models/like.py::Like").is_some());
    assert!(marks_of(&after, "blog/models/like.py::Like").is_none());
    let file = root.join("blog/models/like.py");
    std::fs::write(
        &file,
        "class Like:\n    def __init__(self, user_id, post_id):\n        self.user_id = user_id\n        self.post_id = post_id\n",
    )
    .unwrap();
    core.notify("vnoc/filesChanged", json!({ "paths": [file] }));
    core.wait_for("vnoc/indexChanged");
    let written = core.request("vnoc/tasksOnCode", json!({})).unwrap();
    assert!(
        ghost_of(&written, "blog/models/like.py::Like").is_none(),
        "{:?}",
        ghost_lines(&written)
    );
    assert!(ghost_of(&written, "blog/models/like.py").is_none());
    let like = marks_of(&written, "blog/models/like.py::Like").unwrap();
    assert_eq!(
        like["count"], 2,
        "1.1.1 creates it and save_like reads it: {like}"
    );
    assert_eq!(mark_lines(like)[0], "1.1.1 creates writes");
    // the folder's count of planned things went down with it
    assert_eq!(
        marks_of(&written, "blog/models").map_or(0, |m| m["planned"].as_u64().unwrap()),
        0
    );
    core.finish();
}

#[test]
fn a_task_lights_what_it_writes_and_not_what_it_reads() {
    let (root, ids) = tasks_planned("task-nodes");
    let mut core = list_core(&root, "2026-12-15");
    let nodes_of = |core: &mut Core, key: &str| -> Value {
        core.request("vnoc/taskNodes", json!({ "id": id_of(&ids, key) }))
            .unwrap()
    };
    let lit = |view: &Value| -> Vec<String> {
        view["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n["id"].as_str().unwrap().to_string())
            .collect()
    };
    // a parent: everything its leaves write, and the canvas fits them
    let store = nodes_of(&mut core, "likes:store");
    assert_eq!(store["mode"], "fit");
    // and where it is in the plan: the tasks above it, from the top
    let above = |view: &Value| -> Vec<String> {
        view["path"].as_array().unwrap().iter().map(|p| p.as_str().unwrap().to_string()).collect()
    };
    let count = above(&nodes_of(&mut core, "likes:count"));
    assert_eq!(count.len(), 3, "the project, Add likes, Store likes: {count:?}");
    assert_eq!(count[2], id_of(&ids, "likes:store"));
    assert_eq!(count[..2], above(&store)[..]);
    assert_eq!(
        lit(&store),
        [
            "blog/models/like.py::Like",
            "blog/store/likes.py::save_like",
            "blog/store/likes.py::count_likes"
        ]
    );
    assert!(
        store["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .all(|n| n["ghost"] == true)
    );
    // a leaf: its node, ringed; `count_likes` is only read by `rank`
    let rank = nodes_of(&mut core, "likes:rank");
    assert_eq!(rank["mode"], "ring");
    assert_eq!(rank["ring"], "blog/feed.py::rank_posts");
    assert_eq!(lit(&rank), ["blog/feed.py::rank_posts"]);
    assert_eq!(rank["nodes"][0]["ghost"], false);
    // a leaf lights its own node and nothing else; the leaf that registers the router lights `create_app`
    let router = nodes_of(&mut core, "likes:router");
    assert_eq!(router["ring"], "blog/api/likes.py::like_post");
    assert_eq!(lit(&router), ["blog/api/likes.py::like_post"]);
    let register = nodes_of(&mut core, "likes:register");
    assert_eq!(register["ring"], "blog/api/app.py::create_app");
    assert_eq!(register["nodes"][0]["mark"], "⊕");
    // the rename: Post by its own leaf, and the four users by the list they are under
    let rename = nodes_of(&mut core, "rename:post");
    assert_eq!(rename["ring"], "blog/models/post.py::Post");
    assert_eq!(lit(&rename), ["blog/models/post.py::Post"]);
    let users = nodes_of(&mut core, "rename:users");
    assert_eq!(users["mode"], "fit");
    assert_eq!(lit(&users).len(), 4, "{:?}", lit(&users));
    assert!(lit(&users).contains(&"blog/feed.py::rank_posts".to_string()));
    // a task the store does not have
    let none = core
        .request("vnoc/taskNodes", json!({ "id": "zzzz" }))
        .unwrap();
    assert_eq!(none["task"], Value::Null);
    assert_eq!(none["nodes"], json!([]));
    core.finish();
}

#[test]
fn with_no_store_the_code_has_no_ghost_and_no_mark_and_nothing_is_made() {
    let root = tasks_project("on-code-none");
    let mut core = list_core(&root, "2026-12-15");
    let view = core.request("vnoc/tasksOnCode", json!({})).unwrap();
    assert_eq!(view["store"], false);
    assert_eq!(view["ghosts"], json!([]));
    assert_eq!(view["marks"], json!([]));
    let nodes = core
        .request("vnoc/taskNodes", json!({ "id": "abcd" }))
        .unwrap();
    assert_eq!(nodes["store"], false);
    core.settle();
    assert!(!root.join(".git/vnoc").exists(), "a read makes no folder");
    core.finish();
}

// ---------------------------------------------------------------------------------------------------------------------------------- from a node to its tasks (TK25b)

/// The rows of a tree or a List answered about a node, as `depth number touch`: a row that does not touch it (a parent above one that does) has no touch.
fn touch_lines(rows: &[Value]) -> Vec<String> {
    rows.iter()
        .map(|r| {
            format!(
                "{}{} {}",
                "  ".repeat(r["depth"].as_u64().unwrap() as usize),
                r["number"].as_str().unwrap_or("-"),
                r["touch"]["words"].as_str().unwrap_or("")
            )
        })
        .collect()
}

#[test]
fn a_folder_asked_about_has_the_tasks_that_write_first_then_those_that_read() {
    let (root, _ids) = tasks_planned("on-node-folder");
    let mut core = list_core(&root, "2026-12-15");
    let view = core
        .request("vnoc/tasks", json!({ "node": "blog/store" }))
        .unwrap();
    assert_eq!(view["on"]["words"], "On blog/store");
    assert_eq!(view["on"]["none"], Value::Null);
    // each touching task with its parents above it; at every level the writes stand first, then the reads
    assert_eq!(
        touch_lines(view["rows"].as_array().unwrap()),
        [
            "1 ",
            "  1.1 ",
            "    1.1.2 + 1.1.2",
            "    1.1.3 + 1.1.3",
            "  1.2 ",
            "    1.2.1 · reads 1.2.1",
            "    1.2.2 · reads 1.2.2",
            "3 ",
            "  3.2 ",
            "    3.2.3 ✎ 3.2.3",
        ]
    );
    assert_eq!(view["on"]["count"], 5);
    let mut golden_view = view.clone();
    golden_view["rev"] = json!(0);
    golden("task-tree-on-node.json", &golden_view, &_ids);
    // the whole tree is still the whole tree
    let whole = core.request("vnoc/tasks", Value::Null).unwrap();
    assert!(whole.get("on").is_none());
    assert!(whole["rows"].as_array().unwrap().len() > 12);
    // a file counts what is in it, and a ghost is a node: `save_like` is read by 1.2.1
    let ghost = core
        .request(
            "vnoc/tasks",
            json!({ "node": "blog/store/likes.py::save_like" }),
        )
        .unwrap();
    let lines = touch_lines(ghost["rows"].as_array().unwrap());
    assert!(
        lines.contains(&"    1.1.2 + 1.1.2".to_string()),
        "{lines:?}"
    );
    assert!(
        lines.contains(&"    1.2.1 · reads 1.2.1".to_string()),
        "{lines:?}"
    );
    assert!(!lines.iter().any(|l| l.contains("1.1.3")), "{lines:?}");
    core.finish();
}

#[test]
fn a_node_asked_about_has_its_marks_count_and_each_leaf_that_has_it_is_a_row() {
    let (root, _ids) = tasks_planned("on-node-rank");
    let mut core = list_core(&root, "2026-12-15");
    let marks = core.request("vnoc/tasksOnCode", json!({})).unwrap();
    let mark = marks_of(&marks, "blog/feed.py::rank_posts").unwrap();
    assert_eq!(mark["count"], 2);
    let view = core
        .request("vnoc/tasks", json!({ "node": "blog/feed.py::rank_posts" }))
        .unwrap();
    // what `▣ 2` counts is what the filter lists
    assert_eq!(view["on"]["count"], mark["count"]);
    assert_eq!(view["on"]["words"], "On blog/feed.py::rank_posts");
    let lines = touch_lines(view["rows"].as_array().unwrap());
    assert!(
        lines.contains(&"    1.2.2 ✎ 1.2.2".to_string()),
        "{lines:?}"
    );
    assert!(
        lines.contains(&"    3.2.4 ✎ 3.2.4".to_string()),
        "{lines:?}"
    );
    // a node nobody plans anything for: no row, and the words to say it
    let none = core
        .request("vnoc/tasks", json!({ "node": "blog/nothing.py::nothing" }))
        .unwrap();
    assert_eq!(none["rows"], json!([]));
    assert_eq!(none["on"]["none"], "nothing planned here");
    assert_eq!(none["on"]["count"], 0);
    // a text that is no address is refused, and the root is no filter
    assert!(
        core.request("vnoc/tasks", json!({ "node": "::" })).is_err(),
        "no address"
    );
    let root_view = core.request("vnoc/tasks", json!({ "node": "/" })).unwrap();
    assert!(root_view.get("on").is_none());
    core.finish();
}

#[test]
fn the_list_asked_about_a_node_is_filtered_and_ordered_the_same_way_and_a_sort_is_still_yours() {
    let (root, _ids) = tasks_planned("on-node-list");
    let mut core = list_core(&root, "2026-12-15");
    let view = core
        .request("vnoc/tasksList", json!({ "node": "blog/store" }))
        .unwrap();
    assert_eq!(view["on"]["words"], "On blog/store");
    let mut golden_view = view.clone();
    golden_view["rev"] = json!(0);
    golden("task-list-on-node.json", &golden_view, &_ids);
    let rows = view["groups"][0]["rows"].as_array().unwrap();
    assert_eq!(
        touch_lines(rows)
            .into_iter()
            .filter(|l| !l.trim_end().ends_with(' ') && !l.ends_with(' '))
            .count(),
        5
    );
    // only leaves: the writes first, then the reads
    let flat = core
        .request(
            "vnoc/tasksList",
            json!({ "node": "blog/store", "show": "leaves" }),
        )
        .unwrap();
    let words: Vec<String> = flat["groups"][0]["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| {
            format!(
                "{} {}",
                r["number"].as_str().unwrap(),
                r["touch"]["words"].as_str().unwrap()
            )
        })
        .collect();
    assert_eq!(
        words,
        [
            "1.1.2 + 1.1.2",
            "1.1.3 + 1.1.3",
            "3.2.3 ✎ 3.2.3",
            "1.2.1 · reads 1.2.1",
            "1.2.2 · reads 1.2.2",
        ]
    );
    // the ask without a node has no `on` and every task
    let all = core.request("vnoc/tasksList", json!({})).unwrap();
    assert!(all.get("on").is_none());
    assert!(all["groups"][0]["rows"].as_array().unwrap().len() > 12);
    core.finish();
}

#[test]
fn an_idea_added_about_a_node_is_a_draft_under_the_top_task_and_is_in_the_nodes_mark() {
    let (root, _ids) = tasks_planned("on-node-idea");
    let mut core = list_core(&root, "2026-12-15");
    let before = core.request("vnoc/tasksOnCode", json!({})).unwrap();
    let was =
        marks_of(&before, "blog/feed.py::build_feed").map_or(0, |m| m["count"].as_u64().unwrap());
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "add", "id": "", "title": "Cache the feed", "about": "blog/feed.py::build_feed" }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    let after = core.request("vnoc/tasksOnCode", json!({})).unwrap();
    let mark = marks_of(&after, "blog/feed.py::build_feed").unwrap();
    assert_eq!(mark["count"].as_u64().unwrap(), was + 1);
    let idea = mark["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["how"] == "about")
        .unwrap();
    assert_eq!(idea["state"], "draft");
    let view = core
        .request("vnoc/tasks", json!({ "node": "blog/feed.py::build_feed" }))
        .unwrap();
    let rows = view["rows"].as_array().unwrap();
    let row = rows
        .iter()
        .find(|r| r["touch"]["how"] == "about")
        .expect("the idea is a row");
    assert_eq!(row["line"], "Cache the feed");
    assert!(
        row["touch"]["words"]
            .as_str()
            .unwrap()
            .starts_with("· about")
    );
    // under the top task: the Miniblog task is the one above the tasks
    let all = core.request("vnoc/tasksList", json!({})).unwrap();
    assert_eq!(all["top"].as_str().unwrap().len(), 4);
    // a plan with no task above its tasks has nowhere to put an idea
    core.finish();
}

// ---------------------------------------------------------------------------------------------------------------------------------- the Order (TK34a)

/// The leaves of an Order's lanes as `number → column`.
fn order_columns(view: &Value) -> std::collections::BTreeMap<String, u64> {
    view["lanes"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|l| l["leaves"].as_array().unwrap().iter())
        .map(|l| {
            (
                l["number"].as_str().unwrap().to_string(),
                l["column"].as_u64().unwrap(),
            )
        })
        .collect()
}

/// The arrow into the leaf numbered `to` from the one numbered `from`.
fn order_arrow<'a>(view: &'a Value, ids: &[(String, String)], from: &str, to: &str) -> &'a Value {
    let number_of = |id: &str| -> String {
        view["lanes"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|l| l["leaves"].as_array().unwrap().iter())
            .find(|l| l["id"] == id)
            .map(|l| l["number"].as_str().unwrap().to_string())
            .unwrap_or_default()
    };
    let _ = ids;
    view["arrows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|a| {
            number_of(a["from"].as_str().unwrap()) == from
                && number_of(a["to"].as_str().unwrap()) == to
        })
        .unwrap_or_else(|| panic!("no arrow {from} → {to}: {}", view["arrows"]))
}

/// An Order's arrows as `from → to` (and `· 5 needs` for one that has a band for an end), by the numbers of the lanes and leaves they join.
fn order_arrow_lines(view: &Value) -> Vec<String> {
    let mut number: std::collections::HashMap<String, String> = std::collections::HashMap::new();
    for lane in view["lanes"].as_array().unwrap() {
        number.insert(
            lane["id"].as_str().unwrap().to_string(),
            lane["number"].as_str().unwrap_or("").to_string(),
        );
        for leaf in lane["leaves"].as_array().unwrap() {
            number.insert(
                leaf["id"].as_str().unwrap().to_string(),
                leaf["number"].as_str().unwrap_or("").to_string(),
            );
        }
    }
    view["arrows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|a| {
            let n = |k: &str| {
                number
                    .get(a[k].as_str().unwrap())
                    .cloned()
                    .unwrap_or_default()
            };
            match a["count_words"].as_str() {
                Some(words) => format!("{} → {} · {words}", n("from"), n("to")),
                None => format!("{} → {}", n("from"), n("to")),
            }
        })
        .collect()
}

/// The lanes of an Order as `number open|folded depth`.
fn order_lane_lines(view: &Value) -> Vec<String> {
    view["lanes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            format!(
                "{} {} {}",
                l["number"].as_str().unwrap(),
                if l["open"] == true { "open" } else { "folded" },
                l["depth"]
            )
        })
        .collect()
}

/// The band of a folded lane as `column:count` pairs.
fn order_band(lane: &Value) -> Vec<String> {
    lane["band"]
        .as_array()
        .map(|b| {
            b.iter()
                .map(|c| format!("{}:{}", c["column"], c["count"]))
                .collect()
        })
        .unwrap_or_default()
}

#[test]
fn the_order_of_likes_has_four_columns_the_longest_chain_ends_at_the_ranking_and_every_wait_has_its_reason()
 {
    let root = tasks_project("order-likes");
    let ids = plan_miniblog(&root);
    let likes = id_of(&ids, "likes:likes").to_string();
    let mut core = list_core(&root, "2026-12-15");
    let view = core
        .request("vnoc/tasksOrder", json!({ "focus": likes }))
        .unwrap();
    assert_eq!(view["store"], true);
    assert_eq!(view["focus"], likes.as_str());
    // 1.1.1 makes `Like` and goes first: no task creates `blog/store/likes.py`, so nothing waits for it
    let columns = order_columns(&view);
    let col = |n: &str| columns[n];
    assert_eq!(col("1.1.1"), 0, "{columns:?}");
    // 1.1.2 and 1.1.3 each read `Like`; they write into one new file, which is no order between them
    assert_eq!((col("1.1.2"), col("1.1.3")), (1, 1), "{columns:?}");
    assert_eq!((col("1.2.1"), col("1.2.2")), (2, 2), "{columns:?}");
    let titles: Vec<&str> = view["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["title"].as_str().unwrap())
        .collect();
    assert_eq!(titles, ["now", "then", "after that"]);
    // the arrow from save_like to like_post says what is read, and who makes it
    let arrow = order_arrow(&view, &ids, "1.1.2", "1.2.1");
    assert_eq!(arrow["reason"], "reads `save_like`, which 1.1.2 creates");
    assert_eq!(
        arrow["sentence"],
        "1.2.1 reads `save_like`, which 1.1.2 creates"
    );
    assert_eq!(arrow["by_hand"], false);
    assert_eq!(
        arrow["between"], true,
        "from the lane of Store likes to Show them"
    );
    // inside a lane: two leaves that write into one new file have no arrow between them: the Order draws needs only, and a meeting is no need
    let arrows = order_arrow_lines(&view);
    assert!(
        !arrows.contains(&"1.1.2 → 1.1.3".to_string()),
        "no arrow between 1.1.2 and 1.1.3: {arrows:?}"
    );
    // an arrow only where no other way gives the order (TK34d): four needs, four arrows
    assert_eq!(arrows.len(), 4, "{arrows:?}");
    assert!(
        arrows.contains(&"1.1.1 → 1.1.3".to_string()),
        "1.1.3 reads `Like` and waits for 1.1.1 alone: {arrows:?}"
    );
    assert_eq!(view["head"]["size"], "2 lanes · 6 leaves");
    // the longest chain: three leaves, to a read of what is made before it
    assert_eq!(view["head"]["chain_length"], 3);
    assert_eq!(view["head"]["chain_words"], "the longest chain: 3 leaves");
    let chain = view["head"]["chain"].as_array().unwrap();
    assert_eq!(chain.len(), 3);
    let last = view["lanes"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|l| l["leaves"].as_array().unwrap().iter())
        .find(|l| l["id"] == chain[2])
        .unwrap();
    assert!(
        last["number"] == "1.2.1" || last["number"] == "1.2.2",
        "{last}"
    );
    // the leaf most others wait for says so: save_like is waited for by like_post
    let waited: Vec<(String, u64)> = view["lanes"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|l| l["leaves"].as_array().unwrap().iter())
        .map(|l| {
            (
                l["number"].as_str().unwrap().to_string(),
                l["waited_for"].as_u64().unwrap(),
            )
        })
        .collect();
    assert!(waited.contains(&("1.1.1".to_string(), 2)), "{waited:?}");
    assert!(waited.contains(&("1.1.2".to_string(), 1)), "{waited:?}");
    // the lanes: the parts of likes
    let lanes: Vec<&str> = view["lanes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["line"].as_str().unwrap())
        .collect();
    assert_eq!(lanes, ["Store likes", "Show them"]);
    // the commit point of the step `Store likes` is on its lane, after its last leaf
    let store = &view["lanes"][0];
    assert_eq!(store["commits"][0]["text"], "commit 1: after 1.1.3");
    assert_eq!(store["commits"][0]["message"], "likes: store them");
    core.finish();
}

/// The numbers of the leaves of an Order's `selection`, in the order it gives them.
fn selection_numbers(view: &Value) -> Vec<String> {
    let number_of = |id: &Value| -> String {
        view["lanes"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|l| l["leaves"].as_array().unwrap().iter())
            .find(|l| l["id"] == *id)
            .map(|l| l["number"].as_str().unwrap().to_string())
            .unwrap_or_default()
    };
    view["selection"]["leaves"]
        .as_array()
        .unwrap_or_else(|| panic!("no selection: {}", view["head"]))
        .iter()
        .map(number_of)
        .collect()
}

#[test]
fn the_chain_of_a_picked_leaf_or_arrow_is_the_cores_both_ways_and_none_of_the_other_units_are_in_it()
 {
    let root = tasks_project("order-chain");
    let ids = plan_miniblog(&root);
    let likes = id_of(&ids, "likes:likes").to_string();
    let mut core = list_core(&root, "2026-12-15");
    let plain = core
        .request("vnoc/tasksOrder", json!({ "focus": likes }))
        .unwrap();
    assert!(
        plain.get("selection").is_none(),
        "an ask that picked nothing has no chain"
    );
    let id_of_number = |view: &Value, number: &str| -> String {
        view["lanes"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|l| l["leaves"].as_array().unwrap().iter())
            .find(|l| l["number"] == number)
            .unwrap_or_else(|| panic!("no leaf {number}"))["id"]
            .as_str()
            .unwrap()
            .to_string()
    };
    // `1.1.2 save_like`: what it waits for (1.1.1) and what waits for it (1.2.1; 1.1.3 writes into the same new file, which is no order)
    let save_like = id_of_number(&plain, "1.1.2");
    let view = core
        .request(
            "vnoc/tasksOrder",
            json!({ "focus": likes, "leaf": save_like }),
        )
        .unwrap();
    assert_eq!(
        selection_numbers(&view),
        ["1.1.1", "1.1.2", "1.2.1"]
    );
    assert_eq!(view["selection"]["of"]["leaf"], save_like.as_str());
    let mut kept = view.clone();
    kept["rev"] = json!(0); // the number of writes is not what is kept
    golden("task-order-chain.json", &kept, &ids);
    // the arrows between them are arrows of the answer
    let arrows = view["selection"]["arrows"].as_array().unwrap();
    assert!(!arrows.is_empty());
    for a in arrows {
        assert!(
            view["arrows"]
                .as_array()
                .unwrap()
                .iter()
                .any(|x| x["from"] == a["from"] && x["to"] == a["to"]),
            "{a}"
        );
    }
    // the arrow into `1.2.1` (`reads save_like`): what is before its start and after its end
    let like_post = id_of_number(&plain, "1.2.1");
    let arrow = core
        .request(
            "vnoc/tasksOrder",
            json!({ "focus": likes, "arrow": { "from": save_like, "to": like_post } }),
        )
        .unwrap();
    let through = selection_numbers(&arrow);
    // the same, less what comes only through `1.1.3` (it, and `1.2.2` which waits for it alone)
    assert_eq!(through, ["1.1.1", "1.1.2", "1.2.1"]);
    assert_eq!(arrow["selection"]["of"]["arrow"]["to"], like_post.as_str());
    // the whole project: a leaf of likes brings no leaf of follows or of the rename. Likes has six leaves, so the Order draws it open: asked to open here all the same
    let top = core
        .request("vnoc/tasksOrder", json!({ "open": [likes] }))
        .unwrap();
    let save_like = id_of_number(&top, "1.1.2");
    let top = core
        .request(
            "vnoc/tasksOrder",
            json!({ "leaf": save_like, "open": [likes] }),
        )
        .unwrap();
    assert!(
        selection_numbers(&top).iter().all(|n| n.starts_with("1.")),
        "{:?}",
        selection_numbers(&top)
    );
    // a leaf and an arrow together are refused, with the reason
    let both = core.request(
        "vnoc/tasksOrder",
        json!({ "leaf": save_like, "arrow": { "from": save_like, "to": save_like } }),
    );
    assert!(both.is_err(), "{both:?}");
    core.finish();
}

#[test]
fn what_nobody_waits_for_is_all_in_the_first_column_and_a_need_by_hand_is_drawn_so_between_lanes() {
    let root = tasks_project("order-hand");
    let ids = plan_miniblog(&root);
    let mut core = list_core(&root, "2026-12-15");
    let top = core.request("vnoc/tasksOrder", json!({})).unwrap();
    assert_eq!(top["head"]["title"], "Miniblog");
    // the three plans: follows and the rename wait for nothing
    let columns = order_columns(&top);
    for number in ["2.1", "2.2", "2.3", "3.1", "3.2", "3.3", "3.4", "3.5"] {
        if let Some(col) = columns.get(number) {
            assert_eq!(*col, 0, "{number}: {columns:?}");
        }
    }
    let rename = id_of(&ids, "rename:rename").to_string();
    let only = core
        .request("vnoc/tasksOrder", json!({ "focus": rename }))
        .unwrap();
    assert!(
        order_columns(&only).values().all(|c| *c == 0),
        "{:?}",
        order_columns(&only)
    );
    assert_eq!(only["head"]["chain_length"], 0);
    assert_eq!(only["head"]["chain_words"], "nothing waits for anything");
    // `vnoc task need`: the first leaf of follows waits for likes' `Like`, by hand
    let out = vnoc_task(
        &root,
        &[
            "need",
            id_of(&ids, "follows:user"),
            "--on",
            id_of(&ids, "likes:like"),
            "--why",
            "not before likes",
        ],
        "",
        None,
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    // likes has six leaves, so the Order draws it open: asked to open here all the same, to see the arrow from its leaf
    let likes = id_of(&ids, "likes:likes").to_string();
    let view = core
        .request("vnoc/tasksOrder", json!({ "open": [likes] }))
        .unwrap();
    let columns = order_columns(&view);
    assert_eq!(columns["2.1"], 1, "{columns:?}");
    let arrow = order_arrow(&view, &ids, "1.1.1", "2.1");
    assert_eq!(arrow["by_hand"], true);
    assert_eq!(arrow["kind"], "typed");
    assert_eq!(arrow["between"], true, "from the lane of likes to follows'");
    assert_eq!(arrow["reason"], "by hand: not before likes");
    // under follows alone, what it waits for is outside, and said on the leaf
    let follows = id_of(&ids, "follows:follows").to_string();
    let inside = core
        .request("vnoc/tasksOrder", json!({ "focus": follows }))
        .unwrap();
    assert_eq!(order_columns(&inside)["2.1"], 0);
    let leaf = &inside["lanes"][0]["leaves"][0];
    assert_eq!(leaf["number"], "2.1");
    assert_eq!(leaf["outside"][0]["number"], "1.1.1");
    let mut hand = view.clone();
    hand["rev"] = json!(0);
    golden("task-order-hand.json", &hand, &ids);
    let mut inside = inside;
    inside["rev"] = json!(0);
    golden("task-order-outside.json", &inside, &ids);
    core.finish();
}

#[test]
fn the_order_is_the_golden_file_and_a_plan_of_a_thousand_tasks_is_one_answer_in_the_time_a_list_may_take()
 {
    let root = tasks_project("order-golden");
    let ids = plan_miniblog(&root);
    let likes = id_of(&ids, "likes:likes").to_string();
    let out = vnoc_task(&root, &["edit", &likes, "--due", "2026-12-20"], "", None);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut core = list_core(&root, "2026-12-21");
    // likes has six leaves, no more than OPEN_AT, so the Order draws it open: its leaves in one lane, with its date and its commit
    let mut top = core
        .request("vnoc/tasksOrder", json!({ "open": [likes] }))
        .unwrap();
    top["rev"] = json!(0); // the number of writes is not what is kept
    golden("task-order.json", &top, &ids);
    core.finish();

    let root = tasks_project("order-1000");
    let out = vnoc_task(
        &root,
        &["plan", "--file", "-"],
        &thousand_tasks_plan(),
        None,
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let count = std::fs::read_dir(tasks::store_dir(&root).join("tasks"))
        .unwrap()
        .count();
    assert!(count >= 1000, "{count} tasks");
    let mut core = list_core(&root, "2026-12-15");
    let started = std::time::Instant::now();
    let first = core.request("vnoc/tasksOrder", json!({})).unwrap();
    let cold = started.elapsed();
    assert!(
        first["head"]["leaves"].as_u64().unwrap() >= 1000,
        "{}",
        first["head"]
    );
    let started = std::time::Instant::now();
    let again = core.request("vnoc/tasksOrder", json!({})).unwrap();
    let kept = started.elapsed();
    eprintln!(
        "[measure] order of {count} tasks: the first answer {cold:?} ({} bytes), the same ask again {kept:?}, chain {}",
        serde_json::to_vec(&first).unwrap().len(),
        first["head"]["chain_length"]
    );
    assert_eq!(again, first);
    let budget = if cfg!(debug_assertions) {
        std::time::Duration::from_secs(5)
    } else {
        std::time::Duration::from_millis(200)
    };
    assert!(
        cold < budget,
        "[measure] one order of {count} tasks took {cold:?}; the budget is {budget:?}"
    );
    core.finish();
}

#[test]
fn the_order_folds_the_big_units_opens_a_lane_to_its_parts_and_draws_an_arrow_only_where_no_other_way_gives_the_order()
 {
    let root = tasks_project("order-folds");
    let ids = plan_miniblog(&root);
    let top = id_of(&ids, "miniblog:miniblog").to_string();
    let made = vnoc_task(
        &root,
        &["plan", "--file", "-", "--json"],
        &big_plan(&top),
        None,
    );
    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    // the ids of the big plan too, by their keys, so that the goldens are the same every run
    let mut ids = ids;
    let made: Value = serde_json::from_slice(&made.stdout).unwrap();
    for t in made["answer"]["tasks"].as_array().unwrap() {
        ids.push((
            format!("big:{}", t["key"].as_str().unwrap_or("")),
            t["id"].as_str().unwrap().to_string(),
        ));
    }
    let mut core = list_core(&root, "2026-12-15");
    let list = core
        .request("vnoc/tasksList", json!({ "group": "plan", "show": "all" }))
        .unwrap();
    let id = |number: &str| list_row(&list, number)["id"].as_str().unwrap().to_string();
    let ask = |core: &mut Core, params: Value| core.request("vnoc/tasksOrder", params).unwrap();

    // the top, as it first opens: Miniblog's three open (likes has six leaves, no more than OPEN_AT), the four big ones folded; no card of a folded lane
    let first = ask(&mut core, json!({}));
    let mut kept = first.clone();
    kept["rev"] = json!(0);
    golden("task-order-folded.json", &kept, &ids);
    assert_eq!(
        order_lane_lines(&first),
        [
            "1 open 0",
            "2 open 0",
            "3 open 0",
            "4 folded 0",
            "5 folded 0",
            "6 folded 0",
            "7 folded 0"
        ]
    );
    assert_eq!(
        first["head"]["size"], "7 lanes · 215 leaves · 4 folded",
        "the head counts everything"
    );
    assert_eq!(first["head"]["chain_words"], "the longest chain: 11 leaves");
    let opened: Vec<String> = ["1", "2", "3"].iter().map(|n| id(n)).collect();
    let said: Vec<String> = first["open"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    assert_eq!(said, opened, "the core says which it opened");
    let lanes = first["lanes"].as_array().unwrap();
    assert!(
        lanes[3..]
            .iter()
            .all(|l| l["leaves"].as_array().unwrap().is_empty())
    );
    assert_eq!(lanes[3]["size"], 51);
    // 4: one leaf now (it makes the folder), five in each column from then to after that +8; 5 starts in then
    let from_then: Vec<String> = (1..=10).map(|c| format!("{c}:5")).collect();
    let four: Vec<String> = std::iter::once("0:1".to_string())
        .chain(from_then.clone())
        .collect();
    assert_eq!(order_band(&lanes[3]), four);
    assert_eq!(order_band(&lanes[4]), from_then);
    assert_eq!(lanes[3]["summary"], "51 leaves · 1 ready now");
    assert_eq!(
        lanes[4]["summary"],
        "50 leaves · waits on 4 Search the blog (5)"
    );
    // the arrows: the four of likes (it is open), none of the follows and the rename (they wait for nothing), and one from 4 to each of 5, 6, 7 that says 5 needs
    let arrows = order_arrow_lines(&first);
    assert_eq!(arrows.len(), 4 + 3, "{arrows:?}");
    for to in ["5", "6", "7"] {
        assert!(
            arrows.contains(&format!("4 → {to} · 5 needs")),
            "{arrows:?}"
        );
    }
    assert!(
        first["arrows"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|a| a["count_words"].is_string())
            .all(|a| a["from_band"] == true && a["to_band"] == true && a["count"] == 5)
    );
    // everything is still counted: the leaf that makes the folder is waited for by 200, and the size of the answer is what is open
    let size = serde_json::to_vec(&first).unwrap().len();
    assert!(size < 60_000, "the first answer at the top is {size} bytes");

    // 4 opened: its parts are lanes, 4.1 (the folder's leaf) open and 4.2 … 4.6 (10 each) folded; the arrows into 5 … 7 start at 4.1.1
    let four_id = id("4");
    let opened = ask(&mut core, json!({ "open": [four_id] }));
    assert_eq!(
        order_lane_lines(&opened),
        [
            "1 open 0",
            "2 open 0",
            "3 open 0",
            "4 open 0",
            "4.1 open 1",
            "4.2 folded 1",
            "4.3 folded 1",
            "4.4 folded 1",
            "4.5 folded 1",
            "4.6 folded 1",
            "5 folded 0",
            "6 folded 0",
            "7 folded 0"
        ]
    );
    assert_eq!(
        opened["lanes"][3]["leaves"].as_array().unwrap().len(),
        0,
        "its leaves are in its parts"
    );
    assert_eq!(opened["lanes"][4]["leaves"].as_array().unwrap().len(), 1);
    assert_eq!(opened["lanes"][5]["size"], 10);
    assert_eq!(
        opened["head"]["size"], "7 lanes · 215 leaves · 8 folded",
        "4.2 … 4.6, 5, 6 and 7"
    );
    assert_eq!(
        opened["head"]["chain_words"],
        "the longest chain: 11 leaves"
    );
    let arrows = order_arrow_lines(&opened);
    for to in ["5", "6", "7"] {
        assert!(
            arrows.contains(&format!("4.1.1 → {to} · 5 needs")),
            "{arrows:?}"
        );
    }
    assert_eq!(opened["lanes"][6]["summary"], "10 leaves · waits on 4.1.1");
    assert_eq!(
        opened["lanes"][10]["summary"],
        "50 leaves · waits on 4.1.1 (5)"
    );
    let folder = opened["lanes"][4]["leaves"][0].clone();
    assert_eq!(folder["number"], "4.1.1");
    assert_eq!(folder["waited_for"], 200, "counted over every need");

    // 4.2 opened too: 4.2.3 has one arrow in, from 4.2.2, while its panel still names both: the folder's leaf and the one before it
    let part = id("4.2");
    let both = ask(&mut core, json!({ "open": [four_id, part] }));
    assert_eq!(
        both["head"]["size"], "7 lanes · 215 leaves · 7 folded",
        "the mockup's second frame"
    );
    let into: Vec<String> = order_arrow_lines(&both)
        .into_iter()
        .filter(|a| a.ends_with("→ 4.2.3"))
        .collect();
    assert_eq!(into, ["4.2.2 → 4.2.3"]);
    let panel = core
        .request("vnoc/task", json!({ "id": id("4.2.3") }))
        .unwrap();
    let waits: Vec<&str> = panel["task"]["sections"]["waits_for"]["flat"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["row"]["number"].as_str().unwrap())
        .collect();
    assert!(
        waits.contains(&"4.2.2") && waits.contains(&"4.1.1"),
        "{waits:?}"
    );
    // a click on the leaf: its chain is over every need, and a folded lane lights only when a leaf of it is on it
    let leaf = id("4.2.3");
    let chain = ask(&mut core, json!({ "open": [four_id, part], "leaf": leaf }));
    let mut kept = chain.clone();
    kept["rev"] = json!(0);
    golden("task-order-opened.json", &kept, &ids);
    let lit: Vec<String> = chain["selection"]["lanes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    assert!(
        lit.contains(&four_id) && lit.contains(&part) && lit.contains(&id("4.1")),
        "{lit:?}"
    );
    assert!(
        !lit.contains(&id("4.3")) && !lit.contains(&id("5")),
        "the other lanes are not on it: {lit:?}"
    );

    // fold all, open all: the page's two buttons; and a lane the page folded by hand stays folded
    let none = ask(&mut core, json!({ "all": "fold" }));
    assert!(
        none["lanes"]
            .as_array()
            .unwrap()
            .iter()
            .all(|l| l["open"] == false)
    );
    let all = ask(
        &mut core,
        json!({ "all": "open", "folded": [id("5"), id("6"), id("7")] }),
    );
    assert_eq!(
        all["lanes"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|l| l["open"] == false)
            .count(),
        3
    );
    assert_eq!(all["head"]["leaves"], 215);
    // an id that is no task is refused with the reason
    let err = core
        .request("vnoc/tasksOrder", json!({ "open": ["no"] }))
        .unwrap_err();
    assert!(err.to_string().contains("no task id"), "{err}");
    core.finish();
}

// ---------------------------------------------------------------------------------------------------------------------------------- the Backlog (TK34b)

/// Miniblog with its three plans all proposed by an agent (nobody approved one), and three ideas added under the top task: the second and third about a node.
fn backlog_project(label: &str) -> (PathBuf, Vec<(String, String)>, Core, [String; 3]) {
    let root = tasks_project(label);
    let mut ids = plan_one(&root, "miniblog", "", None);
    let top = ids[0].1.clone();
    for file in ["likes", "follows", "rename"] {
        ids.extend(plan_one(&root, file, &top, Some("session-a")));
    }
    let mut core = list_core(&root, "2026-12-15");
    let mut add = |title: &str, about: Option<&str>| {
        let mut params = json!({ "verb": "add", "id": top, "title": title });
        if let Some(about) = about {
            params = json!({ "verb": "add", "id": "", "title": title, "about": about });
        }
        let done = core.request("vnoc/tasksDo", params).unwrap();
        assert_eq!(done["ok"], true, "{done}");
    };
    add("Comments can be edited", None);
    add("Tags on a post", Some("blog/models/tag.py"));
    add("Move the store to SQLite", Some("blog/store"));
    // the ideas' ids, as the Backlog has them: the tasks of its NEXT, in the order they were added
    let view = core.request("vnoc/tasksBacklog", json!({})).unwrap();
    let next: Vec<String> = backlog_section(&view, "next").unwrap()["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap().to_string())
        .collect();
    let [one, two, three]: [String; 3] = next.try_into().expect("three ideas");
    (root, ids, core, [one, two, three])
}

fn backlog_section<'a>(view: &'a Value, key: &str) -> Option<&'a Value> {
    view["lists"][0]["sections"]
        .as_array()
        .unwrap()
        .iter()
        .find(|s| s["key"] == key)
}

fn backlog_lines(view: &Value, key: &str) -> Vec<String> {
    backlog_section(view, key).map_or(Vec::new(), |s| {
        s["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["line"].as_str().unwrap().to_string())
            .collect()
    })
}

#[test]
fn three_ideas_are_below_the_line_in_their_order_not_planned_and_a_move_ranks_one_first() {
    let (_root, _ids, mut core, [one, two, three]) = backlog_project("backlog-ideas");
    let view = core.request("vnoc/tasksBacklog", json!({})).unwrap();
    assert_eq!(view["store"], true);
    let next = backlog_section(&view, "next").unwrap();
    assert_eq!(next["line_above"], true);
    assert_eq!(
        backlog_lines(&view, "next"),
        [
            "Comments can be edited",
            "Tags on a post",
            "Move the store to SQLite"
        ]
    );
    let rows = next["rows"].as_array().unwrap();
    assert_eq!(
        rows.iter()
            .map(|r| r["rank"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        [1, 2, 3]
    );
    assert!(
        rows.iter()
            .all(|r| r["words"] == "not planned" && r["idea"] == true)
    );
    // what each is about (`~`), and the line that hands it to an agent
    assert_eq!(rows[0]["about"], json!([]));
    assert_eq!(rows[1]["about"][0]["address"], "blog/models/tag.py");
    assert_eq!(rows[2]["about"][0]["address"], "blog/store");
    assert_eq!(
        rows[1]["plan_it"],
        format!("Plan task {two} as tasks: run `vnoc guide task`, then `vnoc task show {two}`")
    );
    // the three proposed plans are above the line, not among the ideas
    let proposed = backlog_lines(&view, "proposed");
    assert_eq!(
        proposed,
        ["Add likes", "Follow users", "Rename Post.body to text"]
    );
    assert!(backlog_section(&view, "in_work").is_none());
    assert_eq!(
        backlog_section(&view, "proposed").unwrap()["line_above"],
        false
    );
    assert_eq!(view["lists"][0]["owner"]["title"], "Miniblog");
    // the Overview's line of drafts counts the ideas and sends its click to the Backlog
    let overview = core.request("vnoc/tasksOverview", json!({})).unwrap();
    assert_eq!(overview["work"]["drafts"]["count"], 3);
    assert_eq!(overview["work"]["drafts"]["to"], "backlog");
    assert_eq!(
        overview["work"]["drafts"]["text"],
        "3 drafts, not planned yet"
    );
    assert_eq!(view["lists"][0]["add_under"], view["top"]);
    assert_eq!(view["head"]["counts"], "3 proposed · 3 ideas");
    // the third before the first ranks it first
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "move", "id": three, "before": one }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    let moved = core.request("vnoc/tasksBacklog", json!({})).unwrap();
    assert_eq!(
        backlog_lines(&moved, "next"),
        [
            "Move the store to SQLite",
            "Comments can be edited",
            "Tags on a post"
        ]
    );
    let _ = (one, two);
    core.finish();
}

#[test]
fn a_planned_idea_is_above_the_line_a_dropped_one_has_its_why_and_a_draft_part_is_never_an_idea() {
    let (root, ids, mut core, [one, two, three]) = backlog_project("backlog-planned");
    // an idea split by a plan written under it, by an agent: proposed, above the line, and no longer among the ideas
    let split = format!(
        "[[task]]\nkey = \"{two}\"\nplan = \"Tags on a post, and a page for each tag.\"\n[[task]]\nkey = \"t0\"\ntitle = \"Show a tag\"\n[[task]]\nkey = \"t1\"\nunder = \"t0\"\ncreates = \"blog/api/tags.py::show_tag\"\nnode-kind = \"function\"\ndescription = \"the page of one tag\"\n"
    );
    let out = vnoc_task(
        &root,
        &["plan", "--file", "-", "--under", &two],
        &split,
        Some("session-b"),
    );
    assert!(
        out.status.success(),
        "{}{}",
        String::from_utf8_lossy(&out.stderr),
        String::from_utf8_lossy(&out.stdout)
    );
    // one idea dropped, with a why
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "drop", "id": three, "line": "SQLite is for later" }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    // a draft part inside a task: added under a part of likes
    let part = id_of(&ids, "likes:show").to_string();
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "add", "id": part, "title": "Paging of likes" }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    core.wait_for_tasks_rev(store_rev(&root));
    let view = core.request("vnoc/tasksBacklog", json!({})).unwrap();
    assert_eq!(backlog_lines(&view, "next"), ["Comments can be edited"]);
    assert_eq!(
        backlog_lines(&view, "proposed"),
        [
            "Add likes",
            "Follow users",
            "Rename Post.body to text",
            "Tags on a post"
        ]
    );
    let dropped = backlog_section(&view, "dropped").unwrap();
    assert_eq!(dropped["folded"], true);
    assert_eq!(dropped["rows"][0]["line"], "Move the store to SQLite");
    assert_eq!(dropped["rows"][0]["why"], "SQLite is for later");
    assert_eq!(dropped["rows"][0]["plan_it"], Value::Null);
    // the draft part is in no section
    let everything: Vec<String> = ["in_work", "proposed", "next", "dropped", "done"]
        .iter()
        .flat_map(|k| backlog_lines(&view, k))
        .collect();
    assert!(
        !everything.contains(&"Paging of likes".to_string()),
        "{everything:?}"
    );
    let _ = one;
    // approving the planned idea moves it to IN WORK
    let done = core
        .request("vnoc/tasksDo", json!({ "verb": "approve", "id": two }))
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    let after = core.request("vnoc/tasksBacklog", json!({})).unwrap();
    assert_eq!(backlog_lines(&after, "in_work"), ["Tags on a post"]);
    core.finish();
}

#[test]
fn the_backlog_is_the_golden_file_and_a_plan_without_a_top_task_has_a_list_of_its_units_and_no_place_for_an_idea()
 {
    let (_root, mut ids, mut core, [one, two, three]) = backlog_project("backlog-golden");
    // the ideas' ids are made when the test runs: the golden names them
    ids.push(("idea:comments".to_string(), one));
    ids.push(("idea:tags".to_string(), two));
    ids.push(("idea:sqlite".to_string(), three));
    let mut view = core.request("vnoc/tasksBacklog", json!({})).unwrap();
    view["rev"] = json!(0);
    golden("task-backlog.json", &view, &ids);
    // any task with tasks under it has the list of its own: its children
    let likes = id_of(&ids, "likes:likes").to_string();
    let inside = core
        .request("vnoc/tasksBacklog", json!({ "focus": likes }))
        .unwrap();
    assert_eq!(inside["lists"].as_array().unwrap().len(), 1);
    assert_eq!(inside["lists"][0]["owner"]["id"], likes.as_str());
    assert_eq!(inside["lists"][0]["add_under"], likes.as_str());
    // a leaf has none
    let leaf = id_of(&ids, "likes:like").to_string();
    let at_leaf = core
        .request("vnoc/tasksBacklog", json!({ "focus": leaf }))
        .unwrap();
    assert_eq!(at_leaf["lists"], json!([]));
    assert!(
        at_leaf["empty"]
            .as_str()
            .unwrap()
            .contains("a leaf has no ideas")
    );
    core.finish();

    // a plan whose only task is a leaf: no task has tasks under it, so the list is of that task alone, and an idea has nowhere to go
    let root = tasks_project("backlog-no-top");
    let one = "[[task]]\nkey = \"solo\"\ntitle = \"Solo feature\"\ndescription = \"one feature, on its own\"\ncreates = \"blog/solo.py::solo\"\nnode-kind = \"function\"\n";
    let out = vnoc_task(&root, &["plan", "--file", "-"], one, None);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut core = list_core(&root, "2026-12-15");
    let view = core.request("vnoc/tasksBacklog", json!({})).unwrap();
    assert_eq!(view["lists"][0]["owner"], Value::Null);
    assert_eq!(view["lists"][0]["add_under"], Value::Null);
    assert!(
        view["lists"][0]["add_refused"]
            .as_str()
            .unwrap()
            .contains("has none")
    );
    assert_eq!(backlog_lines(&view, "in_work"), ["Solo feature"]);
    core.finish();
}

#[test]
fn a_plan_of_a_thousand_tasks_is_one_backlog_in_the_time_a_list_may_take() {
    let root = tasks_project("backlog-1000");
    let out = vnoc_task(
        &root,
        &["plan", "--file", "-"],
        &thousand_tasks_plan(),
        None,
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let count = std::fs::read_dir(tasks::store_dir(&root).join("tasks"))
        .unwrap()
        .count();
    let mut core = list_core(&root, "2026-12-15");
    let started = std::time::Instant::now();
    let first = core.request("vnoc/tasksBacklog", json!({})).unwrap();
    let cold = started.elapsed();
    assert_eq!(first["lists"][0]["sections"][0]["count"], 10, "ten units");
    let started = std::time::Instant::now();
    let again = core.request("vnoc/tasksBacklog", json!({})).unwrap();
    let kept = started.elapsed();
    eprintln!(
        "[measure] backlog of {count} tasks: the first answer {cold:?}, the same ask again {kept:?}"
    );
    assert_eq!(again, first);
    let budget = if cfg!(debug_assertions) {
        std::time::Duration::from_secs(5)
    } else {
        std::time::Duration::from_millis(200)
    };
    assert!(
        cold < budget,
        "[measure] one backlog of {count} tasks took {cold:?}; the budget is {budget:?}"
    );
    core.finish();
}

/// The cards of a Board, in the order a page draws them: lane by lane, column by column.
fn board_cards(view: &Value) -> Vec<&Value> {
    view["lanes"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|l| l["cells"].as_array().unwrap().iter())
        .flat_map(|c| c["cards"].as_array().unwrap().iter())
        .collect()
}

fn board_card<'a>(view: &'a Value, number: &str) -> &'a Value {
    board_cards(view)
        .into_iter()
        .find(|c| c["number"] == number)
        .unwrap_or_else(|| {
            panic!(
                "no card {number} on the Board: {:?}",
                board_cards(view)
                    .iter()
                    .map(|c| (c["number"].clone(), c["column"].clone()))
                    .collect::<Vec<_>>()
            )
        })
}

/// The column the List's word for a state is in: the one the Board puts a leaf of that state in.
fn column_of_word(state: &str) -> Option<&'static str> {
    match state {
        "ready" | "waiting" => Some("todo"),
        "doing" => Some("doing"),
        "needs you" => Some("needs-you"),
        "review" => Some("review"),
        "done" => Some("done"),
        _ => None,
    }
}

#[test]
fn the_board_at_the_top_has_a_card_for_a_unit_in_the_column_it_rolls_up_to_the_proposed_line_with_approve_and_no_column_for_a_draft()
 {
    let (root, ids) = tasks_planned("board-top");
    let top = id_of(&ids, "miniblog:miniblog").to_string();
    let mut core = list_core(&root, "2026-12-15");
    // an idea: a draft under the project's task, which is no card and no line
    let done = core
        .request(
            "vnoc/tasksDo",
            json!({ "verb": "add", "id": top, "title": "Comments can be edited" }),
        )
        .unwrap();
    assert_eq!(done["ok"], true, "{done}");
    let mut board = core.request("vnoc/tasksBoard", json!({})).unwrap();
    assert_eq!(board["store"], true);
    assert_eq!(board["head"]["show"], "cards");
    assert_eq!(board["head"]["title"], "Miniblog");
    assert_eq!(board["head"]["size"], "3 tasks · 14 leaves");
    let columns = board["columns"].as_array().unwrap();
    assert_eq!(
        columns
            .iter()
            .map(|c| (
                c["key"].as_str().unwrap(),
                c["title"].as_str().unwrap(),
                c["yours"].as_bool().unwrap()
            ))
            .collect::<Vec<_>>(),
        [
            ("todo", "Todo", false),
            ("doing", "Doing", false),
            ("needs-you", "Needs you", true),
            ("review", "Review", true),
            ("done", "Done", false),
        ]
    );
    // *Add likes* has a leaf in review: its card is in *Review*, the column that most needs a look; the rest are none
    let cards = board_cards(&board);
    assert_eq!(cards.len(), 1, "{cards:?}");
    assert_eq!(
        (cards[0]["number"].as_str(), cards[0]["line"].as_str()),
        (Some("1"), Some("Add likes"))
    );
    assert_eq!(cards[0]["column"], "review");
    assert_eq!(cards[0]["kind"], "parent");
    let counts: Vec<(&str, u64)> = columns
        .iter()
        .map(|c| (c["key"].as_str().unwrap(), c["count"].as_u64().unwrap()))
        .collect();
    assert_eq!(
        counts,
        [
            ("todo", 0),
            ("doing", 0),
            ("needs-you", 0),
            ("review", 1),
            ("done", 0)
        ]
    );
    assert_eq!(columns[2]["empty"], "nothing waits for you");
    // *Follow users* and the rename are plans nobody approved: one line each, with the panel's *Approve*
    let proposed = board["proposed"].as_array().unwrap();
    assert_eq!(
        proposed
            .iter()
            .map(|p| p["number"].as_str().unwrap())
            .collect::<Vec<_>>(),
        ["2", "3"]
    );
    for line in proposed {
        let verbs: Vec<&str> = line["buttons"]
            .as_array()
            .unwrap()
            .iter()
            .map(|b| b["verb"].as_str().unwrap())
            .collect();
        assert_eq!(verbs, ["approve"], "only the Approve of the panel: {line}");
        assert_eq!(line["buttons"][0]["label"], "Approve");
        assert!(
            line["words"].as_str().unwrap().starts_with("proposed by "),
            "{}",
            line["words"]
        );
    }
    assert_eq!(
        proposed[0]["words"]
            .as_str()
            .unwrap()
            .rsplit_once(" · ")
            .unwrap()
            .1,
        "3 leaves"
    );
    // a draft is on no column and no line
    assert!(
        !serde_json::to_string(&board)
            .unwrap()
            .contains("Comments can be edited")
    );
    board["rev"] = json!(0); // the number of writes is not what is kept
    golden("task-board.json", &board, &ids);
    core.finish();
}

#[test]
fn the_board_focused_on_likes_with_leaves_puts_each_leaf_in_the_column_of_the_state_the_list_says_ready_cards_first_and_the_waiting_ones_after_with_what_they_wait_for()
 {
    let (root, ids) = tasks_planned("board-leaves");
    let likes = id_of(&ids, "likes:likes").to_string();
    let mut core = list_core(&root, "2026-12-15");
    let mut board = core
        .request(
            "vnoc/tasksBoard",
            json!({ "focus": likes, "show": "leaves" }),
        )
        .unwrap();
    let list = core
        .request(
            "vnoc/tasksList",
            json!({ "focus": likes, "show": "leaves" }),
        )
        .unwrap();
    assert_eq!(board["head"]["show"], "leaves");
    assert_eq!(board["focus"], likes);
    // the lanes are the focus's children: the two parts of the task
    let heads: Vec<&str> = board["lanes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["head"]["number"].as_str().unwrap())
        .collect();
    assert_eq!(heads, ["1.1", "1.2"]);
    // each leaf is in the column of the state the List says for it
    let mut seen = 0;
    for row in list_rows(&list) {
        let number = row["number"].as_str().unwrap();
        let want = column_of_word(row["state"].as_str().unwrap());
        let card = board_cards(&board)
            .into_iter()
            .find(|c| c["number"] == number);
        assert_eq!(
            card.map(|c| c["column"].as_str().unwrap()),
            want,
            "{number} is {}",
            row["state"]
        );
        seen += 1;
    }
    assert_eq!(seen, 6);
    assert_eq!(
        board_card(&board, "1.1.1")["column"],
        "review",
        "the leaf in review"
    );
    assert_eq!(board_card(&board, "1.1.2")["column"], "doing");
    assert_eq!(
        board_card(&board, "1.1.2")["right"]["text"],
        "claude-A",
        "who has it"
    );
    assert_eq!(board_card(&board, "1.2.3")["column"], "todo");
    assert_eq!(board_card(&board, "1.2.3")["waiting"], false);
    // a waiting leaf is dim and says what it waits for, in the words of its row
    let waiting = board_card(&board, "1.2.1");
    assert_eq!(waiting["waiting"], true);
    assert_eq!(waiting["right"]["text"], "needs 1.1.2");
    // 1.1.3 writes into the new file 1.1.2 writes into: that is no order, so it waits for nothing and is ready
    assert_eq!(board_card(&board, "1.1.3")["waiting"], false);
    assert!(board_card(&board, "1.1.3")["right"].is_null());
    // in *Todo* no ready card is after a waiting one, in any lane
    for lane in board["lanes"].as_array().unwrap() {
        let flags: Vec<bool> = lane["cells"][0]["cards"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["waiting"].as_bool().unwrap())
            .collect();
        assert!(flags.windows(2).all(|w| !w[0] || w[1]), "{flags:?}");
    }
    // the column counts add up to the leaves that are on the Board
    let counts: Vec<u64> = board["columns"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["count"].as_u64().unwrap())
        .collect();
    assert_eq!(counts, [4, 1, 0, 1, 0]);
    board["rev"] = json!(0);
    golden("task-board-leaves.json", &board, &ids);

    // one level under the task, as cards: a part that only waits is in *Todo*, dim, and says what it waits for outside itself
    let cards = core
        .request("vnoc/tasksBoard", json!({ "focus": likes }))
        .unwrap();
    assert_eq!(
        board_cards(&cards)
            .iter()
            .map(|c| (c["number"].as_str().unwrap(), c["column"].as_str().unwrap()))
            .collect::<Vec<_>>(),
        [("1.2", "todo"), ("1.1", "review")],
        "in the lane's cells: Todo first, then the ready and the waiting ones in it"
    );
    let show_them = board_card(&cards, "1.2");
    assert_eq!(show_them["waiting"], true);
    assert!(
        show_them["right"]["text"]
            .as_str()
            .unwrap()
            .starts_with("needs 1.1"),
        "{}",
        show_them["right"]
    );
    assert_eq!(
        cards["lanes"].as_array().unwrap().len(),
        1,
        "one lane with no head"
    );
    assert_eq!(cards["lanes"][0]["head"], Value::Null);
    core.finish();
}

#[test]
fn two_cards_meet_where_their_touches_meet_and_only_when_both_are_on_the_board() {
    let (root, ids) = tasks_planned("board-meets");
    let rename = id_of(&ids, "rename:rename").to_string();
    let mut core = list_core(&root, "2026-12-15");
    // before the rename is approved it is the proposed line: it is no card, and nothing meets it
    let before = core
        .request("vnoc/tasksBoard", json!({ "show": "leaves" }))
        .unwrap();
    assert!(
        board_cards(&before)
            .iter()
            .all(|c| c["number"].as_str().unwrap().starts_with("1."))
    );
    assert_eq!(board_card(&before, "1.2.2")["meets"], json!([]));
    assert!(
        before["proposed"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["id"] == rename)
    );
    // approved, its leaf `3.2.4` is a card, and it changes `rank_posts`, which `1.2.2` changes
    let out = vnoc_task(&root, &["approve", &rename], "", None);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let after = core
        .request("vnoc/tasksBoard", json!({ "show": "leaves" }))
        .unwrap();
    let meets = &board_card(&after, "1.2.2")["meets"];
    assert_eq!(meets.as_array().unwrap().len(), 1, "{meets}");
    assert_eq!(meets[0]["number"], "3.2.4");
    assert_eq!(meets[0]["nodes"], json!(["blog/feed.py::rank_posts"]));
    assert_eq!(
        board_card(&after, "3.2.4")["meets"][0]["number"],
        "1.2.2",
        "it goes both ways"
    );
    // `Like` reads `Post`, which the rename's `post` leaf changes: *read while changed* is a meeting too
    let like = &board_card(&after, "1.1.1")["meets"];
    assert_eq!(like.as_array().unwrap().len(), 1, "{like}");
    assert_eq!(like[0]["number"], "3.1");
    assert_eq!(like[0]["nodes"], json!(["blog/models/post.py::Post"]));
    // a leaf that touches no node of another card meets nothing
    assert_eq!(board_card(&after, "1.1.2")["meets"], json!([]));
    // a card that is a parent meets through its leaves
    let cards = core.request("vnoc/tasksBoard", json!({})).unwrap();
    assert_eq!(board_card(&cards, "1")["meets"][0]["number"], "3");
    assert_eq!(board_card(&cards, "3")["meets"][0]["number"], "1");
    assert!(
        after["proposed"]
            .as_array()
            .unwrap()
            .iter()
            .all(|p| p["id"] != rename),
        "approved, it left the line"
    );
    core.finish();
}

#[test]
fn a_project_with_no_store_has_no_board_and_says_so_and_a_way_to_show_that_is_none_is_refused() {
    let root = tasks_project("board-none");
    let (mut core, _) = tasks_core(&root);
    let none = core.request("vnoc/tasksBoard", json!({})).unwrap();
    assert_eq!(none["store"], false);
    assert_eq!(none["lanes"], json!([]));
    assert!(none["message"].as_str().unwrap().contains("vnoc task plan"));
    let refused = core.request("vnoc/tasksBoard", json!({ "show": "grid" }));
    assert!(refused.unwrap_err().to_string().contains("cards · leaves"));
    core.finish();
}

#[test]
fn a_plan_of_a_thousand_tasks_is_one_board_in_the_time_a_list_may_take() {
    let root = tasks_project("board-1000");
    let out = vnoc_task(
        &root,
        &["plan", "--file", "-"],
        &thousand_tasks_plan(),
        None,
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let count = std::fs::read_dir(tasks::store_dir(&root).join("tasks"))
        .unwrap()
        .count();
    let mut core = list_core(&root, "2026-12-15");
    let budget = if cfg!(debug_assertions) {
        std::time::Duration::from_secs(5)
    } else {
        std::time::Duration::from_millis(200)
    };
    for (show, cards) in [("cards", 10), ("leaves", 900)] {
        let started = std::time::Instant::now();
        let first = core
            .request("vnoc/tasksBoard", json!({ "show": show }))
            .unwrap();
        let cold = started.elapsed();
        assert!(
            board_cards(&first).len() >= cards,
            "{show}: {} cards",
            board_cards(&first).len()
        );
        let started = std::time::Instant::now();
        let again = core
            .request("vnoc/tasksBoard", json!({ "show": show }))
            .unwrap();
        let kept = started.elapsed();
        eprintln!(
            "[measure] board of {count} tasks, show {show}: {} cards, the first answer {cold:?} ({} bytes), the same ask again {kept:?}",
            board_cards(&first).len(),
            serde_json::to_vec(&first).unwrap().len()
        );
        assert_eq!(again, first);
        assert!(
            cold < budget,
            "[measure] one board of {count} tasks (show {show}) took {cold:?}; the budget is {budget:?}"
        );
    }
    core.finish();
}

/// `tools/tasks-try`'s `bigPlan`, as a plan file: four tasks of new code under `blog/gen/`, five parts each, ten leaves in each part, every leaf creating a function of its own. The first task starts with
/// a part of one leaf that creates the folder `blog/gen`, which the plan names itself: the core makes no task for it, and every leaf of the four tasks waits for it. The files are implied, with no task of their own.
fn big_plan(top: &str) -> String {
    let units = [
        ("search", "Search the blog", "feature", Some("2026-12-20")),
        ("tags", "Tag posts", "feature", Some("2027-01-15")),
        ("export", "Export a blog", "chore", None),
        ("stats", "Count what is read", "feature", None),
    ];
    let mut out = Vec::new();
    for (u, (key, title, kind, due)) in units.iter().enumerate() {
        let due_line = due.map_or(String::new(), |d| format!("due = \"{d}\"\n"));
        out.push(format!(
            "[[task]]\nkey = \"{key}\"\nunder = \"{top}\"\ntitle = \"{title}\"\nkind = \"{kind}\"\n{due_line}"
        ));
        if u == 0 {
            // first, because a leaf that writes in a folder comes after the one that creates it
            out.push(
                "[[task]]\nkey = \"folder\"\nunder = \"search\"\ntitle = \"Make the folder\"\n\n[[task]]\nkey = \"folder-0\"\nunder = \"folder\"\ncreates = \"blog/gen\"\nnode-kind = \"folder\"\ndescription = \"the folder every made-up unit writes into\"\n".to_string(),
            );
        }
        for p in 0..5 {
            out.push(format!(
                "[[task]]\nkey = \"{key}-{p}\"\nunder = \"{key}\"\ntitle = \"{title}, part {}\"\n",
                p + 1
            ));
            for l in 0..10 {
                let own = if u == 0 && p == 0 && l == 0 {
                    "due = \"2027-02-01\"\n"
                } else {
                    ""
                };
                // each step builds on the one before it: what it reads is what it waits for
                let builds = if l > 0 {
                    format!(
                        "\n[[task.reads]]\nnode = \"blog/gen/{key}_{p}.py::{key}_{p}_step_{}\"\nwhy = \"builds on the step before it\"\n",
                        l - 1
                    )
                } else {
                    String::new()
                };
                out.push(format!(
                    "[[task]]\nkey = \"{key}-{p}-{l}\"\nunder = \"{key}-{p}\"\ncreates = \"blog/gen/{key}_{p}.py::{key}_{p}_step_{l}\"\nnode-kind = \"function\"\ndescription = \"step {} of part {} of {}\"\n{own}{builds}",
                    l + 1,
                    p + 1,
                    title.to_lowercase()
                ));
            }
        }
    }
    out.join("\n")
}

/// The ids and the lines of one block of a panel's waits, as the page draws them: a row is `number`, a group is `number (count) words` and its items one level in.
fn wait_lines(items: &Value, depth: usize, out: &mut Vec<String>) {
    for item in items.as_array().unwrap() {
        let number = item["row"]["number"].as_str().unwrap_or("");
        if item["kind"] == "group" {
            out.push(format!(
                "{}{number} ({}) {}",
                "  ".repeat(depth),
                item["count"],
                item["words"].as_str().unwrap()
            ));
            wait_lines(&item["items"], depth + 1, out);
        } else {
            out.push(format!("{}{number}", "  ".repeat(depth)));
        }
    }
}

#[test]
fn the_waits_of_a_panel_are_grouped_by_where_the_tasks_are_and_a_group_opens_one_level_at_a_time() {
    let root = tasks_project("waits-grouped");
    let ids = plan_miniblog(&root);
    let top = id_of(&ids, "miniblog:miniblog").to_string();
    let made = vnoc_task(
        &root,
        &["plan", "--file", "-", "--json"],
        &big_plan(&top),
        None,
    );
    assert!(
        made.status.success(),
        "{}",
        String::from_utf8_lossy(&made.stderr)
    );
    let mut core = list_core(&root, "2026-12-15");
    let list = core
        .request("vnoc/tasksList", json!({ "group": "plan", "show": "all" }))
        .unwrap();
    let id = |number: &str| list_row(&list, number)["id"].as_str().unwrap().to_string();
    let panel = |core: &mut Core, number: &str| {
        let answer = core
            .request("vnoc/task", json!({ "id": id(number) }))
            .unwrap();
        answer["task"].clone()
    };

    // the leaf that makes the folder (the plan names it; the core makes none): the 200 leaves of the four tasks wait for it, as groups, and the files in between are implied, with no task
    let folder = panel(&mut core, "4.1.1");
    let waited = &folder["sections"]["waited_for_by"];
    assert_eq!(waited["flat"].as_array().unwrap().len(), 200);
    assert_eq!(
        folder["counts"]["waited_for_by"], 200,
        "the count is the flat list's"
    );
    let mut lines = Vec::new();
    wait_lines(&waited["tree"], 0, &mut lines);
    let top_level: Vec<&str> = lines
        .iter()
        .filter(|l| !l.starts_with(' '))
        .map(String::as_str)
        .collect();
    assert_eq!(
        top_level,
        [
            "4.2 (10) 10 wait for this",
            "4.3 (10) 10 wait for this",
            "4.4 (10) 10 wait for this",
            "4.5 (10) 10 wait for this",
            "4.6 (10) 10 wait for this",
            "5 (50) 50 wait for this",
            "6 (50) 50 wait for this",
            "7 (50) 50 wait for this",
        ],
        "{lines:#?}"
    );
    // the counts add up to the flat list: a row is one
    let sum: u64 = waited["tree"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["count"].as_u64().unwrap_or(1))
        .sum();
    assert_eq!(sum, 200);
    // 5 opens to its parts, each a group that opens to its tasks: only what waits is in it
    let five = waited["tree"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["row"]["number"] == "5")
        .unwrap();
    let mut inner = Vec::new();
    wait_lines(&five["items"], 0, &mut inner);
    assert_eq!(inner.len(), 5 + 50, "five parts, and ten leaves in each");
    assert_eq!(inner[0], "5.1 (10) 10 wait for this");
    assert_eq!(inner[1], "  5.1.1");

    // the other side: a leaf of 5.1 waits for one task, which is its own row
    let waiter = panel(&mut core, "5.1.1");
    let mut waits = Vec::new();
    wait_lines(&waiter["sections"]["waits_for"]["tree"], 0, &mut waits);
    assert_eq!(
        waiter["sections"]["waits_for"]["flat"]
            .as_array()
            .unwrap()
            .len(),
        waits.len()
    );

    // Miniblog's own panels: every group is one task, so the tree has the flat list's rows, in the plan's order (the flat list keeps the order of the needs)
    let save = panel(&mut core, "1.1.2");
    let mut by = Vec::new();
    wait_lines(&save["sections"]["waited_for_by"]["tree"], 0, &mut by);
    assert_eq!(by, ["1.2.1"]);
    let flat: Vec<&str> = save["sections"]["waited_for_by"]["flat"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["row"]["number"].as_str().unwrap())
        .collect();
    assert_eq!(flat, ["1.2.1"]);
}
