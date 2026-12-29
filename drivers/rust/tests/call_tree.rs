//! `vnoc/callTree` through the real binary, with the real engine, on small workspaces written to a temp folder. None has a dependency from outside,
//! so no test needs the network. The harness is `common`: any byte on stdout that is not inside a `Content-Length` frame fails the test.
//!
//! What a tree should hold is written from the fixture's source, not copied from the driver's answer. Calls into the standard library are not asked
//! about: whether they are seen depends on the toolchain of the machine.

mod common;

use std::sync::{Condvar, Mutex};

use common::{Driver, Project, callees, tree_params};
use serde_json::{Value, json};

/// Each test loads projects, 0.3 GB and more each: the harness's own count of threads would fill a small machine's memory.
const AT_ONCE: usize = 3;
static RUNNING: (Mutex<usize>, Condvar) = (Mutex::new(0), Condvar::new());

struct Turn;

fn turn() -> Turn {
    let (running, freed) = &RUNNING;
    let mut running = freed
        .wait_while(running.lock().unwrap_or_else(|e| e.into_inner()), |n| {
            *n >= AT_ONCE
        })
        .unwrap_or_else(|e| e.into_inner());
    *running += 1;
    Turn
}

impl Drop for Turn {
    fn drop(&mut self) {
        *RUNNING.0.lock().unwrap_or_else(|e| e.into_inner()) -= 1;
        RUNNING.1.notify_one();
    }
}

const UTIL: &str = "pub fn helper() -> u32 {
    1
}

pub struct S;

impl S {
    pub fn new() -> S {
        S
    }

    pub fn m(&self) -> u32 {
        helper()
    }
}

pub trait T {
    fn t(&self) -> u32;
}

impl T for S {
    fn t(&self) -> u32 {
        self.m()
    }
}
";

const APP: &str = "use util::{S, T, helper};

pub fn free() -> u32 {
    let s = S::new();
    s.m() + helper()
}

pub fn outer() -> u32 {
    fn inner() -> u32 {
        free()
    }
    inner()
}

pub fn through_the_trait() -> u32 {
    S.t()
}

const fn compute() -> u32 {
    4
}

pub const LIMIT: u32 = compute();

#[cfg(any())]
pub fn never() {
    free();
}
";

fn member(name: &str, dependencies: &str) -> String {
    format!(
        "[package]\nname = \"{name}\"\nversion = \"0.0.0\"\nedition = \"2024\"\n\n[dependencies]\n{dependencies}"
    )
}

/// A workspace of two crates: `app` calls into `util`.
fn workspace() -> Project {
    Project::new(&[
        (
            "Cargo.toml",
            "[workspace]\nmembers = [\"app\", \"util\"]\nresolver = \"3\"\n",
        ),
        (
            "app/Cargo.toml",
            &member("app", "util = { path = \"../util\" }\n"),
        ),
        ("app/src/lib.rs", APP),
        ("util/Cargo.toml", &member("util", "")),
        ("util/src/lib.rs", UTIL),
    ])
}

/// A package of its own with `top` calling `below`.
fn small(name: &str) -> Project {
    Project::new(&[
        ("Cargo.toml", &member(name, "")),
        (
            "src/lib.rs",
            "pub fn top() {\n    below();\n}\n\nfn below() {}\n",
        ),
    ])
}

fn children(node: &Value) -> &Vec<Value> {
    node["children"].as_array().unwrap()
}

/// `(opens, reuses, reloads, drops, sessions)`.
fn counted(stats: &Value) -> (u64, u64, u64, u64, u64) {
    let count = |key: &str| {
        stats[key]
            .as_u64()
            .unwrap_or_else(|| panic!("{key}: {stats}"))
    };
    (
        count("opens"),
        count("reuses"),
        count("reloads"),
        count("drops"),
        count("sessions"),
    )
}

fn background(p: &Project, file: &str, qualname: &str) -> Value {
    let mut params = tree_params(&p.root, file, qualname);
    params["background"] = json!(true);
    params
}

fn not_loaded(answer: Result<Value, Value>) -> bool {
    answer.is_err_and(|e| e["message"].as_str().unwrap().contains("is not loaded"))
}

#[test]
fn the_handshake_announces_a_call_tree_that_runs_tools_and_may_take_long() {
    let d = Driver::start();
    assert_eq!(d.init["capabilities"]["callTree"], true);
    assert_eq!(d.init["capabilities"]["environmentInputs"], false);
    assert_eq!(d.init["runsTools"], true);
    assert_eq!(d.init["callTreeSeconds"], 120);
    d.finish();
}

