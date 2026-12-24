//! `vnoc/callTree` through the real binary: on `tests/fixtures/call_tree/project` (one tsconfig, several files) and on small projects written to a
//! temp folder. The harness is `common`: any byte on stdout that is not inside a `Content-Length` frame fails the test.
//!
//! What a tree should hold is written from the fixture's source, not copied from the driver's answer.

mod common;

use std::path::{Path, PathBuf};

use common::{Driver, Project, callees, marks};
use serde_json::{Value, json};

/// The fixture project: `tsconfig.json` and `src/` (lib, main, other, view.tsx, types.d.ts).
fn project() -> PathBuf {
    ["tests", "fixtures", "call_tree", "project"]
        .iter()
        .fold(PathBuf::from(env!("CARGO_MANIFEST_DIR")), |p, piece| {
            p.join(piece)
        })
}

/// A folder with no tsconfig at all: its files are inferred projects.
fn loose() -> PathBuf {
    ["tests", "fixtures", "call_tree", "loose"]
        .iter()
        .fold(PathBuf::from(env!("CARGO_MANIFEST_DIR")), |p, piece| {
            p.join(piece)
        })
}

fn children(node: &Value) -> &Vec<Value> {
    node["children"].as_array().unwrap()
}

fn count(stats: &Value, key: &str) -> u64 {
    stats[key]
        .as_u64()
        .unwrap_or_else(|| panic!("{key}: {stats}"))
}

/// `(opens, reuses, refreshes, drops, sessions)`.
fn counted(stats: &Value) -> (u64, u64, u64, u64, u64) {
    (
        count(stats, "opens"),
        count(stats, "reuses"),
        count(stats, "refreshes"),
        count(stats, "drops"),
        count(stats, "sessions"),
    )
}

/// `(line, start character, end character)` of a call site that stays on one line.
fn site(node: &Value) -> (u64, u64, u64) {
    let s = &node["call_site"];
    assert_eq!(s["start"]["line"], s["end"]["line"], "one line: {node}");
    (
        s["start"]["line"].as_u64().unwrap(),
        s["start"]["character"].as_u64().unwrap(),
        s["end"]["character"].as_u64().unwrap(),
    )
}

/// What the text of `file` says at the call site of `node`, in UTF-16 units as the editor counts.
fn written(root: &Path, file: &str, node: &Value) -> String {
    let path = file
        .split('/')
        .fold(root.to_path_buf(), |path, piece| path.join(piece));
    let text = std::fs::read_to_string(path).unwrap();
    let (line, start, end) = site(node);
    let units: Vec<u16> = text
        .lines()
        .nth(line as usize)
        .unwrap()
        .encode_utf16()
        .collect();
    String::from_utf16(&units[start as usize..end as usize]).unwrap()
}

fn tree(file: &str, qualname: &str) -> Value {
    let mut d = Driver::start();
    let tree = d
        .tree(&project(), file, qualname)
        .unwrap_or_else(|e| panic!("{qualname}: {e}"));
    d.finish();
    tree
}

/// A temp project with a tsconfig that holds `src`.
fn small(files: &[(&str, &str)]) -> Project {
    let p = Project::new(&[(
        "tsconfig.json",
        r#"{ "compilerOptions": { "strict": true, "target": "es2020", "module": "esnext", "moduleResolution": "bundler" }, "include": ["src"] }"#,
    )]);
    for (name, text) in files {
        p.write(name, text);
    }
    p
}

#[test]
fn the_handshake_announces_the_call_tree() {
    let d = Driver::start();
    assert_eq!(d.init["capabilities"]["callTree"], true);
    assert_eq!(d.init["capabilities"]["environmentInputs"], false);
    d.finish();
}

// ---- the tree ----------------------------------------------------------------------------------------------------------------------------

