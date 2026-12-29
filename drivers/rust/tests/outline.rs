//! The driver as a process, spoken to over its wire (the handshake, `outline`). The harness is also the stdout guard: any byte on stdout that is not
//! inside a `Content-Length` frame fails the test.
//!
//! The expected names are written from the analyzer's `docs/qualnames.md` ("What is a def"), and the kinds from docs/43 §3, not copied from the
//! driver's answer.

mod common;

use common::{Driver, Project, defs, errors, names, outline};
use serde_json::{Value, json};
use vnoc_domain::{LocationKey, RepoPath, occurrences};

/// `(qualname, parent, parent_kind)` of each def.
fn parents(outline: &Value) -> Vec<(&str, &str, Option<&str>)> {
    defs(outline)
        .iter()
        .map(|d| {
            (
                d["qualname"].as_str().unwrap(),
                d["parent"].as_str().unwrap(),
                d["parent_kind"].as_str(),
            )
        })
        .collect()
}

/// Every kind of def the analyzer gives, and what is no def.
const EVERY_KIND: &str = "\
fn free() {}
async fn later() {}
struct S;
union U {
    a: u8,
}
enum E {
    A,
}
trait T {
    const C: u8;
    fn required(&self);
    fn provided(&self) {}
}
type Alias = u8;
mod inline {
    fn in_module() {}
}
mod in_a_file;
const LIMIT: u8 = 1;
static COUNT: u8 = 0;
const _: () = ();
extern \"C\" {
    fn foreign();
}
impl S {
    const ZERO: u8 = 0;
    fn new() -> S {
        let c = || 1;
        S
    }
}
macro_rules! gone {
    () => {};
}
";

