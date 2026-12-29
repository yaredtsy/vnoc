//! `vnoc/planIds` and `vnoc/planFileId` over the wire: the edits are applied here, as the editor would, and the text is outlined again.
//!
//! The "after" texts are written from the analyzer's `docs/markers.md` (what goes where), not copied from the driver's answer.

mod common;

use common::{Driver, Project, apply_edits, ask, blake3_hex, defs, outline, slice};
use serde_json::{Value, json};

const ID: &str = "ID1";

/// `vnoc/planIds` of `text`, for the `(qualname, occurrence)` pairs, all with the id `ID`.
fn plan_ids(d: &mut Driver, text: &str, wanted: &[(&str, u32)]) -> Value {
    let ids: Vec<Value> = wanted.iter().map(|(q, o)| ask(q, *o, ID)).collect();
    let plan = d
        .request(
            "vnoc/planIds",
            json!({ "text": text, "version": 3, "ids": ids }),
        )
        .unwrap_or_else(|e| panic!("planIds failed: {e}"));
    assert_eq!(plan["version"], 3);
    plan
}

/// The text after planning one def of `text` and applying the edits: the plan wrote it, what it says it wrote is there, and it reads back from that
/// def and no other.
fn planned(d: &mut Driver, text: &str, qualname: &str, occurrence: u32) -> String {
    let plan = plan_ids(d, text, &[(qualname, occurrence)]);
    assert_eq!(plan["skipped"], json!([]), "{plan}");
    assert_eq!(plan["unmatched"], json!([]), "{plan}");
    let after = apply_edits(text, &plan["edits"]);
    assert_eq!(plan["text_hash"], blake3_hex(&after));
    let written = &plan["written"][0];
    assert_eq!(
        slice(&after, &written["span"]),
        written["text"].as_str().unwrap()
    );
    let out = outline(d, &after);
    let mut seen = 0;
    let marked: Vec<(&str, u32)> = defs(&out)
        .iter()
        .filter_map(|def| {
            let name = def["qualname"].as_str().unwrap();
            seen += u32::from(name == qualname);
            (def["id"] == ID).then_some((name, seen))
        })
        .collect();
    assert_eq!(marked, [(qualname, occurrence)], "reads back: {after}");
    after
}

fn skip_reason(plan: &Value) -> &str {
    assert_eq!(plan["edits"], json!([]), "{plan}");
    assert_eq!(plan["skipped"].as_array().unwrap().len(), 1, "{plan}");
    plan["skipped"][0]["reason"].as_str().unwrap()
}

#[test]
fn a_function_gets_a_doc_line_and_after_docs_an_empty_one_first() {
    let mut d = Driver::start();
    assert_eq!(
        planned(&mut d, "fn f() {}\n", "f", 1),
        "/// ID: ID1\nfn f() {}\n"
    );
    assert_eq!(
        planned(&mut d, "/// Parses.\n#[inline]\nfn f() {}\n", "f", 1),
        "/// Parses.\n///\n/// ID: ID1\n#[inline]\nfn f() {}\n"
    );
    // a plain comment is no doc comment
    assert_eq!(
        planned(&mut d, "// note\nfn f() {}\n", "f", 1),
        "// note\n/// ID: ID1\nfn f() {}\n"
    );
    d.finish();
}

#[test]
fn a_method_takes_its_indentation_and_the_second_of_two_is_told_apart() {
    let mut d = Driver::start();
    let text = "impl S {\n    fn m() {}\n}\nimpl S {\n    fn m() {}\n}\n";
    assert_eq!(
        planned(&mut d, text, "S::m", 1),
        "impl S {\n    /// ID: ID1\n    fn m() {}\n}\nimpl S {\n    fn m() {}\n}\n"
    );
    assert_eq!(
        planned(&mut d, text, "S::m", 2),
        "impl S {\n    fn m() {}\n}\nimpl S {\n    /// ID: ID1\n    fn m() {}\n}\n"
    );
    d.finish();
}

#[test]
fn an_impl_and_a_const_take_an_id_of_their_own() {
    let mut d = Driver::start();
    let text = "struct S;\n\nimpl Display for S {\n    fn fmt(&self) {}\n}\n\n/// The most.\nconst MAX: u8 = 9;\n";
    assert_eq!(
        planned(&mut d, text, "impl Display for S", 1),
        "struct S;\n\n/// ID: ID1\nimpl Display for S {\n    fn fmt(&self) {}\n}\n\n/// The most.\nconst MAX: u8 = 9;\n"
    );
    assert_eq!(
        planned(&mut d, text, "MAX", 1),
        "struct S;\n\nimpl Display for S {\n    fn fmt(&self) {}\n}\n\n/// The most.\n///\n/// ID: ID1\nconst MAX: u8 = 9;\n"
    );
    d.finish();
}

