import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

import { isNested, namePieces, shortName } from "./qualname.ts";

// The table the core is tested against too (docs/43-rust-driver.md §4.1).
const cases: { name: string; pieces: string[]; short: string; nested: [string, string] | null }[] = JSON.parse(
  readFileSync(new URL("../crates/vnoc-domain/tests/qualname_cases.json", import.meta.url), "utf8"),
);

test("the table of cases", () => {
  assert.ok(cases.length >= 16);
  for (const { name, pieces, short, nested } of cases) {
    assert.deepEqual(namePieces(name), pieces, name);
    assert.equal(shortName(name), short, name);
    assert.equal(isNested(name), nested !== null, name);
  }
});
