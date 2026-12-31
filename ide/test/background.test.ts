import assert from "node:assert/strict";
import { type ChildProcess, execFileSync, spawn } from "node:child_process";
import * as fs from "node:fs";
import * as http from "node:http";
import * as net from "node:net";
import * as os from "node:os";
import * as path from "node:path";
import { type TestContext, test } from "node:test";
import { fileURLToPath } from "node:url";

import { until } from "@vnoc/host/pretend.ts";

import { openFolder } from "../launcher/attach.ts";
import { findServer } from "../server/client.ts";
import { VERSION } from "../server/version.ts";

// `vnoc ui` as a person runs it: the server is a process in the background. Each test has its own home folder, and whatever it started is ended,
// also when it fails. Its core is a pretend one, which says what `vnoc root` would.

const launcher = fileURLToPath(new URL("../launcher/vnoc.ts", import.meta.url));
const pretendServer = fileURLToPath(new URL("pretendServer.mjs", import.meta.url));
const windows = process.platform === "win32";

const listening = (server: net.Server) => new Promise<number>((resolve) => server.listen(0, "127.0.0.1", () => resolve((server.address() as net.AddressInfo).port)));

async function freePort(): Promise<number> {
  const probe = net.createServer();
  const port = await listening(probe);
  await new Promise((resolve) => probe.close(resolve));
  return port;
}

/** `node:test` runs a test's `after` hooks in the order they were added; what is added here is undone the last first. */
function inReverse(t: TestContext) {
  const undo: (() => unknown)[] = [];
  t.after(async () => {
    for (const one of undo.reverse()) await one();
  });
  return (one: () => unknown) => void undo.push(one);
}

const alive = (pid: number) => {
  try {
    return process.kill(pid, 0);
  } catch {
    return false;
  }
};

/** The processes whose command line names this test's own folder: its server, and no other of anybody's. Not on Windows, which has no `ps`. */
function ours(tmp: string): number[] {
  if (windows) return [];
  return execFileSync("ps", ["-A", "-ww", "-o", "pid=,args="], { encoding: "utf8" })
    .split("\n")
    .filter((row) => row.includes(tmp))
    .map((row) => Number(row.trim().split(/\s+/)[0]));
}

/** A program that answers `root` with the folder it is run in. On Windows it is node itself, which then runs the file `root` of that folder. */
function pretendCore(programs: string, projects: string[]): void {
  if (!windows) return fs.writeFileSync(path.join(programs, "vnoc"), '#!/bin/sh\n[ "$1" = root ] && pwd -P\nexit 0\n', { mode: 0o755 });
  fs.copyFileSync(process.execPath, path.join(programs, "vnoc.exe"));
  for (const project of projects) fs.writeFileSync(path.join(project, "root"), 'process.stdout.write(process.cwd() + "\\n");\n');
}

/** Two project folders, and a home folder whose settings name a free port. */
async function setUp(t: TestContext) {
  const tmp = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-background-")));
  const cleanUp = inReverse(t);
  cleanUp(() => fs.rmSync(tmp, { recursive: true, force: true, maxRetries: 5 }));
  const [programs, one, two, home] = ["programs", "one", "two", "home"].map((name) => path.join(tmp, name));
  for (const folder of [programs, one, two, home]) fs.mkdirSync(folder);
  pretendCore(programs, [one, two]);
  const port = await freePort();
  fs.writeFileSync(path.join(home, "settings.json"), JSON.stringify({ port }));
  const env = { ...process.env, VNOC_PROGRAMS: programs, VNOC_HOME: home };

  /** a `vnoc ui …`, to its end */
  const run = (words: string[], more: NodeJS.ProcessEnv = {}) =>
    new Promise<{ code: number | null; out: string; err: string; child: ChildProcess }>((resolve) => {
      // a group of its own, as a shell gives each command: what is sent to it is sent to all of it
      const child = spawn(process.execPath, ["--experimental-strip-types", "--no-warnings", launcher, "ui", ...words], { env: { ...env, ...more }, detached: !windows, stdio: ["ignore", "pipe", "pipe"] });
      let out = "";
      let err = "";
      child.stdout!.on("data", (part) => (out += part));
      child.stderr!.on("data", (part) => (err += part));
      child.once("close", (code) => resolve({ code, out, err, child }));
    });
  // whatever a test leaves, also one that failed
  cleanUp(async () => {
    await run(["stop"]);
    const found = await findServer(home);
    for (const pid of new Set([...ours(tmp), ...(found ? [found.pid] : [])])) if (alive(pid)) process.kill(pid, "SIGKILL");
    await until("no process of this test", () => ours(tmp).length === 0);
  });

  /** `vnoc ui <folder> --no-open`, which must do well */
  const ui = async (folder: string) => {
    const result = await run([folder, "--no-open"]);
    assert.deepEqual([result.code, result.err], [0, ""]);
    const address = /^V-NOC is at (http:\/\/127\.0\.0\.1:(\d+)\/enter\/[A-Za-z0-9_-]{43})\n$/.exec(result.out);
    assert.ok(address, result.out);
    return { url: address[1], port: Number(address[2]), child: result.child };
  };
  const file = path.join(home, "server.json");
  const read = (name: string) => JSON.parse(fs.readFileSync(path.join(home, name), "utf8"));
  const log = () => fs.readFileSync(path.join(home, "server.log"), "utf8");
  return { tmp, home, one, two, port, env, file, read, log, run, ui, cleanUp };
}

