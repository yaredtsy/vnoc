import assert from "node:assert/strict";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { type TestContext, test } from "node:test";

import { until } from "@vnoc/host/pretend.ts";

import { openHome } from "../server/home.ts";
import { EDITORS, type Places, createOpenIn, findEditors, startProgram } from "../server/openIn.ts";

const temporary = (t: TestContext) => {
  const folder = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-open-")));
  t.after(() => fs.rmSync(folder, { recursive: true, force: true, maxRetries: 5 }));
  return folder;
};

const put = (file: string, text = "", mode = 0o755) => {
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, text, { mode });
  return file;
};

/** What a shell would make something else of. */
const HARD = ["a path with a space", `it's "quoted"`, "$(touch owned)", "a;b", "a&b", "%PATH%", "*"];

test("a program is started without a shell: each argument is as it was, and it hears nothing of VS Code", async (t) => {
  const folder = temporary(t);
  const said = path.join(folder, "said.json");
  const script = put(path.join(folder, "write.mjs"), `import * as fs from "node:fs";
fs.writeFileSync(${JSON.stringify(said)} + ".part", JSON.stringify({ argv: process.argv.slice(2), env: Object.keys(process.env), cwd: process.cwd() }));
fs.renameSync(${JSON.stringify(said)} + ".part", ${JSON.stringify(said)});
`);
  await startProgram(process.execPath, [script, ...HARD], { ...process.env, ELECTRON_RUN_AS_NODE: "1", VSCODE_IPC_HOOK_CLI: "x", VNOC_KEPT: "1" });
  await until("the program's words", () => fs.existsSync(said));
  const { argv, env, cwd } = JSON.parse(fs.readFileSync(said, "utf8")) as { argv: string[]; env: string[]; cwd: string };
  assert.deepEqual(argv, HARD);
  assert.deepEqual(env.filter((name) => name === "ELECTRON_RUN_AS_NODE" || name.startsWith("VSCODE_")), []);
  assert.ok(env.includes("VNOC_KEPT"));
  assert.equal(fs.realpathSync.native(cwd), fs.realpathSync.native(os.homedir()));
  await assert.rejects(startProgram(path.join(folder, "no-such-program"), [], process.env));
});

test("a program that ends with an error at once could not be started; one that goes on, or ends well, was", async (t) => {
  const folder = temporary(t);
  const script = (name: string, body: string) => put(path.join(folder, name), body);
  const run = (file: string, failsMs: number) => startProgram(process.execPath, [file], process.env, failsMs);
  await assert.rejects(run(script("fails.mjs", "process.exit(3);"), 10_000), /^Error: it ended with exit code 3$/);
  if (process.platform !== "win32") await assert.rejects(run(script("killed.mjs", 'process.kill(process.pid, "SIGKILL");'), 10_000), /^Error: it was ended by SIGKILL$/);
  await run(script("ends.mjs", ""), 10_000);
  // still running when the time is over; it ends by itself soon after
  const before = Date.now();
  await run(script("goes-on.mjs", "setTimeout(() => process.exit(1), 1500);"), 200);
  assert.ok(Date.now() - before < 1400, "the end of the program was not waited for");
});

test("an editor that fails at once is not the one used last", { skip: process.platform === "win32" }, async (t) => {
  const tmp = temporary(t);
  const home = openHome(path.join(tmp, "home"), () => {});
  const program = put(path.join(tmp, "bin", "code"), "#!/bin/sh\nexit 1\n");
  const openIn = createOpenIn(home, { env: {}, platform: process.platform, applications: "" });
  await assert.rejects(openIn.open({ id: "vscode", name: "VS Code", program }, tmp, undefined, 1), /exit code 1/);
  assert.equal(openIn.last(), undefined);
});

