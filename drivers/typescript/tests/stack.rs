//! The analyzer's stack (docs/30 §4.1): a file nested ten thousand levels deep is outlined through the binary, and the driver is still alive after
//! it. A stack overflow aborts the process, so a driver on a 2 MiB thread would be gone for every file; the analyzer's own `tests/stack.rs` (H7)
//! measured what each chain needs (4 MiB for the `+` chain, 8 MiB for the method chain). The files are written when the test runs, not kept.

mod common;

use common::{Driver, Project, apply_edits, ask, defs, names, outline};
use serde_json::json;

/// Levels of nesting: what the analyzer measured aborting a 2 MiB thread.
const DEPTH: usize = 10_000;

/// `sum`: `f() + f() + …`, `DEPTH` terms.
fn plus_chain() -> String {
    let terms = vec!["  f()"; DEPTH].join(" +\n");
    format!(
        "function f(): number {{\n  return 1;\n}}\nexport function sum(): number {{\n  return\n{terms};\n}}\n"
    )
}

/// `chain`: `new B().m().m()…`, `DEPTH` calls.
fn method_chain() -> String {
    let calls = vec!["    .m()"; DEPTH].join("\n");
    format!(
        "class B {{\n  m(): B {{\n    return this;\n  }}\n}}\nexport function chain(): B {{\n  return new B()\n{calls};\n}}\n"
    )
}

#[test]
fn a_ten_thousand_term_chain_and_a_ten_thousand_call_chain_are_outlined_and_the_driver_lives() {
    let (plus, chain) = (plus_chain(), method_chain());
    let p = Project::new(&[("src/plus.ts", &plus), ("src/chain.ts", &chain)]);
    let mut d = Driver::start();

    // by text
    assert_eq!(
        names(&outline(&mut d, &plus, Some("plus.ts"))),
        [("f", "function"), ("sum", "function")]
    );
    assert_eq!(
        names(&outline(&mut d, &chain, Some("chain.ts"))),
        [("B", "class"), ("B.m", "function"), ("chain", "function")]
    );

    // by root and file
    for (file, count) in [("src/plus.ts", 2), ("src/chain.ts", 3)] {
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
        let read_back = outline(&mut d, &after, None);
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

    // still alive: a plain request is answered, and the driver ends cleanly
    assert_eq!(
        names(&outline(&mut d, "function f() {}\n", None)),
        [("f", "function")]
    );
    d.finish();
}
