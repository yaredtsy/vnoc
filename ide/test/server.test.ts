import assert from "node:assert/strict";
import { createHmac } from "node:crypto";
import * as fs from "node:fs";
import * as http from "node:http";
import * as os from "node:os";
import * as path from "node:path";
import { type TestContext, test } from "node:test";

import { WebSocket } from "ws";

import { createTickets, guard, same, secret, shown } from "../server/guard.ts";
import { listen } from "../server/main.ts";
import { projectId } from "../server/projects.ts";
import { VERSION } from "../server/version.ts";
import type { Lines } from "../server/socket.ts";
import type { Projects } from "../server/projects.ts";
import { GONE, NO_KEY, TAKEN, type ToServer, type ToShell, UNKNOWN } from "../wire.ts";

const TOKEN = "a".repeat(43);
const KEY = "k".repeat(43);

test("a secret is 32 random bytes, and one of another length is refused, not an error", () => {
  assert.match(secret(), /^[A-Za-z0-9_-]{43}$/);
  assert.notEqual(secret(), secret());
  assert.equal(same(TOKEN, TOKEN), true);
  for (const given of ["", "a", TOKEN.slice(1), `${TOKEN}a`, "b".repeat(43), "é".repeat(43)]) assert.equal(same(given, TOKEN), false);
});

test("a ticket works once, for 60 seconds", () => {
  let now = 1000;
  const tickets = createTickets(() => now);
  const ticket = tickets.issue("p");
  assert.match(ticket, /^[A-Za-z0-9_-]{43}$/);
  assert.equal(tickets.use("invented"), undefined);
  assert.equal(tickets.use("z".repeat(43)), undefined);
  assert.equal(tickets.use(ticket), "p");
  assert.equal(tickets.use(ticket), undefined, "used");
  const [late, onTime] = [tickets.issue("p"), tickets.issue("p")];
  now += 59_999;
  assert.equal(tickets.use(onTime), "p");
  now += 1;
  assert.equal(tickets.use(late), undefined, "too old");
});

test("the guard: the Host is our 127.0.0.1, a POST and a WebSocket have our Origin, `/api/` has the token", () => {
  const ask = (headers: Record<string, string>, { method = "GET", url = "/p/x/", upgrade = false } = {}) => guard({ method, url, headers }, { port: 4870, token: TOKEN, upgrade });
  const why = (...args: Parameters<typeof ask>) => {
    const verdict = ask(...args);
    return verdict !== null && "why" in verdict ? `${verdict.status} ${verdict.why}` : "";
  };
  const host = "127.0.0.1:4870";
  const origin = `http://${host}`;
  const authorization = `Bearer ${TOKEN}`;
  assert.equal(ask({ host }), null);
  assert.match(why({}), /403 the Host is missing/);
  for (const other of ["evil.example:4870", "127.0.0.1:4871", "127.0.0.1", "[::1]:4870", "localhost.evil.example:4870"]) assert.match(why({ host: other }), /403 the Host/, other);

  // localhost: a page is sent on; nothing else
  assert.deepEqual(ask({ host: "localhost:4870" }, { url: "/p/x/?a=1" }), { sendOn: "http://127.0.0.1:4870/p/x/?a=1" });
  assert.deepEqual(ask({ host: "localhost:4870" }, { url: "//evil.example" }), { sendOn: "http://127.0.0.1:4870//evil.example" });
  assert.match(why({ host: "localhost:4870", authorization }, { url: "/api/health" }), /the Host/);
  assert.match(why({ host: "localhost:4870", origin: "http://localhost:4870" }, { upgrade: true }), /the Host/);
  assert.match(why({ host: "localhost:4870", authorization }, { method: "POST", url: "/api/open" }), /the Host/);
  assert.match(why({ host }, { url: "http://evil.example/" }), /not a path/);

  assert.equal(ask({ host, origin }, { upgrade: true }), null);
  assert.match(why({ host }, { upgrade: true }), /Origin is missing/);
  assert.match(why({ host, authorization }, { upgrade: true }), /Origin is missing/, "a WebSocket needs ours, token or not");
  for (const other of ["http://evil.example", "http://127.0.0.1:3000", "http://localhost:4870", "https://127.0.0.1:4870", "null"]) {
    assert.match(why({ host, origin: other }, { upgrade: true }), /403 the Origin/, other);
    assert.match(why({ host, origin: other, authorization }, { method: "POST", url: "/api/open" }), /403 the Origin/, other);
    assert.match(why({ host, origin: other }, { method: "OPTIONS", url: "/api/open" }), /403 the Origin/, other);
  }
  assert.equal(ask({ host, origin, authorization }, { method: "POST", url: "/api/open" }), null);
  assert.equal(ask({ host, authorization }, { method: "POST", url: "/api/open" }), null, "no Origin is right with the token");
  assert.match(why({ host }, { method: "POST", url: "/api/open" }), /403 the Origin is missing/);
  assert.match(why({ host }, { method: "POST" }), /403 the Origin is missing/);
  assert.match(why({ host, origin }, { method: "POST", url: "/api/open" }), /401 there is no token/);

  assert.equal(ask({ host, authorization }, { url: "/api/health" }), null);
  for (const wrong of ["", `Bearer ${KEY}`, "Bearer a", `bearer ${TOKEN}`, TOKEN, `Bearer ${TOKEN} more`]) {
    for (const url of ["/api/health", "/api", "/api?x=1", "/api/other"]) assert.match(why({ host, authorization: wrong }, { url }), /401/, `${url} ${wrong}`);
  }
});