test("each editor is given the folder, and the file at its line", () => {
  const args = (id: string, file?: string) => EDITORS.find((kind) => kind.id === id)!.args("/p", file, 7);
  for (const id of ["vscode", "cursor"]) assert.deepEqual(args(id, "/p/a.py"), ["/p", "--goto", "/p/a.py:7"]);
  for (const id of ["zed", "sublime"]) assert.deepEqual(args(id, "/p/a.py"), ["/p", "/p/a.py:7"]);
  assert.deepEqual(args("idea", "/p/a.py"), ["/p", "--line", "7", "/p/a.py"]);
  for (const kind of EDITORS) assert.deepEqual(args(kind.id), ["/p"]);
});

test("the editors that are on the PATH or among the applications, and never a program of the project", { skip: process.platform === "win32" }, async (t) => {
  const tmp = temporary(t);
  const project = path.join(tmp, "project");
  const bin = path.join(tmp, "bin");
  const applications = path.join(tmp, "Applications");
  const code = put(path.join(bin, "code"));
  put(path.join(bin, "subl"), "", 0o644);
  put(path.join(project, "node_modules", ".bin", "cursor"));
  put(path.join(project, "own", "zed"));
  // one that leads into the project
  fs.symlinkSync(path.join(project, "own", "zed"), path.join(bin, "zed"));
  const zed = put(path.join(applications, "Zed.app", "Contents", "MacOS", "cli"));
  put(path.join(applications, "Visual Studio Code.app", "Contents", "Resources", "app", "bin", "code"));
  const places: Places = { env: { PATH: ["node_modules/.bin", path.join(project, "node_modules", ".bin"), bin].join(":") }, platform: "darwin", applications };
  assert.deepEqual(await findEditors(project, places), [
    { id: "vscode", name: "VS Code", program: code },
    { id: "zed", name: "Zed", program: zed },
  ]);
  assert.deepEqual((await findEditors(project, { ...places, platform: "linux" })).map((found) => found.id), ["vscode"]);
});

test("on Windows an editor is its `.exe`: never the `.cmd` that is on the PATH", async (t) => {
  const tmp = temporary(t);
  const code = put(path.join(tmp, "Microsoft VS Code", "Code.exe"));
  put(path.join(tmp, "Microsoft VS Code", "bin", "code.cmd"));
  put(path.join(tmp, "cursor", "resources", "app", "bin", "cursor.cmd"));
  const cursor = put(path.join(tmp, "cursor", "Cursor.exe"));
  // a `.cmd` with no `.exe` of ours
  put(path.join(tmp, "other", "zed.cmd"));
  const subl = put(path.join(tmp, "ProgramFiles", "Sublime Text", "subl.exe"));
  const folders = [path.join(tmp, "Microsoft VS Code", "bin"), path.join(tmp, "cursor", "resources", "app", "bin"), path.join(tmp, "other")];
  // `;` parts them there; with one folder each nothing here depends on the system's own
  const found = [];
  for (const folder of folders) found.push(...(await findEditors(path.join(tmp, "project"), { env: { Path: folder, ProgramFiles: path.join(tmp, "ProgramFiles") }, platform: "win32", applications: "" })));
  assert.deepEqual([...new Set(found.map((one) => one.program))].sort(), [code, cursor, subl].sort());
});

test("the one used last is remembered, and the other settings stay", { skip: process.platform === "win32" }, async (t) => {
  const tmp = temporary(t);
  const home = openHome(path.join(tmp, "home"), () => {});
  home.write("settings.json", { theme: "dark", port: 4100 });
  const program = put(path.join(tmp, "bin", "code"), "#!/bin/sh\n");
  const openIn = createOpenIn(home, { env: {}, platform: process.platform, applications: "" });
  assert.equal(openIn.last(), undefined);
  await openIn.open({ id: "vscode", name: "VS Code", program }, tmp, undefined, 1);
  assert.equal(openIn.last(), "vscode");
  assert.deepEqual(home.read("settings.json", (v): v is object => true), { theme: "dark", port: 4100, openIn: "vscode" });
});
