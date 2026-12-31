import assert from "node:assert/strict";
import { type ChildProcess, spawn, spawnSync } from "node:child_process";
import * as fs from "node:fs";
import * as http from "node:http";
import * as net from "node:net";
import * as os from "node:os";
import * as path from "node:path";
import { type TestContext, test } from "node:test";
import { fileURLToPath } from "node:url";

import { openInRunning } from "../launcher/attach.ts";

// `vnoc ui` twice: the first process is the server, the next asks it and ends.

const launcher = fileURLToPath(new URL("../launcher/vnoc.ts", import.meta.url));
const windows = process.platform === "win32";

const listening = (server: net.Server) => new Promise<number>((resolve) => server.listen(0, "127.0.0.1", () => resolve((server.address() as net.AddressInfo).port)));

/** `node:test` runs a test's `after` hooks in the order they were added; what is added here is undone the last first. */
function inReverse(t: TestContext) {
  const undo: (() => unknown)[] = [];
  t.after(async () => {
    for (const one of undo.reverse()) await one();
  });
  return (one: () => unknown) => void undo.push(one);
}

/** A pretend program, two project folders and a home folder whose settings name a free port. */
async function setUp(t: TestContext) {
  const tmp = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-attach-")));
  const cleanUp = inReverse(t);
  cleanUp(() => fs.rmSync(tmp, { recursive: true, force: true, maxRetries: 5 }));
  const [programs, one, two, home] = ["programs", "one", "two", "home"].map((name) => path.join(tmp, name));
  for (const folder of [programs, one, two, home]) fs.mkdirSync(folder);
  fs.writeFileSync(path.join(programs, windows ? "vnoc.exe" : "vnoc"), "#!/bin/sh\nexit 0\n", { mode: 0o755 });
  const probe = net.createServer();
  const port = await listening(probe);
  await new Promise((resolve) => probe.close(resolve));
  fs.writeFileSync(path.join(home, "settings.json"), JSON.stringify({ port }));
  const env = { ...process.env, VNOC_PROGRAMS: programs, VNOC_HOME: home };
  const args = (folder: string) => ["--experimental-strip-types", "--no-warnings", launcher, "ui", folder, "--no-open"];
  const file = path.join(home, "server.json");
  const read = (name: string) => JSON.parse(fs.readFileSync(path.join(home, name), "utf8"));

  /** a `vnoc ui` that becomes the server: resolved when it has said so */
  const start = async (folder: string) => {
    const child: ChildProcess = spawn(process.execPath, args(folder), { env, stdio: ["ignore", "pipe", "pipe"] });
    const ended = new Promise<number | null>((resolve) => child.once("exit", (code) => resolve(code)));
    cleanUp(async () => {
      child.kill("SIGKILL");
      await ended;
    });
    let out = "";
    let err = "";
    child.stderr!.on("data", (part) => (err += part));
    await new Promise<void>((resolve, reject) => {
      child.stdout!.on("data", (part) => {
        out += part;
        if (out.includes("Ctrl+C")) resolve();
      });
      void ended.then(() => reject(new Error(`vnoc ui ended: ${out}${err}`)));
    });
    return { child, ended, out: () => out, err: () => err };
  };
  return { home, one, two, port, env, args, file, read, start };
}

const ADDRESS = (port: number) => new RegExp(`^V-NOC is at (http://127\\.0\\.0\\.1:${port}/enter/[A-Za-z0-9_-]{43})\\n`);

const status = (url: string) =>
  new Promise<number>((resolve, reject) => http.get(url, { agent: false }, (response) => (response.resume(), resolve(response.statusCode!))).on("error", reject));

test("a second `vnoc ui` asks the server that runs, prints the address and ends", async (t) => {
  const { home, one, two, port, env, args, file, read, start } = await setUp(t);
  const server = await start(one);
  assert.match(server.out(), ADDRESS(port));
  const written = read("server.json");
  assert.equal(written.pid, server.child.pid);

  const second = spawnSync(process.execPath, args(two), { env, encoding: "utf8", timeout: 20_000 });
  assert.equal(second.status, 0, second.stderr);
  assert.equal(second.stderr, "");
  const [whole, url] = ADDRESS(port).exec(second.stdout)!;
  assert.equal(second.stdout, whole, "the address and nothing else");
  assert.equal(await status(url), 200);
  assert.deepEqual(read("projects.json").projects.map((r: { path: string }) => r.path), [one, two]);
  assert.deepEqual(read("server.json"), written);

  assert.equal(server.err(), "");
  const log = fs.readFileSync(path.join(home, "server.log"), "utf8");
  for (const secret of [written.token, new URL(url).pathname.slice("/enter/".length)]) assert.ok(!log.includes(secret));

  if (windows) return; // Ctrl+C cannot be sent to it there
  server.child.kill("SIGINT");
  assert.equal(await server.ended, 0);
  assert.ok(!fs.existsSync(file));
});

test("a `server.json` that a crash left, or a port that answers nothing or is something else's: this process is the server", async (t) => {
  const { one, port, file, read, start } = await setUp(t);
  const stale = (at: number) => fs.writeFileSync(file, JSON.stringify({ port: at, pid: 1, token: "o".repeat(43), version: "0.0.1" }));
  const silent = net.createServer(() => {});
  const other = http.createServer((_request, response) => response.end("<!doctype html>"));
  const held: net.Socket[] = [];
  silent.on("connection", (socket) => held.push(socket));
  t.after(() => {
    held.forEach((socket) => socket.destroy());
    silent.close();
    other.close();
  });
  for (const at of [1, await listening(silent), await listening(other)]) {
    stale(at);
    const before = Date.now();
    const server = await start(one);
    assert.ok(Date.now() - before < 15_000);
    assert.match(server.out(), ADDRESS(port));
    assert.equal(read("server.json").pid, server.child.pid);
    server.child.kill("SIGKILL");
    await server.ended;
  }
});

test("only an address of the server that answers is opened", async (t) => {
  const { home, file, one } = await setUp(t);
  let reply: { status: number; body: object } = { status: 200, body: {} };
  const bodies: string[] = [];
  const fake = http.createServer((request, response) => {
    let body = "";
    request.on("data", (part) => (body += part));
    request.on("end", () => {
      bodies.push(body);
      const health = request.url === "/api/health";
      response.writeHead(health ? 200 : reply.status).end(JSON.stringify(health ? { name: "vnoc", version: "9.9.9" } : reply.body));
    });
  });
  const port = await listening(fake);
  t.after(() => void fake.close());
  assert.equal(await openInRunning(home, one), null, "no server.json");
  fs.writeFileSync(file, JSON.stringify({ port, pid: 1, token: "o".repeat(43), version: "9.9.9" }));

  const url = `http://127.0.0.1:${port}/enter/abc`;
  reply = { status: 200, body: { url } };
  assert.equal(await openInRunning(home, one), url, "a server of another version is used as it is (S4b)");
  assert.deepEqual(JSON.parse(bodies.at(-1)!), { folder: one });
  for (const bad of ["http://evil.example/enter/abc", `http://127.0.0.1:${port}.evil.example/enter/abc`, "file:///etc/passwd"]) {
    reply = { status: 200, body: { url: bad } };
    await assert.rejects(openInRunning(home, one), /did not open the folder/);
  }
  reply = { status: 400, body: { error: "There is no folder /x." } };
  await assert.rejects(openInRunning(home, one), /There is no folder \/x\./);
});
