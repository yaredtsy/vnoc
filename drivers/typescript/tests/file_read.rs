//! A file read from disk (`root` + `file`) is read as the core reads it (`crates/vnoc/src/source.rs`): a leading byte-order mark is dropped and
//! bytes that are not UTF-8 become U+FFFD. The harness is `common`: any byte on stdout outside a frame fails the test.

mod common;

use common::{Driver, Project};
use serde_json::{Value, json};

/// A def on the first line, so that a mark in front of it would move its columns.
const TEXT: &str = "export const main = () => g(1);\n\nfunction g(x: number) {\n  return x;\n}\n";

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
        ("plain.ts", TEXT),
        ("marked.ts", &format!("\u{feff}{TEXT}")),
    ]);
    let mut d = Driver::start();
    let by_text = d.request("vnoc/outline", json!({ "text": TEXT })).unwrap();
    assert_eq!(by_text["defs"][0]["qualname"], "main");
    assert_eq!(by_text["defs"][0]["range"]["start"]["character"], 0);
    assert_eq!(from_disk(&mut d, &p, "plain.ts"), by_text);
    assert_eq!(from_disk(&mut d, &p, "marked.ts"), by_text);
    d.finish();
}

#[test]
fn a_file_with_a_bad_byte_is_outlined() {
    let p = Project::new(&[]);
    std::fs::write(
        p.root.join("bad.ts"),
        b"export function main() {}\n// caf\xe9\nfunction after() {}\n",
    )
    .unwrap();
    let mut d = Driver::start();
    let out = from_disk(&mut d, &p, "bad.ts");
    assert_eq!(out["defs"][0]["qualname"], "main");
    assert_eq!(out["defs"][1]["qualname"], "after");
    d.finish();
}