const status = (url: string) =>
  new Promise<number>((resolve, reject) => http.get(url, { agent: false }, (response) => (response.resume(), resolve(response.statusCode!))).on("error", reject));

test("`vnoc ui` starts a server in the background and ends; the next one asks it; `status` and `stop`", async (t) => {
  const { tmp, home, one, two, port, file, read, log, run, ui } = await setUp(t);
  assert.deepEqual(await run(["status"]).then((r) => [r.code, r.out]), [1, "V-NOC is not running.\n"]);
  assert.deepEqual(await run(["stop"]).then((r) => [r.code, r.out]), [0, "V-NOC is not running.\n"]);

  let started = Date.now();
  const first = await ui(one);
  t.diagnostic(`with no server: ${Date.now() - started} ms`);
  assert.equal(first.port, port);
  const written = read("server.json");
  assert.ok(written.pid !== first.child.pid && alive(written.pid), "the server is another process, and it goes on");
  assert.equal(await status(first.url), 200);
  if (!windows) {
    // Ctrl+C in the terminal, and the terminal closing, reach the processes of its command: the server is none of them
    for (const signal of ["SIGINT", "SIGHUP"] as const) assert.throws(() => process.kill(-first.child.pid!, signal), /ESRCH/);
    assert.deepEqual(ours(tmp), [written.pid]);
  }

  started = Date.now();
  const second = await ui(two);
  t.diagnostic(`with a server that runs: ${Date.now() - started} ms`);
  assert.equal(second.port, port);
  assert.deepEqual(read("server.json"), written);
  assert.deepEqual(read("projects.json").projects.map((r: { path: string }) => r.path), [one, two]);

  const told = await run(["status"]);
  assert.deepEqual([told.code, told.out], [0, `V-NOC ${VERSION} is at http://127.0.0.1:${port}/\nNo project is open.\n`]);

  for (const url of [first.url, second.url]) assert.ok(!log().includes(new URL(url).pathname.slice("/enter/".length)));
  assert.ok(!log().includes(written.token));
  const stopped = await run(["stop"]);
  assert.deepEqual([stopped.code, stopped.out, stopped.err], [0, "V-NOC stopped.\n", ""]);
  assert.ok(!alive(written.pid), "the process has ended when `stop` says so");
  assert.ok(!fs.existsSync(file));
  assert.deepEqual(ours(tmp), []);
  assert.equal(fs.readFileSync(path.join(home, "start.log"), "utf8"), "", "it said nothing outside its log");
});

test("two `vnoc ui` at the same moment: one server, and the log of the first is whole", async (t) => {
  const { tmp, one, two, port, read, log, run, ui } = await setUp(t);
  for (let time = 0; time < 3; time++) {
    const both = await Promise.all([ui(one), ui(two)]);
    assert.deepEqual(both.map((b) => b.port), [port, port]);
    // the one that was not first ends by itself
    if (!windows) await until("one server", () => ours(tmp).length === 1);
    const server = read("server.json");
    if (!windows) assert.deepEqual(ours(tmp), [server.pid]);
    const lines = log();
    assert.equal(lines.match(/listens on/g)!.length, 1, lines);
    assert.match(lines.split("\n")[0], /listens on/, "nothing is before it, and nothing has cut it off");
    assert.equal(lines.match(/asked to open/g)!.length, 2, lines);
    assert.equal(await run(["stop"]).then((r) => r.out), "V-NOC stopped.\n");
  }
});