#[test]
fn calls_across_two_files_name_the_file_of_the_target_and_of_the_site() {
    let main = tree("src/main.ts", "main");
    assert_eq!(
        (
            main["target"]["qualname"].as_str(),
            main["target"]["kind"].as_str(),
            main["target"]["occurrence"].as_u64(),
            main["target"]["file"].as_str()
        ),
        (Some("main"), Some("function"), Some(1), Some("src/main.ts"))
    );
    assert!(main["call_site"].is_null(), "the root is not called");
    assert!(main.get("call_site_file").is_none());
    // `twice(helper())`: the outer call first, then the one inside its argument
    assert_eq!(callees(&main), ["twice", "helper"], "{main}");
    let twice = &children(&main)[0];
    assert_eq!(twice["target"]["file"], "src/lib.ts");
    assert_eq!(twice["call_site_file"], "src/main.ts");
    assert_eq!(written(&project(), "src/main.ts", twice), "twice");
    // and what `twice` calls is in lib.ts, called from lib.ts: `helper() + helper()`
    assert_eq!(callees(twice), ["helper", "helper"], "{twice}");
    let (first, second) = (&children(twice)[0], &children(twice)[1]);
    assert_eq!(first["call_site_file"], "src/lib.ts");
    assert_eq!(written(&project(), "src/lib.ts", first), "helper");
    assert!(site(first).1 < site(second).1, "source order");
}

#[test]
fn the_driver_names_no_site_in_a_file_it_cannot_place() {
    // every site of the fixture is in the project, in the target's own file or the caller's: a site always comes with its file
    let main = tree("src/main.ts", "main");
    let mut pending = vec![&main];
    while let Some(node) = pending.pop() {
        assert_eq!(
            node["call_site"].is_null(),
            node.get("call_site_file").is_none(),
            "a site and its file come together: {node}"
        );
        pending.extend(children(node));
    }
}

#[test]
fn a_call_site_counts_utf16_units_not_characters_or_bytes() {
    // the emoji is one character, two UTF-16 units and four bytes: the site starts after it, in the editor's columns
    let p = small(&[(
        "src/app.ts",
        "export function run(): string {\n  return \"\u{1f600}\" + name();\n}\n\nfunction name(): string {\n  return \"x\";\n}\n",
    )]);
    let mut d = Driver::start();
    let run = d.tree(&p.root, "src/app.ts", "run").unwrap();
    let [name] = &children(&run)[..] else {
        panic!("one call: {run}")
    };
    assert_eq!(written(&p.root, "src/app.ts", name), "name");
    assert_eq!(
        site(name),
        (1, 16, 20),
        "`  return \"` is 10 units, the emoji 2, `\" + ` 4: a character count would say 15, a byte count 18"
    );
    d.finish();
}

#[test]
fn a_line_ending_other_than_lf_does_not_move_a_site() {
    let p = small(&[(
        "src/crlf.ts",
        "export function run() {\r\n  return name();\r\n}\r\nfunction name() {\r\n  return 1;\r\n}\r\n",
    )]);
    let mut d = Driver::start();
    let run = d.tree(&p.root, "src/crlf.ts", "run").unwrap();
    assert_eq!(callees(&run), ["name"]);
    assert_eq!(site(&children(&run)[0]), (1, 9, 13));
    d.finish();
}

#[test]
fn a_tsx_entry_is_walked_through_its_jsx() {
    let app = tree("src/view.tsx", "App");
    assert_eq!(callees(&app), ["label"], "{app}");
    let label = &children(&app)[0];
    assert_eq!(label["call_site_file"], "src/view.tsx");
    assert_eq!(written(&project(), "src/view.tsx", label), "label");
    assert_eq!(callees(label), ["helper"], "{app}");
}

/// The analyzer's `typescript-v0.6.0`: a call of a name that holds a wrapped function is a call of that function, when the wrapper's types (`wrap`, `named`)
/// or a shipped stub (React's `memo`) say the name is the function. Before, each of these was a call of nothing in the project.
#[test]
fn a_call_of_a_wrapped_function_reaches_it() {
    let p = small(&[
        (
            "src/wrappers.ts",
            "export declare function wrap<T>(f: T): T;\n\
             export declare function named(name: string): <A extends unknown[], R>(f: (...args: A) => R) => (...args: A) => R;\n",
        ),
        (
            "node_modules/react/index.d.ts",
            "export declare function memo<P>(component: (props: P) => unknown): { (props: P): unknown; displayName?: string };\n",
        ),
        (
            "node_modules/react/package.json",
            r#"{ "name": "react", "version": "19.0.0", "types": "index.d.ts" }"#,
        ),
        (
            "src/main.ts",
            "import { memo } from \"react\";\n\
             import { named, wrap } from \"./wrappers\";\n\
             function log() {}\n\
             const record = named(\"record\")((event: string) => { log(); });\n\
             const save = wrap(() => { log(); });\n\
             const Row = memo((props: { id: number }) => { log(); return null; });\n\
             export function main() {\n  record(\"x\");\n  save();\n  Row({ id: 1 });\n}\n",
        ),
    ]);
    let mut d = Driver::start();
    let main = d.tree(&p.root, "src/main.ts", "main").unwrap();
    assert_eq!(callees(&main), ["record", "save", "Row"], "{main}");
    for call in children(&main) {
        assert_eq!(call["target"]["file"], "src/main.ts", "{call}");
        assert_eq!(callees(call), ["log"], "and it is walked into: {call}");
    }
    d.finish();
}

