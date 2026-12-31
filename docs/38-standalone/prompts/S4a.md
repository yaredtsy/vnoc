# The prompt for S4a

Paste it into a new coding session. Nothing else may run in this worktree.

---

You work in `/Users/yared/Documents/Programing/rust/vnoc-ide`, branch `ide`. Do step **S4a** of `docs/38-standalone/`: one server for many projects, and who may connect to it. S3b is accepted.

**Read first:** `docs/38-standalone/03-the-server.md` whole, S4 in `06-steps.md`, then all of `ide/` but `dist/`. `03` is the design. This prompt says which part of it is now, and what is easy to get wrong.

**Before you start:** `git status --short` shows only files of `docs/38-standalone/`. If it shows more, stop and say so.

**The commits**, in this order. Each one typechecks and passes the unit tests of `ide`. Stage files by path, never `git add .`. End each message with your own Co-Authored-By line.

0. `docs: who may connect, and the prompt of S4a (38)`: the changed files of `docs/38-standalone/`, as they are.
1. `ide: the home folder`: `server/home.ts`, 03 §1. `VNOC_HOME`, else the system's place. The folder is `0700`, `server.json` is `0600` from the moment it is created, not after. Every write is a temporary file beside it and a rename. A file that cannot be read becomes `<name>.broken` and
   a line in the log. Of `settings.json` only `port` is used now; keys it does not know stay as they are. `server.log`: the last run, cut at 5 MB. The terminal shows the address and errors a person can act on, nothing else.
2. `ide: many projects in one server`: `server/projects.ts` holds `projects.json` and the open projects by id. A core starts when the first tab with the right key connects to that project, never before, and never for another project. `store.ts` keeps `windows/<id>.json`: `get` and `set` stay as
   they are for `host/`, the write comes at most 500 ms later, and stopping waits for it. A folder that is gone: the line is closed with its own code, the shell says "`<path>` is not there any more.", and its row stays.
3. `ide: the token, the ticket and the key`: 03 §3. `GET /api/health` and `POST /api/open { folder }`, both only with `Authorization: Bearer <token>`. `/enter/<ticket>`. Below.
4. `ide: the shell shows the key first`: `wire.ts`, `shell/`, `socket.ts`. Below.
5. `ide: vnoc ui opens a folder in the server that runs`: the launcher reads `server.json` and asks `/api/health`, at most 2 s. An answer: `POST /api/open`, print the address, open the browser, end with 0. No answer: be the server, as now, until Ctrl+C, and remove `server.json` at the end, but only when
   it is still its own. A port that is taken by something else: a free one, written in `settings.json`. A running server of another version, or two that start at the same moment: S4b.
6. `ide: two projects and the refusals in a real browser`: `test/e2e/`, below.

**Who may connect**
- The token, the key and a ticket are each 32 bytes from `crypto.randomBytes`, base64url. They are compared with `timingSafeEqual`, and a value of another length is a refusal, not an exception.
- **None of them is ever in the log**, in an error or in the terminal, but for the one `/enter/` address that `vnoc ui` prints. `main.ts` writes `request.url` when it refuses: it must not for `/enter/`.
- `Host` is `127.0.0.1:<port>` and nothing else. A `GET` of a page as `localhost:<port>` is sent on to the same path at `127.0.0.1`. A WebSocket and `/api/` as `localhost` are refused.
- A `POST` with an `Origin` that is not ours is refused, with the right token too. None at all is right only with the token. A WebSocket always needs ours. There is no CORS header anywhere.
- The body of `/api/open` is at most 64 KB. `folder` must be an absolute path of a folder that exists; its real path is what counts.
- Only a `GET` uses a ticket up. A ticket that is used, old or invented gives the same page: "This address was used or is too old. Run `vnoc ui` again." The page of a good one has the policy `default-src 'none'` with its script by nonce, `frame-ancestors 'none'`, `no-store`, and uses `location.replace`.
- The HTML of `/p/<id>/` and of its frames is the same for an id that exists and one that does not, and has no name in it. The title comes with `{ project }`.
- No key in a cookie, for the reason in 03 §3.

**The first message**
- `{ key, frames }` within 5 s, at most 4 KB. Before it was right the server reads nothing else, starts nothing, and **the tab that has the project keeps it**: today `socket.ts` takes over at the connection, and must do so at the right key.
- The wrong key closes with its own code. The shell shows the sentence of 03 §3, does not try again by itself, and connects when a `storage` event brings a new key.
- `frames` has `docs` when the shell comes back with a docs page. `pages.ts` then counts it as open, so that `openDocs` before its first message is kept and told to it. Now that message is lost. With a test.

**The tests**
- Unit tests: a row for every line of "Who may connect" and "The first message". The home folder: a broken file, a crash between write and rename, the modes (not on Windows). Two projects: each its own core, and an event of one never reaches the other.
- In the browser, with a picture of each: a second `vnoc ui` in another folder ends by itself and both projects work in two tabs; the canvas and the store of a project are back after the server was stopped and started; a second tab without the key does not take the project; a tab that was left open comes
  back when `vnoc ui` runs again; the page of a used ticket; the script of an HTML doc cannot read `localStorage`. The nine of S3b still pass.
- **Every test sets `VNOC_HOME` to a folder of its own.** At the end, `~/.config/vnoc` must not exist because of you: check it, and say so.

**Do not** build what is S4b's (the background, `status` and `stop`, the list at `/`, *Use Here*, trust, stopping what is not used, Rust) or later. `/` says for now: "Run `vnoc ui` in your project to open it." Do not touch `host/`, `extension/`, `webview/` or `shared/`; if you must, stop and say why. No new package.

**Tests, once, after the last commit:** `pnpm typecheck`; the unit tests of `ide` and `host` (they were 27 and 188); `pnpm -r build`, then the browser test, twice, one after the other. No cargo and no window suite: nothing of theirs changed.

**Do not push.** Leave no server, core or browser running.

**Report:** the commits with `git show --stat`; the test numbers; the pictures, by path, after you looked at each one yourself; for each line of "Who may connect", the name of its test; what a program of the same user on this computer can still do; anything the plan has wrong or does not say.