test("a port that is taken by something else: the server takes a free one, and it is the same the next time", async (t) => {
  const { one, port, read, run, ui, cleanUp } = await setUp(t);
  const other = http.createServer((_request, response) => response.end("<!doctype html>"));
  await new Promise<void>((resolve) => other.listen(port, "127.0.0.1", resolve));
  cleanUp(() => new Promise((resolve) => (other.closeAllConnections(), other.close(resolve))));
  const first = await ui(one);
  assert.notEqual(first.port, port);
  assert.equal(read("settings.json").port, first.port);
  await run(["stop"]);
  assert.equal((await ui(one)).port, first.port);
});

test("a `server.json` that a crash left is no server: a new one starts", async (t) => {
  const { one, port, file, read, ui, cleanUp } = await setUp(t);
  const silent = net.createServer(() => {});
  const held: net.Socket[] = [];
  silent.on("connection", (socket) => held.push(socket));
  const other = http.createServer((_request, response) => response.end("<!doctype html>"));
  cleanUp(() => {
    held.forEach((socket) => socket.destroy());
    silent.close();
    other.closeAllConnections();
    other.close();
  });
  // a real crash: the server is ended with no time to remove its file
  await ui(one);
  const crashed = read("server.json");
  process.kill(crashed.pid, "SIGKILL");
  await until("its end", () => !alive(crashed.pid));
  assert.ok(fs.existsSync(file));
  assert.equal((await ui(one)).port, port);
  assert.notEqual(read("server.json").pid, crashed.pid);

  // and one whose port answers nothing, or is something else's by now
  for (const at of [1, await listening(silent), await listening(other)]) {
    const found = read("server.json");
    process.kill(found.pid, "SIGKILL");
    await until("its end", () => !alive(found.pid));
    fs.writeFileSync(file, JSON.stringify({ port: at, pid: 1, token: "o".repeat(43), version: VERSION }));
    assert.equal((await ui(one)).port, port);
  }
});

test("a program on the port of a crashed server gets neither the token nor the folder's path", async (t) => {
  const { tmp, one, port, file, ui, cleanUp } = await setUp(t);
  const heard: string[] = [];
  let taken = 0;
  // it says all that a V-NOC server says, but it cannot prove that it is ours
  const other = http.createServer((request, response) => {
    let body = "";
    request.on("data", (part) => (body += part));
    request.on("end", () => {
      heard.push(`${request.method} ${request.url} ${JSON.stringify(request.headers)} ${body}`);
      response.end(JSON.stringify({ name: "vnoc", version: VERSION, stopping: false, proof: "x".repeat(43), open: [], url: `http://127.0.0.1:${taken}/enter/${"y".repeat(43)}` }));
    });
  });
  taken = await listening(other);
  cleanUp(() => (other.closeAllConnections(), void other.close()));
  const token = "c".repeat(43);
  fs.writeFileSync(file, JSON.stringify({ port: taken, pid: 1, token, version: VERSION }));

  const opened = await ui(one);
  assert.ok(heard.length > 0, "it was asked");
  for (const said of heard) assert.ok(!said.includes(token) && !said.includes(tmp), said);
  assert.equal(opened.port, port, "a server of our own was started");
});

/** A pretend server on the settings' port, with its `server.json`: what an older V-NOC leaves. */
async function pretend(setup: Awaited<ReturnType<typeof setUp>>, mode: string[] = []) {
  const { tmp, port, file, cleanUp } = setup;
  const asked = path.join(tmp, "asked");
  const token = "p".repeat(43);
  const child = spawn(process.execPath, [pretendServer, String(port), token, "0.0.1", asked, ...mode], { stdio: ["ignore", "pipe", "inherit"] });
  const gone = new Promise((resolve) => child.once("exit", resolve));
  cleanUp(async () => {
    child.kill("SIGKILL");
    await gone;
  });
  await new Promise((resolve) => child.stdout!.once("data", resolve));
  fs.writeFileSync(file, JSON.stringify({ port, pid: child.pid, token, version: "0.0.1" }));
  return { child, asked: () => fs.readFileSync(asked, "utf8").trim().split("\n") };
}

test("a server of another version is asked to stop, and is waited for", async (t) => {
  const setup = await setUp(t);
  const { one, port, read, ui } = setup;
  const old = await pretend(setup);
  assert.equal((await ui(one)).port, port, "the port was free when the new one started");
  assert.equal(old.child.exitCode, 0, "the old one has ended");
  assert.deepEqual(old.asked(), ["GET /api/hello no token", "POST /api/stop token"]);
  assert.equal(read("server.json").version, VERSION);
});