/// The analyzer's `typescript-v0.6.0`: what a call returns is followed. Before, `make().load()` stopped at `make`.
#[test]
fn a_call_on_what_a_factory_returns_reaches_the_function_it_gave_back() {
    let p = small(&[(
        "src/main.ts",
        "function log() {}\n\
         function make() {\n  return { load: () => { log(); } };\n}\n\
         function hook() {\n  const save = () => { log(); };\n  return { save };\n}\n\
         export function main() {\n  make().load();\n  const { save } = hook();\n  save();\n}\n",
    )]);
    let mut d = Driver::start();
    let main = d.tree(&p.root, "src/main.ts", "main").unwrap();
    let names = callees(&main);
    for reached in ["make.<locals>.load", "hook.<locals>.save"] {
        assert!(names.iter().any(|n| *n == reached), "{reached}: {names:?}");
    }
    d.finish();
}

#[test]
fn a_class_method_reaches_its_sibling_through_this() {
    let bump = tree("src/main.ts", "Counter.bump");
    assert_eq!(bump["target"]["kind"], "function");
    assert_eq!(callees(&bump), ["Counter.read"], "{bump}");
    let read = &children(&bump)[0];
    assert_eq!(read["target"]["file"], "src/main.ts");
    assert_eq!(written(&project(), "src/main.ts", read), "this.read");
}

#[test]
fn a_chain_is_followed_to_its_end_and_a_node_that_calls_back_is_recursive() {
    let top = tree("src/main.ts", "top");
    let mut names = vec![];
    let mut node = &top;
    loop {
        names.push(node["target"]["qualname"].as_str().unwrap());
        match children(node).first() {
            Some(next) => node = next,
            None => break,
        }
    }
    assert_eq!(names, ["top", "a", "b", "c", "helper"]);
    assert!(marks(&top).is_empty(), "{top}");

    let ping = tree("src/main.ts", "ping");
    let pong = &children(&ping)[0];
    let again = &children(pong)[0];
    assert_eq!(again["target"]["qualname"], "ping");
    assert_eq!(again["marks"], json!(["recursive"]), "{ping}");
    assert!(children(again).is_empty());
}

#[test]
fn depth_shortens_the_tree_and_marks_the_cut_and_the_cut_def_is_a_new_entry() {
    let mut d = Driver::start();
    let top = d
        .tree_of(&project(), "src/main.ts", "top", 1, Some(1))
        .unwrap();
    let [a] = &children(&top)[..] else {
        panic!("one call: {top}")
    };
    assert_eq!(a["marks"], json!(["cut"]), "{top}");
    assert!(children(a).is_empty(), "{top}");
    // asking for the def that was cut gives its own tree
    let again = d
        .tree_of(&project(), "src/main.ts", "a", 1, Some(1))
        .unwrap();
    assert_eq!(callees(&again), ["b"]);
    d.finish();
}

#[test]
fn an_interface_a_type_and_an_enum_are_a_tree_of_the_def_alone() {
    let mut d = Driver::start();
    for (qualname, kind) in [("Shape", "class"), ("Id", "class"), ("Color", "class")] {
        let alone = d
            .tree(&project(), "src/lib.ts", qualname)
            .unwrap_or_else(|e| panic!("{qualname}: {e}"));
        assert_eq!(alone["target"]["qualname"], qualname);
        assert_eq!(alone["target"]["kind"], kind, "{alone}");
        assert_eq!(alone["target"]["file"], "src/lib.ts");
        assert_eq!(alone["target"]["occurrence"], 1);
        assert!(children(&alone).is_empty(), "{alone}");
        assert!(alone["call_site"].is_null());
    }
    // a def with nothing to run was not an error, and a def that is not there still is
    let e = d.tree(&project(), "src/lib.ts", "Nowhere").unwrap_err();
    assert_eq!(e["code"], -32602);
    assert_eq!(e["message"], "no def Nowhere in src/lib.ts");
    d.finish();
}