test("an address in the log has no query and no ticket", () => {
  assert.equal(shown("/enter/SECRET"), "/enter/…");
  assert.equal(shown("//enter/SECRET?x"), "/enter/…");
  assert.equal(shown("/p/x/?key=SECRET"), "/p/x/");
});

/** A server on a free port, over a `dist` of its own, with one project whose front records what its tabs say, and one whose folder is gone. */
async function open(t: TestContext, { firstMs, stranger }: { firstMs?: number; stranger?: () => boolean } = {}) {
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
  const id = projectId(folder);
  const added: string[] = [];
  const removed: string[] = [];
  const watchers = new Set<() => void>();
  const logged: string[] = [];
  /** the lines that were given a project, by the pages each said it had */
  const had: string[][] = [];
  let looked = 0;
  /** the folder of the first project goes */
  let vanished = false;
  const projects: Lines & Pick<Projects, "add" | "openFolders"> = {
    ending: () => undefined,
    openFolders: () => ["/open/one"],
    list: () => [{ id, name: "My Project", path: folder, lastOpened: "", found: true }],
    remove: async (asked) => void removed.push(asked),
    onChange: (run) => {
      watchers.add(run);
      return () => void watchers.delete(run);
    },
    add: (asked) => (added.push(asked), { id, path: asked, lastOpened: "", trusted: false }),
    open: (asked) => {
      looked++;
      if (asked === projectId("gone")) return { gone: "/somewhere/gone" };
      if (asked !== id) return undefined;
      if (vanished) return { gone: folder };
      return {
        name: "My Project",
        front: {
          connect: (send, frames) => {
            had.push(frames);
            sends.push(send);
            return { receive: (m) => said.push(m), gone: () => gone++ };
          },
        },
      };
    },
  };
  let stops = 0;
  const server = await listen({ dist, port: 0, log: (line) => logged.push(line), projects, token: TOKEN, key: KEY, firstMs, stranger, stop: () => stops++ });
  t.after(async () => {
    await server.stop();
    fs.rmSync(dist, { recursive: true, force: true });
  });
  const url = new URL(`http://127.0.0.1:${server.port}/p/${id}/`);
  /** the path goes out as it is written: `fetch` would tidy it */
  const get = (at: string, headers: Record<string, string> = {}, method = "GET", sent?: string) =>
    new Promise<{ status: number; body: string; headers: http.IncomingHttpHeaders }>((resolve, reject) => {
      http
        .request({ host: "127.0.0.1", port: url.port, path: at, method, headers }, (response) => {
          let body = "";
          response.on("data", (chunk) => (body += chunk));
          response.on("end", () => resolve({ status: response.statusCode!, body, headers: response.headers }));
        })
        .on("error", reject)
        .end(sent);
    });
  /** a line to the project, as the shell's; `key: null` sends nothing by itself */
  const tab = ({ key = KEY, frames = ["sidebar", "canvas"], at = id }: { key?: string | null; frames?: unknown; at?: string } = {}) => {
    const line = new WebSocket(`ws://${url.host}/p/${at}/socket`, { origin: url.origin });
    const got: unknown[] = [];
    line.on("message", (data) => got.push(JSON.parse(String(data))));
    line.on("error", () => {});
    const opened = new Promise((resolve) => line.once("open", resolve));
    const closed = new Promise<number>((resolve) => line.once("close", resolve));
    if (key !== null) line.once("open", () => line.send(JSON.stringify({ key, frames })));
    return { line, got, opened, closed };
  };
  return { server, url, get, folder, id, projects, removed, watchers, added, logged, said, sends, tab, had, looked: () => looked, stops: () => stops, gone: () => gone, vanish: () => void (vanished = true) };
}