// ---- the tree ----------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_free_function_calls_a_method_and_a_function_of_the_other_crate() {
    let _turn = turn();
    let p = workspace();
    let mut d = Driver::start();
    let free = d.tree(&p.root, "app/src/lib.rs", "free").unwrap();
    assert_eq!(
        (
            free["target"]["qualname"].as_str(),
            free["target"]["kind"].as_str(),
            free["target"]["occurrence"].as_u64(),
            free["target"]["file"].as_str()
        ),
        (
            Some("free"),
            Some("function"),
            Some(1),
            Some("app/src/lib.rs")
        ),
        "{free}"
    );
    assert!(free["call_site"].is_null(), "the root is not called");
    assert_eq!(callees(&free), ["S::new", "S::m", "helper"], "{free}");
    let m = &children(&free)[1];
    assert_eq!(m["target"]["file"], "util/src/lib.rs");
    assert_eq!(m["call_site_file"], "app/src/lib.rs");
    // `    s.m() + helper()`: line 4, and the site of a method call is its name
    assert_eq!(
        m["call_site"]["start"],
        json!({ "line": 4, "character": 6 })
    );
    assert_eq!(callees(m), ["helper"], "{free}");
    assert_eq!(children(m)[0]["call_site_file"], "util/src/lib.rs");
    d.finish();
}

#[test]
fn a_method_a_trait_method_and_a_nested_function_are_entries() {
    let _turn = turn();
    let p = workspace();
    let mut d = Driver::start();
    let m = d.tree(&p.root, "util/src/lib.rs", "S::m").unwrap();
    assert_eq!(callees(&m), ["helper"], "{m}");
    let t = d.tree(&p.root, "util/src/lib.rs", "<S as T>::t").unwrap();
    assert_eq!(callees(&t), ["S::m"], "{t}");
    let through = d
        .tree(&p.root, "app/src/lib.rs", "through_the_trait")
        .unwrap();
    assert_eq!(callees(&through), ["<S as T>::t"], "{through}");
    let inner = d
        .tree(&p.root, "app/src/lib.rs", "outer::{fn}::inner")
        .unwrap();
    assert_eq!(callees(&inner), ["free"], "{inner}");
    let outer = d.tree(&p.root, "app/src/lib.rs", "outer").unwrap();
    assert_eq!(callees(&outer), ["outer::{fn}::inner"], "{outer}");
    d.finish();
}

#[test]
fn depth_cuts_the_tree_and_the_cut_def_is_a_new_entry() {
    let _turn = turn();
    let p = workspace();
    let mut d = Driver::start();
    let mut params = tree_params(&p.root, "app/src/lib.rs", "free");
    params["depth"] = json!(1);
    let free = d.request("vnoc/callTree", params).unwrap()["root"].clone();
    let m = &children(&free)[1];
    assert!(children(m).is_empty(), "{free}");
    assert_eq!(m["marks"], json!(["cut"]), "{free}");
    let asked = d
        .tree(
            &p.root,
            m["target"]["file"].as_str().unwrap(),
            m["target"]["qualname"].as_str().unwrap(),
        )
        .unwrap();
    assert_eq!(callees(&asked), ["helper"], "{asked}");
    d.finish();
}

#[test]
fn a_const_calls_what_its_initializer_calls() {
    let _turn = turn();
    let p = workspace();
    let mut d = Driver::start();
    let limit = d.tree(&p.root, "app/src/lib.rs", "LIMIT").unwrap();
    assert_eq!(limit["target"]["kind"], "function");
    assert_eq!(callees(&limit), ["compute"], "{limit}");
    d.finish();
}

#[test]
fn what_cannot_run_is_a_tree_of_the_def_alone() {
    let _turn = turn();
    let p = workspace();
    let mut d = Driver::start();
    for (file, qualname, kind) in [
        ("util/src/lib.rs", "impl S", "class"),
        ("util/src/lib.rs", "T", "class"),
        ("app/src/lib.rs", "never", "function"),
    ] {
        let tree = d.tree(&p.root, file, qualname).unwrap();
        assert_eq!(tree["target"]["qualname"], qualname, "{tree}");
        assert_eq!(tree["target"]["kind"], kind, "{tree}");
        assert!(children(&tree).is_empty(), "{tree}");
    }
    d.finish();
}

