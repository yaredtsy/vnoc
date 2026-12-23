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
    ("likes:register", "k1c3"),
    ("follows:follows", "f2w0"),
    ("follows:user", "f2w1"),
    ("follows:feed", "f2w2"),
    ("follows:test", "f2w3"),
    ("rename:rename", "d3r0"),
    ("rename:post", "d3r1"),
    ("rename:users", "d3r2"),
    ("rename:update", "d3r3"),
    ("rename:show", "d3r4"),
    ("rename:search", "d3r5"),
    ("rename:rank", "d3r6"),
];

/// The day every command of these tests runs on.
const TODAY: &str = "2026-12-15";
/// The time now, as what was done is said by how long ago: after every record a test sets (09:30 of 1 Dec), and before every one it writes.
const NOW: &str = "2026-12-01T12:00:00Z";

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

/// Miniblog in a temp repository, with its notes and its plan: the top task, the likes task by you, the follows task and the rename task by an agent
/// (so they are proposed). What `plan` cannot make is written by hand: one leaf of likes in review, one doing with a question, one handed back. The
/// copy is made once per test, and its folder goes at the end of the test.
fn build(root: PathBuf) -> Project {
    let p = planned(root);
    let root = p.root.clone();
    // what the work verbs will make: a leaf in review, one doing and asking, one handed back
    tasks::the_work_by_hand(&root, &p.id("k1b1"), &p.id("k1b2"), &p.id("k1b3"));
    p
}

/// The same, as `plan` left it: nothing is started and nothing is held.
fn planned(root: PathBuf) -> Project {
    tasks::miniblog_copy(&root, &tests_dir().join("fixtures/miniblog"));
    put_notes(&root);
    // the docs the likes task points at are files of the repository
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
    tasks::fix_times(&p.root);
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
        .env_remove("CLAUDE_PID")
        .env_remove("NO_COLOR")
        .env_remove("CLICOLOR")
        .env_remove("CLICOLOR_FORCE")
        // today is a fixed day, never the machine's (`build/05` TK33a)
        .env("VNOC_TODAY", TODAY)
        .env("VNOC_NOW", NOW)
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
fn show_of_a_leaf_with_no_description_of_its_own_says_the_one_above_and_where_it_is_from() {
    let p = shared();
    // its own: the line after its node, and nothing after it (count_likes, 1.1.3)
    let own = p.ok(&["task", "show", "k1b3"]);
    assert!(
        own.contains(
            "+ blog/store/likes.py::count_likes     how many likes a post has, zero when it has none\n"
        ),
        "{own}"
    );
    assert!(
        !own.lines()
            .any(|l| l.starts_with("+ ") && l.contains("(from")),
        "{own}"
    );
    // none: the part's words are on its line of PATH, and are not said again (the class Like, 1.1.1, under 1.1 Store likes)
    let none = p.ok(&["task", "show", "k1b1"]);
    assert!(
        none.contains("› 1.1 Store likes  where a like lives, and how it is counted\n"),
        "{none}"
    );
    assert!(none.contains(" WRITE       + blog/models/like.py::Like\n"), "{none}");
    assert_eq!(
        none.matches("where a like lives, and how it is counted").count(),
        1,
        "{none}"
    );
    // as data, in the same words
    let json = p.json(&["task", "show", "k1b1"]);
    assert_eq!(
        json["description"]["text"],
        "where a like lives, and how it is counted"
    );
    assert_eq!(json["description"]["from"]["number"], "1.1");
    assert_eq!(json["description"]["from"]["title"], "Store likes");
    assert_eq!(
        json["description"]["from"]["id"], "k1b0",
        "Store likes, in the test's stable names"
    );
    assert!(json["write"][0].get("why").is_none(), "a write has no why");
}

#[test]
fn show_of_a_leaf_under_a_task_that_is_assigned_says_who_and_the_task_it_is_from() {
    let p = shared();
    // the class Like (1.1.1) is under Store likes (1.1), under Add likes (1), which the fixture assigns to claude
    let text = p.ok(&["task", "show", "k1b1"]);
    assert!(
        text.contains("\n assigned claude (from 1 Add likes)\n"),
        "{text}"
    );
    assert!(!text.contains("no-code"), "{text}");
    let json = p.json(&["task", "show", "k1b1"]);
    assert_eq!(json["assigned"]["value"], "claude");
    assert_eq!(json["assigned"]["from"]["number"], "1");
    assert_eq!(json["assigned"]["from"]["title"], "Add likes");
    assert_eq!(json["assigned"]["from"]["id"], "k1a0");
    assert!(json["no_code"].is_null(), "{json}");
    // the task that says it has it as its own: from no one
    let own = p.json(&["task", "show", "k1a0"]);
    assert_eq!(own["assigned"]["value"], "claude");
    assert!(own["assigned"]["from"].is_null(), "{own}");
}

const NO_CODE_PLAN: &str = r#"
[[task]]
key         = "notify"
under       = "TOP"
title       = "Tell authors about likes"
description = "the author of a post hears when someone likes it"
assigned    = "claude"

[[task]]
key         = "look"
under       = "notify"
title       = "How are comments notified today?"
description = "read the comment code and say how an author is told"
no-code     = true

[[task]]
key         = "try"
under       = "notify"
title       = "Try the feed on a real blog"
description = "use the feed by hand for a day, and write down what is slow"
no-code     = true
assigned    = "you"

[[task]]
key         = "own"
under       = "notify"
title       = "Should the author hear of a like on their own post?"
description = "decide, before the leaf that sends the note"
no-code     = true
assigned    = "you"
options     = ["yes", "no"]

[[task]]
key         = "idea"
under       = "notify"
title       = "Send a weekly summary"
description = "once a week the author hears how many likes their posts got"
"#;

#[test]
fn a_plan_with_research_a_thing_by_hand_a_question_and_an_idea_is_read_and_only_the_idea_is_a_draft()
 {
    let p = with_top("nocode");
    let out = p.plan_body(NO_CODE_PLAN, By::You, &["--dry-run"]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let said = text(&out.stdout);
    assert!(
        said.starts_with("would plan: Tell authors about likes"),
        "{said}"
    );
    assert!(said.contains("5 tasks"), "{said}");
    let marked = |title: &str| {
        said.lines()
            .find(|l| l.contains(title))
            .unwrap_or_else(|| panic!("{title}: {said}"))
            .contains("[draft]")
    };
    assert!(
        !marked("How are comments notified today?"),
        "research: {said}"
    );
    assert!(!marked("Try the feed on a real blog"), "by hand: {said}");
    assert!(
        !marked("Should the author hear of a like"),
        "a question: {said}"
    );
    assert!(marked("Send a weekly summary"), "an idea: {said}");
    // written: the files read back with the lines they were given, and nothing else
    let out = p.plan_body(NO_CODE_PLAN, By::You, &[]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let listing = p.json(&["task", "list", "--all"]);
    let shown = |title: &str| {
        listing["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["title"] == title)
            .unwrap_or_else(|| panic!("{title}"))["shown"]
            .clone()
    };
    assert_eq!(shown("How are comments notified today?"), "ready");
    assert_eq!(shown("Send a weekly summary"), "draft");
}

#[test]
fn the_lines_that_are_not_the_plans_to_give_are_refused_with_the_reasons_of_any_unknown_key_or_wrong_line()
 {
    let p = with_top("nocode-refused");
    let before = tasks::snapshot(&p.root);
    let head = "[[task]]\nkey = \"n\"\nunder = \"TOP\"\ntitle = \"Tell authors about likes\"\ndescription = \"the author of a post hears when someone likes it\"\n";
    let said = |tail: &str| {
        let out = p.plan_body(&format!("{head}{tail}"), By::You, &["--dry-run"]);
        assert_eq!(code(&out), 2, "{tail}: {}", text(&out.stdout));
        text(&out.stderr)
    };
    // `options` without `no-code`
    let q = "\n[[task]]\nkey = \"q\"\nunder = \"n\"\ntitle = \"Should the author hear of a like?\"\noptions = [\"yes\", \"no\"]\n";
    let out = said(q);
    assert!(
        out.contains("q: `options` on a task that is not `no-code`: only a task that writes no code is a question")
            && out.contains("→ write `no-code = true` on it (or on a task above it)"),
        "{out}"
    );
    // a write under a `no-code` task
    let w = "no-code = true\n\n[[task]]\nkey = \"w\"\nunder = \"n\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\n";
    let out = said(w);
    assert!(
        out.contains("w: has a write under ") && out.contains(", which is `no-code`: nothing under it writes code (put the task under another task, or write `no-code = false` on it)"),
        "{out}"
    );
    // three keys a task once had are unknown keys, and the answer names no other
    let finding = ["clo", "ses"].concat();
    for (key, line) in [
        ("type", "type = \"no-code\"\n".to_string()),
        (finding.as_str(), format!("{finding} = \"agent\"\n")),
    ] {
        let q = format!(
            "\n[[task]]\nkey = \"q\"\nunder = \"n\"\ntitle = \"Should the author hear of a like?\"\n{line}"
        );
        let out = said(&q);
        assert!(
            out.contains(&format!("q: unknown key `{key}` in a task")),
            "{key}: {out}"
        );
        for gone in ["no longer", "removed", "replaced", "instead"] {
            assert!(!out.contains(gone), "{key}: {out}");
        }
    }
    let out = said("\n[task.run]\nagent = \"claude\"\n");
    assert!(out.contains("n: unknown key `run` in a task"), "{out}");
    assert_eq!(tasks::snapshot(&p.root), before, "nothing was written");
}

#[test]
fn edit_sets_assigned_and_no_code_on_any_task_and_none_takes_the_line_off() {
    let p = with_top("nocode-edit");
    let out = p.plan_body(NO_CODE_PLAN, By::You, &[]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let listing = p.json(&["task", "list", "--all"]);
    let id = |title: &str| {
        listing["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["title"] == title)
            .unwrap_or_else(|| panic!("{title}"))["id"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let (notify, look, idea) = (
        id("Tell authors about likes"),
        id("How are comments notified today?"),
        id("Send a weekly summary"),
    );
    // research is assigned to you: it is in Your turn, as `assigned`
    let out = p.run(&["task", "edit", &look, "--assigned", "you", "--as", "you"]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let turn = p.json(&["task", "turn"]);
    let row = turn["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["task"] == look.as_str())
        .unwrap_or_else(|| panic!("{turn}"));
    assert_eq!(row["kind"], "assigned");
    // `none` takes it off; the line above holds again (claude), and the task leaves Your turn
    let out = p.run(&["task", "edit", &look, "--assigned", "none", "--as", "you"]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let turn = p.json(&["task", "turn"]);
    assert!(
        !turn["rows"]
            .as_array()
            .unwrap()
            .iter()
            .any(|r| r["task"] == look.as_str()),
        "{turn}"
    );
    let shown = p.ok(&["task", "show", &look]);
    assert!(shown.contains(" assigned claude (from "), "{shown}");
    assert!(shown.contains("\n no-code\n"), "its own: {shown}");
    // `--no-code true` on the idea does not turn a draft into a task: `plan --under` does, and the refusal says so
    let out = p.run(&["task", "edit", &idea, "--no-code", "true", "--as", "you"]);
    assert_eq!(code(&out), 2, "{}", text(&out.stdout));
    let said = text(&out.stderr);
    assert!(
        said.contains("is a draft: `--no-code true` does not turn a draft into a task")
            && said.contains(&format!("vnoc task plan --under {idea} --file <file>")),
        "{said}"
    );
    // `--no-code true` on a parent whose leaves write nothing: accepted; `false` under it is one that writes
    let out = p.run(&["task", "edit", &notify, "--no-code", "true", "--as", "you"]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let shown = p.ok(&["task", "show", &notify]);
    assert!(shown.contains("\n no-code\n"), "{shown}");
}

#[test]
fn edit_sets_review_and_branch_on_any_task_false_says_this_one_is_not_and_none_takes_the_line_off() {
    let p = with_top("review-edit");
    let out = p.plan_body(NO_CODE_PLAN, By::You, &[]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let listing = p.json(&["task", "list", "--all"]);
    let id = |title: &str| {
        listing["tasks"].as_array().unwrap().iter().find(|t| t["title"] == title).unwrap_or_else(|| panic!("{title}"))["id"].as_str().unwrap().to_string()
    };
    let (notify, leaf) = (id("Tell authors about likes"), id("Try the feed on a real blog"));
    // a parent: reviewed, and the branch it is meant for; the leaf under it says both from above
    let out = p.run(&["task", "edit", &notify, "--review", "true", "--branch", "notify-authors", "--as", "you"]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let shown = p.ok(&["task", "show", &leaf]);
    assert!(shown.contains(" review (from "), "{shown}");
    assert!(shown.contains(" branch notify-authors (from "), "{shown}");
    // `false` on the leaf: this one is not reviewed; its own line, so no *from*
    let out = p.run(&["task", "edit", &leaf, "--review", "false", "--as", "you"]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let shown = p.ok(&["task", "show", &leaf]);
    assert!(!shown.contains(" review"), "a task that is not reviewed says nothing: {shown}");
    assert!(shown.contains(" branch notify-authors (from "), "{shown}");
    let log = p.ok(&["task", "show", &leaf, "--log"]);
    assert!(log.contains("review was not written, now false"), "{log}");
    // `none` takes both off the parent
    let out = p.run(&["task", "edit", &notify, "--review", "none", "--branch", "none", "--as", "you"]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let shown = p.ok(&["task", "show", &notify]);
    assert!(!shown.contains(" review") && !shown.contains(" branch"), "{shown}");
    // a word that is not one of the three is refused, with the form
    let out = p.run(&["task", "edit", &notify, "--review", "yes", "--as", "you"]);
    assert_eq!(code(&out), 2, "{}", text(&out.stdout));
    assert!(text(&out.stderr).contains("`--review yes` is not `true`, `false` or `none`"), "{}", text(&out.stderr));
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
    // the rules of `blog/` and `blog/store/`, the skill they name, the task's rules, the project's, and a context node's notes
    golden("task-show-told.txt", &root.ok(&["task", "show", "k1b2"]));
    golden(
        "task-show-rules.txt",
        &root.ok(&["task", "show", "k1b2", "--rules"]),
    );
}

#[test]
fn show_of_a_parent_as_a_prompt_to_paste() {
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
        "head", "path", "handoff", "write", "context", "leave", "check", "waits",
        "children", "rules", "skills", "documents", "assigned", "no_code", "beside", "more",
        "parts", "size",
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
    // `blog/store/likes.py` has two leaves in it and no task creates it (the core makes none): the brief of each says it is not there yet
    let write = &brief["write"][0];
    assert_eq!(write["node"], "blog/store/likes.py::count_likes");
    assert_eq!(
        write["implied"],
        serde_json::json!([
            "`blog/store/likes.py` does not exist yet: create it if it is not there"
        ]),
        "{write}"
    );
    // a file that does not exist yet, which nothing creates and one leaf alone writes in, is for that leaf to create
    let router = root.json(&["task", "show", "k1c1"]);
    assert_eq!(
        router["write"][0]["implied"],
        serde_json::json!(["`blog/api/likes.py` does not exist yet: create it if it is not there"])
    );
    // a write into a file that is there says nothing of it
    let rank = root.json(&["task", "show", "k1c2"]);
    assert_eq!(rank["write"][0]["implied"], serde_json::json!([]));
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
    // the code's rules, the top first: the notes on the folders
    assert_eq!(from("code"), vec!["blog", "blog/store"]);
    // then the work's, which are documents marked `always`: the top first, each with where it is from
    let files: Vec<(String, String)> = brief["documents"]["files"]
        .as_array()
        .unwrap()
        .iter()
        .map(|f| (f["file"].as_str().unwrap().to_string(), f["from"]["title"].as_str().unwrap().to_string()))
        .collect();
    assert_eq!(
        files,
        vec![("rules.md".to_string(), "Miniblog".to_string()), ("rules.md".to_string(), "Add likes".to_string())]
    );
    // the skill that a rule note names
    assert_eq!(brief["skills"][0]["name"], "store-contract");
    assert_eq!(
        brief["skills"][0]["because"],
        "from the rules of blog/store"
    );
}

#[test]
fn the_documents_of_a_task_are_its_own_files_then_the_always_ones_above_it_and_a_path_and_a_url_are_only_named() {
    let root = shared();
    // k1a0 (Add likes) has `rules.md` marked always, a page (`likes-flow.html`, with no line) and three it points at in the repository and outside it. Its own: all of them, the files first, and the page named and never printed
    let own = root.json(&["task", "show", "k1a0"]);
    let files: Vec<&str> = own["documents"]["files"].as_array().unwrap().iter().map(|f| f["file"].as_str().unwrap()).collect();
    assert_eq!(files, vec!["rules.md", "plan.md", "rules.md"], "its own, in their order (the line of its rules.md first, then plan.md, which has none), then the project's rules.md");
    let links: Vec<&str> = own["documents"]["links"].as_array().unwrap().iter().map(|l| l["at"].as_str().unwrap()).collect();
    assert_eq!(links, vec!["docs/likes.md", "docs/style.md", "https://example.com/api-notes", "likes-flow.html"]);
    let pages: Vec<(&str, bool)> = own["documents"]["links"].as_array().unwrap().iter().map(|l| (l["at"].as_str().unwrap(), l["page"].as_bool().unwrap())).collect();
    assert_eq!(pages, vec![("docs/likes.md", false), ("docs/style.md", false), ("https://example.com/api-notes", false), ("likes-flow.html", true)]);
    // a leaf under it sees the files marked always, the top first, and the path marked always, named and never printed
    let leaf = root.json(&["task", "show", "k1b3"]);
    let files: Vec<(&str, &str)> = leaf["documents"]["files"].as_array().unwrap().iter().map(|f| (f["file"].as_str().unwrap(), f["from"]["title"].as_str().unwrap_or("this task"))).collect();
    assert_eq!(files, vec![("plan.md", "this task"), ("rules.md", "Miniblog"), ("rules.md", "Add likes")], "its own first, then the top's, then the one under it");
    let links: Vec<&str> = leaf["documents"]["links"].as_array().unwrap().iter().map(|l| l["name"].as_str().unwrap()).collect();
    assert_eq!(links, vec!["style"]);
    // a task with a spec and notes shows both, by name, plan.md first when there is one
    let store = root.json(&["task", "show", "k1b0"]);
    let names: Vec<&str> = store["documents"]["files"].as_array().unwrap().iter().take(3).map(|f| f["name"].as_str().unwrap()).collect();
    assert_eq!(names, vec!["plan.md", "notes.md", "spec.md"]);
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
    // the shortest start that no other id has, and that is no task's number: the ids are random, and `3` is the number of a task
    let numbers: Vec<String> = rows(&root).into_iter().map(|(_, n, _)| n).collect();
    let start = (1..=real.len())
        .map(|n| &real[..n])
        .find(|s| all.iter().filter(|i| i.starts_with(s)).count() == 1 && !numbers.iter().any(|n| n == s))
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
    // a start that several ids have, and that is no task's number: the first character that two ids share
    let numbers: Vec<String> = rows(&root).into_iter().map(|(_, n, _)| n).collect();
    let first = all
        .iter()
        .map(|i| i.chars().next().unwrap())
        .find(|c| all.iter().filter(|i| i.starts_with(*c)).count() > 1 && !numbers.contains(&c.to_string()))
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
fn prompt_is_for_a_task_with_tasks_under_it_and_a_leaf_is_refused_with_the_command_that_works() {
    let root = shared();
    let out = root.run(&["task", "show", "k1b3", "--prompt"]);
    assert_eq!(code(&out), 2);
    assert!(
        root.said(&out).contains("has no tasks under it"),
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
        vec!["task", "show", "k1b3", "--docs"],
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
    // Miniblog, the likes task with the tasks its file names (the core makes none: not for `blog/store/likes.py`, not a step) and the leaf that registers the router,
    // follows, and rename with its class, its list and the list's four users: 21 tasks, every one a row of its own
    assert_eq!(all["tasks"].as_array().unwrap().len(), 21);
    let users = all["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["id"] == "d3r2")
        .unwrap();
    assert_eq!(
        (users["number"].as_str(), users["leaves"].as_u64()),
        (Some("3.2"), Some(4)),
        "`list` shows `3.2 update every user of the field`, with its four leaves"
    );
    let ready = root.json(&["task", "list", "--all", "--state", "ready"]);
    let ids: Vec<&str> = ready["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_str().unwrap())
        .collect();
    // what is ready: the leaf that registers the router, which nothing waits for, and `count_likes`: `Like` is in review in this work, and it and `save_like` write into one new file,
    // which is no order. The router waits for `save_like`, which is held
    assert!(ids.contains(&"k1c3"), "{ids:?}");
    assert!(ids.contains(&"k1b3"), "{ids:?}");
    assert!(
        ids.iter().all(|i| *i != "k1c1"),
        "a waiting leaf is not ready: {ids:?}"
    );
    // `--mine` is what this command's name holds; here it has no terminal and no agent's variables, and nobody holds anything by the name it gets
    let mine = root.json(&["task", "list", "--mine"]);
    assert_eq!(mine["tasks"].as_array().unwrap().len(), 0);
}

// ------------------------------------------------------------------------------------------------------------ a task is held by a name

/// The ids `list --mine` prints for a command run in `dir` with `vars`.
fn mine(p: &Project, dir: &Path, vars: &[(&str, &str)]) -> Vec<String> {
    let mut command = vnoc(dir, &["task", "list", "--mine", "--json"]);
    command.envs(vars.iter().copied());
    let out = command.output().unwrap();
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    value["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| p.stable(t["id"].as_str().unwrap()))
        .collect()
}

/// The variables of an agent session of Claude Code.
fn session(id: &str) -> [(&str, &str); 2] {
    [("CLAUDECODE", "1"), ("CLAUDE_CODE_SESSION_ID", id)]
}

#[test]
fn a_name_holds_the_same_task_in_the_main_checkout_and_in_a_linked_worktree() {
    let p = project("mine-worktrees");
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.invalid",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .current_dir(&p.root)
            .output()
            .expect("git runs");
        assert!(out.status.success(), "git {args:?}: {out:?}");
    };
    git(&["add", "-A"]);
    git(&["commit", "-q", "-m", "fixture"]);
    let linked = scratch("mine-linked").join("linked");
    git(&[
        "worktree",
        "add",
        "-q",
        "-b",
        "other",
        linked.to_str().unwrap(),
    ]);
    let vars = [("VNOC_AGENT", "claude-A")];
    assert_eq!(mine(&p, &p.root, &vars), ["k1b2"]);
    assert_eq!(mine(&p, &linked, &vars), ["k1b2"]);
}

#[test]
fn two_sessions_in_one_checkout_each_see_what_their_own_name_holds() {
    let p = project("mine-two");
    // `session-b` planned, so it is `claude-A`, which holds `k1b2`
    tasks::set_name(&p.root, "session-c", "claude-C");
    tasks::set_claim(&p.root, &p.id("k1c3"), "claude-C");
    assert_eq!(mine(&p, &p.root, &session("session-b")), ["k1b2"]);
    assert_eq!(mine(&p, &p.root, &session("session-c")), ["k1c3"]);
}

#[test]
fn list_mine_holding_nothing_prints_nothing_and_takes_no_name() {
    let p = project("mine-none");
    let before = tasks::snapshot(&p.root);
    assert!(mine(&p, &p.root, &[("VNOC_AGENT", "you")]).is_empty());
    assert!(mine(&p, &p.root, &session("session-new")).is_empty());
    assert_eq!(
        tasks::snapshot(&p.root),
        before,
        "`names.toml` and the rest are as they were"
    );
}

#[test]
fn a_new_session_is_never_given_a_name_that_holds_a_task() {
    let mut p = with_top("holder-name");
    // a name given with `--as` holds a task and has no line in `names.toml`
    tasks::set_claim(&p.root, &p.id("m0a1"), "claude-A");
    assert!(mine(&p, &p.root, &session("session-1")).is_empty());
    p.plan("likes.toml", By::Agent("session-1"));
    assert_eq!(log_by(&p, "k1a0"), "claude-B");
    let names = std::fs::read_to_string(tasks::store_dir(&p.root).join("names.toml")).unwrap();
    assert_eq!(names.trim(), "session-1 = \"claude-B\"");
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
                .all(|c| c.is_ascii_digit() || matches!(c, '.' | '·'));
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
            "--description",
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
    // one task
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
        + "\n[[task]]\nkey = \"bad1\"\nunder = \"show\"\nchanges = \"blog/feed.py::build_feed\"\ndescription = \"changes build_feed\"\n\n[[task]]\nkey = \"bad2\"\nunder = \"show\"\ncreates = \"blog/text.py::clean_text\"\nnode-kind = \"function\"\ndescription = \"clean the text again, in another way\"\n\n[[task]]\nkey = \"bad3\"\nunder = \"nowhere\"\nchnages = \"blog/feed.py::build_feed\"\n";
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
        "[[task]]\nkey = \"a\"\ntitle = \"A\"\ndescription = \"a project with one task\"\n",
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
        vec!["1.1.1"],
        "`Like`, and nothing for `blog/store/likes.py`: no task creates it"
    );
    // the plan makes the tasks its file names and no other
    assert_eq!(tasks_.len(), 9, "{tasks_:?}");
    let keys: Vec<&str> = tasks_.iter().filter_map(|t| t["key"].as_str()).collect();
    assert_eq!(
        keys,
        [
            "likes", "store", "like", "save", "count", "show", "router", "rank", "register"
        ],
        "the tasks the file names, in its order, and no other"
    );
    // and the file is listed with the two leaves that write into it, with no task of its own
    let file = value["answer"]["new_files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["address"] == "blog/store/likes.py")
        .unwrap();
    assert_eq!(file["no_task"], true, "{file}");
    assert_eq!(file["writers"], serde_json::json!(["1.1.2", "1.1.3"]));
    assert!(file["made_by"].is_null());
    assert!(
        tasks_
            .iter()
            .all(|t| !t["number"].as_str().unwrap().ends_with(".0")),
        "no number ends in .0"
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
    // a task with anything approved is refused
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
fn replace_takes_any_proposed_task_a_part_of_a_plan_too_and_what_is_above_it_stays() {
    let mut p = with_top("replace-part");
    p.plan("rename.toml", By::Agent("session-1"));
    let users = p.id("d3r2");
    let rename = p.id("d3r0");
    let body = "[[task]]\nkey = \"users\"\ntitle = \"update the one user that is left\"\ndescription = \"the one place that still reads the body of a post\"\n\n[[task]]\nkey = \"one\"\nunder = \"users\"\nchanges = \"blog/api/posts.py::show_post\"\ndescription = \"show the text of a post, not its body\"\n";
    let out = p.plan_body(body, By::Agent("session-1"), &["--replace", &users]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let list = p.ok(&["task", "list", "--all"]);
    assert!(list.contains("update the one user that is left"), "{list}");
    assert!(!list.contains("update every user of the field"), "{list}");
    // the task above it is where it was, and still proposed: the new part took the old one's place
    let tree = p.ok(&["task", "list", &rename]);
    assert!(tree.contains("update the one user that is left"), "{tree}");
    assert_eq!(stored(&p, "d3r0"), "proposed");
    let trash: Vec<_> = std::fs::read_dir(tasks::store_dir(&p.root).join("trash"))
        .unwrap()
        .flatten()
        .collect();
    assert_eq!(trash.len(), 1);
    assert!(
        trash[0]
            .file_name()
            .to_string_lossy()
            .ends_with(&format!("_{users}"))
    );
}

/// What `show --json` says a task meets: `(the leaf outside, the node, the name)`.
fn meets_of(p: &Project, id: &str) -> Vec<(String, String, String)> {
    let brief = p.json(&["task", "show", id]);
    brief["meets"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| {
            (
                m["with"].as_str().unwrap().to_string(),
                m["node"].as_str().unwrap().to_string(),
                m["name"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

#[test]
fn likes_and_the_rename_meet_on_each_of_their_tasks_follows_and_the_rename_on_post_and_likes_and_follows_not_at_all()
 {
    let p = shared();
    // the rename (d3r0) changes `Post` and `rank_posts`; likes reads `Post` (`Like`) and changes `rank_posts` (`rank_posts`)
    let likes = meets_of(&p, "k1a0");
    let say = |w: &str, n: &str, name: &str| (w.to_string(), n.to_string(), name.to_string());
    assert_eq!(
        likes,
        [
            say("3.1", "blog/models/post.py::Post", "read-while-changed"),
            say("3.2.4", "blog/feed.py::rank_posts", "both-change"),
        ]
    );
    // on the leaves, each by itself: `Like` meets `Post` of the rename, and `rank_posts` meets `rank_posts`
    let like = meets_of(&p, "k1b1");
    assert_eq!(like.len(), 1, "{like:?}");
    assert_eq!(
        (like[0].1.as_str(), like[0].2.as_str()),
        ("blog/models/post.py::Post", "read-while-changed")
    );
    let rank = meets_of(&p, &p.real("k1c2"));
    assert_eq!(rank.len(), 1, "{rank:?}");
    assert_eq!(
        (rank[0].1.as_str(), rank[0].2.as_str()),
        ("blog/feed.py::rank_posts", "both-change")
    );
    // the top has no task outside it: nothing
    assert_eq!(meets_of(&p, "m0a1"), vec![]);
    // follows reads `Post` and the rename changes it: they meet; follows and likes, which each only read it, do not
    let follows = meets_of(&p, "f2w0");
    assert!(
        follows
            .iter()
            .all(|(_, n, name)| n == "blog/models/post.py::Post" && name == "read-while-changed"),
        "{follows:?}"
    );
    assert!(!follows.is_empty(), "follows meets the rename");
    // two leaves of one plan that write into one new file meet on nothing, and `count_likes` waits for nothing for `likes.py`
    assert_eq!(meets_of(&p, "k1b3"), vec![]);
    assert_eq!(meets_of(&p, "k1b2"), vec![]);
    let count = p.json(&["task", "show", "k1b3"]);
    assert_eq!(count["waits"], serde_json::json!([]));
}

#[test]
fn two_leaves_under_one_parent_that_meet_show_it_on_themselves_and_the_parent_shows_none() {
    let p = with_top("meets-siblings");
    let body = "[[task]]\nkey = \"pair\"\nunder = \"TOP\"\ntitle = \"Two changes to the feed\"\ndescription = \"the feed is ranked, and its page is cut\"\n[[task]]\nkey = \"a\"\nunder = \"pair\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the newest first\"\n[[task]]\nkey = \"b\"\nunder = \"pair\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"cut the page at twenty posts\"\n";
    let out = p.plan_body(body, By::You, &["--json"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let ids = ids_of(&p, &out);
    let id = |k: &str| ids.iter().find(|(key, _)| key == k).unwrap().1.clone();
    let (pair, a, b) = (id("pair"), id("a"), id("b"));
    let on_a = meets_of(&p, &a);
    assert_eq!(on_a.len(), 1, "{on_a:?}");
    assert_eq!(
        (on_a[0].1.as_str(), on_a[0].2.as_str()),
        ("blog/feed.py::rank_posts", "both-change")
    );
    assert_eq!(meets_of(&p, &b).len(), 1);
    assert_eq!(
        meets_of(&p, &pair),
        vec![],
        "the parent has the meetings of its leaves with leaves outside it: none"
    );
}

#[test]
fn a_unit_or_a_step_in_a_plan_file_is_an_unknown_key_with_no_word_of_what_it_was() {
    let p = with_top("no-unit-key");
    let unit = ["un", "it"].concat();
    let step = ["st", "ep"].concat();
    for key in [unit, step] {
        let body = format!(
            "[[task]]\nkey = \"x\"\nunder = \"TOP\"\ntitle = \"X\"\ndescription = \"a task with a word it does not have\"\n{key} = true\n"
        );
        let out = p.plan_body(&body, By::You, &["--dry-run"]);
        assert_eq!(code(&out), 2);
        let said = p.said(&out);
        assert!(
            said.contains(&format!("unknown key `{key}` in a task")),
            "{said}"
        );
        assert!(
            !said.contains("removed") && !said.contains("no longer") && !said.contains("instead"),
            "{said}"
        );
    }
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
    let creates = "[[task]]\nkey = \"u\"\ntitle = \"Likes\"\ndescription = \"people can like a post\"\n[[task]]\nkey = \"a\"\nunder = \"u\"\ncreates = \"blog/likes.py::one\"\nnode-kind = \"function\"\ndescription = \"the first thing the new module keeps\"\n";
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
    let body = "[[task]]\nkey = \"u\"\nunder = \"TOP\"\ntitle = \"Clean\"\n[[task]]\nkey = \"a\"\nunder = \"u\"\nchanges = \"blog/text.py::clean_text\"\ndescription = \"strip the text of every title and body\"\n[[task]]\nkey = \"callers\"\nunder = \"u\"\ntitle = \"update all callers\"\ndescription = \"everyone who calls clean_text takes the new shape\"\n[[task]]\nunder = \"callers\"\nchanges = \"blog/api/posts.py::create_post\"\n";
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
    assert_eq!(named["changed"], 1);
    let said = text(&p.plan_body(body, By::You, &["--dry-run"]).stdout);
    assert!(
        said.contains(&format!(
            "is named in {others} other nodes; 1 of them is changed by this plan"
        )),
        "{said}"
    );
}

#[test]
fn a_leaf_under_a_folder_with_no_rule_note_is_named_once_and_a_note_and_its_skill_are_named_when_there_is_one()
 {
    let p = with_top("told");
    let like = "[[task]]\nkey = \"u\"\nunder = \"TOP\"\ntitle = \"Likes\"\n[[task]]\nkey = \"like\"\nunder = \"u\"\ncreates = \"blog/models/like.py::Like\"\nnode-kind = \"class\"\ndescription = \"one user's one mark on one post\"\n";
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
            "of documents: more than a brief prints; past the limit each source is one line"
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
    // the agent's name holds the task above the leaf
    tasks::set_name(&p.root, "session-a", "claude-C");
    tasks::set_claim(&p.root, &p.id("k1a0"), "claude-C");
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
    // on a leaf of another task: refused
    let mut command = p.command(&[
        "task",
        "edit",
        "f2w3",
        "--node",
        "tests/test_feed.py::test_follows",
        "--why",
        "no",
    ]);
    command
        .env("CLAUDECODE", "1")
        .env("CLAUDE_CODE_SESSION_ID", "session-a");
    let out = command.output().unwrap();
    assert_eq!(code(&out), 2);
    assert!(
        p.said(&out).contains("is not under a task claude-C holds"),
        "{}",
        p.said(&out)
    );
}

// ------------------------------------------------------------------------------------------------------------------ an agent proposes, and you answer

/// Miniblog, approved as written, with *Store likes* held by the agent of session `one` (`claude-B`).
fn proposing(name: &str) -> Project {
    let p = planned(scratch(name));
    p.says("one", &["task", "take", "k1b0"], 0);
    p
}

/// The rows of *Your turn* that are proposals.
fn proposals(p: &Project) -> Vec<String> {
    p.ok(&["task", "turn"])
        .lines()
        .filter(|l| l.starts_with("proposal "))
        .map(str::to_string)
        .collect()
}

#[test]
fn an_agents_title_and_description_are_a_proposal_that_changes_nothing_and_is_one_row() {
    let p = proposing("propose");
    let before = file_of(&p, "k1b1");
    let said = p.says(
        "one",
        &[
            "task",
            "edit",
            "k1b1",
            "--title",
            "Like a post",
            "--description",
            "one like of one user on one post",
        ],
        0,
    );
    assert!(
        said.contains("proposed on 1.1.1: it waits for the user's yes (`vnoc task turn`)"),
        "{said}"
    );
    assert!(
        said.contains("  title none → \"Like a post\"\n")
            && said.contains("→ \"one like of one user on one post\""),
        "{said}"
    );
    assert!(!said.contains("made at once"), "{said}");
    assert!(!said.contains("WHAT EACH LEAF IS TOLD"), "nothing changed: {said}");
    assert_eq!(before, file_of(&p, "k1b1"), "nothing in task.toml changes");
    let rows = proposals(&p);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(
        rows[0].contains("replanned: title none → \"Like a post\" · description")
            && rows[0].contains("(claude-B)"),
        "{rows:?}"
    );
    let brief = p.ok(&["task", "show", "k1b1"]);
    assert!(
        brief.contains(
            " proposed: title \"Like a post\" · description \"one like of one user on one post\"\n"
        ),
        "{brief}"
    );

    // a second one takes its place: one row, and the other lines of the same command are made at once
    let said = p.says(
        "one",
        &[
            "task",
            "edit",
            "k1b1",
            "--title",
            "Like one post",
            "--check",
            "pytest -q",
        ],
        0,
    );
    assert!(said.contains("made at once: --check\n"), "{said}");
    assert!(
        said.contains("WHAT EACH LEAF IS TOLD"),
        "something was made: {said}"
    );
    assert!(file_of(&p, "k1b1").contains("check = \"pytest -q\""));
    assert!(!file_of(&p, "k1b1").contains("Like one post"));
    let rows = proposals(&p);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(
        rows[0].contains("Like one post") && !rows[0].contains("description"),
        "{rows:?}"
    );

    // the words it has already: nothing to propose, and the open one stays
    let description = "a description that is the one it has";
    p.yours_says(&["task", "edit", "k1c3", "--description", description]);
    let said = p.says("one", &["task", "edit", "k1b1", "--title", ""], 0);
    assert!(said.contains("nothing to write"), "{said}");
    assert_eq!(proposals(&p).len(), 1);
}

#[test]
fn a_proposal_is_for_what_an_agent_holds_and_you_and_a_plan_not_approved_are_edited_at_once() {
    let p = proposing("propose-whose");
    // a task it does not hold: refused, nothing written
    let refused = p.refuses("one", &["task", "edit", "k1c3", "--title", "Sort it"]);
    assert!(
        refused.contains("is not under a task claude-B holds: an agent proposes new words only"),
        "{refused}"
    );
    let refused = p.refuses("two", &["task", "edit", "k1b1", "--description", "x y z w"]);
    assert!(
        refused.contains("is not under a task claude-C holds"),
        "{refused}"
    );
    // you: made at once
    p.yours_says(&["task", "edit", "k1c3", "--title", "Sort by likes"]);
    assert!(file_of(&p, "k1c3").contains("title = \"Sort by likes\""));
    assert!(proposals(&p).is_empty());
    // a proposed task and a draft: at once, held or not
    let body = "[[task]]\nkey = \"more\"\ntitle = \"More\"\ndescription = \"more for the likes\"\nunder = \"UNDER\"\n\n[[task]]\nkey = \"one\"\nunder = \"more\"\ncreates = \"blog/store/likes.py::unlike\"\nnode-kind = \"function\"\ndescription = \"take one like back\"\n"
        .replace("UNDER", &p.id("k1a0"));
    let out = p.plan_body(&body, By::Agent("claude-P"), &[]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let proposed = id_titled(&p, "More");
    assert_eq!(state_of(&p, &proposed), "proposed");
    let said = p.says(
        "two",
        &["task", "edit", &proposed, "--title", "More likes"],
        0,
    );
    assert!(said.contains("changed: "), "{said}");
    assert!(proposals(&p).is_empty());
    let draft = p.added("k1a0", "An idea", &[]);
    assert_eq!(state_of(&p, &draft), "draft");
    p.says(
        "two",
        &["task", "edit", &draft, "--title", "A better idea"],
        0,
    );
    assert!(proposals(&p).is_empty());
}

#[test]
fn your_yes_makes_it_and_your_no_keeps_why_and_both_take_the_row_away() {
    let p = proposing("answer");
    p.says(
        "one",
        &["task", "edit", "k1b1", "--title", "Like a post"],
        0,
    );
    p.says("one", &["task", "edit", "k1b3", "--title", "Count them"], 0);
    // a named agent is refused, and a writer that is not known
    let refused = p.refuses(
        "one",
        &["task", "answer", "k1b1", "yes", "--as", "claude-B"],
    );
    assert!(
        refused.contains("`answer` is the user's: claude-B is an agent"),
        "{refused}"
    );
    let out = p.run(&["task", "answer", "k1b1", "yes"]);
    assert_eq!(code(&out), 2);
    assert!(
        p.said(&out).contains("run it again with `--as you`"),
        "{}",
        p.said(&out)
    );
    // a no says why
    let refused = p.refuses("one", &["task", "answer", "k1b3", "no", "--as", "you"]);
    assert!(
        refused.contains("a no says why") && refused.contains("`vnoc task answer k1b3 no --why"),
        "{refused}"
    );

    // through an agent program that speaks for you
    let said = p.says("one", &["task", "answer", "k1b1", "yes", "--as", "you"], 0);
    assert!(
        said.starts_with("accepted: ") && said.contains("proposed by claude-B"),
        "{said}"
    );
    assert!(file_of(&p, "k1b1").contains("title = \"Like a post\""));
    let log = log_of(&p, "k1b1");
    assert!(
        log.contains("\"by\":\"you, through claude\"") && log.contains("\"option\":\"yes\""),
        "{log}"
    );
    assert!(
        log.contains("proposed by claude-B, and you said yes")
            && log.contains("title was \\\"\\\", now \\\"Like a post\\\""),
        "{log}"
    );

    let before = file_of(&p, "k1b3");
    let said = p.yours_says(&[
        "task",
        "answer",
        "k1b3",
        "no",
        "--why",
        "it counts likes, say so",
    ]);
    assert!(said.contains("nothing changed"), "{said}");
    assert_eq!(before, file_of(&p, "k1b3"));
    // the one record of a no, on the proposal, and the brief says it until the next proposal
    let log = log_of(&p, "k1b3");
    assert!(
        log.contains("\"type\":\"sent-back\"") && log.contains("it counts likes, say so"),
        "{log}"
    );
    let brief = p.ok(&["task", "show", "k1b3"]);
    assert!(
        brief.contains("SENT BACK")
            && brief.contains("\"it counts likes, say so\" · refused: title \"Count them\""),
        "{brief}"
    );
    assert!(proposals(&p).is_empty(), "{:?}", proposals(&p));
    assert!(!p.ok(&["task", "show", "k1b3"]).contains("\n proposed:"));
    for id in ["k1b1", "k1b3"] {
        let refused = p.refuses("one", &["task", "answer", id, "yes", "--as", "you"]);
        assert!(
            refused.contains("has no proposal that waits for you"),
            "{refused}"
        );
    }
}

#[test]
fn a_yes_is_refused_when_the_words_were_changed_since() {
    let p = proposing("answer-stale");
    p.says(
        "one",
        &["task", "edit", "k1b1", "--title", "Like a post"],
        0,
    );
    p.yours_says(&["task", "edit", "k1b1", "--title", "Liking"]);
    let refused = p.refuses("one", &["task", "answer", "k1b1", "yes", "--as", "you"]);
    assert!(
        refused.contains(
            "the title was changed since this was proposed: it was \"\", and it is \"Liking\" now"
        ),
        "{refused}"
    );
    assert_eq!(proposals(&p).len(), 1, "it still waits");
    p.yours_says(&["task", "answer", "k1b1", "no", "--why", "I named it"]);
    assert!(proposals(&p).is_empty());
}

#[test]
fn a_yes_to_a_new_name_reaches_every_reader_and_a_built_node_is_not_renamed() {
    let p = proposing("answer-rename");
    let new = "blog/store/likes.py::like_count";
    let said = p.says("one", &["task", "edit", "k1b3", "--node", new], 0);
    assert!(
        said.contains("proposed on 1.1.3")
            && said.contains(
                "name `blog/store/likes.py::count_likes` → `blog/store/likes.py::like_count`"
            ),
        "{said}"
    );
    let readers: Vec<String> = p.json(&["task", "list", "--all"])["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_str().unwrap().to_string())
        .filter(|id| file_of(&p, id).contains("count_likes") && *id != p.id("k1b3"))
        .collect();
    assert!(!readers.is_empty(), "somebody reads it");
    // a new name and new words on one task: `answer` says it cannot tell which
    p.says("one", &["task", "edit", "k1b3", "--title", "Count them"], 0);
    assert_eq!(proposals(&p).len(), 2);
    let refused = p.refuses("one", &["task", "answer", "k1b3", "yes", "--as", "you"]);
    assert!(refused.contains("two proposals wait on it"), "{refused}");
    assert!(
        refused.contains("`vnoc task answer k1b3 yes --of renamed`: name")
            && refused.contains("`vnoc task answer k1b3 yes --of replanned`: title"),
        "{refused}"
    );

    let said = p.yours_says(&["task", "answer", "k1b3", "yes", "--of", "renamed"]);
    assert!(said.contains("read the new name too: "), "{said}");
    assert!(file_of(&p, "k1b3").contains(new));
    for reader in &readers {
        let file = file_of(&p, reader);
        assert!(
            file.contains("like_count") && !file.contains("count_likes\""),
            "{reader}: {file}"
        );
    }
    // the other still waits, alone: no flag is needed
    assert_eq!(proposals(&p).len(), 1);
    p.yours_says(&["task", "answer", "k1b3", "yes"]);
    assert!(file_of(&p, "k1b3").contains("title = \"Count them\""));

    // built since it was proposed: refused, and it says so
    p.says(
        "one",
        &[
            "task",
            "edit",
            "k1b3",
            "--node",
            "blog/store/likes.py::tally",
        ],
        0,
    );
    let path = p.root.join("blog/store/likes.py");
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, "def like_count(post_id):\n    return 0\n").unwrap();
    let refused = p.refuses("one", &["task", "answer", "k1b3", "yes", "--as", "you"]);
    assert!(refused.contains("like_count` is built"), "{refused}");
}

#[test]
fn a_dropped_or_deleted_task_takes_its_proposal_with_it() {
    let p = proposing("answer-dropped");
    p.says("one", &["task", "edit", "k1b3", "--title", "Count them"], 0);
    p.says("one", &["task", "edit", "k1b2", "--title", "Save it"], 0);
    assert_eq!(proposals(&p).len(), 2);
    p.yours_says(&["task", "drop", "k1b3", "not wanted"]);
    let rows = proposals(&p);
    assert_eq!(rows.len(), 1, "{rows:?}");
    let refused = p.refuses("one", &["task", "answer", "k1b3", "yes", "--as", "you"]);
    assert!(
        refused.contains("has no proposal that waits for you"),
        "{refused}"
    );
    p.yours_says(&["task", "delete", "k1b2"]);
    assert!(proposals(&p).is_empty());
}

#[test]
fn a_proposal_on_a_finished_leaf_waits_for_you_all_the_same() {
    let p = proposing("answer-done");
    p.finishes("one", &[]);
    assert_eq!(state_of(&p, "k1b1"), "done");
    p.says(
        "one",
        &["task", "edit", "k1b1", "--title", "Like a post"],
        0,
    );
    assert_eq!(proposals(&p).len(), 1);
    p.yours_says(&["task", "answer", "k1b1", "yes"]);
    assert!(file_of(&p, "k1b1").contains("title = \"Like a post\""));
    assert_eq!(state_of(&p, "k1b1"), "done");
}

#[test]
fn add_edit_move_and_need_go_through_the_same_checks() {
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
        "--description",
        "changes build_feed",
        "--as",
        "you",
    ]);
    assert_eq!(code(&out), 2, "a description that says nothing is refused");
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
        "--description",
        "show the feed ten posts at a time",
        "--as",
        "you",
    ]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    // export: the plan as a plan file has the tasks it names and no other
    let after = p.ok(&["task", "export", "k1a0"]);
    assert!(!after.contains("new folders and files"), "{after}");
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
    let drafts = "[[task]]\nkey = \"search\"\nunder = \"TOP\"\ntitle = \"Search posts\"\nabout = [\"blog/store/posts.py\"]\nplan = \"Find posts by a word.\"\n[[task]]\nkey = \"reader\"\nunder = \"TOP\"\ntitle = \"Show results\"\n[[task]]\nkey = \"r1\"\nunder = \"reader\"\ncreates = \"blog/api/results.py::show_results\"\nnode-kind = \"function\"\ndescription = \"the page of results for a word\"\n[[task.reads]]\nnode = \"blog/search.py::search_posts\"\nwhy = \"to get the results for a word\"\nfrom = \"search\"\n";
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
        "[[task]]\nkey = \"{search}\"\nplan = \"Find posts by a word, and show them.\"\n[[task]]\nkey = \"s1\"\nchanges = \"blog/store/posts.py::search_posts\"\ndescription = \"look in the title and the body, not the title alone\"\n"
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
        "[[task]]\nkey = \"{search}\"\nplan = \"Find posts by a word, and show them.\"\ngives = [ {{ expected = \"blog/search.py::search_posts\", node = \"blog/search.py::find_by_word\", why = \"named for what it takes\" }} ]\n[[task]]\nkey = \"s0\"\ncreates = \"blog/search.py::find_by_word\"\nnode-kind = \"function\"\ndescription = \"the posts that have a word in their title or body\"\n[[task]]\nkey = \"s1\"\nchanges = \"blog/store/posts.py::search_posts\"\ndescription = \"look in the title and the body, not the title alone\"\n"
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
    let shown = p.ok(&["task", "show", "s001", "--docs"]);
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
            "[[task]]\nkey = \"u\"\nunder = \"TOP\"\ntitle = \"Tidy\"\n[[task]]\nkey = \"a\"\nunder = \"u\"\ncreates = \"blog/api/clean.py::clean_text\"\nnode-kind = \"function\"\ndescription = \"clean the text a comment has, which a post does not\"\n{ok}"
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
fn the_rename_plan_is_a_leaf_for_the_class_and_a_list_with_a_leaf_for_each_of_its_four_users() {
    let p = with_top("rename-plan");
    let out = p.plan_text("rename.toml", By::You, &["--dry-run", "--json"]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    let tasks_ = value["answer"]["tasks"].as_array().unwrap();
    // the task, the class, the list and the four users
    assert_eq!(tasks_.len(), 7, "{value}");
    let post = tasks_.iter().find(|t| t["key"] == "post").unwrap();
    // the nodes that name `Post`, but for the class and what is in it: what `vnoc grep Post --names` lists. The four users read `post.body` and never
    // write the word `Post`, so the plan changes none of the nodes that name it: the line says 0, and the rename is not told by it
    let grep = p.json(&["grep", "Post", "--names"]);
    let others = grep["nodes"]
        .as_array()
        .unwrap_or(&Vec::new())
        .iter()
        .filter_map(|n| n["location"].as_str().filter(|l| l.contains("::")))
        .filter(|l| {
            *l != "blog/models/post.py::Post" && !l.starts_with("blog/models/post.py::Post.")
        })
        .count();
    assert_eq!(post["named_in"]["others"], others, "{post}");
    assert_eq!(post["named_in"]["changed"], 0, "{post}");
    // each user is a leaf with one write, and none waits for another
    for key in ["update", "show", "search", "rank"] {
        let user = tasks_.iter().find(|t| t["key"] == key).unwrap();
        assert!(
            user["line"].as_str().unwrap().starts_with('✎'),
            "{key}: {user}"
        );
        assert_eq!(user["needs"], serde_json::json!([]), "{key}: {user}");
    }
    // written, the rename is the class and the parent with its four users, and none of the nodes that only name the word
    let mut p = p;
    p.plan("rename.toml", By::You);
    let exported = p.ok(&["task", "export", "d3r0"]);
    for user in ["update_post", "show_post", "search_posts", "rank_posts"] {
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
    assert!(exported.contains("title = \"update every user of the field\""), "{exported}");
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
        "--description",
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

// ============================================================================================================ TK6: your verbs on a plan

/// A verb of yours, run as `by`: `--as you`, a known agent program with no name (yours, through it), or no one.
fn yours(p: &Project, args: &[&str], by: By) -> Output {
    let mut command = p.command(args);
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
    command.output().unwrap()
}

/// A verb of yours that must work: what it printed.
fn yours_ok(p: &Project, args: &[&str]) -> String {
    let out = yours(p, args, By::You);
    assert_eq!(code(&out), 0, "{args:?}: {}", p.said(&out));
    assert!(out.stderr.is_empty(), "{args:?}: {}", p.said(&out));
    p.stable(&text(&out.stdout))
}

/// A task's stored `state`, from its file.
fn stored(p: &Project, id: &str) -> String {
    let file =
        std::fs::read_to_string(tasks::task_dir(&p.root, &p.real(id)).join("task.toml")).unwrap();
    file.lines()
        .find_map(|l| l.strip_prefix("state = "))
        .map(|s| s.trim_matches('"').to_string())
        .unwrap_or_default()
}

/// The records of a task's log.
fn records(p: &Project, id: &str) -> Vec<Value> {
    std::fs::read_to_string(tasks::task_dir(&p.root, &p.real(id)).join("log.jsonl"))
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

/// Every task of `list --all`: (id, number, shown).
fn rows(p: &Project) -> Vec<(String, String, String)> {
    p.json(&["task", "list", "--all"])["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| {
            (
                t["id"].as_str().unwrap().to_string(),
                t["number"].as_str().unwrap_or("").to_string(),
                t["shown"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

/// The tasks of a task's number: the ones whose number is `2` or starts `2.`.
fn under(p: &Project, number: &str) -> Vec<String> {
    rows(p)
        .into_iter()
        .filter(|(_, n, _)| n == number || n.starts_with(&format!("{number}.")))
        .map(|(id, _, _)| id)
        .collect()
}

#[test]
fn approve_makes_the_unit_and_everything_under_it_todo_and_writes_one_state_record_each() {
    let p = project("approve");
    let tasks_ = under(&p, "2");
    assert_eq!(tasks_.len(), 4, "{tasks_:?}");
    for id in &tasks_ {
        assert_eq!(stored(&p, id), "proposed", "{id}");
    }
    let said = yours_ok(&p, &["task", "approve", "f2w0"]);
    golden("task-approve.txt", &said);
    for id in &tasks_ {
        assert_eq!(stored(&p, id), "todo", "{id}");
        let last = records(&p, id).pop().unwrap();
        assert_eq!(last["type"], "state", "{id}: {last}");
        assert_eq!(
            (
                last["from"].as_str(),
                last["to"].as_str(),
                last["by"].as_str()
            ),
            (Some("proposed"), Some("todo"), Some("you")),
            "{id}"
        );
    }
    // the task is not proposed any more, and nothing else was touched
    let shown: Vec<String> = rows(&p).into_iter().map(|(_, _, s)| s).collect();
    assert!(!shown.is_empty());
    assert_eq!(stored(&p, "d3r0"), "proposed");
    assert_eq!(stored(&p, "k1a0"), "todo");
    // a second approval is refused: it is not proposed any more
    let again = yours(&p, &["task", "approve", "f2w0"], By::You);
    assert_eq!(code(&again), 2);
    assert!(
        p.said(&again).contains("is todo, not proposed"),
        "{}",
        p.said(&again)
    );
}

#[test]
fn approve_without_leaves_out_what_it_names_and_is_refused_when_what_is_left_needs_it() {
    let p = project("without");
    // 2.3 creates a test that reads nothing: it can be left out
    let said = yours_ok(&p, &["task", "approve", "f2w0", "--without", "f2w3"]);
    assert!(said.contains("1 left out"), "{said}");
    assert_eq!(stored(&p, "f2w3"), "dropped");
    assert_eq!(stored(&p, "f2w1"), "todo");
    assert_eq!(stored(&p, "f2w2"), "todo");
    let last = records(&p, "f2w3").pop().unwrap();
    assert_eq!(last["to"], "dropped");
    assert!(last["why"].as_str().unwrap().contains("left out"), "{last}");
    // one leaf creates what the other reads: leaving the first out while the second is approved is refused, and the need is named
    let mut p = project("without-needs");
    let pair = "[[task]]\nkey = \"pair\"\nunder = \"TOP\"\ntitle = \"A pair\"\n[[task]]\nkey = \"maker\"\nunder = \"pair\"\ncreates = \"blog/pairs.py::make_pair\"\nnode-kind = \"function\"\ndescription = \"a pair of a post and its author\"\n[[task]]\nkey = \"user\"\nunder = \"pair\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"show the author beside each post\"\n[[task.reads]]\nnode = \"blog/pairs.py::make_pair\"\nwhy = \"the pair to show\"\n";
    let out = p.plan_body(pair, By::Agent("session-p"), &["--json"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    for (key, id) in ids_of(&p, &out) {
        p.ids.push((format!("t-{key}"), id));
    }
    let out = yours(
        &p,
        &["task", "approve", "t-pair", "--without", "t-maker"],
        By::You,
    );
    assert_eq!(code(&out), 2, "{}", p.said(&out));
    let said = p.said(&out);
    assert!(
        said.contains("needs")
            && said.contains("blog/pairs.py::make_pair")
            && said.contains("which `--without` leaves out"),
        "{said}"
    );
    for id in ["t-pair", "t-maker", "t-user"] {
        assert_eq!(stored(&p, id), "proposed", "nothing was written: {id}");
    }
    // leaving both out is fine
    yours_ok(
        &p,
        &[
            "task",
            "approve",
            "t-pair",
            "--without",
            "t-maker",
            "t-user",
        ],
    );
    assert_eq!(stored(&p, "t-user"), "dropped");
    // a task that is not under the task
    let p = project("without-outside");
    let out = yours(
        &p,
        &["task", "approve", "f2w0", "--without", "d3r1"],
        By::You,
    );
    assert_eq!(code(&out), 2);
    assert!(p.said(&out).contains("is not under"), "{}", p.said(&out));
}

#[test]
fn approve_is_yours_a_writer_not_known_is_refused_naming_as_you() {
    let p = project("approve-who");
    // no terminal, no variable, no `--as`
    let out = yours(&p, &["task", "approve", "f2w0"], By::Nobody);
    assert_eq!(code(&out), 2);
    assert!(p.said(&out).contains("--as you"), "{}", p.said(&out));
    assert_eq!(stored(&p, "f2w0"), "proposed");
    // a named agent: an agent proposes, and does not decide
    let mut command = p.command(&["task", "approve", "f2w0", "--as", "claude-D"]);
    command.env("CLAUDECODE", "1");
    let out = command.output().unwrap();
    assert_eq!(code(&out), 2);
    assert!(p.said(&out).contains("is an agent"), "{}", p.said(&out));
    assert_eq!(stored(&p, "f2w0"), "proposed");
    // a known agent program, no name: yours through it (its tool asked you first), and the log says so
    let out = yours(&p, &["task", "approve", "f2w0"], By::Agent("session-x"));
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    assert_eq!(stored(&p, "f2w0"), "todo");
    assert_eq!(
        records(&p, "f2w0").pop().unwrap()["by"],
        "you, through claude"
    );
    // `--as you` inside the program says the same; and a name is not taken from `names.toml`
    let mut command = p.command(&["task", "approve", "d3r0", "--as", "you"]);
    command
        .env("CLAUDECODE", "1")
        .env("CLAUDE_CODE_SESSION_ID", "s9");
    assert_eq!(code(&command.output().unwrap()), 0);
    assert_eq!(
        records(&p, "d3r0").pop().unwrap()["by"],
        "you, through claude"
    );
    assert!(
        !tasks::store_dir(&p.root).join("names.toml").exists()
            || !std::fs::read_to_string(tasks::store_dir(&p.root).join("names.toml"))
                .unwrap()
                .contains("s9")
    );
}

/// A task of three drafts, planned by an agent: proposed, with each part a draft.
const TRIO: &str = "[[task]]\nkey = \"trio\"\nunder = \"TOP\"\ntitle = \"Three parts\"\nplan = \"One feature in three parts.\"\n[[task]]\nkey = \"a\"\nunder = \"trio\"\ntitle = \"Part A\"\nplan = \"The first part.\"\n[[task]]\nkey = \"b\"\nunder = \"trio\"\ntitle = \"Part B\"\nplan = \"The second part.\"\n[[task]]\nkey = \"c\"\nunder = \"trio\"\ntitle = \"Part C\"\nplan = \"The third part.\"\n";

fn ids_of(p: &Project, out: &Output) -> Vec<(String, String)> {
    let value: Value =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {}", p.said(out)));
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

/// The three parts of `TRIO`, planned by an agent into a project, with B split into two leaves.
fn trio(label: &str, split_before_approval: bool) -> (Project, Vec<String>) {
    let mut p = project(label);
    let out = p.plan_body(TRIO, By::Agent("session-p"), &["--json"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    for (key, id) in ids_of(&p, &out) {
        p.ids.push((format!("t-{key}"), id));
    }
    let mut leaves = Vec::new();
    if split_before_approval {
        leaves = split_b(&mut p);
    }
    (p, leaves)
}

/// Part B is split by the agent: it becomes a branch, proposed, with two leaves proposed.
fn split_b(p: &mut Project) -> Vec<String> {
    let split = format!(
        "[[task]]\nkey = \"{}\"\nplan = \"The second part, in two.\"\n[[task]]\nkey = \"b1\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the newest first\"\n[[task]]\nkey = \"b2\"\nchanges = \"blog/feed.py::build_feed\"\ndescription = \"leave out the posts of a user nobody follows\"\n",
        p.real("t-b")
    );
    let out = p.plan_body(
        &split,
        By::Agent("session-p"),
        &["--under", "t-b", "--json"],
    );
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let leaves: Vec<String> = ids_of(p, &out)
        .into_iter()
        .filter(|(k, _)| k.starts_with('b'))
        .map(|(_, id)| id)
        .collect();
    assert_eq!(leaves.len(), 2);
    assert_eq!(stored(p, "t-b"), "proposed");
    leaves
}

#[test]
fn a_part_is_approved_alone_and_the_parent_approval_takes_the_rest_along() {
    let (p, leaves) = trio("branch-parent", true);
    // a draft has no plan to approve
    let out = yours(&p, &["task", "approve", "t-a"], By::You);
    assert_eq!(code(&out), 2);
    assert!(p.said(&out).contains("is a draft"), "{}", p.said(&out));
    // B is proposed under a task that is still proposed: it is approved alone, with what is under it, and the task above stays proposed
    let said = yours_ok(&p, &["task", "approve", "t-b"]);
    assert!(said.contains("still a draft") || !said.is_empty(), "{said}");
    assert_eq!(stored(&p, "t-b"), "todo");
    for leaf in &leaves {
        assert_eq!(stored(&p, leaf), "todo", "{leaf}");
    }
    assert_eq!(
        stored(&p, "t-trio"),
        "proposed",
        "the task above is not approved with it"
    );
    // the task above, then: what is proposed under it is what is left of it, and the drafts stay
    let said = yours_ok(&p, &["task", "approve", "t-trio"]);
    assert!(said.contains("still a draft"), "{said}");
    assert_eq!(stored(&p, "t-trio"), "todo");
    assert_eq!(stored(&p, "t-a"), "draft");
    assert_eq!(stored(&p, "t-c"), "draft");
}

#[test]
fn level_one_approved_then_one_branch_split_and_approved_only_that_branchs_leaves_are_todo() {
    let (mut p, _) = trio("branch-only", false);
    // level 1: the task is approved, and its three parts are drafts: nothing under it becomes todo
    let said = yours_ok(&p, &["task", "approve", "t-trio"]);
    assert!(said.contains("1 task is todo"), "{said}");
    assert_eq!(stored(&p, "t-trio"), "todo");
    for part in ["t-a", "t-b", "t-c"] {
        assert_eq!(stored(&p, part), "draft", "{part}");
    }
    // B is split by the agent, and approved on its own: its leaves are todo, the other parts are still drafts
    let leaves = split_b(&mut p);
    yours_ok(&p, &["task", "approve", "t-b"]);
    assert_eq!(stored(&p, "t-b"), "todo");
    for leaf in &leaves {
        assert_eq!(stored(&p, leaf), "todo", "{leaf}");
    }
    assert_eq!(stored(&p, "t-a"), "draft");
    assert_eq!(stored(&p, "t-c"), "draft");
}

#[test]
fn send_back_needs_a_line_and_leaves_a_proposal_proposed_with_the_line_first_in_its_brief() {
    let p = project("send-back");
    let out = yours(&p, &["task", "send-back", "f2w0"], By::You);
    assert_eq!(code(&out), 2);
    assert!(p.said(&out).contains("needs a line"), "{}", p.said(&out));
    let out = yours(&p, &["task", "send-back", "f2w0", "   "], By::You);
    assert_eq!(code(&out), 2);
    assert_eq!(records(&p, "f2w0").len(), 1, "nothing was written");
    let said = yours_ok(
        &p,
        &[
            "task",
            "send-back",
            "f2w0",
            "Split the feed change: one node for the filter, one for the order.",
        ],
    );
    golden("task-send-back.txt", &said);
    assert_eq!(stored(&p, "f2w0"), "proposed");
    let log = records(&p, "f2w0");
    let sent = log.last().unwrap();
    assert_eq!(sent["type"], "sent-back");
    assert_eq!(sent["by"], "you");
    assert_eq!(sent["on"], "e1", "it refuses the plan that made the unit");
    assert_eq!(
        sent["text"],
        "Split the feed change: one node for the filter, one for the order."
    );
    // the list still says proposed, and the brief starts with the line, before its plan
    let list = p.ok(&["task", "list"]);
    assert!(list.contains("proposed"), "{list}");
    let shown = p.ok(&["task", "show", "f2w0"]);
    let at = shown.find("SENT BACK").unwrap_or_else(|| panic!("{shown}"));
    assert!(
        shown[at..].contains("by the user ") && shown[at..].contains(" · \"Split the feed change"),
        "{shown}"
    );
    assert!(at < shown.find("DOCUMENTS").unwrap(), "{shown}");
    // approving it afterwards answers the line: the brief does not start with it any more
    yours_ok(&p, &["task", "approve", "f2w0"]);
    assert!(!p.ok(&["task", "show", "f2w0"]).contains("SENT BACK"));
    // an approved plan is not sent back
    let out = yours(&p, &["task", "send-back", "f2w0", "no"], By::You);
    assert_eq!(code(&out), 2);
    assert!(
        p.said(&out).contains("is approved (todo)"),
        "{}",
        p.said(&out)
    );
}

/// Walks a project's files, as a list of (path, bytes), but for the repository's own folder and V-NOC's.
fn tree_bytes(root: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        let mut entries: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().collect();
        entries.sort_by_key(|e| e.path());
        for entry in entries {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            if name == ".git" || name == ".vnoc" || name == "__pycache__" {
                continue;
            }
            if path.is_dir() {
                walk(root, &path, out);
            } else {
                out.push((
                    path.strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .to_string(),
                    std::fs::read(&path).unwrap(),
                ));
            }
        }
    }
    let mut out = Vec::new();
    walk(root, root, &mut out);
    out
}

#[test]
fn drop_says_what_stays_in_the_code_and_changes_no_file() {
    let p = project("drop-stays");
    // the code its leaves wrote: `Like` (1.1.1, done) and `save_like` (1.1.2, doing), and the file they are in
    std::fs::write(
        p.root.join("blog/models/like.py"),
        "class Like:\n    def __init__(self, user_id, post_id):\n        self.user_id = user_id\n        self.post_id = post_id\n",
    )
    .unwrap();
    std::fs::write(
        p.root.join("blog/store/likes.py"),
        "def save_like(store, like):\n    return store.put(like)\n",
    )
    .unwrap();
    tasks::set_state(&p.root, &p.real("k1b1"), "done");
    let before = tree_bytes(&p.root);
    let said = yours_ok(
        &p,
        &["task", "drop", "k1a0", "no likes in the first version"],
    );
    assert!(
        said.contains("dropped: Add likes (k1a0) · 5 open tasks dropped, 1 done kept. Nobody was waiting on it."),
        "{said}"
    );
    assert!(
        said.contains("in the code, written by its leaves:"),
        "{said}"
    );
    let line = |node: &str| {
        said.lines()
            .find(|l| l.contains(node))
            .unwrap_or_else(|| panic!("{node}: {said}"))
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    assert_eq!(
        line("blog/models/like.py::Like"),
        "blog/models/like.py::Like 1.1.1 done"
    );
    // the file is in the code too, and no leaf creates it: it is not listed, only what its leaves wrote
    assert_eq!(
        line("blog/store/likes.py::save_like"),
        "blog/store/likes.py::save_like 1.1.2 was doing"
    );
    assert!(
        said.contains("V-NOC changes no code. To take it out: plan a removal, or use git."),
        "{said}"
    );
    // the count that nobody wrote is not in the list: it is not in the code
    assert!(!said.contains("count_likes"), "{said}");
    // no file of the project changed
    assert_eq!(
        tree_bytes(&p.root),
        before,
        "drop changed a file of the code"
    );
    // what is open is dropped, what is done stays, and the done leaf has no new record
    assert_eq!(stored(&p, "k1a0"), "dropped");
    assert_eq!(stored(&p, "k1b2"), "dropped");
    assert_eq!(stored(&p, "k1b3"), "dropped");
    assert_eq!(stored(&p, "k1b1"), "done");
    assert!(
        records(&p, "k1b1")
            .iter()
            .all(|r| r["type"] != "state" || r["to"] != "dropped")
    );
    let last = records(&p, "k1b2").pop().unwrap();
    assert_eq!(
        (
            last["type"].as_str(),
            last["from"].as_str(),
            last["to"].as_str()
        ),
        (Some("state"), Some("doing"), Some("dropped"))
    );
    assert_eq!(
        last["why"],
        format!(
            "dropped with {}: no likes in the first version",
            p.real("k1a0")
        )
    );
    assert_eq!(
        records(&p, "k1a0").pop().unwrap()["why"],
        "no likes in the first version"
    );
    // everything the task has is `dropped` in the outline (its ghosts are gone from `computed`: the lib test of `tasks/act.rs`)
    let outline = p.ok(&["task", "outline", "k1a0"]);
    assert!(
        outline.contains("1.1.3 + count_likes  dropped"),
        "{outline}"
    );
}

/// A plan of a new folder with a new file in it and two functions: the leaf names a node, the core makes no task.
const NEW_FOLDER_PLAN: &str = "[[task]]\nkey = \"badges\"\nunder = \"TOP\"\ntitle = \"Badges\"\ndescription = \"a badge for the posts with the most likes\"\n\n[[task]]\nkey = \"one\"\nunder = \"badges\"\ncreates = \"blog/badges/store.py::save_badge\"\nnode-kind = \"function\"\ndescription = \"keep one badge for a post\"\n\n[[task]]\nkey = \"two\"\nunder = \"badges\"\ncreates = \"blog/badges/store.py::count_badges\"\nnode-kind = \"function\"\ndescription = \"how many badges a post has\"\n";

#[test]
fn a_new_folder_and_a_new_file_with_no_task_are_said_in_the_brief_of_each_leaf_outermost_first_and_the_plan_lists_them()
 {
    let p = project("new-folder");
    // the text of the answer, before it is written
    let dry = p.plan_body(NEW_FOLDER_PLAN, By::You, &["--dry-run"]);
    assert_eq!(code(&dry), 0, "{}", p.said(&dry));
    let said = text(&dry.stdout);
    assert!(
        said.contains("blog/badges/store.py    no task of its own  · written into by 4.1, 4.2"),
        "{said}"
    );
    let out = p.plan_body(NEW_FOLDER_PLAN, By::You, &["--json"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    // the plan has the three tasks its file names, numbered from 1, and no other
    let numbers: Vec<&str> = value["answer"]["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["number"].as_str().unwrap_or(""))
        .collect();
    assert_eq!(numbers, ["4", "4.1", "4.2"], "{value}");
    // the folder and the file are listed, each with the leaves that write into it and no task of its own
    let listed: Vec<(String, bool, Vec<String>)> = value["answer"]["new_files"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|n| n["kind"] == "folder" || n["kind"] == "file")
        .map(|n| {
            (
                n["address"].as_str().unwrap().to_string(),
                n["no_task"].as_bool().unwrap(),
                n["writers"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|w| w.as_str().unwrap().to_string())
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        listed,
        vec![
            (
                "blog/badges".to_string(),
                true,
                vec!["4.1".to_string(), "4.2".to_string()]
            ),
            (
                "blog/badges/store.py".to_string(),
                true,
                vec!["4.1".to_string(), "4.2".to_string()]
            ),
        ]
    );
    // the brief of each leaf says what is not there yet, the outermost first
    let ids = ids_of(&p, &out);
    for key in ["one", "two"] {
        let id = &ids.iter().find(|(k, _)| k == key).unwrap().1;
        let shown = p.json(&["task", "show", id]);
        assert_eq!(
            shown["write"][0]["implied"],
            serde_json::json!([
                "`blog/badges` does not exist yet: create it if it is not there",
                "`blog/badges/store.py` does not exist yet: create it if it is not there"
            ]),
            "{key}"
        );
        let said = p.ok(&["task", "show", id]);
        let at = |needle: &str| {
            said.find(needle)
                .unwrap_or_else(|| panic!("{needle}: {said}"))
        };
        assert!(
            at("`blog/badges` does not") < at("`blog/badges/store.py` does not"),
            "{said}"
        );
    }
}

#[test]
fn a_plan_that_names_the_leaf_creating_the_file_makes_the_leaves_that_write_in_it_wait_for_it() {
    let p = project("new-folder-named");
    let named = NEW_FOLDER_PLAN.replace(
        "[[task]]\nkey = \"one\"",
        "[[task]]\nkey = \"file\"\nunder = \"badges\"\ncreates = \"blog/badges/store.py\"\nnode-kind = \"file\"\ndescription = \"where badges are kept\"\n\n[[task]]\nkey = \"one\"",
    );
    let out = p.plan_body(&named, By::You, &["--json"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    let tasks_ = value["answer"]["tasks"].as_array().unwrap();
    let number_of = |key: &str| {
        tasks_.iter().find(|t| t["key"] == key).unwrap()["number"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let (file, one, two) = (number_of("file"), number_of("one"), number_of("two"));
    assert_eq!(
        (file.as_str(), one.as_str(), two.as_str()),
        ("4.1", "4.2", "4.3")
    );
    for key in ["one", "two"] {
        let waits: Vec<&str> = tasks_.iter().find(|t| t["key"] == key).unwrap()["needs"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|n| {
                n["nodes"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|x| x == "blog/badges/store.py")
            })
            .map(|n| n["number"].as_str().unwrap())
            .collect();
        assert!(
            waits.contains(&"4.1"),
            "{key} waits for the leaf that creates the file: {waits:?}"
        );
    }
    // the file has its task now: it is said so, and the leaves that write in it have no line of it in their brief
    let listed = value["answer"]["new_files"]
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n["address"] == "blog/badges/store.py")
        .unwrap();
    assert_eq!(
        (listed["no_task"].as_bool(), listed["made_by"].as_str()),
        (Some(false), Some("4.1"))
    );
    let ids = ids_of(&p, &out);
    let id = &ids.iter().find(|(k, _)| k == "one").unwrap().1;
    let shown = p.json(&["task", "show", id]);
    assert_eq!(
        shown["write"][0]["implied"],
        serde_json::json!(["`blog/badges` does not exist yet: create it if it is not there"]),
        "the folder has no task, the file has one"
    );
}

#[test]
fn two_removals_whose_nodes_name_each_other_plan_with_no_need_between_them_and_research_with_reads_plans()
 {
    let p = project("removals-and-research");
    // two functions that call each other, in a file of their own
    std::fs::write(
        p.root.join("blog/pingpong.py"),
        "def ping():\n    return pong()\n\n\ndef pong():\n    return ping()\n",
    )
    .unwrap();
    let plan = "[[task]]\nkey = \"gone\"\nunder = \"TOP\"\ntitle = \"Take the posts store out\"\ndescription = \"nothing reads posts from the store any more\"\n\n[[task]]\nkey = \"a\"\nunder = \"gone\"\nremoves = \"blog/pingpong.py::ping\"\ndescription = \"nothing calls ping once pong goes too\"\n\n[[task]]\nkey = \"b\"\nunder = \"gone\"\nremoves = \"blog/pingpong.py::pong\"\ndescription = \"nothing calls pong once ping goes too\"\n\n[[task]]\nkey = \"look\"\nunder = \"gone\"\ntitle = \"Who still reads posts?\"\ndescription = \"find every reader of the store before it goes\"\nno-code = true\nreads = [ { node = \"blog/store/posts.py::get_post\", why = \"the one read that stays\" } ]\n";
    let out = p.plan_body(plan, By::You, &["--json"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    let tasks_ = value["answer"]["tasks"].as_array().unwrap();
    for key in ["a", "b", "look"] {
        let t = tasks_.iter().find(|t| t["key"] == key).unwrap();
        assert_eq!(t["needs"], serde_json::json!([]), "{key}: {t}");
    }
    // the research is a task and not a draft, with its read kept
    let ids = ids_of(&p, &out);
    let id = &ids.iter().find(|(k, _)| k == "look").unwrap().1;
    let shown = p.json(&["task", "show", id]);
    assert_eq!(
        shown["head"]["shown"], "ready",
        "a task, not a draft: {shown}"
    );
    assert_eq!(shown["context"][0]["node"], "blog/store/posts.py::get_post");
    assert_eq!(shown["context"][0]["why"], "the one read that stays");
}

#[test]
fn drop_says_who_waits_for_what_it_creates_and_their_touches_are_gone() {
    let mut p = project("drop-waits");
    let reader = "[[task]]\nkey = \"badges\"\nunder = \"TOP\"\ntitle = \"Badges\"\n[[task]]\nkey = \"badge\"\nunder = \"badges\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"a badge for the posts with the most likes\"\n[[task.reads]]\nnode = \"blog/store/likes.py::count_likes\"\nwhy = \"how many likes a post has\"\n";
    let out = p.plan_body(reader, By::You, &["--json"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let badge = ids_of(&p, &out)
        .into_iter()
        .find(|(k, _)| k == "badge")
        .unwrap()
        .1;
    p.ids.push(("b4dg".to_string(), badge));
    let said = yours_ok(&p, &["task", "drop", "k1a0", "likes are out"]);
    assert!(said.contains("Waiting on it:"), "{said}");
    assert!(
        said.lines().any(|l| l.contains("reads what this creates")
            && l.contains("blog/store/likes.py::count_likes")),
        "{said}"
    );
    // its read waits for what will never be made: `list` says waiting, and the brief names the giver, dropped
    let row = rows(&p)
        .into_iter()
        .find(|(id, _, _)| id == "b4dg")
        .unwrap_or_else(|| panic!("{:?}", rows(&p)));
    assert_eq!(row.2, "waiting");
    let waiting = p.ok(&["task", "show", "b4dg"]);
    assert!(
        waiting.contains("WAITS FOR")
            && waiting.contains("blog/store/likes.py::count_likes  (dropped, nobody has it)"),
        "{waiting}"
    );
}

#[test]
fn delete_says_who_waits_and_a_deleted_task_is_waited_for_until_it_is_restored_or_the_need_is_taken_away() {
    let p = planned(scratch("delete-waits"));
    yours_ok(&p, &["task", "need", "k1c2", "--on", "k1b2", "--why", "the shade"]);
    let shown_before: Vec<String> = ["k1c1", "k1c2"].map(|id| p.ok(&["task", "show", id])).to_vec();
    let rows_before = rows(&p);
    let file = |p: &Project, id: &str| std::fs::read_to_string(tasks::task_dir(&p.root, &p.real(id)).join("task.toml")).unwrap();
    let files_before = [file(&p, "k1b2"), file(&p, "k1c2")];

    // `delete` says who waits, as `drop` does, and then how to put it back
    let said = yours_ok(&p, &["task", "delete", "k1b2"]);
    let entry = said.rsplit("vnoc task restore ").next().unwrap().trim().to_string();
    // the entry's name ends with the id, which the text above has by its short name
    let trashed = entry.replace("k1b2", &p.real("k1b2"));
    assert_eq!(
        said,
        format!("deleted: save_like (k1b2) · 1 task is in the trash: {entry}. Waiting on it:\n    1.2.1  k1c1  reads what this creates: blog/store/likes.py::save_like\n    1.2.2  k1c2  has a need on it, by hand\n  to put it back: vnoc task restore {entry}\n")
    );

    // the leaves wait as for a dropped task, and each brief says on what; the need that was typed stays in the file
    let now = rows(&p);
    for id in ["k1c1", "k1c2"] {
        assert_eq!(now.iter().find(|r| r.0 == id).unwrap().2, "waiting", "{id}: {now:?}");
    }
    let like = p.ok(&["task", "show", "k1c1"]);
    assert!(like.contains(" WAITS FOR   k1b2  blog/store/likes.py::save_like  (deleted, nobody has it)\n"), "{like}");
    let rank = p.ok(&["task", "show", "k1c2"]);
    assert!(rank.contains("             k1b2   the shade  (deleted, nobody has it)\n"), "{rank}");
    assert_eq!(file(&p, "k1c2"), files_before[1]);
    let listed = p.ok(&["task", "list", "--all"]);
    assert!(!listed.contains("no such task") && !listed.contains("problem"), "a delete is no damage: {listed}");
    let path = p.ok(&["task", "path", "k1c1", "--to", "k1b0"]);
    assert!(!path.contains("save_like"), "{path}");

    // restored: the leaves wait as before, and nothing was lost
    yours_ok(&p, &["task", "restore", &trashed]);
    assert_eq!(rows(&p), rows_before);
    assert_eq!([file(&p, "k1b2"), file(&p, "k1c2")], files_before);
    let shown_after: Vec<String> = ["k1c1", "k1c2"].map(|id| p.ok(&["task", "show", id])).to_vec();
    assert_eq!(shown_after, shown_before);

    // deleted again: `take` says it in the brief's words, under what is held and by name
    yours_ok(&p, &["task", "delete", "k1b2"]);
    // with the third leaf of 1.2 waiting too, the take of 1.2 starts nothing and says what each waits for
    yours_ok(&p, &["task", "need", "k1c3", "--on", "k1c1", "--why", "the router first"]);
    let out = p.agent("three", &["task", "take", "k1c0"]);
    let held = p.stable(&text(&out.stdout));
    assert!(held.contains("k1b2 (deleted, nobody has it)") && !held.contains("nowhere"), "{held}");
    let taken = p.says("three", &["task", "take", "k1c2"], 0);
    assert!(taken.contains("k1b2 (deleted, nobody has it)") && !taken.contains("nowhere"), "{taken}");

    // a new need on it is refused; the one there is taken away by the whole id, and the wait ends
    let out = yours(&p, &["task", "need", "k1c1", "--on", "k1b2", "--why", "x"], By::You);
    assert_eq!(code(&out), 2, "{}", p.said(&out));
    assert!(p.said(&out).contains("no task"), "{}", p.said(&out));
    let start: String = p.real("k1b2").chars().take(2).collect();
    let out = yours(&p, &["task", "need", "k1c2", "--on", &start, "--remove"], By::You);
    assert_eq!(code(&out), 2, "a start of an id that is nowhere names nothing: {}", p.said(&out));
    yours_ok(&p, &["task", "need", "k1c2", "--on", "k1b2", "--remove"]);
    assert!(!file(&p, "k1c2").contains(&p.real("k1b2")), "{}", file(&p, "k1c2"));
    let rank = p.ok(&["task", "show", "k1c2"]);
    assert!(!rank.contains("the shade") && !rank.contains("k1b2"), "{rank}");
}

#[test]
fn finish_says_a_need_on_a_deleted_task_as_one() {
    let p = hooked_project("finish-deleted");
    yours_ok(&p, &["task", "need", "k1b1", "--on", "k1c3", "--why", "the colour"]);
    let said = yours_ok(&p, &["task", "delete", "k1c3"]);
    assert!(said.contains("1.1.1  k1b1  has a need on it, by hand"), "{said}");
    let shown = p.ok(&["task", "show", "k1b1"]);
    assert!(shown.contains(" WAITS FOR   k1c3  the colour  (deleted, nobody has it)\n"), "{shown}");
    std::fs::write(
        p.root.join("blog/models/like.py"),
        "class Like:\n    def __init__(self, user_id, post_id):\n        self.user_id = user_id\n        self.post_id = post_id\n",
    )
    .unwrap();
    let done = p.says("one", &["task", "finish", "--changed", "built as planned"], 0);
    assert!(done.contains(" it needs k1c3, which is deleted\n"), "{done}");
}

#[test]
fn drop_on_a_leaf_a_done_leaf_and_a_task_with_no_line_is_refused_with_what_would_work() {
    let p = project("drop-refused");
    let out = yours(&p, &["task", "drop", "k1b3"], By::You);
    assert_eq!(code(&out), 2);
    assert!(p.said(&out).contains("says why"), "{}", p.said(&out));
    // a done leaf is dropped while it has not landed (`model/01` §2); the node it wrote is what stays
    tasks::set_state(&p.root, &p.real("k1b1"), "done");
    std::fs::write(
        p.root.join("blog/models/like.py"),
        "class Like:\n    def __init__(self, user_id, post_id):\n        self.user_id = user_id\n        self.post_id = post_id\n",
    )
    .unwrap();
    let said = yours_ok(&p, &["task", "drop", "k1b1", "no"]);
    assert!(said.contains("1 done task dropped, 0 done kept"), "{said}");
    assert!(
        said.contains("blog/models/like.py::Like") && said.contains("done"),
        "{said}"
    );
    assert_eq!(stored(&p, "k1b1"), "dropped");
    // a leaf alone
    let said = yours_ok(&p, &["task", "drop", "k1b3", "not needed"]);
    assert!(said.contains("1 open task dropped, 0 done kept"), "{said}");
    assert_eq!(stored(&p, "k1b3"), "dropped");
    let out = yours(&p, &["task", "drop", "k1b3", "again"], By::You);
    assert_eq!(code(&out), 2);
    assert!(p.said(&out).contains("dropped already"), "{}", p.said(&out));
    // a writer not known
    let out = yours(&p, &["task", "drop", "k1b2", "no"], By::Nobody);
    assert_eq!(code(&out), 2);
    assert!(p.said(&out).contains("--as you"), "{}", p.said(&out));
}

#[test]
fn a_task_in_the_middle_of_a_proposed_plan_is_approved_alone_and_so_is_a_plan_of_one_task_made_by_add()
 {
    let p = project("approve-top");
    // 2.1 of the follows plan (f2w0) is proposed under a proposed task: approved alone, the task above stays proposed
    yours_ok(&p, &["task", "approve", "f2w1"]);
    assert_eq!(stored(&p, "f2w1"), "todo");
    assert_eq!(
        stored(&p, "f2w0"),
        "proposed",
        "the task above is not approved with it"
    );
    // a plan of one task, made by an agent with `add`: it is proposed on its own
    let out = p.run(&[
        "task",
        "add",
        "Count the likes of a post",
        "--changes",
        "blog/feed.py::build_feed",
        "--description",
        "show the number of likes a post has beside it",
        "--as",
        "claude-A",
    ]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let listed = p.json(&["task", "list", "--all"]);
    let one = listed["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|t| t["title"] == "Count the likes of a post")
        .map(|t| t["id"].as_str().unwrap().to_string())
        .expect("the task made by add is listed");
    let state_of = |id: &str| {
        let file = std::fs::read_to_string(tasks::task_dir(&p.root, &p.real(id)).join("task.toml"))
            .unwrap();
        file.lines()
            .find_map(|l| l.strip_prefix("state = "))
            .map(|s| s.trim_matches('"').to_string())
            .unwrap_or_default()
    };
    assert_eq!(state_of(&one), "proposed");
    let out = yours(&p, &["task", "approve", &one], By::You);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    assert_eq!(state_of(&one), "todo");
}

#[test]
fn delete_asks_nothing_of_a_unit_nobody_approved_and_restore_puts_it_back() {
    let p = project("delete");
    let said = yours_ok(&p, &["task", "delete", "d3r0"]);
    assert!(
        said.contains("deleted: Rename Post.body to text (d3r0)"),
        "{said}"
    );
    let entry = said
        .split("vnoc task restore ")
        .nth(1)
        .unwrap()
        .lines()
        .next()
        .unwrap()
        .trim()
        .to_string();
    assert!(!p.ok(&["task", "list"]).contains("Rename Post.body"));
    // a writer not known cannot put it back
    let entry = p.real_text(&entry);
    let out = yours(&p, &["task", "restore", &entry], By::Nobody);
    assert_eq!(code(&out), 2);
    assert!(p.said(&out).contains("--as you"), "{}", p.said(&out));
    let said = yours_ok(&p, &["task", "restore", &entry]);
    assert!(
        said.contains("restored: Rename Post.body to text (d3r0)"),
        "{said}"
    );
    assert!(p.ok(&["task", "list"]).contains("Rename Post.body"));
    // an entry that is not there
    let out = yours(&p, &["task", "restore", "20260101T000000_none"], By::You);
    assert_eq!(code(&out), 2);
    assert!(
        p.said(&out).contains("nothing in the trash"),
        "{}",
        p.said(&out)
    );
}

#[test]
fn delete_is_refused_for_a_unit_with_anything_doing_review_or_done_and_says_drop_it_instead() {
    let p = project("delete-refused");
    let out = yours(&p, &["task", "delete", "k1a0"], By::You);
    assert_eq!(code(&out), 2);
    let said = p.said(&out);
    assert!(
        said.contains("drop it instead") && said.contains("task drop k1a0"),
        "{said}"
    );
    assert_eq!(stored(&p, "k1a0"), "todo");
    // a leaf with work done is refused the same way: any task is deleted, and one with work started is not
    let out = yours(&p, &["task", "delete", "k1b1"], By::You);
    assert_eq!(code(&out), 2);
    assert!(p.said(&out).contains("drop it instead"), "{}", p.said(&out));
    // an approved task that nobody has started is deleted, and nothing is asked
    yours_ok(&p, &["task", "approve", "f2w0"]);
    yours_ok(&p, &["task", "delete", "f2w0"]);
    assert!(!p.ok(&["task", "list"]).contains("Follow users"));
}

#[test]
fn a_verb_of_yours_by_a_writer_not_known_writes_nothing() {
    let p = project("who-nothing");
    let before = tasks::snapshot(&p.root);
    for args in [
        vec!["task", "approve", "f2w0"],
        vec!["task", "send-back", "f2w0", "no"],
        vec!["task", "drop", "f2w0", "no"],
        vec!["task", "delete", "f2w0"],
        vec!["task", "restore", "x"],
    ] {
        let out = yours(&p, &args, By::Nobody);
        assert_eq!(code(&out), 2, "{args:?}");
        assert!(
            p.said(&out).contains("--as you"),
            "{args:?}: {}",
            p.said(&out)
        );
    }
    assert_eq!(tasks::snapshot(&p.root), before);
}

#[test]
fn your_verbs_print_json_with_schema_1_and_make_no_store_where_there_is_none() {
    let p = project("you-json");
    let approved = p.json(&["task", "approve", "f2w0", "--as", "you"]);
    assert_eq!(approved["schema"], 1);
    assert_eq!(approved["command"], "task approve");
    assert_eq!(approved["verb"], "approve");
    assert_eq!(
        (approved["written"].as_bool(), approved["by"].as_str()),
        (Some(true), Some("you"))
    );
    assert_eq!(approved["todo"].as_array().unwrap().len(), 4);
    assert_eq!(approved["moves"].as_array().unwrap().len(), 4);
    assert!(approved["rev"].as_u64().unwrap() > 0);
    let dropped = p.json(&["task", "drop", "k1b3", "not needed", "--as", "you"]);
    assert_eq!(dropped["verb"], "drop");
    assert_eq!(dropped["open_dropped"], 1);
    // a refusal is a value too, and writes nothing
    let out = p.run(&["task", "drop", "k1b3", "again", "--as", "you", "--json"]);
    assert_eq!(code(&out), 2);
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["written"], false);
    assert!(
        value["refused"][0]["why"]
            .as_str()
            .unwrap()
            .contains("dropped already")
    );
    // no store: nothing is made
    let root = scratch("you-nostore");
    tasks::miniblog_copy(&root, &tests_dir().join("fixtures/miniblog"));
    let out = run(&root, &["task", "approve", "x000", "--as", "you"]);
    assert_eq!(code(&out), 2);
    assert!(
        text(&out.stderr).contains("no store of tasks"),
        "{}",
        text(&out.stderr)
    );
    assert!(!root.join(".git/vnoc").exists());
}

// ------------------------------------------------------------------------------------------------------------ the due date (TK33a)

fn as_agent(mut command: Command) -> Command {
    command
        .env("CLAUDECODE", "1")
        .env("CLAUDE_CODE_SESSION_ID", "session-a");
    command
}

#[test]
fn edit_due_writes_the_date_and_its_note_and_show_says_it_and_none_takes_it_off() {
    let p = project("due");
    // nothing says a date until one is written
    let bare = p.ok(&["task", "show", "k1b3"]);
    assert!(!bare.contains("due"), "{bare}");
    assert!(p.json(&["task", "show", "k1b3"]).get("due").is_none());
    let out = p.run(&["task", "edit", "k1a0", "--due", "2026-12-20", "--as", "you"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    // the leaf has the task's date, from the task, and it is due soon on the 15th
    let shown = p.ok(&["task", "show", "k1b3"]);
    assert!(
        shown.contains(" due 2026-12-20, from Add likes · due soon\n"),
        "{shown}"
    );
    let value = p.json(&["task", "show", "k1b3"]);
    assert_eq!(value["due"]["day"], "2026-12-20");
    assert_eq!(value["due"]["from"], "Add likes");
    assert_eq!(value["due"]["mark"], "due soon");
    // the task's own line has no `from`
    let unit = p.ok(&["task", "show", "k1a0"]);
    assert!(unit.contains(" due 2026-12-20 · due soon\n"), "{unit}");
    // the same leaf on the 21st is late, and on the 1st it is neither
    let mut late = p.command(&["task", "show", "k1b3"]);
    late.env("VNOC_TODAY", "2026-12-21");
    assert!(text(&late.output().unwrap().stdout).contains("· late\n"));
    let mut far = p.command(&["task", "show", "k1b3"]);
    far.env("VNOC_TODAY", "2026-12-01");
    let far = text(&far.output().unwrap().stdout);
    assert!(far.contains(" due 2026-12-20, from Add likes\n"), "{far}");
    // the log says what it was and what it is
    let log = p.ok(&["task", "show", "k1a0", "--log"]);
    assert!(log.contains("due was none, now 2026-12-20"), "{log}");
    // none takes it off, and says so
    let out = p.run(&["task", "edit", "k1a0", "--due", "none", "--as", "you"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    assert!(!p.ok(&["task", "show", "k1b3"]).contains("due"));
    let log = p.ok(&["task", "show", "k1a0", "--log"]);
    assert!(log.contains("due was 2026-12-20, now none"), "{log}");
}

#[test]
fn a_date_that_is_not_a_day_is_refused_and_an_agents_edit_of_a_date_is_refused() {
    let p = project("due-refused");
    let out = p.run(&["task", "edit", "k1a0", "--due", "2026-13-01", "--as", "you"]);
    assert_eq!(code(&out), 2);
    assert!(p.said(&out).contains("is not a day"), "{}", p.said(&out));
    let out = p.run(&["task", "edit", "k1a0", "--due", "soon", "--as", "you"]);
    assert_eq!(code(&out), 2);
    // an agent's date is refused, with whose it is
    let out = as_agent(p.command(&["task", "edit", "k1b3", "--due", "2026-12-30"]))
        .output()
        .unwrap();
    assert_eq!(code(&out), 2, "{}", p.said(&out));
    assert!(p.said(&out).contains("a date is the user's"), "{}", p.said(&out));
    assert!(
        !p.ok(&["task", "show", "k1b3"]).contains("due"),
        "nothing was written"
    );
    // a plan file with a bad date is refused with its reason, nothing is written
    let body = "[[task]]\nkey = \"d\"\ntitle = \"Dated\"\ndue = \"2026-02-30\"\n";
    let out = p.plan_body(body, By::You, &["--dry-run"]);
    assert_eq!(code(&out), 2, "{}", p.said(&out));
    assert!(
        p.said(&out).contains("`due = \"2026-02-30\"` is not a day"),
        "{}",
        p.said(&out)
    );
}

// ------------------------------------------------------------------------------------------------------------ documents, by hand (FR7)

#[test]
fn edit_doc_writes_a_file_of_any_name_whole_marks_it_always_takes_the_mark_off_and_removes_it() {
    let p = project("doc-edit");
    let folder = p.root.join(".git/vnoc/tasks/tasks").join(p.id("k1a0"));
    let given = p.root.join("given.txt");
    std::fs::write(&given, "never delete a like by hand\nask before adding a column\n").unwrap();
    let edit = |args: &[&str]| {
        let mut all = vec!["task", "edit", "k1a0"];
        all.extend_from_slice(args);
        all.extend_from_slice(&["--as", "you"]);
        p.run(&all)
    };
    // a file of any name, whole; the note says which
    let out = edit(&["--doc", "conventions.md", "--file", given.to_str().unwrap()]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    assert_eq!(std::fs::read_to_string(folder.join("conventions.md")).unwrap(), "never delete a like by hand\nask before adding a column\n");
    assert!(p.ok(&["task", "show", "k1a0", "--log"]).contains("edited conventions.md"));
    // the task shows it, by name, beside the others (its own come first, plan.md before them); a leaf under it is not told: it is not always
    let own = p.ok(&["task", "show", "k1a0"]);
    assert!(own.contains("conventions.md") && own.contains("never delete a like by hand"), "{own}");
    assert!(!p.ok(&["task", "show", "k1b3"]).contains("never delete a like by hand"));
    // `--always` marks it: a leaf three levels down is told it, with where it is from
    let out = edit(&["--doc", "conventions.md", "--always"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let leaf = p.ok(&["task", "show", "k1b3"]);
    assert!(leaf.contains("never delete a like by hand") && leaf.contains("← from 1 Add likes · always"), "{leaf}");
    let task_toml = std::fs::read_to_string(folder.join("task.toml")).unwrap();
    assert!(task_toml.contains("file = \"conventions.md\"") && task_toml.contains("always = true"), "{task_toml}");
    // a second file replaces the first; standard input is `-`
    std::fs::write(&given, "one rule only\n").unwrap();
    assert_eq!(code(&edit(&["--doc", "conventions.md", "--file", given.to_str().unwrap()])), 0);
    assert_eq!(std::fs::read_to_string(folder.join("conventions.md")).unwrap(), "one rule only\n");
    let mut piped = p.command(&["task", "edit", "k1a0", "--doc", "conventions.md", "--file", "-", "--as", "you"]);
    piped.stdin(std::process::Stdio::piped());
    let mut child = piped.spawn().unwrap();
    std::io::Write::write_all(&mut child.stdin.take().unwrap(), b"from the pipe\n").unwrap();
    assert!(child.wait().unwrap().success());
    assert_eq!(std::fs::read_to_string(folder.join("conventions.md")).unwrap(), "from the pipe\n");
    // a file that is neither `.md` nor `.html` has a line whatever; an `.html` page has none, as a note has none; `plan.md` is a file like any other
    let out = edit(&["--doc", "scratch.txt", "--file", given.to_str().unwrap()]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    assert!(std::fs::read_to_string(folder.join("task.toml")).unwrap().contains("file = \"scratch.txt\""));
    let out = edit(&["--doc", "design.html", "--file", given.to_str().unwrap()]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    assert!(!std::fs::read_to_string(folder.join("task.toml")).unwrap().contains("design.html"), "a page is a document with no line");
    let out = edit(&["--doc", "plan.md", "--file", given.to_str().unwrap()]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    assert_eq!(std::fs::read_to_string(folder.join("plan.md")).unwrap(), "one rule only\n");
    // `--always false` takes the mark off: the leaf is no longer told, the file stays
    let out = edit(&["--doc", "conventions.md", "--always", "false"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    assert!(!p.ok(&["task", "show", "k1b3"]).contains("from the pipe"));
    assert!(folder.join("conventions.md").is_file());
    // its line stays: it says where the document is (a line comes after it: `scratch.txt`), and nothing else about it
    let task_toml = std::fs::read_to_string(folder.join("task.toml")).unwrap();
    assert!(task_toml.contains("file = \"conventions.md\"") && !task_toml.contains("file = \"conventions.md\"\nalways"), "{task_toml}");
    // `--remove` takes the file and its line away; one that is not there is refused
    let out = edit(&["--doc", "scratch.txt", "--remove"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    assert!(!folder.join("scratch.txt").exists());
    assert!(!std::fs::read_to_string(folder.join("task.toml")).unwrap().contains("scratch.txt"));
    let out = edit(&["--doc", "design.html", "--remove"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    assert!(!folder.join("design.html").exists());
    assert!(p.ok(&["task", "show", "k1a0", "--log"]).contains("removed design.html"));
    let out = edit(&["--doc", "never-there.md", "--remove"]);
    assert_eq!(code(&out), 2);
    assert!(p.said(&out).contains("the task has no document called `never-there.md`"), "{}", p.said(&out));
    // a name with a folder in it is no file of the folder, and a doc with nothing to do is refused
    let out = edit(&["--doc", "../k1b0/plan.md", "--file", given.to_str().unwrap()]);
    assert_eq!(code(&out), 2);
    assert!(p.said(&out).contains("no folder in it"), "{}", p.said(&out));
    let out = edit(&["--doc", "x.md"]);
    assert_eq!(code(&out), 2);
    assert!(p.said(&out).contains("says which document, and not what to do with it"), "{}", p.said(&out));
}

#[test]
fn an_agent_writes_any_document_and_one_that_reaches_everything_under_a_task_too() {
    let p = project("doc-agent");
    let given = p.root.join("given.txt");
    std::fs::write(&given, "an agent writes its own words\n").unwrap();
    let folder = p.root.join(".git/vnoc/tasks/tasks").join(p.id("k1b3"));
    // a note of its own
    let out = as_agent(p.command(&["task", "edit", "k1b3", "--doc", "notes.md", "--file", given.to_str().unwrap()])).output().unwrap();
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    assert!(folder.join("notes.md").is_file());
    // one that reaches everything under the task: nothing is refused for a line
    let out = as_agent(p.command(&["task", "edit", "k1b3", "--doc", "rules.md", "--file", given.to_str().unwrap(), "--always"])).output().unwrap();
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    assert!(folder.join("rules.md").is_file(), "it was written");
    // and it takes the mark off, and takes away the one the project's top has
    let out = as_agent(p.command(&["task", "edit", "k1b3", "--doc", "rules.md", "--always", "false"])).output().unwrap();
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let top = p.id("m0a1");
    let out = as_agent(p.command(&["task", "edit", &top, "--doc", "rules.md", "--remove"])).output().unwrap();
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    assert!(!p.root.join(".git/vnoc/tasks/tasks").join(&top).join("rules.md").exists(), "taken away");
}

// ------------------------------------------------------------------------------------------------------------ pages for people (FR9)

/// What the fixture's page says, and what it must never be printed as: a word of its script and a word of its text.
const FLOW_SCRIPT: &str = "addEventListener";
const FLOW_TEXT: &str = "Draw the path";

#[test]
fn a_page_on_add_likes_is_named_and_never_printed_by_show_and_show_docs_and_a_leaf_under_it_names_it_only_when_it_is_always() {
    let p = project("page-named");
    let page = "a page for people: open it on screen";
    // the fixture's own page is a file of Add likes, with no line
    let folder = p.root.join(".git/vnoc/tasks/tasks").join(p.id("k1a0"));
    assert!(folder.join("likes-flow.html").is_file());
    assert!(!std::fs::read_to_string(folder.join("task.toml")).unwrap().contains("likes-flow.html"), "an .html file of the folder is a document with no line");
    // the brief of the task: named, with its source, and none of it printed
    let own = p.ok(&["task", "show", "k1a0"]);
    let line = own.lines().find(|l| l.contains("likes-flow.html")).unwrap_or_else(|| panic!("{own}"));
    assert!(line.contains(page) && line.ends_with("← this task"), "{own}");
    assert!(!own.contains(FLOW_SCRIPT) && !own.contains(FLOW_TEXT), "{own}");
    // `show --docs`: the line above, and its text is not printed
    let docs = p.ok(&["task", "show", "k1a0", "--docs"]);
    assert!(docs.contains(&format!("likes-flow.html: {page}; it is never printed")), "{docs}");
    assert!(!docs.contains(FLOW_SCRIPT) && !docs.contains(FLOW_TEXT), "{docs}");
    // and as data: a page, with no text
    let json = p.json(&["task", "show", "k1a0", "--docs"]);
    let flow = json["documents"].as_array().unwrap().iter().find(|d| d["name"] == "likes-flow.html").unwrap();
    assert_eq!((flow["page"].as_bool(), flow["text"].is_null(), flow["always"].as_bool()), (Some(true), true, Some(false)), "{flow}");
    // the brief of a leaf under it does not name it: it is not `always`
    let leaf = p.ok(&["task", "show", "k1b3"]);
    assert!(!leaf.contains("likes-flow"), "{leaf}");
    assert!(!p.ok(&["task", "show", "k1b3", "--docs"]).contains("likes-flow"));
    // marked `always`, the brief of the leaf names it with its source and prints none of it
    let out = p.run(&["task", "edit", "k1a0", "--doc", "likes-flow.html", "--always", "--as", "you"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let leaf = p.ok(&["task", "show", "k1b3"]);
    let line = leaf.lines().find(|l| l.contains("likes-flow.html")).unwrap_or_else(|| panic!("{leaf}"));
    assert!(line.contains(page) && line.ends_with("← from 1 Add likes"), "{leaf}");
    assert!(!leaf.contains(FLOW_SCRIPT) && !leaf.contains(FLOW_TEXT), "{leaf}");
    let docs = p.ok(&["task", "show", "k1b3", "--docs"]);
    assert!(docs.contains("likes-flow.html · always (from 1 Add likes)") && docs.contains(page), "{docs}");
    assert!(!docs.contains(FLOW_SCRIPT) && !docs.contains(FLOW_TEXT), "{docs}");
    // the brief as data has it in its links, with `page`, and the page's words nowhere
    let brief = p.json(&["task", "show", "k1b3"]);
    let link = brief["documents"]["links"].as_array().unwrap().iter().find(|l| l["at"] == "likes-flow.html").unwrap_or_else(|| panic!("{brief}"));
    assert_eq!((link["page"].as_bool(), link["kind"].as_str()), (Some(true), Some("file")), "{link}");
    assert!(!brief.to_string().contains(FLOW_TEXT), "{brief}");
    // a parent's prompt names it too, never prints it
    let prompt = p.ok(&["task", "show", "k1a0", "--prompt"]);
    assert!(prompt.contains(&format!("- likes-flow.html: {page}")), "{prompt}");
    assert!(!prompt.contains(FLOW_SCRIPT) && !prompt.contains(FLOW_TEXT), "{prompt}");
    // the 40 lines do not count it: the page is long, and the notes beside it are still in full
    let part = p.ok(&["task", "show", &p.id("k1b0")]);
    assert!(part.contains("Count the pairs instead."), "{part}");
}

#[test]
fn a_page_written_by_an_agent_with_edit_doc_or_by_a_plan_file_is_a_document_of_the_task_and_named_not_printed() {
    let p = project("page-written");
    let given = p.root.join("page.html");
    std::fs::write(&given, "<!doctype html><title>Walk</title><p>PAGEWORDS</p><script>document.title = 'x'</script>\n").unwrap();
    let folder = p.root.join(".git/vnoc/tasks/tasks").join(p.id("k1b3"));
    // an agent's `edit --doc page.html`: written, with no line, named
    let out = as_agent(p.command(&["task", "edit", "k1b3", "--doc", "page.html", "--file", given.to_str().unwrap()])).output().unwrap();
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    assert_eq!(std::fs::read_to_string(folder.join("page.html")).unwrap(), std::fs::read_to_string(&given).unwrap());
    assert!(!std::fs::read_to_string(folder.join("task.toml")).unwrap().contains("page.html"));
    let shown = p.ok(&["task", "show", "k1b3"]);
    let line = shown.lines().find(|l| l.contains("page.html")).unwrap_or_else(|| panic!("{shown}"));
    assert!(line.contains("a page for people: open it on screen") && line.ends_with("← this task"), "{shown}");
    assert!(!shown.contains("PAGEWORDS"), "{shown}");
    assert!(p.ok(&["task", "show", "k1b3", "--log"]).contains("edited page.html"));
    // one that reaches everything under the task: the agent writes it too
    let out = as_agent(p.command(&["task", "edit", "k1b3", "--doc", "page.html", "--always"])).output().unwrap();
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    assert!(std::fs::read_to_string(folder.join("task.toml")).unwrap().contains("file = \"page.html\""));
    // a `[[task.doc]]` page in a plan file is written into the folder of the task it makes
    let body = "[[task]]\nkey = \"flow\"\ntitle = \"Walk the feed\"\ndescription = \"how a post gets to the feed, for a person to read\"\n\n[[task.doc]]\nname = \"feed-flow.html\"\ntext = \"<p>FEEDWORDS</p>\"\n\n[[task]]\nkey = \"leaf\"\nunder = \"flow\"\nchanges = \"blog/feed.py::build_feed\"\ndescription = \"build the feed from the posts, newest first\"\n";
    let out = p.plan_body(body, By::You, &["--json"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let ids = ids_of(&p, &out);
    let flow = ids.iter().find(|(k, _)| k == "flow").unwrap().1.clone();
    let written = p.root.join(".git/vnoc/tasks/tasks").join(&flow).join("feed-flow.html");
    assert_eq!(std::fs::read_to_string(written).unwrap(), "<p>FEEDWORDS</p>");
    let docs = p.ok(&["task", "show", &flow, "--docs"]);
    assert!(docs.contains("feed-flow.html: a page for people: open it on screen; it is never printed") && !docs.contains("FEEDWORDS"), "{docs}");
    // a `path` that ends in .html is a page too: named, with the same words
    let body = "[[task]]\nkey = \"flow2\"\ntitle = \"Walk the store\"\ndescription = \"how a like gets stored, for a person to read\"\n\n[[task.doc]]\npath = \"docs/flow/store.html\"\nname = \"the store flow\"\nwhy = \"the path of a like\"\n\n[[task]]\nkey = \"leaf2\"\nunder = \"flow2\"\nchanges = \"blog/feed.py::build_feed\"\ndescription = \"build the feed from the posts, oldest first\"\n";
    let out = p.plan_body(body, By::You, &["--json"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let flow2 = ids_of(&p, &out).iter().find(|(k, _)| k == "flow2").unwrap().1.clone();
    let docs = p.ok(&["task", "show", &flow2, "--docs"]);
    assert!(docs.contains("docs/flow/store.html: a page for people: open it on screen; it is never printed"), "{docs}");
}

#[test]
fn show_docs_prints_every_document_in_full_with_where_it_is_from_and_names_a_path_and_a_url() {
    let p = project("show-docs");
    // the leaf under likes: the top's rules.md and the likes' own, both always; the path and the page of likes are not told (not always)
    let said = p.ok(&["task", "show", "k1b3", "--docs"]);
    assert!(said.contains("rules.md · always (from Miniblog)") && said.contains("stage files by path"), "{said}");
    assert!(said.contains("never touch tests/snapshots by hand"), "{said}");
    assert!(said.contains("a like is never deleted by a post's author"), "{said}");
    assert!(said.contains("style · always (from 1 Add likes)") && said.contains("docs/style.md: named, and not printed"), "{said}");
    // the part with a spec and notes: both, by name, in full
    let part = p.ok(&["task", "show", &p.id("k1b0"), "--docs"]);
    assert!(part.contains("notes.md (this task)") && part.contains("spec.md (this task)"), "{part}");
    assert!(part.contains("Count the pairs instead."), "{part}");
    let json = p.json(&["task", "show", &p.id("k1b0"), "--docs"]);
    let names: Vec<&str> = json["documents"].as_array().unwrap().iter().map(|d| d["name"].as_str().unwrap()).collect();
    assert_eq!(&names[..3], ["plan.md", "notes.md", "spec.md"], "{json}");
}

// ------------------------------------------------------------------------------------------------------------ the order of a task's documents (DOC1)

#[test]
fn show_docs_numbers_a_tasks_own_documents_in_their_order_and_at_places_one_and_says_which_does_not_fit() {
    let p = project("doc-order");
    let given = p.root.join("given.txt");
    std::fs::write(&given, "the spec of likes\n").unwrap();
    let edit = |args: &[&str]| {
        let mut all = vec!["task", "edit", "k1a0"];
        all.extend_from_slice(args);
        all.extend_from_slice(&["--as", "you"]);
        p.run(&all)
    };
    let docs = |p: &Project| -> Vec<(Option<u64>, String)> {
        p.json(&["task", "show", "k1a0", "--docs"])["documents"].as_array().unwrap().iter().map(|d| (d["n"].as_u64(), d["at"].as_str().unwrap().to_string())).collect()
    };
    // the fixture's own order: its lines (rules.md, the two paths, the url), then the files with no line: the page, then plan.md; the project's rules.md is from above and has no number
    let before = p.ok(&["task", "show", "k1a0", "--docs"]);
    let numbered: Vec<&str> = before.lines().filter(|l| l.chars().next().is_some_and(|c| c.is_ascii_digit())).collect();
    assert_eq!(numbered.len(), 6, "{before}");
    assert!(numbered[0].starts_with("1. rules.md") && numbered[4].starts_with("5. likes-flow.html") && numbered[5].starts_with("6. plan.md"), "{numbered:?}");
    assert_eq!(docs(&p).iter().map(|(n, _)| *n).collect::<Vec<_>>(), [Some(1), Some(2), Some(3), Some(4), Some(5), Some(6), None]);
    // a new file comes after the lines, among the files with no line: by name, after plan.md
    let out = edit(&["--doc", "spec.md", "--file", given.to_str().unwrap()]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    assert_eq!(docs(&p)[6], (Some(7), "spec.md".to_string()), "{:?}", docs(&p));
    // `--at 1` makes it the first and the others move down; it gets a line in the task's file
    let out = edit(&["--doc", "spec.md", "--at", "1"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let after = docs(&p);
    assert_eq!(after[0], (Some(1), "spec.md".to_string()));
    assert_eq!(after[1], (Some(2), "rules.md".to_string()));
    assert_eq!(after.last().unwrap().0, None, "the one from above stays last, with no number");
    let toml = std::fs::read_to_string(p.root.join(".git/vnoc/tasks/tasks").join(p.id("k1a0")).join("task.toml")).unwrap();
    assert!(toml.find("file = \"spec.md\"").unwrap() < toml.find("file = \"rules.md\"").unwrap(), "{toml}");
    assert!(p.ok(&["task", "show", "k1a0", "--log"]).contains("spec.md is document 1"));
    let shown = p.ok(&["task", "show", "k1a0", "--docs"]);
    assert!(shown.contains("1. spec.md (this task)") && shown.contains("2. rules.md · always (this task)"), "{shown}");
    // the brief prints its files in the same order
    let brief = p.ok(&["task", "show", "k1a0"]);
    assert!(brief.find("the spec of likes").unwrap() < brief.find("a like is never deleted by a post's author").unwrap(), "{brief}");
    // the last place: the line it had is no longer needed where the files with no line come in the same order
    assert_eq!(code(&edit(&["--doc", "spec.md", "--at", "7"])), 0);
    assert_eq!(docs(&p)[6], (Some(7), "spec.md".to_string()));
    // a place that does not fit is refused with the numbers that do; so is 0; so is a document that is not there
    let out = edit(&["--doc", "spec.md", "--at", "9"]);
    assert_eq!(code(&out), 2);
    assert!(p.said(&out).contains("the task has 7 documents of its own") && p.said(&out).contains("--at 1` to `--at 7"), "{}", p.said(&out));
    let out = edit(&["--doc", "spec.md", "--at", "0"]);
    assert_eq!(code(&out), 2);
    assert!(p.said(&out).contains("the first document is 1"), "{}", p.said(&out));
    let out = edit(&["--doc", "nothing.md", "--at", "1"]);
    assert_eq!(code(&out), 2);
    assert!(p.said(&out).contains("the task has no document called `nothing.md` to place"), "{}", p.said(&out));
    // an agent places a document too, with no refusal for a line
    let out = as_agent(p.command(&["task", "edit", "k1a0", "--doc", "plan.md", "--at", "1"])).output().unwrap();
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    assert_eq!(docs(&p)[0], (Some(1), "plan.md".to_string()));
}

#[test]
fn a_date_that_is_not_a_day_in_a_task_file_is_a_problem_of_the_file_and_the_rest_is_read() {
    let p = project("due-problem");
    let file = p
        .root
        .join(".git/vnoc/tasks/tasks")
        .join(p.id("k1a0"))
        .join("task.toml");
    let text_before = std::fs::read_to_string(&file).unwrap();
    // at the top: after a `[[table]]` the key would be that table's
    std::fs::write(&file, format!("due = \"2026-13-01\"\n{text_before}")).unwrap();
    let listed = p.ok(&["task", "list"]);
    assert!(listed.contains("is not a day"), "{listed}");
    assert!(
        listed.contains("Add likes"),
        "the rest of the plan is read: {listed}"
    );
    assert!(!p.ok(&["task", "show", "k1b3"]).contains("due"));
}

#[test]
fn show_with_a_date_is_the_golden_file_and_a_later_date_of_a_child_is_a_quiet_mark() {
    let p = project("due-golden");
    for (task, day) in [("k1a0", "2026-12-20"), ("k1b3", "2026-12-28")] {
        let out = p.run(&["task", "edit", task, "--due", day, "--as", "you"]);
        assert_eq!(code(&out), 0, "{}", p.said(&out));
    }
    golden("task-show-due.txt", &p.ok(&["task", "show", "k1b3"]));
    golden_json("task-show-due.json", &p.json(&["task", "show", "k1b3"]));
    let value = p.json(&["task", "show", "k1b3"]);
    assert_eq!(value["due"]["after"]["task"], "Add likes");
    assert_eq!(value["due"]["after"]["day"], "2026-12-20");
}

// ------------------------------------------------------------------------------------------------------------ TK9: ghosts in find and tree

#[test]
fn find_lists_planned_code_after_the_code_marked_with_its_task() {
    let p = shared();
    let said = p.ok(&["find", "count_l"]);
    assert!(
        said.contains("blog/store/likes.py::count_likes   planned · 1.1.3"),
        "{said}"
    );
    golden("find-planned.txt", &said);
    // the code first, then what is not written: `save_` is `save_post`, `save_comment`, `save_user`, then `save_like`
    let order: Vec<String> = p.json(&["find", "save_", "--nodes"])["nodes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| {
            format!(
                "{}{}",
                n["name"].as_str().unwrap(),
                if n["planned"] == true {
                    " (planned)"
                } else {
                    ""
                }
            )
        })
        .collect();
    assert_eq!(
        order.last().map(String::as_str),
        Some("save_like (planned)"),
        "{order:?}"
    );
    assert!(
        order[..order.len() - 1]
            .iter()
            .all(|n| !n.ends_with("(planned)")),
        "{order:?}"
    );
    assert!(order.contains(&"save_post".to_string()), "{order:?}");
}

#[test]
fn find_finds_a_ghost_by_the_why_of_its_leaf() {
    let p = shared();
    let said = p.ok(&["find", "how many likes a post has"]);
    assert!(
        said.contains("planned · 1.1.3  on blog/store/likes.py::count_likes"),
        "{said}"
    );
    assert!(said.contains("zero when it **has** none"), "{said}");
    // a ghost has no file: its doc is the plan's words
    assert!(!said.contains(".git"), "{said}");
}

#[test]
fn find_no_planned_is_the_code_alone_and_find_json_marks_a_ghost_with_its_task() {
    let p = shared();
    assert_eq!(p.ok(&["find", "count_l", "--no-planned"]), "no matches\n");
    let json = p.json(&["find", "count_l"]);
    golden_json("find-planned.json", &json);
    let row = &json["nodes"][0];
    assert_eq!(row["planned"], true, "{row}");
    assert_eq!(row["task"], "k1b3", "the task is the leaf that creates it");
    assert_eq!(row["number"], "1.1.3");
    assert_eq!(row["words"], "planned · 1.1.3");
    assert!(row["lines"].is_null() && row["node_id"].is_null(), "{row}");
    assert_eq!(json["nodes_total"], 1);
    // a row of the code has none of these keys
    let real = p.json(&["find", "get_post"]);
    assert!(real["nodes"][0].get("planned").is_none(), "{real}");
    // ids and paths are for what is written
    assert_eq!(p.ok(&["find", "count_l", "--format", "id"]), "");
}

#[test]
fn tree_planned_draws_a_ghost_file_dashed_with_its_nodes_under_the_real_children() {
    let p = shared();
    let tree = p.ok(&["tree", "blog/store", "--planned"]);
    golden("tree-planned.txt", &tree);
    let lines: Vec<&str> = tree.lines().collect();
    let at = |needle: &str| lines.iter().position(|l| l.contains(needle)).unwrap();
    assert!(
        at("users.py") < at("likes.py"),
        "after the real children: {tree}"
    );
    assert!(
        lines[at("likes.py")].contains("┄")
            && lines[at("likes.py")].contains("created by the first of 1.1.2, 1.1.3"),
        "{tree}"
    );
    // (the fixture's work by hand has claude-A holding `save_like`)
    assert_eq!(
        lines[at("likes.py") + 1],
        "    ┄ save_like  planned · 1.1.2 · claude-A"
    );
    assert_eq!(
        lines[at("likes.py") + 2],
        "    ┄ count_likes  planned · 1.1.3"
    );
    // a ghost is never counted: the folder says what the code has
    assert!(
        lines[0].starts_with("store/  5 files · 2 classes · 17 functions"),
        "{tree}"
    );
    // without the flag, nothing planned
    assert!(!p.ok(&["tree", "blog/store"]).contains("likes.py"));
}

#[test]
fn tree_planned_only_is_what_the_plan_makes_under_the_folders_it_stands_in() {
    let p = shared();
    let tree = p.ok(&["tree", "--planned-only"]);
    let planned: Vec<&str> = tree
        .lines()
        .filter(|l| l.contains('┄'))
        .map(str::trim_start)
        .collect();
    assert_eq!(
        planned,
        [
            "┄ likes.py  created by 1.2.1",
            "┄ like_post  planned · 1.2.1",
            "┄ like.py  created by 1.1.1",
            "┄ class Like  planned · 1.1.1",
            "┄ likes.py  created by the first of 1.1.2, 1.1.3",
            "┄ save_like  planned · 1.1.2 · claude-A",
            "┄ count_likes  planned · 1.1.3",
            "┄ test_feed_follows  planned · 2.3",
        ],
        "{tree}"
    );
    assert!(
        !tree.contains("save_post"),
        "only the code a plan makes: {tree}"
    );
    // a ghost may be a start; a path gives the tree under it
    let under = p.ok(&["tree", "blog/store/likes.py", "--planned-only"]);
    assert!(under.starts_with("┄ likes.py"), "{under}");
    assert!(under.contains("┄ count_likes"), "{under}");
    // the JSON rows say so
    let json = p.json(&["tree", "blog/store", "--planned-only"]);
    let planned: Vec<&Value> = json["rows"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|r| r["planned"] == true)
        .collect();
    assert_eq!(planned.len(), 3, "{json}");
    assert_eq!(planned[1]["task"], "k1b2");
}

#[test]
fn a_dropped_leafs_ghost_is_not_listed_and_the_ghost_is_gone_when_the_code_is_written() {
    let p = project("ghost-gone");
    assert!(p.ok(&["find", "count_l"]).contains("planned"));
    yours_ok(&p, &["task", "drop", "k1b3", "not needed"]);
    // the file's own line still says `count_likes`, and it is a ghost; the dropped leaf's function is no row
    assert!(
        !p.ok(&["find", "count_l"])
            .contains("blog/store/likes.py::count_likes"),
    );
    assert!(
        !p.ok(&["tree", "blog/store", "--planned"])
            .contains("count_likes")
    );
    // the code is written: `save_like` is a real result, listed once, with no mark
    std::fs::write(
        p.root.join("blog/store/likes.py"),
        "def save_like(user_id, post_id):\n    return None\n",
    )
    .unwrap();
    let said = p.ok(&["find", "save_like"]);
    assert_eq!(said.matches("save_like").count(), 1, "{said}");
    assert!(!said.contains("planned"), "{said}");
    let tree = p.ok(&["tree", "blog/store", "--planned"]);
    assert_eq!(tree.matches("save_like").count(), 1, "{tree}");
    assert!(
        !tree.contains("┄ save_like") && !tree.contains("┄ likes.py"),
        "{tree}"
    );
}

#[test]
fn a_project_with_no_store_has_no_ghosts_and_the_flags_change_nothing() {
    let root = scratch("no-store-ghosts");
    tasks::miniblog_copy(&root, &tests_dir().join("fixtures/miniblog"));
    let bare = ok(&root, &["tree", "blog/store"]);
    assert_eq!(ok(&root, &["tree", "blog/store", "--planned"]), bare);
    assert_eq!(ok(&root, &["find", "save_like"]), "no matches\n");
    assert!(!root.join(".git/vnoc").exists(), "a read makes no folder");
}

// ------------------------------------------------------------------------------------------------------------ kinds (FR6)

/// A plan under the project's task: a part of the kind `kind`, a part under it, and a leaf under that (two levels below the part).
fn kinded_plan(kind: &str) -> String {
    format!(
        "[[task]]\nkey = \"fix\"\nunder = \"TOP\"\ntitle = \"Fix likes\"\ndescription = \"likes count each user once\"\nkind = \"{kind}\"\n\n[[task]]\nkey = \"count\"\nunder = \"fix\"\ntitle = \"Count them\"\ndescription = \"the count is kept per user\"\n\n[[task]]\nkey = \"leaf\"\nunder = \"count\"\nchanges = \"blog/store/likes.py::count_likes\"\ndescription = \"count each user once, not once per like\"\n"
    )
}

fn vnoc_toml(p: &Project) -> String {
    std::fs::read_to_string(p.root.join(".vnoc/vnoc.toml")).unwrap()
}

#[test]
fn init_writes_the_six_kinds_into_a_new_project_and_changes_none_in_one_that_has_kinds() {
    let root = scratch("init-kinds");
    tasks::miniblog_copy(&root, &tests_dir().join("fixtures/miniblog"));
    let out = run(&root, &["init"]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let said = text(&out.stdout);
    assert!(
        said.contains("feature · bug · spike · question · research · by-hand (in "),
        "{said}"
    );
    let file = std::fs::read_to_string(root.join(".vnoc/vnoc.toml")).unwrap();
    assert!(file.starts_with("format = 1\n"), "{file}");
    assert!(file.contains("# the kinds this project uses: yours to edit"), "{file}");
    for kind in ["feature", "bug", "spike", "question", "research", "by-hand"] {
        assert!(file.contains(&format!("[tasks.kind.{kind}]")), "{kind}: {file}");
    }
    assert_eq!(file.matches("[tasks.kind.").count(), 6, "{file}");
    // the project edits one and removes one: `init` again changes nothing, byte for byte
    let edited = file
        .replace("icon        = \"bug\"", "icon        = \"flame\"")
        .replace("[tasks.kind.spike]", "[tasks.kind.trial]");
    std::fs::write(root.join(".vnoc/vnoc.toml"), &edited).unwrap();
    let again = run(&root, &["init"]);
    assert_eq!(code(&again), 0, "{}", text(&again.stderr));
    assert!(text(&again.stdout).contains("already set up"), "{}", text(&again.stdout));
    assert_eq!(std::fs::read_to_string(root.join(".vnoc/vnoc.toml")).unwrap(), edited);
    // a project started before kinds: `vnoc.toml` with no `[tasks.kind]` is given the six, and nothing else of it moves
    let old = "format = 1\n\n[ids]\ndefault = \"none\"\n";
    std::fs::write(root.join(".vnoc/vnoc.toml"), old).unwrap();
    let out = run(&root, &["init", "--json"]);
    assert_eq!(code(&out), 0, "{}", text(&out.stderr));
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["kinds"].as_array().unwrap().len(), 6, "{value}");
    let file = std::fs::read_to_string(root.join(".vnoc/vnoc.toml")).unwrap();
    assert!(file.starts_with(old), "{file}");
}

#[test]
fn task_kinds_lists_the_kinds_in_force_with_their_icons_and_lines_and_the_file_and_says_so_when_there_are_none() {
    let p = project("kinds-list");
    let said = p.ok(&["task", "kinds"]);
    assert!(said.contains(".vnoc/vnoc.toml"), "{said}");
    let spike = said.lines().find(|l| l.starts_with("spike")).expect("a row");
    assert!(spike.contains("beaker") && spike.contains("an experiment: find out whether something works"), "{said}");
    assert!(said.contains("lines: experiment = true · reviewer = []"), "{said}");
    let feature = said.lines().find(|l| l.starts_with("feature")).expect("a row");
    assert!(feature.contains("sparkle"), "{said}");
    assert!(said.contains("lines: review = true"), "a feature is reviewed when it closes: {said}");
    assert!(said.contains("instruction: Write the failing test first."), "{said}");
    let json = p.json(&["task", "kinds"]);
    let names: Vec<&str> = json["kinds"].as_array().unwrap().iter().map(|k| k["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["feature", "bug", "spike", "question", "research", "by-hand"]);
    assert_eq!(json["kinds"][1]["icon"], "bug");
    assert_eq!(json["kinds"][1]["file"], ".vnoc/vnoc.toml");
    // with the tables removed there are none, and the command that writes them is named
    std::fs::write(p.root.join(".vnoc/vnoc.toml"), "format = 1\n").unwrap();
    let said = p.ok(&["task", "kinds"]);
    assert!(said.starts_with("no kinds:") && said.contains("vnoc task kinds --defaults"), "{said}");
}

#[test]
fn kinds_defaults_writes_the_ones_the_file_does_not_have_for_you_and_is_refused_for_an_agent() {
    let p = project("kinds-defaults");
    let original = vnoc_toml(&p);
    // `spike` is removed and `bug` is edited
    let edited = original
        .replace("icon        = \"bug\"", "icon        = \"flame\"")
        .replace(
            "[tasks.kind.spike]\nicon        = \"beaker\"\ndescription = \"an experiment: find out whether something works\"\ninstruction = \"Answer the question in your finish note. The code may be thrown away.\"\nexperiment  = true\nreviewer    = []\n\n",
            "",
        );
    assert_ne!(edited, original);
    assert!(!edited.contains("[tasks.kind.spike]"));
    std::fs::write(p.root.join(".vnoc/vnoc.toml"), &edited).unwrap();
    // an agent is refused, with the reason, and nothing is written
    let agent = p
        .command(&["task", "kinds", "--defaults", "--as", "claude-D"])
        .output()
        .unwrap();
    assert_eq!(code(&agent), 2, "{}", p.said(&agent));
    assert!(p.said(&agent).contains("`kinds --defaults` is the user's"), "{}", p.said(&agent));
    assert_eq!(vnoc_toml(&p), edited);
    // you: the one it does not have is written at the end, and the edited one is as it was
    let said = p.ok(&["task", "kinds", "--defaults", "--as", "you"]);
    assert!(said.starts_with("wrote spike to .vnoc/vnoc.toml"), "{said}");
    let now = vnoc_toml(&p);
    assert!(now.starts_with(&edited), "what was there is as it was");
    assert!(now.contains("icon        = \"flame\""), "the file's own bug is kept");
    assert!(now.contains("[tasks.kind.spike]") && now.contains("experiment  = true"));
    // again: nothing to write
    let said = p.ok(&["task", "kinds", "--defaults", "--as", "you"]);
    assert!(said.starts_with("nothing to write"), "{said}");
    assert_eq!(vnoc_toml(&p), now);
    // a file that has none is given the six, after what is there
    std::fs::write(p.root.join(".vnoc/vnoc.toml"), "format = 1\n").unwrap();
    let said = p.ok(&["task", "kinds", "--defaults", "--as", "you"]);
    assert!(said.starts_with("wrote feature · bug · spike · question · research · by-hand to .vnoc/vnoc.toml"), "{said}");
    let now = vnoc_toml(&p);
    assert!(now.starts_with("format = 1\n\n# the kinds this project uses"), "{now}");
    assert_eq!(now.matches("[tasks.kind.").count(), 6, "{now}");
}

#[test]
fn a_list_kind_a_project_wrote_itself_is_kept_like_any_kind_of_its_own() {
    let p = project("kinds-own-list");
    let own = "\n[tasks.kind.list]\nicon        = \"checklist\"\ndescription = \"our own list\"\nchildren    = \"any\"\n";
    let file = format!("{}{own}", vnoc_toml(&p));
    std::fs::write(p.root.join(".vnoc/vnoc.toml"), &file).unwrap();
    // neither `init` nor `--defaults` touches it
    let again = run(&p.root, &["init"]);
    assert_eq!(code(&again), 0, "{}", text(&again.stderr));
    let said = p.ok(&["task", "kinds", "--defaults", "--as", "you"]);
    assert!(said.starts_with("nothing to write"), "{said}");
    assert_eq!(vnoc_toml(&p), file);
    let said = p.ok(&["task", "kinds"]);
    let row = said.lines().find(|l| l.starts_with("list ")).expect("a row");
    assert!(row.contains("checklist") && row.contains("our own list"), "{said}");
    // and its lines hold: six under it are not `wide`, and the word has a table
    let out = p.plan_body(&limit_part("users", "Update every user", 6, "kind = \"list\"\n"), By::You, &["--dry-run"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let said = text(&out.stdout);
    assert!(limit_lines(&said).is_empty() && !said.contains("a kind with no table"), "{said}");
}

#[test]
fn a_leaf_two_levels_under_a_bug_is_told_the_instruction_of_the_kind_with_its_source() {
    let p = project("kind-bug");
    let out = p.plan_body(&kinded_plan("bug"), By::You, &["--json"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let ids = ids_of(&p, &out);
    let id = |key: &str| ids.iter().find(|(k, _)| k == key).unwrap().1.clone();
    let said = p.ok(&["task", "show", &id("leaf")]);
    assert!(
        said.contains("INSTRUCTIONS")
            && said.contains("Write the failing test first. Say in your finish note what caused it. (kind bug of 4 Fix likes)"),
        "{said}"
    );
    // its own kind says it with no source of a task above
    let said = p.ok(&["task", "show", &id("fix")]);
    assert!(said.contains("Write the failing test first. Say in your finish note what caused it. (kind bug)"), "{said}");
    // and review: the kind's table says `review = true`, and the brief says where it is from
    assert!(said.contains(" review (kind bug)\n"), "{said}");
    let leaf_said = p.ok(&["task", "show", &id("leaf")]);
    assert!(leaf_said.contains(" review (kind bug of 4 Fix likes)\n"), "{leaf_said}");
    let json = p.json(&["task", "show", &id("leaf")]);
    assert_eq!(json["review"]["value"], true);
    assert_eq!(json["review"]["kind"], "bug");
    assert_eq!(json["instructions"][0]["kind"], "bug");
    assert_eq!(json["instructions"][0]["from"]["title"], "Fix likes");
    // a part with no kind has none
    let plain = p.ok(&["task", "show", &id("count")]);
    assert!(plain.contains("(kind bug of 4 Fix likes)"), "the part between is under the bug, and told too: {plain}");
    let top = p.ok(&["task", "show", "m0a1"]);
    assert!(!top.contains("INSTRUCTIONS"), "{top}");
}

#[test]
fn a_spike_is_an_experiment_with_no_reviewers_and_stops_being_one_when_experiment_leaves_its_table() {
    let p = project("kind-spike");
    let out = p.plan_body(&kinded_plan("spike"), By::You, &["--json"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let leaf = ids_of(&p, &out).into_iter().find(|(k, _)| k == "leaf").unwrap().1;
    let said = p.ok(&["task", "show", &leaf]);
    assert!(said.contains("experiment (kind spike of 4 Fix likes)"), "{said}");
    assert!(said.contains("reviewers none (kind spike of 4 Fix likes)"), "{said}");
    // the line leaves the table: the task is no experiment, and still has no reviewers
    let file = vnoc_toml(&p).replace("experiment  = true\n", "");
    std::fs::write(p.root.join(".vnoc/vnoc.toml"), file).unwrap();
    let said = p.ok(&["task", "show", &leaf]);
    assert!(!said.contains("experiment"), "{said}");
    assert!(said.contains("reviewers none (kind spike of 4 Fix likes)"), "{said}");
    // the task's own line wins over its kind's
    let by_hand = p.json(&["task", "show", &leaf]);
    assert!(by_hand.get("experiment").is_none(), "{by_hand}");
}

#[test]
fn a_research_task_is_no_code_with_no_line_typed_and_a_kind_of_the_projects_own_shows_its_icon_and_instruction() {
    let p = project("kind-own");
    let out = p.plan_body(&kinded_plan("research"), By::You, &["--dry-run"]);
    // a write under research (`no-code`) is refused: the kind brought the line
    assert_eq!(code(&out), 2, "{}", p.said(&out));
    assert!(p.said(&out).contains("`no-code`"), "{}", p.said(&out));
    // a kind of the project's own
    let mut file = vnoc_toml(&p);
    file.push_str("\n[tasks.kind.spec]\nicon = \"book\"\ndescription = \"a written spec\"\ninstruction = \"Write it before the code.\"\n");
    std::fs::write(p.root.join(".vnoc/vnoc.toml"), file).unwrap();
    let out = p.plan_body(&kinded_plan("spec"), By::You, &["--json"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let ids = ids_of(&p, &out);
    let fix = ids.iter().find(|(k, _)| k == "fix").unwrap().1.clone();
    let said = p.ok(&["task", "show", &fix]);
    assert!(said.contains("Write it before the code. (kind spec)"), "{said}");
    let panel = p.json(&["task", "kinds"]);
    assert!(panel["kinds"].as_array().unwrap().iter().any(|k| k["name"] == "spec" && k["icon"] == "book"));
}

#[test]
fn plan_names_a_word_with_no_table_once_and_says_once_that_the_project_has_no_kinds_with_the_command() {
    let p = project("kind-notices");
    // a plan with `kind = "refactor"`: no table. Said once in the answer
    let out = p.plan_body(&kinded_plan("refactor"), By::Agent("session-n"), &["--dry-run"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let said = text(&out.stdout);
    let line = "`refactor` is a kind with no table in .vnoc/vnoc.toml: it has a plain icon and brings nothing";
    assert_eq!(said.matches(line).count(), 1, "{said}");
    assert!(!said.contains("the project has no kinds"), "{said}");
    // a plan with only words that have a table says nothing of kinds
    let out = p.plan_body(&kinded_plan("feature"), By::You, &["--dry-run"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    assert!(!text(&out.stdout).contains("a kind with no table") && !text(&out.stdout).contains("no kinds"), "{}", text(&out.stdout));
    // with the tables gone: said once, with the command, and `feature` is named once
    std::fs::write(p.root.join(".vnoc/vnoc.toml"), "format = 1\n").unwrap();
    let out = p.plan_body(&kinded_plan("feature"), By::You, &["--dry-run"]);
    let said = text(&out.stdout);
    assert_eq!(said.matches("the project has no kinds: `vnoc task kinds --defaults`").count(), 1, "{said}");
    assert_eq!(said.matches("`feature` is a kind with no table").count(), 1, "{said}");
    // and it says nothing about removal: a removal is a write like any other
    assert!(!said.to_lowercase().contains("still"), "{said}");
}

/// A part under the top with `n` leaves that each create a function of their own, and `rest` on the part.
fn limit_part(key: &str, title: &str, n: usize, rest: &str) -> String {
    let mut text = format!(
        "[[task]]\nkey = \"{key}\"\nunder = \"TOP\"\ntitle = \"{title}\"\ndescription = \"{title}, one small thing after the other\"\n{rest}\n"
    );
    for i in 0..n {
        text += &format!(
            "[[task]]\nunder = \"{key}\"\ncreates = \"blog/lim/{key}.py::{key}_step_{i}\"\nnode-kind = \"function\"\ndescription = \"make the step number {i} of {title}\"\n\n"
        );
    }
    text
}

fn limit_lines(said: &str) -> Vec<&str> {
    said.lines()
        .filter(|l| l.starts_with("WIDE:") || l.starts_with("SINGLE:"))
        .collect()
}

#[test]
fn plan_names_a_wide_parent_and_a_single_one_and_not_a_list_and_never_refuses_and_ok_answers_it() {
    let p = project("children-limit");
    let file = format!("{}\n[tasks.kind.backlog]\nchildren = \"any\"\n", vnoc_toml(&p));
    std::fs::write(p.root.join(".vnoc/vnoc.toml"), file).unwrap();
    // seven under a limit of five, one under one of two, a list of six, and a wide parent that answers in advance
    let wide = limit_part("wide", "Fix the feed", 7, "");
    let single = limit_part("one", "Tidy the store", 1, "");
    let list = limit_part("users", "Update every user", 6, "kind = \"backlog\"\n");
    let answered = limit_part("ans", "Move the likes", 7, "ok = { wide = \"each one is a place a like is stored\" }\n");
    for (plan, want) in [
        (&wide, vec!["WIDE: 7 children under Fix the feed: group them (the limit is 2–5, built in)"]),
        (&single, vec!["SINGLE: 1 child under Tidy the store: is it a split? (the limit is 2–5, built in)"]),
        (&list, vec![]),
        (
            &answered,
            vec!["WIDE: 7 children under Move the likes: group them (the limit is 2–5, built in); answered: each one is a place a like is stored"],
        ),
    ] {
        let out = p.plan_body(plan, By::You, &["--dry-run"]);
        assert_eq!(code(&out), 0, "never a refusal: {}", p.said(&out));
        let said = text(&out.stdout);
        // the top (Miniblog) has the three plans under it and this one: four, inside the limit
        let lines = limit_lines(&said);
        assert_eq!(lines, want, "{said}");
    }
    // sent for real, it is written: said, and never refused
    let out = p.plan_body(&wide, By::You, &[]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    assert!(text(&out.stdout).contains("WIDE: 7 children under Fix the feed"), "{}", text(&out.stdout));
    // `--json` has it as data
    let out = p.plan_body(&single, By::You, &["--dry-run", "--json"]);
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    let first = &json["answer"]["outside"][0];
    assert_eq!((first["situation"].as_str(), first["count"].as_u64(), first["limit"].as_str()), (Some("single"), Some(1), Some("2–5")), "{json}");
}

#[test]
fn twelve_leaves_under_a_parent_with_no_kind_are_said_wide_and_written() {
    let p = project("children-twelve");
    let out = p.plan_body(&limit_part("twelve", "Pass the order", 12, ""), By::You, &["--json"]);
    assert_eq!(code(&out), 0, "never a refusal: {}", p.said(&out));
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    let wide = &json["answer"]["outside"][0];
    assert_eq!((wide["situation"].as_str(), wide["count"].as_u64()), (Some("wide"), Some(12)), "{json}");
    let ids = ids_of(&p, &out);
    let part = ids.iter().find(|(k, _)| k == "twelve").unwrap().1.clone();
    let said = p.ok(&["task", "show", &part]);
    assert!(said.contains(" children 12 children · the limit is 2–5 (built in)\n"), "{said}");
}

#[test]
fn children_on_a_task_wins_over_the_settings_and_show_says_where_it_is_from_and_a_file_of_settings_is_read() {
    let p = project("children-lines");
    // `{ max = 9 }` on the part: nine are inside it, and `show` says whose line it is
    let nine = limit_part("nine", "Fix the feed", 7, "children = { max = 9 }\n");
    let out = p.plan_body(&nine, By::You, &["--json"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let json: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["answer"]["outside"], serde_json::json!([]), "nine is inside `{{ max = 9 }}`: {json}");
    let ids = ids_of(&p, &out);
    let part = ids.iter().find(|(k, _)| k == "nine").unwrap().1.clone();
    let said = p.ok(&["task", "show", &part]);
    assert!(
        said.contains(" children 7 children · the limit is 2–9 (at most: this task · at least: built in)\n"),
        "the most is its own line's, the least is what is built in: {said}"
    );
    let leaf = ids.last().map(|(_, id)| id.clone()).unwrap();
    let under = p.ok(&["task", "show", &leaf]);
    assert!(!under.contains(" children "), "a leaf has nothing under it to say: {under}");
    // the project's settings: `[tasks] children` of `.vnoc/vnoc.toml`
    let vnoc_toml = p.root.join(".vnoc/vnoc.toml");
    let mut file = std::fs::read_to_string(&vnoc_toml).unwrap();
    file.push_str("\n[tasks]\nchildren = { min = 2, max = 8 }\n");
    std::fs::write(&vnoc_toml, file).unwrap();
    let wide = limit_part("wide", "Sort the feed", 7, "");
    let out = p.plan_body(&wide, By::You, &["--dry-run"]);
    assert!(limit_lines(&text(&out.stdout)).is_empty(), "seven is inside two to eight: {}", text(&out.stdout));
    let nine = limit_part("big", "Rank the feed", 9, "");
    let out = p.plan_body(&nine, By::You, &["--dry-run"]);
    assert_eq!(limit_lines(&text(&out.stdout)), ["WIDE: 9 children under Rank the feed: group them (the limit is 2–8, .vnoc/vnoc.toml)"], "{}", text(&out.stdout));
    // a project line that says only a most has the least that is built in
    let mut file = std::fs::read_to_string(&vnoc_toml).unwrap();
    file = file.replace("children = { min = 2, max = 8 }", "children = { max = 8 }");
    std::fs::write(&vnoc_toml, &file).unwrap();
    let one = limit_part("one", "Tidy the store", 1, "");
    let out = p.plan_body(&one, By::You, &["--dry-run"]);
    assert_eq!(
        limit_lines(&text(&out.stdout)),
        ["SINGLE: 1 child under Tidy the store: is it a split? (the limit is 2–8, at most: .vnoc/vnoc.toml · at least: built in)"],
        "the least is built in: {}",
        text(&out.stdout)
    );
    // two under a least of three: under the minimum, with the count and the limit
    let two = limit_part("two", "Group the likes", 2, "children = { min = 3 }\n");
    let out = p.plan_body(&two, By::You, &["--dry-run"]);
    assert_eq!(
        limit_lines(&text(&out.stdout)),
        ["SINGLE: 2 children under Group the likes: the limit is 3–8 (at least: this task · at most: .vnoc/vnoc.toml)"],
        "{}",
        text(&out.stdout)
    );
    file = file.replace("children = { max = 8 }", "children = { min = 2, max = 8 }");
    std::fs::write(&vnoc_toml, &file).unwrap();
    // this clone's settings are nearer than the project's
    std::fs::write(p.root.join(".git/vnoc/tasks/settings.toml"), "children = \"any\"\n").unwrap();
    let out = p.plan_body(&nine, By::You, &["--dry-run"]);
    assert!(limit_lines(&text(&out.stdout)).is_empty(), "{}", text(&out.stdout));
    // a line that does not fit is a problem of the store, and its layer says nothing
    std::fs::write(p.root.join(".git/vnoc/tasks/settings.toml"), "children = \"many\"\n").unwrap();
    let list = p.ok(&["task", "list"]);
    assert!(list.contains("settings.toml: `children`") && list.contains("not a limit"), "{list}");
    let out = p.plan_body(&nine, By::You, &["--dry-run"]);
    assert_eq!(limit_lines(&text(&out.stdout)).len(), 1, "the project's limit holds: {}", text(&out.stdout));
}

#[test]
fn an_idea_counts_as_a_child_a_dropped_task_does_not_and_edit_and_add_print_no_word_of_the_limit() {
    let p = project("children-count");
    // five tasks and one idea (a title and no write): six
    let mut plan = limit_part("five", "Fix the feed", 5, "");
    plan.push_str("[[task]]\nunder = \"five\"\ntitle = \"An idea about ranking\"\n");
    let out = p.plan_body(&plan, By::You, &["--dry-run"]);
    assert_eq!(
        limit_lines(&text(&out.stdout)),
        ["WIDE: 6 children under Fix the feed: group them (the limit is 2–5, built in)"],
        "the idea counts: {}",
        text(&out.stdout)
    );
    let out = p.plan_body(&plan, By::You, &["--json"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let ids = ids_of(&p, &out);
    let part = ids.iter().find(|(k, _)| k == "five").unwrap().1.clone();
    let idea = ids.last().unwrap().1.clone();
    let before = p.ok(&["task", "show", &part]);
    assert!(before.contains(" children 6 children · the limit is 2–5 (built in)\n"), "{before}");
    // the idea dropped: five are left, and nothing is outside the limit
    p.ok(&["task", "drop", &idea, "not wanted any more", "--as", "you"]);
    let after = p.ok(&["task", "show", &part]);
    assert!(!after.contains(" children "), "a dropped task is not counted: {after}");
    // `edit` and `add` on the same part say nothing of the limit, nor of the once-only notices
    let out = p
        .command(&[
            "task",
            "edit",
            &part,
            "--description",
            "fix the feed, one small thing after the other",
            "--as",
            "you",
        ])
        .output()
        .unwrap();
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    for word in ["WIDE", "SINGLE", "nothing here commits", "nothing in this plan is reviewed"] {
        assert!(!p.said(&out).contains(word), "edit says {word}: {}", p.said(&out));
    }
    let out = p.command(&["task", "add", "--under", &part, "One more", "--description", "one more thing the feed needs"]).output().unwrap();
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    for word in ["WIDE", "SINGLE", "nothing here commits", "nothing in this plan is reviewed"] {
        assert!(!p.said(&out).contains(word), "add says {word}: {}", p.said(&out));
    }
    // and the part is now six again: `add` said nothing, and `show` says it
    assert!(p.ok(&["task", "show", &part]).contains(" children 6 children"), "six again");
}

#[test]
fn branch_and_review_are_lines_of_any_task_by_the_walk_and_the_answer_says_once_when_nothing_is_reviewed() {
    let p = project("review-branch");
    // a plan with a branch on the part and `review = true` on a leaf: the leaf under it has the part's branch, and its own review
    let plan = "[[task]]\nkey = \"fix\"\nunder = \"TOP\"\ntitle = \"Fix likes\"\ndescription = \"likes count each user once\"\nbranch = \"fix-likes\"\n\n[[task]]\nkey = \"leaf\"\nunder = \"fix\"\nchanges = \"blog/store/likes.py::count_likes\"\ndescription = \"count each user once, not once per like\"\nreview = true\n\n[[task]]\nkey = \"other\"\nunder = \"fix\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank the posts that have the most likes first\"\n";
    let out = p.plan_body(plan, By::You, &["--json"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let ids = ids_of(&p, &out);
    let id = |key: &str| ids.iter().find(|(k, _)| k == key).unwrap().1.clone();
    let said = p.ok(&["task", "show", &id("leaf")]);
    assert!(said.contains(" branch fix-likes (from 4 Fix likes)"), "{said}");
    assert!(said.contains(" review\n"), "its own: from no one: {said}");
    let other = p.ok(&["task", "show", &id("other")]);
    assert!(other.contains(" branch fix-likes (from 4 Fix likes)") && !other.contains(" review"), "{other}");
    // the part says its branch, and the panel's lines have both with where each is from
    let json = p.json(&["task", "show", &id("fix")]);
    assert_eq!(json["branch"]["value"], "fix-likes");
    // the answer: a plan with a task that is reviewed says nothing; one with none says it once
    let out = p.plan_body(plan, By::You, &["--dry-run"]);
    assert!(!text(&out.stdout).contains("nothing in this plan is reviewed"), "{}", text(&out.stdout));
    let none = plan.replace("review = true\n", "");
    let out = p.plan_body(&none, By::You, &["--dry-run"]);
    assert_eq!(text(&out.stdout).matches("nothing in this plan is reviewed").count(), 1, "{}", text(&out.stdout));
    // the notices are `plan`'s: a task of it changed by `edit`, or one made by `add`, says none of them
    let out = p
        .command(&[
            "task",
            "edit",
            &id("other"),
            "--description",
            "rank the posts with the most likes first",
            "--as",
            "you",
        ])
        .output()
        .unwrap();
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let edited = p.said(&out);
    assert!(!edited.contains("nothing here commits") && !edited.contains("nothing in this plan is reviewed"), "{edited}");
    let out = p.command(&["task", "add", "--under", &id("fix"), "Another", "--description", "another thing the likes need"]).output().unwrap();
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let added = p.said(&out);
    assert!(!added.contains("nothing here commits") && !added.contains("nothing in this plan is reviewed"), "{added}");
    // `review` is a flag and `branch` has a name: the plan file refuses what is neither
    let bad = plan.replace("review = true", "review = \"yes\"");
    let out = p.plan_body(&bad, By::You, &["--dry-run"]);
    assert_eq!(code(&out), 2, "{}", p.said(&out));
}

// ------------------------------------------------------------------------------------------------------------ next and take (L1, commit 4)

/// What a claim is on, and what each task's state is, read from the store's own files.
fn state_and_claim(p: &Project, stable: &str) -> (Option<String>, Option<String>) {
    let text = std::fs::read_to_string(tasks::task_dir(&p.root, &p.id(stable)).join("task.toml"))
        .unwrap();
    let doc: toml_edit::DocumentMut = text.parse().unwrap();
    (
        doc.get("state")
            .and_then(|v| v.as_str())
            .map(str::to_string),
        doc.get("claim")
            .and_then(|c| c.get("who"))
            .and_then(|v| v.as_str())
            .map(str::to_string),
    )
}

fn state_of(p: &Project, stable: &str) -> String {
    state_and_claim(p, stable).0.unwrap_or_default()
}

fn claim_of(p: &Project, stable: &str) -> Option<String> {
    state_and_claim(p, stable).1
}

/// The `task.toml` of a task, byte for byte.
fn file_of(p: &Project, stable: &str) -> String {
    std::fs::read_to_string(tasks::task_dir(&p.root, &p.id(stable)).join("task.toml")).unwrap()
}

fn log_of(p: &Project, stable: &str) -> String {
    std::fs::read_to_string(tasks::task_dir(&p.root, &p.id(stable)).join("log.jsonl"))
        .unwrap_or_default()
}

/// The two rules of a claim (`model/00` §8), over the store as it is: **S5**, one claim or none on any path from the top to a leaf; **S13**, a leaf is `doing`
/// only under a claim on it or above it.
fn rules_hold(p: &Project) {
    use std::collections::HashMap;
    let dir = tasks::store_dir(&p.root).join("tasks");
    let mut all: HashMap<String, (Option<String>, String, bool)> = HashMap::new();
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let Ok(text) = std::fs::read_to_string(entry.path().join("task.toml")) else {
            continue;
        };
        let doc: toml_edit::DocumentMut = text.parse().unwrap();
        let word = |key: &str| doc.get(key).and_then(|v| v.as_str()).map(str::to_string);
        all.insert(
            entry.file_name().to_string_lossy().into_owned(),
            (
                word("parent"),
                word("state").unwrap_or_default(),
                doc.get("claim").is_some(),
            ),
        );
    }
    let parents: Vec<String> = all.values().filter_map(|t| t.0.clone()).collect();
    for id in all.keys() {
        let mut claims = 0;
        let mut at = Some(id.clone());
        while let Some(t) = at {
            let Some((parent, _, claim)) = all.get(&t) else {
                break;
            };
            claims += usize::from(*claim);
            at = parent.clone();
        }
        assert!(claims <= 1, "S5: {} claims above {}", claims, p.stable(id));
        if all[id].1 == "doing" && !parents.contains(id) {
            assert_eq!(claims, 1, "S13: {} is doing and nobody holds it", p.stable(id));
        }
    }
}

/// A refusal is `<task>: <why>`: the why does not say the task again.
fn named_once(refusal: &str) {
    for line in refusal.lines() {
        let Some((n, rest)) = line.trim_start().split_once(". ") else {
            continue;
        };
        if let Some((task, why)) = rest.split_once(": ")
            && n.parse::<u32>().is_ok()
            && task.len() >= 4
        {
            assert!(!why.contains(task), "`{task}` is named twice: {line}");
        }
    }
}

/// The lines a text offers between backticks, as the arguments that run them, each `…` filled in.
fn offered(text: &str) -> Vec<Vec<String>> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .filter_map(|line| line.strip_prefix("vnoc "))
        .map(|line| {
            line.replace('…', "done")
                .split_whitespace()
                .map(|word| word.trim_matches('"').to_string())
                .collect()
        })
        .collect()
}

impl Project {
    /// A command of an agent's session.
    fn agent(&self, session: &str, args: &[&str]) -> Output {
        let mut command = self.command(args);
        command
            .env("CLAUDECODE", "1")
            .env("CLAUDE_CODE_SESSION_ID", session);
        command.output().unwrap()
    }

    /// What an agent's command printed, which must end with this exit code; the rules hold after it.
    fn says(&self, session: &str, args: &[&str], exit: i32) -> String {
        let out = self.agent(session, args);
        let err = self.stable(&text(&out.stderr));
        assert_eq!(code(&out), exit, "{args:?}: {err}{}", text(&out.stdout));
        assert!(out.stderr.is_empty(), "{args:?}: {err}");
        rules_hold(self);
        self.stable(&text(&out.stdout))
    }

    /// An agent's command that is refused: the reasons, with nothing written.
    fn refuses(&self, session: &str, args: &[&str]) -> String {
        let before = tasks::snapshot(&self.root);
        let out = self.agent(session, args);
        assert_eq!(code(&out), 2, "{args:?}: {}", text(&out.stdout));
        assert_eq!(before, tasks::snapshot(&self.root), "{args:?} wrote");
        let said = self.said(&out);
        named_once(&said);
        said
    }

    /// An agent's command that is refused after its check ran: the check may have written, the command did not.
    fn refuses_after_its_check(&self, session: &str, args: &[&str]) -> String {
        let out = self.agent(session, args);
        assert_eq!(code(&out), 2, "{args:?}: {}", text(&out.stdout));
        rules_hold(self);
        self.said(&out)
    }

    /// Yours, at the command line.
    fn yours_says(&self, args: &[&str]) -> String {
        let mut all = args.to_vec();
        all.extend(["--as", "you"]);
        let said = self.ok(&all);
        rules_hold(self);
        said
    }

    /// `finish`, by an agent's session, with a line of what changed.
    fn finishes(&self, session: &str, id: &[&str]) -> String {
        let mut args = vec!["task", "finish"];
        args.extend(id);
        args.extend(["--changed", "built as planned"]);
        self.says(session, &args, 0)
    }

    /// The task's own `check` line, by hand: the fixture's run `pytest`, and a test says what its check does.
    fn set_check(&self, stable: &str, command: &str) {
        tasks::patch_task(&self.root, &self.id(stable), |text| {
            let mut doc: toml_edit::DocumentMut = text.parse().unwrap();
            doc["check"] = toml_edit::value(command);
            doc.to_string()
        });
    }

    /// What `finish` does, by hand, for a leaf a test only needs finished and nobody holds.
    fn finish_by_hand(&self, stable: &str) {
        tasks::set_state(&self.root, &self.id(stable), "done");
        tasks::patch_task(&self.root, &self.id(stable), |t| {
            t.split("\n[claim]").next().unwrap().trim_end().to_string() + "\n"
        });
    }

    /// The new id of a task added under another, by `add`.
    fn added(&self, under: &str, title: &str, extra: &[&str]) -> String {
        let mut args = vec!["task", "add", title, "--under", under, "--json"];
        args.extend(extra);
        args.extend(["--as", "you"]);
        let value: Value = serde_json::from_str(&self.ok(&args)).unwrap();
        value["answer"]["tasks"][0]["id"]
            .as_str()
            .unwrap_or_else(|| panic!("{value}"))
            .to_string()
    }
}

#[test]
fn next_gives_a_ready_leaf_claims_it_and_starts_it_and_asks_about_it_after() {
    let p = planned(scratch("next-first"));
    let first = p.says("one", &["task", "next"], 0);
    golden("task-next.txt", &first);
    assert_eq!(
        (state_of(&p, "k1b1"), claim_of(&p, "k1b1")),
        ("doing".to_string(), Some("claude-B".to_string())),
        "the leaf most others wait for; `claude-A` is the planner's session"
    );
    assert!(log_of(&p, "k1b1").contains(r#""type":"claim""#));
    assert!(log_of(&p, "k1b1").contains(r#""from":"todo","to":"doing""#));

    // with a started leaf it asks, and writes nothing
    let before = tasks::snapshot(&p.root);
    let again = p.says("one", &["task", "next"], 1);
    golden("task-next-started.txt", &again);
    assert_eq!(before, tasks::snapshot(&p.root));
    let again = p.says("one", &["task", "next", "k1c0"], 1);
    assert!(again.contains("is started. Is it done?"), "{again}");
    assert_eq!(before, tasks::snapshot(&p.root));

    // a second session passes it by, and a third finds nothing
    let second = p.says("two", &["task", "next", "--json"], 0);
    golden_json("task-next.json", &without_times(&second));
    assert_eq!(state_of(&p, "k1c3"), "doing", "the other ready leaf");
    let third = p.says("three", &["task", "next"], 1);
    golden("task-next-nothing.txt", &third);
    assert_eq!(state_of(&p, "k1b2"), "todo");

    // as the needs allow: with `like` finished, `save` and `count` are ready, the first in the plan first
    p.finishes("one", &["k1b1"]);
    let next = p.says("one", &["task", "next"], 0);
    assert!(next.contains("k1b2"), "{next}");
    assert_eq!(state_of(&p, "k1b2"), "doing");
    let next = p.says("three", &["task", "next"], 0);
    assert!(next.contains("k1b3"), "{next}");
}

/// The JSON of an answer with every time the same: the brief in it says when.
fn without_times(json: &str) -> Value {
    let mut out = String::new();
    let bytes = json.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if i + 20 <= bytes.len()
            && bytes[i..i + 4].iter().all(u8::is_ascii_digit)
            && bytes[i + 4] == b'-'
            && bytes[i + 10] == b'T'
            && bytes[i + 19] == b'Z'
        {
            out.push_str("2026-12-01T09:30:00Z");
            i += 20;
        } else {
            let ch = json[i..].chars().next().unwrap();
            out.push(ch);
            i += ch.len_utf8();
        }
    }
    serde_json::from_str(&out).unwrap()
}

#[test]
fn taking_a_parent_claims_it_and_starts_one_leaf_and_the_rest_is_reserved() {
    let p = planned(scratch("take-parent"));
    let (save, count) = (file_of(&p, "k1b2"), file_of(&p, "k1b3"));
    let said = p.says("one", &["task", "take", "k1b0"], 0);
    golden("task-take-parent.txt", &said);
    assert_eq!(claim_of(&p, "k1b0"), Some("claude-B".to_string()));
    assert_eq!(state_of(&p, "k1b0"), "todo", "a claim changes no state");
    assert_eq!(state_of(&p, "k1b1"), "doing");
    assert_eq!(claim_of(&p, "k1b1"), None, "one claim, on the parent");
    assert_eq!(file_of(&p, "k1b2"), save, "still todo, byte for byte");
    assert_eq!(file_of(&p, "k1b3"), count);
    assert_eq!(log_of(&p, "k1b0").matches(r#""type":"claim""#).count(), 1);

    // reserved: not ready, not in Next up, and each row says who has it
    p.finishes("one", &[]);
    let listed = p.ok(&["task", "list", "k1b0"]);
    assert_eq!(listed.matches("reserved").count(), 2, "{listed}");
    assert_eq!(listed.matches("claude-B").count(), 2, "{listed}");
    let ready = p.ok(&["task", "list", "--all", "--state", "ready"]);
    assert!(!ready.contains("k1b2") && !ready.contains("k1b3"), "{ready}");

    // another name passes them by, and takes neither one of them nor the task above
    let other = p.says("two", &["task", "next"], 0);
    assert!(other.contains("k1c3") && !other.contains("k1b2 "), "{other}");
    let refused = p.refuses("three", &["task", "take", "k1b2"]);
    assert!(refused.contains("1.1.2 (k1b2): claude-B holds 1.1 (k1b0), and it is part of that claim"), "{refused}");
    assert!(refused.contains("`vnoc task take k1b0 --over`"), "{refused}");
    let refused = p.refuses("three", &["task", "take", "k1b2", "--over"]);
    assert!(refused.contains("`vnoc task take k1b0 --over`"), "{refused}");
    let refused = p.refuses("three", &["task", "take", "k1a0"]);
    assert!(refused.contains("1 (k1a0): claude-B holds 1.1 (k1b0), which is part of it"), "{refused}");
    assert!(refused.contains("`vnoc task take k1b0 --over`"), "{refused}");
    let refused = p.refuses("three", &["task", "take", "k1b0"]);
    assert!(refused.contains("1.1 (k1b0): claude-B holds it, last moved just now"), "{refused}");

    // its own: `--mine` is the task held and the leaf started; after it is finished, `next` starts one more, and only one
    let next = p.says("one", &["task", "next"], 0);
    assert!(next.contains("you hold 1.1 Store likes · 3 leaves, 1 done"), "{next}");
    assert_eq!(
        (state_of(&p, "k1b2"), state_of(&p, "k1b3")),
        ("doing".to_string(), "todo".to_string())
    );
    let mine = p.says("one", &["task", "list", "--mine"], 0);
    assert!(mine.contains("k1b0") && mine.contains("k1b2"), "{mine}");
    assert!(!mine.contains("k1b3"), "{mine}");

    // the task held, taken again: what `next` would say, and nothing written
    let before = tasks::snapshot(&p.root);
    let again = p.says("one", &["task", "take", "k1b0"], 1);
    assert!(again.contains("is started. Is it done?"), "{again}");
    assert_eq!(before, tasks::snapshot(&p.root));
    p.finishes("one", &[]);
    let before = tasks::snapshot(&p.root);
    let again = p.says("one", &["task", "take", "k1b0"], 0);
    assert!(again.contains("nothing is started: `vnoc task next` starts 1.1.3"), "{again}");
    assert_eq!(before, tasks::snapshot(&p.root));
}

#[test]
fn a_second_leaf_named_under_the_held_parent_is_started_too_and_another_task_is_refused() {
    let p = planned(scratch("take-two"));
    p.says("one", &["task", "take", "k1a0"], 0);
    // `count` waits for `like`: named, it is started all the same, and the answer says for what
    let said = p.says("one", &["task", "take", "k1b3"], 0);
    assert!(said.contains("it was taken by name, and it waits for 1.1.1"), "{said}");
    assert!(said.contains("2 leaves are started now:"), "{said}");
    assert_eq!(
        (state_of(&p, "k1b1"), state_of(&p, "k1b3")),
        ("doing".to_string(), "doing".to_string())
    );
    assert_eq!(claim_of(&p, "k1b3"), None, "no second claim");
    let both = p.says("one", &["task", "next"], 1);
    assert!(both.contains("1.1.1 ") && both.contains("1.1.3 "), "{both}");
    assert!(both.contains("`vnoc task finish k1b1 --changed \"…\"` or `vnoc task finish k1b3 --changed \"…\"`"), "{both}");

    // one claim for a name
    let q = planned(scratch("take-elsewhere"));
    q.says("one", &["task", "take", "k1b0"], 0);
    let refused = q.refuses("one", &["task", "take", "k1c3"]);
    assert!(refused.contains("claude-B holds 1.1 (k1b0) (3 left:"), "{refused}");
    assert!(refused.contains("`vnoc task hand-back k1b0 --why stopped --next"), "{refused}");
    q.finishes("one", &["k1b1"]);
    let refused = q.refuses("one", &["task", "next", "k1c0"]);
    assert!(refused.contains("a name holds one task"), "{refused}");
}

#[test]
fn a_parent_with_nothing_that_can_start_is_held_all_the_same_and_says_what_it_waits_for() {
    let p = planned(scratch("take-waiting"));
    p.finish_by_hand("k1c3");
    let said = p.says("one", &["task", "take", "k1c0"], 0);
    assert!(said.contains("you hold 1.2 Show them · 3 leaves, 1 done"), "{said}");
    assert!(said.contains("nothing under it can start:"), "{said}");
    assert!(said.contains("waits for 1.1.2") && said.contains("(nobody has it)"), "{said}");
    assert!(said.contains("`vnoc task hand-back k1c0 --why stopped --next"), "{said}");
    assert_eq!(claim_of(&p, "k1c0"), Some("claude-B".to_string()));
    assert_eq!(state_of(&p, "k1c1"), "todo");
    // `next` then says the same, and exits 1; who has what is waited for is named
    p.says("two", &["task", "next"], 0);
    let next = p.says("one", &["task", "next"], 1);
    assert!(next.contains("nothing under it can start:"), "{next}");
    assert!(next.contains("(claude-C has it)") || next.contains("(nobody has it)"), "{next}");
}

#[test]
fn a_task_that_cannot_be_taken_is_refused_with_what_would_work() {
    let p = planned(scratch("take-refused"));
    let refused = p.refuses("one", &["task", "take", "f2w1"]);
    assert!(refused.contains("is proposed") && refused.contains("vnoc task approve f2w1"), "{refused}");
    let refused = p.refuses("one", &["task", "take", "f2w0"]);
    assert!(refused.contains("is proposed"), "{refused}");
    let draft = p.added("k1c0", "later", &[]);
    let refused = p.refuses("one", &["task", "take", &draft]);
    assert!(refused.contains("is a draft") && refused.contains("vnoc task plan --under"), "{refused}");
    p.finish_by_hand("k1c3");
    let refused = p.refuses("one", &["task", "take", "k1c3"]);
    assert!(refused.contains("is done: there is nothing to start"), "{refused}");
    p.yours_says(&["task", "drop", "k1c2", "not wanted"]);
    let refused = p.refuses("one", &["task", "take", "k1c2"]);
    assert!(refused.contains("is dropped"), "{refused}");

    // nothing ready: what waits for what, and exit 1
    let q = planned(scratch("next-nothing-ready"));
    q.says("one", &["task", "next"], 0);
    q.says("two", &["task", "next"], 0);
    let said = q.says("three", &["task", "next", "k1c0"], 1);
    assert!(said.contains("nothing is ready for claude-D:"), "{said}");
    assert!(said.contains("waits for 1.1.2"), "{said}");
    assert!(said.contains("1.2.3 create_app is started: claude-C has it"), "{said}");
}

#[test]
fn over_moves_the_claim_and_what_was_started_stays_started() {
    let p = planned(scratch("over"));
    p.says("one", &["task", "take", "k1b0"], 0);
    tasks::fix_times(&p.root);
    let said = p.says("two", &["task", "take", "k1b0", "--over"], 0);
    golden("task-take-over.txt", &said);
    assert_eq!(claim_of(&p, "k1b0"), Some("claude-C".to_string()));
    assert_eq!(state_of(&p, "k1b1"), "doing");
    assert_eq!(state_of(&p, "k1b2"), "todo", "no other is started");
    let log = log_of(&p, "k1b0");
    let release = log.find(r#""how":"taken-over""#).expect("released");
    let handoff = log.find(r#""type":"handoff""#).expect("a handoff");
    let claim = log.rfind(r#""type":"claim""#).unwrap();
    assert!(release < handoff && handoff < claim, "{log}");
    assert!(log[handoff..].contains(r#""why":"taken-over""#), "{log}");
    let old = p.says("one", &["task", "list", "--mine"], 0);
    assert!(old.contains("no task matches"), "{old}");

    // two started: both named, no brief
    p.says("two", &["task", "take", "k1b3"], 0);
    let said = p.says("three", &["task", "take", "k1b0", "--over"], 0);
    assert!(said.contains("taken over from claude-C"), "{said}");
    assert!(said.contains("which? `vnoc task show k1b1` · `vnoc task show k1b3`"), "{said}");
    assert!(!said.contains("WRITE"), "{said}");

    // none started: it goes on as a take
    let q = planned(scratch("over-none"));
    q.says("one", &["task", "take", "k1b0"], 0);
    q.finishes("one", &[]);
    let said = q.says("two", &["task", "take", "k1b0", "--over"], 0);
    assert!(said.contains("you hold 1.1 Store likes, taken over from claude-B"), "{said}");
    assert!(said.contains("WRITE"), "{said}");
    assert_eq!(state_of(&q, "k1b2"), "doing");
    // and one a name holds already is in the way
    q.says("three", &["task", "next"], 0);
    let refused = q.refuses("three", &["task", "take", "k1b0", "--over"]);
    assert!(refused.contains("a name holds one task"), "{refused}");
}

#[test]
fn delete_and_drop_let_go_of_the_claims_on_and_under_and_never_the_one_above() {
    // a held task with work started is refused by its state, as before
    let p = planned(scratch("delete-started"));
    p.says("one", &["task", "take", "k1c0"], 0);
    let refused = p.run(&["task", "delete", "k1c0", "--as", "you"]);
    assert_eq!(code(&refused), 2);
    assert!(p.said(&refused).contains("drop it instead"), "{}", p.said(&refused));
    assert_eq!(claim_of(&p, "k1c0"), Some("claude-B".to_string()));
    // a held task with nothing started: deleted, and put back, nobody holds it
    let p = planned(scratch("delete-held"));
    tasks::set_claim(&p.root, &p.id("k1c0"), "claude-B");
    let said = p.yours_says(&["task", "delete", "k1c0"]);
    assert!(said.contains("claude-B held 1.2 Show them: let go"), "{said}");
    let entry = said.split("vnoc task restore ").nth(1).unwrap().trim().to_string();
    let entry = entry.lines().next().unwrap();
    p.yours_says(&["task", "restore", &p.real_text(entry)]);
    assert_eq!(claim_of(&p, "k1c0"), None, "brought back, and nobody holds it");
    let log = log_of(&p, "k1c0");
    assert!(log.contains(r#""type":"release""#) && log.contains(r#""how":"stopped""#), "{log}");

    let q = planned(scratch("delete-under"));
    // the claim is on a task under the one named
    tasks::set_claim(&q.root, &q.id("k1c0"), "claude-B");
    let said = q.yours_says(&["task", "delete", "k1a0"]);
    assert!(said.contains("claude-B held 1.2 Show them: let go"), "{said}");
    let entry = said
        .split("vnoc task restore ")
        .nth(1)
        .unwrap()
        .trim()
        .lines()
        .next()
        .unwrap()
        .to_string();
    q.yours_says(&["task", "restore", &q.real_text(&entry)]);
    assert_eq!(claim_of(&q, "k1c0"), None);
    assert!(log_of(&q, "k1c0").contains(r#""how":"stopped""#));

    // the same with drop, a leaf started: its session can take another
    let r = planned(scratch("drop-held"));
    r.says("one", &["task", "take", "k1b0"], 0);
    let said = r.yours_says(&["task", "drop", "k1b0", "another way"]);
    assert!(said.contains("claude-B held 1.1 Store likes: let go"), "{said}");
    assert_eq!(claim_of(&r, "k1b0"), None);
    assert!(log_of(&r, "k1b0").contains(r#""how":"stopped""#));
    let next = r.says("one", &["task", "next"], 0);
    assert!(next.contains("k1c3"), "{next}");
    let r = planned(scratch("drop-above"));
    r.says("one", &["task", "take", "k1b0"], 0);
    let said = r.yours_says(&["task", "drop", "k1a0", "not now"]);
    assert!(said.contains("claude-B held 1.1 Store likes: let go"), "{said}");
    assert_eq!(claim_of(&r, "k1b0"), None);

    // a todo leaf under a held parent, deleted and dropped: the parent's claim is as it was
    let s = planned(scratch("delete-leaf-under"));
    s.says("one", &["task", "take", "k1b0"], 0);
    let held = file_of(&s, "k1b0");
    let said = s.yours_says(&["task", "delete", "k1b3"]);
    assert!(!said.contains("let go"), "{said}");
    s.yours_says(&["task", "drop", "k1b2", "no"]);
    assert_eq!(file_of(&s, "k1b0"), held);
}

#[test]
fn a_held_parent_whose_last_open_leaf_goes_keeps_its_claim_and_says_what_is_left_to_do() {
    for gone in ["drop", "delete"] {
        let p = planned(scratch(&format!("last-leaf-{gone}")));
        p.says("one", &["task", "take", "k1b0"], 0);
        p.finishes("one", &[]);
        p.says("one", &["task", "next"], 0);
        p.finishes("one", &[]);
        match gone {
            "drop" => p.yours_says(&["task", "drop", "k1b3", "no"]),
            _ => p.yours_says(&["task", "delete", "k1b3"]),
        };
        assert_eq!(claim_of(&p, "k1b0"), Some("claude-B".to_string()));
        let next = p.says("one", &["task", "next"], 1);
        // what the user did is said first
        let told = match gone {
            "drop" => "1.1.3 count_likes was dropped by the user: \"no\"",
            _ => "1.1.3 count_likes was deleted by the user",
        };
        assert_eq!(
            next,
            format!("{told}\n\n nothing is left under 1.1 Store likes: `vnoc task finish k1b0`\n"),
            "{gone}"
        );
    }
    // none of them was done: there is nothing to finish
    let p = planned(scratch("last-leaf-none-done"));
    p.says("one", &["task", "take", "k1b0"], 0);
    for leaf in ["k1b1", "k1b2", "k1b3"] {
        p.yours_says(&["task", "drop", leaf, "no"]);
    }
    let next = p.says("one", &["task", "next"], 1);
    assert!(
        next.contains("`vnoc task hand-back k1b0 --why stopped --next"),
        "{next}"
    );
}

#[test]
fn a_move_keeps_one_claim_on_a_path_and_leaves_no_started_leaf_without_one() {
    let p = planned(scratch("move-held"));
    p.says("one", &["task", "take", "k1b0"], 0);
    p.says("two", &["task", "take", "k1c3"], 0);
    let before = tasks::snapshot(&p.root);
    // two claims on one path
    let out = p.run(&["task", "move", "k1c3", "--under", "k1b0", "--as", "you"]);
    assert_eq!(code(&out), 2);
    let said = p.said(&out);
    assert!(said.contains("claude-C holds") && said.contains("claude-C finishes it or hands it back first"), "{said}");
    // a started leaf out from under its claim: named itself, and somewhere under what moves
    let out = p.run(&["task", "move", "k1b1", "--under", "k1c0", "--as", "you"]);
    assert_eq!(code(&out), 2);
    let said = p.said(&out);
    assert!(said.contains("1.1.1: claude-B is working on it"), "{said}");
    assert!(said.contains("claude-B finishes it or hands it back first, or you drop it"), "{said}");
    assert_eq!(before, tasks::snapshot(&p.root), "nothing written");

    // made: a started leaf inside the held part, a claimed task with its claim, a free task into a held one
    p.yours_says(&["task", "move", "k1b1", "--after", "k1b3"]);
    p.yours_says(&["task", "move", "k1c3", "--before", "k1c1"]);
    p.yours_says(&["task", "move", "k1c2", "--under", "k1b0"]);
    let listed = p.ok(&["task", "list", "k1b0"]);
    assert!(listed.lines().any(|l| l.starts_with("k1c2") && l.contains("claude-B")), "{listed}");
    assert_eq!(claim_of(&p, "k1c3"), Some("claude-C".to_string()));

    // a started leaf under a part that moves out of the held task
    let q = planned(scratch("move-part"));
    q.says("one", &["task", "take", "k1a0"], 0);
    let out = q.run(&["task", "move", "k1b0", "--under", "m0a1", "--as", "you"]);
    assert_eq!(code(&out), 2, "{}", q.said(&out));
    assert!(q.said(&out).contains("is working on"), "{}", q.said(&out));
    // and the task held itself moves with its claim
    q.yours_says(&["task", "move", "k1a0", "--after", "f2w0"]);
    assert_eq!(claim_of(&q, "k1a0"), Some("claude-B".to_string()));
}

#[test]
fn a_part_planned_again_does_not_take_a_held_task_to_the_trash() {
    let p = planned(scratch("replace-held"));
    p.says("one", &["task", "take", "k1b0"], 0);
    let before = tasks::snapshot(&p.root);
    let body = "[[task]]\nkey = \"x\"\nchanges = \"blog/feed.py::build_feed\"\ndescription = \"show the count\"\n";
    let out = p.plan_body(body, By::You, &["--under", "k1a0", "--replace"]);
    assert_eq!(code(&out), 2, "{}", text(&out.stdout));
    let said = p.said(&out);
    assert!(
        said.contains("claude-B holds") && said.contains("finishes it or hands it back first"),
        "{said}"
    );
    assert_eq!(before, tasks::snapshot(&p.root), "nothing written");
}

/// Every command says *the user* to an agent, as `next` and the brief do. To the user it is still *you* and *your*, and `--json` keeps the stored words.
#[test]
fn every_command_says_the_user_to_an_agent() {
    let p = planned(scratch("says-the-user"));
    // a read takes no `--as`: the user at a terminal is the name `you`, which a test says by the variable
    let users = |args: &[&str]| {
        let out = p.command(args).env("VNOC_AGENT", "you").output().unwrap();
        assert_eq!(code(&out), 0, "{args:?}: {}", p.said(&out));
        p.stable(&text(&out.stdout))
    };
    // `plan`: the same plan sent again, by an agent whose first one nobody approved
    let again = p.plan_text("rename.toml", By::Agent("session-b"), &[]);
    let again = p.stable(&text(&again.stdout));
    assert!(again.contains("it waits for the user's approval: vnoc task turn"), "{again}");
    for unit in ["follows", "rename"] {
        let id = p.id(if unit == "follows" { "f2w0" } else { "d3r0" });
        yours_ok(&p, &["task", "approve", &id]);
    }
    assert_eq!(p.says("one", &["task", "turn"], 0), "nothing waits for the user\n");
    assert_eq!(users(&["task", "turn"]), "nothing waits for you\n");

    // `add`
    let added = p.says("one", &["task", "add", "trim", "--under", "k1b0", "--creates", "blog/store/likes.py::trim", "--node-kind", "function", "--description", "take the old likes away"], 0);
    assert!(added.contains("proposed: it waits for the user's approval (`vnoc task turn`)"), "{added}");

    // the user's leaf: the state and the holder, in `list`, `outline` and `path`
    tasks::patch_task(&p.root, &p.id("k1b1"), |t| format!("assigned = \"you\"\n{t}"));
    let theirs = p.id("k1c3");
    p.yours_says(&["task", "take", &theirs]);
    let mine = p.id("k1b2");
    for args in [
        &["task", "list", "--all"][..],
        &["task", "outline"],
        &["task", "path", "k1b2", "--to", "k1b1"],
    ] {
        let agent = p.says("one", args, 0);
        assert!(agent.contains("needs the user") && !agent.contains("needs you"), "{args:?}: {agent}");
        let yours = users(args);
        assert!(yours.contains("needs you") && !yours.contains("needs the user"), "{args:?}: {yours}");
    }
    let listed = p.says("one", &["task", "list", "--all"], 0);
    assert!(listed.lines().any(|l| l.contains("the user") && l.contains("create_app")), "held by the user: {listed}");
    let json = p.says("one", &["task", "list", "--all", "--json"], 0);
    assert!(json.contains("\"needs you\"") && json.contains("\"held_by\":\"you\""), "the data keeps the words: {json}");

    // `edit`: a proposal, and what only the user may do
    p.says("one", &["task", "take", &mine], 0);
    let edited = p.says("one", &["task", "edit", &mine, "--description", "keep one like for a user and a post"], 0);
    assert!(edited.contains("it waits for the user's yes (`vnoc task turn`)"), "{edited}");
    let due = p.refuses("one", &["task", "edit", &mine, "--due", "2027-01-01"]);
    assert!(due.contains("a date is the user's") && due.contains("by the user"), "{due}");
    let approve = p.refuses("one", &["task", "approve", &mine, "--as", "claude-A"]);
    assert!(approve.contains("`approve` is the user's") && approve.contains("what waits for the user"), "{approve}");

    // the verbs that are the user's, run by an agent's program with no name given (`you, through claude`): the agent still reads them
    let added = id_titled(&p, "trim");
    let back = p.says("one", &["task", "send-back", &added, "not yet"], 0);
    assert!(back.contains("Or the user deletes it: vnoc task delete"), "{back}");
    let dropped = p.says("one", &["task", "drop", &theirs, "no longer wanted"], 0);
    assert!(dropped.contains("the user held 1.2.3 create_app: let go"), "{dropped}");
}

#[test]
fn what_is_yours_is_never_given_to_an_agent() {
    let p = planned(scratch("yours-never"));
    for leaf in ["k1b1", "k1c3"] {
        tasks::patch_task(&p.root, &p.id(leaf), |t| format!("assigned = \"you\"\n{t}"));
    }
    let next = p.says("one", &["task", "next"], 1);
    assert!(next.contains("1.1.1 Like is assigned to the user\n"), "{next}");
    // taking the parent does not start it by itself
    let held = p.says("one", &["task", "take", "k1b0"], 0);
    assert!(held.contains("nothing under it can start:") && held.contains("1.1.1 Like is assigned to the user\n"), "{held}");
    assert_eq!(state_of(&p, "k1b1"), "todo");
    let next = p.says("one", &["task", "next"], 1);
    assert!(next.contains("1.1.1 Like is assigned to the user\n"), "{next}");
    assert_eq!(state_of(&p, "k1b1"), "todo");
    // named, it is started and finished, and both answers say whose it is
    let taken = p.says("one", &["task", "take", "k1b1"], 0);
    assert!(taken.contains("\n it is assigned to the user\n"), "{taken}");
    assert_eq!(taken.matches("it is assigned to").count(), 1, "said once: {taken}");
    assert!(taken.contains("\n assigned the user\n"), "the brief: {taken}");
    assert!(!taken.contains("assigned to you") && !taken.contains("assigned you"), "{taken}");
    assert_eq!(state_of(&p, "k1b1"), "doing");
    let done = p.finishes("one", &[]);
    assert!(done.contains("\n it is assigned to the user\n"), "{done}");

    // named with nothing held; and a leaf the user takes is the user's own: nothing to say, and the brief says `you`
    let q = planned(scratch("yours-named"));
    tasks::patch_task(&q.root, &q.id("k1b1"), |t| format!("assigned = \"you\"\n{t}"));
    let taken = q.yours_says(&["task", "take", "k1b1"]);
    assert!(!taken.contains("it is assigned to") && taken.contains("\n assigned you\n"), "{taken}");
    q.yours_says(&["task", "hand-back", "--why", "stopped", "--next", "go on"]);
    let taken = q.says("one", &["task", "take", "k1b1"], 0);
    assert!(taken.starts_with(" it is assigned to the user\n"), "{taken}");
    assert_eq!(claim_of(&q, "k1b1"), Some("claude-B".to_string()));
    // what the user left is the user's, not the agent's own
    assert!(taken.contains("next: go on · stopped the user · "), "{taken}");
}

#[test]
fn a_question_is_never_started_whoever_asks_and_whoever_it_is_assigned_to() {
    let each = [("assigned = \"you\"\n", "the user"), ("assigned = \"codex\"\n", "codex"), ("assigned = \"claude\"\n", "you")];
    for (n, (assigned, whose)) in each.into_iter().enumerate() {
        let p = planned(scratch(&format!("take-question-{n}")));
        let body = format!(
            "[[task]]\nkey = \"own\"\nunder = \"{}\"\ntitle = \"May a user like their own post?\"\nno-code = true\n{assigned}options = [\"yes\", \"no\"]\n",
            p.id("k1b0")
        );
        let out = p.plan_body(&body, By::You, &[]);
        assert_eq!(code(&out), 0, "{}", p.said(&out));
        let own = id_titled(&p, "May a user like their own post?");
        for as_you in [&[][..], &["--as", "you"]] {
            let refused = p.refuses("one", &[&["task", "take", &own], as_you].concat());
            assert!(refused.contains("is a question: it is answered, never started"), "{refused}");
            assert_eq!(refused.contains("ask the user"), as_you.is_empty(), "{refused}");
        }
        let next = p.says("one", &["task", "next", &own], 1);
        assert!(next.contains(&format!("May a user like their own post? is a question for {whose}\n")), "{next}");
        assert_eq!(state_and_claim(&p, &own), (Some("todo".to_string()), None));
    }
}

#[test]
fn with_nothing_left_a_command_with_no_id_offers_what_closes_the_part_and_never_the_words_typed() {
    let each: [&[&str]; 3] = [
        &["task", "note", "my words"],
        &["task", "finish", "--changed", "my words"],
        &["task", "hand-back", "--why", "stopped", "--next", "my words"],
    ];
    for (name, extra) in [("nothing-left", &[][..]), ("nothing-left-as", &["--as", "claude-Z"][..])] {
        for done in [true, false] {
            let p = planned(scratch(&format!("{name}-{done}")));
            let says = |args: &[&str]| p.says("one", &[args, extra].concat(), 0);
            says(&["task", "take", "k1b0"]);
            if done {
                says(&["task", "finish", "--changed", "built"]);
                says(&["task", "next"]);
            }
            // the started leaf is dropped, and leaves are left: `next` alone
            p.yours_says(&["task", "drop", if done { "k1b2" } else { "k1b1" }, "no"]);
            for args in each {
                let refused = p.agent("one", &[args, extra].concat());
                assert_eq!(code(&refused), 2);
                let said = p.said(&refused);
                assert_eq!(offered(&said), [[&["task", "next"], extra].concat()], "{said}");
            }
            for leaf in ["k1b2", "k1b3"] {
                if state_of(&p, leaf) != "dropped" {
                    p.yours_says(&["task", "drop", leaf, "no"]);
                }
            }
            let mut line = Vec::new();
            for args in each {
                let refused = p.agent("one", &[args, extra].concat());
                assert_eq!(code(&refused), 2);
                let said = p.said(&refused);
                assert!(said.contains("nothing is started, and nothing is left, under 1.1 Store likes"), "{said}");
                assert!(!said.contains("my words"), "{said}");
                let mut lines = offered(&said);
                assert_eq!(lines.len(), 1, "{said}");
                line = lines.remove(0);
                assert_eq!(line[1], if done { "finish" } else { "hand-back" }, "{said}");
            }
            // it runs as it is printed, and the hold ends
            p.says("one", &refs(&line), 0);
            assert_eq!(claim_of(&p, "k1b0"), None);
        }
    }
}

#[test]
fn in_a_brief_the_user_is_the_user_to_an_agent_and_you_to_the_user() {
    let p = planned(scratch("brief-reader"));
    let assign = |id: &str| tasks::patch_task(&p.root, &p.id(id), |t| format!("assigned = \"you\"\n{t}"));
    assign("k1b1");
    assign("k1c3");
    let to_you = |id: &str| {
        let mut command = p.command(&["task", "show", id]);
        command.env("VNOC_AGENT", "you");
        let out = command.output().unwrap();
        assert_eq!(code(&out), 0);
        p.stable(&text(&out.stdout))
    };
    // its own line, its state, and the same task beside another, above it, waited for and read from
    for (id, agents, yours) in [
        ("k1b1", " · needs the user\n", " · needs you\n"),
        ("k1b1", "\n assigned the user\n", "\n assigned you\n"),
        ("k1b2", " BESIDE      1.1.1 + Like  needs the user  ", " BESIDE      1.1.1 + Like  needs you  "),
        ("k1b2", "(needs the user, nobody has it)", "(needs you, nobody has it)"),
        ("k1b3", " · needs the user · you wait for it", " · needs you · you wait for it"),
        ("k1b0", " needs the user · 0 of 1", " needs you · 0 of 1"),
    ] {
        let (agent, user) = (p.says("one", &["task", "show", id], 0), to_you(id));
        assert!(agent.contains(agents) && !agent.contains(yours), "{id}: {agent}");
        assert!(user.contains(yours) && !user.contains(agents), "{id}: {user}");
    }
    // who holds it, and who reviews it
    p.yours_says(&["task", "take", "k1c0"]);
    let agent = p.says("one", &["task", "show", "k1c2"], 0);
    assert!(agent.contains("held by the user · ") && to_you("k1c2").contains("held by you · "), "{agent}");
    let refused = p.refuses("one", &["task", "take", "k1c2"]);
    assert!(refused.contains("the user holds 1.2"), "{refused}");
    // the data has the stored words, whoever reads it
    let data = p.json(&["task", "show", "k1b1"]);
    assert_eq!((&data["assigned"]["value"], &data["head"]["shown"]), (&serde_json::json!("you"), &serde_json::json!("needs you")));
    adds_up(&p, "k1b1");
    adds_up(&p, "k1b2");
}

/// Miniblog with two leaves that write no code under *Store likes*, one assigned to `codex` and one to `claude`.
fn with_no_code_leaves(name: &str) -> Project {
    let p = planned(scratch(name));
    let body = "[[task]]\nkey = \"try\"\nunder = \"UNDER\"\ntitle = \"Try it by hand\"\nno-code = true\nassigned = \"codex\"\ndescription = \"like a post twice\"\n\n[[task]]\nkey = \"look\"\nunder = \"UNDER\"\ntitle = \"Look at the page\"\nno-code = true\nassigned = \"claude\"\ndescription = \"the count is shown\"\n"
        .replace("UNDER", &p.id("k1b0"));
    let out = p.plan_body(&body, By::You, &[]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    p
}

fn id_titled(p: &Project, title: &str) -> String {
    let listed = p.json(&["task", "list", "--all"]);
    let rows = listed["tasks"]
        .as_array()
        .or_else(|| listed["answer"]["tasks"].as_array())
        .unwrap_or_else(|| panic!("{listed}"));
    rows.iter()
        .find(|r| r["title"] == title)
        .unwrap_or_else(|| panic!("no {title}: {listed}"))["id"]
        .as_str()
        .unwrap()
        .to_string()
}

#[test]
fn whoever_started_a_leaf_finishes_it_whoever_it_is_assigned_to_and_the_answer_says_to_whom() {
    let p = with_no_code_leaves("finish-started");
    let (hand, look) = (id_titled(&p, "Try it by hand"), id_titled(&p, "Look at the page"));
    p.says("one", &["task", "take", "k1b0"], 0);
    // held and not started: it is codex's to say
    let refused = p.refuses("one", &["task", "finish", &hand, "--changed", "tried"]);
    assert!(refused.contains("): writes no code, and is done when codex says so"), "{refused}");
    let under = p.says("one", &["task", "finish", "k1b0", "--changed", "x"], 0);
    assert!(under.contains("not finished:") && under.contains("is done when codex says so"), "{under}");

    let q = with_no_code_leaves("finish-started-named");
    let hand = id_titled(&q, "Try it by hand");
    q.says("one", &["task", "take", "k1b0"], 0);
    let taken = q.says("one", &["task", "take", &hand], 0);
    assert!(taken.contains("it is assigned to codex"), "{taken}");
    let said = q.finishes("one", &[&hand]);
    assert!(said.contains(" it is assigned to codex\n"), "{said}");

    // you: never refused for whom it is assigned to, started or not
    let y = with_no_code_leaves("finish-yours");
    let (hand, look_y) = (id_titled(&y, "Try it by hand"), id_titled(&y, "Look at the page"));
    y.yours_says(&["task", "take", "k1b0"]);
    let said = y.yours_says(&["task", "finish", &hand, "--changed", "tried"]);
    assert!(said.contains(" it is assigned to codex\n"), "{said}");
    y.yours_says(&["task", "take", &look_y]);
    let said = y.yours_says(&["task", "finish", &look_y, "--changed", "looked"]);
    assert!(said.contains(" it is assigned to claude\n"), "{said}");
    let _ = look;
}

#[test]
fn a_question_is_answered_and_never_finished_by_you_either() {
    let p = planned(scratch("finish-question"));
    let body = "[[task]]\nkey = \"own\"\nunder = \"UNDER\"\ntitle = \"May a user like their own post?\"\nno-code = true\nassigned = \"you\"\noptions = [\"yes\", \"no\"]\n"
        .replace("UNDER", &p.id("k1b0"));
    let out = p.plan_body(&body, By::You, &[]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let own = id_titled(&p, "May a user like their own post?");
    p.yours_says(&["task", "take", "k1b0"]);
    let refused = p.refuses("one", &["task", "finish", &own, "--changed", "x", "--as", "you"]);
    assert!(refused.contains("is a question: it is answered, not finished"), "{refused}");
}

#[test]
fn the_two_lines_of_a_started_leaf_run_as_they_are_printed() {
    for (name, extra) in [("lines-plain", &[][..]), ("lines-as", &["--as", "claude-Z"][..])] {
        for verb in ["finish", "hand-back"] {
            let p = planned(scratch(&format!("{name}-{verb}")));
            let mut next = vec!["task", "next"];
            next.extend(extra);
            p.says("one", &next, 0);
            let again = p.says("one", &next, 1);
            let line = offered(&again)
                .into_iter()
                .find(|l| l[..2] == ["task".to_string(), verb.to_string()])
                .unwrap_or_else(|| panic!("no {verb} line: {again}"));
            p.says("one", &line.iter().map(String::as_str).collect::<Vec<_>>(), 0);
            let after = state_of(&p, "k1b1");
            assert_eq!(after, if verb == "finish" { "done" } else { "todo" }, "{again}");
        }
    }
}

#[test]
fn a_leaf_handed_back_as_waiting_goes_last_and_one_for_another_reason_keeps_its_place() {
    for (why, first) in [("waiting", "k1c3"), ("out-of-context", "k1b1")] {
        let p = planned(scratch(&format!("back-{why}")));
        // a session starts the leaf most others wait for, and hands it back
        p.says("zero", &["task", "next"], 0);
        p.says(
            "zero",
            &["task", "hand-back", "--why", why, "--next", "the id of a post"],
            0,
        );
        let next = p.says("one", &["task", "next"], 0);
        assert_eq!(state_of(&p, first), "doing", "{why}: {next}");
        // the one that is left is given, and its handoff is in its brief
        let second = p.says("two", &["task", "next"], 0);
        let brief = if why == "waiting" { second } else { next };
        assert!(brief.contains("HANDOFF"), "{why}: {brief}");
    }
}

#[test]
fn from_a_second_worktree_the_answers_are_the_same() {
    let p = planned(scratch("worktree"));
    let git = |args: &[&str]| {
        let out = Command::new("git")
            .args(["-c", "user.email=t@example.com", "-c", "user.name=t"])
            .args(args)
            .current_dir(&p.root)
            .output()
            .unwrap();
        assert!(out.status.success(), "git {args:?}: {}", text(&out.stderr));
    };
    git(&["add", "-A"]);
    git(&["commit", "-qm", "miniblog"]);
    let other = scratch("worktree-other").join("w");
    git(&["worktree", "add", "-q", &other.to_string_lossy(), "-b", "other"]);
    p.says("one", &["task", "take", "k1b0"], 0);
    let there = Project {
        root: other,
        ids: p.ids.clone(),
    };
    let out = there.agent("one", &["task", "next"]);
    assert_eq!(code(&out), 1, "{}", text(&out.stderr));
    assert!(there.stable(&text(&out.stdout)).contains("1.1.1"), "the same leaf is started there");
    let out = there.agent("two", &["task", "take", "k1b0"]);
    assert_eq!(code(&out), 2);
    assert!(there.said(&out).contains("claude-B holds"), "{}", there.said(&out));
}

/// Two processes ask at once, fifty times over: the answer is made under the store's lock, so they never get one leaf.
#[test]
fn two_processes_that_ask_at_once_never_get_one_leaf() {
    let p = planned(scratch("race"));
    let store = tasks::store_dir(&p.root);
    let copy = scratch("race-store").join("tasks");
    copy_store(&store, &copy);
    let began = std::time::Instant::now();
    for round in 0..50 {
        std::fs::remove_dir_all(&store).unwrap();
        copy_store(&copy, &store);
        let spawn = |session: &str| {
            let mut command = p.command(&["task", "next"]);
            command
                .env("CLAUDECODE", "1")
                .env("CLAUDE_CODE_SESSION_ID", session)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            command.spawn().unwrap()
        };
        let (one, two) = (spawn("one"), spawn("two"));
        for child in [one, two] {
            let out = child.wait_with_output().unwrap();
            assert_eq!(code(&out), 0, "round {round}: {}", text(&out.stderr));
        }
        let doing: Vec<(&str, Option<String>)> = ["k1b1", "k1c3"]
            .into_iter()
            .filter(|leaf| state_of(&p, leaf) == "doing")
            .map(|leaf| (leaf, claim_of(&p, leaf)))
            .collect();
        assert_eq!(doing.len(), 2, "round {round}: each got its own: {doing:?}");
        assert_ne!(doing[0].1, doing[1].1, "round {round}: two names");
        rules_hold(&p);
    }
    eprintln!("next at once, 50 rounds: {:.1?}", began.elapsed());
}

fn copy_store(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            copy_store(&entry.path(), &to.join(entry.file_name()));
        } else {
            std::fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
        }
    }
}

// ------------------------------------------------------------------------------------------------------------ note, finish, hand-back

/// How many times a check ran that adds a line to this file each time.
fn runs(p: &Project, file: &str) -> usize {
    std::fs::read_to_string(p.root.join(file)).map_or(0, |t| t.lines().count())
}

/// How many records of one type a task's log has.
fn count_of(p: &Project, stable: &str, kind: &str) -> usize {
    log_of(p, stable)
        .matches(&format!("\"type\":\"{kind}\""))
        .count()
}

#[test]
fn a_note_goes_to_the_started_leaf_and_on_names_any_task() {
    let p = planned(scratch("note"));
    p.says("one", &["task", "take", "k1b0"], 0);
    let parent = count_of(&p, "k1b0", "note");
    let said = p.says(
        "one",
        &[
            "task",
            "note",
            "the post has no id yet",
            "--ran",
            "pytest",
            "--got",
            "1 failed",
        ],
        0,
    );
    assert_eq!(said, " noted on 1.1.1 + Like\n");
    assert!(
        log_of(&p, "k1b1")
            .contains(r#""text":"the post has no id yet","command":"pytest","result":"1 failed""#),
        "{}",
        log_of(&p, "k1b1")
    );
    assert_eq!(count_of(&p, "k1b0", "note"), parent, "not on the parent");
    // any task, held or not, and by a session that holds nothing
    let said = p.says(
        "two",
        &["task", "note", "read this first", "--on", "k1c2"],
        0,
    );
    assert!(said.contains("noted on 1.2.2"), "{said}");
    assert!(log_of(&p, "k1c2").contains("read this first"));
    assert_eq!(state_of(&p, "k1c2"), "todo", "a note changes no state");
}

#[test]
fn a_command_with_no_id_is_refused_with_lines_that_run_as_printed() {
    let p = planned(scratch("which"));
    let each: [&[&str]; 3] = [
        &["task", "note", "a line"],
        &["task", "finish", "--changed", "built it"],
        &["task", "hand-back", "--why", "stopped", "--next", "go on"],
    ];
    let mut all = String::new();
    // nothing held
    for args in each {
        let said = p.refuses("one", args);
        assert!(said.contains("`vnoc task next` first"), "{said}");
        all.push_str(&said);
    }
    // a parent held, nothing started
    p.says("one", &["task", "take", "k1b0"], 0);
    p.finishes("one", &[]);
    for args in each {
        let said = p.refuses("one", args);
        assert!(
            said.contains("nothing is started under 1.1 Store likes"),
            "{said}"
        );
        assert!(said.contains("→ `vnoc task next`\n"), "{said}");
        // two leaves are left: nothing would close the part, or let it go, with the words of one leaf
        assert_eq!(offered(&said), [["task", "next"]], "{said}");
        all.push_str(&said);
    }
    // two started
    p.says("one", &["task", "take", "k1b2"], 0);
    p.says("one", &["task", "take", "k1b3"], 0);
    for args in each {
        let said = p.refuses("one", args);
        assert!(said.contains("2 leaves are started, 1.1.2"), "{said}");
        all.push_str(&said);
    }
    golden("task-which.txt", &all);
    assert_eq!(state_of(&p, "k1b2"), "doing");

    // the lines, as printed
    p.says("one", &["task", "note", "a line", "--on", "k1b2"], 0);
    p.says(
        "one",
        &["task", "finish", "k1b2", "--changed", "built it"],
        0,
    );
    p.says(
        "one",
        &[
            "task",
            "hand-back",
            "k1b3",
            "--why",
            "stopped",
            "--next",
            "go on",
        ],
        0,
    );
    p.says(
        "one",
        &[
            "task",
            "hand-back",
            "k1b0",
            "--why",
            "stopped",
            "--next",
            "…",
        ],
        0,
    );
    assert_eq!(claim_of(&p, "k1b0"), None);

    // the flags, each said, with the which
    let refused = p.refuses("one", &["task", "finish"]);
    assert!(
        refused.contains("refused: 2 reasons") && refused.contains("say what changed"),
        "{refused}"
    );
    let refused = p.refuses("one", &["task", "hand-back"]);
    assert!(refused.contains("refused: 3 reasons"), "{refused}");
}

#[test]
fn finish_with_no_id_makes_one_leaf_done_and_the_parent_stays_held() {
    let p = planned(scratch("finish-leaf"));
    p.says("one", &["task", "take", "k1b0"], 0);
    let refused = p.refuses("one", &["task", "finish"]);
    assert!(
        refused.contains("say what changed, or why nothing did"),
        "{refused}"
    );
    let refused = p.refuses(
        "one",
        &["task", "finish", "--nothing", "why", "--changed", "what"],
    );
    assert!(refused.contains("says nothing changed"), "{refused}");
    let (save, count) = (file_of(&p, "k1b2"), file_of(&p, "k1b3"));
    let said = p.says(
        "one",
        &[
            "task",
            "finish",
            "--changed",
            "Like keeps a post and a user",
            "--left-out",
            "no index",
        ],
        0,
    );
    golden("task-finish.txt", &said);
    assert_eq!(state_of(&p, "k1b1"), "done");
    assert_eq!(
        (file_of(&p, "k1b2"), file_of(&p, "k1b3")),
        (save, count),
        "still todo, byte for byte"
    );
    assert_eq!(claim_of(&p, "k1b0"), Some("claude-B".to_string()));
    let log = log_of(&p, "k1b1");
    assert!(
        log.contains(
            r#""round":1,"changed":"Like keeps a post and a user","left-out":"no index"}"#
        ),
        "{log}"
    );
    assert!(log.contains(r#""from":"doing","to":"done""#), "{log}");
    assert!(!log.contains(r#""commit""#), "no commit of git: {log}");

    // nothing was done, and why; a leaf with no check says no check
    p.says("one", &["task", "next"], 0);
    let said = p.says(
        "one",
        &["task", "finish", "--nothing", "it was there already"],
        0,
    );
    assert!(!said.contains("check"), "{said}");
    assert!(log_of(&p, "k1b2").contains(r#""nothing":"it was there already""#));
}

#[test]
fn a_check_that_passes_is_said_and_one_that_fails_or_runs_too_long_does_not_block() {
    for (label, command, said_of, exit) in [
        ("pass", "echo 4 passed", "· check ✓ 4 passed", 0),
        ("fail", "echo 1 failed&& exit 1", "· check ✗ 1 failed", 1),
        (
            "long",
            "ping -n 30 127.0.0.1 || sleep 30",
            "· check ✗ exit 124",
            124,
        ),
    ] {
        let p = planned(scratch(&format!("check-{label}")));
        std::fs::write(
            tasks::store_dir(&p.root).join("settings.toml"),
            "check-timeout = \"2s\"\n",
        )
        .unwrap();
        p.set_check("k1b1", command);
        p.says("one", &["task", "next"], 0);
        let said = p.finishes("one", &[]);
        assert!(said.contains(said_of), "{label}: {said}");
        assert_eq!(state_of(&p, "k1b1"), "done", "{label}");
        assert_eq!(
            claim_of(&p, "k1b1"),
            None,
            "a leaf's claim goes with its finish"
        );
        let log = log_of(&p, "k1b1");
        assert!(log.contains(&format!("\"exit\":{exit}")), "{label}: {log}");
        match label {
            "pass" => assert!(!said.contains("  | "), "{said}"),
            // its end is printed
            "fail" => assert!(said.contains("\n   | 1 failed"), "{said}"),
            _ => assert!(
                said.contains("stopped: it ran past the limit of 2s"),
                "{said}"
            ),
        }
    }
}

#[test]
fn a_parent_closes_with_its_last_leaf_and_runs_its_check_once() {
    let p = planned(scratch("close-held"));
    p.set_check("k1b0", "echo ran>>store.txt&& echo 2 passed");
    p.says("one", &["task", "take", "k1b0"], 0);
    let first = p.finishes("one", &[]);
    assert!(
        first.contains("not committed: the next commit point is 1.1 Store likes (after 1.1.3)"),
        "{first}"
    );
    assert!(first.contains("1.1 Store likes: 2 leaves left"), "{first}");
    p.says("one", &["task", "next"], 0);
    p.finishes("one", &[]);
    p.says("one", &["task", "next"], 0);
    assert_eq!(runs(&p, "store.txt"), 0);
    let last = p.finishes("one", &[]);
    assert!(
        last.contains("1.1 Store likes is done · check ✓ 2 passed"),
        "{last}"
    );
    assert!(
        last.contains("\n commit now, with this whole message:\n\nlikes: store them\n\nTask: k1b0\n\n "),
        "{last}"
    );
    assert_eq!(runs(&p, "store.txt"), 1);
    assert_eq!(claim_of(&p, "k1b0"), None);
    let log = log_of(&p, "k1b0");
    assert_eq!(count_of(&p, "k1b0", "finish"), 1);
    assert!(
        log.contains(r#""type":"finish","id":"e3","by":"vnoc""#),
        "{log}"
    );
    assert!(log.contains(r#""how":"finish""#), "{log}");

    // the same when each leaf is claimed alone, by three sessions
    let q = planned(scratch("close-alone"));
    q.set_check("k1b0", "echo ran>>store.txt");
    for (session, leaf) in [("one", "k1b1"), ("two", "k1b2"), ("three", "k1b3")] {
        q.says(session, &["task", "take", leaf], 0);
    }
    q.finishes("one", &[]);
    q.finishes("two", &[]);
    assert_eq!(runs(&q, "store.txt"), 0);
    let last = q.finishes("three", &[]);
    assert!(last.contains("1.1 Store likes is done · check ✓"), "{last}");
    assert_eq!(
        (runs(&q, "store.txt"), count_of(&q, "k1b0", "finish")),
        (1, 1)
    );

    // a plan with no `commit` says nothing of commits
    let r = planned(scratch("close-no-commit"));
    tasks::patch_task(&r.root, &r.id("k1b0"), |t| {
        t.replace("commit = \"likes: store them\"\n", "")
    });
    r.says("one", &["task", "next"], 0);
    let said = r.finishes("one", &[]);
    assert!(!said.contains("commit"), "{said}");
}

/// The task's own `commit` line, by hand; `true` is the word, anything else a message.
fn set_commit(p: &Project, stable: &str, message: &str) {
    tasks::patch_task(&p.root, &p.id(stable), |text| {
        let mut doc: toml_edit::DocumentMut = text.parse().unwrap();
        doc["commit"] = if message == "true" { toml_edit::value(true) } else { toml_edit::value(message) };
        doc.to_string()
    });
}

/// The messages an answer of `finish` prints, each as an agent copies it: from after the blank line to the line of its task.
fn messages(said: &str) -> Vec<String> {
    said.split("with this whole message:\n\n")
        .skip(1)
        .map(|rest| {
            let mut out = String::new();
            for line in rest.lines() {
                out.push_str(line);
                if line.starts_with("Task: ") {
                    break;
                }
                out.push('\n');
            }
            out
        })
        .collect()
}

/// The line of the brief's MORE that lists the commits of a task, as `show` prints it.
fn search_of(p: &Project, id: &str) -> Option<String> {
    let brief = text(&p.run(&["task", "show", id]).stdout);
    let more = brief.split("\n MORE ").nth(1).unwrap().to_string();
    more.lines().find(|l| l.contains("git log ")).map(|l| l.trim().to_string())
}

#[test]
fn a_commit_message_ends_with_the_line_of_its_task_and_is_the_same_wherever_it_is_said() {
    let p = planned(scratch("commit-message"));
    p.set_check("k1b0", "echo 1 passed");
    // a message of several paragraphs, with its own indent, and line ends after it
    set_commit(&p, "k1b1", "likes: a like\n\nIt is one row:\n  - who\n  - which post\n\n\n");
    set_commit(&p, "k1b3", "true");
    p.says("one", &["task", "take", "k1b0"], 0);
    let said = p.finishes("one", &[]);
    let own = "likes: a like\n\nIt is one row:\n  - who\n  - which post\n\nTask: k1b1";
    assert_eq!(messages(&said), [own], "{said}");
    // nothing round it, and nothing after it on its last line
    assert!(said.contains(&format!("\n commit now, with this whole message:\n\n{own}\n\n 1.1 Store likes: 2 leaves left\n")), "{said}");

    // a leaf that is no commit point: no message, and no line of a task
    p.says("one", &["task", "next"], 0);
    let args = ["task", "finish", "--changed", "built as planned", "--json"];
    let not_yet = p.says("one", &args, 0);
    let value: Value = serde_json::from_str(&not_yet).unwrap();
    assert_eq!(value["commit"][0]["say"], "not-yet", "{not_yet}");
    assert!(!not_yet.contains("Task: "), "{not_yet}");

    // the last leaf and its parent are both due: each has its own line, and the prompt says the parent's in the same bytes
    let prompt = p.ok(&["task", "show", "k1b0", "--prompt"]);
    p.says("one", &["task", "next"], 0);
    let last = p.says("one", &args, 0);
    let value: Value = serde_json::from_str(&last).unwrap();
    let whole: Vec<&str> = value["commit"].as_array().unwrap().iter().map(|c| c["message"].as_str().unwrap()).collect();
    assert_eq!(whole, ["Add likes: count_likes\n\nTask: k1b3", "likes: store them\n\nTask: k1b0"]);
    assert_eq!(messages(&prompt), [whole[1]], "{prompt}");

    // the same two, as text
    let q = planned(scratch("commit-two"));
    q.set_check("k1b0", "echo 1 passed");
    set_commit(&q, "k1b3", "true");
    q.says("one", &["task", "take", "k1b0"], 0);
    let both = q.finishes("one", &["k1b0"]);
    assert_eq!(messages(&both), whole, "{both}");
    assert!(
        both.contains(
            "\n commit now, with this whole message:\n\nAdd likes: count_likes\n\nTask: k1b3\n\n then commit, with this whole message:\n\nlikes: store them\n\nTask: k1b0\n\n "
        ),
        "{both}"
    );

    // a task that moved has another number, and the same line
    let before = search_of(&q, "k1b0").unwrap();
    q.yours_says(&["task", "move", "k1b0", "--after", "k1c0"]);
    assert_eq!(search_of(&q, "k1b0").unwrap(), before);
    assert!(messages(&q.ok(&["task", "show", "k1b0", "--prompt"]))[0].ends_with("\nTask: k1b0"));
}

#[test]
fn the_line_that_show_prints_finds_the_commit_of_a_task_and_no_other() {
    let p = planned(scratch("commit-found"));
    p.set_check("k1b0", "echo 1 passed");
    let git = |args: &[&str], input: &str| {
        let mut command = Command::new("git");
        command
            .args(["-c", "user.email=t@example.invalid", "-c", "user.name=t", "-c", "commit.gpgsign=false"])
            .args(args)
            .current_dir(&p.root);
        let out = tasks::with_stdin(command, input);
        assert!(out.status.success(), "git {args:?}: {}", text(&out.stderr));
        text(&out.stdout).trim().to_string()
    };
    let commit = |message: &str| {
        git(&["commit", "-q", "--allow-empty", "-F", "-"], message);
        git(&["rev-parse", "HEAD"], "")
    };
    // the line as it is printed, from `git` on; the commits it lists
    let found = |line: &str| -> Vec<String> {
        let line = &line[line.find("git log ").unwrap()..];
        let out = if cfg!(windows) {
            let pattern = line.split('\'').nth(1).unwrap();
            git(&["log", "--grep", pattern], "")
        } else {
            let out = Command::new("sh").args(["-c", line]).current_dir(&p.root).output().unwrap();
            assert!(out.status.success(), "{line}: {}", text(&out.stderr));
            text(&out.stdout)
        };
        out.lines().filter_map(|l| l.strip_prefix("commit ")).map(str::to_string).collect()
    };
    git(&["add", "-A"], "");
    commit("miniblog");

    set_commit(&p, "k1b1", "likes: a like\n\nIt is one row.");
    let (leaf, parent) = (p.id("k1b1"), p.id("k1b0"));
    let own = search_of(&p, "k1b1").unwrap();
    assert_eq!(own, format!("git log --grep '^Task: {leaf}$'"));
    assert_eq!(found(&own), Vec::<String>::new(), "nothing is committed yet");

    p.says("one", &["task", "take", "k1b0"], 0);
    let out = p.agent("one", &["task", "finish", "--changed", "built as planned"]);
    let message = messages(&text(&out.stdout)).remove(0);
    assert!(message.ends_with(&format!("\n\nTask: {leaf}")), "{message}");
    // what the agent's program adds after it, on the next line and in a paragraph of its own
    let first = commit(&format!("{message}\nCo-Authored-By: An Agent <agent@example.invalid>\n"));
    let second = commit(&format!("{message}\n\nCo-Authored-By: An Agent <agent@example.invalid>\n"));
    // a longer id that starts the same, and one that only names it
    commit(&format!("another\n\nTask: {leaf}q"));
    commit(&format!("a word of it\n\nSee Task: {leaf} for why."));
    assert_eq!(found(&own), [second, first]);

    // a leaf with no `commit` is in the commit of the task above it that has one, and the line names that task
    let above = search_of(&p, "k1b2").unwrap();
    assert_eq!(above, format!("in the commit of 1.1 Store likes: git log --grep '^Task: {parent}$'"));
    assert_eq!(search_of(&p, "k1b0").unwrap(), format!("git log --grep '^Task: {parent}$'"));
    let out = p.agent("one", &["task", "finish", "k1b0", "--changed", "built as planned"]);
    let third = commit(&messages(&text(&out.stdout))[0]);
    assert_eq!(found(&above), [third]);

    // no commit point on it or above it: no line
    assert_eq!(search_of(&p, "k1c1"), None);
    assert_eq!(search_of(&p, "k1a0"), None);
}

#[test]
fn finish_of_a_held_parent_finishes_what_is_left_under_it() {
    let p = planned(scratch("finish-parent"));
    let extra = p.added(
        "k1b0",
        "Forget a like",
        &[
            "--creates",
            "blog/store/likes.py::forget_like",
            "--node-kind",
            "function",
            "--description",
            "take one like of one user back",
        ],
    );
    p.set_check("k1b0", "echo parent>>runs.txt&& echo 2 passed");
    p.set_check("k1b2", "echo save>>runs.txt");
    p.set_check("k1b3", "echo count>>runs.txt");
    p.says("one", &["task", "take", "k1b0"], 0);
    p.finishes("one", &[]);
    p.says("one", &["task", "next"], 0);
    // by a name that does not hold it
    let refused = p.refuses("two", &["task", "finish", "k1b0", "--changed", "x"]);
    assert!(refused.contains("1.1 (k1b0): claude-B holds it"), "{refused}");
    assert_eq!(runs(&p, "runs.txt"), 0, "a refused command runs no check");

    let said = p.says(
        "one",
        &[
            "task",
            "finish",
            "k1b0",
            "--changed",
            "the rest of the store",
        ],
        0,
    );
    golden("task-finish-parent.txt", &said.replace(&extra, "xtra"));
    for leaf in ["k1b2", "k1b3", extra.as_str()] {
        assert_eq!(state_of(&p, leaf), "done", "{leaf}");
        assert!(log_of(&p, leaf).contains(r#""changed":"the rest of the store""#));
    }
    assert_eq!(
        std::fs::read_to_string(p.root.join("runs.txt"))
            .unwrap()
            .replace('\r', ""),
        "save\ncount\nparent\n",
        "each leaf's check, then the parent's, each once"
    );
    assert_eq!(claim_of(&p, "k1b0"), None);
}

#[test]
fn a_draft_under_a_held_parent_keeps_it_open() {
    let p = planned(scratch("finish-draft"));
    let draft = p.added("k1b0", "later", &[]);
    p.set_check("k1b0", "echo parent>>runs.txt");
    p.says("one", &["task", "take", "k1b0"], 0);
    let said = p.says(
        "one",
        &["task", "finish", "k1b0", "--changed", "the store"],
        0,
    );
    assert!(
        said.contains("not finished:") && said.contains("is a draft: it is not split yet"),
        "{said}"
    );
    assert!(said.contains("1.1 Store likes: 1 leaf left"), "{said}");
    assert!(!said.contains("Store likes is done"), "{said}");
    assert_eq!(state_of(&p, "k1b3"), "done");
    assert_eq!(claim_of(&p, "k1b0"), Some("claude-B".to_string()));
    assert_eq!(runs(&p, "runs.txt"), 0);
    // and again: nothing to finish, said and not refused, nothing written
    let before = tasks::snapshot(&p.root);
    let said = p.says("one", &["task", "finish", "k1b0"], 1);
    assert!(
        said.contains("nothing was finished, and nothing was written")
            && said.contains("is a draft"),
        "{said}"
    );
    assert_eq!(before, tasks::snapshot(&p.root), "{draft}");
}

#[test]
fn a_held_parent_with_nothing_left_open_is_closed_by_finish() {
    for gone in ["drop", "delete"] {
        let p = planned(scratch(&format!("close-after-{gone}")));
        p.set_check("k1b0", "echo parent>>runs.txt");
        p.says("one", &["task", "take", "k1b0"], 0);
        p.finishes("one", &[]);
        p.says("one", &["task", "next"], 0);
        p.finishes("one", &[]);
        match gone {
            "drop" => p.yours_says(&["task", "drop", "k1b3", "no"]),
            _ => p.yours_says(&["task", "delete", "k1b3"]),
        };
        // the line `next` prints, as printed
        let said = p.says("one", &["task", "finish", "k1b0"], 0);
        assert!(
            said.contains("1.1 Store likes is done · check ✓"),
            "{gone}: {said}"
        );
        assert!(
            said.contains("commit now, with this whole message:\n\nlikes: store them\n\nTask: k1b0\n"),
            "{gone}: {said}"
        );
        assert_eq!(
            (runs(&p, "runs.txt"), claim_of(&p, "k1b0")),
            (1, None),
            "{gone}"
        );
    }
}

#[test]
fn finishing_all_of_a_feature_closes_each_level_and_asks_for_your_review() {
    let p = planned(scratch("finish-all"));
    p.set_check("k1a0", "echo likes>>runs.txt");
    p.set_check("k1b0", "echo store>>runs.txt");
    p.says("one", &["task", "take", "k1a0"], 0);
    let said = p.says("one", &["task", "finish", "k1a0", "--changed", "likes"], 0);
    assert_eq!(
        std::fs::read_to_string(p.root.join("runs.txt"))
            .unwrap()
            .replace('\r', ""),
        "store\nlikes\n",
        "the lower parent first"
    );
    let (store, likes) = (
        said.find("1.1 Store likes is done"),
        said.find("1 Add likes is done"),
    );
    assert!(store.is_some() && store < likes, "{said}");
    assert!(said.contains("1.2 Show them is done"), "{said}");
    assert!(
        said.contains("1 Add likes asks for the user's review: say so to them"),
        "{said}"
    );
    assert_eq!(said.matches("asks for the user's review").count(), 1, "{said}");
    assert!(
        said.contains("it reads") || said.matches(" reads ").count() == 0,
        "{said}"
    );
    assert_eq!(claim_of(&p, "k1a0"), None);
}

#[test]
fn hand_back_with_no_id_leaves_the_parent_held_and_says_how_to_let_it_go() {
    let p = planned(scratch("hand-back"));
    p.says("one", &["task", "take", "k1b0"], 0);
    let refused = p.refuses("one", &["task", "hand-back", "--why", "out-of-context"]);
    assert!(
        refused.contains("say where the next one goes on"),
        "{refused}"
    );
    let said = p.says(
        "one",
        &[
            "task",
            "hand-back",
            "--why",
            "out-of-context",
            "--next",
            "write the \"id\" field",
            "--tried",
            "a tuple",
            "--watch-out",
            "the post model",
        ],
        0,
    );
    golden("task-hand-back.txt", &said);
    assert_eq!(state_of(&p, "k1b1"), "todo");
    assert_eq!(claim_of(&p, "k1b0"), Some("claude-B".to_string()));
    let log = log_of(&p, "k1b1");
    assert!(
        log.contains(r#""why":"out-of-context","next":"write the \"id\" field","tried":"a tuple""#),
        "{log}"
    );

    // `next` gives it again, before the others, with HANDOFF first
    let again = p.says("one", &["task", "next"], 0);
    assert!(
        again.contains("1.1.1") && again.contains("HANDOFF"),
        "{again}"
    );
    let show = p.ok(&["task", "show", "k1b1"]);
    assert!(
        show.contains("HANDOFF"),
        "still there after it was started: {show}"
    );
    // another name's note does not take it away; the holder's first one does
    p.says("two", &["task", "note", "seen", "--on", "k1b1"], 0);
    assert!(p.ok(&["task", "show", "k1b1"]).contains("HANDOFF"));
    p.says("one", &["task", "note", "read it"], 0);
    assert!(!p.ok(&["task", "show", "k1b1"]).contains("HANDOFF"));

    // the claim on the leaf itself goes with it
    let q = planned(scratch("hand-back-leaf"));
    q.says("one", &["task", "next"], 0);
    let said = q.says(
        "one",
        &["task", "hand-back", "--why", "stopped", "--next", "on"],
        0,
    );
    assert!(
        said.contains("you hold 1.1.1 Like no more") && !said.contains("still"),
        "{said}"
    );
    assert_eq!(claim_of(&q, "k1b1"), None);
    assert!(log_of(&q, "k1b1").contains(r#""how":"hand-back""#));
    // and whoever starts it next reads the note, which goes with their `finish`
    let next = q.says("two", &["task", "next"], 0);
    assert!(next.contains("HANDOFF"), "{next}");
    q.finishes("two", &[]);
    assert!(!q.ok(&["task", "show", "k1b1"]).contains("HANDOFF"));
}

#[test]
fn a_leaf_handed_back_as_waiting_comes_after_the_others() {
    let p = planned(scratch("waiting"));
    p.says("one", &["task", "take", "k1b0"], 0);
    p.finishes("one", &[]);
    p.says("one", &["task", "next"], 0);
    assert_eq!(state_of(&p, "k1b2"), "doing");
    let said = p.says("one", &["task", "hand-back", "--why", "waiting"], 0);
    assert!(
        said.contains("you still hold 1.1 Store likes · `vnoc task next`"),
        "{said}"
    );
    let next = p.says("one", &["task", "next"], 0);
    assert_eq!(state_of(&p, "k1b3"), "doing", "{next}");
    p.finishes("one", &[]);
    let next = p.says("one", &["task", "next"], 0);
    assert_eq!(state_of(&p, "k1b2"), "doing");
    assert!(
        next.find("HANDOFF") < next.find("WRITE") && next.contains("HANDOFF"),
        "{next}"
    );
}

#[test]
fn hand_back_of_a_parent_lets_go_of_all_of_it() {
    let p = planned(scratch("hand-back-parent"));
    p.says("one", &["task", "take", "k1b0"], 0);
    let said = p.says(
        "one",
        &[
            "task",
            "hand-back",
            "k1b0",
            "--why",
            "out-of-time",
            "--next",
            "go on",
        ],
        0,
    );
    assert!(
        said.contains("handed back 1.1.1") && said.contains("you hold 1.1 Store likes no more"),
        "{said}"
    );
    assert_eq!(
        (claim_of(&p, "k1b0"), state_of(&p, "k1b1")),
        (None, "todo".to_string())
    );
    let next = p.says("two", &["task", "next"], 0);
    assert!(
        next.contains("HANDOFF") && state_of(&p, "k1b1") == "doing",
        "{next}"
    );

    // none started: the note is on the parent
    let q = planned(scratch("hand-back-none"));
    q.says("one", &["task", "take", "k1b0"], 0);
    q.finishes("one", &[]);
    let said = q.says(
        "one",
        &[
            "task",
            "hand-back",
            "k1b0",
            "--why",
            "stopped",
            "--next",
            "count",
        ],
        0,
    );
    assert!(said.contains("the note is on 1.1 Store likes"), "{said}");
    assert!(log_of(&q, "k1b0").contains(r#""next":"count""#));
    assert!(q.ok(&["task", "show", "k1b0"]).contains("HANDOFF"));
    let refused = q.refuses(
        "one",
        &[
            "task",
            "hand-back",
            "k1b0",
            "--why",
            "stopped",
            "--next",
            "x",
        ],
    );
    assert!(refused.contains("nobody holds"), "{refused}");
}

#[test]
fn too_big_is_only_for_a_leaf_and_makes_it_a_draft() {
    let p = planned(scratch("too-big"));
    p.says("one", &["task", "take", "k1b0"], 0);
    let refused = p.refuses(
        "one",
        &[
            "task",
            "hand-back",
            "k1b0",
            "--why",
            "too-big",
            "--next",
            "split",
        ],
    );
    assert!(refused.contains("only a leaf"), "{refused}");
    let said = p.says(
        "one",
        &[
            "task",
            "hand-back",
            "--why",
            "too-big",
            "--next",
            "split the model",
        ],
        0,
    );
    assert!(
        said.contains("a draft again")
            && said.contains("`vnoc task plan --under k1b1 --file <file>`"),
        "{said}"
    );
    assert_eq!(state_of(&p, "k1b1"), "draft");
    let file = file_of(&p, "k1b1");
    assert!(
        file.contains("about") && !file.contains("creates") && !file.contains("reads"),
        "{file}"
    );
    let log = log_of(&p, "k1b1");
    assert!(
        log.contains(r#""from":"doing","to":"draft""#) && count_of(&p, "k1b1", "touch") == 2,
        "{log}"
    );
    // `next` does not give it, and what reads what it was to create waits for it
    let next = p.says("one", &["task", "next"], 1);
    assert!(
        next.contains("is a draft") && next.contains("waits for 1.1.1"),
        "{next}"
    );
}

#[test]
fn a_leaf_that_waited_is_ready_after_the_finish_and_one_taken_early_says_so() {
    let p = planned(scratch("waited"));
    p.says("one", &["task", "take", "k1a0"], 0);
    p.says("one", &["task", "take", "k1b3"], 0);
    let said = p.finishes("one", &["k1b3"]);
    assert!(
        said.contains("it reads Like, which 1.1.1 has not finished"),
        "{said}"
    );
    assert_eq!(state_of(&p, "k1b3"), "done");
    let ready = p.ok(&["task", "list", "--all", "--state", "ready"]);
    assert!(!ready.contains("k1b2"), "{ready}");
    p.finishes("one", &["k1b1"]);
    let shown = p.ok(&["task", "show", "k1b2"]);
    assert!(shown.contains("reserved"), "ready for its holder: {shown}");
    let next = p.says("one", &["task", "next"], 0);
    assert!(next.contains("WRITE"), "{next}");
}

#[test]
fn a_leaf_handed_back_while_its_check_runs_is_not_finished() {
    let p = planned(scratch("gone"));
    p.says("one", &["task", "take", "k1b0"], 0);
    // the check itself hands the leaf back: it can, as no lock is held while it runs
    let hand_back = format!(
        "\"{}\" --driver \"{}\" task hand-back {} --why stopped --next on --as claude-B",
        env!("CARGO_BIN_EXE_vnoc"),
        driver_path().display(),
        p.id("k1b1"),
    );
    p.set_check("k1b1", &hand_back);
    let refused = p.refuses_after_its_check("one", &["task", "finish", "--changed", "x"]);
    assert!(
        refused.contains("is not started by claude-B any more: it was handed back"),
        "{refused}"
    );
    assert_eq!(state_of(&p, "k1b1"), "todo");
    assert_eq!(count_of(&p, "k1b1", "finish"), 0);
}

#[test]
fn a_parent_that_closes_only_because_of_what_happened_meanwhile_has_its_check_run_too() {
    let p = planned(scratch("meanwhile"));
    for (session, leaf) in [("one", "k1b1"), ("two", "k1b2"), ("three", "k1b3")] {
        p.says(session, &["task", "take", leaf], 0);
    }
    p.finishes("three", &[]);
    let other = format!(
        "\"{}\" --driver \"{}\" task finish {} --changed theirs --as claude-C",
        env!("CARGO_BIN_EXE_vnoc"),
        driver_path().display(),
        p.id("k1b2"),
    );
    p.set_check("k1b1", &other);
    p.set_check("k1b0", "echo parent>>runs.txt");
    let said = p.finishes("one", &[]);
    assert!(said.contains("1.1 Store likes is done · check ✓"), "{said}");
    assert_eq!(
        (runs(&p, "runs.txt"), count_of(&p, "k1b0", "finish")),
        (1, 1)
    );
}

#[cfg(unix)]
#[test]
fn a_finish_killed_while_its_check_runs_leaves_the_leaf_started() {
    let p = planned(scratch("killed"));
    p.set_check("k1b1", "sleep 60 & echo $! > sleeper; wait");
    p.says("one", &["task", "next"], 0);
    let before = tasks::snapshot(&p.root);
    let mut command = p.command(&["task", "finish", "--changed", "x"]);
    let mut finish = command
        .env("CLAUDECODE", "1")
        .env("CLAUDE_CODE_SESSION_ID", "one")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let written = p.root.join("sleeper");
    let sleeper = (0..600)
        .find_map(|_| {
            std::thread::sleep(std::time::Duration::from_millis(50));
            std::fs::read_to_string(&written)
                .ok()
                .filter(|t| t.ends_with('\n'))
        })
        .expect("the check started")
        .trim()
        .to_string();
    let kill = |signal: &str, pid: &str| {
        Command::new("kill")
            .args([signal, pid])
            .stderr(Stdio::null())
            .status()
            .unwrap()
            .success()
    };
    assert!(kill("-TERM", &finish.id().to_string()));
    let status = finish.wait().unwrap();
    assert!(!status.success(), "{status}");
    let gone = (0..200).any(|_| {
        std::thread::sleep(std::time::Duration::from_millis(20));
        !kill("-0", &sleeper)
    });
    assert!(gone, "what the check started is still running: {sleeper}");
    std::fs::remove_file(written).unwrap();
    assert_eq!(before, tasks::snapshot(&p.root), "nothing was written");
    assert_eq!(state_of(&p, "k1b1"), "doing");
}

#[test]
fn the_line_that_leave_names_runs() {
    let p = planned(scratch("leave"));
    let brief = p.says("one", &["task", "take", "k1b0"], 0);
    assert!(
        brief.contains("vnoc task add \"<title>\" --under k1b0 --changes <node>"),
        "{brief}"
    );
    p.says(
        "one",
        &[
            "task",
            "add",
            "Rank by likes",
            "--under",
            "k1b0",
            "--changes",
            "blog/feed.py::build_feed",
        ],
        0,
    );
}

// ------------------------------------------------------------------------------------------------------------ every flag of an edit is made or refused

/// The words of a line that is offered between backticks, as a shell reads them: `"…"` and `'…'` are one word each, `\'` outside quotes is a quote.
fn shell_words(line: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word: Option<String> = None;
    let mut quote: Option<char> = None;
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match quote {
            Some(q) if c == q => quote = None,
            Some(_) => word.get_or_insert_with(String::new).push(c),
            None if c == '"' || c == '\'' => {
                quote = Some(c);
                word.get_or_insert_with(String::new);
            }
            None if c == '\\' => word.get_or_insert_with(String::new).extend(chars.next()),
            None if c.is_whitespace() => words.extend(word.take()),
            None => word.get_or_insert_with(String::new).push(c),
        }
    }
    words.extend(word);
    words
}

/// The `vnoc` commands a refusal offers, as arguments.
fn lines_offered(said: &str) -> Vec<Vec<String>> {
    said.split('`')
        .skip(1)
        .step_by(2)
        .filter(|line| line.starts_with("vnoc "))
        .map(|line| shell_words(line)[1..].to_vec())
        .collect()
}

fn refs(words: &[String]) -> Vec<&str> {
    words.iter().map(String::as_str).collect()
}

/// Every flag `edit` has, read from the command itself: a flag added later is here with no line of this test.
fn flags_of_edit() -> Vec<(String, bool)> {
    let mut definition = vnoc::cli::Cli::definition();
    definition.build();
    let edit = definition
        .find_subcommand("task")
        .and_then(|task| task.find_subcommand("edit"))
        .unwrap();
    edit.get_arguments()
        .filter(|a| !a.is_global_set())
        .filter_map(|a| Some((a.get_long()?.to_string(), a.get_action().takes_values())))
        .filter(|(long, _)| !["node", "why", "as", "help"].contains(&long.as_str()))
        .collect()
}

#[test]
fn edit_node_with_any_other_flag_is_refused_by_name_for_you_and_for_an_agent_and_writes_nothing() {
    let p = proposing("node-alone");
    let file = scratch("node-alone-file").join("words.md");
    std::fs::write(&file, "words\n").unwrap();
    let file = file.to_string_lossy().into_owned();
    let flags = flags_of_edit();
    assert!(flags.len() >= 16, "{flags:?}");
    let new = "blog/store/likes.py::like_count";
    for (long, takes) in &flags {
        let value = match long.as_str() {
            "title" => "Like a post",
            "description" => "one like of one user on one post",
            "doc" => "plan.md",
            "file" => file.as_str(),
            "always" => "true",
            "at" => "1",
            "check" => "pytest -q",
            "kind" => "bug",
            "due" => "2026-12-20",
            "label" => "area=likes",
            "assigned" => "claude",
            "no-code" => "false",
            "review" => "true",
            "branch" => "likes",
            "reviewer" => "you",
            "touch" => "blog/models/like.py::Like",
            _ => "x",
        };
        let flag = format!("--{long}");
        let mut args = vec!["task", "edit", "k1b3", "--node", new, flag.as_str()];
        if *takes {
            args.push(value);
        }
        if ["file", "always", "at", "remove"].contains(&long.as_str()) {
            args.extend(["--doc", "plan.md"]);
        }
        let said = p.refuses("one", &args);
        assert!(
            said.contains("does nothing else: ") && said.contains(&format!("`{flag}`")),
            "{flag}: {said}"
        );
        let mut yours = args.clone();
        yours.extend(["--as", "you"]);
        let before = tasks::snapshot(&p.root);
        let out = p.run(&yours);
        assert_eq!(code(&out), 2, "{flag}: {}", text(&out.stdout));
        assert!(
            p.said(&out).contains(&format!("`{flag}`")),
            "{flag}: {}",
            p.said(&out)
        );
        assert_eq!(before, tasks::snapshot(&p.root), "{flag} wrote");
    }
    // `--why`, `--as` and `--json` go with it
    let out = p.run(&[
        "task",
        "edit",
        "k1b3",
        "--node",
        new,
        "--why",
        "it counts",
        "--as",
        "you",
        "--json",
    ]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
}

#[test]
fn the_two_commands_a_refused_node_offers_run_as_printed_for_you_and_for_an_agent() {
    let new = "blog/store/likes.py::like_count";
    for agent in [false, true] {
        let p = proposing(&format!("node-offered-{agent}"));
        let mut args = vec![
            "task",
            "edit",
            "k1b3",
            "--node",
            new,
            "--why",
            "it counts, it doesn't fetch",
            "--title",
            "Count a post's \"likes\" for $0",
            "--check",
            "pytest -q",
            "--label",
            "area=likes",
            "--label",
            "size=small",
        ];
        if !agent {
            args.extend(["--as", "you"]);
        }
        let said = if agent {
            p.refuses("one", &args)
        } else {
            let out = p.run(&args);
            assert_eq!(code(&out), 2, "{}", text(&out.stdout));
            p.said(&out)
        };
        assert!(said.contains("1.1.3: `--node` renames a planned node and does nothing else: `--title`, `--check` and `--label` do not go with it"), "{said}");
        let lines = lines_offered(&said);
        assert_eq!(lines.len(), 2, "{said}");
        for line in &lines {
            if agent {
                p.says("one", &refs(line), 0);
            } else {
                p.ok(&refs(line));
            }
        }
        let file = file_of(&p, "k1b3");
        assert!(
            file.contains("check = \"pytest -q\"") && file.contains("size"),
            "{file}"
        );
        if agent {
            let rows = proposals(&p);
            assert!(
                rows.iter()
                    .any(|r| r.contains("renamed") && r.contains("like_count")),
                "{rows:?}"
            );
            assert!(
                rows.iter().any(|r| r.contains("Count a post's")),
                "{rows:?}"
            );
        } else {
            assert!(file.contains(new), "{file}");
            assert!(file.contains("Count a post's"), "{file}");
        }
    }
}

#[test]
fn a_half_of_a_refused_node_that_would_be_refused_too_says_why_and_is_not_offered() {
    let p = proposing("node-half");
    // a date is yours: the rest would be refused, so only the name's command is offered
    let said = p.refuses(
        "one",
        &[
            "task",
            "edit",
            "k1b3",
            "--node",
            "blog/store/likes.py::like_count",
            "--due",
            "2026-12-20",
        ],
    );
    assert!(
        said.contains("refused: 2 reasons") && said.contains("a date is the user's"),
        "{said}"
    );
    let lines = lines_offered(&said);
    assert!(
        lines.iter().any(|l| l.contains(&"--node".to_string())),
        "{said}"
    );
    assert!(
        !said.contains("one command for the name, and one for the rest"),
        "{said}"
    );
    p.says("one", &refs(&lines[0]), 0);
}

#[test]
fn edit_touch_with_no_why_is_refused_and_the_line_it_offers_runs() {
    let p = proposing("lone-touch");
    let said = p.refuses(
        "one",
        &[
            "task",
            "edit",
            "k1b3",
            "--touch",
            "blog/models/like.py::Like",
        ],
    );
    assert!(
        said.contains("with no `--why` nothing is done with it"),
        "{said}"
    );
    let lines = lines_offered(&said);
    p.says("one", &refs(&lines[0]), 0);
}

#[test]
fn send_back_on_an_approved_task_with_a_proposal_names_the_no_of_the_proposal() {
    let p = proposing("send-back-no");
    p.says(
        "one",
        &["task", "edit", "k1b1", "--title", "Like a post"],
        0,
    );
    let out = p.run(&["task", "send-back", "k1b1", "no", "--as", "you"]);
    assert_eq!(code(&out), 2);
    let said = p.said(&out);
    assert!(
        said.contains("say no to what was proposed: `vnoc task answer k1b1 no --why \"…\"`"),
        "{said}"
    );
    assert!(!said.contains("call it off"), "{said}");
    // two wait: each no says which
    p.says(
        "one",
        &[
            "task",
            "edit",
            "k1b1",
            "--node",
            "blog/models/like.py::Liked",
        ],
        0,
    );
    let out = p.run(&["task", "send-back", "k1b1", "no", "--as", "you"]);
    let said = p.said(&out);
    assert!(
        said.contains("--of replanned`") && said.contains("--of renamed`"),
        "{said}"
    );
    for line in lines_offered(&said) {
        let mut args = refs(&line);
        args.extend(["--as", "you"]);
        p.ok(&args);
    }
    assert!(proposals(&p).is_empty());
}

#[test]
fn a_move_under_a_task_that_writes_is_refused_under_that_tasks_name() {
    let p = proposing("move-under-leaf");
    let out = p.run(&["task", "move", "k1c2", "--under", "k1b1", "--as", "you"]);
    assert_eq!(code(&out), 2);
    let said = p.said(&out);
    assert!(said.contains("1. 1.1.1: is a leaf"), "{said}");
}

// ------------------------------------------------------------------------------------------------------------ path: from a task to a task or a node

/// The steps of a `path --json` answer: which way, and which task.
fn steps_of(answer: &Value) -> Vec<(String, String)> {
    answer["steps"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| {
            let word = |key: &str| s[key].as_str().unwrap().to_string();
            (word("go"), word("id"))
        })
        .collect()
}

fn walk(steps: &[(&str, &str)]) -> Vec<(String, String)> {
    steps
        .iter()
        .map(|(go, id)| (go.to_string(), id.to_string()))
        .collect()
}

/// The lines under the path: what is true at its end.
fn end_of(p: &Project, from: &str, node: &str) -> String {
    let said = p.ok(&["task", "path", from, "--to", node]);
    said.rsplit_once("\n\n")
        .map_or(said.clone(), |(_, end)| end.to_string())
}

#[test]
fn a_path_to_a_task_is_up_to_the_lowest_task_above_both_and_down() {
    let p = shared();
    golden(
        "task-path.txt",
        &p.ok(&["task", "path", "k1c1", "--to", "k1b2"]),
    );
    golden_json(
        "task-path.json",
        &p.json(&["task", "path", "k1c1", "--to", "k1b2"]),
    );
    let path = |from: &str, to: &str| p.json(&["task", "path", from, "--to", to]);

    let sibling = path("k1b1", "k1b2");
    assert_eq!(
        steps_of(&sibling),
        walk(&[("here", "k1b1"), ("up", "k1b0"), ("down", "k1b2")])
    );
    assert_eq!(sibling["above_both"], "k1b0");

    let itself = path("k1b1", "k1b1");
    assert_eq!(steps_of(&itself), walk(&[("here", "k1b1")]));
    let said = p.ok(&["task", "path", "k1b1", "--to", "k1b1"]);
    assert!(!said.contains("above both"), "{said}");

    let above = path("k1b1", "k1a0");
    assert_eq!(
        steps_of(&above),
        walk(&[("here", "k1b1"), ("up", "k1b0"), ("up", "k1a0")])
    );
    assert_eq!(above["above_both"], "k1a0");

    let under = path("k1a0", "k1b1");
    assert_eq!(
        steps_of(&under),
        walk(&[("here", "k1a0"), ("down", "k1b0"), ("down", "k1b1")])
    );
    assert_eq!(under["above_both"], "k1a0");
}

#[test]
fn two_tasks_with_no_task_above_both_say_so() {
    let p = planned(scratch("path-apart"));
    let value = p.json(&[
        "task",
        "add",
        "Other work",
        "--description",
        "nothing to do with the blog",
        "--as",
        "you",
    ]);
    let other = value["answer"]["tasks"][0]["id"].as_str().unwrap();
    let said = p.ok(&["task", "path", "k1b1", "--to", other]);
    assert!(said.contains("\nno task is above both\n"), "{said}");
    assert!(!said.contains("the lowest task above both"), "{said}");
    let answer = p.json(&["task", "path", "k1b1", "--to", other]);
    assert_eq!(answer["above_both"], Value::Null);
    assert_eq!(
        steps_of(&answer),
        walk(&[
            ("here", "k1b1"),
            ("up", "k1b0"),
            ("up", "k1a0"),
            ("up", "m0a1"),
            ("apart", other)
        ])
    );
}

#[test]
fn a_path_to_a_node_ends_with_what_is_true_of_it_and_the_line_it_offers_runs() {
    let p = shared();
    golden(
        "task-path-node.txt",
        &p.ok(&[
            "task",
            "path",
            "k1c1",
            "--to",
            "blog/store/likes.py::count_likes",
        ]),
    );

    // in the code, and nobody writes it: here, and no path
    let here = p.ok(&["task", "path", "k1c1", "--to", "blog/store/base.py::Store"]);
    assert!(
        here.starts_with("blog/store/base.py::Store is here: `vnoc show "),
        "{here}"
    );
    assert!(here.ends_with("No task writes it.\n"), "{here}");
    let folder = p.ok(&["task", "path", "k1c1", "--to", "blog"]);
    assert!(
        folder.starts_with("blog is here: `vnoc show blog`"),
        "{folder}"
    );
    for said in [&here, &folder] {
        for line in lines_offered(said) {
            p.ok(&refs(&line));
        }
        assert_eq!(lines_offered(said).len(), 1, "{said}");
    }

    // nobody plans it
    let nobody = end_of(&p, "k1c1", "blog/store/likes.py::unlike");
    assert!(nobody.contains("nobody plans it"), "{nobody}");
    let answer = p.json(&["task", "path", "k1c1", "--to", "blog/nothing.py"]);
    assert_eq!(answer["steps"], serde_json::json!([]));
    assert_eq!(answer["end"]["stands"], "nowhere");

    // a method of a class that a leaf makes: nobody plans the method
    let inner = p.ok(&[
        "task",
        "path",
        "k1c1",
        "--to",
        "blog/models/like.py::Like.liked_by",
    ]);
    assert!(
        inner.contains("nobody plans it")
            && inner.contains("blog/models/like.py::Like, which 1.1.1 creates."),
        "{inner}"
    );

    // the task asked from is the one that makes it
    let own = end_of(&p, "k1b2", "blog/store/likes.py::save_like");
    assert!(own.contains("You are the task that creates it"), "{own}");

    // several tasks change one node: each with its state, and no path
    let several = p.ok(&["task", "path", "k1b1", "--to", "blog/feed.py::rank_posts"]);
    assert!(
        several.contains("1.2.2") && several.contains("not approved yet"),
        "{several}"
    );
    assert!(!several.contains('↑'), "no path: {several}");
}

#[test]
fn a_node_two_tasks_write_is_reached_by_the_one_that_creates_it_and_a_finished_one_says_so() {
    let p = planned(scratch("path-node"));
    let again = p.added(
        "k1c0",
        "Say no twice",
        &[
            "--changes",
            "blog/store/likes.py::save_like",
            "--description",
            "say no twice",
        ],
    );
    let answer = p.json(&[
        "task",
        "path",
        "k1c1",
        "--to",
        "blog/store/likes.py::save_like",
    ]);
    assert_eq!(answer["end"]["task"], "k1b2");
    assert_ne!(answer["end"]["task"], again.as_str());
    assert_eq!(answer["end"]["stands"], "planned");

    p.finish_by_hand("k1b2");
    let said = end_of(&p, "k1c1", "blog/store/likes.py::save_like");
    assert!(said.contains("not in this checkout"), "{said}");
    let answer = p.json(&[
        "task",
        "path",
        "k1c1",
        "--to",
        "blog/store/likes.py::save_like",
    ]);
    assert_eq!(answer["end"]["stands"], "finished");
}

#[test]
fn a_dropped_task_is_at_the_end_of_a_path_only_when_it_is_named_by_its_id() {
    let p = planned(scratch("path-dropped"));
    p.ok(&["task", "drop", "k1b2", "not wanted", "--as", "you"]);
    let said = p.ok(&[
        "task",
        "path",
        "k1c1",
        "--to",
        "blog/store/likes.py::save_like",
    ]);
    assert_eq!(
        said,
        "blog/store/likes.py::save_like is not in the code V-NOC reads, and nobody plans it any more: 1.1.2 was to create it, and is dropped. No path is drawn. You wait for 1.1.2.\n"
    );
    let by_id = p.ok(&["task", "path", "k1c1", "--to", "k1b2"]);
    assert!(by_id.contains("+ save_like    dropped"), "{by_id}");
}

#[test]
fn a_path_to_nothing_is_refused_with_what_is_near() {
    let p = shared();
    let refused = |args: &[&str]| {
        let before = tasks::snapshot(&p.root);
        let out = p.run(args);
        assert_eq!(code(&out), 2, "{args:?}: {}", text(&out.stdout));
        assert!(out.stdout.is_empty(), "{args:?}: {}", text(&out.stdout));
        assert_eq!(before, tasks::snapshot(&p.root), "{args:?} wrote");
        p.said(&out)
    };
    let near = refused(&["task", "path", "k1c1", "--to", "rank_posts"]);
    assert!(near.contains("blog/feed.py::rank_posts"), "{near}");
    let start = refused(&["task", "path", "k1c1", "--to", "zzzz"]);
    assert!(start.contains("zzzz"), "{start}");
    let bad = refused(&["task", "path", "k1c1", "--to", "blog/a.py::"]);
    assert!(bad.contains("`--to blog/a.py::`"), "{bad}");
    let from = refused(&["task", "path", "zzzz", "--to", "k1b2"]);
    assert!(from.contains("zzzz"), "{from}");
}

#[test]
fn a_path_writes_nothing_not_even_a_sessions_name() {
    let p = planned(scratch("path-writes"));
    let before = tasks::snapshot(&p.root);
    for to in ["k1b2", "blog/store/likes.py::save_like", "blog/nothing.py"] {
        p.ok(&["task", "path", "k1c1", "--to", to]);
        p.says("never-seen", &["task", "path", "k1c1", "--to", to], 0);
        p.says(
            "never-seen",
            &["task", "path", "k1c1", "--to", to, "--json"],
            0,
        );
    }
    assert!(
        before == tasks::snapshot(&p.root),
        "a path wrote in the store"
    );
}

// ================================================================================================= L1, commit 7: a number is not an id; an edit and its touches

/// The numbers of the fixture's likes plan, as the tests below type them.
fn numbers_of_likes(p: &Project) {
    let all = rows(p);
    for (id, number) in [("k1a0", "1"), ("k1b0", "1.1"), ("k1b1", "1.1.1"), ("k1b2", "1.1.2")] {
        assert!(all.iter().any(|(i, n, _)| i == id && n == number), "{id} is {number}: {all:?}");
    }
}

#[test]
fn a_tasks_number_is_no_id_every_command_refuses_it_with_the_id_and_writes_nothing() {
    let p = project("number");
    numbers_of_likes(&p);
    // a plan file, for `plan --under` and `--replace`
    let file = p.root.join("more.toml");
    std::fs::write(&file, "[[task]]\nkey = \"x\"\ntitle = \"x\"\n").unwrap();
    let file = file.to_str().unwrap();
    const LIKES: &str = "1 is a number, and numbers move: Add likes is `k1a0`";
    const STORE: &str = "1.1 is a number, and numbers move: Store likes is `k1b0`";
    const SAVE: &str = "1.1.2 is a number, and numbers move: save_like is `k1b2`";
    const LIKE: &str = "1.1.1 is a number, and numbers move: Like is `k1b1`";
    // every place where a command takes an id: what was typed, what it says, and whether the command takes `--as`
    let cases: &[(&[&str], &str, bool)] = &[
        (&["show", "1"], LIKES, false),
        (&["list", "1"], LIKES, false),
        (&["outline", "1.1"], STORE, false),
        (&["path", "1", "--to", "k1b2"], LIKES, false),
        (&["path", "k1b2", "--to", "1"], LIKES, false),
        (&["path", "k1b2", "--to", "1.1.2"], SAVE, false),
        (&["export", "1"], LIKES, false),
        (&["next", "1"], LIKES, true),
        (&["take", "1"], LIKES, true),
        (&["note", "words", "--on", "1"], LIKES, true),
        (&["finish", "1", "--changed", "x"], LIKES, true),
        (&["hand-back", "1", "--next", "x"], LIKES, true),
        (&["approve", "1"], LIKES, true),
        (&["approve", "f2w0", "--without", "1"], LIKES, true),
        (&["send-back", "1", "again"], LIKES, true),
        (&["answer", "1", "yes"], LIKES, true),
        (&["drop", "1", "no"], LIKES, true),
        (&["delete", "1"], LIKES, true),
        (&["edit", "1", "--title", "x"], LIKES, true),
        (&["move", "1", "--under", "k1b0"], LIKES, true),
        (&["move", "k1b2", "--under", "1"], LIKES, true),
        (&["move", "k1b2", "--before", "1.1.1"], LIKE, true),
        (&["move", "k1b2", "--after", "1.1.1"], LIKE, true),
        (&["need", "1", "--on", "k1b2", "--why", "x"], LIKES, true),
        (&["need", "k1b2", "--on", "1", "--why", "x"], LIKES, true),
        (&["add", "a badge", "--under", "1"], LIKES, true),
        (&["plan", "--file", file, "--under", "1"], LIKES, true),
        (&["plan", "--file", file, "--replace", "1"], LIKES, true),
    ];
    for (args, said, takes_as) in cases {
        let mut all = vec!["task"];
        all.extend(args.iter().copied());
        if *takes_as {
            all.extend(["--as", "you"]);
        }
        let before = tasks::snapshot(&p.root);
        let out = p.run(&all);
        assert_eq!(code(&out), 2, "{args:?}: {}{}", text(&out.stdout), p.said(&out));
        assert!(p.said(&out).contains(said), "{args:?}: {}", p.said(&out));
        assert!(before == tasks::snapshot(&p.root), "{args:?} wrote");
    }
    // as data
    let out = p.run(&["task", "show", "1", "--json"]);
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["error"]["why"], "number", "{value}");
    assert!(p.stable(value["error"]["message"].as_str().unwrap()).contains(LIKES), "{value}");
    // the exact id is that task, and a start of an id is still enough
    assert_eq!(p.json(&["task", "show", "k1a0"])["head"]["id"], "k1a0");
    // a number no task has is no task, as before
    let out = p.run(&["task", "show", "9.9"]);
    assert_eq!(code(&out), 2);
    assert!(p.said(&out).contains("no task 9.9"), "{}", p.said(&out));
}

/// A plan of one task more, by an agent, that reads what `count` creates: it is proposed.
const BADGES: &str = "[[task]]\nkey = \"badges\"\nunder = \"TOP\"\ntitle = \"Badges\"\n[[task]]\nkey = \"badge\"\nunder = \"badges\"\nchanges = \"blog/feed.py::build_feed\"\ndescription = \"a badge for the posts with the most likes\"\n[[task.reads]]\nnode = \"blog/store/likes.py::count_likes\"\nwhy = \"how many likes a post has\"\n";

/// A project where `rank` (k1c2) reads what `count` (k1b3) creates, and `count` is dropped; with a proposed plan that reads it too (`b4dg` its leaf).
fn creator_dropped(name: &str) -> Project {
    let mut p = project(name);
    let out = p.plan_body(BADGES, By::Agent("session-b"), &["--json"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    for (key, id) in ids_of(&p, &out) {
        let stable = match key.as_str() {
            "badges" => "b4d0",
            _ => "b4dg",
        };
        p.ids.push((stable.to_string(), id));
    }
    yours_ok(&p, &["task", "drop", "k1b3", "not needed"]);
    p
}

#[test]
fn a_dropped_creator_does_not_stop_an_edit_of_what_did_not_change() {
    let p = creator_dropped("edit-dropped");
    tasks::set_name(&p.root, "holder", "claude-H");
    tasks::set_claim(&p.root, &p.id("k1c0"), "claude-H");
    yours_ok(&p, &["task", "edit", "k1c2", "--due", "2026-12-20"]);
    yours_ok(&p, &["task", "edit", "k1c2", "--description", "rank by likes, the newest first"]);
    // an agent's new words are a proposal, and your yes makes them
    let said = p.says("holder", &["task", "edit", "k1c2", "--title", "Rank"], 0);
    assert!(said.contains("proposed"), "{said}");
    p.yours_says(&["task", "answer", "k1c2", "yes"]);
    // beside it: a task added, the task moved, and the proposed reader approved
    yours_ok(&p, &["task", "add", "a footer", "--under", "k1c0", "--changes", "blog/api/app.py::create_app"]);
    yours_ok(&p, &["task", "move", "k1c2", "--before", "k1c1"]);
    yours_ok(&p, &["task", "approve", "b4d0"]);
    // a touch that changes is checked as today
    let out = yours(&p, &["task", "edit", "k1c2", "--why", "the counts", "--touch", "blog/store/likes.py::count_likes"], By::You);
    assert_eq!(code(&out), 2);
    assert!(p.said(&out).contains("which is not a draft"), "{}", p.said(&out));
}

#[test]
fn a_node_that_left_the_code_does_not_stop_an_edit_of_what_did_not_change() {
    let p = project("edit-gone");
    tasks::set_name(&p.root, "holder", "claude-H");
    tasks::set_claim(&p.root, &p.id("k1c0"), "claude-H");
    // `rank` changes `rank_posts`, `like` reads `Post`: both leave the code, and `like`'s own node is written
    std::fs::write(p.root.join("blog/feed.py"), "def build_feed():\n    return []\n").unwrap();
    std::fs::write(p.root.join("blog/models/post.py"), "").unwrap();
    std::fs::write(
        p.root.join("blog/models/like.py"),
        "class Like:\n    def __init__(self, user_id, post_id):\n        self.user_id = user_id\n",
    )
    .unwrap();
    for id in ["k1c2", "k1b1"] {
        yours_ok(&p, &["task", "edit", id, "--due", "2026-12-20"]);
        yours_ok(&p, &["task", "edit", id, "--description", "the words that are new"]);
    }
    let said = p.says("holder", &["task", "edit", "k1c2", "--title", "Rank"], 0);
    assert!(said.contains("proposed"), "{said}");
    p.yours_says(&["task", "answer", "k1c2", "yes"]);
    yours_ok(&p, &["task", "move", "k1c2", "--before", "k1c1"]);
    yours_ok(&p, &["task", "add", "a footer", "--under", "k1c0", "--changes", "blog/api/app.py::create_app"]);
    // a new touch on what is not there is refused, as before
    let out = yours(&p, &["task", "add", "rank again", "--under", "k1c0", "--changes", "blog/feed.py::rank_posts"], By::You);
    assert_eq!(code(&out), 2);
    assert!(p.said(&out).contains("is not in the code"), "{}", p.said(&out));
}

#[test]
fn a_node_whose_creator_was_dropped_is_said_the_same_by_the_brief_and_by_path() {
    let p = creator_dropped("dropped-words");
    let words = "nobody plans it any more: 1.1.3 was to create it, and is dropped";
    let brief = p.ok(&["task", "show", "k1c2"]);
    assert!(brief.contains(words), "{brief}");
    let data = p.json(&["task", "show", "k1c2"]);
    let context = &data["context"][0];
    assert_eq!(context["whereabouts"], "dropped", "{data}");
    assert_eq!(context["by"], "1.1.3", "{data}");
    assert_eq!(context["says"], words, "{data}");
    let path = p.ok(&["task", "path", "k1c2", "--to", "blog/store/likes.py::count_likes"]);
    assert!(path.contains(words), "{path}");
    let data = p.json(&["task", "path", "k1c2", "--to", "blog/store/likes.py::count_likes"]);
    assert_eq!(data["end"]["stands"], "dropped", "{data}");
    assert_eq!(data["end"]["says"], words, "{data}");
    // what waits still waits, and says on whom
    let brief = p.ok(&["task", "show", "k1c2"]);
    assert!(brief.contains("WAITS FOR") && brief.contains("(dropped, nobody has it)"), "{brief}");
}

#[test]
fn add_with_a_node_kind_and_nothing_to_create_is_refused_by_name() {
    let p = project("node-kind");
    let before = tasks::snapshot(&p.root);
    for extra in [&["--changes", "blog/feed.py::rank_posts"][..], &[]] {
        let mut args = vec!["task", "add", "a badge", "--under", "k1c0", "--node-kind", "class"];
        args.extend(extra);
        let out = yours(&p, &args, By::You);
        assert_eq!(code(&out), 2, "{args:?}: {}", text(&out.stdout));
        assert!(p.said(&out).contains("`--node-kind`") && p.said(&out).contains("`--creates"), "{}", p.said(&out));
        assert!(before == tasks::snapshot(&p.root), "{args:?} wrote");
    }
}

// ------------------------------------------------------------------------------------------------- L1, commit 7: the brief's parts, PATH, BESIDE, the sizes

/// The parts of one task's brief add up to its size: in the text, in `--json` and in `--size`.
fn adds_up(p: &Project, id: &str) {
    let text = p.ok(&["task", "show", id]);
    let brief = p.json(&["task", "show", id]);
    let (body, size) = text.trim_end().rsplit_once('\n').unwrap();
    let parts = brief["parts"].as_array().unwrap();
    let mut total = 0;
    let mut words = Vec::new();
    for part in parts {
        let lines = part["lines"].as_array().unwrap();
        let chars: u64 = lines
            .iter()
            .map(|l| {
                let chars = l["text"].as_str().unwrap().chars().count() as u64 + 1;
                assert_eq!((l["chars"].as_u64(), l["size"].as_u64()), (Some(chars), Some(chars.div_ceil(4))), "{l}");
                assert!(l["source"]["kind"].is_string() && !l["source"]["name"].as_str().unwrap().is_empty(), "{l}");
                chars
            })
            .sum();
        assert_eq!(part["size"].as_u64(), Some(chars.div_ceil(4)), "{id}: {part}");
        total += chars.div_ceil(4);
        words.push(format!("{} {}", part["part"].as_str().unwrap(), part["size"]));
    }
    assert_eq!(brief["size"].as_u64(), Some(total), "{id}");
    let said = size.replace(',', "");
    assert_eq!(said.split_whitespace().collect::<Vec<_>>().join(" "), format!("size {total} tokens (est.) · {}", words.join(" · ")), "{id}");
    // the text is those lines, in the order head, PATH, the rest of the task, and the parts after it
    let of = |name: &str| -> Vec<&str> {
        parts
            .iter()
            .filter(|part| part["part"] == name)
            .flat_map(|part| part["lines"].as_array().unwrap())
            .map(|l| l["text"].as_str().unwrap())
            .collect()
    };
    let task = of("task");
    let mut expected = vec![task[0]];
    expected.extend(of("path"));
    expected.extend(&task[1..]);
    for name in ["context", "from above", "beside", "more"] {
        expected.extend(of(name));
    }
    assert_eq!(body.split('\n').collect::<Vec<_>>(), expected, "{id}");
    // `--size` is the same numbers, by source
    let sizes = p.json(&["task", "show", id, "--size"]);
    assert_eq!(sizes["size"].as_u64(), Some(total), "{id}");
    for (part, sized) in parts.iter().zip(sizes["parts"].as_array().unwrap()) {
        assert_eq!((&part["part"], &part["size"]), (&sized["part"], &sized["size"]), "{id}");
        let lines: u64 = part["lines"].as_array().unwrap().iter().map(|l| l["chars"].as_u64().unwrap()).sum();
        let sources: u64 = sized["sources"].as_array().unwrap().iter().map(|s| s["chars"].as_u64().unwrap()).sum();
        assert_eq!(lines, sources, "{id}: {sized}");
    }
}

#[test]
fn the_parts_of_every_brief_of_the_fixture_add_up_to_its_size_in_text_and_in_json() {
    let root = shared();
    let ids: Vec<String> = rows(&root).into_iter().map(|(id, _, _)| id).chain(["m0a1".to_string()]).collect();
    assert!(ids.len() >= 21, "{ids:?}");
    for id in &ids {
        adds_up(&root, id);
    }
}

#[test]
fn a_leaf_under_a_held_parent_has_three_lines_of_path_the_mark_on_it_and_the_other_leaves_only_beside() {
    let p = planned(scratch("brief-held"));
    p.says("one", &["task", "take", "k1b0"], 0);
    let brief = p.ok(&["task", "show", "k1b1"]);
    let lines: Vec<&str> = brief.lines().collect();
    assert_eq!(
        lines[1..4],
        [
            " PATH        Miniblog           a small blog: posts, comments and a feed",
            "             › 1 Add likes      people can like a post, and see how many likes it has",
            "             › 1.1 Store likes  where a like lives, and how it is counted · held by claude-B · 0 of 3 done",
        ]
    );
    assert!(brief.contains("\n BESIDE      1.1.2 + save_like  waiting    1.1.3 + count_likes  waiting\n"), "{brief}");
    // nothing of what the other leaves write or read
    for theirs in ["blog/store/likes.py", "blog/store/base.py", "keep one like", "how many likes a post has", "pytest tests/test_posts.py"] {
        assert!(!brief.contains(theirs), "{theirs}: {brief}");
    }
    let data = p.json(&["task", "show", "k1b1"]);
    let path = data["path"].as_array().unwrap();
    assert_eq!(path.iter().map(|s| s["title"].as_str().unwrap()).collect::<Vec<_>>(), ["Miniblog", "Add likes", "Store likes"]);
    assert_eq!(path[2]["held_by"], "claude-B");
    assert!(path[1].get("held_by").is_none(), "no claim on it: {data}");
    adds_up(&p, "k1b1");
    adds_up(&p, "k1b0");
}

#[test]
fn a_leaf_somebody_else_started_says_so_until_the_new_holder_writes_a_note_on_it() {
    let p = planned(scratch("brief-started"));
    p.says("one", &["task", "take", "k1b0"], 0);
    tasks::fix_times(&p.root);
    const LINE: &str = "claude-B started this 2 h ago and did not finish it: look at what is written before you write";
    let has = |id: &str| p.ok(&["task", "show", id]).contains("started this");
    assert!(!has("k1b1"), "the holder started it itself");
    p.says("two", &["task", "take", "k1b0", "--over"], 0);
    let brief = p.ok(&["task", "show", "k1b1"]);
    assert!(brief.contains(&format!("\n {LINE}\n")), "{brief}");
    let data = p.json(&["task", "show", "k1b1"]);
    assert_eq!((&data["started"]["by"], &data["started"]["at"]), (&serde_json::json!("claude-B"), &serde_json::json!("2026-12-01T09:30:00Z")), "{data}");
    // a leaf the new holder starts has none
    p.says("two", &["task", "take", "k1b3"], 0);
    assert!(!has("k1b3"));
    // another's note does not take it off; the new holder's does
    p.yours_says(&["task", "note", "look at the class", "--on", "k1b1"]);
    assert!(has("k1b1"));
    p.says("two", &["task", "note", "the class is half written", "--on", "k1b1"], 0);
    assert!(!has("k1b1"));
    assert!(p.json(&["task", "show", "k1b1"]).get("started").is_none());

    // handed back and started again, by the same name and by another: nobody else's start is left
    for again in ["one", "two"] {
        let q = planned(scratch(&format!("brief-again-{again}")));
        q.says("one", &["task", "take", "k1b0"], 0);
        q.says("one", &["task", "hand-back", "k1b0", "--why", "stopped", "--next", "the class"], 0);
        q.says(again, &["task", "take", "k1b0"], 0);
        assert_eq!(state_of(&q, "k1b1"), "doing");
        assert!(!q.ok(&["task", "show", "k1b1"]).contains("started this"), "{again}");
    }

    // a leaf taken alone, with no parent held
    let q = planned(scratch("brief-started-leaf"));
    q.says("one", &["task", "take", "k1b1"], 0);
    q.says("two", &["task", "take", "k1b1", "--over"], 0);
    assert!(q.ok(&["task", "show", "k1b1"]).contains("claude-B started this "));
}

#[test]
fn show_size_counts_each_part_by_source_and_says_a_document_that_is_not_there() {
    let p = project("brief-size");
    tasks::patch_task(&p.root, &p.id("k1b3"), |t| format!("{t}\n[[doc]]\npath = \"docs/gone.md\"\nwhy = \"the old counter\"\n"));
    let text = p.ok(&["task", "show", "k1b3", "--size"]);
    let brief = p.json(&["task", "show", "k1b3"]);
    assert!(text.starts_with(" 1.1.3 + count_likes"), "{text}");
    assert!(text.lines().next().unwrap().ends_with(&format!("{} tokens (est.)", brief["size"])), "{text}");
    for words in ["\n   path  ", "Miniblog ", "1 Add likes ", "this task ", "feature 10 (kind)", "blog/models/like.py::Like ", "(Miniblog)", "under 1.1 Store likes ", "\n   more  "] {
        assert!(text.contains(words), "{words}: {text}");
    }
    assert!(text.contains("\n if opened   docs/gone.md not there · docs/style.md +2 (named, not printed)\n"), "{text}");
    let data = p.json(&["task", "show", "k1b3", "--size"]);
    let opened = data["if_opened"].as_array().unwrap();
    assert!(opened.contains(&serde_json::json!({ "name": "docs/gone.md", "size": null })), "{data}");
    assert!(opened.contains(&serde_json::json!({ "name": "docs/style.md", "size": 2 })), "{data}");
    adds_up(&p, "k1b3");
    // it is one way to show a task, not two
    assert_eq!(code(&p.run(&["task", "show", "k1b3", "--size", "--log"])), 2);
}

#[test]
fn every_command_a_brief_names_runs_as_it_is_printed() {
    let p = project("brief-commands");
    let runs = |p: &Project, id: &str| {
        let data = p.json(&["task", "show", id]);
        let more: Vec<String> = data["more"].as_array().unwrap().iter().map(|m| m.as_str().unwrap().to_string()).collect();
        for line in &more {
            // the search of its commits is git's, and is run where there are commits
            if line.contains("git log ") {
                continue;
            }
            let mut words = line.split(" · ");
            let first: Vec<&str> = words.next().unwrap().split_whitespace().skip(1).collect();
            let show: Vec<&str> = first.iter().copied().take_while(|w| !w.starts_with("--")).collect();
            let args: Vec<&str> = first.iter().map(|w| if *w == "<task" { "k1b1" } else { *w }).filter(|w| !matches!(*w, "or" | "node>")).collect();
            p.ok(&args);
            for flag in words {
                p.ok(&[&show[..], &[flag]].concat());
            }
        }
    };
    for id in ["k1b3", "k1b0", "k1a0", "m0a1"] {
        runs(&p, id);
    }
    // the line that stands for PATH when a brief is cut
    p.ok(&["task", "path", "k1b3", "--to", "m0a1"]);
    // LEAVE: a leaf of its own, under the parent
    let leave = p.json(&["task", "show", "k1b3"])["leave"].as_str().unwrap().to_string();
    assert!(leave.ends_with("vnoc task add \"<title>\" --under k1b0 --changes <node>"), "{leave}");
    yours_ok(&p, &["task", "add", "a footer", "--under", "k1b0", "--changes", "blog/feed.py::rank_posts"]);
    // a top task that is a leaf has no parent to hang on, and needs words of its own
    let e = project("brief-alone");
    std::fs::remove_dir_all(e.root.join(".git/vnoc/tasks")).unwrap();
    yours_ok(&e, &["task", "add", "solo", "--description", "rank the posts by likes", "--changes", "blog/feed.py::rank_posts"]);
    let id = rows(&e)[0].0.clone();
    let brief = e.ok(&["task", "show", &id]);
    assert!(brief.contains("vnoc task add \"<title>\" --description \"<what it does>\" --changes <node>"), "{brief}");
    assert!(!brief.contains("PATH") && !brief.contains("BESIDE"), "{brief}");
    yours_ok(&e, &["task", "add", "two", "--description", "the newest posts come first", "--changes", "blog/feed.py::rank_posts"]);
    // under a task that writes no code, no command to add one that does
    let out = p.plan_body(
        "[[task]]\nkey = \"research\"\nunder = \"TOP\"\ntitle = \"Research\"\nno-code = true\n[[task]]\nkey = \"papers\"\nunder = \"research\"\ntitle = \"Read the two papers\"\ndescription = \"what they say about ranking\"\n",
        By::You,
        &["--json"],
    );
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let brief = p.ok(&["task", "show", &p.plan_json_id(&out, "papers")]);
    assert!(brief.contains(" LEAVE       everything else: nothing here writes code\n"), "{brief}");
}

// ---------------------------------------------------------------------------------------------------------------------------------- the hooks (L1, commit 8)

use serde_json::json;

/// What one run of `vnoc task hook` did: its exit, and its two streams with the ids as the goldens have them.
#[derive(Debug)]
struct Hooked {
    code: i32,
    out: String,
    err: String,
}

impl Project {
    /// `vnoc task hook <args>` as an agent's program runs it, with `text` on standard input.
    fn hook_raw(&self, args: &[&str], text_in: &str, envs: &[(&str, &str)]) -> Hooked {
        let mut all = vec!["task", "hook"];
        all.extend(args);
        let mut command = vnoc(&self.root, &all);
        command.env("CLAUDECODE", "1");
        for (name, value) in envs {
            command.env(name, value);
        }
        let out = tasks::with_stdin(command, text_in);
        Hooked {
            code: code(&out),
            out: self.stable(&text(&out.stdout)),
            err: self.stable(&text(&out.stderr)),
        }
    }

    /// The JSON Claude Code sends for an event of `session` in this project, with `more` laid over it.
    fn event(&self, event: &str, session: &str, more: Value) -> String {
        let mut input = json!({
            "session_id": session,
            "transcript_path": "/nowhere/transcript.jsonl",
            "cwd": self.root,
            "hook_event_name": event,
            "source": "startup",
            "stop_hook_active": false,
        });
        for (key, value) in more.as_object().unwrap() {
            input[key] = value.clone();
        }
        input.to_string()
    }

    /// An event that works: nothing on standard error, exit 0, and no state and no claim changed. What it printed.
    fn hooked(&self, event: &str, session: &str, pid: &str, more: Value) -> String {
        let before = self.states_and_claims();
        let envs: &[(&str, &str)] = if pid.is_empty() { &[] } else { &[("CLAUDE_PID", pid)] };
        let got = self.hook_raw(&[event], &self.event(event, session, more), envs);
        assert_eq!((got.code, got.err.as_str()), (0, ""), "{event} {session}: {got:?}");
        assert_eq!(before, self.states_and_claims(), "{event} changed a state or a claim");
        assert!(got.out.chars().count() <= 10_000, "{event}: {}", got.out.len());
        got.out
    }

    /// The `task.toml` of every task, byte for byte.
    fn states_and_claims(&self) -> Vec<(String, Vec<u8>)> {
        tasks::snapshot(&self.root)
            .into_iter()
            .filter(|(path, _)| path.ends_with("task.toml"))
            .collect()
    }

    /// The store's `names.toml`, `session → name`.
    fn name_of(&self, session: &str) -> Option<String> {
        let text = std::fs::read_to_string(tasks::store_dir(&self.root).join("names.toml")).unwrap_or_default();
        let doc: toml_edit::DocumentMut = text.parse().unwrap();
        doc.get(session).and_then(|v| v.as_str()).map(str::to_string)
    }

    fn clone_settings(&self, text_of: &str) {
        std::fs::write(tasks::store_dir(&self.root).join("settings.toml"), text_of).unwrap();
    }

    /// Runs every `vnoc task …` that a hook's text prints between backticks, as `session`: each must work.
    fn runs_what_is_printed(&self, session: &str, printed: &str) {
        let commands: Vec<&str> = printed.split('`').skip(1).step_by(2).collect();
        assert!(!commands.is_empty(), "{printed}");
        for command in commands {
            let args: Vec<&str> = command
                .strip_prefix("vnoc ")
                .unwrap_or_else(|| panic!("`{command}` is no command of vnoc"))
                .split_whitespace()
                .map(|a| a.trim_matches('"'))
                .collect();
            let out = self.agent(session, &args);
            assert_eq!(code(&out), 0, "`{command}`: {}{}", text(&out.stderr), text(&out.stdout));
        }
    }
}

/// Miniblog planned, the likes task yours and approved, and `one` holding *Store likes* with its first leaf started.
fn hooked_project(label: &str) -> Project {
    let p = planned(scratch(label));
    p.says("one", &["task", "take", "k1b0"], 0);
    tasks::fix_times(&p.root);
    p
}

#[test]
fn a_sessions_start_prints_the_brief_of_the_started_leaf_and_not_the_parents_and_a_line_each_when_two_are_started() {
    let p = hooked_project("hook-start");
    let said = p.hooked("session-start", "one", "41", json!({}));
    assert!(said.starts_with(" 1.1.1  + Like"), "{said}");
    let shown = p.says("one", &["task", "show", "k1b1"], 0);
    assert_eq!(said.trim_end(), shown.trim_end(), "the leaf's brief, as `show` prints it");
    // every command of its MORE block runs
    for command in [
        &["task", "show", "k1b1", "--log"][..],
        &["task", "show", "k1b1", "--docs"],
        &["task", "show", "k1b1", "--rules"],
        &["task", "show", "k1b0"],
    ] {
        p.says("one", command, 0);
    }

    // with no driver there is no brief: one line that names the leaf, and its command
    let event = p.event("session-start", "one", json!({}));
    let mut command = vnoc(&p.root, &["task", "hook", "session-start", "--driver", "/nowhere/vnoc-driver-none"]);
    command.env("CLAUDECODE", "1");
    let out = tasks::with_stdin(command, &event);
    assert_eq!((code(&out), text(&out.stderr).as_str()), (0, ""));
    let line = p.stable(&text(&out.stdout));
    assert_eq!(line, "you have started 1.1.1 Like: `vnoc task show k1b1`\n");
    p.runs_what_is_printed("one", &line);

    p.says("one", &["task", "take", "k1b3"], 0);
    let two = p.hooked("session-start", "one", "41", json!({ "source": "resume" }));
    assert_eq!(
        two,
        "you have started 1.1.1 Like: `vnoc task show k1b1`\nyou have started 1.1.3 count_likes: `vnoc task show k1b3`\n"
    );
    p.runs_what_is_printed("one", &two);
}

#[test]
fn a_parent_held_with_nothing_started_is_said_and_nothing_is_started_and_nothing_held_lists_what_others_hold() {
    let p = hooked_project("hook-held");
    let other = p.hooked("session-start", "two", "42", json!({}));
    assert_eq!(
        other,
        "no task in hand: `vnoc task next`\n\
         1.1 Store likes · claude-B · 1.1.1 Like is started · last moved 2 h ago · `vnoc task take k1b0 --over` goes on with it\n\
         asked for something that has no task: add one first\n"
    );
    assert_eq!(p.name_of("two"), None, "a read gives no name");

    p.says("one", &["task", "hand-back", "k1b1", "--why", "stopped", "--next", "the class"], 0);
    let parent = p.hooked("session-start", "one", "41", json!({ "source": "compact" }));
    assert_eq!(parent, "you hold 1.1 Store likes · 3 leaves, 0 done · nothing is started: `vnoc task next`\n");
    assert_eq!(state_of(&p, "k1b1"), "todo", "the hook starts nothing");
    p.runs_what_is_printed("one", &parent);

    // the commands a session with nothing is told: the take-over by one such session, and `next` by another, which holds nothing still
    let lines: Vec<&str> = other.lines().collect();
    p.runs_what_is_printed("three", lines[0]);
    p.runs_what_is_printed("two", lines[1]);
    assert_eq!(claim_of(&p, "k1b0"), p.name_of("two"), "it took it over");
}

#[test]
fn what_you_hold_is_said_as_yours_and_more_than_ten_held_tasks_are_counted() {
    let p = planned(scratch("hook-others"));
    let mut ids = Vec::new();
    for i in 0..12 {
        let title = format!("Held {i}");
        let said = p.ok(&["task", "add", &title, "--description", "a task that somebody holds here", "--as", "you", "--json"]);
        let value: Value = serde_json::from_str(&said).unwrap();
        let id = value["answer"]["tasks"][0]["id"].as_str().unwrap_or_else(|| panic!("{said}"));
        ids.push(id.to_string());
    }
    for (i, id) in ids.iter().enumerate() {
        let who = if i == 0 { "you".to_string() } else { format!("agent-{i}") };
        tasks::patch_task(&p.root, id, |t| {
            format!("{t}\n[claim]\nwho = \"{who}\"\nsince = 2026-12-01T{:02}:00:00Z\n", i % 12)
        });
        // that you added it is a record of yours, and would be your last move: each moved last when it was claimed
        std::fs::remove_file(tasks::task_dir(&p.root, id).join("log.jsonl")).unwrap();
    }
    let said = p.hooked("session-start", "two", "42", json!({}));
    let lines: Vec<&str> = said.lines().collect();
    assert_eq!(lines.len(), 13, "{said}");
    assert!(lines[1].contains("Held 11 · agent-11 · "), "the one that moved last is first: {said}");
    assert!(lines[10].contains("Held 2 · agent-2 · "), "{said}");
    assert_eq!(lines[11], "and 2 more held by others: `vnoc task list --all`");
    assert!(!said.contains("Held 0"), "yours moved first of all, so it is among the two counted: {said}");
    p.runs_what_is_printed("two", "`vnoc task list --all`");

    // held by you, and among the ten: who holds it, and no line that takes it over
    tasks::patch_task(&p.root, &ids[0], |t| t.replace("T00:00:00Z", "T11:30:00Z"));
    let said = p.hooked("session-start", "two", "42", json!({}));
    let yours = said.lines().find(|l| l.contains("Held 0")).unwrap_or_else(|| panic!("{said}"));
    assert!(yours.ends_with("Held 0 · held by the user · nothing is started"), "{yours}");
}

#[test]
fn a_session_that_was_cleared_goes_on_with_the_name_of_the_one_that_ran_last_in_its_process() {
    let p = hooked_project("hook-clear");
    p.hooked("session-start", "one", "41", json!({}));
    let name = p.name_of("one").unwrap();
    let claim = claim_of(&p, "k1b0");

    // another process, and no process known: a new name, with its first write
    for (session, pid) in [("elsewhere", "99"), ("unknown", "")] {
        let said = p.hooked("session-start", session, pid, json!({ "source": "clear" }));
        assert!(said.starts_with("no task in hand"), "{session}: {said}");
        assert_eq!((p.name_of(session), p.name_of("one")), (None, Some(name.clone())));
    }

    let said = p.hooked("session-start", "after", "41", json!({ "source": "clear" }));
    assert!(said.starts_with(" 1.1.1  + Like"), "the same started leaf: {said}");
    assert_eq!((p.name_of("one"), p.name_of("after")), (None, Some(name.clone())));
    assert_eq!(claim_of(&p, "k1b0"), claim, "the claim is by the name");

    // two sessions one after the other in one process number, then `clear`: the second's name
    let q = planned(scratch("hook-clear-two"));
    q.says("first", &["task", "take", "k1b1"], 0);
    q.hooked("session-start", "first", "7", json!({}));
    q.says("second", &["task", "take", "k1b3"], 0);
    q.hooked("session-start", "second", "7", json!({}));
    let second = q.name_of("second").unwrap();
    q.hooked("session-start", "third", "7", json!({ "source": "clear" }));
    assert_eq!((q.name_of("third"), q.name_of("second")), (Some(second), None));
    assert!(q.name_of("first").is_some());
}

#[test]
fn stop_says_nothing_until_it_is_asked_to_remind_and_then_once_for_a_leaf_in_a_session() {
    let p = hooked_project("hook-stop");
    p.set_check("k1b1", "true");
    p.hooked("session-start", "one", "41", json!({}));
    assert_eq!(p.hooked("stop", "one", "41", json!({})), "", "off unless it is asked for");

    p.clone_settings("[hooks]\nstop = \"remind\"\n");
    assert_eq!(p.hooked("stop", "one", "41", json!({ "stop_hook_active": true })), "");
    assert_eq!(p.hooked("stop", "two", "42", json!({})), "", "nothing started");
    let ask = p.hook_raw(&["stop"], &p.event("stop", "one", json!({})), &[("CLAUDE_PID", "41")]);
    assert_eq!((ask.code, ask.out.as_str()), (2, ""), "{ask:?}");
    assert_eq!(
        ask.err,
        "1.1.1 Like is still started. If it is done: `vnoc task finish k1b1 --changed \"…\" --left-out \"…\" --unexpected \"…\"`. \
         If you are still working, or waiting for the user, just stop.\n"
    );
    assert_eq!(p.hooked("stop", "one", "41", json!({})), "", "once");
    p.runs_what_is_printed("one", &ask.err);

    // a parent held with nothing started is no reason
    assert_eq!(state_of(&p, "k1b1"), "done");
    assert_eq!(p.hooked("stop", "one", "41", json!({})), "");
}

#[test]
fn an_edit_is_a_beat_of_the_task_held_and_moves_no_rev_and_a_quiet_task_is_said_until_it_moves() {
    let p = hooked_project("hook-beat");
    let rev = || std::fs::read_to_string(tasks::store_dir(&p.root).join("rev")).unwrap();
    let beat = |id: &str| tasks::store_dir(&p.root).join("beats").join(p.id(id));
    let row = |id: &str| {
        let listed = p.json(&["task", "list", "--all"]);
        let real = p.id(id);
        listed["tasks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|t| t["id"] == real.as_str() || t["id"] == id)
            .unwrap()
            .clone()
    };
    // taken and noted at 09:30, and now it is 12:00
    assert_eq!(row("k1b0")["quiet"], "quiet 2 h");
    assert_eq!(row("k1b1")["quiet"], "quiet 2 h");
    assert!(row("k1b2").get("quiet").is_none(), "reserved is never quiet");
    assert!(p.ok(&["task", "list", "--all"]).contains("claude-B  quiet 2 h"));

    let before = rev();
    let got = p.hook_raw(&["edited"], &p.event("edited", "one", json!({})), &[("VNOC_NOW", "2026-12-01T11:20:00Z")]);
    assert_eq!((got.code, got.out.as_str(), got.err.as_str()), (0, "", ""));
    assert_eq!(rev(), before, "a beat moves no rev");
    assert!(beat("k1b0").is_file(), "the task held");
    assert!(!beat("k1b1").exists(), "not the leaf");
    assert_eq!(row("k1b1")["quiet"], "quiet 40 min");
    assert_eq!(p.hooked("edited", "one", "", json!({})), "");
    assert!(row("k1b0").get("quiet").is_none());

    // holding nothing: nothing
    assert_eq!(p.hooked("edited", "two", "", json!({})), "");
    assert_eq!(std::fs::read_dir(tasks::store_dir(&p.root).join("beats")).unwrap().count(), 1);
}

#[test]
fn before_a_summary_the_ids_and_the_notes_are_kept_and_nothing_when_nothing_is_held() {
    let p = hooked_project("hook-compact");
    assert_eq!(p.hooked("pre-compact", "two", "42", json!({})), "");
    p.says("one", &["task", "note", "the store is a dictionary"], 0);
    p.says("one", &["task", "note", "ran the tests", "--ran", "pytest -q", "--got", "2 passed"], 0);
    let said = p.hooked("pre-compact", "one", "41", json!({ "trigger": "auto" }));
    assert_eq!(
        said,
        "keep in the summary:\n\
         - started: 1.1.1 Like, id k1b1: `vnoc task show k1b1`\n\
         - held: 1.1 Store likes, id k1b0: `vnoc task show k1b0`\n\
         - the notes this session wrote, the newest first:\n\
         \x20 - 1.1.1 Like: ran the tests · ran pytest -q · got 2 passed\n\
         \x20 - 1.1.1 Like: the store is a dictionary\n"
    );
    p.runs_what_is_printed("one", &said);

    let long = "a long note about the store ".repeat(100);
    for _ in 0..6 {
        p.says("one", &["task", "note", &long], 0);
    }
    let cut = p.hooked("pre-compact", "one", "41", json!({}));
    assert!(cut.chars().count() <= 10_000, "{}", cut.chars().count());
    let last = cut.lines().last().unwrap();
    assert!(last.ends_with("more notes: `vnoc task show k1b1 --log`"), "{last}");
    p.runs_what_is_printed("one", last);
}

#[test]
fn each_hook_that_is_switched_off_prints_nothing_and_does_nothing() {
    let p = hooked_project("hook-off");
    p.clone_settings("[hooks]\nsession-start = \"off\"\nedited = \"off\"\nstop = \"off\"\npre-compact = \"off\"\nprompt = \"off\"\n");
    for event in ["session-start", "prompt", "edited", "stop", "pre-compact"] {
        assert_eq!(p.hooked(event, "one", "41", json!({})), "", "{event}");
    }
    assert!(!tasks::store_dir(&p.root).join("beats").exists());
    // off says nothing, and the session is still known after a `clear`
    p.clone_settings("");
    let said = p.hooked("session-start", "after", "41", json!({ "source": "clear" }));
    assert!(said.starts_with(" 1.1.1  + Like"), "{said}");
    // a word that is none of the switch's is a problem where the settings' problems are said, and never by the hook
    p.clone_settings("[hooks]\nstop = \"on\"\n");
    assert_eq!(p.hooked("stop", "after", "41", json!({})), "");
    assert!(p.ok(&["task", "list"]).contains("settings.toml: `hooks.stop` is"));
}

#[test]
fn a_hook_never_fails_the_agent_an_error_is_exit_1_and_one_line_on_standard_error() {
    let p = hooked_project("hook-errors");
    let fails = |got: Hooked, about: &str| {
        assert_eq!((got.code, got.out.as_str()), (1, ""), "{about}: {got:?}");
        assert_eq!(got.err.lines().count(), 1, "{about}: {got:?}");
        assert!(got.err.starts_with("vnoc task hook: "), "{about}: {got:?}");
    };
    let good = p.event("session-start", "one", json!({}));
    for event in ["session-start", "prompt", "edited", "stop", "pre-compact"] {
        for bad in ["", "{", "[]", "{\"cwd\":\"/\"}", "{\"session_id\":\"one\"}"] {
            fails(p.hook_raw(&[event], bad, &[]), &format!("{event} {bad}"));
        }
    }
    // clap's own errors too: its exit is 2, which would stop the agent
    fails(p.hook_raw(&["session-end"], &good, &[]), "an unknown event");
    fails(p.hook_raw(&[], &good, &[]), "no event");
    fails(p.hook_raw(&["stop", "--nope"], &good, &[]), "an unknown flag");
    let mut before = vnoc(&p.root, &["--color", "never", "task", "hook", "nope"]);
    before.env("CLAUDECODE", "1");
    assert_eq!(code(&tasks::with_stdin(before, &good)), 1);

    let store = tasks::store_dir(&p.root);
    // a lock that is held: a `clear` cannot move the name
    p.hooked("session-start", "one", "41", json!({}));
    let lock = std::fs::File::options().create(true).truncate(false).write(true).open(store.join("lock")).unwrap();
    lock.lock().unwrap();
    let clear = p.event("session-start", "after", json!({ "source": "clear" }));
    fails(p.hook_raw(&["session-start"], &clear, &[("CLAUDE_PID", "41")]), "a lock that is held");
    drop(lock);

    for (file, about) in [("names.toml", "names that cannot be read"), ("store.toml", "a broken store")] {
        let held = std::fs::read(store.join(file)).unwrap();
        std::fs::write(store.join(file), "= nonsense [").unwrap();
        for event in ["session-start", "edited", "pre-compact"] {
            fails(p.hook_raw(&[event], &p.event(event, "one", json!({})), &[]), about);
        }
        std::fs::write(store.join(file), held).unwrap();
    }

    // an id that is no file's name does nothing, and makes no file
    for bad in ["../x", "a b", ""] {
        assert_eq!(p.hooked("session-start", bad, "41", json!({})), "", "{bad}");
    }
    let files: Vec<String> = std::fs::read_dir(store.join("sessions"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    assert!(files.iter().all(|f| f == "one" || f == "after"), "{files:?}");
}

#[test]
fn a_hook_outside_a_project_or_with_no_store_says_nothing_and_makes_nothing() {
    let bare = scratch("hook-nowhere");
    let p = Project { root: bare.clone(), ids: Vec::new() };
    let git = scratch("hook-no-store");
    tasks::miniblog_copy(&git, &tests_dir().join("fixtures/miniblog"));
    for cwd in [bare.clone(), git.clone(), bare.join("not-there")] {
        for event in ["session-start", "prompt", "edited", "stop", "pre-compact"] {
            let input = p.event(event, "one", json!({ "cwd": cwd, "source": "clear" }));
            let got = p.hook_raw(&[event], &input, &[("CLAUDE_PID", "41")]);
            assert_eq!((got.code, got.out.as_str(), got.err.as_str()), (0, "", ""), "{event} {cwd:?}");
        }
    }
    assert!(!bare.join(".vnoc").exists() && !bare.join("not-there").exists());
    assert!(!git.join(".git/vnoc").exists(), "a hook never makes a store");
}

// ------------------------------------------------------------------------------------------------------------------- what others changed (L1, commit 8b)

/// What `prompt` says to the session `one`, which is the program of process 41.
fn told(p: &Project) -> String {
    p.hooked("prompt", "one", "41", json!({ "prompt": "go on" })).trim_end().to_string()
}

/// The id of the task of a number, as `list` has it now: the stable one for a task of the fixture.
fn id_at(p: &Project, number: &str) -> String {
    let id = rows(p)
        .into_iter()
        .find(|(_, n, _)| n == number)
        .unwrap_or_else(|| panic!("no task {number}: {:?}", rows(p)))
        .0;
    p.stable(&id)
}

/// The lines, each command of which runs as it is printed.
#[track_caller]
fn says_and_runs(p: &Project, session: &str, said: &str, want: &[String]) {
    assert_eq!(said, want.join("\n"));
    if said.contains('`') {
        p.runs_what_is_printed(session, said);
    }
}

const LIKE_PY: &str = "class Like:\n    def __init__(self, user_id, post_id):\n        self.user_id = user_id\n        self.post_id = post_id\n";

#[test]
fn what_others_change_under_the_held_task_is_told_at_the_next_prompt_once_a_line_each() {
    let p = hooked_project("news-kinds");
    assert_eq!(told(&p), "", "the take wrote the file: nothing of it is new");

    yours_ok(&p, &["task", "add", "trim_likes", "--under", "k1b0", "--creates", "blog/store/likes.py::trim_likes", "--node-kind", "function", "--description", "strip the text"]);
    let added = id_at(&p, "1.1.4");
    says_and_runs(&p, "one", &told(&p), &[format!("new under 1.1, by the user: 1.1.4 trim_likes: `vnoc task show {added}`")]);
    assert_eq!(told(&p), "", "told once");

    yours_ok(&p, &["task", "edit", "k1b2", "--description", "keep a like once"]);
    says_and_runs(&p, "one", &told(&p), &["1.1.2 save_like, by the user: description was \"keep one like, a second from the same user does nothing\", now \"keep a like once\": `vnoc task show k1b2`".to_string()]);
    assert_eq!(told(&p), "");

    // noted by another session, and twice: the count and the log
    p.says("two", &["task", "note", "count it\ntwice", "--on", "k1b3"], 0);
    let two = p.name_of("two").unwrap();
    says_and_runs(&p, "one", &told(&p), &[format!("1.1.3 count_likes, by {two}: count it twice: `vnoc task show k1b3`")]);
    p.says("two", &["task", "note", "again", "--on", "k1b3"], 0);
    p.says("two", &["task", "note", "and again", "--on", "k1b3"], 0);
    says_and_runs(&p, "one", &told(&p), &[format!("2 changes on 1.1.3 count_likes, by {two}: `vnoc task show k1b3 --log`")]);

    // two who change one task: a line for each. What the user does through this very session is the user's
    p.says("two", &["task", "note", "mine", "--on", "k1b2"], 0);
    let out = p.agent("one", &["task", "edit", "k1b2", "--description", "keep a like once only", "--as", "you"]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let said = told(&p);
    assert_eq!(said.lines().count(), 2, "{said}");
    assert!(said.contains(&format!("1.1.2 save_like, by {two}: mine: ")), "{said}");
    assert!(said.contains("1.1.2 save_like, by the user: description was \"keep a like once\""), "{said}");

    // long words are one line, cut at 160 characters
    p.says("two", &["task", "note", &"a long note ".repeat(40), "--on", "k1b2"], 0);
    let said = told(&p);
    let words = said.strip_prefix(&format!("1.1.2 save_like, by {two}: ")).unwrap().strip_suffix(": `vnoc task show k1b2`").unwrap();
    assert_eq!(words.chars().count(), 160, "{said}");
    assert!(words.ends_with('…'), "{said}");

    // moved inside the part is one change
    yours_ok(&p, &["task", "move", "k1b2", "--before", "k1b1"]);
    says_and_runs(&p, "one", &told(&p), &["1.1.1 save_like, by the user: moved to before k1b1: `vnoc task show k1b2`".to_string()]);

    // out of the part, and into it
    yours_ok(&p, &["task", "move", "k1b2", "--under", "k1c0"]);
    says_and_runs(&p, "one", &told(&p), &["1.1.1 save_like is not under 1.1 any more: the user moved it under 1.2".to_string()]);
    yours_ok(&p, &["task", "move", "k1b2", "--under", "k1b0"]);
    says_and_runs(&p, "one", &told(&p), &["new under 1.1, by the user: 1.1.4 save_like: `vnoc task show k1b2`".to_string()]);

    yours_ok(&p, &["task", "drop", "k1b3", "not needed"]);
    says_and_runs(&p, "one", &told(&p), &["1.1.2 count_likes was dropped by the user: \"not needed\"".to_string()]);
    yours_ok(&p, &["task", "delete", &added]);
    says_and_runs(&p, "one", &told(&p), &["1.1.3 trim_likes was deleted by the user".to_string()]);
    assert_eq!(told(&p), "");

    // a change outside the part is no news
    yours_ok(&p, &["task", "edit", "k1c2", "--description", "rank by likes"]);
    yours_ok(&p, &["task", "drop", "k1c3", "not now"]);
    assert_eq!(told(&p), "");
}

#[test]
fn twelve_tasks_added_are_one_line_and_so_is_a_tree_of_four_that_is_dropped() {
    let p = hooked_project("news-many");
    // several that changed: a line for them all
    yours_ok(&p, &["task", "edit", "k1b2", "--description", "keep a like once"]);
    yours_ok(&p, &["task", "edit", "k1b3", "--description", "count the likes of a post"]);
    says_and_runs(&p, "one", &told(&p), &["2 tasks changed under 1.1, by the user: 1.1.2 save_like (k1b2), 1.1.3 count_likes (k1b3): `vnoc task outline k1b0`".to_string()]);
    let under = p.real("k1b0");
    let mut plan = String::new();
    for n in 0..12 {
        plan.push_str(&format!("[[task]]\nunder = \"{under}\"\ncreates = \"blog/store/likes.py::step_{n}\"\nnode-kind = \"function\"\ndescription = \"keep the count of likes, step {n}\"\n"));
    }
    let out = p.plan_body(&plan, By::You, &[]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let named: Vec<String> = (0..5).map(|n| format!("1.1.{} step_{n} ({})", n + 4, id_at(&p, &format!("1.1.{}", n + 4)))).collect();
    says_and_runs(&p, "one", &told(&p), &[format!("12 tasks are new under 1.1, by the user: {}, …: `vnoc task outline k1b0`", named.join(", "))]);

    let mut plan = format!("[[task]]\nkey = \"part\"\nunder = \"{under}\"\ntitle = \"Undo\"\n");
    for n in 0..3 {
        plan.push_str(&format!("[[task]]\nunder = \"part\"\ncreates = \"blog/store/likes.py::undo_{n}\"\nnode-kind = \"function\"\ndescription = \"take a like back again, way {n}\"\n"));
    }
    let out = p.plan_body(&plan, By::You, &[]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let part = id_at(&p, "1.1.16");
    says_and_runs(&p, "one", &told(&p), &[format!("new under 1.1, by the user: 1.1.16 Undo and 3 under it: `vnoc task show {part}`")]);
    yours_ok(&p, &["task", "drop", &part, "no undo"]);
    says_and_runs(&p, "one", &told(&p), &["1.1.16 Undo and 3 under it were dropped by the user: \"no undo\"".to_string()]);
}

#[test]
fn an_approval_is_told_as_one_and_a_tree_or_several_are_one_line() {
    let p = hooked_project("news-approved");
    let add = |title: &str| {
        p.says("one", &["task", "add", title, "--under", "k1b0", "--creates", &format!("blog/store/likes.py::{title}"), "--node-kind", "function", "--description", "strip the text"], 0);
        id_titled(&p, title)
    };
    let (a, b, c) = (add("trim_a"), add("trim_b"), add("trim_c"));
    yours_ok(&p, &["task", "approve", &a]);
    says_and_runs(&p, "one", &told(&p), &[format!("1.1.4 trim_a was approved by the user: `vnoc task show {a}`")]);
    assert_eq!(told(&p), "", "once");
    yours_ok(&p, &["task", "approve", &b]);
    yours_ok(&p, &["task", "approve", &c]);
    says_and_runs(&p, "one", &told(&p), &[format!("2 tasks under 1.1 were approved by the user: 1.1.5 trim_b ({b}), 1.1.6 trim_c ({c}): `vnoc task outline k1b0`")]);

    // a tree is one thing, and what else happened to a task of it is a line of its own
    let body = format!(
        "[[task]]\nkey = \"part\"\nunder = \"{}\"\ntitle = \"Undo\"\n[[task]]\nunder = \"part\"\ncreates = \"blog/store/likes.py::undo_a\"\nnode-kind = \"function\"\ndescription = \"take a like back again\"\n[[task]]\nunder = \"part\"\ncreates = \"blog/store/likes.py::undo_b\"\nnode-kind = \"function\"\ndescription = \"take two likes back again\"\n",
        p.id("k1b0")
    );
    let out = p.plan_body(&body, By::Agent("one"), &[]);
    assert_eq!(code(&out), 0, "{}", p.said(&out));
    let part = id_titled(&p, "Undo");
    yours_ok(&p, &["task", "approve", &part]);
    yours_ok(&p, &["task", "note", "after the count", "--on", &part]);
    says_and_runs(&p, "one", &told(&p), &[
        format!("1.1.7 Undo and 2 under it were approved by the user: `vnoc task show {part}`"),
        format!("1.1.7 Undo, by the user: after the count: `vnoc task show {part}`"),
    ]);
    // what it added itself, dropped before it was ever told of it
    let d = add("trim_d");
    yours_ok(&p, &["task", "drop", &d, "one is enough"]);
    assert_eq!(told(&p), "1.1.8 trim_d was dropped by the user: \"one is enough\"");
    assert_eq!(told(&p), "", "once");
    // `show --log` keeps its own words
    assert!(p.ok(&["task", "show", &a, "--log"]).contains("proposed → todo · approved"));
}

#[test]
fn the_answer_to_a_proposal_says_what_was_proposed_and_what_became_of_it() {
    let p = hooked_project("news-answers");
    let propose = |session: &str, id: &str, words: &[&str]| p.says(session, &[&["task", "edit", id], words].concat(), 0);
    let answer = |id: &str, words: &[&str]| yours_ok(&p, &[&["task", "answer", id], words].concat());

    propose("one", "k1b3", &["--description", "count the likes of a post"]);
    answer("k1b3", &["no", "--why", "keep it"]);
    assert_eq!(told(&p), "1.1.3 count_likes: your new description was refused by the user: \"keep it\"");
    assert_eq!(told(&p), "", "once");
    propose("one", "k1b3", &["--description", "count the likes of a post"]);
    answer("k1b3", &["yes"]);
    assert_eq!(told(&p), "1.1.3 count_likes: your new description was accepted by the user");

    propose("one", "k1b3", &["--title", "Count them"]);
    answer("k1b3", &["no", "--why", "say what"]);
    assert_eq!(told(&p), "1.1.3 count_likes: your new title was refused by the user: \"say what\"");
    propose("one", "k1b3", &["--title", "Count likes", "--description", "how many likes it has"]);
    answer("k1b3", &["yes", "--why", "clearer"]);
    assert_eq!(told(&p), "1.1.3 Count likes: your new title and description were accepted by the user: \"clearer\"");

    propose("one", "k1b3", &["--node", "blog/store/likes.py::likes_of"]);
    answer("k1b3", &["no", "--why", "too short"]);
    assert_eq!(told(&p), "1.1.3 Count likes: your new name was refused by the user: \"too short\"");
    propose("one", "k1b3", &["--node", "blog/store/likes.py::likes_of_post"]);
    answer("k1b3", &["yes"]);
    assert_eq!(told(&p), "1.1.3 Count likes: your new name was accepted by the user");

    // a yes is one entry, and what else the user did is another
    propose("one", "k1b3", &["--title", "Count"]);
    answer("k1b3", &["yes"]);
    yours_ok(&p, &["task", "note", "read this", "--on", "k1b3"]);
    says_and_runs(&p, "one", &told(&p), &["2 changes on 1.1.3 Count, by the user: `vnoc task show k1b3 --log`".to_string()]);

    // the proposal was the last holder's
    propose("one", "k1b2", &["--title", "Save"]);
    p.says("two", &["task", "take", "k1b0", "--over"], 0);
    answer("k1b2", &["no", "--why", "too short"]);
    let said = p.hooked("prompt", "two", "42", json!({ "prompt": "go on" }));
    let one = p.name_of("one").unwrap();
    assert_eq!(said.trim_end(), format!("1.1.2 save_like: {one}'s new title was refused by the user: \"too short\""));
}

#[test]
fn what_the_name_wrote_itself_is_never_told() {
    let p = hooked_project("news-own");
    let quiet = |what: &str| assert_eq!(told(&p), "", "after its own {what}");
    p.says("one", &["task", "add", "trim_likes", "--under", "k1b0", "--creates", "blog/store/likes.py::trim_likes", "--node-kind", "function", "--description", "strip the text"], 0);
    quiet("add");
    p.says("one", &["task", "note", "looked"], 0);
    quiet("note");
    p.says("one", &["task", "edit", "k1b2", "--doc", "notes.md", "--file", "blog/feed.py"], 0);
    quiet("edit");
    p.says("one", &["task", "move", "k1b2", "--before", "k1b1"], 0);
    quiet("move");
    p.says("one", &["task", "hand-back", "--why", "stopped", "--next", "go on"], 0);
    quiet("hand-back of a leaf");
    p.says("one", &["task", "next"], 0);
    quiet("next");
    p.says("one", &["task", "hand-back", "k1b0", "--why", "stopped", "--next", "go on"], 0);
    quiet("hand-back of what it held");
    p.says("one", &["task", "take", "k1b0"], 0);
    quiet("take");

    // and `finish`, of each leaf and so of the part, which `vnoc` closes
    let p = hooked_project("news-own-finish");
    let quiet = |what: &str| assert_eq!(told(&p), "", "after its own {what}");
    std::fs::write(p.root.join("blog/models/like.py"), LIKE_PY).unwrap();
    std::fs::write(p.root.join("blog/store/likes.py"), "def save_like(user_id, post_id):\n    return None\n\n\ndef count_likes(post_id):\n    return 0\n").unwrap();
    p.says("one", &["task", "finish", "--changed", "built"], 0);
    quiet("finish");
    for _ in 0..2 {
        p.says("one", &["task", "next"], 0);
        p.says("one", &["task", "finish", "--changed", "built"], 0);
        quiet("finish");
    }
    assert_eq!(stored(&p, "k1b3"), "done");
    assert!(records(&p, "k1b0").iter().any(|r| r["type"] == "finish" && r["by"] == "vnoc"), "the part closed");
}

#[test]
fn the_leaf_that_was_started_is_said_first_and_a_hold_that_ended_is_one_line_once() {
    // dropped: the started leaf, and then what was held
    let p = hooked_project("news-dropped");
    yours_ok(&p, &["task", "drop", "k1b0", "likes are not kept"]);
    let name = "which you started, was dropped by the user: \"likes are not kept\". Stop work on it";
    says_and_runs(&p, "one", &told(&p), &[
        format!("1.1.1 Like, {name}"),
        "1.1 Store likes, which you held, was dropped by the user: \"likes are not kept\". You hold nothing: `vnoc task next`".to_string(),
    ]);
    assert_eq!(told(&p), "", "once");

    // the started leaf alone: its own line, first, with what else changed after it
    let p = hooked_project("news-leaf-dropped");
    yours_ok(&p, &["task", "edit", "k1b2", "--description", "keep a like once"]);
    yours_ok(&p, &["task", "drop", "k1b1", "wrong"]);
    let said = told(&p);
    assert_eq!(said.lines().count(), 2, "{said}");
    assert!(said.starts_with("1.1.1 Like, which you started, was dropped by the user: \"wrong\". Stop work on it\n1.1.2 save_like, by the user: description was"), "{said}");

    // taken over: the release by the taker says it, not the handoff in the old holder's name
    let p = hooked_project("news-over");
    p.says("two", &["task", "take", "k1b0", "--over"], 0);
    let two = p.name_of("two").unwrap();
    says_and_runs(&p, "one", &told(&p), &[
        format!("1.1.1 Like, which you started, was taken over by {two}. Stop work on it"),
        format!("1.1 Store likes, which you held, was taken over by {two}. You hold nothing: `vnoc task next`"),
    ]);
    // what the new holder does is no news to the old one
    p.says("two", &["task", "note", "going on"], 0);
    assert_eq!(told(&p), "");

    // dropped with nothing started: the one line
    let p = hooked_project("news-held-dropped");
    p.says("one", &["task", "hand-back", "--why", "stopped", "--next", "go on"], 0);
    yours_ok(&p, &["task", "drop", "k1b0", "no"]);
    says_and_runs(&p, "one", &told(&p), &["1.1 Store likes, which you held, was dropped by the user: \"no\". You hold nothing: `vnoc task next`".to_string()]);
    assert_eq!(told(&p), "");

    // deleted: what has nothing started
    let p = planned(scratch("news-deleted"));
    yours_ok(&p, &["task", "need", "k1c3", "--on", "k1b2", "--why", "the store first"]);
    p.says("one", &["task", "take", "k1c0"], 0);
    yours_ok(&p, &["task", "delete", "k1c0"]);
    says_and_runs(&p, "one", &told(&p), &["1.2 Show them, which you held, was deleted by the user. You hold nothing: `vnoc task next`".to_string()]);
    assert_eq!(told(&p), "");
}

#[test]
fn next_take_finish_and_a_sessions_start_say_the_same_lines_first_a_refused_command_too() {
    let p = hooked_project("news-callers");
    let words = |w: &str| if w.len() == 1 { format!("keep one like, take {w}") } else { w.to_string() };
    let edit = |w: &str| yours_ok(&p, &["task", "edit", "k1b2", "--description", &words(w)]);
    let line = |was: &str, now: &str| format!("1.1.2 save_like, by the user: description was \"{}\", now \"{}\": `vnoc task show k1b2`", words(was), words(now));

    edit("a");
    let out = p.agent("one", &["task", "next"]);
    let said = p.stable(&text(&out.stdout));
    assert!(said.starts_with(&format!("{}\n\n 1.1.1 Like is started.", line("keep one like, a second from the same user does nothing", "a"))), "{said}");
    assert_eq!(told(&p), "", "told by `next`");

    // refused: the news on standard output, the reasons where they always are
    edit("b");
    let out = p.agent("one", &["task", "take", "k1c0"]);
    assert_eq!(code(&out), 2);
    assert_eq!(p.stable(&text(&out.stdout)), format!("{}\n\n", line("a", "b")));
    assert!(p.said(&out).contains("refused"), "{}", p.said(&out));
    assert_eq!(told(&p), "", "told by a refused `take`");

    edit("c");
    let out = p.agent("one", &["task", "take", "k1c0", "--json"]);
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!((code(&out), &value["news"]), (2, &json!([line("b", "c").replace("k1b2", &p.real("k1b2"))])), "{value}");
    assert_eq!(told(&p), "");

    edit("d");
    let start = p.hooked("session-start", "one", "41", json!({ "source": "resume" }));
    assert!(start.starts_with(&format!("{}\n\n 1.1.1  + Like", line("c", "d"))), "{start}");
    assert_eq!(told(&p), "", "told at the start");

    edit("e");
    let out = p.agent("one", &["task", "next", "--json"]);
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["news"], json!([line("d", "e").replace("k1b2", &p.real("k1b2"))]), "{value}");
    let out = p.agent("one", &["task", "next", "--json"]);
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(value.get("news").is_none(), "{value}");

    edit("f");
    let out = p.agent("one", &["task", "finish"]);
    assert_eq!(code(&out), 2, "with nothing said of what changed");
    assert_eq!(p.stable(&text(&out.stdout)), format!("{}\n\n", line("e", "f")));
    edit("g");
    std::fs::write(p.root.join("blog/models/like.py"), LIKE_PY).unwrap();
    let said = p.says("one", &["task", "finish", "--changed", "built"], 0);
    assert!(said.starts_with(&format!("{}\n\n finished 1.1.1 + Like", line("f", "g"))), "{said}");
    assert_eq!(told(&p), "", "its own finish is no news");

    // `prompt = "off"` turns off `prompt` alone
    p.clone_settings("[hooks]\nprompt = \"off\"\n");
    edit("h");
    assert_eq!(told(&p), "");
    let said = p.says("one", &["task", "next"], 0);
    assert!(said.starts_with(&line("g", "h")), "{said}");

    // a take of a new part: nothing of it is told as new
    p.clone_settings("");
    p.says("two", &["task", "take", "k1c3"], 0);
    assert_eq!(p.hooked("prompt", "two", "42", json!({})), "");
}

#[test]
fn what_was_told_is_kept_for_a_name_and_a_file_that_cannot_be_used_is_as_none() {
    let p = hooked_project("news-file");
    let folder = tasks::store_dir(&p.root).join("news");
    let files = || -> Vec<PathBuf> { std::fs::read_dir(&folder).unwrap().map(|e| e.unwrap().path()).collect() };
    assert_eq!(files().len(), 1);
    yours_ok(&p, &["task", "edit", "k1b2", "--description", "keep a like once"]);
    assert!(!told(&p).is_empty());
    // the same name after a `clear` is not told again
    p.hooked("session-start", "one", "41", json!({}));
    let start = p.hooked("session-start", "after", "41", json!({ "source": "clear" }));
    assert!(start.starts_with(" 1.1.1  + Like"), "{start}");

    // a name with no file is told nothing, and the file is written; so for one that cannot be read, or is another name's
    let file = files().remove(0);
    let good = std::fs::read_to_string(&file).unwrap();
    for (n, bad) in [None, Some("not toml [".to_string()), Some(good.replace("name = \"claude-", "name = \"other-"))].into_iter().enumerate() {
        match &bad {
            None => std::fs::remove_file(&file).unwrap(),
            Some(text) => std::fs::write(&file, text).unwrap(),
        }
        yours_ok(&p, &["task", "edit", "k1b2", "--description", &format!("keep one like, the try number {n}")]);
        assert_eq!(p.hooked("prompt", "after", "41", json!({})), "", "{bad:?}");
        assert!(std::fs::read_to_string(&file).unwrap().contains("name = \"claude-"), "{bad:?}");
    }

    // with nothing held and no file: not one byte, and no file
    assert_eq!(p.hooked("prompt", "two", "42", json!({})), "");
    assert_eq!(files().len(), 1);

    // where no file can be written, a hook says why and prints nothing, and a command goes on
    std::fs::remove_dir_all(&folder).unwrap();
    std::fs::write(&folder, "").unwrap();
    let got = p.hook_raw(&["prompt"], &p.event("prompt", "after", json!({})), &[]);
    assert_eq!((got.code, got.out.as_str()), (1, ""), "{got:?}");
    assert!(got.err.starts_with("vnoc task hook: what was told was not written"), "{got:?}");
    p.says("after", &["task", "next"], 1);
    std::fs::write(p.root.join("blog/models/like.py"), LIKE_PY).unwrap();
    p.says("after", &["task", "finish", "--changed", "built"], 0);
    p.says("after", &["task", "take", "k1b2"], 0);
}

#[test]
fn a_name_is_any_text_and_its_file_is_in_news_all_the_same_and_the_next_offered_has_its_flag() {
    let p = planned(scratch("news-names"));
    for (name, task) in [("a/../b", "k1b0"), ("Ben", "k1c3"), ("ben", "k1c1")] {
        p.ok(&["task", "take", task, "--as", name]);
    }
    let folder = tasks::store_dir(&p.root).join("news");
    let files: Vec<PathBuf> = std::fs::read_dir(&folder).unwrap().map(|e| e.unwrap().path()).collect();
    assert_eq!(files.len(), 3, "{files:?}");
    assert!(files.iter().all(|f| f.is_file()), "{files:?}");

    yours_ok(&p, &["task", "drop", "k1b0", "no"]);
    let prompt = |name: &str| {
        let got = p.hook_raw(&["prompt", "--as", name], &p.event("prompt", "one", json!({})), &[]);
        assert_eq!((got.code, got.err.as_str()), (0, ""), "{got:?}");
        got.out.trim_end().to_string()
    };
    let said = prompt("a/../b");
    assert!(said.ends_with("You hold nothing: `vnoc task next --as a/../b`"), "{said}");
    // it runs: with nothing ready for the name it says why, and exits 1
    let out = p.run(&["task", "next", "--as", "a/../b"]);
    assert!(code(&out) <= 1, "{}", p.said(&out));
    assert_eq!(prompt("Ben"), "");
    assert_eq!(prompt("ben"), "");
}

#[test]
fn a_long_news_is_cut_and_goes_before_the_brief_under_10000_characters() {
    let p = hooked_project("news-long");
    let words = "a long note about the store ".repeat(8);
    for n in 0..60 {
        p.ok(&["task", "note", &words, "--on", "k1b2", "--as", &format!("agent-{n:02}")]);
    }
    let start = p.hooked("session-start", "one", "41", json!({ "source": "resume" }));
    assert!(start.chars().count() < 10_000, "{}", start.chars().count());
    let (news, brief) = start.split_once("\n\n").unwrap();
    let last = news.lines().last().unwrap();
    assert!(last.starts_with("and ") && last.ends_with(" more lines of changes: `vnoc task outline k1b0`"), "{last}");
    p.runs_what_is_printed("one", last);
    let left: usize = last.split_whitespace().nth(1).unwrap().parse().unwrap();
    assert_eq!(news.lines().count() - 1 + left, 60);
    assert!(brief.starts_with(" 1.1.1  + Like"), "{brief}");
}

// ------------------------------------------------------------------------------------------------------------ the plugin and the skill `work`

fn plugin_file(name: &str) -> String {
    std::fs::read_to_string(repo_root().join("plugins/vnoc-tasks").join(name))
        .unwrap_or_else(|e| panic!("plugins/vnoc-tasks/{name}: {e}"))
}

/// The words of a command line as a shell has them: spaces between, double quotes around one word.
fn words(line: &str) -> Vec<String> {
    let (mut out, mut word, mut quoted, mut any) = (Vec::new(), String::new(), false, false);
    for c in line.chars() {
        match c {
            '"' => (quoted, any) = (!quoted, true),
            ' ' if !quoted => {
                if any {
                    out.push(std::mem::take(&mut word));
                }
                any = false;
            }
            _ => {
                word.push(c);
                any = true;
            }
        }
    }
    if any {
        out.push(word);
    }
    out
}

#[test]
fn the_plugin_has_the_five_hooks_and_each_of_their_commands_runs() {
    let hooks: Value = serde_json::from_str(&plugin_file("hooks/hooks.json")).unwrap();
    let hooks = hooks["hooks"].as_object().unwrap();
    let mut events: Vec<&str> = hooks.keys().map(String::as_str).collect();
    events.sort_unstable();
    assert_eq!(
        events,
        [
            "PostToolUse",
            "PreCompact",
            "SessionStart",
            "Stop",
            "UserPromptSubmit"
        ]
    );
    let p = planned(scratch("plugin-hooks"));
    for (event, groups) in hooks {
        assert_eq!(
            groups[0]["matcher"].as_str(),
            (event == "PostToolUse").then_some("Edit|Write"),
            "{event}"
        );
        let hook = &groups[0]["hooks"][0];
        assert_eq!(hook["type"], "command", "{event}");
        let command = words(hook["command"].as_str().unwrap());
        assert_eq!(command[..3], ["vnoc", "task", "hook"], "{event}");
        let args: Vec<&str> = command[1..].iter().map(String::as_str).collect();
        let mut run = vnoc(&p.root, &args);
        run.env("CLAUDECODE", "1")
            .env("CLAUDE_CODE_SESSION_ID", "s1");
        let input = serde_json::json!({ "session_id": "s1", "cwd": p.root, "source": "startup", "stop_hook_active": false });
        let out = tasks::with_stdin(run, &input.to_string());
        assert_eq!(code(&out), 0, "{event}: {}", text(&out.stderr));
        assert!(out.stderr.is_empty(), "{event}: {}", text(&out.stderr));
    }
}

/// The verbs an agent runs without being asked (`build/01` §2 D22): the skill names each, and none of the user's.
const AGENT_VERBS: [&str; 14] = [
    "show",
    "list",
    "outline",
    "path",
    "turn",
    "plan",
    "add",
    "edit",
    "need",
    "next",
    "take",
    "note",
    "finish",
    "hand-back",
];

#[test]
fn the_skill_work_is_short_says_when_and_allows_only_the_agents_verbs() {
    let skill = plugin_file("skills/work/SKILL.md");
    assert!(skill.lines().count() < 100, "{}", skill.lines().count());
    let (header, _) = skill
        .strip_prefix("---\n")
        .unwrap()
        .split_once("\n---\n")
        .unwrap();
    let keys: Vec<&str> = header
        .lines()
        .filter(|l| !l.starts_with(' '))
        .map(|l| l.split(':').next().unwrap())
        .collect();
    assert_eq!(keys, ["name", "description", "allowed-tools"]);
    assert!(header.starts_with("name: work\n"));
    let description = header
        .lines()
        .find_map(|l| l.strip_prefix("description: "))
        .unwrap();
    assert!(!description.contains(": ") && description.chars().count() <= 1024);
    for words in [
        "\"go\"",
        "\"next task\"",
        "\"work on the plan\"",
        "no task yet",
    ] {
        assert!(description.contains(words), "{words} in {description}");
    }
    let allowed: Vec<&str> = header
        .lines()
        .filter_map(|l| l.strip_prefix("  - "))
        .collect();
    let expected: Vec<String> = AGENT_VERBS
        .iter()
        .map(|v| format!("Bash(vnoc task {v} *)"))
        .collect();
    assert_eq!(allowed, expected);
}

#[test]
fn every_command_of_the_skill_work_runs_as_written() {
    let skill = plugin_file("skills/work/SKILL.md");
    let body = skill.split_once("\n---\n").unwrap().1;
    // every span in backticks that starts with `vnoc `
    let written: std::collections::BTreeSet<&str> = body
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|s| s.starts_with("vnoc "))
        .collect();
    let p = planned(scratch("skill-work"));
    let mut ran = std::collections::BTreeSet::new();
    // one command of the skill as it is written, its `<…>` filled in, by the session; `more` is what the skill says may be added
    let mut run = |session: &str, line: &str, fill: &[(&str, &str)], more: &str| -> String {
        ran.insert(line.to_string());
        let args: Vec<String> = words(&format!("{line} {more}"))
            .into_iter()
            .skip(1)
            .map(|w| {
                fill.iter()
                    .find(|(hole, _)| *hole == w)
                    .map_or(w.clone(), |(_, with)| p.real(with))
            })
            .collect();
        let mut command = vnoc(
            &p.root,
            &args.iter().map(String::as_str).collect::<Vec<_>>(),
        );
        command
            .env("CLAUDECODE", "1")
            .env("CLAUDE_CODE_SESSION_ID", session);
        let out = command.output().unwrap();
        assert_eq!(code(&out), 0, "`{line}` {args:?}: {}", p.said(&out));
        p.stable(&text(&out.stdout))
    };

    // the likes unit is yours and approved: an agent's session takes it up
    let brief = run("s1", "vnoc task next", &[], "");
    let leaf = brief
        .split(" id ")
        .nth(1)
        .unwrap()
        .split(' ')
        .next()
        .unwrap()
        .to_string();
    let id = [("<id>", leaf.as_str())];
    run("s1", "vnoc task list", &[], "");
    run("s1", "vnoc task list --all", &[], "");
    run("s1", "vnoc task show <id>", &id, "");
    run("s1", "vnoc task turn", &[], "");
    run("s1", "vnoc task show <id> --docs", &id, "");
    run(
        "s1",
        "vnoc task path <id> --to <node>",
        &[id[0], ("<node>", "blog/api/app.py::create_app")],
        "",
    );
    for more in ["", "--ran \"pytest\" --got \"4 passed\""] {
        run("s1", "vnoc task note \"<what you learned>\"", &[], more);
    }
    assert!(body.contains("`--ran \"<command>\" --got \"<result>\"`"));
    run(
        "s1",
        "vnoc task finish --changed \"<what changed>\" --left-out \"<what>\" --unexpected \"<what>\"",
        &[],
        "",
    );
    run("s1", "vnoc task next", &[], "");
    run("s1", "vnoc task finish --nothing \"<why>\"", &[], "");
    run("s1", "vnoc task next", &[], "");
    run(
        "s1",
        "vnoc task hand-back --why stopped --next \"<what is next>\"",
        &[],
        "",
    );
    // taken by name, then another session goes on with it, and lets go of all of it
    run("s2", "vnoc task take <id> --over", &[("<id>", "k1a0")], "");
    run(
        "s2",
        "vnoc task hand-back <id> --why stopped --next \"<what is next>\"",
        &[("<id>", "k1a0")],
        "",
    );

    // a change with no task: add it, ask, take it
    let added = run(
        "s3",
        "vnoc task add \"<title>\" --description \"<what it does>\" --changes <node>",
        &[("<node>", "blog/api/app.py::create_app")],
        "",
    );
    assert!(added.contains("proposed"), "{added}");
    let new = added.split(['(', ')']).nth(1).unwrap().to_string();
    let id = [("<id>", new.as_str())];
    run("s3", "vnoc task approve <id>", &id, "");
    let taken = run("s3", "vnoc task take <id>", &id, "");
    assert!(taken.contains("· doing"), "{taken}");
    // what may be added to `add`: under a task that is there, and new code
    for flag in ["`--under <id>`", "`--creates <node> --node-kind function`"] {
        assert!(body.contains(flag), "{flag}");
    }
    let mut command = vnoc(
        &p.root,
        &[
            "task",
            "add",
            "a helper",
            "--description",
            "one more function for the likes",
            "--under",
            &p.id("k1a0"),
            "--creates",
            "blog/store/likes.py::helper",
            "--node-kind",
            "function",
        ],
    );
    command
        .env("CLAUDECODE", "1")
        .env("CLAUDE_CODE_SESSION_ID", "s3");
    let out = command.output().unwrap();
    assert_eq!(code(&out), 0, "{}", p.said(&out));

    // several nodes: a plan file
    run("s3", "vnoc guide task", &[], "");
    let file = p.root.join("more.toml");
    std::fs::write(
        &file,
        "[[task]]\ntitle = \"Name the app\"\ndescription = \"the app says which blog it is\"\nchanges = \"blog/api/app.py\"\n",
    )
    .unwrap();
    let file = [("<file>", "more.toml")];
    run("s3", "vnoc task plan --file <file> --dry-run", &file, "");
    run("s3", "vnoc task plan --file <file>", &file, "");

    assert_eq!(
        written,
        ran.iter().map(String::as_str).collect(),
        "the skill's commands, and the ones run here"
    );
}
