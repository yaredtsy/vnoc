//! `vnoc task list | show | turn | outline` and `vnoc show <node> --rules` as processes, on **Miniblog** (`docs/29-tasks/build/01-order.md` §4) copied into a temp
//! repository outside this one, with a store written by hand (`tests/common/tasks.rs`). These are the first tests that run `IndexCode` on the fixture: a touch's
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
use tasks::{Task, task};

// ------------------------------------------------------------------------------------------------------------ the plan, by hand

const PROJECT: Task = task(
    "m0a1",
    r#"title = "Minicart"
place = 1.0
state = "todo"
made = 2026-12-01T09:00:00Z
by = "claude-A via you"
"#,
)
.plan("A small blog: posts, comments and a feed. Python, with a TypeScript client.\n")
.rules("stage files by path\nnever touch tests/snapshots by hand\n");

/// The likes unit: one leaf in review, one doing, one ready, two that wait.
const LIKES: Task = task(
    "k1a0",
    r#"title = "Add likes"
parent = "m0a1"
place = 1.0
state = "todo"
unit = true
kind = "feature"
check = "pytest"
made = 2026-12-01T09:00:00Z
by = "claude-A via you"

[run]
agent = "claude"
model = "sonnet"

[[doc]]
path = "docs/likes.md"
name = "likes"
why = "what a like is, and what it is not"

[[doc]]
path = "docs/style.md"
name = "style"
always = true
why = "how every part of the blog is written"

[[doc]]
url = "https://example.com/api-notes"
name = "api-notes"
why = "the notes of the client's team"
"#,
)
.plan("People can like a post, and see how many likes a post has. A like is one user's one mark on one post.\n\nThe feed ranks by likes.\n")
.rules("a like is never deleted by a post's author\n");

const STORE: Task = task(
    "k1b0",
    r#"title = "Store likes"
parent = "k1a0"
place = 1.0
state = "todo"
step = true
commit = "likes: store them"
check = "pytest tests/test_posts.py"
"#,
)
.plan("Where a like lives, and how it is counted.\n");

const LIKE: Task = task(
    "k1b1",
    r#"parent = "k1b0"
place = 1.0
state = "review"
made = 2026-12-01T09:30:00Z
by = "claude-A via you"

[[touch]]
role = "creates"
kind = "class"
node = "blog/models/like.py::Like"
why = "one user's one mark on one post"

[[touch]]
role = "reads"
node = "blog/models/post.py::Post"
why = "a like points at a post by its id"
"#,
)
.log(concat!(
    r#"{"type":"made","id":"e1","by":"claude-A","at":"2026-12-01T09:30:00Z","how":"plan"}"#,
    "\n",
    r#"{"type":"finish","id":"e2","by":"claude-A","at":"2026-12-01T11:00:00Z","round":1,"changed":"Like holds user_id and post_id","check":{"command":"pytest tests/test_posts.py","exit":0,"tail":"13 passed"}}"#,
    "\n",
));

const SAVE: Task = task(
    "k1b2",
    r#"parent = "k1b0"
place = 2.0
state = "doing"
made = 2026-12-01T09:30:00Z
by = "claude-A via you"

[claim]
who = "claude-A"
worktree = "/work/likes"
branch = "likes"
since = 2026-12-01T10:00:00Z

[[touch]]
role = "creates"
node = "blog/store/likes.py::save_like"
why = "keep one like, a second from the same user does nothing"

[[touch]]
role = "reads"
node = "blog/models/like.py::Like"
why = "what a like holds"
"#,
)
.log(concat!(
    r#"{"type":"made","id":"e1","by":"claude-A","at":"2026-12-01T09:30:00Z","how":"plan"}"#,
    "\n",
    r#"{"type":"ask","id":"e2","by":"claude-A","at":"2026-12-01T10:30:00Z","text":"may a user like their own post?","options":["yes","no"],"pick":1,"why":"the plan does not say","kind":"question"}"#,
    "\n",
));

const COUNT: Task = task(
    "k1b3",
    r#"parent = "k1b0"
place = 3.0
state = "todo"
made = 2026-12-01T09:30:00Z
by = "claude-A via you"

[[touch]]
role = "creates"
node = "blog/store/counts.py::count_likes"
why = "how many likes a post has"

[[touch]]
role = "reads"
node = "blog/models/like.py::Like"
why = "what a like holds"

[[touch]]
role = "reads"
node = "blog/store/base.py::Store"
why = "the store's own shape, to follow"
"#,
)
.plan("Count the likes of one post. A post that has none has zero, not an error.\n")
.log(concat!(
    r#"{"type":"made","id":"e1","by":"claude-A","at":"2026-12-01T09:30:00Z","how":"plan"}"#,
    "\n",
    r#"{"type":"claim","id":"e2","by":"claude-B","at":"2026-12-01T10:00:00Z","who":"claude-B","worktree":"/work/likes-2","branch":"likes-counts"}"#,
    "\n",
    r#"{"type":"handoff","id":"e3","by":"claude-B","at":"2026-12-01T10:40:00Z","why":"out-of-context","next":"write test_count_likes first","tried":"a SQL count: the store is a dictionary","watch-out":"a post that does not exist"}"#,
    "\n",
));

