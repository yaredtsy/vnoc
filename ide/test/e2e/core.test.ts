import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

import { until } from "@vnoc/host/pretend.ts";

import { findPrograms } from "../../launcher/programs.ts";
import { ProcessLink } from "../../server/coreLink.ts";
import { createStore } from "../../server/editor/store.ts";
import { openHome } from "../../server/home.ts";
import { createOpenIn } from "../../server/openIn.ts";
import { createProject } from "../../server/project.ts";
import { createThemes } from "../../server/themes.ts";
import type { ToShell } from "../../wire.ts";

// A project of the server over a real core, with no browser. It needs `cargo build -p vnoc` and `node ide/scripts/programs.mjs`.

const ide = fileURLToPath(new URL("../..", import.meta.url));

test("*Add Doc* writes the ID line on disk: the core takes the document as the server sends it, and `\\r\\n` stays", async (t) => {
  const programs = findPrograms({ VNOC_PROGRAMS: process.env.VNOC_PROGRAMS ?? path.join(ide, ".programs") });
  assert.ok(!("error" in programs), "error" in programs ? programs.error : "");
  const tmp = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-core-")));
  const folder = path.join(tmp, "project");
  const file = path.join(folder, "a.py");
  fs.mkdirSync(folder);
  fs.writeFileSync(file, "def f():\r\n    return 1\r\n");
  execFileSync("git", ["init", "-q"], { cwd: folder });

  const lines: string[] = [];
  const project = createProject({
    folder,
    store: createStore(openHome(path.join(tmp, "home"), () => {}), "windows/000000000000.json", () => {}),
    link: () => new ProcessLink({ command: programs.core, args: ["--stdio"], initializationOptions: () => ({ drivers: programs.drivers, root: folder, trusted: false }), log: (line) => lines.push(line) }),
    trust: () => {},
    trusted: () => false,
    log: (line) => lines.push(line),
    logText: () => lines.join("\n"),
    themes: createThemes(openHome(path.join(tmp, "home"), () => {})),
    openIn: createOpenIn(openHome(path.join(tmp, "home"), () => {})),
  });
  t.after(async () => {
    await project.stop();
    fs.rmSync(tmp, { recursive: true, force: true });
  });

  const got: ToShell[] = [];
  const line = project.connect((message) => {
    got.push(message);
    // the shell's part: *Add Doc*'s title box, and the question of a project that has no `.vnoc/`
    if (!("ask" in message)) return;
    if (message.kind === "input") setImmediate(() => line.receive({ answer: message.ask, value: { value: "Overview", choice: 0 } }));
    if (message.kind === "confirm") setImmediate(() => line.receive({ answer: message.ask, value: "Add doc" }));
  }, []);
  const ask = async (id: number, method: string, params?: object) => {
    line.receive({ page: "sidebar", message: { type: "req", id, method, params } as never });
    const answer = () => got.find((m) => "to" in m && m.message.type === "res" && m.message.id === id);
    await until(`the answer to ${method}`, () => answer() !== undefined).catch((e) => assert.fail(`${e.message}\n${lines.join("\n")}`));
    return (answer() as unknown as { message: { result?: unknown; error?: string } }).message;
  };

  await ask(1, "structure");
  assert.deepEqual(await ask(2, "addDoc", { key: "a.py::f" }), { type: "res", id: 2, result: { added: true } }, lines.join("\n"));
  assert.match(fs.readFileSync(file, "utf8"), /^def f\(\):\r\n    """ID: [0-9A-Z]+"""\r\n    return 1\r\n$/);
  // the new doc is chosen on the docs page
  const shown = got.find((m) => "show" in m && m.show === "page" && m.page === "docs") as { node?: string; doc?: string };
  assert.equal(shown.node, "a.py::f");
  assert.ok(shown.doc && fs.existsSync(shown.doc));
});
