import assert from "node:assert/strict";
import * as fs from "node:fs";
import * as http from "node:http";
import type { AddressInfo } from "node:net";
import * as os from "node:os";
import * as path from "node:path";
import { type TestContext, test } from "node:test";

import { serve } from "../server/main.ts";

// The server as `vnoc ui` runs it, over a home folder of its own. Its core is a program that is not there.

async function freePort(): Promise<number> {
  const server = http.createServer();
  await new Promise<void>((resolve) => server.listen(0, "127.0.0.1", resolve));
  const { port } = server.address() as AddressInfo;
  await new Promise((resolve) => server.close(resolve));
  return port;
}

/** A project and a home folder with a free port in its settings: the person's own 4870 is not touched. */
async function setUp(t: TestContext) {
  const tmp = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-serve-")));
  t.after(() => fs.rmSync(tmp, { recursive: true, force: true }));
  const folder = path.join(tmp, "project");
  const home = path.join(tmp, "home");
  fs.mkdirSync(folder);
  fs.mkdirSync(home);
  const port = await freePort();
  fs.writeFileSync(path.join(home, "settings.json"), JSON.stringify({ port, theme: "system" }));
  const told: string[] = [];
  const start = async () => {
    const server = await serve({ folder, programs: { core: path.join(tmp, "no-vnoc"), drivers: [] }, tell: (line) => told.push(line), env: { VNOC_HOME: home } });
    t.after(() => server.stop());
    return server;
  };
  const read = (name: string) => JSON.parse(fs.readFileSync(path.join(home, name), "utf8"));
  return { tmp, folder, home, port, told, start, read };
}

test("the port of settings.json; one that is taken gives a free one, which is kept beside the other settings", async (t) => {
  const { home, port, told, start, read } = await setUp(t);
  const taken = http.createServer();
  await new Promise<void>((resolve) => taken.listen(port, "127.0.0.1", resolve));
  t.after(() => void taken.close());

  const server = await start();
  assert.notEqual(server.port, port);
  assert.deepEqual(read("settings.json"), { port: server.port, theme: "system" });
  await server.stop();
  const again = await start();
  assert.equal(again.port, server.port);
  assert.deepEqual(told, [], "a taken port is nothing to act on");
  assert.ok(fs.existsSync(path.join(home, "server.log")));
});