#[test]
fn a_def_in_a_declaration_file_is_a_tree_of_the_def_alone_and_loads_no_program() {
    let mut d = Driver::start();
    let sig = d.tree(&project(), "src/types.d.ts", "signature").unwrap();
    assert_eq!(sig["target"]["qualname"], "signature");
    assert_eq!(sig["target"]["kind"], "function");
    assert_eq!(sig["target"]["file"], "src/types.d.ts");
    assert!(children(&sig).is_empty(), "{sig}");
    let gadget = d.tree(&project(), "src/types.d.ts", "Gadget.run").unwrap();
    assert_eq!(gadget["target"]["qualname"], "Gadget.run");
    assert!(children(&gadget).is_empty());
    let e = d.tree(&project(), "src/types.d.ts", "nothing").unwrap_err();
    assert_eq!(e["code"], -32602);
    let stats = d.stats();
    assert_eq!(
        (count(&stats, "opens"), count(&stats, "solves")),
        (0, 0),
        "nothing to run, so nothing was loaded: {stats}"
    );
    d.finish();
}

#[test]
fn a_def_with_an_id_gives_it_as_written_and_a_def_without_one_gives_none() {
    let p = small(&[(
        "src/ids.ts",
        "/**\n * ID: 0IDS00000000000000000000RUN\n */\nexport function run() {\n  return helper();\n}\n\n/**\n * ID: 0IDS00000000000000000000HLP\n */\nfunction helper() {\n  return 1;\n}\n\nfunction plain() {}\n\n/** ID: 0IDS00000000000000000000HLP */\ninterface Copy {}\n",
    )]);
    let mut d = Driver::start();
    let run = d.tree(&p.root, "src/ids.ts", "run").unwrap();
    assert_eq!(run["target"]["id"], "0IDS00000000000000000000RUN");
    assert_eq!(
        children(&run)[0]["target"]["id"],
        "0IDS00000000000000000000HLP"
    );
    // a def alone: its marker when it owns it, none when an earlier def of the file has the same text
    let owner = d.tree(&p.root, "src/ids.ts", "helper").unwrap();
    assert_eq!(owner["target"]["id"], "0IDS00000000000000000000HLP");
    let plain = d.tree(&p.root, "src/ids.ts", "plain").unwrap();
    assert!(plain["target"]["id"].is_null(), "{plain}");
    d.finish();
}

#[test]
fn the_requests_that_cannot_be_answered_say_why() {
    let mut d = Driver::start();
    let e = d.tree(&project(), "src/main.ts", "nowhere").unwrap_err();
    assert_eq!(e["code"], -32602);
    assert_eq!(e["message"], "no def nowhere in src/main.ts");
    let e = d
        .tree_of(&project(), "src/main.ts", "main", 2, None)
        .unwrap_err();
    assert_eq!(e["code"], -32602, "there is only one main");
    let e = d
        .tree_of(&project(), "src/main.ts", "main", 0, None)
        .unwrap_err();
    assert_eq!(e["code"], -32602);
    assert_eq!(e["message"], "occurrence of main starts at 1, not 0");
    // a file that is not there
    let e = d.tree(&project(), "src/missing.ts", "f").unwrap_err();
    assert_eq!(e["code"], -32603);
    assert!(
        e["message"].as_str().unwrap().contains("src/missing.ts"),
        "{e}"
    );
    d.finish();
}

#[test]
fn a_file_the_config_leaves_out_is_an_error_that_names_the_config() {
    let p = small(&[
        ("src/in.ts", "export function f() {}\n"),
        ("scripts/out.ts", "export function g() {}\n"),
    ]);
    let mut d = Driver::start();
    let e = d.tree(&p.root, "scripts/out.ts", "g").unwrap_err();
    let message = e["message"].as_str().unwrap();
    assert!(
        message.contains("scripts/out.ts") && message.contains("tsconfig.json"),
        "the analyzer's sentence names the config: {message}"
    );
    // and the driver is fine
    assert_eq!(
        callees(&d.tree(&p.root, "src/in.ts", "f").unwrap()),
        Vec::<String>::new()
    );
    d.finish();
}

