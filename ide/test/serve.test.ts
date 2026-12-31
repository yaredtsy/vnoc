import assert from "node:assert/strict";
import * as fs from "node:fs";
import * as http from "node:http";
import type { AddressInfo } from "node:net";
import * as os from "node:os";
import * as path from "node:path";
import { type TestContext, test } from "node:test";

import { until } from "@vnoc/host/pretend.ts";
import { WebSocket } from "ws";

import { ask, findServer, openFolders } from "../server/client.ts";
import { type ServeOptions, serve } from "../server/main.ts";
import { projectId } from "../server/projects.ts";

// The server as the background process runs it, here in this process, over a home folder of its own. Its core is a program that is not there.

async function freePort(): Promise<number> {
  const server = http.createServer();
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const { port } = server.address() as AddressInfo;
  await new Promise((resolve) => server.close(resolve));
  return port;
}

const sleep = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

/** `node:test` runs a test's `after` hooks in the order they were added; what is added here is undone the last first. */
function inReverse(t: TestContext) {
  const undo: (() => unknown)[] = [];
  t.after(async () => {
    for (const one of undo.reverse()) await one();
  });
  return (one: () => unknown) => void undo.push(one);
}

/** A project and a home folder with a free port in its settings: the person's own 4870 is not touched. */
async function setUp(t: TestContext) {
  const tmp = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-serve-")));
  const cleanUp = inReverse(t);
  cleanUp(() => fs.rmSync(tmp, { recursive: true, force: true }));
  const folder = path.join(tmp, "project");
  const home = path.join(tmp, "home");
  fs.mkdirSync(folder);
  fs.mkdirSync(home);
  const port = await freePort();
  fs.writeFileSync(path.join(home, "settings.json"), JSON.stringify({ port, theme: "system" }));
  const options: ServeOptions = { programs: { core: path.join(tmp, "no-vnoc"), drivers: [] }, env: { VNOC_HOME: home } };
  const start = async (more: Partial<ServeOptions> = {}) => {
    const server = await serve({ ...options, ...more });
    assert.ok(server, "it is the server");
    cleanUp(() => server.stop());
    return server;
  };
  const read = (name: string) => JSON.parse(fs.readFileSync(path.join(home, name), "utf8"));
  const log = () => fs.readFileSync(path.join(home, "server.log"), "utf8");
  /** what `vnoc ui` asks, and what the browser then does: the address, and the key it leaves */
  const open = async () => {
    const { port: at, token } = read("server.json");
    const { body } = await ask(at, token, "POST", "/api/open", 2000, JSON.stringify({ folder }));
    return new URL((body as { url: string }).url);
  };
  return { tmp, folder, home, port, options, start, read, log, open, cleanUp };
}

const get = (url: URL, at: string, headers: Record<string, string> = {}) =>
  new Promise<string>((resolve, reject) => {
    http
      .get({ host: "127.0.0.1", port: url.port, path: at, headers, agent: false }, (response) => {
        let body = "";
        response.on("data", (chunk) => (body += chunk));
        response.on("end", () => resolve(body));
      })
      .on("error", reject);
  });

/** The key and the project's id, from the page of `/enter/`. */
async function enter(url: URL) {
  const page = await get(url, url.pathname);
  return { key: /setItem\("vnoc:key", "([^"]+)"\)/.exec(page)![1], id: /location\.replace\("\/p\/([0-9a-f]+)\/"\)/.exec(page)![1] };
}

test("the port of settings.json; one that is taken gives a free one, which is kept beside the other settings", async (t) => {
  const { home, port, start, read, cleanUp } = await setUp(t);
  const taken = http.createServer((_request, response) => response.end("not V-NOC"));
  await new Promise<void>((resolve) => taken.listen(port, "127.0.0.1", resolve));
  cleanUp(() => void taken.close());

  const before = Date.now();
  const server = await start();
  assert.ok(Date.now() - before >= 5000, "it looked for a server of V-NOC there first");
  assert.notEqual(server.port, port);
  assert.deepEqual(read("settings.json"), { port: server.port, theme: "system" });
  await server.stop();
  const again = await start();
  assert.equal(again.port, server.port);
  assert.ok(fs.existsSync(path.join(home, "server.log")));
});

test("a second server of the same home folder ends, and has changed nothing", async (t) => {
  const { home, options, start, read, log, cleanUp } = await setUp(t);
  const first = await start();
  const written = [read("server.json"), log()];
  const second = await serve(options);
  if (second) cleanUp(() => second.stop());
  assert.equal(second, null);
  assert.deepEqual([read("server.json"), log()], written);
  assert.equal(written[1].match(/listens on/g)!.length, 1);
  assert.equal((await findServer(home))!.port, first.port);
});

