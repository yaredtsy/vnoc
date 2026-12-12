//! `vnoc task plan | add | edit | move | need | export | import | list | show | turn | outline` and `vnoc show <node> --rules` as processes, on **Miniblog**
//! (`docs/29-tasks/build/01-order.md` §4) copied into a temp repository outside this one. The store is made by running `plan` on the files of
//! `tests/fixtures/miniblog-plan/`; what `plan` cannot make (a leaf in review, a claim, a question) is written into the store by hand after it. These are the first tests that run `IndexCode` on the fixture: a touch's
//! node is found, a ghost is not, and CONTEXT says where each node is.
//!
//! Needs the Python driver built first (`VNOC_DRIVER=<path>`), as `cli.rs` does. Nothing here needs the TypeScript driver.
//! `VNOC_BLESS=1 cargo test -p vnoc --test task` writes the golden files again; read them before they are committed.

#[path = "common/tasks.rs"]
mod tasks;
#[path = "common/testdir.rs"]
mod testdir;

use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::sync::Mutex;

use serde_json::Value;

// ------------------------------------------------------------------------------------------------------------ the plan, made by `plan`

/// The id each task of the fixture has when it is printed in a golden file, by the file it is in and its key. The store makes its ids at random, so
/// what a test prints and what it types are mapped (every id has four characters: nothing moves).
const STABLE: &[(&str, &str)] = &[
    ("miniblog:miniblog", "m0a1"),
    ("likes:likes", "k1a0"),
    ("likes:store", "k1b0"),
    ("likes:like", "k1b1"),
    ("likes:save", "k1b2"),
    ("likes:count", "k1b3"),
    ("likes:show", "k1c0"),
    ("likes:router", "k1c1"),
    ("likes:rank", "k1c2"),
    ("likes:router ripple", "k1d1"),
    ("likes:new folders and files", "k1s0"),
    ("likes:+ blog/store/likes.py", "k1s1"),
    ("follows:follows", "f2w0"),
    ("follows:user", "f2w1"),
    ("follows:feed", "f2w2"),
    ("follows:test", "f2w3"),
    ("rename:rename", "d3r0"),
    ("rename:post", "d3r1"),
    ("rename:post ripple", "d3r2"),
];

/// A copy of Miniblog with its store, and the ids of the store.
#[derive(Clone)]
struct Project {
    root: PathBuf,
    /// (stable, real)
    ids: Vec<(String, String)>,
}

impl std::ops::Deref for Project {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.root
    }
}

/// Who a command is by, for a test: a terminal cannot be had in a process test, so you is `--as you`, and an agent has the variable Claude Code sets
/// and a session.
#[derive(Clone, Copy)]
enum By {
    You,
    Agent(&'static str),
    /// no flag, no variable, no terminal
    Nobody,
}

impl Project {
    fn real(&self, arg: &str) -> String {
        self.ids
            .iter()
            .find(|(stable, _)| stable == arg)
            .map_or_else(|| arg.to_string(), |(_, real)| real.clone())
    }

    /// The id the store gave to the task the file calls `key`, by its stable name.
    fn id(&self, stable: &str) -> String {
        self.real(stable)
    }

    /// Text a golden file has, as the store has it: every stable id as its real one.
    fn real_text(&self, text: &str) -> String {
        let mut out = text.to_string();
        for (stable, real) in &self.ids {
            out = out.replace(stable.as_str(), real);
        }
        out
    }

    /// Output as a golden file has it: every real id as its stable one.
    fn stable(&self, text: &str) -> String {
        let mut out = text.to_string();
        for (stable, real) in &self.ids {
            out = out.replace(real.as_str(), stable);
        }
        out
    }

    fn command(&self, args: &[&str]) -> Command {
        let real: Vec<String> = args.iter().map(|a| self.real(a)).collect();
        vnoc(
            &self.root,
            &real.iter().map(String::as_str).collect::<Vec<_>>(),
        )
    }

    fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }

    /// Standard output of a command that must work, with nothing on standard error; ids as the goldens have them.
    fn ok(&self, args: &[&str]) -> String {
        let out = self.run(args);
        let err = self.stable(&text(&out.stderr));
        assert_eq!(code(&out), 0, "{args:?}: {err}");
        assert!(out.stderr.is_empty(), "{args:?}: {err}");
        self.stable(&text(&out.stdout))
    }

    fn json(&self, args: &[&str]) -> Value {
        let mut all = args.to_vec();
        all.push("--json");
        serde_json::from_str(&self.ok(&all)).unwrap()
    }

    /// Standard error of an `Output`, ids as the goldens have them.
    fn said(&self, out: &Output) -> String {
        self.stable(&text(&out.stderr))
    }

    /// `plan` with a file of the fixture (its `TOP` is the id of Miniblog), as `by`. Gives the process, so that a test may look at a refusal.
    fn plan_text(&self, file: &str, by: By, extra: &[&str]) -> Output {
        let body =
            std::fs::read_to_string(tests_dir().join("fixtures/miniblog-plan").join(file)).unwrap();
        self.plan_body(&body, by, extra)
    }

    fn plan_body(&self, body: &str, by: By, extra: &[&str]) -> Output {
        let top = self
            .ids
            .iter()
            .find(|(s, _)| s == "m0a1")
            .map(|(_, r)| r.clone())
            .unwrap_or_default();
        let body = body.replace("\"TOP\"", &format!("\"{top}\""));
        let mut args: Vec<String> = ["task", "plan", "--file", "-"]
            .iter()
            .map(ToString::to_string)
            .collect();
        args.extend(extra.iter().map(|a| self.real(a)));
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        let mut command = vnoc(&self.root, &refs);
        match by {
            By::You => {
                command.args(["--as", "you"]);
            }
            By::Agent(session) => {
                command
                    .env("CLAUDECODE", "1")
                    .env("CLAUDE_CODE_SESSION_ID", session);
            }
            By::Nobody => {}
        }
        tasks::with_stdin(command, &body)
    }