#[test]
fn a_config_that_does_not_parse_is_an_error_with_the_analyzers_sentence() {
    let p = Project::new(&[
        ("tsconfig.json", "{ \"compilerOptions\": "),
        ("src/a.ts", "export function f() {}\n"),
    ]);
    let mut d = Driver::start();
    let e = d.tree(&p.root, "src/a.ts", "f").unwrap_err();
    let message = e["message"].as_str().unwrap();
    assert!(message.contains("config"), "{message}");
    d.finish();
}

// ---- the sessions ------------------------------------------------------------------------------------------------------------------------

#[test]
fn two_entry_files_of_one_tsconfig_are_one_program() {
    let mut d = Driver::start();
    assert_eq!(
        callees(&d.tree(&project(), "src/main.ts", "main").unwrap()),
        ["twice", "helper"]
    );
    assert_eq!(
        callees(&d.tree(&project(), "src/other.ts", "other").unwrap()),
        ["helper"]
    );
    assert_eq!(
        callees(&d.tree(&project(), "src/view.tsx", "label").unwrap()),
        ["helper"]
    );
    assert_eq!(
        callees(&d.tree(&project(), "src/lib.ts", "twice").unwrap()),
        ["helper", "helper"]
    );
    let stats = d.stats();
    assert_eq!(
        counted(&stats),
        (1, 3, 0, 0, 1),
        "(opens, reuses, refreshes, drops, sessions): one open for four files of one tsconfig: {stats}"
    );
    assert_eq!(count(&stats, "solves"), 4);
    d.finish();
}

#[test]
fn a_file_outside_every_tsconfig_has_a_session_of_its_own_that_serves_only_it() {
    let mut d = Driver::start();
    d.tree(&project(), "src/main.ts", "main").unwrap();
    let solo = d.tree(&loose(), "solo.ts", "solo").unwrap();
    assert_eq!(callees(&solo), ["inner"], "{solo}");
    d.tree(&loose(), "solo.ts", "solo").unwrap();
    let stats = d.stats();
    assert_eq!(counted(&stats), (2, 1, 0, 0, 2), "{stats}");
    d.finish();
}

#[test]
fn an_inferred_file_does_not_serve_the_others_of_its_folder() {
    let p = Project::new(&[
        ("a.ts", "export function a() { return 1; }\n"),
        ("b.ts", "export function b() { return 2; }\n"),
    ]);
    let mut d = Driver::start();
    d.tree(&p.root, "a.ts", "a").unwrap();
    d.tree(&p.root, "b.ts", "b").unwrap();
    d.tree(&p.root, "a.ts", "a").unwrap();
    let stats = d.stats();
    assert_eq!(
        counted(&stats),
        (2, 1, 0, 0, 2),
        "no config: a session for each file: {stats}"
    );
    d.finish();
}

#[test]
fn a_fourth_program_drops_the_one_used_longest_ago() {
    let programs: Vec<Project> = (0..4)
        .map(|n| {
            small(&[(
                "src/a.ts",
                &format!("export function f{n}() {{ return {n}; }}\n"),
            )])
        })
        .collect();
    let mut d = Driver::start();
    for (n, p) in programs.iter().enumerate() {
        d.tree(&p.root, "src/a.ts", &format!("f{n}")).unwrap();
    }
    let stats = d.stats();
    assert_eq!(counted(&stats), (4, 0, 0, 1, 3), "{stats}");
    // 1, 2 and 3 are kept (0 was used longest ago): they are reused, and 0 is opened again, which drops the oldest of those (1)
    for n in [3, 2, 1] {
        d.tree(&programs[n].root, "src/a.ts", &format!("f{n}"))
            .unwrap();
    }
    assert_eq!(counted(&d.stats()), (4, 3, 0, 1, 3));
    d.tree(&programs[0].root, "src/a.ts", "f0").unwrap();
    assert_eq!(
        counted(&d.stats()),
        (5, 3, 0, 2, 3),
        "program 0 was dropped, so it is opened again, and program 3 (the least recent) goes"
    );
    d.finish();
}

