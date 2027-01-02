import assert from "node:assert/strict";
import { test } from "node:test";

import { heldBy, heldText } from "./held.ts";
import type { Kind, TreeNode } from "./messages.ts";

const node = (id: string, kind: Kind, ...children: TreeNode[]): TreeNode => ({ id, kind, name: id, path: "", qualname: null, range: null, syntax_error: false, node_id: null, docs: 0, link: null, children });

// ids as the drivers write them: what is inside what is not read from them
const ROOT = node(
  "/",
  "folder",
  node("orders.py", "file", node("orders.py::Order", "class", node("orders.py::Order.total", "function", node("orders.py::Order.total.<locals>.add", "function")), node("orders.py::Order.ship", "function")), node("orders.py::post", "function")),
  node("s.rs", "file", node("s.rs::S", "class"), node("s.rs::impl S", "class", node("s.rs::S::m", "function"))),
);

const rows: [name: string, key: string, held: string[], by: string | null][] = [
  ["nothing is held", "orders.py::post", [], null],
  ["its own draft", "orders.py::post", ["orders.py::post"], "orders.py::post"],
  ["a function of a file with a draft", "orders.py::post", ["orders.py"], "orders.py"],
  ["a file with a draft in one of its functions", "orders.py", ["orders.py::Order.ship"], "orders.py::Order.ship"],
  ["a method of a class with a draft", "orders.py::Order.ship", ["orders.py::Order"], "orders.py::Order"],
  ["a class with a draft two levels down", "orders.py::Order", ["orders.py::Order.total.<locals>.add"], "orders.py::Order.total.<locals>.add"],
  ["the nearest one around", "orders.py::Order.total.<locals>.add", ["orders.py", "orders.py::Order.total"], "orders.py::Order.total"],
  ["itself before one around", "orders.py::Order.ship", ["orders.py", "orders.py::Order.ship"], "orders.py::Order.ship"],
  ["a sibling does not hold it", "orders.py::Order.ship", ["orders.py::Order.total", "orders.py::post"], null],
  ["another file does not", "orders.py::post", ["s.rs"], null],
  ["Rust: a method is inside its impl", "s.rs::S::m", ["s.rs::impl S"], "s.rs::impl S"],
  ["Rust: and not inside the struct, whose name its id begins with", "s.rs::S::m", ["s.rs::S"], null],
  ["a file that has no node: its own draft", "README.md", ["README.md"], "README.md"],
  ["and no other", "README.md", ["orders.py"], null],
];

for (const [name, key, held, by] of rows) {
  test(`held: ${name}`, () => assert.equal(heldBy(ROOT, key, held), by));
}

test("with no tree yet, only a node's own draft holds it", () => {
  assert.equal(heldBy(null, "a", ["a"]), "a");
  assert.equal(heldBy(null, "a::f", ["a"]), null);
});

test("the line names the node only when it is another one", () => {
  assert.equal(heldText("the code editor", null), "Being edited in the code editor");
  assert.equal(heldText("a card", "orders.py"), "orders.py is being edited in a card");
});
