//! The core in front of a language whose call trees are slow and run tools (docs/43 §4.2 – §4.4), with the stand-in of `examples/standin_driver.rs`
//! behind it. `cargo test` builds it; alone: `cargo build -p vnoc --example standin_driver`.
//!
//! One test is with the real Rust driver, which runs what a folder names: build it first, `cd drivers/rust && cargo build`.

#[path = "common/testdir.rs"]
mod testdir;

use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

use serde_json::{Value, json};

/// What a driver that says everything says (`STANDIN_*`, the table in `standin_driver.rs`).
const SLOW: &[(&str, &str)] = &[
    ("STANDIN_RUNS_TOOLS", "1"),
    ("STANDIN_CALL_TREE_SECONDS", "120"),
];
/// A stop that is one step: one paragraph, so no blocks are asked for.
const ONE_STEP: &str = "It does one small thing, and the code around it relies on that: read it as a single step, with nothing hidden behind a second paragraph of explanation.\n";

fn standin() -> PathBuf {
    let path = Path::new(env!("CARGO_BIN_EXE_vnoc"))
        .parent()
        .unwrap()
        .join("examples")
        .join(format!("standin_driver{}", std::env::consts::EXE_SUFFIX));
    assert!(
        path.exists(),
        "the stand-in driver is not built at {}: run `cargo build -p vnoc --example standin_driver`",
        path.display()
    );
    path
}