    /// The id of the task a `--json` answer calls `key`.
    fn plan_json_id(&self, out: &Output, key: &str) -> String {
        let value: Value = serde_json::from_slice(&out.stdout).unwrap();
        value["answer"]["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["key"] == key)
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string()
    }

    /// Plans a file of the fixture and remembers the ids it made, by their stable names.
    fn plan(&mut self, file: &str, by: By) {
        let out = self.plan_text(file, by, &["--json"]);
        assert_eq!(code(&out), 0, "{file}: {}", text(&out.stderr));
        let value: Value = serde_json::from_slice(&out.stdout).unwrap();
        let name = file.trim_end_matches(".toml");
        for task in value["answer"]["tasks"].as_array().unwrap() {
            let key = task["key"].as_str().unwrap_or("");
            let id = task["id"].as_str().unwrap();
            if let Some((_, stable)) = STABLE.iter().find(|(k, _)| *k == format!("{name}:{key}")) {
                self.ids.push((stable.to_string(), id.to_string()));
            }
        }
    }
}

/// Miniblog in a temp repository, with its notes and its plan: the top task, the likes unit by you, the follows unit and the rename unit by an agent
/// (so they are proposed). What `plan` cannot make is written by hand: one leaf of likes in review, one doing with a question, one handed back. The
/// copy is made once per test, and its folder goes at the end of the test.
fn build(root: PathBuf) -> Project {
    tasks::miniblog_copy(&root, &tests_dir().join("fixtures/miniblog"));
    put_notes(&root);
    // the docs the likes unit points at are files of the repository
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::write(root.join("docs/likes.md"), "# Likes\n").unwrap();
    std::fs::write(root.join("docs/style.md"), "# Style\n").unwrap();
    let mut p = Project {
        root,
        ids: Vec::new(),
    };
    // the top task has no `TOP` to hang on
    let out = p.plan_text("miniblog.toml", By::You, &["--json"]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    p.ids.push((
        "m0a1".to_string(),
        value["answer"]["tasks"][0]["id"]
            .as_str()
            .unwrap()
            .to_string(),
    ));
    p.plan("likes.toml", By::You);
    p.plan("follows.toml", By::Agent("session-b"));
    p.plan("rename.toml", By::Agent("session-b"));
    let root = p.root.clone();
    tasks::fix_times(&root);
    // what the work verbs will make: a leaf in review, one doing and asking, one handed back
    let like = p.id("k1b1");
    tasks::set_state(&root, &like, "review");
    tasks::append_log(
        &root,
        &like,
        concat!(
            r#"{"type":"finish","id":"e2","by":"claude-A","at":"2026-12-01T11:00:00Z","round":1,"changed":"Like holds user_id and post_id","check":{"command":"pytest tests/test_posts.py","exit":0,"tail":"13 passed"}}"#,
            "\n"
        ),
    );
    let save = p.id("k1b2");
    tasks::set_state(&root, &save, "doing");
    tasks::patch_task(&root, &save, |t| {
        format!(
            "{t}\n[claim]\nwho = \"claude-A\"\nworktree = \"/work/likes\"\nbranch = \"likes\"\nsince = 2026-12-01T10:00:00Z\n"
        )
    });
    tasks::append_log(
        &root,
        &save,
        concat!(
            r#"{"type":"ask","id":"e2","by":"claude-A","at":"2026-12-01T10:30:00Z","text":"may a user like their own post?","options":["yes","no"],"pick":1,"why":"the plan does not say","kind":"question"}"#,
            "\n"
        ),
    );
    let count = p.id("k1b3");
    tasks::append_log(
        &root,
        &count,
        concat!(
            r#"{"type":"claim","id":"e2","by":"claude-B","at":"2026-12-01T10:00:00Z","who":"claude-B","worktree":"/work/likes-2","branch":"likes-counts"}"#,
            "\n",
            r#"{"type":"handoff","id":"e3","by":"claude-B","at":"2026-12-01T10:40:00Z","why":"out-of-context","next":"write test_count_likes first","tried":"a SQL count: the store is a dictionary","watch-out":"a post that does not exist"}"#,
            "\n",
        ),
    );
    p
}
// ------------------------------------------------------------------------------------------------------------ harness

fn tests_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests")
}

fn repo_root() -> PathBuf {
    dunce::canonicalize(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")).unwrap()
}

/// As `cli.rs` finds it: `VNOC_DRIVER`, else the debug build in `drivers/python`.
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

/// A fresh temp folder with symlinks resolved, outside this repository.
fn scratch(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("vnoc-task-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    testdir::remove_at_end(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dunce::canonicalize(dir).unwrap()
}

fn vnoc(cwd: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_vnoc"));
    cmd.current_dir(cwd)
        .env_remove("VNOC_DRIVER")
        .env_remove("VNOC_DRIVERS")
        .env_remove("VNOC_LOG")
        .env_remove("CLAUDECODE")
        .env_remove("AI_AGENT")
        .env_remove("VNOC_AGENT")
        .env_remove("CLAUDE_CODE_SESSION_ID")
        .env_remove("NO_COLOR")
        .env_remove("CLICOLOR")
        .env_remove("CLICOLOR_FORCE")
        .stdin(Stdio::null());
    cmd.arg("--driver").arg(driver_path()).args(args);
    cmd
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn code(out: &Output) -> i32 {
    out.status.code().unwrap_or(-1)
}

fn run(root: &Path, args: &[&str]) -> Output {
    vnoc(root, args).output().unwrap()
}

/// Standard output of a command that must work, with nothing on standard error.
fn ok(root: &Path, args: &[&str]) -> String {
    let out = run(root, args);
    assert_eq!(code(&out), 0, "{args:?}: {}", text(&out.stderr));
    assert!(out.stderr.is_empty(), "{args:?}: {}", text(&out.stderr));
    text(&out.stdout)
}

/// What a note was attached with: the node, the title, the tags, and the words.
fn attach(root: &Path, node: &str, title: &str, tags: &[&str], body: &str) -> PathBuf {
    let mut args = vec![
        "doc",
        "new",
        node,
        "--title",
        title,
        "--body-file",
        "-",
        "--author",
        "test",
    ];
    for tag in tags {
        args.push("--tag");
        args.push(tag);
    }
    let out = tasks::with_stdin(vnoc(root, &args), body);
    assert_eq!(code(&out), 0, "doc new {node}: {}", text(&out.stderr));
    // the file the note is in is the last word of its output that ends `.md`
    let said = text(&out.stdout);
    let file = said
        .split_whitespace()
        .rfind(|w| w.ends_with(".md"))
        .unwrap_or_else(|| panic!("no file in {said}"));
    let path = Path::new(file);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        root.join(path)
    }
}

/// The notes of the project: rules on folders, a skill, notes that are no rules. `blog/models` has none of its own.
fn put_notes(root: &Path) {
    let init = run(root, &["init"]);
    assert_eq!(code(&init), 0, "{}", text(&init.stderr));
    attach(
        root,
        "blog",
        "Layout",
        &["rule"],
        "Tests live in tests/, one file per part.\nOne folder per part of the blog.\n",
    );
    let stores = attach(
        root,
        "blog/store",
        "Stores",
        &["rule"],
        "A store is a class with put, get and all.\nNothing outside blog/store/ reads the dictionary.\n",
    );
    tasks::add_skills(&stores, &["store-contract"]);
    attach(
        root,
        "blog/api/app.py",
        "App wiring",
        &["rule"],
        "create_app registers every router, in the order of the parts.\n",
    );
    attach(
        root,
        "blog/store/base.py::Store",
        "Why a dictionary",
        &["decision"],
        "The store is a dictionary on purpose: no database yet.\n",
    );
    attach(
        root,
        "blog/store/base.py::Store",
        "put returns the id",
        &["plan"],
        "Every put returns the id it saved.\n",
    );
}

fn blessing() -> bool {
    std::env::var_os("VNOC_BLESS").is_some()
}

/// A golden file: the text a command printed. `VNOC_BLESS=1` writes it again.
fn golden(name: &str, actual: &str) {
    let path = tests_dir().join("golden").join(name);
    if blessing() {
        std::fs::write(&path, actual).unwrap();
    }
    let expected = std::fs::read_to_string(&path)
        .unwrap_or_else(|_| panic!("tests/golden/{name} (VNOC_BLESS=1 writes it)"));
    assert_eq!(
        actual, expected,
        "`{name}` changed: bless it on purpose (VNOC_BLESS=1), read it, and say so in the commit"
    );
}

fn golden_json(name: &str, actual: &Value) {
    golden(
        name,
        &(serde_json::to_string_pretty(actual).unwrap() + "\n"),
    );
}

/// A project for each test that writes: its own folder, which goes at the end of the test.
fn project(label: &str) -> Project {
    build(scratch(label))
}

/// One project for every test that only reads: the tests do not change it, and the first to need it makes it. The folder goes when the test binary ends.
fn shared() -> Project {
    static ROOT: Mutex<Option<Project>> = Mutex::new(None);
    let mut slot = ROOT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = slot.as_ref() {
        return p.clone();
    }
    let dir = std::env::temp_dir().join(format!("vnoc-task-shared-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    testdir::remove_at_exit(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let p = build(dunce::canonicalize(&dir).unwrap());
    *slot = Some(p.clone());
    p
}

// ------------------------------------------------------------------------------------------------------------ the golden files

#[test]
fn list_is_the_golden_file_in_text_and_in_json() {
    let root = shared();
    golden("task-list.txt", &root.ok(&["task", "list"]));
    golden_json("task-list.json", &root.json(&["task", "list"]));
}

#[test]
fn list_of_one_task_is_one_level_under_it() {
    let root = shared();
    golden("task-list-one.txt", &root.ok(&["task", "list", "k1a0"]));
}

#[test]
fn show_is_the_golden_file_in_text_and_in_json() {
    let root = shared();
    golden("task-show.txt", &root.ok(&["task", "show", "k1b3"]));
    golden_json("task-show.json", &root.json(&["task", "show", "k1b3"]));
}

#[test]
fn show_of_a_parent_has_its_plan_and_its_children_as_rows() {
    let root = shared();
    golden("task-show-parent.txt", &root.ok(&["task", "show", "k1a0"]));
}

#[test]
fn show_of_a_waiting_leaf_says_what_it_waits_for_and_who_has_that() {
    let root = shared();
    golden("task-show-waiting.txt", &root.ok(&["task", "show", "k1c1"]));
}

#[test]
fn show_of_a_leaf_that_writes_under_notes_prints_what_it_is_told() {
    let root = shared();
    // the rules of `blog/` and `blog/store/`, the skill they name, the unit's rules, the project's, and a context node's notes
    golden("task-show-told.txt", &root.ok(&["task", "show", "k1b2"]));
    golden(
        "task-show-rules.txt",
        &root.ok(&["task", "show", "k1b2", "--rules"]),
    );
}

#[test]
fn show_of_a_step_as_a_prompt_to_paste() {
    let root = shared();
    golden(
        "task-show-prompt.txt",
        &root.ok(&["task", "show", "k1b0", "--prompt"]),
    );
}

#[test]
fn turn_is_the_golden_file_the_longest_waiting_first() {
    let root = shared();
    golden("task-turn.txt", &root.ok(&["task", "turn"]));
}

#[test]
fn outline_is_the_tree_with_states_keys_and_one_line_each() {
    let root = shared();
    golden(
        "task-outline.txt",
        &root.ok(&["task", "outline", "--nodes"]),
    );
}

#[test]
fn show_of_a_node_with_rules_prints_the_rules_that_reach_it_and_no_task_is_asked() {
    let root = shared();
    golden(
        "show-rules.txt",
        &ok(
            &root,
            &["show", "blog/store/memory.py::MemoryStore", "--rules"],
        ),
    );
}

// ------------------------------------------------------------------------------------------------------------ what the answers hold

#[test]
fn json_has_schema_1_and_every_part_of_the_brief_as_a_key() {
    let root = shared();
    let brief = root.json(&["task", "show", "k1b3"]);
    assert_eq!(brief["schema"], 1);
    assert_eq!(brief["command"], "task show");
    for key in [
        "head", "under", "handoff", "plan", "write", "ripple", "context", "leave", "check",
        "waits", "children", "rules", "skills", "docs", "with", "more",
    ] {
        assert!(
            brief.get(key).is_some(),
            "the brief has no `{key}`: {brief}"
        );
    }
    for command in [["task", "list"], ["task", "turn"], ["task", "outline"]] {
        let value = root.json(&command);
        assert_eq!(value["schema"], 1, "{command:?}");
    }
}

#[test]
fn a_touchs_node_is_found_and_a_ghost_is_not_and_context_says_where_each_is() {
    let root = shared();
    let brief = root.json(&["task", "show", "k1b3"]);
    let context = brief["context"].as_array().unwrap();
    let by_node = |node: &str| {
        context
            .iter()
            .find(|c| c["node"] == node)
            .unwrap_or_else(|| panic!("{node} not in {context:?}"))
    };
    let store = by_node("blog/store/base.py::Store");
    assert_eq!(
        store["whereabouts"], "here",
        "a node of the code is here: {store}"
    );
    let like = by_node("blog/models/like.py::Like");
    assert_eq!(
        like["whereabouts"], "planned",
        "a node nothing has yet is a ghost: {like}"
    );
    assert_eq!(
        like["by"], "1.1.1",
        "and the leaf that creates it is named: {like}"
    );
    // the node's own notes come with it, by title
    assert_eq!(
        store["notes"],
        serde_json::json!(["put returns the id", "Why a dictionary"])
    );
    // `blog/store/likes.py` has two leaves in it, so the core appended a leaf that creates it: nothing is implied for `count_likes`
    let write = &brief["write"][0];
    assert_eq!(write["node"], "blog/store/likes.py::count_likes");
    assert!(write["implied"].is_null(), "{write}");
    // a file that does not exist yet, which nothing creates and one leaf alone writes in, is for that leaf to create
    let router = root.json(&["task", "show", "k1c1"]);
    assert_eq!(
        router["write"][0]["implied"],
        "blog/api/likes.py does not exist yet: create it"
    );
}

#[test]
fn a_folder_with_no_note_of_its_own_under_one_with_a_rule_note_is_found_without_an_id() {
    let root = shared();
    // `blog/models` has no note and, so, no ID of its own
    let models = root.json(&["show", "blog/models", "--no-code"]);
    let node = &models["results"][0];
    assert!(node["node_id"].is_null(), "blog/models has an ID: {node}");
    assert_eq!(node["docs"].as_array().unwrap().len(), 0);
    // the rule of `blog/` reaches a leaf that writes in it
    let brief = root.json(&["task", "show", "k1b1"]);
    let rules: Vec<String> = brief["rules"]["code"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["from"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(rules, vec!["blog".to_string()], "{brief}");
    // and `vnoc show <node> --rules`, which asks no task, says the same
    let shown = root.json(&["show", "blog/models", "--rules"]);
    assert_eq!(shown["results"][0]["rules"][0]["on"], "blog");
}

#[test]
fn what_a_task_is_told_comes_in_the_order_of_model_09_and_each_line_has_its_source() {
    let root = shared();
    let brief = root.json(&["task", "show", "k1b2"]);
    let from = |part: &str| -> Vec<String> {
        brief["rules"][part]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["from"].as_str().unwrap().to_string())
            .collect()
    };
    // the code's first, the top first; then the work's, the top first
    assert_eq!(from("code"), vec!["blog", "blog/store"]);
    assert_eq!(
        from("work"),
        vec!["this work: Miniblog", "this work: Add likes"]
    );
    // the skill that a rule note names
    assert_eq!(brief["skills"][0]["name"], "store-contract");
    assert_eq!(
        brief["skills"][0]["because"],
        "from the rules of blog/store"
    );
}

#[test]
fn the_documents_of_a_task_are_its_own_the_ones_it_names_and_those_marked_always() {
    let root = shared();
    // k1a0 holds three documents: `likes`, `style` (always) and `api-notes`. Its own, all three
    let own = root.json(&["task", "show", "k1a0"]);
    assert_eq!(own["docs"]["list"].as_array().unwrap().len(), 3);
    // a task that names none sees the one marked always
    let leaf = root.json(&["task", "show", "k1b3"]);
    let names: Vec<&str> = leaf["docs"]["list"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["style"]);
}

/// Every id the store has, as it is in the folder.
fn real_ids(root: &Path) -> Vec<String> {
    let mut ids: Vec<String> = std::fs::read_dir(tasks::store_dir(root).join("tasks"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    ids.sort();
    ids
}

#[test]
fn a_start_of_an_id_is_enough_when_one_task_has_it() {
    let root = shared();
    let all = real_ids(&root);
    let real = root.id("d3r0");
    // the shortest start that no other id has
    let start = (1..=real.len())
        .map(|n| &real[..n])
        .find(|s| all.iter().filter(|i| i.starts_with(s)).count() == 1)
        .unwrap();
    let by_start = root.json(&["task", "show", start]);
    assert_eq!(by_start["head"]["id"], "d3r0");
    assert_eq!(
        root.ok(&["task", "show", start]),
        root.ok(&["task", "show", "d3r0"])
    );
}

#[test]
fn an_id_that_no_task_has_is_exit_2_with_the_nearest_ids_and_one_that_several_start_lists_them() {
    let root = shared();
    // the id of `count`, with its last character another one that no task has
    let real = root.id("k1b3");
    let all = real_ids(&root);
    let wrong = "0123456789abcdefghjkmnpqrstvwxyz"
        .chars()
        .map(|c| format!("{}{c}", &real[..real.len() - 1]))
        .find(|w| !all.contains(w))
        .unwrap();
    let out = root.run(&["task", "show", &wrong]);
    assert_eq!(code(&out), 2);
    let said = root.said(&out);
    assert!(said.contains(&format!("no task {wrong}")), "{said}");
    assert!(said.contains("did you mean"), "{said}");
    assert!(said.contains("k1b3"), "{said}");
    // a start that several ids have: the first character that two ids share
    let first = all
        .iter()
        .map(|i| i.chars().next().unwrap())
        .find(|c| all.iter().filter(|i| i.starts_with(*c)).count() > 1)
        .unwrap()
        .to_string();
    let out = root.run(&["task", "show", &first]);
    assert_eq!(code(&out), 2);
    let said = root.said(&out);
    let n = all.iter().filter(|i| i.starts_with(&first)).count();
    assert!(
        said.contains(&format!("\"{first}\" starts {n} tasks")),
        "{said}"
    );
    for id in all.iter().filter(|i| i.starts_with(&first)) {
        assert!(said.contains(&root.stable(id)), "{said}");
    }
    // `--json` says the same, as one value
    let out = root.run(&["task", "show", &wrong, "--json"]);
    assert_eq!(code(&out), 2);
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["error"]["why"], "no_task");
}

#[test]
fn prompt_is_for_a_step_and_a_leaf_is_refused_with_the_command_that_works() {
    let root = shared();
    let out = root.run(&["task", "show", "k1b3", "--prompt"]);
    assert_eq!(code(&out), 2);
    assert!(
        root.said(&out).contains("is not a step"),
        "{}",
        root.said(&out)
    );
}

#[test]
fn colours_are_off_when_it_is_not_a_terminal_and_on_when_asked() {
    let root = shared();
    for args in [
        &["task", "list"][..],
        &["task", "show", "k1b3"],
        &["task", "turn"],
        &["task", "outline"],
    ] {
        assert!(!root.ok(args).contains('\u{1b}'), "{args:?} painted a pipe");
    }
    let mut painted = args_with_color(&["task", "show", "k1b3"]);
    painted.push("always".to_string());
    let out = root
        .command(&painted.iter().map(String::as_str).collect::<Vec<_>>())
        .output()
        .unwrap();
    assert!(
        text(&out.stdout).contains('\u{1b}'),
        "--color always paints"
    );
}

fn args_with_color(args: &[&str]) -> Vec<String> {
    let mut all: Vec<String> = args.iter().map(ToString::to_string).collect();
    all.push("--color".to_string());
    all
}

// ------------------------------------------------------------------------------------------------------------ a read changes nothing

#[test]
fn list_in_a_project_with_no_store_is_one_line_exit_0_and_makes_no_folder() {
    let root = scratch("nostore");
    tasks::miniblog_copy(&root, &tests_dir().join("fixtures/miniblog"));
    let before: Vec<_> = std::fs::read_dir(root.join(".git"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name())
        .collect();
    for args in [
        &["task", "list"][..],
        &["task", "turn"],
        &["task", "outline"],
    ] {
        let said = ok(&root, args);
        assert_eq!(
            said, "no tasks yet: `vnoc task plan --file …` or `vnoc task add`\n",
            "{args:?}"
        );
    }
    assert!(
        !root.join(".git/vnoc").exists(),
        "a read made the store's folder"
    );
    assert!(!root.join(".vnoc").exists(), "a read made .vnoc");
    let after: Vec<_> = std::fs::read_dir(root.join(".git"))
        .unwrap()
        .flatten()
        .map(|e| e.file_name())
        .collect();
    assert_eq!(before, after);
    // `show` of an id has no task to find: exit 2, and the same line
    let out = run(&root, &["task", "show", "k1b3"]);
    assert_eq!(code(&out), 2);
    assert!(
        text(&out.stderr).contains("no tasks yet"),
        "{}",
        text(&out.stderr)
    );
}

#[test]
fn no_read_writes_to_the_store() {
    let root = project("nowrite");
    let before = tasks::snapshot(&root.root);
    assert!(!before.is_empty());
    for args in [
        vec!["task", "list"],
        vec!["task", "list", "--all"],
        vec!["task", "list", "--state", "ready"],
        vec!["task", "list", "--mine"],
        vec!["task", "show", "k1b3"],
        vec!["task", "show", "k1b3", "--log"],
        vec!["task", "show", "k1b3", "--plan"],
        vec!["task", "show", "k1b3", "--rules"],
        vec!["task", "show", "k1b0", "--prompt"],
        vec!["task", "turn"],
        vec!["task", "outline"],
    ] {
        let out = root.run(&args);
        assert_eq!(code(&out), 0, "{args:?}: {}", root.said(&out));
    }
    assert_eq!(
        tasks::snapshot(&root.root),
        before,
        "a read changed the store"
    );
}

#[test]
fn list_filters_by_state_by_holder_and_to_every_task() {
    let root = shared();
    let all = root.json(&["task", "list", "--all"]);
    // Miniblog, the likes unit with its step and the leaf the core appended for `blog/store/likes.py`, follows, rename: 17 tasks and the two ripples, each
    // a row under its leaf
    assert_eq!(all["tasks"].as_array().unwrap().len(), 19);
    let ripple = all["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == "k1d1")
        .unwrap();
    assert_eq!(
        (
            ripple["number"].as_str(),
            ripple["title"].as_str(),
            ripple["done"].as_u64(),
            ripple["leaves"].as_u64()
        ),
        (Some("1.2.1↳"), Some("ripple · with"), Some(0), Some(1))
    );
    let wide = all["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == "d3r2")
        .unwrap();
    assert_eq!(
        wide["leaves"], 4,
        "`list` shows `3.1↳ ripple · with · 0 of 4`"
    );
    let ready = root.json(&["task", "list", "--all", "--state", "ready"]);
    let ids: Vec<&str> = ready["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_str().unwrap())
        .collect();
    // what is ready: the leaf the core appended, which creates `blog/store/likes.py`, and the step it is in; `count_likes` waits for the file and for `Like`
    assert!(ids.contains(&"k1s1"), "{ids:?}");
    assert!(
        ids.iter().all(|i| *i != "k1b3" && *i != "k1c1"),
        "a waiting leaf is not ready: {ids:?}"
    );
    // `--mine` is what this worktree's agent holds; with no `here.toml` that is `you`, and nobody holds anything as `you`
    let mine = root.json(&["task", "list", "--mine"]);
    assert_eq!(mine["tasks"].as_array().unwrap().len(), 0);
}

#[test]
fn log_prints_each_record_as_one_line() {
    let root = shared();
    let said = root.ok(&["task", "show", "k1b3", "--log"]);
    assert!(
        said.contains("handoff · next: write test_count_likes first"),
        "{said}"
    );
    assert_eq!(said.lines().count(), 3, "{said}");
}

// ============================================================================================================ TK5: writing a plan

/// Ids as a golden file has them when no name is known for them: each id of the answer's task rows is `t001`, `t002`, … in the order of the rows.
fn numbered_ids(text: &str) -> String {
    let mut ids: Vec<String> = Vec::new();
    for line in text.lines() {
        // `  1.1.2  6q3p  + blog/store/likes.py::save_like`: the second word of a row that begins with a number
        let mut words = line.split_whitespace();
        let (Some(number), Some(id)) = (words.next(), words.next()) else {
            continue;
        };
        let numbered = number
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit() || c == '·')
            && number
                .chars()
                .all(|c| c.is_ascii_digit() || matches!(c, '.' | '↳' | '·'));
        if numbered
            && (4..=6).contains(&id.len())
            && id
                .chars()
                .all(|c| "0123456789abcdefghjkmnpqrstvwxyz".contains(c))
            && !ids.contains(&id.to_string())
        {
            ids.push(id.to_string());
        }
    }
    let mut out = text.to_string();
    for (n, id) in ids.iter().enumerate() {
        out = out.replace(id.as_str(), &format!("t{:03}", n + 1));
    }
    out
}

/// A copy of Miniblog with its notes, and the top task planned by you: nothing else.
fn with_top(label: &str) -> Project {
    let root = scratch(label);
    tasks::miniblog_copy(&root, &tests_dir().join("fixtures/miniblog"));
    put_notes(&root);
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::write(root.join("docs/likes.md"), "# Likes\n").unwrap();
    std::fs::write(root.join("docs/style.md"), "# Style\n").unwrap();
    let mut p = Project {
        root,
        ids: Vec::new(),
    };
    let out = p.plan_text("miniblog.toml", By::You, &["--json"]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    p.ids.push((
        "m0a1".to_string(),
        value["answer"]["tasks"][0]["id"]
            .as_str()
            .unwrap()
            .to_string(),
    ));
    p
}

/// The stored `state` of a task, read from its file.
fn stored_state(p: &Project, stable: &str) -> String {
    let text =
        std::fs::read_to_string(tasks::task_dir(&p.root, &p.id(stable)).join("task.toml")).unwrap();
    text.lines()
        .find_map(|l| {
            l.strip_prefix("state = ")
                .map(|s| s.trim_matches('"').to_string())
        })
        .unwrap_or_default()
}

fn log_by(p: &Project, stable: &str) -> String {
    let text =
        std::fs::read_to_string(tasks::task_dir(&p.root, &p.id(stable)).join("log.jsonl")).unwrap();
    let first: Value = serde_json::from_str(text.lines().next().unwrap()).unwrap();
    first["by"].as_str().unwrap().to_string()
}

#[test]
fn who_wrote_the_plan_decides_its_state_by_you_todo_by_an_agent_or_a_writer_not_known_proposed() {
    for (by, state, name) in [
        (By::You, "todo", "you"),
        (By::Agent("session-1"), "proposed", "claude-A"),
        (By::Nobody, "proposed", "unknown"),
    ] {
        let mut p = with_top("who");
        p.plan("likes.toml", by);
        assert_eq!(stored_state(&p, "k1a0"), state, "{name}");
        assert_eq!(
            stored_state(&p, "k1b1"),
            state,
            "its leaves are the plan's state too: {name}"
        );
        assert_eq!(log_by(&p, "k1a0"), name);
        // `your-plan` is `off`, its default: a plan by you is approved as written (the setting is TK12's)
        let listed = p.ok(&["task", "list"]);
        assert_eq!(listed.contains("proposed"), state == "proposed", "{listed}");
    }
}

#[test]
fn one_session_keeps_one_name_from_its_first_write_and_a_name_given_needs_no_line() {
    let mut p = with_top("names");
    p.plan("likes.toml", By::Agent("session-1"));
    let names = std::fs::read_to_string(tasks::store_dir(&p.root).join("names.toml")).unwrap();
    assert_eq!(names.trim(), "session-1 = \"claude-A\"");
    // the same session, a second write: the same name, and no second line
    p.plan("follows.toml", By::Agent("session-1"));
    assert_eq!(log_by(&p, "f2w0"), "claude-A");
    assert_eq!(
        std::fs::read_to_string(tasks::store_dir(&p.root).join("names.toml"))
            .unwrap()
            .trim(),
        "session-1 = \"claude-A\""
    );
    // another session: the first free name
    p.plan("rename.toml", By::Agent("session-2"));
    assert_eq!(log_by(&p, "d3r0"), "claude-B");
    let names = std::fs::read_to_string(tasks::store_dir(&p.root).join("names.toml")).unwrap();
    assert!(names.contains("session-2 = \"claude-B\""), "{names}");
    // `--as` and `VNOC_AGENT` give the name, and write no line
    let before = names.clone();
    let add = |env: bool| {
        let title = if env { "Another leaf" } else { "A leaf" };
        let mut args = vec![
            "task",
            "add",
            title,
            "--under",
            "k1c0",
            "--changes",
            "blog/feed.py::build_feed",
            "--why",
            "page the feed ten at a time",
        ];
        args.extend(if env {
            vec!["--json"]
        } else {
            vec!["--as", "codex-A"]
        });
        let mut command = p.command(&args);
        if env {
            command.env("VNOC_AGENT", "codex-B");
        }
        command.output().unwrap()
    };
    let out = add(false);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let out = add(true);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    assert_eq!(
        std::fs::read_to_string(tasks::store_dir(&p.root).join("names.toml")).unwrap(),
        before
    );
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["by"], "codex-B");
}

#[test]
fn the_likes_file_sent_twice_is_one_unit_and_the_second_answer_is_already_proposed_exit_0() {
    let mut p = with_top("twice");
    p.plan("likes.toml", By::Agent("session-1"));
    let before = tasks::snapshot(&p.root);
    let out = p.plan_text("likes.toml", By::Agent("session-1"), &[]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let said = p.stable(&text(&out.stdout));
    assert!(
        said.starts_with("already proposed: Add likes (k1a0), the same 9 tasks. Nothing written."),
        "{said}"
    );
    assert!(
        said.contains("vnoc task plan --replace k1a0 --file <file>"),
        "{said}"
    );
    assert_eq!(tasks::snapshot(&p.root), before, "nothing was written");
    let out = p.plan_text("likes.toml", By::Agent("session-1"), &["--json"]);
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["already"], p.id("k1a0"));
    assert_eq!(value["tasks"], 9);
    // one unit
    assert_eq!(
        p.json(&["task", "list"])["tasks"].as_array().unwrap().len(),
        1
    );
}

#[test]
fn a_toml_syntax_error_is_one_line_with_its_line_number_exit_2_and_nothing_is_written() {
    let root = scratch("syntax");
    tasks::miniblog_copy(&root, &tests_dir().join("fixtures/miniblog"));
    let p = Project {
        root,
        ids: Vec::new(),
    };
    let out = p.plan_body("[[task]]\nkey = \"a\"\ntitle = = \"x\"\n", By::You, &[]);
    assert_eq!(code(&out), 2);
    let said = text(&out.stderr);
    assert!(said.contains("line 3"), "{said}");
    assert_eq!(
        said.lines()
            .filter(|l| l.trim_start().starts_with("1.") || l.trim_start().starts_with("2."))
            .count(),
        1,
        "{said}"
    );
    assert!(!p.root.join(".git/vnoc").exists(), "no store was made");
}

#[test]
fn one_bad_task_among_ten_writes_nothing_and_prints_every_reason_exit_2() {
    let mut p = project("bad");
    p.ids.push(("k1a0".to_string(), p.id("k1a0")));
    let before = tasks::snapshot(&p.root);
    let top = p.id("m0a1");
    let bad = std::fs::read_to_string(tests_dir().join("fixtures/miniblog-plan/likes.toml"))
        .unwrap()
        .replace("\"TOP\"", &format!("\"{top}\""))
        + "\n[[task]]\nkey = \"bad1\"\nunder = \"show\"\nchanges = \"blog/feed.py::build_feed\"\nwhy = \"changes build_feed\"\n\n[[task]]\nkey = \"bad2\"\nunder = \"show\"\ncreates = \"blog/text.py::clean_text\"\nnode-kind = \"function\"\nwhy = \"clean the text again, in another way\"\n\n[[task]]\nkey = \"bad3\"\nunder = \"nowhere\"\nchnages = \"blog/feed.py::build_feed\"\n";
    let out = p.plan_body(&bad, By::You, &["--dry-run"]);
    assert_eq!(code(&out), 2, "{}", text(&out.stdout));
    let said = text(&out.stderr);
    for reason in [
        "only repeats the role",
        "exists",
        "unknown key `chnages`",
        "names no earlier key",
    ] {
        assert!(said.contains(reason), "{reason}: {said}");
    }
    golden("task-plan-refused.txt", &numbered_ids(&said));
    assert_eq!(tasks::snapshot(&p.root), before, "nothing was written");
    // with the same reasons and no `--dry-run`: the same
    let out = p.plan_body(&bad, By::You, &[]);
    assert_eq!(code(&out), 2);
    assert_eq!(tasks::snapshot(&p.root), before);
}

#[test]
fn dry_run_prints_the_answer_and_writes_nothing_and_the_stores_rev_is_the_same() {
    let p = with_top("dry");
    let rev = std::fs::read_to_string(tasks::store_dir(&p.root).join("rev")).unwrap();
    let before = tasks::snapshot(&p.root);
    let out = p.plan_text("likes.toml", By::You, &["--dry-run"]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    assert!(
        text(&out.stdout).starts_with("would plan: Add likes"),
        "{}",
        text(&out.stdout)
    );
    assert_eq!(
        std::fs::read_to_string(tasks::store_dir(&p.root).join("rev")).unwrap(),
        rev
    );
    assert_eq!(tasks::snapshot(&p.root), before);
    // with no store at all, a dry run makes none
    let root = scratch("dry-nostore");
    tasks::miniblog_copy(&root, &tests_dir().join("fixtures/miniblog"));
    let q = Project {
        root,
        ids: Vec::new(),
    };
    let out = q.plan_body(
        "[[task]]\nkey = \"a\"\ntitle = \"A\"\n",
        By::You,
        &["--dry-run"],
    );
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    assert!(!q.root.join(".git/vnoc").exists());
}

#[test]
fn the_answer_of_plan_is_the_golden_file_each_task_with_its_id_its_number_its_ghosts_and_its_needs()
{
    let p = with_top("answer");
    // the answer as a value, before anything is written
    let out = p.plan_text(
        "likes.toml",
        By::Agent("session-1"),
        &["--dry-run", "--json"],
    );
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let value: Value =
        serde_json::from_slice(numbered_ids_json(&p.stable(&text(&out.stdout))).as_bytes())
            .unwrap();
    // each task: its id, its number, the ghosts it makes, the needs computed
    let tasks_ = value["answer"]["tasks"].as_array().unwrap();
    let save = tasks_.iter().find(|t| t["key"] == "save").unwrap();
    assert_eq!(save["number"], "1.1.2");
    assert_eq!(
        save["ghosts"],
        serde_json::json!(["blog/store/likes.py::save_like"])
    );
    let needs: Vec<String> = save["needs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["number"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(
        needs,
        vec!["1.0.1", "1.1.1"],
        "the file's leaf the core appended, and `Like`"
    );
    assert!(
        tasks_
            .iter()
            .any(|t| t["appended"] == true && t["number"] == "1.0.1")
    );
    assert_eq!(value["written"], false);
    golden_json("task-plan.json", &value);
    // and as the text, written
    let out = p.plan_text("likes.toml", By::Agent("session-1"), &[]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    golden(
        "task-plan.txt",
        &numbered_ids(&p.stable(&text(&out.stdout))),
    );
}

/// The ids of a JSON answer, in the order of its tasks, as `t001`, …
fn numbered_ids_json(json: &str) -> String {
    let value: Value = serde_json::from_str(json).unwrap();
    let mut out = json.to_string();
    for (n, task) in value["answer"]["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
    {
        out = out.replace(task["id"].as_str().unwrap(), &format!("t{:03}", n + 1));
    }
    out
}

#[test]
fn replace_swaps_a_proposed_unit_and_trashes_the_old_one_and_refuses_one_with_anything_approved() {
    let p = with_top("replace");
    let mut p = p;
    p.plan("follows.toml", By::Agent("session-1"));
    let old = p.id("f2w0");
    let changed = std::fs::read_to_string(tests_dir().join("fixtures/miniblog-plan/follows.toml"))
        .unwrap()
        .replace(
            "only the posts of the users one follows",
            "only the posts of the users one follows, newest first",
        );
    let out = p.plan_body(&changed, By::Agent("session-1"), &["--replace", &old]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let said = p.stable(&text(&out.stdout));
    assert!(said.contains("THE DIFFERENCE, NODE BY NODE"), "{said}");
    assert!(
        said.contains("=     1.2"),
        "the why of one leaf changed: {said}"
    );
    let list = p.json(&["task", "list"]);
    assert_eq!(
        list["tasks"].as_array().unwrap().len(),
        1,
        "one follows unit: {list}"
    );
    let trash: Vec<_> = std::fs::read_dir(tasks::store_dir(&p.root).join("trash"))
        .unwrap()
        .flatten()
        .collect();
    assert_eq!(trash.len(), 1);
    assert!(
        trash[0]
            .file_name()
            .to_string_lossy()
            .ends_with(&format!("_{old}"))
    );
    // a unit with anything approved is refused
    let mut q = with_top("replace-approved");
    q.plan("likes.toml", By::You);
    let out = q.plan_text("likes.toml", By::You, &["--replace", "k1a0"]);
    assert_eq!(code(&out), 2);
    assert!(
        q.said(&out)
            .contains("an approved plan is not swapped under an agent that works on it"),
        "{}",
        q.said(&out)
    );
}

#[test]
fn export_then_import_into_an_empty_store_gives_the_same_list() {
    let mut p = with_top("export");
    p.plan("likes.toml", By::You);
    p.plan("follows.toml", By::You);
    p.plan("rename.toml", By::You);
    let exported = p.ok(&["task", "export"]);
    let list = |p: &Project| -> String {
        p.ok(&["task", "list", "--all"])
            .lines()
            .map(|l| {
                l.split_once(char::is_whitespace)
                    .map_or("", |(_, rest)| rest.trim_start())
                    .to_string()
            })
            .collect::<Vec<_>>()
            .join("\n")
    };
    let first = list(&p);
    let root = scratch("import");
    tasks::miniblog_copy(&root, &tests_dir().join("fixtures/miniblog"));
    put_notes(&root);
    let q = Project {
        root,
        ids: Vec::new(),
    };
    let file = q.root.join("exported.toml");
    std::fs::write(&file, p.real_text(&exported)).unwrap();
    let out = q.run(&["task", "import", file.to_str().unwrap(), "--as", "you"]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    assert_eq!(list(&q), first);
    // the words of a task come with it
    let top_plan = q.ok(&["task", "list", "--all", "--json"]);
    assert!(top_plan.contains("Rename Post.body to text"));
}

#[test]
fn a_bare_repository_takes_a_plan_of_creates_and_refuses_a_touch_on_code_that_is_there() {
    let root = scratch("bare");
    let bare = root.join("blog.git");
    let out = Command::new("git")
        .args(["init", "--bare", "-q"])
        .arg(&bare)
        .output()
        .unwrap();
    assert!(out.status.success());
    let p = Project {
        root: bare,
        ids: Vec::new(),
    };
    let creates = "[[task]]\nkey = \"u\"\ntitle = \"Likes\"\nunit = true\n[[task]]\nkey = \"a\"\nunder = \"u\"\ncreates = \"blog/likes.py::one\"\nnode-kind = \"function\"\nwhy = \"the first thing the new module keeps\"\n";
    let out = p.plan_body(creates, By::You, &[]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let touch = creates.replace(
        "creates = \"blog/likes.py::one\"\nnode-kind = \"function\"",
        "changes = \"blog/feed.py::rank_posts\"",
    );
    let out = p.plan_body(&touch, By::You, &["--dry-run"]);
    assert_eq!(code(&out), 2);
    assert!(
        text(&out.stderr).contains("there are no files here to find the node in"),
        "{}",
        text(&out.stderr)
    );
}

#[test]
fn a_changed_node_is_said_to_be_named_in_as_many_other_nodes_as_vnoc_grep_names_counts() {
    let p = with_top("named");
    let body = "[[task]]\nkey = \"u\"\nunder = \"TOP\"\ntitle = \"Clean\"\nunit = true\n[[task]]\nkey = \"a\"\nunder = \"u\"\nchanges = \"blog/text.py::clean_text\"\nwhy = \"strip the text of every title and body\"\n[task.ripple]\nmode = \"with\"\nwhy = \"a caller of clean_text\"\n[[task.ripple.nodes]]\nchanges = \"blog/api/posts.py::create_post\"\ntie = \"caller\"\n";
    let out = p.plan_body(body, By::You, &["--dry-run", "--json"]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    let named = value["answer"]["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find_map(|t| t.get("named_in").filter(|n| !n.is_null()))
        .unwrap()
        .clone();
    // what `vnoc grep clean_text --names` counts, less the node itself: the functions and classes, not a file that only imports it, outside any def
    let grep = p.json(&["grep", "clean_text", "--names"]);
    let nodes: Vec<String> = grep["nodes"]
        .as_array()
        .unwrap_or(&Vec::new())
        .iter()
        .filter_map(|n| {
            n["location"]
                .as_str()
                .filter(|l| l.contains("::"))
                .map(str::to_string)
        })
        .collect();
    assert!(!nodes.is_empty(), "{grep}");
    let others = nodes
        .iter()
        .filter(|n| *n != "blog/text.py::clean_text")
        .count();
    assert_eq!(
        others, 4,
        "create_post, update_post, create_comment and test_clean_text: {nodes:?}"
    );
    assert_eq!(named["others"], others, "{named} {nodes:?}");
    assert_eq!(named["ripple"], 1);
    let said = text(&p.plan_body(body, By::You, &["--dry-run"]).stdout);
    assert!(
        said.contains(&format!(
            "is named in {others} other nodes; your ripple has 1"
        )),
        "{said}"
    );
}

#[test]
fn a_leaf_under_a_folder_with_no_rule_note_is_named_once_and_a_note_and_its_skill_are_named_when_there_is_one()
 {
    let p = with_top("told");
    let like = "[[task]]\nkey = \"u\"\nunder = \"TOP\"\ntitle = \"Likes\"\nunit = true\n[[task]]\nkey = \"like\"\nunder = \"u\"\ncreates = \"blog/models/like.py::Like\"\nnode-kind = \"class\"\nwhy = \"one user's one mark on one post\"\n";
    let out = p.plan_body(like, By::You, &["--dry-run"]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let said = text(&out.stdout);
    assert!(said.contains("NO RULE NOTE: `blog/models/` has no rule note of its own; `blog/store/` beside it has one"), "{said}");
    assert_eq!(said.matches("NO RULE NOTE").count(), 1);
    let note = attach(
        &p.root,
        "blog/models",
        "Models",
        &["rule"],
        "A model has an id and nothing else.\n",
    );
    tasks::add_skills(&note, &["model-contract"]);
    let out = p.plan_body(like, By::You, &["--dry-run"]);
    let said = text(&out.stdout);
    assert!(said.contains("Models (blog/models)"), "{said}");
    assert!(said.contains("skills: model-contract"), "{said}");
    assert!(!said.contains("NO RULE NOTE"), "{said}");
    // more rules than a brief prints: said, so that nobody is surprised by a line per source
    let long: String = (1..=45)
        .map(|n| format!("rule number {n} of the models\n"))
        .collect();
    attach(&p.root, "blog/models", "Long", &["rule"], &long);
    let said = text(&p.plan_body(like, By::You, &["--dry-run"]).stdout);
    assert!(
        said.contains(
            "lines of rules: more than a brief prints; past the limit each source is one line"
        ),
        "{said}"
    );
}

#[test]
fn your_edit_node_on_a_planned_node_makes_its_readers_follow_and_their_brief_says_since_planned() {
    let p = project("rename-you");
    let out = p.run(&[
        "task",
        "edit",
        "k1b3",
        "--node",
        "blog/store/likes.py::like_count",
        "--as",
        "you",
    ]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    // the reader (`rank_posts`, todo) has the new address, and its brief says so
    let shown = p.ok(&["task", "show", "k1c2"]);
    assert!(shown.contains("since planned: `blog/store/likes.py::count_likes` is now `blog/store/likes.py::like_count`"), "{shown}");
    assert!(shown.contains("blog/store/likes.py::like_count"), "{shown}");
    let leaf = p.json(&["task", "show", "k1b3"]);
    assert_eq!(leaf["write"][0]["node"], "blog/store/likes.py::like_count");
    let log = p.ok(&["task", "show", "k1c2", "--log"]);
    assert!(
        log.contains("touch · changed blog/store/likes.py::like_count"),
        "{log}"
    );
}

#[test]
fn an_agents_edit_node_changes_no_address_is_kept_as_a_proposed_renamed_and_is_on_turn() {
    let p = project("rename-agent");
    // the agent holds the unit: `here.toml`, in the worktree's own git folder
    std::fs::write(
        p.root.join(".git/vnoc/here.toml"),
        format!("who = \"claude-A\"\nunit = \"{}\"\n", p.id("k1a0")),
    )
    .unwrap();
    let mut command = p.command(&[
        "task",
        "edit",
        "k1b3",
        "--node",
        "blog/store/likes.py::like_count",
        "--why",
        "it counts, it does not fetch",
    ]);
    command
        .env("CLAUDECODE", "1")
        .env("CLAUDE_CODE_SESSION_ID", "session-a");
    let out = command.output().unwrap();
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let leaf = p.json(&["task", "show", "k1b3"]);
    assert_eq!(
        leaf["write"][0]["node"], "blog/store/likes.py::count_likes",
        "no address changed"
    );
    let log = p.ok(&["task", "show", "k1b3", "--log"]);
    assert!(log.contains("answer"), "{log}");
    let turn = p.ok(&["task", "turn"]);
    assert!(
        turn.contains("proposal") && turn.contains("renamed") && turn.contains("like_count"),
        "{turn}"
    );
    // on a leaf of another unit: refused
    let mut command = p.command(&[
        "task",
        "edit",
        "f2w2",
        "--node",
        "blog/feed.py::build_feed2",
        "--why",
        "no",
    ]);
    command
        .env("CLAUDECODE", "1")
        .env("CLAUDE_CODE_SESSION_ID", "session-a");
    let out = command.output().unwrap();
    assert_eq!(code(&out), 2);
}

#[test]
fn add_edit_move_and_need_go_through_the_same_checks_and_the_core_made_leaf_gets_a_real_why() {
    let p = project("by-hand");
    // add: a leaf by hand is a plan of one task
    let out = p.run(&[
        "task",
        "add",
        "Page the feed",
        "--under",
        "k1c0",
        "--changes",
        "blog/feed.py::build_feed",
        "--why",
        "changes build_feed",
        "--as",
        "you",
    ]);
    assert_eq!(code(&out), 2, "a why that says nothing is refused");
    assert!(
        p.said(&out).contains("only repeats the role"),
        "{}",
        p.said(&out)
    );
    let out = p.run(&[
        "task",
        "add",
        "Page the feed",
        "--under",
        "k1c0",
        "--changes",
        "blog/feed.py::build_feed",
        "--why",
        "show the feed ten posts at a time",
        "--as",
        "you",
    ]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    // edit: the leaf the core appended gets a real line, and the mark goes
    let before = p.json(&["task", "show", "k1s1"]);
    assert!(
        before["write"][0]["why"]
            .as_str()
            .unwrap()
            .starts_with("holds"),
        "{before}"
    );
    let out = p.run(&[
        "task",
        "edit",
        "k1s1",
        "--why",
        "the one module of likes: the store and the page both ask it",
        "--as",
        "you",
    ]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let after = p.ok(&["task", "export", "k1a0"]);
    assert!(after.contains("the one module of likes"), "{after}");
    // move and need
    let out = p.run(&["task", "move", "k1c2", "--before", "k1c1", "--as", "you"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let out = p.run(&[
        "task",
        "need",
        "k1c1",
        "--on",
        "k1c2",
        "--why",
        "the router waits for the ranking",
        "--as",
        "you",
    ]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let out = p.run(&[
        "task",
        "need",
        "k1c2",
        "--on",
        "k1c1",
        "--why",
        "and the other way",
        "--as",
        "you",
    ]);
    assert_eq!(code(&out), 2, "a loop is refused");
    assert!(p.said(&out).contains("a loop of needs"), "{}", p.said(&out));
}

#[test]
fn a_split_of_a_draft_in_place_makes_its_subtasks_proposed_and_the_readers_follow_a_gives() {
    let mut p = with_top("under");
    let drafts = "[[task]]\nkey = \"search\"\nunder = \"TOP\"\ntitle = \"Search posts\"\nunit = true\nabout = [\"blog/store/posts.py\"]\nplan = \"Find posts by a word.\"\n[[task]]\nkey = \"reader\"\nunder = \"TOP\"\ntitle = \"Show results\"\nunit = true\n[[task]]\nkey = \"r1\"\nunder = \"reader\"\ncreates = \"blog/api/results.py::show_results\"\nnode-kind = \"function\"\nwhy = \"the page of results for a word\"\n[[task.reads]]\nnode = \"blog/search.py::search_posts\"\nwhy = \"to get the results for a word\"\nfrom = \"search\"\n";
    let out = p.plan_body(drafts, By::You, &["--json"]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    let id = |key: &str| {
        value["answer"]["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["key"] == key)
            .unwrap()["id"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let (search, reader) = (id("search"), id("r1"));
    p.ids.push(("s001".to_string(), search.clone()));
    p.ids.push(("s002".to_string(), reader.clone()));
    // a draft is no leaf to take: its brief is a draft's
    assert!(p.ok(&["task", "list"]).contains("Search posts"));
    // the split must answer what the reader expects
    let split = format!(
        "[[task]]\nkey = \"{search}\"\nplan = \"Find posts by a word, and show them.\"\n[[task]]\nkey = \"s1\"\nchanges = \"blog/store/posts.py::search_posts\"\nwhy = \"look in the title and the body, not the title alone\"\n"
    );
    let out = p.plan_body(&split, By::You, &["--under", "s001", "--dry-run"]);
    assert_eq!(code(&out), 2);
    assert!(
        p.said(&out).contains(
            "`blog/search.py::search_posts` is expected of this split and nothing answers it"
        ),
        "{}",
        p.said(&out)
    );
    let gives = format!(
        "[[task]]\nkey = \"{search}\"\nplan = \"Find posts by a word, and show them.\"\ngives = [ {{ expected = \"blog/search.py::search_posts\", node = \"blog/search.py::find_by_word\", why = \"named for what it takes\" }} ]\n[[task]]\nkey = \"s0\"\ncreates = \"blog/search.py::find_by_word\"\nnode-kind = \"function\"\nwhy = \"the posts that have a word in their title or body\"\n[[task]]\nkey = \"s1\"\nchanges = \"blog/store/posts.py::search_posts\"\nwhy = \"look in the title and the body, not the title alone\"\n"
    );
    let out = p.plan_body(&gives, By::You, &["--under", "s001"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let said = p.stable(&text(&out.stdout));
    assert!(
        said.contains(
            "EXPECTED: `blog/search.py::search_posts`: given as `blog/search.py::find_by_word`"
        ),
        "{said}"
    );
    // the draft is a branch with subtasks now, and its old words are in its log
    let shown = p.ok(&["task", "show", "s001", "--plan"]);
    assert!(
        shown.contains("Find posts by a word, and show them."),
        "{shown}"
    );
    let log = p.ok(&["task", "show", "s001", "--log"]);
    assert!(
        log.contains("its words before the split: Find posts by a word."),
        "{log}"
    );
    // the reader follows
    let brief = p.json(&["task", "show", "s002"]);
    let nodes: Vec<&str> = brief["context"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["node"].as_str().unwrap())
        .collect();
    assert!(nodes.contains(&"blog/search.py::find_by_word"), "{nodes:?}");
}

#[test]
fn a_creates_on_the_name_of_something_else_is_refused_until_it_is_answered_and_the_line_is_kept() {
    let p = with_top("similar");
    let leaf = |ok: &str| {
        format!(
            "[[task]]\nkey = \"u\"\nunder = \"TOP\"\ntitle = \"Tidy\"\nunit = true\n[[task]]\nkey = \"a\"\nunder = \"u\"\ncreates = \"blog/api/clean.py::clean_text\"\nnode-kind = \"function\"\nwhy = \"clean the text a comment has, which a post does not\"\n{ok}"
        )
    };
    let out = p.plan_body(&leaf(""), By::You, &["--dry-run"]);
    assert_eq!(code(&out), 2);
    let refused = text(&out.stderr);
    assert!(
        refused.contains("similar: `clean_text` is also at blog/text.py::clean_text (in the code)"),
        "{refused}"
    );
    assert!(refused.contains("ok = { similar ="), "{refused}");
    let answered = leaf("ok = { similar = \"this one cleans a comment, the other a post\" }");
    let out = p.plan_body(&answered, By::You, &["--dry-run"]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let said = text(&out.stdout);
    assert!(
        said.contains("answered: this one cleans a comment, the other a post"),
        "{said}"
    );
    golden(
        "task-plan-similar.txt",
        &numbered_ids(&format!("{refused}---\n{said}")),
    );
    // written, the line is kept on the task
    let out = p.plan_body(&answered, By::You, &["--json"]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let id = p.plan_json_id(&out, "a");
    let file = std::fs::read_to_string(tasks::task_dir(&p.root, &id).join("task.toml")).unwrap();
    assert!(
        file.contains("similar = \"this one cleans a comment, the other a post\""),
        "{file}"
    );
}

#[test]
fn the_rename_plan_lists_its_real_users_and_is_accepted_with_no_untied_answered() {
    let p = with_top("rename-plan");
    let out = p.plan_text("rename.toml", By::You, &["--dry-run", "--json"]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    let tasks_ = value["answer"]["tasks"].as_array().unwrap();
    assert!(
        tasks_
            .iter()
            .all(|t| t["untied"].as_array().unwrap().is_empty()),
        "no node is answered `untied`: {value}"
    );
    let post = tasks_.iter().find(|t| t["key"] == "post").unwrap();
    // `body` is named in 13 nodes of the Python code less the 2 that are in `Post`: the ripple has 4 of the 11 (the field only: `to_dict` keeps the key)
    assert_eq!(post["named_in"]["words"], serde_json::json!(["body"]));
    assert_eq!(
        (
            post["named_in"]["others"].as_u64(),
            post["named_in"]["ripple"].as_u64()
        ),
        (Some(11), Some(4))
    );
    // written, the ripple is the four users, and none of the nodes that only name the word
    let mut p = p;
    p.plan("rename.toml", By::You);
    let exported = p.ok(&["task", "export", "d3r0"]);
    for user in [
        "update_post",
        "show_post",
        "search_posts",
        "rank_posts",
    ] {
        assert!(
            exported.contains(&format!("::{user}\"")),
            "{user}: {exported}"
        );
    }
    for out_ in [
        "blog/api/posts.py::create_post",
        "blog/feed.py::build_feed",
        "migrations/0002_posts.py::upgrade",
        "tests/test_posts.py::new_post",
        "tests/test_posts.py::test_create_post",
        "tests/test_posts.py::test_update_post",
        "tests/test_posts.py::test_show_post",
    ] {
        assert!(
            !exported.contains(out_),
            "{out_} only names the word and is no user: {exported}"
        );
    }
    assert!(exported.contains("names = [\"body\"]"), "{exported}");
}

#[test]
fn only_claude_codes_own_session_variable_names_a_session() {
    let mut p = with_top("session-var");
    // `VNOC_SESSION` and `CLAUDE_SESSION_ID` are not read: the session has no id, and the name is kept under the program's
    let mut command = p.command(&[
        "task",
        "add",
        "A leaf",
        "--under",
        "m0a1",
        "--changes",
        "blog/feed.py::build_feed",
        "--why",
        "page the feed ten at a time",
        "--json",
    ]);
    command
        .env("CLAUDECODE", "1")
        .env("VNOC_SESSION", "x")
        .env("CLAUDE_SESSION_ID", "y");
    let out = command.output().unwrap();
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let names = std::fs::read_to_string(tasks::store_dir(&p.root).join("names.toml")).unwrap();
    assert_eq!(names.trim(), "\"(claude)\" = \"claude-A\"");
    p.ids.clear();
}
