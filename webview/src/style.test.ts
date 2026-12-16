import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";

// docs/29-tasks/build/05, TK38e: Cursor writes the editor's webview defaults (`body { padding: 0 20px }`) outside any CSS layer, where they beat Tailwind's reset. The page resets them in a rule
// that is outside every layer too, and more specific than the editor's. This reads the top level of `style.css`: a rule at depth 0, in no `@layer`.

const css = readFileSync(new URL("./style.css", import.meta.url), "utf8").replace(/\/\*[\s\S]*?\*\//g, "");

/** The blocks at the top level of the file: `{ head, body }`, the head being the selector or the at-rule's prelude. */
function topLevel(text: string): { head: string; body: string }[] {
  const blocks: { head: string; body: string }[] = [];
  let depth = 0;
  let head = "";
  let body = "";
  for (const ch of text) {
    if (ch === "{") {
      depth++;
      if (depth === 1) continue;
    } else if (ch === "}") {
      depth--;
      if (depth === 0) {
        blocks.push({ head: head.trim(), body });
        head = "";
        body = "";
        continue;
      }
    } else if (ch === ";" && depth === 0) {
      head = ""; // an `@import …;`
      continue;
    }
    if (depth === 0) head += ch;
    else body += ch;
  }
  return blocks;
}

const blocks = topLevel(css);
const rule = (selector: string) => blocks.find((b) => b.head === selector);

test("the page resets the body's padding outside every layer, and more specifically than the editor's `body`", () => {
  const reset = rule("html body");
  assert.ok(reset, "a top-level `html body` rule");
  assert.match(reset.body, /padding:\s*0\s*;/);
});

test("no rule of the file is inside a layer: the reset would lose to the editor's again", () => {
  assert.equal(
    blocks.filter((b) => b.head.startsWith("@layer")).length,
    0,
  );
});

test("a class on a `code`, and on an input that has an `outline-…`, still decides: the editor's unlayered values are handed back to the layers", () => {
  assert.match(rule("html code[class]")?.body ?? "", /padding:\s*revert-layer/);
  assert.match(rule('html :is(input, select, textarea, a)[class*="outline"]:focus')?.body ?? "", /outline:\s*revert-layer/);
});