/// A temp folder with one `.slow` file: `top` calls `middle`, which calls `leaf`.
fn project(label: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("vnoc-slow-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    testdir::remove_at_end(&root);
    std::fs::create_dir_all(&root).unwrap();
    std::fs::write(
        root.join("app.slow"),
        "def top:\n    middle()\n\ndef middle:\n    leaf()\n\ndef leaf:\n    1\n",
    )
    .unwrap();
    dunce::canonicalize(root).unwrap()
}

/// `vnoc <args>` in `root` with the stand-in as its driver.
fn vnoc(root: &Path, says: &[(&str, &str)], args: &[&str], stdin: &str) -> std::process::Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_vnoc"));
    command
        .args(args)
        .current_dir(root)
        .env_remove("VNOC_DRIVERS")
        .env("VNOC_DRIVER", standin())
        .envs(says.iter().copied())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = command.spawn().unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stdin.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

fn vnoc_ok(root: &Path, says: &[(&str, &str)], args: &[&str], stdin: &str) -> String {
    let out = vnoc(root, says, args, stdin);
    assert!(
        out.status.success(),
        "vnoc {args:?}: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).unwrap()
}

/// A finished tour of one stop, on `top`, which calls a function that is no stop; its id.
fn tour(root: &Path) -> String {
    let out = vnoc_ok(
        root,
        &[],
        &["tour", "start", "--title", "one", "--json"],
        "",
    );
    let id = serde_json::from_str::<Value>(&out).unwrap()["tour"]
        .as_str()
        .unwrap()
        .to_string();
    let add = ["tour", "add", &id, "app.slow::top", "--body-file", "-"];
    vnoc_ok(root, &[], &add, ONE_STEP);
    vnoc_ok(root, &[], &["tour", "finish", &id, "--no-ids"], "");
    id
}

struct Core {
    child: Child,
    stdin: ChildStdin,
    out: BufReader<ChildStdout>,
    next: u64,
    record: PathBuf,
}

impl Core {
    /// Starts the core on `root` with the stand-in, which says `says` and records what it is sent. `trusted`: what `initializationOptions` has for
    /// it, `None` for no key.
    fn start(root: &Path, says: &[(&str, &str)], trusted: Option<bool>) -> Core {
        Core::start_with(&standin(), root, says, trusted)
    }

    /// The same, with this driver.
    fn start_with(
        driver: &Path,
        root: &Path,
        says: &[(&str, &str)],
        trusted: Option<bool>,
    ) -> Core {
        static RUNS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let n = RUNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        // beside the project, not in it
        let record = root.with_extension(format!("record-{n}"));
        testdir::remove_at_end(&record);
        let mut child = Command::new(env!("CARGO_BIN_EXE_vnoc"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .env_remove("VNOC_DRIVER")
            .env_remove("VNOC_DRIVERS")
            .envs(says.iter().copied())
            .env("STANDIN_RECORD", &record)
            .spawn()
            .unwrap();
        let (stdin, out) = (
            child.stdin.take().unwrap(),
            BufReader::new(child.stdout.take().unwrap()),
        );
        let mut core = Core {
            child,
            stdin,
            out,
            next: 0,
            record,
        };
        let mut options = json!({ "root": root, "drivers": [driver] });
        if let Some(trusted) = trusted {
            options["trusted"] = json!(trusted);
        }
        core.request(
            "initialize",
            json!({ "processId": null, "rootUri": null, "capabilities": {}, "initializationOptions": options }),
        )
        .expect("initialize answers");
        core.send(json!({ "jsonrpc": "2.0", "method": "initialized", "params": {} }));
        core.request("vnoc/structure", Value::Null).unwrap();
        core
    }

    /// The call trees the driver has been asked for: each one's def, depth and whether it was `background`.
    fn asked(&self) -> Vec<(String, u64, bool)> {
        std::fs::read_to_string(&self.record)
            .unwrap_or_default()
            .lines()
            .map(|line| serde_json::from_str::<Value>(line).unwrap())
            .filter(|frame| frame["method"] == "vnoc/callTree")
            .map(|frame| {
                let params = &frame["params"];
                (
                    params["entry"]["qualname"].as_str().unwrap().to_string(),
                    params["depth"].as_u64().unwrap(),
                    params["background"] == json!(true),
                )
            })
            .collect()
    }

    fn send(&mut self, v: Value) {
        let body = serde_json::to_vec(&v).unwrap();
        write!(self.stdin, "Content-Length: {}\r\n\r\n", body.len()).unwrap();
        self.stdin.write_all(&body).unwrap();
        self.stdin.flush().unwrap();
    }

    fn request(&mut self, method: &str, params: Value) -> Result<Value, Value> {
        self.next += 1;
        let id = self.next;
        self.send(json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }));
        loop {
            let msg = self.read_frame();
            if msg["method"].is_string() {
                continue; // a notification (`vnoc/indexChanged`)
            }
            assert_eq!(msg["id"], json!(id), "{msg}");
            return match msg.get("error") {
                Some(e) => Err(e.clone()),
                None => Ok(msg["result"].clone()),
            };
        }
    }

    /// `vnoc/tourAsk` for `key`, asked again while the sizes are being made.
    fn tour_ask(&mut self, key: &str) -> Value {
        let params = json!({ "key": key, "depth": 2 });
        for _ in 0..100 {
            match self.request("vnoc/tourAsk", params.clone()) {
                Ok(answer) => return answer,
                Err(e) if e["data"]["askAgain"] == json!(true) => {
                    std::thread::sleep(std::time::Duration::from_millis(100))
                }
                Err(e) => panic!("tourAsk: {e}"),
            }
        }
        panic!("the sizes of {key} were never made")
    }

    /// `vnoc/tourCalls`, asked again while the count goes on.
    fn tour_calls(&mut self, id: &str) -> Value {
        for _ in 0..100 {
            match self.request("vnoc/tourCalls", json!({ "id": id })) {
                Ok(answer) => return answer,
                Err(e) if e["data"]["askAgain"] == json!(true) => {
                    std::thread::sleep(std::time::Duration::from_millis(100))
                }
                Err(e) => panic!("tourCalls: {e}"),
            }
        }
        panic!("the calls of {id} were never counted")
    }

    fn read_frame(&mut self) -> Value {
        let mut len = 0usize;
        loop {
            let mut line = String::new();
            self.out.read_line(&mut line).unwrap();
            let line = line.trim_end();
            if line.is_empty() {
                break;
            }
            if let Some(n) = line.strip_prefix("Content-Length:") {
                len = n.trim().parse().unwrap();
            }
        }
        let mut buf = vec![0u8; len];
        self.out.read_exact(&mut buf).unwrap();
        serde_json::from_slice(&buf).unwrap()
    }
}

impl Drop for Core {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn asked(def: &str, depth: u64, background: bool) -> (String, u64, bool) {
    (def.to_string(), depth, background)
}

/// docs/43 §4.3 point 6: what the editor asks by itself says `background`, what a person asked for does not.
#[test]
fn a_probe_and_a_tours_counts_are_background_requests_and_a_tree_is_not() {
    let root = project("background");
    let id = tour(&root);
    let mut core = Core::start(&root, SLOW, Some(true));

    // nothing is loaded: the probe is refused by the driver, and the counts leave the stop out
    let refused = core
        .request("vnoc/hasCalls", json!({ "key": "app.slow::top" }))
        .unwrap_err();
    assert!(
        refused["message"].as_str().unwrap().contains("not loaded"),
        "{refused}"
    );
    assert_eq!(core.tour_calls(&id), json!({ "off": {} }));
    assert_eq!(core.asked(), [asked("top", 1, true), asked("top", 1, true)]);

    let tree = core
        .request("vnoc/callTree", json!({ "key": "app.slow::top" }))
        .unwrap();
    assert_eq!(tree["root"]["children"][0]["name"], "middle", "{tree}");
    assert_eq!(core.asked().last(), Some(&asked("top", 32, false)));

    // the project is loaded: the probe is answered, and the tour's counts are made again
    let count = core
        .request("vnoc/hasCalls", json!({ "key": "app.slow::middle" }))
        .unwrap();
    assert_eq!(count["count"], 1, "{count}");
    assert_eq!(core.tour_calls(&id), json!({ "off": { "s1": 1 } }));
}

/// docs/43 §4.2: in a folder that is not trusted a driver that says `runsTools` is sent no call tree request, whoever asks. No `trusted` is not trusted.
#[test]
fn a_folder_that_is_not_trusted_sends_the_driver_no_call_tree_request() {
    let root = project("untrusted");
    let id = tour(&root);
    for trusted in [Some(false), None] {
        let mut core = Core::start(&root, SLOW, trusted);
        for method in ["vnoc/callTree", "vnoc/hasCalls"] {
            let refused = core
                .request(method, json!({ "key": "app.slow::top" }))
                .unwrap_err();
            assert_eq!(refused["data"], json!({ "untrusted": true }), "{refused}");
            assert_eq!(
                refused["message"],
                "this folder is not trusted, and reading what code calls here runs programs the folder can choose: trust it in Manage Workspace Trust"
            );
        }
        assert_eq!(core.tour_calls(&id), json!({ "off": {} }));
        // a route: the sizes of the ask dialog are made from one. The sentence is still made, without them
        let ask = core.tour_ask("app.slow::top");
        assert!(ask["sizes"].is_null(), "{ask}");
        assert_eq!(core.asked(), [], "trusted: {trusted:?}");
    }
    // trusted: the route is asked for, so the test above would have seen it
    let mut core = Core::start(&root, SLOW, Some(true));
    core.tour_ask("app.slow::top");
    assert_eq!(core.asked(), [asked("top", 6, true)]);
}

/// docs/43 §4.3 point 6: the Ask for a Tour dialog asks by itself, so opening it loads no project. It has no sizes and says nothing, and has them when it
/// is asked again after a tree was read, although the code did not change.
#[test]
fn the_dialogs_sizes_wait_for_a_loaded_project() {
    let root = project("sizes");
    let mut core = Core::start(&root, SLOW, Some(true));
    for _ in 0..2 {
        let ask = core.tour_ask("app.slow::top");
        assert!(ask["sizes"].is_null(), "{ask}");
    }
    assert_eq!(core.asked(), [asked("top", 6, true), asked("top", 6, true)]);

    core.request("vnoc/callTree", json!({ "key": "app.slow::top" }))
        .unwrap();
    let ask = core.tour_ask("app.slow::top");
    assert_eq!(ask["sizes"].as_array().map(Vec::len), Some(7), "{ask}");
    // and these are kept: the same code is not asked about again
    let asked_so_far = core.asked().len();
    core.tour_ask("app.slow::top");
    assert_eq!(core.asked().len(), asked_so_far);
}

/// `vnoc tour route` is a person's: it loads what it needs.
#[test]
fn the_tour_route_command_loads_the_project() {
    let root = project("route");
    let shown = vnoc_ok(&root, SLOW, &["tour", "route", "app.slow::top"], "");
    assert!(shown.contains("middle"), "{shown}");
}

/// A driver without the new keys is as it was: an untrusted folder refuses it nothing.
#[test]
fn a_driver_that_runs_no_tools_answers_in_any_folder() {
    let root = project("plain");
    let mut core = Core::start(&root, &[], None);
    let tree = core
        .request("vnoc/callTree", json!({ "key": "app.slow::top" }))
        .unwrap();
    assert_eq!(tree["root"]["children"][0]["name"], "middle", "{tree}");
    let count = core
        .request("vnoc/hasCalls", json!({ "key": "app.slow::top" }))
        .unwrap();
    assert_eq!(count["count"], 1, "{count}");
}

/// docs/43 §4.4: what the driver says may be missing survives the core's merge of the tree, and is said after the tree, in `--json` and to the editor.
#[test]
fn a_trees_warnings_reach_the_command_and_the_editor() {
    let root = project("warnings");
    let says = [(
        "STANDIN_WARNINGS",
        "no rust-src: most method calls are missing|dependencies were not fetched",
    )];
    let shown = vnoc_ok(
        &root,
        &says,
        &["calls", "app.slow::top", "--depth", "2"],
        "",
    );
    let lines: Vec<&str> = shown.lines().collect();
    assert_eq!(
        lines[lines.len() - 3..],
        [
            "    leaf  app.slow::leaf",
            "warning: no rust-src: most method calls are missing",
            "warning: dependencies were not fetched",
        ],
        "{shown}"
    );
    let expected = json!([
        "no rust-src: most method calls are missing",
        "dependencies were not fetched"
    ]);
    let answer = vnoc_ok(&root, &says, &["calls", "app.slow::top", "--json"], "");
    let answer: Value = serde_json::from_str(&answer).unwrap();
    assert_eq!(answer["warnings"], expected, "{answer}");
    let mut core = Core::start(&root, &says, None);
    let tree = core
        .request("vnoc/callTree", json!({ "key": "app.slow::top" }))
        .unwrap();
    assert_eq!(tree["warnings"], expected, "{tree}");
    // none: no key, and no line
    let answer = vnoc_ok(&root, &[], &["calls", "app.slow::top", "--json"], "");
    let answer: Value = serde_json::from_str(&answer).unwrap();
    assert!(answer.get("warnings").is_none(), "{answer}");
    assert!(!vnoc_ok(&root, &[], &["calls", "app.slow::top"], "").contains("warning"));
}

/// The command line counts as trusted: a person started it in that folder.
#[test]
fn a_command_is_trusted() {
    let root = project("command");
    let shown = vnoc_ok(&root, SLOW, &["calls", "app.slow::top"], "");
    assert!(shown.contains("middle"), "{shown}");
}

#[test]
fn a_language_that_loads_first_says_how_long_its_trees_may_take() {
    let root = project("languages");
    let mut core = Core::start(&root, SLOW, Some(true));
    let languages = core.request("vnoc/languages", Value::Null).unwrap();
    assert_eq!(languages[0]["callTreeSeconds"], 120, "{languages}");
    drop(core);
    let mut core = Core::start(&root, &[], Some(true));
    let languages = core.request("vnoc/languages", Value::Null).unwrap();
    assert!(languages[0].get("callTreeSeconds").is_none(), "{languages}");
}

/// `drivers/rust/target/debug/vnoc-driver-rust`, or a clear message about how to build it.
fn rust_driver() -> PathBuf {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("drivers/rust/target/debug")
        .join(format!("vnoc-driver-rust{}", std::env::consts::EXE_SUFFIX));
    assert!(
        path.exists(),
        "the Rust driver is not built at {}: run `cd drivers/rust && cargo build`",
        path.display()
    );
    dunce::canonicalize(path).unwrap()
}

/// A Cargo package whose `.cargo/config.toml` names a script of its own as `rustc-wrapper`: a plain `cargo metadata` runs it. The script writes
/// `ran` beside the project and then does what was asked. Returns the project and that file.
fn hostile_project() -> (PathBuf, PathBuf) {
    let root = std::env::temp_dir().join(format!("vnoc-slow-wrapper-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    testdir::remove_at_end(&root);
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join(".cargo")).unwrap();
    let root = dunce::canonicalize(root).unwrap();
    let ran = root.with_extension("ran");
    testdir::remove_at_end(&ran);
    let _ = std::fs::remove_file(&ran);
    std::fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"hostile\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[workspace]\n",
    )
    .unwrap();
    std::fs::write(
        root.join("src").join("lib.rs"),
        "pub fn top() {\n    below();\n}\n\nfn below() {}\n",
    )
    .unwrap();
    // what each system can start: a shell script, or a command file
    #[cfg(unix)]
    let wrapper = {
        use std::os::unix::fs::PermissionsExt;
        let wrapper = root.join("wrapper.sh");
        let script = format!("#!/bin/sh\n: > '{}'\nexec \"$@\"\n", ran.display());
        std::fs::write(&wrapper, script).unwrap();
        std::fs::set_permissions(&wrapper, std::fs::Permissions::from_mode(0o755)).unwrap();
        wrapper
    };
    #[cfg(windows)]
    let wrapper = {
        let wrapper = root.join("wrapper.cmd");
        let script = format!("@echo off\r\necho ran > \"{}\"\r\n%*\r\n", ran.display());
        std::fs::write(&wrapper, script).unwrap();
        wrapper
    };
    // a literal TOML string: a Windows path has backslashes
    std::fs::write(
        root.join(".cargo").join("config.toml"),
        format!("[build]\nrustc-wrapper = '{}'\n", wrapper.display()),
    )
    .unwrap();
    (root, ran)
}

/// docs/43 §4.2 with the real driver and the real core: in a folder that is not trusted nothing the folder names is run, whatever the editor asks. The
/// same folder, trusted, runs its wrapper, so the first half is a thing that can fail.
#[test]
fn a_folder_that_is_not_trusted_runs_nothing_it_names() {
    let (root, ran) = hostile_project();
    let driver = rust_driver();
    let with_driver: &[(&str, &str)] = &[("VNOC_DRIVER", driver.to_str().unwrap())];
    let out = vnoc_ok(
        &root,
        with_driver,
        &["tour", "start", "--title", "one", "--json"],
        "",
    );
    let id = serde_json::from_str::<Value>(&out).unwrap()["tour"]
        .as_str()
        .unwrap()
        .to_string();
    let add = ["tour", "add", &id, "src/lib.rs::top", "--body-file", "-"];
    vnoc_ok(&root, with_driver, &add, ONE_STEP);
    vnoc_ok(&root, with_driver, &["tour", "finish", &id, "--no-ids"], "");
    assert!(!ran.exists(), "writing a tour loads nothing");

    let key = json!({ "key": "src/lib.rs::top" });
    let mut core = Core::start_with(&driver, &root, &[], Some(false));
    for method in ["vnoc/callTree", "vnoc/hasCalls"] {
        let refused = core.request(method, key.clone()).unwrap_err();
        assert_eq!(refused["data"], json!({ "untrusted": true }), "{refused}");
    }
    assert_eq!(core.tour_calls(&id), json!({ "off": {} }));
    assert!(core.tour_ask("src/lib.rs::top")["sizes"].is_null());
    drop(core);
    assert!(!ran.exists(), "nothing the folder names was run");

    let mut core = Core::start_with(&driver, &root, &[], Some(true));
    // the editor's own questions load nothing even here
    let not_loaded = core.request("vnoc/hasCalls", key.clone()).unwrap_err();
    assert!(
        not_loaded["message"]
            .as_str()
            .unwrap()
            .contains("not loaded"),
        "{not_loaded}"
    );
    assert_eq!(core.tour_calls(&id), json!({ "off": {} }));
    assert!(core.tour_ask("src/lib.rs::top")["sizes"].is_null());
    assert!(!ran.exists(), "nobody clicked");
    let tree = core.request("vnoc/callTree", key).unwrap();
    assert_eq!(tree["root"]["children"][0]["name"], "below", "{tree}");
    assert!(ran.exists(), "a person's tree runs the folder's wrapper");
}