const SHOW: Task = task(
    "k1c0",
    r#"title = "Show them"
parent = "k1a0"
place = 2.0
state = "todo"
"#,
)
.plan("A post shows its likes, and the feed ranks by them.\n");

const LIKE_POST: Task = task(
    "k1c1",
    r#"parent = "k1c0"
place = 1.0
state = "todo"
made = 2026-12-01T09:30:00Z
by = "claude-A via you"

[[touch]]
role = "creates"
node = "blog/api/likes.py::like_post"
why = "POST /posts/<id>/like: one like, then the count"

[[touch]]
role = "reads"
node = "blog/store/likes.py::save_like"
why = "to keep the like"
"#,
);

const LIKE_POST_RIPPLE: Task = task(
    "k1d1",
    r#"type = "ripple"
of = "k1c1"
mode = "with"
why = "the app serves the new router"

[[touch]]
role = "adds"
node = "blog/api/app.py::create_app"
tie = "list"
why = "register the likes router"
"#,
);

const RANK: Task = task(
    "k1c2",
    r#"parent = "k1c0"
place = 2.0
state = "todo"
made = 2026-12-01T09:30:00Z
by = "claude-A via you"

[[touch]]
role = "changes"
node = "blog/feed.py::rank_posts"
why = "rank by the count of likes"

[[touch]]
role = "reads"
node = "blog/store/counts.py::count_likes"
why = "how many likes a post has"
"#,
);

/// A unit nobody approved.
const FOLLOWS: Task = task(
    "f2w0",
    r#"title = "Follow users"
parent = "m0a1"
place = 2.0
state = "proposed"
unit = true
kind = "feature"
made = 2026-12-02T08:00:00Z
by = "claude-B via you"
"#,
)
.plan("A user follows other users; the feed shows the posts of the ones they follow.\n")
.log(concat!(
    r#"{"type":"made","id":"e1","by":"claude-B","at":"2026-12-02T08:00:00Z","how":"plan"}"#,
    "\n",
));

const FOLLOWS_USER: Task = task(
    "f2w1",
    r#"parent = "f2w0"
place = 1.0
state = "proposed"

[[touch]]
role = "changes"
node = "blog/models/user.py::User"
why = "a field follows: the ids a user follows"
"#,
);

const FOLLOWS_FEED: Task = task(
    "f2w2",
    r#"parent = "f2w0"
place = 2.0
state = "proposed"

[[touch]]
role = "changes"
node = "blog/feed.py::build_feed"
why = "only the posts of the users one follows"

[[touch]]
role = "reads"
node = "blog/models/user.py::User"
why = "where follows is kept"
"#,
);

/// A unit that is not split yet.
const RENAME: Task = task(
    "d3r0",
    r#"title = "Rename Post.body to text"
parent = "m0a1"
place = 3.0
state = "draft"
unit = true
kind = "refactor"
"#,
)
.plan("The field `body` of a post becomes `text`, everywhere it is used.\n");