#[test]
fn a_def_with_an_id_gives_it_and_the_requests_that_cannot_be_answered_say_why() {
    let _turn = turn();
    let p = small("ids");
    p.write(
        "src/lib.rs",
        "/// ID: abc123\npub fn top() {\n    below();\n}\n\nfn below() {}\n",
    );
    let mut d = Driver::start();
    let top = d.tree(&p.root, "src/lib.rs", "top").unwrap();
    assert_eq!(top["target"]["id"], "abc123", "{top}");
    assert!(children(&top)[0]["target"]["id"].is_null(), "{top}");
    for (file, qualname, says) in [
        ("src/lib.rs", "gone", "no def gone"),
        ("../x.rs", "top", "is not under the root"),
    ] {
        let e = d.tree(&p.root, file, qualname).unwrap_err();
        assert!(e["message"].as_str().unwrap().contains(says), "{e}");
    }
    d.finish();
}

// ---- the disk ----------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_saved_edit_and_a_new_file_are_seen_by_the_open_session() {
    let _turn = turn();
    let p = small("edits");
    let mut d = Driver::start();
    assert_eq!(
        callees(&d.tree(&p.root, "src/lib.rs", "top").unwrap()),
        ["below"]
    );
    p.write(
        "src/lib.rs",
        "pub fn top() {\n    other();\n    below();\n}\n\nfn below() {}\n\nfn other() {}\n",
    );
    assert_eq!(
        callees(&d.tree(&p.root, "src/lib.rs", "top").unwrap()),
        ["other", "below"]
    );
    p.write(
        "src/more.rs",
        "pub fn far() {\n    near();\n}\n\nfn near() {}\n",
    );
    p.write(
        "src/lib.rs",
        "mod more;\n\npub fn top() {\n    more::far();\n}\n",
    );
    let top = d.tree(&p.root, "src/lib.rs", "top").unwrap();
    assert_eq!(callees(&top), ["far"], "{top}");
    assert_eq!(callees(&children(&top)[0]), ["near"], "{top}");
    let far = d.tree(&p.root, "src/more.rs", "far").unwrap();
    assert_eq!(callees(&far), ["near"], "{far}");
    let (opens, _, _, drops, sessions) = counted(&d.stats());
    assert_eq!(
        (opens, drops, sessions),
        (1, 0, 1),
        "one session served all of it"
    );
    d.finish();
}

#[test]
fn a_new_crate_of_the_workspace_is_seen_by_the_open_session() {
    let _turn = turn();
    let p = Project::new(&[
        (
            "Cargo.toml",
            "[workspace]\nmembers = [\"crates/*\"]\nresolver = \"3\"\n",
        ),
        ("crates/a/Cargo.toml", &member("a", "")),
        ("crates/a/src/lib.rs", "pub fn a() {}\n"),
    ]);
    let mut d = Driver::start();
    d.tree(&p.root, "crates/a/src/lib.rs", "a").unwrap();
    p.write("crates/b/src/lib.rs", "pub fn b() {\n    a::a();\n}\n");
    p.write(
        "crates/b/Cargo.toml",
        &member("b", "a = { path = \"../a\" }\n"),
    );
    let b = d.tree(&p.root, "crates/b/src/lib.rs", "b").unwrap();
    assert_eq!(callees(&b), ["a"], "{b}");
    let (opens, _, reloads, _, sessions) = counted(&d.stats());
    assert_eq!(
        (opens, reloads, sessions),
        (1, 1, 1),
        "loaded again, not twice"
    );
    d.finish();
}