#[test]
fn a_saved_edit_is_seen_without_a_second_session() {
    let p = small(&[
        (
            "src/lib.ts",
            "export function first() {}\nexport function second() {}\n",
        ),
        (
            "src/app.ts",
            "import { first, second } from \"./lib\";\nexport function run() {\n  first();\n}\nexport function other() {\n  second();\n}\n",
        ),
    ]);
    let mut d = Driver::start();
    assert_eq!(
        callees(&d.tree(&p.root, "src/app.ts", "run").unwrap()),
        ["first"]
    );
    assert_eq!(
        callees(&d.tree(&p.root, "src/app.ts", "run").unwrap()),
        ["first"]
    );
    assert_eq!(
        counted(&d.stats()),
        (1, 1, 0, 0, 1),
        "the second request opened nothing"
    );

    // a save of the entry file (a different length: the analyzer stamps what the disk says)
    p.write(
        "src/app.ts",
        "import { first, second } from \"./lib\";\nexport function run() {\n  second();\n  first();\n}\nexport function other() {\n  second();\n}\n",
    );
    assert_eq!(
        callees(&d.tree(&p.root, "src/app.ts", "run").unwrap()),
        ["second", "first"]
    );
    // a save of a file it imports
    p.write(
        "src/lib.ts",
        "export function first() {\n  second();\n}\nexport function second() {}\n",
    );
    let run = d.tree(&p.root, "src/app.ts", "run").unwrap();
    assert_eq!(callees(&run), ["second", "first"]);
    assert_eq!(callees(&children(&run)[1]), ["second"], "{run}");
    assert_eq!(
        counted(&d.stats()),
        (1, 3, 2, 0, 1),
        "two rebuilds of one session, never a second session"
    );
    d.finish();
}

#[test]
fn a_new_file_of_the_program_is_served_by_the_open_program_after_it_is_refreshed() {
    let p = small(&[("src/main.ts", "export function main() {}\n")]);
    let mut d = Driver::start();
    d.tree(&p.root, "src/main.ts", "main").unwrap();
    // a file that did not exist when the program was opened: it is in no kept set, so the kept program is brought up to date and looked at again
    p.write(
        "src/b.ts",
        "import { main } from \"./main\";\nexport function b() {\n  main();\n}\n",
    );
    assert_eq!(
        callees(&d.tree(&p.root, "src/b.ts", "b").unwrap()),
        ["main"]
    );
    assert_eq!(
        callees(&d.tree(&p.root, "src/main.ts", "main").unwrap()),
        Vec::<String>::new()
    );
    let stats = d.stats();
    assert_eq!(
        counted(&stats),
        (1, 2, 1, 0, 1),
        "(opens, reuses, refreshes, drops, sessions): one open, the new file served by it after one rebuild, nothing dropped: {stats}"
    );
    d.finish();
}

#[test]
fn a_new_file_does_not_cost_another_program_its_place() {
    // two programs kept, each with room for a third: a new file in the first is served by the first, and the second is not touched
    let first = small(&[("src/a.ts", "export function a() {}\n")]);
    let second = small(&[("src/z.ts", "export function z() {}\n")]);
    let third = small(&[("src/y.ts", "export function y() {}\n")]);
    let mut d = Driver::start();
    d.tree(&first.root, "src/a.ts", "a").unwrap();
    d.tree(&second.root, "src/z.ts", "z").unwrap();
    d.tree(&third.root, "src/y.ts", "y").unwrap();
    first.write("src/b.ts", "export function b() {}\n");
    d.tree(&first.root, "src/b.ts", "b").unwrap();
    let stats = d.stats();
    assert_eq!(
        (
            count(&stats, "opens"),
            count(&stats, "drops"),
            count(&stats, "sessions")
        ),
        (3, 0, 3),
        "three programs were kept and still are: the new file is in the first: {stats}"
    );
    d.finish();
}

#[test]
fn a_file_the_nearest_config_leaves_out_is_still_the_analyzers_error_and_the_kept_program_stays() {
    // `lib/` is outside the `include` of the tsconfig above it: refreshing the kept program does not make it hold the file (§4.5: `NotInProject`)
    let p = small(&[("src/a.ts", "export function a() {}\n")]);
    p.write("lib/outside.ts", "export function outside() {}\n");
    let mut d = Driver::start();
    d.tree(&p.root, "src/a.ts", "a").unwrap();
    let e = d.tree(&p.root, "lib/outside.ts", "outside").unwrap_err();
    assert_eq!(e["code"], -32603);
    assert!(
        e["message"].as_str().unwrap().contains("lib/outside.ts"),
        "{e}"
    );
    d.tree(&p.root, "src/a.ts", "a").unwrap();
    let stats = d.stats();
    assert_eq!(
        (
            count(&stats, "opens"),
            count(&stats, "drops"),
            count(&stats, "sessions")
        ),
        (1, 0, 1),
        "the refused file cost the kept program nothing: {stats}"
    );
    d.finish();
}

