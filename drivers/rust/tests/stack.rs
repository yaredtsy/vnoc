//! The analyzer's stack (docs/43 §4.6): deeply nested files are outlined through the binary, and the driver is still alive after them. A stack
//! overflow aborts the process, so a driver without enough of it would be gone for every file. The files are written when the test runs, not kept.
//!
//! Two settings hold this up. The 64 MiB of every analyzer thread (`stack.rs`) is what parsing and walking need. The engine frees parse trees on a
//! thread it makes itself (`ParseNodeDropper`), which only `RUST_MIN_STACK` reaches (`main` sets it). Without that line its 2 MiB default overflows at
//! 40,000 levels in a release build, and in a debug build, this test's, already at 10,000.

mod common;

use common::{Driver, Project, apply_edits, ask, defs, names, outline};
use serde_json::json;

/// Levels of nesting.
const DEPTH: usize = 10_000;
/// Deep enough that only `RUST_MIN_STACK` saves the engine's own thread.
const DEEPER: usize = 40_000;

/// `sum`: `f() + f() + …`, `terms` terms.
fn plus_chain(terms: usize) -> String {
    let terms = vec!["    f()"; terms].join(" +\n");
    format!("fn f() -> u32 {{\n    1\n}}\n\npub fn sum() -> u32 {{\n{terms}\n}}\n")
}

/// `chain`: `B.m().m()…`, `DEPTH` calls.
fn method_chain() -> String {
    let calls = vec!["        .m()"; DEPTH].join("\n");
    format!(
        "pub struct B;\n\nimpl B {{\n    fn m(self) -> B {{\n        self\n    }}\n}}\n\npub fn chain() -> B {{\n    B\n{calls}\n}}\n"
    )
}

#[test]
fn ten_thousand_levels_are_outlined_and_planned_and_the_driver_lives() {
    let (plus, chain) = (plus_chain(DEPTH), method_chain());
    let p = Project::new(&[("src/plus.rs", &plus), ("src/chain.rs", &chain)]);
    let mut d = Driver::start();

    // by text
    assert_eq!(
        names(&outline(&mut d, &plus)),
        [("f", "function"), ("sum", "function")]
    );
    assert_eq!(
        names(&outline(&mut d, &chain)),
        [
            ("B", "class"),
            ("impl B", "class"),
            ("B::m", "function"),
            ("chain", "function")
        ]
    );

    // by root and file
    for (file, count) in [("src/plus.rs", 2), ("src/chain.rs", 4)] {
        let out = d
            .request(
                "vnoc/outline",
                json!({ "root": p.root.to_str().unwrap(), "file": file }),
            )
            .unwrap_or_else(|e| panic!("{file}: {e}"));
        assert_eq!(defs(&out).len(), count, "{file}");
        assert!(
            out["syntax_errors"].as_array().unwrap().is_empty(),
            "{file}"
        );
    }

    // an ID plan walks the same tree
    for (text, qualname) in [(&plus, "sum"), (&chain, "chain")] {
        let plan = d
            .request(
                "vnoc/planIds",
                json!({ "text": text, "version": 1, "ids": [ask(qualname, 1, "ID1")] }),
            )
            .unwrap();
        assert_eq!(plan["skipped"], json!([]), "{qualname}");
        let after = apply_edits(text, &plan["edits"]);
        let read_back = outline(&mut d, &after);
        let marked: Vec<&str> = defs(&read_back)
            .iter()
            .filter(|x| x["id"] == "ID1")
            .map(|x| x["qualname"].as_str().unwrap())
            .collect();
        assert_eq!(marked, [qualname]);
    }
    let file_plan = d
        .request(
            "vnoc/planFileId",
            json!({ "text": plus, "version": 2, "id": "FILE1" }),
        )
        .unwrap();
    assert_eq!(file_plan["skipped"], json!(null));
    d.finish();
}

#[test]
fn forty_thousand_levels_need_the_engines_own_thread_to_have_the_stack_too() {
    let plus = plus_chain(DEEPER);
    let mut d = Driver::start();
    assert_eq!(
        names(&outline(&mut d, &plus)),
        [("f", "function"), ("sum", "function")]
    );
    // the tree is freed after the answer, on a thread that looks at its queue every 100 ms: an overflow there ends the process a little later
    std::thread::sleep(std::time::Duration::from_secs(2));
    assert_eq!(
        names(&outline(&mut d, "fn f() {}\n")),
        [("f", "function")],
        "still alive"
    );
    d.finish();
}