#[test]
fn the_handshake_announces_what_the_driver_can_do() {
    let d = Driver::start();
    assert_eq!(d.init["protocol"], 1);
    assert_eq!(d.init["name"], "rust");
    assert_eq!(d.init["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(d.init["files"]["extensions"], json!(["rs"]));
    assert!(
        d.init["files"].get("skipDirs").is_none(),
        "`target` is a module name like any other (docs/43 §4.7)"
    );
    let capabilities = &d.init["capabilities"];
    assert_eq!(capabilities["outline"], true);
    assert_eq!(capabilities["ids.plan"], true);
    assert_eq!(capabilities["ids.file"], true);
    assert_eq!(capabilities["callTree"], true);
    assert_eq!(capabilities["environmentInputs"], false);
    d.finish();
}

#[test]
fn a_protocol_it_does_not_speak_is_refused_with_a_reason() {
    let mut d = Driver::spawn();
    let refused = d
        .request("initialize", json!({ "protocol": 2 }))
        .unwrap_err();
    assert_eq!(refused["code"], -32600);
    assert!(
        refused["message"].as_str().unwrap().contains("protocol 1"),
        "{refused}"
    );
    assert!(!d.exited_cleanly(), "and the driver stops");
}

#[test]
fn a_request_before_initialized_ends_the_driver() {
    let mut d = Driver::spawn();
    d.request("initialize", json!({ "protocol": 1 }))
        .expect("the handshake answers");
    // no `initialized`: the next message is not the one the handshake waits for
    d.send_request("vnoc/outline", json!({ "text": "" }));
    assert!(d.stdout_is_closed(), "no answer: the driver stopped");
    assert!(!d.exited_cleanly());
}

#[test]
fn unknown_messages_and_bad_params_get_their_codes() {
    let mut d = Driver::start();
    d.notify("$/somethingNew", json!({ "x": 1 }));
    let e = d.request("vnoc/callTree", json!({})).unwrap_err();
    assert_eq!(e["code"], -32602, "{e}");
    for method in ["vnoc/doesNotExist", "vnoc/environmentInputs"] {
        let e = d.request(method, json!({})).unwrap_err();
        assert_eq!(e["code"], -32601, "{method}");
    }
    for params in [json!({}), json!({ "text": "x", "fingerprints": true })] {
        let e = d.request("vnoc/outline", params).unwrap_err();
        assert_eq!(e["code"], -32602);
    }
    assert_eq!(
        defs(&outline(&mut d, "fn f() {}\n")).len(),
        1,
        "still alive and answering"
    );
    d.finish();
}

#[test]
fn every_kind_is_a_box_or_a_function_and_a_macro_is_left_out() {
    let mut d = Driver::start();
    let out = outline(&mut d, EVERY_KIND);
    assert_eq!(
        names(&out),
        [
            ("free", "function"),
            ("later", "function"),
            ("S", "class"),
            ("U", "class"),
            ("E", "class"),
            ("T", "class"),
            ("T::C", "function"),
            ("T::required", "function"),
            ("T::provided", "function"),
            ("Alias", "class"),
            ("inline", "class"),
            ("inline::in_module", "function"),
            ("LIMIT", "function"),
            ("COUNT", "function"),
            ("foreign", "function"),
            ("impl S", "class"),
            ("S::ZERO", "function"),
            ("S::new", "function"),
        ],
        "no `mod in_a_file;`, `const _`, closure or `gone!`"
    );
    assert_eq!(errors(&out), 0, "{out}");
    d.finish();
}

#[test]
fn a_method_belongs_to_the_impl_it_is_written_in_also_when_two_spell_one_type() {
    let mut d = Driver::start();
    let text = "\
struct S;
impl S {
    fn m() {}
}
macro_rules! between {
    () => {};
}
impl S {
    fn m() {
        fn inner() {}
        const DEEP: u8 = {
            fn deeper() {}
            1
        };
    }
}
mod a {
    impl std::fmt::Display for super::S {
        fn fmt(&self) {}
    }
}
";
    let out = outline(&mut d, text);
    assert_eq!(
        parents(&out),
        [
            ("S", "", None),
            ("impl S", "", None),
            ("S::m", "impl S", Some("class")),
            ("impl S", "", None),
            ("S::m", "impl S", Some("class")),
            ("S::m::{fn}::inner", "S::m", Some("function")),
            ("S::m::{fn}::DEEP", "S::m", Some("function")),
            (
                "S::m::{fn}::DEEP::deeper",
                "S::m::{fn}::DEEP",
                Some("function")
            ),
            ("a", "", None),
            ("a::impl Display for S", "a", Some("class")),
            (
                "a::<S as Display>::fmt",
                "a::impl Display for S",
                Some("class")
            ),
        ],
        "the parent is resolved in the analyzer's list, where the unlisted macro still stands"
    );
    // the second method's parent is the second impl: the nearest one of that name above it, as the core takes it (index/tree.rs)
    let lines: Vec<u64> = defs(&out)
        .iter()
        .map(|d| d["range"]["start"]["line"].as_u64().unwrap())
        .collect();
    assert!(lines[3] > lines[2] && lines[4] > lines[3], "{lines:?}");
    d.finish();
}

#[test]
fn every_qualname_round_trips_as_a_location_key() {
    let mut d = Driver::start();
    let text = format!(
        "{EVERY_KIND}impl From<fn() -> u8> for S {{ fn from(f: fn() -> u8) -> S {{ S }} }}\nimpl<T> Tr<{{ N + 1 }}> for [T] {{ fn m() {{}} }}\n"
    );
    let out = outline(&mut d, &text);
    let qualnames: Vec<&str> = defs(&out)
        .iter()
        .map(|d| d["qualname"].as_str().unwrap())
        .collect();
    assert!(qualnames.contains(&"<S as From<fn() -> u8>>::from"));
    assert!(qualnames.contains(&"impl Tr<{N + 1}> for [T]"));
    let path = RepoPath::new("src/lib.rs").unwrap();
    for (qualname, occurrence) in qualnames.iter().zip(occurrences(qualnames.iter().copied())) {
        let key = LocationKey::new(path.clone(), *qualname, occurrence + 1).unwrap();
        assert_eq!(key.to_string().parse::<LocationKey>().unwrap(), key);
    }
    d.finish();
}

#[test]
fn a_def_starts_at_its_first_doc_comment_or_attribute_and_columns_are_utf16() {
    let mut d = Driver::start();
    // an emoji is two UTF-16 code units
    let text = "// plain\n/// \u{1F600} docs\n#[inline]\nfn f() {}\nconst S: &str = \"\u{1F30D}\"; fn after(a: u8, mut b: u8) {}\n";
    let out = outline(&mut d, text);
    let v = defs(&out);
    assert_eq!(v[0]["range"]["start"], json!({ "line": 1, "character": 0 }));
    assert_eq!(v[0]["range"]["end"], json!({ "line": 3, "character": 9 }));
    // `const S: &str = "` is 17 units, the globe 2, `";` 2
    assert_eq!(v[1]["range"]["end"], json!({ "line": 4, "character": 21 }));
    assert_eq!(
        v[2]["range"]["start"],
        json!({ "line": 4, "character": 22 })
    );
    assert_eq!(v[2]["params"], json!(["a", "mut b"]));
    d.finish();
}

#[test]
fn crlf_line_ends_change_neither_the_defs_nor_their_lines() {
    let mut d = Driver::start();
    let text = "/// Docs.\n/// ID: one\nfn f() {}\n\nimpl S {\n    fn m(&self) {}\n}\n";
    let lf = outline(&mut d, text);
    let crlf = outline(&mut d, &text.replace('\n', "\r\n"));
    assert_eq!(lf, crlf, "no def ends after its line's `\\r`");
    assert_eq!(defs(&crlf)[0]["id"], "one");
    d.finish();
}

#[test]
fn a_def_that_has_a_marker_gives_its_id_and_a_neighbour_does_not() {
    let mut d = Driver::start();
    let out = outline(
        &mut d,
        "// FileID: file-1\n\n/// Adds.\n/// ID: add-1\nfn a() {}\n\n// ID: not a doc comment\nfn b() {}\n",
    );
    let v = defs(&out);
    assert_eq!(v[0]["id"], "add-1");
    assert!(v[1]["id"].is_null());
    assert_eq!(out["file_id"], "file-1");
    d.finish();
}

#[test]
fn broken_code_is_outlined_and_the_def_with_the_error_is_flagged() {
    let mut d = Driver::start();
    let out = outline(
        &mut d,
        "fn first() {}\n\nfn broken() {\n    let x = ;\n}\n\nfn after() {}\nimpl for S { fn lost() {} }\n",
    );
    assert!(errors(&out) > 0);
    let flags: Vec<(&str, bool)> = defs(&out)
        .iter()
        .map(|d| {
            (
                d["qualname"].as_str().unwrap(),
                d["syntax_error"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        flags,
        [("first", false), ("broken", true), ("after", false)],
        "the items of an impl whose header cannot be read are not defs"
    );
    // a file being typed: nothing is closed
    let out = outline(&mut d, "mod m {\n    fn inner( {\n");
    assert!(errors(&out) > 0);
    assert_eq!(defs(&out)[0]["qualname"], "m");
    assert_eq!(defs(&out)[0]["syntax_error"], true);
    d.finish();
}

/// `async` is a name in 2015 only and `gen` until 2024, so this text is read in three ways (2018 and 2021 parse alike: `src/edition.rs` tells them
/// apart).
const BY_EDITION: &str = "fn gen() {}\nfn async() {}\n";

/// The edition a driver read [`BY_EDITION`] with, told from the lines its errors are on.
fn edition_of(outline: &Value) -> &'static str {
    let mut lines: Vec<u64> = outline["syntax_errors"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["range"]["start"]["line"].as_u64().unwrap())
        .collect();
    lines.sort_unstable();
    lines.dedup();
    match lines.as_slice() {
        [] => "2015",
        [1] => "2018 or 2021",
        [0, 1] => "2024",
        other => panic!("errors on lines {other:?}: {outline}"),
    }
}

/// The rules themselves are tested in `src/edition.rs`; here: that the edition of the request's `root` and `file` reaches the parser, for a text
/// and for a file read from disk.
#[test]
fn the_edition_of_the_files_manifest_is_the_one_that_parses_it() {
    let package = |edition: &str| format!("[package]\nname = \"p\"\n{edition}\n");
    let p = Project::new(&[
        (
            "Cargo.toml",
            "[workspace]\nmembers = [\"b\"]\n[workspace.package]\nedition = \"2021\"\n",
        ),
        ("old/Cargo.toml", &package("")),
        ("old/src/lib.rs", BY_EDITION),
        ("a/Cargo.toml", &package("edition = \"2018\"")),
        ("a/src/lib.rs", BY_EDITION),
        ("b/Cargo.toml", &package("edition.workspace = true")),
        ("b/src/lib.rs", BY_EDITION),
        ("bad/Cargo.toml", "not toml ["),
        ("bad/src/lib.rs", BY_EDITION),
        ("loose.rs", BY_EDITION),
    ]);
    let mut d = Driver::start();
    let root = p.root.to_str().unwrap();
    for (file, edition) in [
        ("old/src/lib.rs", "2015"),
        ("a/src/lib.rs", "2018 or 2021"),
        ("b/src/lib.rs", "2018 or 2021"),
        // unreadable, and a workspace-only manifest: the latest
        ("bad/src/lib.rs", "2024"),
        ("loose.rs", "2024"),
    ] {
        let by_text = d
            .request(
                "vnoc/outline",
                json!({ "text": BY_EDITION, "root": root, "file": file }),
            )
            .unwrap();
        assert_eq!(edition_of(&by_text), edition, "{file}");
        let from_disk = d
            .request("vnoc/outline", json!({ "root": root, "file": file }))
            .unwrap();
        assert_eq!(from_disk, by_text, "{file}");
    }
    // no root (an older core), no file, a file that leaves the root: the latest
    for params in [
        json!({ "text": BY_EDITION, "file": "old/src/lib.rs" }),
        json!({ "text": BY_EDITION, "root": root }),
        json!({ "text": BY_EDITION, "root": p.path("a").to_str().unwrap(), "file": "../old/src/lib.rs" }),
    ] {
        let out = d.request("vnoc/outline", params).unwrap();
        assert_eq!(edition_of(&out), "2024", "{out}");
    }
    d.finish();
}