test("a server that does not end is said with its pid, and is not killed by it", async (t) => {
  const setup = await setUp(t);
  const { one, run } = setup;
  const old = await pretend(setup, ["stubborn"]);
  const stop = await run(["stop"]);
  assert.deepEqual([stop.code, stop.err], [1, `V-NOC did not end (pid ${old.child.pid}).\n`]);
  const open = await run([one, "--no-open"]);
  assert.equal(open.code, 1);
  assert.equal(open.err, `The V-NOC 0.0.1 server that runs did not end (pid ${old.child.pid}).\n`);
  assert.equal(old.child.exitCode, null, "it still runs");
});

test("what is not V-NOC by its name is not asked to stop", async (t) => {
  const setup = await setUp(t);
  const { one, port, ui } = setup;
  const other = await pretend(setup, ["stranger"]);
  assert.notEqual((await ui(one)).port, port);
  assert.ok(other.asked().every((line) => line === "GET /api/hello no token"), other.asked().join());
  assert.equal(other.child.exitCode, null);
});

test("a home folder that cannot be written gives a sentence, not a stack", async (t) => {
  const { tmp, one, run } = await setUp(t);
  fs.writeFileSync(path.join(tmp, "a-file"), "");
  const home = path.join(tmp, "a-file", "home");
  const result = await run([one, "--no-open"], { VNOC_HOME: home });
  assert.equal(result.code, 1);
  assert.equal(result.out, "");
  assert.match(result.err, new RegExp(`^V-NOC cannot write to its folder .*a-file.home \\((ENOTDIR|ENOENT|EEXIST)\\)\\. VNOC_HOME names another one\\.\\n$`));
  assert.deepEqual(await run(["status"], { VNOC_HOME: home }).then((r) => [r.code, r.out]), [1, "V-NOC is not running.\n"]);
  assert.deepEqual(await run(["stop"], { VNOC_HOME: home }).then((r) => [r.code, r.out]), [0, "V-NOC is not running.\n"]);
});

test("a server that ends before it has a log: what it said is in the sentence", async (t) => {
  const { home, one, run } = await setUp(t);
  fs.mkdirSync(path.join(home, "server.log")); // it cannot open its log
  const before = Date.now();
  const result = await run([one, "--no-open"]);
  assert.equal(result.code, 1);
  assert.match(result.err, /^V-NOC did not start: it ended with code 1\.\n[\s\S]*EISDIR[\s\S]*\nIts log is .*server\.log\n$/);
  assert.ok(Date.now() - before < 9000, "it does not wait the 10 s for one that has ended");
});

test("only an address of the server that answers is opened", async (t) => {
  const { one, cleanUp } = await setUp(t);
  let reply: { status: number; body: object } = { status: 200, body: {} };
  const bodies: string[] = [];
  const fake = http.createServer((request, response) => {
    let body = "";
    request.on("data", (part) => (body += part));
    request.on("end", () => {
      bodies.push(body);
      response.writeHead(reply.status).end(JSON.stringify(reply.body));
    });
  });
  const port = await listening(fake);
  cleanUp(() => void fake.close());
  const server = { port, pid: 1, token: "o".repeat(43), version: VERSION, stopping: false };

  const url = `http://127.0.0.1:${port}/enter/${"a".repeat(43)}`;
  reply = { status: 200, body: { url } };
  assert.equal(await openFolder(server, one), url);
  assert.deepEqual(JSON.parse(bodies.at(-1)!), { folder: one });
  for (const bad of ["http://evil.example/enter/abc", `http://127.0.0.1:${port}.evil.example/enter/abc`, "file:///etc/passwd", `http://127.0.0.1:${port}/enter/abc`, `${url}" & more & "`, `${url}/..`]) {
    reply = { status: 200, body: { url: bad } };
    await assert.rejects(openFolder(server, one), /did not open the folder/);
  }
  reply = { status: 400, body: { error: "There is no folder /x." } };
  await assert.rejects(openFolder(server, one), /There is no folder \/x\./);
  reply = { status: 503, body: {} };
  assert.equal(await openFolder(server, one), null, "it is stopping");
  assert.equal(await openFolder({ ...server, port: 1 }, one), null, "it has ended");
});
