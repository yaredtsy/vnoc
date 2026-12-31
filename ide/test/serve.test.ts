import assert from "node:assert/strict";
import * as fs from "node:fs";
import * as http from "node:http";
import type { AddressInfo } from "node:net";
import * as os from "node:os";
import * as path from "node:path";
import { type TestContext, test } from "node:test";

import { until } from "@vnoc/host/pretend.ts";
import { WebSocket } from "ws";

import { serve } from "../server/main.ts";

// The server as `vnoc ui` runs it, over a home folder of its own. Its core is a program that is not there.

async function freePort(): Promise<number> {
  const server = http.createServer();
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const { port } = server.address() as AddressInfo;
  await new Promise((resolve) => server.close(resolve));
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
  const told: string[] = [];
  const start = async () => {
    const server = await serve({ folder, programs: { core: path.join(tmp, "no-vnoc"), drivers: [] }, tell: (line) => told.push(line), env: { VNOC_HOME: home } });
    cleanUp(() => server.stop());
    return server;
  };
  const read = (name: string) => JSON.parse(fs.readFileSync(path.join(home, name), "utf8"));
  return { tmp, folder, home, port, told, start, read, cleanUp };
}

test("the port of settings.json; one that is taken gives a free one, which is kept beside the other settings", async (t) => {
  const { home, port, told, start, read, cleanUp } = await setUp(t);
  const taken = http.createServer();
  await new Promise<void>((resolve) => taken.listen(port, "127.0.0.1", resolve));
  cleanUp(() => void taken.close());

  const server = await start();
  assert.notEqual(server.port, port);
  assert.deepEqual(read("settings.json"), { port: server.port, theme: "system" });
  await server.stop();
  const again = await start();
  assert.equal(again.port, server.port);
  assert.deepEqual(told, [], "a taken port is nothing to act on");
  assert.ok(fs.existsSync(path.join(home, "server.log")));
});

test("the address of a start is one-time, and no secret is in the log or in the terminal", async (t) => {
  const { home, told, start, read } = await setUp(t);
  const server = await start();
  const url = new URL(server.url);
  assert.match(url.pathname, /^\/enter\/[A-Za-z0-9_-]{43}$/);
  const ticket = url.pathname.slice("/enter/".length);
  const get = (at: string, headers: Record<string, string> = {}) =>
    new Promise<string>((resolve, reject) => {
      http.get({ host: "127.0.0.1", port: url.port, path: at, headers, agent: false }, (response) => {
        let body = "";
        response.on("data", (chunk) => (body += chunk));
        response.on("end", () => resolve(body));
      }).on("error", reject);
    });

  // each way of being refused, with the ticket in the address
  await get(url.pathname, { host: "evil.example" });
  await get(url.pathname, { host: `evil.example:${url.port}` });
  const entered = await get(url.pathname);
  const key = /setItem\("vnoc:key", "([^"]+)"\)/.exec(entered)![1];
  await get(url.pathname);
  const { token } = read("server.json");
  await get("/api/health", { authorization: `Bearer ${key}` });
  await get("/api/health", { authorization: `Bearer ${token}`, host: "evil.example" });
  // the key on a line: wrong, badly written, and right. The core is not there, which is said to the person
  const id = /location\.replace\("\/p\/([0-9a-f]+)\/"\)/.exec(entered)![1];
  const line = (first: string) => {
    const socket = new WebSocket(`ws://127.0.0.1:${url.port}/p/${id}/socket`, { origin: url.origin });
    socket.once("open", () => socket.send(first));
    return socket;
  };
  for (const first of [`{"key":"${key}"`, JSON.stringify({ key: `${key}x`, frames: [] })]) await new Promise((resolve) => line(first).once("close", resolve));
  const right = line(JSON.stringify({ key, frames: [] }));
  await until("the core is given up", () => told.length > 0);
  right.close();
  await server.stop();
  assert.match(told[0], /project: .*no-vnoc/);

  const log = fs.readFileSync(path.join(home, "server.log"), "utf8");
  assert.match(log, /refused GET \/enter\/…/);
  for (const secret of [ticket, key, token]) assert.ok(!`${log}${told.join("\n")}`.includes(secret));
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