#[test]
fn a_block_doc_comment_gets_a_line_inside_it_and_crlf_is_kept() {
    let mut d = Driver::start();
    assert_eq!(
        planned(&mut d, "/**\n * Parses.\n */\nfn f() {}\n", "f", 1),
        "/**\n * Parses.\n *\n * ID: ID1\n */\nfn f() {}\n"
    );
    assert_eq!(
        planned(
            &mut d,
            "/// Parses.\r\nfn f() {}\r\n\r\nfn g() {}\r\n",
            "f",
            1
        ),
        "/// Parses.\r\n///\r\n/// ID: ID1\r\nfn f() {}\r\n\r\nfn g() {}\r\n"
    );
    d.finish();
}

#[test]
fn several_ids_in_one_plan_come_back_in_the_new_texts_coordinates() {
    let mut d = Driver::start();
    let text = "const S: &str = \"\u{1F600}\";\n/// One.\nfn a() {}\n\nstruct B;\nimpl B {\n    fn m() {}\n}\n";
    let plan = plan_ids(&mut d, text, &[("B::m", 1), ("a", 1), ("impl B", 1)]);
    assert_eq!(plan["skipped"], json!([]));
    let after = apply_edits(text, &plan["edits"]);
    assert_eq!(plan["text_hash"], blake3_hex(&after));
    let written = plan["written"].as_array().unwrap();
    assert_eq!(written.len(), 3);
    for w in written {
        assert_eq!(
            slice(&after, &w["span"]),
            w["text"].as_str().unwrap(),
            "{w}"
        );
        assert!(w["text"].as_str().unwrap().contains("ID: ID1"), "{w}");
    }
    let marked: Vec<String> = defs(&outline(&mut d, &after))
        .iter()
        .filter(|x| x["id"] == ID)
        .map(|x| x["qualname"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(marked, ["a", "impl B", "B::m"]);
    d.finish();
}

#[test]
fn what_cannot_be_done_says_why_in_the_words_of_the_other_drivers() {
    let mut d = Driver::start();
    let plan = plan_ids(&mut d, "/// ID: old\nfn f() {}\n", &[("f", 1)]);
    assert_eq!(skip_reason(&plan), "already has an ID");
    let replace = json!([{ "qualname": "f", "occurrence": 1, "id": ID, "replace_existing": true }]);
    let plan = d
        .request(
            "vnoc/planIds",
            json!({ "text": "/// ID: old\nfn f() {}\n", "version": 1, "ids": replace }),
        )
        .unwrap();
    assert_eq!(skip_reason(&plan), "replacing an ID is not supported");

    let plan = plan_ids(&mut d, "fn f() {\n    let x = ;\n}\n", &[("f", 1)]);
    assert_eq!(skip_reason(&plan), "syntax error inside this def");

    let plan = plan_ids(&mut d, "/** One line. */\nfn f() {}\n", &[("f", 1)]);
    assert_eq!(skip_reason(&plan), "no place for an ID");

    let ids = json!([{ "qualname": "f", "occurrence": 1, "id": "closes */ here", "replace_existing": false }]);
    let plan = d
        .request(
            "vnoc/planIds",
            json!({ "text": "fn f() {}\n", "version": 1, "ids": ids }),
        )
        .unwrap();
    assert_eq!(
        skip_reason(&plan),
        "this ID cannot be written into a doc comment"
    );

    // the analyzer's own sentence
    let plan = plan_ids(&mut d, "mod m { fn f() {} }\n", &[("m::f", 1)]);
    assert!(
        skip_reason(&plan).contains("does not start on a line of its own"),
        "{plan}"
    );
    d.finish();
}

#[test]
fn a_def_that_is_not_listed_is_unmatched_and_occurrence_zero_is_refused() {
    let mut d = Driver::start();
    let text = "macro_rules! m {\n    () => {};\n}\nfn f() {}\n";
    let plan = plan_ids(&mut d, text, &[("g", 1), ("f", 2), ("m!", 1), ("f", 1)]);
    let unmatched: Vec<&str> = plan["unmatched"]
        .as_array()
        .unwrap()
        .iter()
        .map(|u| u["qualname"].as_str().unwrap())
        .collect();
    assert_eq!(unmatched, ["g", "f", "m!"]);
    assert_eq!(plan["written"].as_array().unwrap().len(), 1);
    assert_eq!(plan["skipped"], json!([]));
    let e = d
        .request(
            "vnoc/planIds",
            json!({ "text": text, "version": 1, "ids": [ask("f", 0, ID)] }),
        )
        .unwrap_err();
    assert_eq!(e["code"], -32602);
    d.finish();
}

/// `fn gen` is a name until 2021 and an error in 2024: the plan parses with the edition of the request's `root` and `file`.
#[test]
fn a_plan_parses_with_the_edition_of_the_files_manifest() {
    let p = Project::new(&[(
        "Cargo.toml",
        "[package]\nname = \"p\"\nedition = \"2021\"\n",
    )]);
    let mut d = Driver::start();
    let text = "fn gen() {}\n";
    let ids = json!([ask("gen", 1, ID)]);
    let rooted = d
        .request(
            "vnoc/planIds",
            json!({ "text": text, "version": 1, "ids": ids, "file": "src/lib.rs", "root": p.root.to_str().unwrap() }),
        )
        .unwrap();
    assert_eq!(rooted["skipped"], json!([]), "{rooted}");
    assert_eq!(
        apply_edits(text, &rooted["edits"]),
        "/// ID: ID1\nfn gen() {}\n"
    );
    // without a root it is the latest edition, where `gen` is a keyword: no such def
    let bare = d
        .request(
            "vnoc/planIds",
            json!({ "text": text, "version": 1, "ids": ids, "file": "src/lib.rs" }),
        )
        .unwrap();
    assert_eq!(bare["edits"], json!([]), "{bare}");
    d.finish();
}

// ---- the file's ID --------------------------------------------------------------------------------------------------------------------------

/// The text after `vnoc/planFileId`, and the plan: the `written` span is the `FileID` line, and the outline reads it back.
fn plan_file(d: &mut Driver, text: &str) -> (String, Value) {
    let plan = d
        .request(
            "vnoc/planFileId",
            json!({ "text": text, "version": 4, "id": "FILE1" }),
        )
        .unwrap();
    assert_eq!(plan["version"], 4);
    let after = apply_edits(text, &plan["edits"]);
    assert_eq!(plan["text_hash"], blake3_hex(&after));
    let line = plan["written"]["text"].as_str().unwrap();
    assert_eq!(line.trim_end(), "// FileID: FILE1");
    assert_eq!(slice(&after, &plan["written"]["span"]), line);
    assert_eq!(outline(d, &after)["file_id"], "FILE1", "{after}");
    (after, plan)
}

#[test]
fn the_header_goes_above_the_crate_docs_and_never_into_them() {
    let mut d = Driver::start();
    let (after, _) = plan_file(&mut d, "//! What this is.\n\nfn f() {}\n");
    assert_eq!(
        after,
        "// FileID: FILE1\n\n//! What this is.\n\nfn f() {}\n"
    );
    // under a licence, after an empty `//` line, so that `rustfmt` does not join the two
    let (after, _) = plan_file(&mut d, "// Licence.\n\n//! Docs.\n");
    assert_eq!(after, "// Licence.\n//\n// FileID: FILE1\n\n//! Docs.\n");
    d.finish();
}

#[test]
fn an_empty_file_a_licence_with_crlf_and_a_last_line_without_a_break() {
    let mut d = Driver::start();
    assert_eq!(plan_file(&mut d, "").0, "// FileID: FILE1\n");
    assert_eq!(
        plan_file(&mut d, "// Licence.\r\n\r\nfn f() {}\r\n").0,
        "// Licence.\r\n//\r\n// FileID: FILE1\r\n\r\nfn f() {}\r\n"
    );
    assert_eq!(
        plan_file(&mut d, "// Licence.").0,
        "// Licence.\n//\n// FileID: FILE1\n"
    );
    d.finish();
}

#[test]
fn a_file_that_has_a_file_id_and_an_id_that_cannot_be_written_are_skipped() {
    let mut d = Driver::start();
    for (text, id, why) in [
        (
            "// FileID: old\nfn f() {}\n",
            "FILE1",
            "already has a FileID",
        ),
        ("", " padded ", "starts or ends with a space"),
    ] {
        let plan = d
            .request(
                "vnoc/planFileId",
                json!({ "text": text, "version": 1, "id": id }),
            )
            .unwrap();
        assert_eq!(plan["edits"], json!([]));
        assert!(plan["written"].is_null());
        assert!(plan["skipped"].as_str().unwrap().contains(why), "{plan}");
        assert_eq!(plan["text_hash"], blake3_hex(text));
    }
    d.finish();
}
