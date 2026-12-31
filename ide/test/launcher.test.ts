import assert from "node:assert/strict";
import { spawn, spawnSync } from "node:child_process";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { type TestContext, test } from "node:test";
import { fileURLToPath } from "node:url";

import { findPrograms } from "../launcher/programs.ts";

const launcher = fileURLToPath(new URL("../launcher/vnoc.ts", import.meta.url));
const windows = process.platform === "win32";

/** A folder of programs whose `vnoc` is this shell script. */
function programs(t: TestContext, script: string): string {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-programs-"));
  t.after(() => fs.rmSync(folder, { recursive: true, force: true }));
  fs.writeFileSync(path.join(folder, windows ? "vnoc.exe" : "vnoc"), `#!/bin/sh\n${script}\n`, { mode: 0o755 });
  return folder;
}

/** Never the person's own home folder: each test's is beside its programs, and goes with them. */
const environment = (VNOC_PROGRAMS: string) => ({ ...process.env, VNOC_PROGRAMS, VNOC_HOME: path.join(VNOC_PROGRAMS, "home") });

const run = (args: string[], folder: string, input?: string) => spawnSync(process.execPath, ["--experimental-strip-types", "--no-warnings", launcher, ...args], { env: environment(folder), input, encoding: "utf8" });

test("without VNOC_PROGRAMS, or with no program there, a sentence says what to do", (t) => {
  assert.match((findPrograms({}) as { error: string }).error, /set VNOC_PROGRAMS/);
  const empty = fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-empty-"));
  t.after(() => fs.rmSync(empty, { recursive: true, force: true }));
  assert.match((findPrograms({ VNOC_PROGRAMS: empty }) as { error: string }).error, /There is no `vnoc` in/);
});

test("the core and its drivers are found in the folder", (t) => {
  const folder = programs(t, "exit 0");
  const exe = windows ? ".exe" : "";
  for (const name of ["vnoc-driver-python", "vnoc-driver-bend"]) fs.writeFileSync(path.join(folder, name + exe), "");
  fs.writeFileSync(path.join(folder, "vnoc-driver-python.d"), "");
  assert.deepEqual(findPrograms({ VNOC_PROGRAMS: folder }), {
    core: path.join(folder, `vnoc${exe}`),
    drivers: [path.join(folder, `vnoc-driver-bend${exe}`), path.join(folder, `vnoc-driver-python${exe}`)],
  });
});

test("a command that is not `ui` is the program's: its arguments, streams and exit code", { skip: windows && "the pretend program is a shell script" }, (t) => {
  const folder = programs(t, 'for a in "$@"; do echo "[$a]"; done; cat; echo oops >&2; exit 7');
  const result = run(["show", "a file.py::f", "--json"], folder, "from stdin\n");
  assert.equal(result.stdout, "[show]\n[a file.py::f]\n[--json]\nfrom stdin\n");
  assert.equal(result.stderr, "oops\n");
  assert.equal(result.status, 7);
});

test("a signal that ends the program ends the launcher the same way", { skip: windows && "signals" }, async (t) => {
  const folder = programs(t, "echo ready; exec sleep 30");
  const child = spawn(process.execPath, ["--experimental-strip-types", "--no-warnings", launcher, "status"], { env: environment(folder), stdio: ["ignore", "pipe", "inherit"] });
  t.after(() => void child.kill("SIGKILL"));
  await new Promise((resolve) => child.stdout.once("data", resolve));
  const ended = new Promise((resolve) => child.once("exit", (_code, signal) => resolve(signal)));
  child.kill("SIGTERM");
  assert.equal(await ended, "SIGTERM");
});

test("`ui` with a folder that is not there, or a flag it does not know, is refused", (t) => {
  const folder = programs(t, "exit 0");
  const missing = run(["ui", path.join(folder, "nothing")], folder);
  assert.match(missing.stderr, /is not a folder/);
  assert.equal(missing.status, 2);
  for (const words of [["--stop"], ["stop", "--no-open"], ["status", "extra"]]) {
    const refused = run(["ui", ...words], folder);
    assert.match(refused.stderr, /Usage: vnoc ui/, words.join(" "));
    assert.equal(refused.status, 2);
  }
});
