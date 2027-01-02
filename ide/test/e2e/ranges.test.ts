import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

import { withComments } from "@vnoc/host/definition.ts";
import type { Range, StructureResult, TreeNode } from "@vnoc/shared/messages";

import { findPrograms } from "../../launcher/programs.ts";
import { ProcessLink } from "../../server/coreLink.ts";

// The ranges the real drivers give, with the comments the host adds at a definition's end (docs/38-standalone/04-the-shell.md §5): what each definition ends
// with, and that two of them overlap only when one is inside the other. It needs `cargo build -p vnoc` and `node ide/scripts/programs.mjs`; no browser.

const ide = fileURLToPath(new URL("../..", import.meta.url));

const FILES: Record<string, string[]> = {
  "a.py": ["def a():", "    return 1  # a", "    # more of a", "", "        # and more", "", "def b():", "    return 2;  # semi", "def c():", "    pass", "# between", "class C:", "    def m(self):", "        pass", "        # m's", "    # C's", "", "def s():", '    return "# no"', "def last():", "    pass", "    # last"],
  "tabs.py": ["class T:", "\tdef one(self):", "\t\tpass", "\t\t# one's", "\t# T's", "\tdef two(self):", "\t\tpass", "\t\t# two's and T's"],
  "a.bend": ["def a(x: U32) -> U32:", "  x  # note", "  # deeper", "def b(x: U32) -> U32:", "  x", "  # b's", "", "  # about c", "def c(x: U32) -> U32:", "  x  # c", "  # c's", "", "  # d's by its ID", "# column 0", "def d(x: U32) -> U32:", "  x", "  # d's last"],
  "a.ts": ["export const h = (x: number) => x + 1; // h note", "export function f() {} /* f */", "export const m = () => {}, n = () => 1; // n", "export const o = {", "  get() {}, post() {} // both", "};", "export class K {", "  one() {} // one", "  two() {", "    return 2;", "  } // two", "} // K", "export function z() {} /** behind z */", "export function y() {}", "export function w() {} /* w */ /** doc of v */", "export function v() {}"],
  "a.js": ["export function outer() {", "  return function inner() {", "    return 1;", "  }; // of the return", "}", "export const q = () => 1 // q"],
  "a.rs": ["pub struct S; // s note", "pub fn j() {} /// doc of i", "pub fn i() {} //! inner", "pub fn k() {} /** doc of l */", "pub fn l() {}", "impl S {", "    pub fn m(&self) {} // m", "} // impl"],
};

/** What each definition ends with: its last line, as far as its range goes. */
const ENDS: Record<string, string> = {
  "a.bend::a": "  x  # note",
  "a.bend::b": "  # b's",
  "a.bend::c": "  # c's",
  "a.bend::d": "  # d's last",
  "a.js::outer": "}",
  "a.js::outer.<locals>.inner": "  }",
  "a.js::q": "export const q = () => 1 // q",
  "a.py::a": "        # and more",
  "a.py::b": "    return 2",
  "a.py::c": "    pass",
  "a.py::C": "    # C's",
  "a.py::C.m": "        # m's",
  "a.py::s": '    return "# no"',
  "a.py::last": "    # last",
  "a.rs::S": "pub struct S; // s note",
  "a.rs::j": "pub fn j() {}",
  "a.rs::i": "pub fn i() {}",
  "a.rs::k": "pub fn k() {}",
  "a.rs::l": "pub fn l() {}",
  "a.rs::impl S": "} // impl",
  "a.rs::S::m": "    pub fn m(&self) {} // m",
  "a.ts::h": "export const h = (x: number) => x + 1; // h note",
  "a.ts::f": "export function f() {} /* f */",
  "a.ts::m": "export const m = () => {}",
  "a.ts::n": "export const m = () => {}, n = () => 1",
  "a.ts::o.get": "  get() {}",
  "a.ts::o.post": "  get() {}, post() {} // both",
  "a.ts::K": "} // K",
  "a.ts::K.one": "  one() {} // one",
  "a.ts::K.two": "  } // two",
  "a.ts::z": "export function z() {} /** behind z */",
  "a.ts::y": "export function y() {}",
  "a.ts::w": "export function w() {}",
  "a.ts::v": "export function v() {}",
  "tabs.py::T": "\t\t# two's and T's",
  "tabs.py::T.one": "\t\t# one's",
  "tabs.py::T.two": "\t\t# two's and T's",
};

/** Every definition of the tree with its ancestors' ids. */
function definitions(node: TreeNode, above: string[], into: { node: TreeNode; above: string[] }[]) {
  if ((node.kind === "class" || node.kind === "function") && node.range) into.push({ node, above });
  for (const child of node.children) definitions(child, [...above, node.id], into);
  return into;
}

const before = (a: Range["start"], b: Range["start"]) => a.line < b.line || (a.line === b.line && a.character < b.character);

for (const [ending, eol] of [["LF", "\n"], ["CRLF", "\r\n"]] as const) {
  test(`comments at the end on the real drivers' ranges (${ending})`, async (t) => {
    const programs = findPrograms({ VNOC_PROGRAMS: process.env.VNOC_PROGRAMS ?? path.join(ide, ".programs") });
    assert.ok(!("error" in programs), "error" in programs ? programs.error : "");
    const tmp = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-ranges-")));
    assert.ok(fs.statSync(tmp).isDirectory());
    for (const [file, lines] of Object.entries(FILES)) fs.writeFileSync(path.join(tmp, file), lines.join(eol) + eol);
    execFileSync("git", ["init", "-q"], { cwd: tmp });

    const log: string[] = [];
    const core = new ProcessLink({ command: programs.core, args: ["--stdio"], initializationOptions: () => ({ drivers: programs.drivers, root: tmp, trusted: false }), log: (line) => log.push(line) });
    t.after(async () => {
      await core.stop();
      fs.rmSync(tmp, { recursive: true, force: true });
    });
    await core.start();
    let tree: TreeNode | undefined;
    // the first answers may be of an index that is not whole yet
    for (const giveUp = Date.now() + 30_000; ; await new Promise((resolve) => setTimeout(resolve, 100))) {
      tree = (await core.request<StructureResult>("vnoc/structure", {}).catch(() => undefined))?.root;
      if (tree && new Set(definitions(tree, [], []).map((d) => d.node.path)).size === Object.keys(FILES).length) break;
      assert.ok(Date.now() < giveUp, `no structure of every file\n${log.join("\n")}`);
    }

    const found = definitions(tree!, [], []).map((d) => ({ ...d, read: withComments(FILES[d.node.path], d.node.range!, d.node.path) }));
    const ends = Object.fromEntries(found.map((d) => [d.node.id, FILES[d.node.path][d.read.end.line].slice(0, d.read.end.character)]));
    assert.deepEqual(ends, ENDS);

    for (const a of found) {
      for (const b of found) {
        if (a === b || a.node.path !== b.node.path) continue;
        const overlap = before(a.read.start, b.read.end) && before(b.read.start, a.read.end);
        if (overlap) assert.ok(a.above.includes(b.node.id) || b.above.includes(a.node.id), `${a.node.id} and ${b.node.id} overlap: ${JSON.stringify([a.read, b.read])}`);
      }
    }
  });
}