test("the address of an open is one-time, and no secret is in the log", async (t) => {
  const { folder, start, read, log, open } = await setUp(t);
  const server = await start();
  const url = await open();
  assert.match(url.pathname, /^\/enter\/[A-Za-z0-9_-]{43}$/);
  const ticket = url.pathname.slice("/enter/".length);

  // each way of being refused, with the ticket in the address
  await get(url, url.pathname, { host: "evil.example" });
  await get(url, url.pathname, { host: `evil.example:${url.port}` });
  const { key, id } = await enter(url);
  assert.equal(id, projectId(folder));
  await get(url, url.pathname);
  const { token } = read("server.json");
  await get(url, "/api/health", { authorization: `Bearer ${key}` });
  await get(url, "/api/health", { authorization: `Bearer ${token}`, host: "evil.example" });
  // the key on a line: wrong, badly written, and right. The core is not there, which the log says
  const line = (first: string) => {
    const socket = new WebSocket(`ws://127.0.0.1:${url.port}/p/${id}/socket`, { origin: url.origin });
    socket.once("open", () => socket.send(first));
    return socket;
  };
  for (const first of [`{"key":"${key}"`, JSON.stringify({ key: `${key}x`, frames: [] })]) await new Promise((resolve) => line(first).once("close", resolve));
  const right = line(JSON.stringify({ key, frames: [] }));
  await until("the core is given up", () => /\[project\] .*no-vnoc/.test(log()));
  right.close();
  await server.stop();

  assert.match(log(), /refused GET \/enter\/…/);
  for (const secret of [ticket, key, token]) assert.ok(!log().includes(secret));
});

test("server.json is there while the server runs, and is removed only when it is still its own", async (t) => {
  const { home, start, read } = await setUp(t);
  const file = path.join(home, "server.json");
  const first = await start();
  const written = read("server.json");
  assert.deepEqual([written.port, written.pid], [first.port, process.pid]);
  assert.match(written.token, /^[A-Za-z0-9_-]{43}$/);
  assert.match(written.version, /^\d+\.\d+\.\d+/);
  if (process.platform !== "win32") assert.equal(fs.statSync(file).mode & 0o777, 0o600);
  await first.stop();
  assert.ok(!fs.existsSync(file));

  fs.writeFileSync(file, "{ broken");
  const second = await start();
  assert.equal(fs.readFileSync(`${file}.broken`, "utf8"), "{ broken");
  assert.notEqual(read("server.json").token, written.token, "a new one at each start");
  const another = { ...written, token: "o".repeat(43) };
  fs.writeFileSync(file, JSON.stringify(another));
  await second.stop();
  assert.deepEqual(read("server.json"), another);
});

test("`/api/stop` answers, and then the server stops", async (t) => {
  const { home, start, read, log } = await setUp(t);
  const server = await start();
  const { port, token } = read("server.json");
  assert.deepEqual(await ask(port, token, "POST", "/api/stop", 2000), { status: 200, body: { stopping: true } });
  await server.done;
  assert.ok(!fs.existsSync(path.join(home, "server.json")));
  await assert.rejects(ask(port, token, "GET", "/api/health", 2000), /ECONNREFUSED/);
  assert.match(log(), /asked to stop[\s\S]*stopped/);
});

test("the two times: a project with no tab closes, and then the server with nothing to do stops", async (t) => {
  const { home, start, log, open } = await setUp(t);
  const server = await start({ idleProjectMs: 100, idleServerMs: 300 });
  let done = false;
  void server.done.then(() => (done = true));
  const url = await open();
  const { key, id } = await enter(url);
  const tab = new WebSocket(`ws://127.0.0.1:${url.port}/p/${id}/socket`, { origin: url.origin });
  const got: unknown[] = [];
  tab.on("message", (data) => got.push(JSON.parse(String(data))));
  tab.once("open", () => tab.send(JSON.stringify({ key, frames: [] })));
  await until("the project", () => got.length > 0);
  await sleep(600);
  assert.equal(done, false, "a tab keeps both");
  assert.equal((await openFolders((await findServer(home))!)).length, 1);

  const left = Date.now();
  tab.close();
  while ((await openFolders((await findServer(home))!)).length !== 0) await sleep(10);
  assert.equal(done, false);
  await server.done;
  assert.ok(Date.now() - left >= 390, "100 ms for the project, then 300 ms for the server");
  assert.match(log(), /nothing has used the server[\s\S]*stopped/);
  assert.ok(!fs.existsSync(path.join(home, "server.json")));
});

test("a folder that is opened starts the server's time again", async (t) => {
  const { home, start, open } = await setUp(t);
  const server = await start({ idleServerMs: 400 });
  await sleep(250);
  await open();
  await sleep(250);
  assert.ok(fs.existsSync(path.join(home, "server.json")), "500 ms after the start, 250 ms after the open");
  await server.done;
});
