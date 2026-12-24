//! `vnoc/planIds` and `vnoc/planFileId` over the wire: the edits are applied here, as the editor would, and the text is outlined again.
//!
//! The "after" texts are written from the analyzer's `docs/markers.md` (what goes where), not copied from the driver's answer.

mod common;

use common::{Driver, apply_edits, ask, blake3_hex, defs, outline, slice};
use serde_json::{Value, json};

const ID: &str = "ID1";

fn fixture(name: &str) -> String {
    let path = ["tests", "fixtures", name].iter().fold(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")),
        |p, piece| p.join(piece),
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// `vnoc/planIds` of `text` (as the file `file`, when given), for the `(qualname, occurrence)` pairs, all with the id `ID`.
fn plan_ids(d: &mut Driver, text: &str, file: Option<&str>, wanted: &[(&str, u32)]) -> Value {
    let ids: Vec<Value> = wanted.iter().map(|(q, o)| ask(q, *o, ID)).collect();
    let mut params = json!({ "text": text, "version": 3, "ids": ids });
    if let Some(file) = file {
        params["file"] = json!(file);
    }
    let plan = d
        .request("vnoc/planIds", params)
        .unwrap_or_else(|e| panic!("planIds failed: {e}"));
    assert_eq!(plan["version"], 3);
    plan
}

/// The text after planning one def of `text` and applying the edits; the plan must have written it.
fn planned(d: &mut Driver, text: &str, qualname: &str) -> String {
    let plan = plan_ids(d, text, None, &[(qualname, 1)]);
    assert_eq!(plan["skipped"], json!([]), "{plan}");
    assert_eq!(plan["unmatched"], json!([]));
    let after = apply_edits(text, &plan["edits"]);
    assert_eq!(plan["text_hash"], blake3_hex(&after));
    assert_eq!(defs(&outline(d, &after, None))[0]["id"], ID, "reads back");
    after
}

fn skip_reason(plan: &Value) -> &str {
    assert_eq!(plan["edits"], json!([]), "{plan}");
    assert_eq!(plan["skipped"].as_array().unwrap().len(), 1, "{plan}");
    plan["skipped"][0]["reason"].as_str().unwrap()
}

#[test]
fn a_block_without_tags_gets_the_line_before_its_closing_line() {
    let mut d = Driver::start();
    let after = planned(&mut d, "/**\n * Parses.\n */\nfunction f() {}\n", "f");
    assert_eq!(after, "/**\n * Parses.\n * ID: ID1\n */\nfunction f() {}\n");
    d.finish();
}

#[test]
fn a_wrapped_function_gets_its_id_above_the_const_that_holds_it() {
    let mut d = Driver::start();
    let after = planned(
        &mut d,
        "import { fn } from \"./fn\";\n\n/** Notes one event. */\nconst record = fn(\"record\")(function* () {\n  run();\n});\n",
        "record",
    );
    assert!(
        after.ends_with("*/\nconst record = fn(\"record\")(function* () {\n  run();\n});\n"),
        "the marker is in the block above, the code is as it was: {after}"
    );
    let after = planned(
        &mut d,
        "import { wrap } from \"./wrap\";\n\nconst save = wrap(() => {\n  run();\n});\n",
        "save",
    );
    assert_eq!(
        after,
        "import { wrap } from \"./wrap\";\n\n/** ID: ID1 */\nconst save = wrap(() => {\n  run();\n});\n"
    );
    d.finish();
}

#[test]
fn a_block_with_tags_gets_the_line_before_the_first_tag() {
    let mut d = Driver::start();
    let after = planned(
        &mut d,
        "/**\n * Parses.\n *\n * @param a the thing\n * @returns it\n */\nfunction f(a) {}\n",
        "f",
    );
    assert_eq!(
        after,
        "/**\n * Parses.\n *\n * ID: ID1\n * @param a the thing\n * @returns it\n */\nfunction f(a) {}\n",
        "a blank ` *` line stays above the marker, so the marker ends the description"
    );
    let after = planned(
        &mut d,
        "/**\n * Parses.\n * @param a\n */\nfunction f(a) {}\n",
        "f",
    );
    assert_eq!(
        after,
        "/**\n * Parses.\n * ID: ID1\n * @param a\n */\nfunction f(a) {}\n"
    );
    d.finish();
}

#[test]
fn a_one_line_block_is_rewritten_over_four_lines() {
    let mut d = Driver::start();
    let after = planned(&mut d, "/** Parses. */\nfunction f() {}\n", "f");
    assert_eq!(after, "/**\n * Parses.\n * ID: ID1\n */\nfunction f() {}\n");
    d.finish();
}

#[test]
fn a_one_line_block_with_an_emoji_is_edited_by_utf16_columns() {
    let mut d = Driver::start();
    // the edit replaces the comment: its range ends after a character that is two UTF-16 units
    let after = planned(&mut d, "/** \u{1F600} Parses. */\nfunction f() {}\n", "f");
    assert_eq!(
        after,
        "/**\n * \u{1F600} Parses.\n * ID: ID1\n */\nfunction f() {}\n"
    );
    d.finish();
}

#[test]
fn no_block_gets_a_new_one_line_block_with_the_defs_own_indentation() {
    let mut d = Driver::start();
    let after = planned(&mut d, "function f() {}\n", "f");
    assert_eq!(after, "/** ID: ID1 */\nfunction f() {}\n");
    let text = "class C {\n  m() {}\n}\n";
    let plan = plan_ids(&mut d, text, None, &[("C.m", 1)]);
    assert_eq!(
        apply_edits(text, &plan["edits"]),
        "class C {\n  /** ID: ID1 */\n  m() {}\n}\n"
    );
    d.finish();
}

#[test]
fn a_new_block_goes_below_a_plain_comment_and_above_a_decorator() {
    let mut d = Driver::start();
    let text = "// helper\n@sealed\nclass C {}\n";
    let plan = plan_ids(&mut d, text, None, &[("C", 1)]);
    assert_eq!(
        apply_edits(text, &plan["edits"]),
        "// helper\n/** ID: ID1 */\n@sealed\nclass C {}\n"
    );
    d.finish();
}

#[test]
fn the_files_line_ending_is_kept() {
    let mut d = Driver::start();
    let text = "/**\r\n * Parses.\r\n */\r\nfunction f() {}\r\n";
    let plan = plan_ids(&mut d, text, None, &[("f", 1)]);
    assert_eq!(
        apply_edits(text, &plan["edits"]),
        "/**\r\n * Parses.\r\n * ID: ID1\r\n */\r\nfunction f() {}\r\n"
    );
    d.finish();
}

#[test]
fn a_def_that_does_not_start_its_line_is_skipped_with_the_analyzers_sentence() {
    let mut d = Driver::start();
    // two declarators of one `const`: each def is its declarator, and neither starts the line (analyzer markers.md says "the second"; the code skips both)
    let text = "const a = () => 1, b = () => 2;\nfunction own() {}\n";
    let plan = plan_ids(&mut d, text, None, &[("a", 1), ("b", 1), ("own", 1)]);
    assert_eq!(plan["written"].as_array().unwrap().len(), 1);
    assert_eq!(plan["written"][0]["qualname"], "own");
    let skipped = plan["skipped"].as_array().unwrap();
    assert_eq!(skipped.len(), 2);
    assert_eq!(skipped[0]["qualname"], "a");
    assert_eq!(skipped[1]["qualname"], "b");
    assert_eq!(skipped[1]["occurrence"], 1);
    for s in skipped {
        assert_eq!(
            s["reason"],
            "the definition does not start on a line of its own, and code is never reformatted to make room"
        );
    }
    // the code is never reformatted to make room: the only edit is the one above `own`
    assert_eq!(
        apply_edits(text, &plan["edits"]),
        "const a = () => 1, b = () => 2;\n/** ID: ID1 */\nfunction own() {}\n"
    );
    d.finish();
}

#[test]
fn a_directive_above_a_def_with_no_block_is_not_moved() {
    let mut d = Driver::start();
    let text = "// eslint-disable-next-line no-console\nfunction noisy() {}\n";
    let plan = plan_ids(&mut d, text, None, &[("noisy", 1)]);
    let reason = skip_reason(&plan);
    assert!(reason.contains("applies to its first line"), "{reason}");
    // with a block of its own the line goes into the block, and the directive stays where it is
    let text = "/** Noise. */\n// eslint-disable-next-line no-console\nfunction noisy() {}\n";
    let plan = plan_ids(&mut d, text, None, &[("noisy", 1)]);
    assert_eq!(plan["skipped"], json!([]));
    assert_eq!(
        apply_edits(text, &plan["edits"]),
        "/**\n * Noise.\n * ID: ID1\n */\n// eslint-disable-next-line no-console\nfunction noisy() {}\n"
    );
    d.finish();
}

#[test]
fn a_def_that_has_an_id_is_skipped_in_the_words_of_the_other_drivers() {
    let mut d = Driver::start();
    let text = "/**\n * ID: old\n */\nfunction f() {}\n";
    let plan = plan_ids(&mut d, text, None, &[("f", 1)]);
    assert_eq!(skip_reason(&plan), "already has an ID");
    let replace = json!([{ "qualname": "f", "occurrence": 1, "id": ID, "replace_existing": true }]);
    let plan = d
        .request(
            "vnoc/planIds",
            json!({ "text": text, "version": 1, "ids": replace }),
        )
        .unwrap();
    assert_eq!(skip_reason(&plan), "replacing an ID is not supported");
    d.finish();
}

#[test]
fn an_id_that_cannot_be_written_and_a_block_that_cannot_be_edited_are_skipped() {
    let mut d = Driver::start();
    let ids = json!([{ "qualname": "f", "occurrence": 1, "id": "closes */ here", "replace_existing": false }]);
    let plan = d
        .request(
            "vnoc/planIds",
            json!({ "text": "function f() {}\n", "version": 1, "ids": ids }),
        )
        .unwrap();
    assert_eq!(
        skip_reason(&plan),
        "this ID cannot be written into a JSDoc comment"
    );
    // a line of the block without its `*`: not edited, and no second block is stacked below it
    let text = "/**\n * Doc.\n   no star\n */\nfunction f() {}\n";
    let plan = plan_ids(&mut d, text, None, &[("f", 1)]);
    assert_eq!(skip_reason(&plan), "no place for an ID");
    d.finish();
}

#[test]
fn a_def_with_a_syntax_error_in_it_is_skipped() {
    let mut d = Driver::start();
    let text = "/**\n * Doc.\n */\nfunction broken() {\n  const x = ;\n}\n";
    let out = outline(&mut d, text, None);
    assert_eq!(defs(&out)[0]["syntax_error"], true, "{out}");
    let plan = plan_ids(&mut d, text, None, &[("broken", 1)]);
    assert_eq!(skip_reason(&plan), "syntax error inside this def");
    d.finish();
}

#[test]
fn a_def_that_is_not_there_is_unmatched_and_occurrence_zero_is_refused() {
    let mut d = Driver::start();
    let text = "function f() {}\n";
    let plan = plan_ids(&mut d, text, None, &[("g", 1), ("f", 2), ("f", 1)]);
    assert_eq!(plan["unmatched"].as_array().unwrap().len(), 2);
    assert_eq!(plan["unmatched"][0]["qualname"], "g");
    assert_eq!(plan["unmatched"][1]["occurrence"], 2);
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

/// What the core sends for a `.tsx` editor buffer (docs/30 §4.8): the buffer as `text`, and the file it is the buffer of, in all three text requests.
#[test]
fn a_tsx_buffer_sent_as_text_and_file_is_outlined_and_planned_as_tsx() {
    let mut d = Driver::start();
    let text = fixture("component.tsx");
    let file = Some("src/ui/component.tsx");
    let out = outline(&mut d, &text, file);
    assert!(out["syntax_errors"].as_array().unwrap().is_empty(), "{out}");
    assert_eq!(defs(&out).len(), 3);

    let wanted = [("Widget", 1), ("Widget.render", 1), ("Label", 1)];
    let plan = plan_ids(&mut d, &text, file, &wanted);
    assert_eq!(plan["skipped"], json!([]), "{plan}");
    assert_eq!(plan["unmatched"], json!([]), "{plan}");
    assert_eq!(plan["written"].as_array().unwrap().len(), 3, "{plan}");
    let after = apply_edits(&text, &plan["edits"]);
    assert_eq!(plan["text_hash"], blake3_hex(&after));
    let again = outline(&mut d, &after, file);
    assert!(again["syntax_errors"].as_array().unwrap().is_empty());
    assert!(defs(&again).iter().all(|def| def["id"] == ID), "{again}");

    // the header does not depend on the dialect, but the request carries the file all the same
    let header = d
        .request(
            "vnoc/planFileId",
            json!({ "text": text, "file": "src/ui/component.tsx", "version": 4, "id": "FILE1" }),
        )
        .unwrap();
    assert_eq!(header["skipped"], Value::Null, "{header}");
    assert_eq!(header["written"]["text"], "// FileID: FILE1\n");

    // the same buffer with no file, or as `.ts`, is the syntax error it always was
    let as_ts = plan_ids(&mut d, &text, Some("src/ui/component.ts"), &wanted);
    assert!(!as_ts["skipped"].as_array().unwrap().is_empty(), "{as_ts}");
    d.finish();
}

#[test]
fn a_getter_and_its_setter_are_told_apart_by_their_occurrence() {
    let mut d = Driver::start();
    let text = "class C {\n  get x() { return 1; }\n  set x(v: number) {}\n}\n";
    let plan = plan_ids(&mut d, text, None, &[("C.x", 2)]);
    assert_eq!(
        apply_edits(text, &plan["edits"]),
        "class C {\n  get x() { return 1; }\n  /** ID: ID1 */\n  set x(v: number) {}\n}\n",
        "the setter is occurrence 2"
    );
    d.finish();
}

#[test]
fn several_ids_in_one_plan_come_back_in_the_new_texts_coordinates() {
    let mut d = Driver::start();
    let text = "const s = \"\u{1F600}\";\n/** One. */\nfunction a() {}\n\nclass B {\n  m() {}\n}\n";
    let plan = plan_ids(&mut d, text, None, &[("B.m", 1), ("a", 1), ("B", 1)]);
    assert_eq!(plan["skipped"], json!([]));
    let after = apply_edits(text, &plan["edits"]);
    assert_eq!(plan["text_hash"], blake3_hex(&after));
    // each `written` span reads back, in the text with every edit applied, as the text that was inserted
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
    let again = outline(&mut d, &after, None);
    let ids: Vec<(&str, &str)> = defs(&again)
        .iter()
        .map(|x| (x["qualname"].as_str().unwrap(), x["id"].as_str().unwrap()))
        .collect();
    assert_eq!(ids, [("a", ID), ("B", ID), ("B.m", ID)]);
    d.finish();
}

#[test]
fn the_dialect_of_a_plan_is_the_files() {
    let mut d = Driver::start();
    let text = "function f() {\n  return <div />;\n}\n";
    let plan_tsx = plan_ids(&mut d, text, Some("a.tsx"), &[("f", 1)]);
    assert_eq!(plan_tsx["skipped"], json!([]), "{plan_tsx}");
    assert_eq!(
        apply_edits(text, &plan_tsx["edits"]),
        "/** ID: ID1 */\nfunction f() {\n  return <div />;\n}\n"
    );
    // a text with no file is a `.ts` buffer: the JSX is a syntax error
    let plan_ts = plan_ids(&mut d, text, None, &[("f", 1)]);
    assert_eq!(skip_reason(&plan_ts), "syntax error inside this def");
    // a file that is not the language's is named
    let e = d
        .request(
            "vnoc/planIds",
            json!({ "text": text, "version": 1, "ids": [], "file": "a.txt" }),
        )
        .unwrap_err();
    assert_eq!(e["code"], -32602);
    assert!(e["message"].as_str().unwrap().contains("a.txt"), "{e}");
    d.finish();
}

#[test]
fn every_fixture_takes_an_id_on_each_def_that_owns_its_line_and_the_others_say_why() {
    let mut d = Driver::start();
    for name in [
        "functions.ts",
        "classes.ts",
        "arrows.ts",
        "object_literals.ts",
        "names.ts",
        "types.ts",
        "component.tsx",
        "plain.js",
        "declarations.d.ts",
    ] {
        let text = fixture(name);
        let before = outline(&mut d, &text, Some(name));
        let mut count = std::collections::HashMap::new();
        let wanted: Vec<(String, u32)> = defs(&before)
            .iter()
            .map(|x| {
                let q = x["qualname"].as_str().unwrap().to_string();
                let n = count.entry(q.clone()).or_insert(0u32);
                *n += 1;
                (q, *n)
            })
            .collect();
        let wanted_refs: Vec<(&str, u32)> = wanted.iter().map(|(q, n)| (q.as_str(), *n)).collect();
        let plan = plan_ids(&mut d, &text, Some(name), &wanted_refs);
        assert_eq!(plan["unmatched"], json!([]), "{name}");
        for skipped in plan["skipped"].as_array().unwrap() {
            assert!(
                skipped["reason"]
                    .as_str()
                    .unwrap()
                    .contains("does not start on a line of its own"),
                "{name}: {skipped}"
            );
        }
        let after = apply_edits(&text, &plan["edits"]);
        assert_eq!(plan["text_hash"], blake3_hex(&after), "{name}");
        let after_outline = outline(&mut d, &after, Some(name));
        let marked = defs(&after_outline)
            .iter()
            .filter(|x| x["id"] == ID)
            .count();
        assert_eq!(
            marked,
            plan["written"].as_array().unwrap().len(),
            "{name}: each ID that was written reads back, on its own def"
        );
        assert_eq!(
            marked + plan["skipped"].as_array().unwrap().len(),
            wanted.len(),
            "{name}"
        );
        assert!(marked > 0, "{name}");
        assert_eq!(
            defs(&after_outline).len(),
            wanted.len(),
            "{name}: planning adds no def and removes none"
        );
    }
    d.finish();
}

// ---- the file's ID --------------------------------------------------------------------------------------------------------------------------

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
    (after, plan)
}

#[test]
fn an_empty_file_gets_the_header_and_it_reads_back() {
    let mut d = Driver::start();
    let (after, plan) = plan_file(&mut d, "");
    assert_eq!(after, "// FileID: FILE1\n", "the line gets its break");
    assert!(plan["skipped"].is_null());
    assert_eq!(plan["written"]["text"], "// FileID: FILE1\n");
    assert_eq!(plan["written"]["id"], "FILE1");
    assert_eq!(
        slice(&after, &plan["written"]["span"]),
        "// FileID: FILE1\n"
    );
    assert_eq!(outline(&mut d, &after, None)["file_id"], "FILE1");
    d.finish();
}

#[test]
fn a_licence_comment_keeps_the_first_line_and_the_header_ends_the_comment() {
    let mut d = Driver::start();
    let text = "/* Copyright (c) Acme */\n\nimport x from \"y\";\n\nexport function f() {}\n";
    let (after, plan) = plan_file(&mut d, text);
    assert_eq!(
        after,
        "/* Copyright (c) Acme */\n// FileID: FILE1\n\nimport x from \"y\";\n\nexport function f() {}\n"
    );
    assert_eq!(
        slice(&after, &plan["written"]["span"]),
        "// FileID: FILE1\n"
    );
    assert_eq!(outline(&mut d, &after, None)["file_id"], "FILE1");
    d.finish();
}

#[test]
fn the_header_goes_after_a_shebang_and_above_a_pragma() {
    let mut d = Driver::start();
    let (after, _) = plan_file(&mut d, "#!/usr/bin/env node\nconsole.log(1);\n");
    assert_eq!(
        after,
        "#!/usr/bin/env node\n// FileID: FILE1\nconsole.log(1);\n"
    );
    assert_eq!(outline(&mut d, &after, None)["file_id"], "FILE1");
    let (after, _) = plan_file(&mut d, "// @ts-check\nconst a = 1;\n");
    assert_eq!(after, "// FileID: FILE1\n// @ts-check\nconst a = 1;\n");
    assert_eq!(outline(&mut d, &after, None)["file_id"], "FILE1");
    d.finish();
}

#[test]
fn the_header_goes_above_the_first_defs_own_block() {
    let mut d = Driver::start();
    let text = "/**\n * Adds.\n * ID: add-1\n */\nfunction add() {}\n";
    let (after, _) = plan_file(&mut d, text);
    assert_eq!(after, format!("// FileID: FILE1\n{text}"));
    let out = outline(&mut d, &after, None);
    assert_eq!(out["file_id"], "FILE1");
    assert_eq!(defs(&out)[0]["id"], "add-1");
    d.finish();
}

#[test]
fn a_file_that_has_a_file_id_is_not_planned_twice() {
    let mut d = Driver::start();
    let text = "// FileID: old\nfunction f() {}\n";
    let (after, plan) = plan_file(&mut d, text);
    assert_eq!(after, text);
    assert_eq!(plan["edits"], json!([]));
    assert_eq!(plan["skipped"], "already has a FileID");
    assert!(plan["written"].is_null());
    d.finish();
}

#[test]
fn an_id_that_cannot_be_written_is_skipped_with_the_analyzers_sentence() {
    let mut d = Driver::start();
    let plan = d
        .request(
            "vnoc/planFileId",
            json!({ "text": "", "version": 1, "id": " padded " }),
        )
        .unwrap();
    assert_eq!(plan["edits"], json!([]));
    assert!(
        plan["skipped"]
            .as_str()
            .unwrap()
            .contains("starts or ends with a space"),
        "{plan}"
    );
    d.finish();
}
