import assert from "node:assert/strict";
import * as fs from "node:fs";
import { test } from "node:test";

import { usedNames } from "../../tools/theme/names.mjs";

// `shell/theme.css`, as `tools/theme/read.mjs` wrote it: a colour for each name the pages and the shell use, in both themes. A new name with no colour
// fails here: run the tool.

const css = fs.readFileSync(new URL("../shell/theme.css", import.meta.url), "utf8");

/** The declarations of each rule whose selector is this one, in the file's order. */
function rules(theme: string): Map<string, string>[] {
  const found = [...css.matchAll(new RegExp(`:root\\[data-theme="${theme}"\\] \\{([^}]*)\\}`, "g"))];
  return found.map(([, body]) => new Map([...body.matchAll(/^\s*(--vscode-[A-Za-z0-9-]+|color-scheme): (.*);$/gm)].map(([, name, value]) => [name, value])));
}

/** The names the file says VS Code leaves empty in a theme. */
const empty = (theme: "dark" | "light") => new RegExp(`^ *empty ${theme}:(.*)$`, "m").exec(css)![1].split(" ").filter(Boolean);

test("each name that is used has a colour in both themes, or is written down as empty", () => {
  const names = usedNames();
  assert.ok(names.includes("--vscode-editor-background") && names.length > 50, "the files were read");
  for (const theme of ["dark", "light"] as const) {
    const [values] = rules(theme);
    assert.deepEqual(names.filter((name) => !values.has(name)), [], `${theme}: run node tools/theme/read.mjs`);
    assert.equal(values.get("color-scheme"), theme);
    assert.deepEqual([...values].filter(([, value]) => value === "initial").map(([name]) => name), empty(theme), theme);
    assert.ok(![...values.values()].includes(""), theme);
  }
});

test("look.css, the browser's own, has the same names for both themes, and follows the computer too", () => {
  const look = fs.readFileSync(new URL("../shell/look.css", import.meta.url), "utf8");
  const of = (theme: string, part = "") =>
    [...look.matchAll(new RegExp(`:root\\[data-theme="${theme}"\\]${part.replace(/[[\]().]/g, "\\$&")} \\{([^}]*)\\}`, "g"))].map(([, body]) => body.replace(/\s+/g, " ").replace(/ \/\*.*?\*\//g, "").trim());
  for (const part of ["", ' [data-mode="sidebar"]', ' :is([data-mode="sidebar"], .side, .list)']) {
    const dark = of("dark", part);
    const light = of("light", part);
    // what follows the computer is what the two themes say
    assert.deepEqual(of("system", part), [...dark, ...light], part);
    assert.equal(light.length, 1, part);
  }
  const names = (body: string) => [...body.matchAll(/(--[\w-]+):/g)].map(([, name]) => name);
  assert.deepEqual(names(of("dark")[0]), names(of("light")[0]));
  assert.ok(names(of("dark")[0]).includes("--brand") && !look.includes("--vscode-"));
});

test("*Same as the Computer* is the dark theme on a dark one and the light theme else; no font is there", () => {
  const [dark] = rules("dark");
  const [light] = rules("light");
  assert.deepEqual(rules("system"), [dark, light]);
  assert.match(css, /@media \(prefers-color-scheme: dark\) \{\s*:root\[data-theme="system"\]/);
  assert.match(css, /@media not \(prefers-color-scheme: dark\) \{\s*:root\[data-theme="system"\]/);
  assert.notEqual(dark.get("--vscode-editor-background"), light.get("--vscode-editor-background"));
  assert.match(css, /From VS Code \d+\.\d+/);
  assert.ok(![...dark.keys()].some((name) => name.includes("-font-")));
});