#[test]
fn a_renamed_manifest_and_a_broken_one_are_followed() {
    let _turn = turn();
    let p = workspace();
    let mut d = Driver::start();
    let answer = |d: &mut Driver| {
        d.request(
            "vnoc/callTree",
            tree_params(&p.root, "app/src/lib.rs", "free"),
        )
        .unwrap()
    };
    let whole = ["S::new", "S::m", "helper"];
    assert_eq!(callees(&answer(&mut d)["root"]), whole);
    let says = |answer: &Value, what: &str| {
        answer["warnings"]
            .as_array()
            .is_some_and(|w| w.iter().any(|w| w.as_str().unwrap().contains(what)))
    };

    // without the workspace's manifest `util` is still a path dependency of `app`
    p.rename("Cargo.toml", "Cargo.toml.old");
    assert_eq!(callees(&answer(&mut d)["root"]), whole);
    p.rename("Cargo.toml.old", "Cargo.toml");
    assert_eq!(callees(&answer(&mut d)["root"]), whole);

    // without the package's own, `app` is in no crate at all
    p.rename("app/Cargo.toml", "app/Cargo.toml.old");
    let alone = answer(&mut d);
    assert_ne!(callees(&alone["root"]), whole, "{alone}");
    p.rename("app/Cargo.toml.old", "app/Cargo.toml");
    assert_eq!(callees(&answer(&mut d)["root"]), whole);

    p.write("Cargo.toml", "[workspace\n");
    let broken = answer(&mut d);
    assert!(
        says(&broken, "cargo could not read the project") || says(&broken, "could not be read"),
        "{broken}"
    );
    p.write(
        "Cargo.toml",
        "[workspace]\nmembers = [\"app\", \"util\"]\nresolver = \"3\"\n",
    );
    let mended = answer(&mut d);
    assert_eq!(callees(&mended["root"]), whole, "{mended}");
    assert!(!says(&mended, "could not"), "{mended}");
    let (_, _, _, _, sessions) = counted(&d.stats());
    assert!(sessions <= 2, "{}", d.stats());
    d.finish();
}

#[test]
fn a_session_whose_file_is_gone_says_why_and_works_again_when_it_is_back() {
    let _turn = turn();
    let p = small("lost");
    p.write("src/more.rs", "pub fn far() {}\n");
    let text = "mod more;\n\npub fn top() {\n    more::far();\n}\n";
    p.write("src/lib.rs", text);
    let mut d = Driver::start();
    d.tree(&p.root, "src/lib.rs", "top").unwrap();
    p.remove("src/lib.rs");
    let e = d.tree(&p.root, "src/lib.rs", "top").unwrap_err();
    assert!(
        e["message"].as_str().unwrap().contains("cannot be read"),
        "{e}"
    );
    assert!(not_loaded(
        d.request("vnoc/callTree", background(&p, "src/lib.rs", "top"))
    ));
    p.write("src/lib.rs", text);
    assert_eq!(
        callees(&d.tree(&p.root, "src/lib.rs", "top").unwrap()),
        ["far"]
    );
    d.finish();
}

// ---- the sessions ------------------------------------------------------------------------------------------------------------------------

#[test]
fn two_workspaces_at_most_and_a_background_request_does_not_choose_which_goes() {
    let _turn = turn();
    let [a, b, c] = [small("a"), small("b"), small("c")];
    let mut d = Driver::start();
    let top = |d: &mut Driver, p: &Project| {
        assert_eq!(
            callees(&d.tree(&p.root, "src/lib.rs", "top").unwrap()),
            ["below"]
        );
    };
    let peek = |d: &mut Driver, p: &Project| {
        d.request("vnoc/callTree", background(p, "src/lib.rs", "top"))
    };
    assert!(
        not_loaded(peek(&mut d, &a)),
        "a background request loads nothing"
    );
    assert_eq!(counted(&d.stats()), (0, 0, 0, 0, 0));
    top(&mut d, &a);
    top(&mut d, &b);
    // `a` was used longest ago, and a background request of it does not change that
    peek(&mut d, &a).unwrap();
    top(&mut d, &c);
    assert_eq!(counted(&d.stats()), (3, 1, 0, 1, 2));
    assert!(not_loaded(peek(&mut d, &a)));
    peek(&mut d, &b).unwrap();
    peek(&mut d, &c).unwrap();
    d.finish();
}