fn miniblog_plan() -> Vec<Task> {
    vec![
        PROJECT,
        LIKES,
        STORE,
        LIKE,
        SAVE,
        COUNT,
        SHOW,
        LIKE_POST,
        LIKE_POST_RIPPLE,
        RANK,
        FOLLOWS,
        FOLLOWS_USER,
        FOLLOWS_FEED,
        RENAME,
    ]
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

/// Miniblog in a temp repository, with its notes and its store. The copy is made once per test, and its folder goes at the end of the test.
fn project(label: &str) -> PathBuf {
    let root = scratch(label);
    tasks::miniblog_copy(&root, &tests_dir().join("fixtures/miniblog"));
    put_notes(&root);
    tasks::write_store(&root, &miniblog_plan());
    // the docs the likes unit points at are files of the repository
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::write(root.join("docs/likes.md"), "# Likes\n").unwrap();
    std::fs::write(root.join("docs/style.md"), "# Style\n").unwrap();
    root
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

fn json_of(root: &Path, args: &[&str]) -> Value {
    let mut all = args.to_vec();
    all.push("--json");
    serde_json::from_str(&ok(root, &all)).unwrap()
}

/// One project for every test that only reads: the tests do not change it, and the first to need it makes it. The folder goes when the test binary ends.
fn shared() -> PathBuf {
    static ROOT: Mutex<Option<PathBuf>> = Mutex::new(None);
    let mut slot = ROOT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(root) = slot.as_ref() {
        return root.clone();
    }
    let dir = std::env::temp_dir().join(format!("vnoc-task-shared-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    testdir::remove_at_exit(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let root = dunce::canonicalize(&dir).unwrap();
    tasks::miniblog_copy(&root, &tests_dir().join("fixtures/miniblog"));
    put_notes(&root);
    tasks::write_store(&root, &miniblog_plan());
    std::fs::create_dir_all(root.join("docs")).unwrap();
    std::fs::write(root.join("docs/likes.md"), "# Likes\n").unwrap();
    std::fs::write(root.join("docs/style.md"), "# Style\n").unwrap();
    *slot = Some(root.clone());
    root
}

// ------------------------------------------------------------------------------------------------------------ the golden files

#[test]
fn list_is_the_golden_file_in_text_and_in_json() {
    let root = shared();
    golden("task-list.txt", &ok(&root, &["task", "list"]));
    golden_json("task-list.json", &json_of(&root, &["task", "list"]));
}

#[test]
fn list_of_one_task_is_one_level_under_it() {
    let root = shared();
    golden("task-list-one.txt", &ok(&root, &["task", "list", "k1a0"]));
}

#[test]
fn show_is_the_golden_file_in_text_and_in_json() {
    let root = shared();
    golden("task-show.txt", &ok(&root, &["task", "show", "k1b3"]));
    golden_json("task-show.json", &json_of(&root, &["task", "show", "k1b3"]));
}

#[test]
fn show_of_a_parent_has_its_plan_and_its_children_as_rows() {
    let root = shared();
    golden(
        "task-show-parent.txt",
        &ok(&root, &["task", "show", "k1a0"]),
    );
}

#[test]
fn show_of_a_waiting_leaf_says_what_it_waits_for_and_who_has_that() {
    let root = shared();
    golden(
        "task-show-waiting.txt",
        &ok(&root, &["task", "show", "k1c1"]),
    );
}

#[test]
fn show_of_a_leaf_that_writes_under_notes_prints_what_it_is_told() {
    let root = shared();
    // the rules of `blog/` and `blog/store/`, the skill they name, the unit's rules, the project's, and a context node's notes
    golden("task-show-told.txt", &ok(&root, &["task", "show", "k1b2"]));
    golden(
        "task-show-rules.txt",
        &ok(&root, &["task", "show", "k1b2", "--rules"]),
    );
}

#[test]
fn show_of_a_step_as_a_prompt_to_paste() {
    let root = shared();
    golden(
        "task-show-prompt.txt",
        &ok(&root, &["task", "show", "k1b0", "--prompt"]),
    );
}

#[test]
fn turn_is_the_golden_file_the_longest_waiting_first() {
    let root = shared();
    golden("task-turn.txt", &ok(&root, &["task", "turn"]));
}

#[test]
fn outline_is_the_tree_with_states_keys_and_one_line_each() {
    let root = shared();
    golden(
        "task-outline.txt",
        &ok(&root, &["task", "outline", "--nodes"]),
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
    let brief = json_of(&root, &["task", "show", "k1b3"]);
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
        let value = json_of(&root, &command);
        assert_eq!(value["schema"], 1, "{command:?}");
    }
}

#[test]
fn a_touchs_node_is_found_and_a_ghost_is_not_and_context_says_where_each_is() {
    let root = shared();
    let brief = json_of(&root, &["task", "show", "k1b3"]);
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
    // a file that does not exist yet, which nothing creates, is for the leaf that writes in it to create
    let write = &brief["write"][0];
    assert_eq!(write["node"], "blog/store/counts.py::count_likes");
    assert_eq!(
        write["implied"],
        "blog/store/counts.py does not exist yet: create it"
    );
}

#[test]
fn a_folder_with_no_note_of_its_own_under_one_with_a_rule_note_is_found_without_an_id() {
    let root = shared();
    // `blog/models` has no note and, so, no ID of its own
    let models = json_of(&root, &["show", "blog/models", "--no-code"]);
    let node = &models["results"][0];
    assert!(node["node_id"].is_null(), "blog/models has an ID: {node}");
    assert_eq!(node["docs"].as_array().unwrap().len(), 0);
    // the rule of `blog/` reaches a leaf that writes in it
    let brief = json_of(&root, &["task", "show", "k1b1"]);
    let rules: Vec<String> = brief["rules"]["code"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["from"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(rules, vec!["blog".to_string()], "{brief}");
    // and `vnoc show <node> --rules`, which asks no task, says the same
    let shown = json_of(&root, &["show", "blog/models", "--rules"]);
    assert_eq!(shown["results"][0]["rules"][0]["on"], "blog");
}

#[test]
fn what_a_task_is_told_comes_in_the_order_of_model_09_and_each_line_has_its_source() {
    let root = shared();
    let brief = json_of(&root, &["task", "show", "k1b2"]);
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
        vec!["this work: Minicart", "this work: Add likes"]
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
    let own = json_of(&root, &["task", "show", "k1a0"]);
    assert_eq!(own["docs"]["list"].as_array().unwrap().len(), 3);
    // a task that names none sees the one marked always
    let leaf = json_of(&root, &["task", "show", "k1b3"]);
    let names: Vec<&str> = leaf["docs"]["list"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["style"]);
}

#[test]
fn a_start_of_an_id_is_enough_when_one_task_has_it() {
    let root = shared();
    assert_eq!(
        ok(&root, &["task", "show", "k1b3"]),
        ok(&root, &["task", "show", "k1b3"])
    );
    let by_start = json_of(&root, &["task", "show", "d3r"]);
    assert_eq!(by_start["head"]["id"], "d3r0");
}

#[test]
fn an_id_that_no_task_has_is_exit_2_with_the_nearest_ids_and_one_that_several_start_lists_them() {
    let root = shared();
    let out = run(&root, &["task", "show", "k1b9"]);
    assert_eq!(code(&out), 2);
    let said = text(&out.stderr);
    assert!(said.contains("no task k1b9"), "{said}");
    assert!(said.contains("did you mean"), "{said}");
    assert!(said.contains("k1b3"), "{said}");
    let out = run(&root, &["task", "show", "k1b"]);
    assert_eq!(code(&out), 2);
    let said = text(&out.stderr);
    assert!(said.contains("\"k1b\" starts 4 tasks"), "{said}");
    for id in ["k1b0", "k1b1", "k1b2", "k1b3"] {
        assert!(said.contains(id), "{said}");
    }
    // `--json` says the same, as one value
    let out = run(&root, &["task", "show", "k1b9", "--json"]);
    assert_eq!(code(&out), 2);
    let value: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(value["error"]["why"], "no_task");
}

#[test]
fn prompt_is_for_a_step_and_a_leaf_is_refused_with_the_command_that_works() {
    let root = shared();
    let out = run(&root, &["task", "show", "k1b3", "--prompt"]);
    assert_eq!(code(&out), 2);
    assert!(
        text(&out.stderr).contains("is not a step"),
        "{}",
        text(&out.stderr)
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
        assert!(
            !ok(&root, args).contains('\u{1b}'),
            "{args:?} painted a pipe"
        );
    }
    let mut painted = args_with_color(&["task", "show", "k1b3"]);
    painted.push("always".to_string());
    let out = vnoc(
        &root,
        &painted.iter().map(String::as_str).collect::<Vec<_>>(),
    )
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
    let before = tasks::snapshot(&root);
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
        let out = run(&root, &args);
        assert_eq!(code(&out), 0, "{args:?}: {}", text(&out.stderr));
    }
    assert_eq!(tasks::snapshot(&root), before, "a read changed the store");
}

#[test]
fn list_filters_by_state_by_holder_and_to_every_task() {
    let root = shared();
    let all = json_of(&root, &["task", "list", "--all"]);
    // 14 tasks, less the one ripple, which is no row of its own
    assert_eq!(all["tasks"].as_array().unwrap().len(), 13);
    let ready = json_of(&root, &["task", "list", "--all", "--state", "ready"]);
    let ids: Vec<&str> = ready["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_str().unwrap())
        .collect();
    assert!(ids.contains(&"k1b3"), "{ids:?}");
    assert!(
        ids.iter().all(|i| *i != "k1c1"),
        "a waiting leaf is not ready: {ids:?}"
    );
    // `--mine` is what this worktree's agent holds; with no `here.toml` that is `you`, and nobody holds anything as `you`
    let mine = json_of(&root, &["task", "list", "--mine"]);
    assert_eq!(mine["tasks"].as_array().unwrap().len(), 0);
}

#[test]
fn log_prints_each_record_as_one_line() {
    let root = shared();
    let said = ok(&root, &["task", "show", "k1b3", "--log"]);
    assert!(
        said.contains("handoff · next: write test_count_likes first"),
        "{said}"
    );
    assert_eq!(said.lines().count(), 3, "{said}");
}
