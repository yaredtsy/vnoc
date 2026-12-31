import assert from "node:assert/strict";
import * as fs from "node:fs";
import * as http from "node:http";
import * as os from "node:os";
import * as path from "node:path";
import { type TestContext, test } from "node:test";

import { WebSocket } from "ws";

import { refusal } from "../server/guard.ts";
import { listen, projectId } from "../server/main.ts";
import { TAKEN, type ToServer, type ToShell } from "../wire.ts";

test("the guard: the Host is ours, and on a WebSocket or a POST the Origin too", () => {
  const ask = (headers: Record<string, string>, method = "GET", upgrade = false) => refusal({ method, headers }, 4870, upgrade);
  const host = "127.0.0.1:4870";
  assert.equal(ask({ host }), null);
  assert.equal(ask({ host: "localhost:4870" }), null);
  assert.match(ask({})!, /Host is missing/);
  assert.match(ask({ host: "evil.example:4870" })!, /Host/); // DNS rebinding
  assert.match(ask({ host: "127.0.0.1:4871" })!, /Host/);
  assert.match(ask({ host: "127.0.0.1" })!, /Host/);

  assert.equal(ask({ host, origin: `http://${host}` }, "GET", true), null);
  assert.equal(ask({ host: "localhost:4870", origin: "http://localhost:4870" }, "GET", true), null);
  assert.match(ask({ host }, "GET", true)!, /Origin is missing/);
  assert.match(ask({ host, origin: "http://evil.example" }, "GET", true)!, /Origin/);
  assert.match(ask({ host, origin: "http://127.0.0.1:3000" }, "GET", true)!, /Origin/); // another local server
  assert.match(ask({ host, origin: "null" }, "GET", true)!, /Origin/); // a sandboxed frame
  assert.match(ask({ host, origin: "https://127.0.0.1:4870" }, "GET", true)!, /Origin/);
  assert.match(ask({ host }, "POST")!, /Origin is missing/);
  assert.match(ask({ host, origin: "http://evil.example" }, "POST")!, /Origin/);
});

/** A server on a free port, over a `dist` of its own, and a front that records what its tabs say. */
async function open(t: TestContext) {
  const dist = fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-dist-"));
  fs.mkdirSync(path.join(dist, "pages", "assets"), { recursive: true });
  fs.mkdirSync(path.join(dist, "shell"));
  fs.writeFileSync(path.join(dist, "pages", "assets", "index.js"), "the page");
  fs.writeFileSync(path.join(dist, "pages", "secret.txt"), "not a page's file");
  fs.writeFileSync(path.join(dist, "vnoc.js"), "the server");
  const said: ToServer[] = [];
  const sends: ((message: ToShell) => void)[] = [];
  let gone = 0;
  const folder = path.join(dist, "My Project");
  const server = await listen({
    folder,
    dist,
    port: 0,
    log: () => {},
    front: {
      connect: (send) => {
        sends.push(send);
        return { receive: (m) => said.push(m), gone: () => gone++ };
      },
    },
  });
  t.after(async () => {
    await server.stop();
    fs.rmSync(dist, { recursive: true, force: true });
  });
  const url = new URL(server.url);
  /** the path goes out as it is written: `fetch` would tidy it */
  const get = (at: string, headers: Record<string, string> = {}, method = "GET") =>
    new Promise<{ status: number; body: string; headers: http.IncomingHttpHeaders }>((resolve, reject) => {
      http
        .request({ host: "127.0.0.1", port: url.port, path: at, method, headers }, (response) => {
          let body = "";
          response.on("data", (chunk) => (body += chunk));
          response.on("end", () => resolve({ status: response.statusCode!, body, headers: response.headers }));
        })
        .on("error", reject)
        .end();
    });
  return { server, url, get, folder, said, sends, gone: () => gone };
}