#[test]
fn a_session_nobody_asked_for_is_dropped_also_when_no_request_comes() {
    let _turn = turn();
    let p = small("idle");
    let mut d = Driver::start();
    d.tree(&p.root, "src/lib.rs", "top").unwrap();
    d.hook("idle", 1500);
    d.tree(&p.root, "src/lib.rs", "top").unwrap();
    // background requests keep asking all the while, and keep nothing
    let started = std::time::Instant::now();
    while started.elapsed() < std::time::Duration::from_millis(3000) {
        let _ = d.request("vnoc/callTree", background(&p, "src/lib.rs", "top"));
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    assert_eq!(
        counted(&d.stats()),
        (1, 1 + counted(&d.stats()).1 - 1, 0, 1, 0)
    );
    assert!(not_loaded(
        d.request("vnoc/callTree", background(&p, "src/lib.rs", "top"))
    ));
    // with no request at all: the worker wakes for it
    d.tree(&p.root, "src/lib.rs", "top").unwrap();
    std::thread::sleep(std::time::Duration::from_millis(2500));
    let stats = d.stats();
    assert_eq!(counted(&stats).4, 0, "{stats}");
    d.finish();
}

#[test]
fn a_background_request_is_answered_at_once_while_another_project_loads() {
    let _turn = turn();
    let [a, b] = [small("loading"), small("asked")];
    let mut d = Driver::start();
    d.hook("load_delay", 4000);
    let loading = d.send_request("vnoc/callTree", tree_params(&a.root, "src/lib.rs", "top"));
    std::thread::sleep(std::time::Duration::from_millis(300));
    let asked = std::time::Instant::now();
    // the project that is loading and one nobody has opened
    for p in [&a, &b] {
        let id = d.send_request("vnoc/callTree", background(p, "src/lib.rs", "top"));
        let (answered, answer) = d.read_response();
        assert_eq!(answered, id, "it did not wait behind the load");
        assert!(not_loaded(answer));
    }
    assert!(asked.elapsed() < std::time::Duration::from_secs(2));
    let (answered, answer) = d.read_response();
    assert_eq!(answered, loading);
    assert_eq!(callees(&answer.unwrap()["root"]), ["below"]);
    d.finish();
}

#[test]
fn a_cancel_while_it_waits_loads_nothing_and_one_while_it_loads_keeps_the_session() {
    let _turn = turn();
    let [a, b] = [small("running"), small("waiting")];
    let mut d = Driver::start();
    d.hook("load_delay", 2000);
    let running = d.send_request("vnoc/callTree", tree_params(&a.root, "src/lib.rs", "top"));
    let waiting = d.send_request("vnoc/callTree", tree_params(&b.root, "src/lib.rs", "top"));
    std::thread::sleep(std::time::Duration::from_millis(500));
    for id in [running, waiting] {
        d.notify("$/cancelRequest", json!({ "id": id }));
    }
    for id in [running, waiting] {
        let (answered, answer) = d.read_response();
        assert_eq!(answered, id);
        assert_eq!(answer.unwrap_err()["code"], -32800);
    }
    assert_eq!(
        counted(&d.stats()),
        (1, 0, 0, 0, 1),
        "`a` is kept, `b` never loaded"
    );
    d.hook("load_delay", 0);
    let top = d.tree(&a.root, "src/lib.rs", "top").unwrap();
    assert_eq!(callees(&top), ["below"]);
    assert_eq!(counted(&d.stats()), (1, 1, 0, 0, 1));
    d.finish();
}

#[test]
fn the_deadline_starts_when_the_session_is_ready() {
    let _turn = turn();
    let p = small("deadline");
    let mut d = Driver::start();
    d.hook("deadline", 10_000);
    d.hook("load_delay", 11_000);
    let top = d.tree(&p.root, "src/lib.rs", "top").unwrap();
    assert_eq!(callees(&top), ["below"], "the load is not counted: {top}");
    assert_eq!(top["marks"], json!([]), "{top}");
    d.hook("deadline", 0);
    let cut = d.tree(&p.root, "src/lib.rs", "top").unwrap();
    assert_eq!(cut["marks"], json!(["incomplete"]), "{cut}");
    d.finish();
}

#[test]
fn a_panic_inside_one_request_does_not_end_the_driver() {
    let _turn = turn();
    let p = small("panic");
    let mut d = Driver::start();
    d.tree(&p.root, "src/lib.rs", "top").unwrap();
    let e = d
        .request("vnoc/test/panic", json!({ "root": p.root }))
        .unwrap_err();
    assert!(e["message"].as_str().unwrap().contains("crashed"), "{e}");
    assert_eq!(counted(&d.stats()).4, 0, "its sessions are forgotten");
    assert_eq!(
        callees(&d.tree(&p.root, "src/lib.rs", "top").unwrap()),
        ["below"]
    );
    d.finish();
}

#[test]
fn a_folder_without_a_manifest_answers_for_the_file_alone_with_a_warning() {
    let _turn = turn();
    let p = Project::new(&[("x.rs", "pub fn top() {\n    below();\n}\n\nfn below() {}\n")]);
    let mut d = Driver::start();
    let answer = d
        .request("vnoc/callTree", tree_params(&p.root, "x.rs", "top"))
        .unwrap();
    assert_eq!(callees(&answer["root"]), ["below"], "{answer}");
    assert!(
        answer["warnings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|w| w.as_str().unwrap().contains("no Cargo.toml")),
        "{answer}"
    );
    d.finish();
}
