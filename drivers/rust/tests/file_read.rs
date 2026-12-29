//! A file read from disk (`root` + `file`) is read as the core reads it (`crates/vnoc/src/source.rs`): a leading byte-order mark is dropped and
//! bytes that are not UTF-8 become U+FFFD. The harness is `common`: any byte on stdout outside a frame fails the test.

mod common;

use common::{Driver, Project, apply_edits, ask, defs, outline};
use serde_json::{Value, json};

/// A def on the first line, so that a mark in front of it would move its columns.
const TEXT: &str = "pub fn main() {}\n\nfn g(x: u8) -> u8 {\n    x\n}\n";

fn from_disk(d: &mut Driver, p: &Project, file: &str) -> Value {
    d.request(
        "vnoc/outline",
        json!({ "root": p.root.to_str().unwrap(), "file": file }),
    )
    .unwrap_or_else(|e| panic!("{file}: {e}"))
}

#[test]
fn an_outline_from_disk_ignores_a_byte_order_mark() {
    let p = Project::new(&[
        ("src/plain.rs", TEXT),
        ("src/marked.rs", &format!("\u{feff}{TEXT}")),
    ]);
    let mut d = Driver::start();
    let by_text = outline(&mut d, TEXT);
    assert_eq!(by_text["defs"][0]["qualname"], "main");
    assert_eq!(by_text["defs"][0]["range"]["start"]["character"], 0);
    assert_eq!(from_disk(&mut d, &p, "src/plain.rs"), by_text);
    assert_eq!(from_disk(&mut d, &p, "src/marked.rs"), by_text);
    d.finish();
}

/// A text that still has its mark (the core strips it, another caller may not): it is one code unit of line 0, it is no syntax error, and it stays
/// the first thing in the file after a plan.
#[test]
fn a_text_with_a_byte_order_mark_is_read_and_planned_and_keeps_it() {
    let mut d = Driver::start();
    let text = format!("\u{feff}{TEXT}");
    let out = outline(&mut d, &text);
    assert!(out["syntax_errors"].as_array().unwrap().is_empty(), "{out}");
    assert_eq!(defs(&out)[0]["range"]["start"]["character"], 1);
    let plan = d
        .request(
            "vnoc/planIds",
            json!({ "text": text, "version": 1, "ids": [ask("main", 1, "ID1")] }),
        )
        .unwrap();
    // the edits of these tests are applied by columns, where the mark is one of them
    assert_eq!(
        apply_edits(&text, &plan["edits"]),
        format!("\u{feff}/// ID: ID1\n{TEXT}")
    );
    let plan = d
        .request(
            "vnoc/planFileId",
            json!({ "text": text, "version": 1, "id": "FILE1" }),
        )
        .unwrap();
    let after = apply_edits(&text, &plan["edits"]);
    assert_eq!(after, format!("\u{feff}// FileID: FILE1\n{TEXT}"));
    assert_eq!(outline(&mut d, &after)["file_id"], "FILE1");
    d.finish();
}

#[test]
fn a_file_with_a_bad_byte_is_outlined_and_one_that_is_gone_is_named() {
    let p = Project::new(&[]);
    std::fs::write(
        p.root.join("bad.rs"),
        b"fn main() {}\n// caf\xe9\nfn after() {}\n",
    )
    .unwrap();
    let mut d = Driver::start();
    let out = from_disk(&mut d, &p, "bad.rs");
    assert_eq!(out["defs"][0]["qualname"], "main");
    assert_eq!(out["defs"][1]["qualname"], "after");
    let missing = d
        .request(
            "vnoc/outline",
            json!({ "root": p.root.to_str().unwrap(), "file": "gone.rs" }),
        )
        .unwrap_err();
    assert_eq!(missing["code"], -32603);
    assert!(
        missing["message"].as_str().unwrap().contains("gone.rs"),
        "{missing}"
    );
    d.finish();
}