test("the shell, a page in its frame, and a file", async (t) => {
  const { url, get, folder } = await open(t);
  const home = `/p/${projectId(folder)}/`;
  assert.equal(url.pathname, home);
  assert.match(projectId(folder), /^[0-9a-f]{12}$/);

  const shell = await get(home);
  assert.equal(shell.status, 200);
  assert.match(shell.body, /<title>My Project · V-NOC<\/title>/);
  const policy = String(shell.headers["content-security-policy"]);
  for (const part of ["default-src 'none'", "script-src 'nonce-", "connect-src 'self'", "frame-src 'self'", "frame-ancestors 'none'"]) assert.ok(policy.includes(part), part);

  const page = await get(`${home}frame/docs?node=${encodeURIComponent('a"<b>&.py::f')}&doc=%2Fx.md`);
  assert.equal(page.headers["content-security-policy"], "frame-ancestors 'self'");
  assert.match(page.body, /data-mode="docs" data-node="a&quot;&lt;b>&amp;\.py::f" data-doc="\/x\.md"/);
  assert.match(page.body, /default-src 'none'; script-src 'nonce-/);
  assert.ok(page.body.indexOf("/shell/bridge.js") < page.body.indexOf("/assets/index.js"), "the bridge comes first");
  assert.match((await get(`${home}frame/sidebar`)).body, /data-mode="sidebar" data-folder="true" data-hover-delay="500".*sidebar\.js/s);
  assert.equal((await get(`${home}frame/code`)).status, 404);

  assert.equal((await get("/assets/index.js")).body, "the page");
  assert.equal((await get("/assets/index.js")).headers["content-type"], "text/javascript; charset=utf-8");
  assert.equal((await get("/p/000000000000/")).status, 404);
});

test("nothing outside the folders of the pages is served", async (t) => {
  const { get } = await open(t);
  for (const at of ["/assets/../secret.txt", "/assets/%2e%2e/secret.txt", "/assets/..%2fsecret.txt", "/assets/../../vnoc.js", "/shell/../vnoc.js", "/secret.txt", "//etc/passwd"]) {
    assert.equal((await get(at)).status, 404, at);
  }
});

test("a request with a wrong Host or a wrong Origin is refused over HTTP and on the line", async (t) => {
  const { server, url, get, said, sends } = await open(t);
  assert.equal((await get(url.pathname, { host: `evil.example:${url.port}` })).status, 403);
  assert.equal((await get("/assets/index.js", { host: `evil.example:${url.port}` })).status, 403);
  assert.equal((await get(url.pathname, {}, "POST")).status, 403);
  assert.equal((await get(url.pathname, { origin: url.origin }, "POST")).status, 405);

  const address = `ws://${url.host}${url.pathname}socket`;
  const refused = (to: string, options: { origin?: string; headers?: Record<string, string> }) =>
    new Promise<string>((resolve) => {
      const line = new WebSocket(to, options);
      line.on("error", (e) => resolve(e.message));
      line.on("open", () => (line.close(), resolve("opened")));
    });
  assert.match(await refused(address, {}), /403/);
  assert.match(await refused(address, { origin: "http://evil.example" }), /403/);
  assert.match(await refused(address, { origin: url.origin, headers: { host: `evil.example:${url.port}` } }), /403/);
  assert.match(await refused(`ws://${url.host}/p/000000000000/socket`, { origin: url.origin }), /403/);
  assert.deepEqual([said.length, sends.length], [0, 0]);
  assert.ok(server.url);
});

test("one tab: messages both ways, and a second tab takes over", async (t) => {
  const { url, said, sends, gone } = await open(t);
  const tab = () => {
    const line = new WebSocket(`ws://${url.host}${url.pathname}socket`, { origin: url.origin });
    const got: unknown[] = [];
    line.on("message", (data) => got.push(JSON.parse(String(data))));
    const opened = new Promise((resolve) => line.once("open", resolve));
    const closed = new Promise<number>((resolve) => line.once("close", resolve));
    return { line, got, opened, closed };
  };
  const until = async (check: () => boolean) => {
    while (!check()) await new Promise((resolve) => setTimeout(resolve, 5));
  };

  const first = tab();
  await first.opened;
  first.line.send("not JSON"); // said in the log, and the line stays
  first.line.send(JSON.stringify({ front: true }));
  await until(() => said.length === 1);
  sends[0]({ show: "copy", text: "a" });
  await until(() => first.got.length === 1);

  const second = tab();
  assert.equal(await first.closed, TAKEN);
  await second.opened;
  assert.equal(gone(), 1);
  second.line.send(JSON.stringify({ front: false }));
  await until(() => said.length === 2);
  second.line.close();
  await until(() => gone() === 2);
});

test("a port that is taken gives a free one", async (t) => {
  const { url, folder } = await open(t);
  const other = await listen({ folder, dist: os.tmpdir(), port: Number(url.port), log: () => {}, front: { connect: () => ({ receive: () => {}, gone: () => {} }) } });
  t.after(() => other.stop());
  assert.notEqual(new URL(other.url).port, url.port);
});
