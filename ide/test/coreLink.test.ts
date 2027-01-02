import assert from "node:assert/strict";
import * as fs from "node:fs";
import * as os from "node:os";
import * as path from "node:path";
import { type TestContext, test } from "node:test";
import { fileURLToPath } from "node:url";

import { ProcessLink } from "../server/coreLink.ts";

const core = fileURLToPath(new URL("pretendCore.mjs", import.meta.url));

interface Received {
  pid: number;
  id?: number;
  method: string;
  params?: unknown;
}

function open(t: TestContext, options: { mode?: "stubborn" | "broken"; killAfterMs?: number } = {}) {
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-link-"));
  const file = path.join(folder, "received");
  const link = new ProcessLink({
    command: process.execPath,
    args: [core, file, ...(options.mode ? [options.mode] : [])],
    initializationOptions: () => ({ drivers: ["/d"], root: "/p", trusted: false }),
    log: () => {},
    killAfterMs: options.killAfterMs,
  });
  const running: number[] = [];
  const stopped: string[] = [];
  const heard: unknown[] = [];
  link.onRunning(() => running.push(running.length + 1));
  link.onStopped((reason) => stopped.push(reason));
  link.on("vnoc/indexChanged", (p) => heard.push(p));
  t.after(async () => {
    await link.stop();
    fs.rmSync(folder, { recursive: true, force: true });
  });
  const received = (): Received[] => fs.readFileSync(file, "utf8").trim().split("\n").map((line) => JSON.parse(line));
  const pids = () => [...new Set(received().map((m) => m.pid))];
  return { link, received, pids, running, stopped, heard };
}

const alive = (pid: number) => {
  try {
    return process.kill(pid, 0);
  } catch {
    return false;
  }
};

test("it greets the core as the extension does, and asks with params or with none", async (t) => {
  const { link, received, running, heard } = open(t);
  await link.start();
  assert.equal(link.version(), "9.9.9");
  assert.deepEqual(running, [1]);

  const bare = await link.request<Record<string, unknown>>("echo");
  assert.ok(!("params" in bare), "no parameters is no `params` member");
  const full = await link.request<{ params: unknown }>("echo", { path: "a" });
  assert.deepEqual(full.params, { path: "a" });
  await link.notify("vnoc/filesChanged", { paths: ["x"] });
  await link.request("say");
  assert.deepEqual(heard, [{ revision: 5 }]);

  const [initialize, initialized, ...rest] = received();
  assert.deepEqual(initialize.params, { processId: process.pid, capabilities: {}, initializationOptions: { drivers: ["/d"], root: "/p", trusted: false } });
  assert.equal(initialized.method, "initialized");
  assert.deepEqual(rest.find((m) => m.method === "vnoc/filesChanged")!.params, { paths: ["x"] });
});

test("an aborted request is cancelled in the core", async (t) => {
  const { link, received } = open(t);
  await link.start();
  const abort = new AbortController();
  const hanging = link.request("hang", { key: "k" }, abort.signal);
  await link.request("echo"); // the request before this one has arrived
  abort.abort();
  await assert.rejects(hanging, /cancelled/);
  const asked = received().find((m) => m.method === "hang")!;
  assert.deepEqual(received().find((m) => m.method === "$/cancelRequest")!.params, { id: asked.id });
});

test("a core that dies is started again, four times; the fifth death ends it", async (t) => {
  const { link, pids, running, stopped } = open(t);
  await link.start();
  for (let death = 1; death <= 4; death++) {
    await assert.rejects(link.request("die"));
    await link.request("echo"); // waits for the next one
    assert.equal(pids().length, death + 1);
    assert.deepEqual(stopped, []);
  }
  assert.equal(running.length, 5);
  await assert.rejects(link.request("die"));
  await assert.rejects(link.request("echo"), /is not started again|is not running/);
  while (stopped.length === 0) await new Promise((resolve) => setTimeout(resolve, 5));
  assert.equal(stopped.length, 1);
  assert.match(stopped[0], /stopped 5 times/);
  assert.equal(pids().length, 5);
  assert.equal(link.version(), undefined);

  // the person's *Try Again*
  await link.restart();
  await link.request("echo");
  assert.equal(pids().length, 6);
});

test("a core that ends before it answers `initialize` fails the start", async (t) => {
  const { link, running } = open(t, { mode: "broken" });
  await assert.rejects(link.start());
  await assert.rejects(link.request("echo"));
  assert.deepEqual(running, []);
});

test("stop ends the core", async (t) => {
  const { link, received, pids, stopped } = open(t);
  await link.start();
  await link.stop();
  assert.deepEqual(received().slice(-2).map((m) => m.method), ["shutdown", "exit"]);
  assert.ok(!alive(pids()[0]));
  assert.equal(pids().length, 1, "a core that was stopped is not started again");
  assert.deepEqual(stopped, []);
});

test("a core that does not end is killed", async (t) => {
  const { link, pids } = open(t, { mode: "stubborn", killAfterMs: 200 });
  await link.start();
  await link.stop();
  assert.ok(!alive(pids()[0]));
});

// the library throws where nobody can catch it when a write to a process fails: the server, with every project of it, would end
test("a core that cannot be started fails the start, and nothing is left unhandled", async (t) => {
  const link = new ProcessLink({ command: path.join(os.tmpdir(), "vnoc-there-is-no-core"), args: ["--stdio"], initializationOptions: () => ({}), log: () => {} });
  t.after(() => link.stop());
  await assert.rejects(link.start(), /could not be started/);
  await assert.rejects(link.request("echo"), /could not be started/);
  await new Promise((resolve) => setTimeout(resolve, 50));
});