#[test]
fn a_file_that_is_gone_is_an_error_and_comes_back_when_it_does() {
    let p = small(&[("src/app.ts", "export function run() {}\n")]);
    let mut d = Driver::start();
    d.tree(&p.root, "src/app.ts", "run").unwrap();
    p.remove("src/app.ts");
    let e = d.tree(&p.root, "src/app.ts", "run").unwrap_err();
    assert_eq!(e["code"], -32603);
    assert!(e["message"].as_str().unwrap().contains("src/app.ts"), "{e}");
    p.write(
        "src/app.ts",
        "export function run() {\n  helper();\n}\nfunction helper() {}\n",
    );
    assert_eq!(
        callees(&d.tree(&p.root, "src/app.ts", "run").unwrap()),
        ["helper"]
    );
    d.finish();
}

// ---- cancel, the deadline, a panic -------------------------------------------------------------------------------------------------------

#[test]
fn a_request_cancelled_while_it_is_queued_is_answered_cancelled_and_nothing_was_opened() {
    let mut d = Driver::start();
    let hold = d.send_request("vnoc/test/hold", json!({ "ms": 700 })); // the worker is busy
    let queued = d.send_request(
        "vnoc/callTree",
        json!({ "root": project().to_str().unwrap(), "file": "src/main.ts", "entry": { "qualname": "main", "occurrence": 1 } }),
    );
    d.notify("$/cancelRequest", json!({ "id": queued }));
    let (first, held) = d.read_response();
    assert_eq!(first, hold, "the worker finishes what it was doing first");
    held.unwrap();
    let (second, answer) = d.read_response();
    assert_eq!(second, queued);
    assert_eq!(answer.unwrap_err()["code"], -32800, "cancelled");
    let stats = d.stats();
    assert_eq!(
        (count(&stats, "solves"), count(&stats, "opens")),
        (0, 0),
        "never run: the program was not even loaded: {stats}"
    );
    d.finish();
}

#[test]
fn a_request_past_its_deadline_is_answered_and_the_next_one_is_served() {
    let mut d = Driver::start();
    d.request("vnoc/test/deadline", json!({ "ms": 0 })).unwrap(); // every request is past its deadline when the worker gets it
    let late = d
        .tree(&project(), "src/main.ts", "top")
        .expect("a late request is answered, not an error");
    assert!(
        marks(&late).contains(&"incomplete".to_string())
            || marks(&late).contains(&"cut".to_string()),
        "the tree says what it left out: {late}"
    );
    d.request("vnoc/test/deadline", json!({})).unwrap(); // the usual 20 s again
    let whole = d.tree(&project(), "src/main.ts", "top").unwrap();
    assert!(marks(&whole).is_empty(), "this one is whole: {whole}");
    d.finish();
}

#[test]
fn a_panic_inside_one_request_does_not_kill_the_worker_and_its_roots_sessions_are_forgotten() {
    let mut d = Driver::start();
    d.tree(&project(), "src/main.ts", "main").unwrap();
    d.tree(&loose(), "solo.ts", "solo").unwrap();
    let crashed = d
        .request(
            "vnoc/test/panic",
            json!({ "root": project().to_str().unwrap() }),
        )
        .unwrap_err();
    assert_eq!(crashed["code"], -32603, "an internal error");
    assert!(
        crashed["message"].as_str().unwrap().contains("crashed"),
        "{crashed}"
    );
    assert_eq!(
        callees(&d.tree(&project(), "src/main.ts", "main").unwrap()),
        ["twice", "helper"]
    );
    let stats = d.stats();
    assert_eq!(
        (
            count(&stats, "opens"),
            count(&stats, "drops"),
            count(&stats, "sessions")
        ),
        (3, 1, 2),
        "the crashed root's session is dropped and opened again; the other root's stays: {stats}"
    );
    d.tree(&loose(), "solo.ts", "solo").unwrap();
    assert_eq!(count(&d.stats(), "opens"), 3, "the other root's was kept");
    d.finish();
}