async function until(check: () => boolean) {
  while (!check()) await new Promise((resolve) => setTimeout(resolve, 5));
}

test("the shell, a page in its frame, and a file", async (t) => {
  const { url, get, folder } = await open(t);
  const home = `/p/${projectId(folder)}/`;
  assert.equal(url.pathname, home);
  assert.match(projectId(folder), /^[0-9a-f]{12}$/);

  const shell = await get(home);
  assert.equal(shell.status, 200);
  assert.match(shell.body, /<title>V-NOC<\/title>/);
  const policy = String(shell.headers["content-security-policy"]);
  for (const part of ["default-src 'none'", "script-src 'nonce-", "connect-src 'self'", "frame-src 'self'", "frame-ancestors 'none'"]) assert.ok(policy.includes(part), part);

  const page = await get(`${home}frame/docs?node=${encodeURIComponent('a"<b>&.py::f')}&doc=%2Fx.md`);
  assert.equal(page.headers["content-security-policy"], "frame-ancestors 'self'");
  assert.match(page.body, /data-mode="docs" data-node="a&quot;&lt;b>&amp;\.py::f" data-doc="\/x\.md"/);
  assert.match(page.body, /default-src 'none'; script-src 'nonce-/);
  assert.ok(page.body.indexOf("/shell/bridge.js") < page.body.indexOf("/assets/index.js"), "the bridge comes first");
  assert.match((await get(`${home}frame/sidebar`)).body, /sidebar\.css.*look\.css.*data-mode="sidebar" data-folder="true" data-hover-delay="500" data-row-height="24".*sidebar\.js/s);
  assert.match((await get(`${home}frame/code`)).body, /data-mode="code".*\/assets\/code\.js/s);
  assert.equal((await get(`${home}frame/nothing`)).status, 404);

  assert.equal((await get("/assets/index.js")).body, "the page");
  assert.equal((await get("/assets/index.js")).headers["content-type"], "text/javascript; charset=utf-8");
  // an id that is no project's gets the same, and neither has a name in it
  const plain = async (at: string) => (await get(at)).body.replace(/nonce[-="]+[A-Za-z0-9+/=]+/g, "nonce");
  for (const below of ["", "frame/sidebar", "frame/canvas", "frame/docs"]) {
    assert.equal(await plain(`/p/000000000000/${below}`), await plain(`${home}${below}`), below);
    assert.ok(!(await plain(`${home}${below}`)).includes("My Project"));
  }
  assert.equal((await get("/p/nothing/")).status, 404);
  // the list at `/` is the same HTML, with no name in it, and no window that opened one of these can post to it. A frame has no such header
  const list = await get("/");
  assert.equal(await plain("/"), await plain(home));
  for (const answer of [shell, list]) assert.equal(answer.headers["cross-origin-opener-policy"], "same-origin");
  assert.equal(page.headers["cross-origin-opener-policy"], undefined);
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
  const moved = await get(`${url.pathname}?a=1`, { host: `localhost:${url.port}` });
  assert.deepEqual([moved.status, moved.headers.location], [307, `${url.origin}${url.pathname}?a=1`]);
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
  assert.match(await refused(`ws://${url.host}/p/nothing/socket`, { origin: url.origin }), /403/);
  assert.deepEqual([said.length, sends.length], [0, 0]);
  assert.ok(server.port);
});

test("`/enter/`: a GET gives the key once; a used, an old and an invented ticket give the same page", async (t) => {
  const { server, url, get, id } = await open(t);
  const address = new URL(server.enter(id));
  assert.equal(address.origin, url.origin);
  assert.match(address.pathname, /^\/enter\/[A-Za-z0-9_-]{43}$/);

  assert.equal((await get(address.pathname, {}, "HEAD")).status, 405);
  assert.equal((await get(address.pathname, { origin: url.origin }, "POST")).status, 405);
  assert.equal((await get(address.pathname, { host: `evil.example:${url.port}` })).status, 403);
  assert.equal((await get(address.pathname, { host: `localhost:${url.port}` })).status, 307);

  const entered = await get(address.pathname);
  assert.equal(entered.status, 200, "nothing before used it up");
  assert.equal(entered.headers["cross-origin-opener-policy"], "same-origin");
  assert.ok(entered.body.includes(`localStorage.setItem("vnoc:key", "${KEY}"); location.replace("/p/${id}/");`));
  const policy = String(entered.headers["content-security-policy"]);
  assert.match(policy, /^default-src 'none'; script-src 'nonce-[^']+'; frame-ancestors 'none'$/);
  assert.ok(entered.body.includes(`<script nonce="${/'nonce-([^']+)'/.exec(policy)![1]}">`));
  assert.equal(entered.headers["cache-control"], "no-store");
  assert.equal(entered.headers["set-cookie"], undefined);

  const used = await get(address.pathname);
  assert.equal(used.status, 410);
  assert.equal(used.headers["content-type"], "text/html; charset=utf-8");
  assert.equal(used.headers["content-security-policy"], "default-src 'none'; frame-ancestors 'none'");
  assert.equal(used.headers["cross-origin-opener-policy"], "same-origin");
  assert.ok(used.body.includes("<p>This address was used or is too old. Run <code>vnoc ui</code> again.</p>"), used.body);
  assert.ok(!used.body.includes(KEY) && !used.body.includes("<script"), used.body);
  const invented = await get(`/enter/${"x".repeat(43)}`);
  assert.deepEqual([invented.status, invented.body], [410, used.body]);
  assert.equal((await get("/enter/short")).body, used.body);
});

test("`/api/`: health, open and stop, with the token only", async (t) => {
  const { server, url, get, id, added, logged, stops } = await open(t);
  const authorization = `Bearer ${TOKEN}`;
  const health = await get("/api/health", { authorization });
  assert.equal(health.status, 200);
  assert.deepEqual(JSON.parse(health.body).name, "vnoc");
  assert.match(JSON.parse(health.body).version, /^\d+\.\d+\.\d+/);
  assert.deepEqual([JSON.parse(health.body).open, JSON.parse(health.body).stopping], [["/open/one"], false]);
  assert.equal((await get("/api/health")).status, 401);
  assert.equal((await get("/api/health", { authorization: `Bearer ${KEY}` })).status, 401);

  const folder = fs.realpathSync.native(fs.mkdtempSync(path.join(os.tmpdir(), "vnoc-open-")));
  t.after(() => fs.rmSync(folder, { recursive: true, force: true }));
  fs.writeFileSync(path.join(folder, "file"), "");
  fs.mkdirSync(path.join(folder, "real"));
  fs.symlinkSync(path.join(folder, "real"), path.join(folder, "link"), "junction");
  const post = (body: string, headers: Record<string, string> = { authorization }) => get("/api/open", headers, "POST", body);

  const opened = await post(JSON.stringify({ folder: path.join(folder, "link") }));
  assert.equal(opened.status, 200);
  assert.ok(JSON.parse(opened.body).url.startsWith(`${url.origin}/enter/`));
  assert.deepEqual(added, [path.join(folder, "real")], "the real path is what counts");
  assert.ok((await get(new URL(JSON.parse(opened.body).url).pathname)).body.includes(`/p/${id}/`));

  for (const body of ["", "null", "{", "[]", '{"folder":1}', '{"folder":"."}', JSON.stringify({ folder: path.join(folder, "file") }), JSON.stringify({ folder: path.join(folder, "no") })]) {
    assert.equal((await post(body)).status, 400, body);
  }
  assert.equal((await post(JSON.stringify({ folder, more: "x".repeat(65 * 1024) }))).status, 413);
  assert.equal((await post(JSON.stringify({ folder }), { authorization, "transfer-encoding": "chunked" })).status, 200);
  assert.equal((await post("x".repeat(65 * 1024), { authorization, "transfer-encoding": "chunked" })).status, 413);
  assert.equal((await post(JSON.stringify({ folder }), {})).status, 403);
  assert.equal((await post(JSON.stringify({ folder }), { authorization, origin: "http://evil.example" })).status, 403);
  assert.equal((await post(JSON.stringify({ folder }), { origin: url.origin })).status, 401);
  assert.equal(added.length, 2);
  assert.equal((await get("/api/open", { authorization })).status, 405);
  assert.equal((await get("/api/else", { authorization })).status, 404);
  assert.equal((await get("/api/toString", { authorization })).status, 404);

  for (const [headers, status] of [[{}, 403], [{ origin: url.origin }, 401], [{ authorization, origin: "http://evil.example" }, 403], [{ authorization: `Bearer ${KEY}` }, 403]] as const) {
    assert.equal((await get("/api/stop", headers, "POST")).status, status);
  }
  assert.equal((await get("/api/stop", { authorization })).status, 405);
  assert.equal(stops(), 0);
  const stopped = await get("/api/stop", { authorization }, "POST");
  assert.deepEqual([stopped.status, JSON.parse(stopped.body)], [200, { stopping: true }]);
  await until(() => stops() === 1);
  // the server is ending: it opens nothing more, and says so
  server.refuse();
  assert.equal(JSON.parse((await get("/api/health", { authorization })).body).stopping, true);
  assert.equal((await post(JSON.stringify({ folder }))).status, 503);
  assert.equal(added.length, 2);
  assert.ok(logged.length > 0 && !logged.join("\n").includes(TOKEN) && !logged.join("\n").includes(KEY));
});

test("`/api/hello`: with no token, a server proves that it knows the token, for its own port; the open folders are not said", async (t) => {
  const { url, get } = await open(t);
  const number = secret();
  const hello = await get("/api/hello", { "x-vnoc-number": number });
  assert.equal(hello.status, 200);
  const { proof, ...rest } = JSON.parse(hello.body);
  assert.deepEqual(rest, { name: "vnoc", version: VERSION, stopping: false });
  const expected = (port: string, of = number) => createHmac("sha256", TOKEN).update(`${of} ${port}`).digest("base64url");
  assert.equal(proof, expected(url.port));
  assert.notEqual(proof, expected(String(Number(url.port) + 1)), "an answer of another port proves nothing");

  for (const wrong of [undefined, "", "a", number.slice(1), `${number}a`, `${number.slice(1)}+`, `${number.slice(1)}=`, `${number}, ${number}`]) {
    assert.equal((await get("/api/hello", wrong === undefined ? {} : { "x-vnoc-number": wrong })).status, 400, String(wrong));
  }
  assert.equal((await get("/api/hello", { "x-vnoc-number": number, origin: url.origin, authorization: `Bearer ${TOKEN}` }, "POST")).status, 405);
  assert.equal((await get("/api/hello", { "x-vnoc-number": number, host: `evil.example:${url.port}` })).status, 403);
  // everything else under `/api/` still needs the token
  for (const other of ["/api/health", "/api/hello/", "/api/hellos", "/api"]) assert.equal((await get(other, { "x-vnoc-number": number })).status, 401, other);
});

test("another user's connection gets no `/enter/` page and no line, as a wrong Host does; the ticket is not used up", async (t) => {
  let stranger = true;
  const { server, url, get, id, had, logged } = await open(t, { stranger: () => stranger });
  const address = new URL(server.enter(id));
  const refused = await get(address.pathname);
  assert.deepEqual([refused.status, refused.body], [403, "Refused.\n"]);
  /** what a WebSocket is told */
  const line = (at: string) =>
    new Promise<string>((resolve) => {
      const socket = new WebSocket(`ws://${url.host}${at}`, { origin: url.origin });
      socket.on("error", (e) => resolve(e.message));
      socket.on("open", () => (socket.close(), resolve("open")));
    });
  for (const at of [`/p/${id}/socket`, "/socket"]) assert.match(await line(at), /403/, at);
  assert.deepEqual(had, []);
  assert.match(logged.join("\n"), /another user's/);
  assert.ok(!logged.join("\n").includes(address.pathname.slice("/enter/".length)));
  // the pages are the same for everybody, and `/api/` has its token
  assert.equal((await get(`/p/${id}/`)).status, 200);
  assert.equal((await get("/api/health", { authorization: `Bearer ${TOKEN}` })).status, 200);

  stranger = false;
  assert.equal((await get(address.pathname)).status, 200);
  assert.equal(url.port, address.port);
});

test("no answer has a CORS header", async (t) => {
  const { server, url, get, id } = await open(t);
  const origin = "http://evil.example";
  const authorization = `Bearer ${TOKEN}`;
  const answers = [
    await get(url.pathname, { origin }),
    await get("/assets/index.js", { origin }),
    await get(new URL(server.enter(id)).pathname, { origin }),
    await get("/api/health", { origin, authorization }),
    await get("/api/open", { origin }, "OPTIONS"),
    await get("/api/open", { authorization }, "OPTIONS"),
  ];
  for (const answer of answers) assert.deepEqual(Object.keys(answer.headers).filter((h) => h.startsWith("access-control")), []);
});

test("the key first: then the project's name, and messages both ways", async (t) => {
  const { said, sends, tab, had, gone } = await open(t);
  const first = tab({ frames: ["docs", "sidebar", "code", 7, "canvas"] });
  await until(() => first.got.length === 1);
  assert.deepEqual(first.got, [{ project: "My Project" }]);
  assert.deepEqual(had, [["sidebar", "canvas", "docs", "code"]]);
  first.line.send("not JSON"); // said in the log, and the line stays
  first.line.send(JSON.stringify({ front: true }));
  await until(() => said.length === 1);
  sends[0]({ show: "copy", text: "a" });
  await until(() => first.got.length === 2);
  first.line.close();
  await until(() => gone() === 1);
});

test("a second tab with the key takes over; one without it takes nothing", async (t) => {
  const { said, sends, tab, gone } = await open(t);
  const first = tab();
  await until(() => sends.length === 1);
  for (const key of ["", "w".repeat(43), "short"]) assert.equal(await tab({ key }).closed, NO_KEY);
  assert.deepEqual([sends.length, gone()], [1, 0]);
  sends[0]({ show: "copy", text: "still here" });
  await until(() => first.got.length === 2);

  const second = tab();
  assert.equal(await first.closed, TAKEN);
  await until(() => sends.length === 2);
  assert.equal(gone(), 1);
  second.line.send(JSON.stringify({ front: false }));
  await until(() => said.length === 1);
});

test("before the key nothing is read and nothing starts", async (t) => {
  const { tab, said, sends, logged, looked } = await open(t);
  const bad = ["not JSON", "null", JSON.stringify([KEY]), JSON.stringify({ front: true }), JSON.stringify({ page: "canvas", message: { type: "req", id: 1, method: "structure" } }), JSON.stringify({ key: 7 }), JSON.stringify({ key: `${KEY}x` }), `{"key":"${KEY}"`];
  for (const first of [...bad, JSON.stringify({ key: KEY, frames: ["x".repeat(5000)] })]) {
    const line = tab({ key: null });
    await line.opened;
    line.line.send(first);
    line.line.send(JSON.stringify({ key: KEY, frames: [] })); // the second message is too late
    assert.equal(await line.closed, NO_KEY, first.slice(0, 60));
    assert.deepEqual(line.got, []);
  }
  // one that is far too long is not even held: the line is cut
  const huge = tab({ key: null });
  await huge.opened;
  huge.line.send(JSON.stringify({ key: KEY, frames: ["x".repeat(200_000)] }));
  assert.ok([1006, NO_KEY].includes(await huge.closed));
  assert.deepEqual([looked(), sends.length, said.length], [0, 0, 0]);
  assert.ok(!logged.join("\n").includes(KEY));
});

test("a line with no first message in time is closed, and its key after that is not read", async (t) => {
  const { tab, sends, looked } = await open(t, { firstMs: 50 });
  assert.equal(await tab({ key: null }).closed, NO_KEY);

  // one that does not read the close and sends the key late
  const late = tab({ key: null });
  await late.opened;
  late.line.pause();
  await new Promise((resolve) => setTimeout(resolve, 150));
  late.line.send(JSON.stringify({ key: KEY, frames: [] }));
  await new Promise((resolve) => setTimeout(resolve, 50));
  late.line.resume();
  assert.equal(await late.closed, NO_KEY);
  assert.deepEqual([looked(), sends.length], [0, 0]);
});

test("a project whose folder is gone, and one the server does not know, close the line with their own codes", async (t) => {
  const { tab } = await open(t);
  const closed = async (at: string) => {
    const line = tab({ at });
    return { code: await line.closed, got: line.got };
  };
  assert.deepEqual(await closed(projectId("gone")), { code: GONE, got: [{ gone: "/somewhere/gone" }] });
  assert.deepEqual(await closed("000000000000"), { code: UNKNOWN, got: [] });
});

test("a folder that went is said to the tab that had it too", async (t) => {
  const { tab, sends, gone, vanish, folder } = await open(t);
  const first = tab();
  await until(() => sends.length === 1);
  vanish();
  const second = tab();
  for (const one of [first, second]) {
    assert.equal(await one.closed, GONE);
    assert.deepEqual(one.got.at(-1), { gone: folder });
  }
  assert.equal(gone(), 1);
});

test("a port that is taken gives a free one", async (t) => {
  const { url, projects } = await open(t);
  const other = await listen({ dist: os.tmpdir(), port: Number(url.port), log: () => {}, projects, token: TOKEN, key: KEY });
  t.after(() => other.stop());
  assert.notEqual(String(other.port), url.port);
});

test("the line of the list: the key first, then the rows, again after each change, and `remove`", async (t) => {
  const { url, id, folder, removed, watchers, looked } = await open(t);
  const line = (first?: string) => {
    const socket = new WebSocket(`ws://${url.host}/socket`, { origin: url.origin });
    const got: unknown[] = [];
    socket.on("message", (data) => got.push(JSON.parse(String(data))));
    socket.once("open", () => first !== undefined && socket.send(first));
    return { socket, got, closed: new Promise<number>((resolve) => socket.once("close", resolve)) };
  };
  for (const bad of [JSON.stringify({ remove: id }), JSON.stringify({ key: "w".repeat(43), frames: [] })]) {
    const stranger = line(bad);
    assert.equal(await stranger.closed, NO_KEY);
    assert.deepEqual(stranger.got, []);
  }
  assert.deepEqual([removed, watchers.size], [[], 0]);

  const first = line(JSON.stringify({ key: KEY, frames: [] }));
  const second = line(JSON.stringify({ key: KEY, frames: [] }));
  await until(() => first.got.length === 1 && second.got.length === 1);
  const rows = { projects: [{ id, name: "My Project", path: folder, lastOpened: "", found: true }] };
  assert.deepEqual(first.got, [rows], "both tabs have it: none takes it from the other");
  watchers.forEach((watcher) => watcher());
  await until(() => first.got.length === 2 && second.got.length === 2);
  first.socket.send("not JSON");
  first.socket.send(JSON.stringify({ remove: 7 }));
  first.socket.send(JSON.stringify({ remove: id }));
  await until(() => removed.length === 1);
  assert.deepEqual(removed, [id]);
  first.socket.close();
  second.socket.close();
  await until(() => watchers.size === 0);
  assert.equal(looked(), 0, "no project is opened by the list");
});
