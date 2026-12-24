//! The driver as a process, spoken to over its wire (the handshake, `outline`). The harness is also the stdout guard: any byte on stdout that is not
//! inside a `Content-Length` frame fails the test.
//!
//! The expected names are written from the analyzer's `docs/qualnames.md` ("What is a def"), not copied from the driver's answer.

mod common;

use common::{Driver, Project, defs, names, outline};
use serde_json::{Value, json};

fn fixture(name: &str) -> String {
    let path = ["tests", "fixtures", name].iter().fold(
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")),
        |p, piece| p.join(piece),
    );
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// The outline of a fixture, as the file of that name.
fn outline_of(d: &mut Driver, name: &str) -> Value {
    outline(d, &fixture(name), Some(name))
}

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

#[test]
fn the_handshake_announces_what_the_driver_can_do() {
    let d = Driver::start();
    assert_eq!(d.init["protocol"], 1);
    assert_eq!(d.init["name"], "typescript");
    assert_eq!(d.init["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(
        d.init["files"]["extensions"],
        json!(["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs"])
    );
    assert_eq!(
        d.init["files"]["skipDirs"],
        json!(["node_modules"]),
        "installed packages are not the project's code (docs/30 §4.3)"
    );
    let capabilities = &d.init["capabilities"];
    assert_eq!(capabilities["outline"], true);
    assert_eq!(capabilities["ids.plan"], true);
    assert_eq!(capabilities["ids.file"], true);
    assert_eq!(capabilities["callTree"], true);
    assert_eq!(
        capabilities["environmentInputs"], false,
        "the TypeScript list needs a loaded program"
    );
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
fn unknown_notifications_are_ignored_and_unknown_requests_get_32601() {
    let mut d = Driver::start();
    d.notify("$/somethingNew", json!({ "x": 1 }));
    let e = d.request("vnoc/doesNotExist", json!({})).unwrap_err();
    assert_eq!(e["code"], -32601);
    // not built: `environmentInputs` is announced `false`, and asking anyway is an unknown method
    let e = d.request("vnoc/environmentInputs", json!({})).unwrap_err();
    assert_eq!(e["code"], -32601);
    // built: `callTree` is there, and a request with no params is a bad one
    let e = d.request("vnoc/callTree", json!({})).unwrap_err();
    assert_eq!(e["code"], -32602);
    assert_eq!(
        defs(&outline(&mut d, "function f() {}\n", None)).len(),
        1,
        "still alive and answering"
    );
    d.finish();
}

#[test]
fn bad_params_get_32602_and_a_file_that_is_not_the_languages_is_named() {
    let mut d = Driver::start();
    assert_eq!(
        d.request("vnoc/outline", json!({})).unwrap_err()["code"],
        -32602
    );
    assert_eq!(
        d.request("vnoc/outline", json!({ "text": "x", "fingerprints": true }))
            .unwrap_err()["code"],
        -32602,
        "fingerprints are not built"
    );
    let e = d
        .request("vnoc/outline", json!({ "text": "x", "file": "notes.txt" }))
        .unwrap_err();
    assert_eq!(e["code"], -32602);
    assert!(e["message"].as_str().unwrap().contains("notes.txt"), "{e}");
    d.finish();
}

/// From the analyzer's `typescript-v0.5.0`: `const record = Effect.fn("record")(function* () { … })` is a def named by its holder. Before, none of these
/// was a node, and in a codebase written that way (Effect, React hooks) most functions were missing.
#[test]
fn a_function_written_inside_the_call_that_a_name_holds_is_a_def() {
    let mut d = Driver::start();
    let out = outline_of(&mut d, "wrapped.ts");
    assert_eq!(
        parents(&out),
        [
            ("run", "", None),
            ("record", "", None),
            ("record.<locals>.inner", "record", Some("function")),
            ("save", "", None),
            ("Row", "", None),
            ("Panel", "", None),
            ("Panel.onSave", "Panel", Some("class")),
            ("make", "", None),
            ("make.<locals>.load", "make", Some("function")),
            ("make.<locals>.clear", "make", Some("function")),
        ],
        "and `pick`, whose function calls nothing, and `total`, whose function is only an argument, are not"
    );
    assert!(
        defs(&out)
            .iter()
            .all(|d| d["kind"] == "function" || d["qualname"] == "Panel"),
        "{out}"
    );
    d.finish();
}

#[test]
fn functions_are_defs_and_an_overloaded_one_is_one() {
    let mut d = Driver::start();
    let out = outline_of(&mut d, "functions.ts");
    assert_eq!(
        names(&out),
        [
            ("plain", "function"),
            ("later", "function"),
            ("gen", "function"),
            ("ambient", "function"),
            ("over", "function"),
            ("default", "function"),
        ],
        "an `export default function () {{}}` is `default`; three signatures of `over` and its implementation are one def"
    );
    let v = defs(&out);
    assert_eq!(v[0]["params"], json!(["a", "b"]));
    // the overloaded def starts at its first signature (line 4) and ends with its implementation (line 8)
    assert_eq!(v[4]["range"]["start"]["line"], 4);
    assert_eq!(v[4]["range"]["end"]["line"], 8);
    assert!(v.iter().all(|x| x["id"].is_null() && x["parent"] == ""));
    d.finish();
}

#[test]
fn a_class_has_methods_accessors_and_a_constructor_and_a_getter_and_its_setter_share_a_name() {
    let mut d = Driver::start();
    let out = outline_of(&mut d, "classes.ts");
    assert_eq!(
        names(&out),
        [
            ("Shape", "class"),
            ("Shape.area", "function"),
            ("Shape.constructor", "function"),
            ("Shape.label", "function"),
            ("Shape.label", "function"),
            ("Shape.make", "function"),
            ("Shape.#secret", "function"),
            ("Shape.over", "function"),
            ("Shape.init", "function"),
            ("default", "class"),
        ]
    );
    let v = defs(&out);
    // the getter comes first: it is occurrence 1, the setter occurrence 2
    assert!(v[3]["range"]["start"]["line"].as_u64() < v[4]["range"]["start"]["line"].as_u64());
    assert_eq!(
        parents(&out)[..4],
        [
            ("Shape", "", None),
            ("Shape.area", "Shape", Some("class")),
            ("Shape.constructor", "Shape", Some("class")),
            ("Shape.label", "Shape", Some("class")),
        ]
    );
    assert_eq!(
        parents(&out)[8],
        ("Shape.init", "Shape", Some("class")),
        "code inside `static {{}}` is named under the class"
    );
    d.finish();
}

#[test]
fn arrows_and_expressions_are_defs_only_where_the_analyzer_names_them() {
    let mut d = Driver::start();
    let out = outline_of(&mut d, "arrows.ts");
    assert_eq!(
        names(&out),
        [
            ("add", "function"),
            ("viaFunction", "function"),
            ("Dynamic", "class"),
            ("inner", "function"),
            ("step", "function"),
            ("Holder", "class"),
            ("Holder.handle", "function"),
            ("Holder.make", "function"),
            ("Holder.Inner", "class"),
            ("outer", "function"),
            ("outer.<locals>.helper", "function"),
            ("outer.<locals>.nested", "function"),
        ],
        "a `let`, and an arrow in parentheses, are not defs; a named expression takes its own name"
    );
    let p = parents(&out);
    assert_eq!(p[10], ("outer.<locals>.helper", "outer", Some("function")));
    assert_eq!(p[6], ("Holder.handle", "Holder", Some("class")));
    d.finish();
}

#[test]
fn a_named_object_literal_is_not_a_def_so_its_members_have_no_parent() {
    let mut d = Driver::start();
    let out = outline_of(&mut d, "object_literals.ts");
    assert_eq!(
        names(&out),
        [
            ("api.load", "function"),
            ("api.size", "function"),
            ("api.\"my-key\"", "function"),
            ("api.plain", "function"),
            ("api.nested.deep", "function"),
            ("api.property", "function"),
            ("default.m", "function"),
        ],
        "`api.property` holds an arrow: a def since the analyzer's D21 (its qualnames.md still lists it under \"not a def\"); `\"plain\"` loses its quotes, \"my-key\" keeps them"
    );
    assert!(
        parents(&out)
            .iter()
            .all(|(_, parent, kind)| parent.is_empty() && kind.is_none())
    );
    d.finish();
}

#[test]
fn names_keep_what_was_written_a_private_name_quotes_brackets_and_spaces() {
    let mut d = Driver::start();
    let out = outline_of(&mut d, "names.ts");
    assert_eq!(
        names(&out),
        [
            ("C", "class"),
            ("C.\"a b\"", "function"),
            ("C.\"a/b\"", "function"),
            ("C.[Symbol.iterator]", "function"),
            ("C.#secret", "function"),
            ("C.m", "function"),
            ("C.m", "function"),
        ],
        "a static and an instance member of one name share a qualname"
    );
    assert_eq!(parents(&out)[1], ("C.\"a b\"", "C", Some("class")));
    d.finish();
}

#[test]
fn interfaces_enums_types_and_namespaces_are_classes_and_their_methods_functions() {
    let mut d = Driver::start();
    let out = outline_of(&mut d, "types.ts");
    assert_eq!(
        names(&out),
        [
            ("Writer", "class"),
            ("Writer.write", "function"),
            ("Overloaded", "class"),
            ("Overloaded.parse", "function"),
            ("Overloaded.parse", "function"),
            ("Color", "class"),
            ("Mode", "class"),
            ("Pair", "class"),
            ("A", "class"),
            ("A.B", "class"),
            ("A.B.f", "function"),
            ("N", "class"),
            ("N.g", "function"),
            ("lodash", "class"),
            ("lodash.chunk", "function"),
            ("\"@scope/pkg\"", "class"),
            ("\"@scope/pkg\".h", "function"),
            ("global", "class"),
            ("global.gl", "function"),
        ],
        "an enum or a type alias is a box with no children; `declare module \"lodash\"` loses its quotes, `\"@scope/pkg\"` keeps them"
    );
    let p = parents(&out);
    assert_eq!(p[1], ("Writer.write", "Writer", Some("class")));
    assert_eq!(p[9], ("A.B", "A", Some("class")));
    assert_eq!(p[10], ("A.B.f", "A.B", Some("class")));
    assert_eq!(p[16], ("\"@scope/pkg\".h", "\"@scope/pkg\"", Some("class")));
    d.finish();
}

#[test]
fn a_tsx_file_is_parsed_as_tsx() {
    let mut d = Driver::start();
    let out = outline_of(&mut d, "component.tsx");
    assert_eq!(
        names(&out),
        [
            ("Widget", "class"),
            ("Widget.render", "function"),
            ("Label", "function")
        ]
    );
    assert!(out["syntax_errors"].as_array().unwrap().is_empty());
    d.finish();
}

#[test]
fn a_js_file_and_a_declaration_file_are_outlined() {
    let mut d = Driver::start();
    let out = outline_of(&mut d, "plain.js");
    assert_eq!(
        names(&out),
        [
            ("legacy", "function"),
            ("arrow", "function"),
            ("K", "class"),
            ("K.m", "function"),
        ],
        "`module.exports = function () {{}}` has no name"
    );
    let out = outline_of(&mut d, "declarations.d.ts");
    assert_eq!(
        names(&out),
        [
            ("f", "function"),
            ("f", "function"),
            ("D", "class"),
            ("D.m", "function"),
        ],
        "signatures with no implementation are one def each"
    );
    d.finish();
}

#[test]
fn every_extension_the_driver_claims_parses_as_a_file_of_that_name() {
    let mut d = Driver::start();
    let extensions: Vec<String> = d.init["files"]["extensions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e.as_str().unwrap().to_string())
        .collect();
    assert_eq!(extensions.len(), 8);
    for ext in extensions {
        let out = outline(&mut d, "function f() {}\n", Some(&format!("a.{ext}")));
        assert_eq!(names(&out), [("f", "function")], "a.{ext}");
        assert!(out["syntax_errors"].as_array().unwrap().is_empty(), "{ext}");
    }
    // the check is on the extension alone, whatever its case
    let out = outline(&mut d, "function f() {}\n", Some("View.TSX"));
    assert_eq!(names(&out), [("f", "function")]);
    d.finish();
}

#[test]
fn the_dialect_comes_from_the_file_and_a_text_with_no_file_is_a_ts_buffer() {
    let mut d = Driver::start();
    // `<number>1` is a cast in `.ts` and the start of an element in `.tsx`
    let text = "const n = <number>1;\nfunction after() {}\n";
    let ts = outline(&mut d, text, Some("a.ts"));
    assert!(ts["syntax_errors"].as_array().unwrap().is_empty());
    let tsx = outline(&mut d, text, Some("a.tsx"));
    assert!(!tsx["syntax_errors"].as_array().unwrap().is_empty());
    assert_eq!(outline(&mut d, text, None), ts);
    d.finish();
}

#[test]
fn a_def_that_has_a_marker_gives_its_id_and_a_neighbour_does_not() {
    let mut d = Driver::start();
    let out = outline(
        &mut d,
        "/**\n * Adds.\n * ID: add-1\n */\nfunction a() {}\n\nfunction b() {}\n",
        None,
    );
    let v = defs(&out);
    assert_eq!(v[0]["id"], "add-1");
    assert!(v[1]["id"].is_null());
    assert!(out["file_id"].is_null());
    d.finish();
}

#[test]
fn a_syntax_error_flags_the_broken_def_and_is_listed() {
    let mut d = Driver::start();
    let out = outline_of(&mut d, "broken.ts");
    assert!(!out["syntax_errors"].as_array().unwrap().is_empty());
    let first = &defs(&out)[0];
    assert_eq!(first["qualname"], "first");
    assert_eq!(first["syntax_error"], false);
    assert!(
        defs(&out).iter().any(|d| d["syntax_error"] == true),
        "a def with the error in it is flagged"
    );
    d.finish();
}

#[test]
fn positions_are_zero_based_lines_and_utf16_columns() {
    let mut d = Driver::start();
    // an emoji is two UTF-16 code units: one in a comment above the def, one in a string on its line
    let text =
        "// \u{1F600} smile\nconst s = () => \"h\u{e9}llo \u{1F30D}\";\nfunction next() {}\n";
    let out = outline(&mut d, text, None);
    let v = defs(&out);
    assert_eq!(v.len(), 2);
    // the range starts at the statement: the comments above are not in it
    assert_eq!(v[0]["range"]["start"], json!({ "line": 1, "character": 0 }));
    // `const s = () => "` is 17 characters, then h é l l o and a space (6), the globe (2 units), the closing quote and `;` (2)
    assert_eq!(v[0]["range"]["end"], json!({ "line": 1, "character": 27 }));
    assert_eq!(v[1]["range"]["start"], json!({ "line": 2, "character": 0 }));
    d.finish();
}

#[test]
fn a_file_can_be_read_by_the_driver_from_root_and_file() {
    let p = Project::new(&[
        ("src/deep/a.ts", &fixture("classes.ts")),
        ("component.tsx", &fixture("component.tsx")),
    ]);
    let mut d = Driver::start();
    let from_disk = |d: &mut Driver, file: &str| {
        d.request(
            "vnoc/outline",
            json!({ "root": p.root.to_str().unwrap(), "file": file }),
        )
        .unwrap()
    };
    assert_eq!(defs(&from_disk(&mut d, "src/deep/a.ts")).len(), 10);
    let tsx = from_disk(&mut d, "component.tsx");
    assert_eq!(defs(&tsx).len(), 3);
    assert!(
        tsx["syntax_errors"].as_array().unwrap().is_empty(),
        "the dialect is the file's"
    );
    let missing = d
        .request(
            "vnoc/outline",
            json!({ "root": p.root.to_str().unwrap(), "file": "gone.ts" }),
        )
        .unwrap_err();
    assert_eq!(missing["code"], -32603);
    assert!(
        missing["message"].as_str().unwrap().contains("gone.ts"),
        "{missing}"
    );
    d.finish();
}
