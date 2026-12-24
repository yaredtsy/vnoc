# 30. The TypeScript driver

TypeScript (and JavaScript) is the third language. Written 2026-12-02 from `language_driver_rs` at `a223e90` (its `main`: the merge of
`ts-context-layer`, the context layer on by default). The analyzer side is still testing that layer; it tags it when the test passes, and
this driver is re-pinned to the tag (T4). The driver and the tag ship in the same vnoc release.

```
typescript
├── 1. what has to change (little: docs/23 §5 built the registry)
├── 2. the pin
├── 3. how TypeScript maps onto the protocol (decided)
├── 4. what TypeScript asks that Python and Bend did not
├── 5. steps T1 – T4
└── 6. to check on the way
```

## 1. What has to change

docs/23 §5 says a language is a folder and a binary: `drivers/typescript/` builds `vnoc-driver-typescript`, its handshake names its
extensions, and the core, the CLI, the extension, packaging and CI pick it up. That holds; the work is the driver, plus the few places §4
lists where TypeScript is the first language to need something.

The template is `drivers/bend` (the newer of the two; same files as Python's). The analyzer's own list of what a driver needs is
`docs/03-typescript/07-ts5-driver-needs.md` in `language_driver_rs`.

## 2. The pin

- `typescript-syntax`, `typescript-analysis`, `analyzer-core`: git + `rev = a223e90fbc70a1d10d5ef2dbe3d0e703c36123ea`, all three the same rev.
  `a223e90` is on `origin/main` there.
- `Cargo.lock` starts as a copy of `languages/typescript/Cargo.lock` at the pin (as Python's did): tsrs and its dependencies at the versions
  the analyzer tested.
- Toolchain 1.99.1 (`rust-toolchain.toml`, as the other drivers and the analyzer repo).
- **Never build against the checkout by path, and never read its working tree**: a session there is editing it. Read with
  `git -C ../language_driver_rs show a223e90:<path>`.
- `analyzer_core::wire::WIRE_FORMAT_VERSION` is 2 at the pin, as at Python's and Bend's pins.
- The engine is tsrs (git, `oxc-project/tsrs` at `13a31a4`), a port of TypeScript 7.1 with the checker: a slow first build, a large binary.
  T1 measures both.

## 3. How TypeScript maps onto the protocol (decided)

| Question | Answer | Why |
|---|---|---|
| `name` | `"typescript"` | the folder's name; it reads JavaScript too |
| `files.extensions` | `ts`, `tsx`, `mts`, `cts`, `js`, `jsx`, `mjs`, `cjs` | exactly `Dialect::from_path`. `.d.ts` files are `ts`: shown, outlined, no call tree from them (§4.5) |
| dialect | `Dialect::from_path(file)` per request; a text request carries the buffer's `file` too (§4.8, T2); with no `file`, `.ts` | `.tsx` and `.ts` parse differently |
| kinds | `Function`, `Method` → `function`; `Class`, `Interface`, `Enum`, `Namespace`, `Type` (and anything new) → `class` | the wire has two kinds. A container shows as a box with children (`Writer.write` under `Writer`); an enum or a type alias is a box with none |
| qualname, `parent` | the analyzer's, as is (`C.m`, `outer.<locals>.inner`, `api.nested.deep`, `C.#secret`, `api."my-key"`); `parent` from `Def::parent` (an index), as Python's driver does | frozen at `typescript-v0.1.0` (analyzer `docs/qualnames.md`). A named object literal is not a def, so `api.load` has `parent ""` |
| a def's marker | a line `ID: <id>` in the JSDoc block above the def: `MarkerStyle::docstring("ID")`; `plan_marker` writes it or answers a `Skip` with its reason | analyzer `docs/markers.md` |
| the file's marker | `// FileID: <id>` at the end of the file's opening comment: `header_marker` / `plan_header_marker` with the label `FileID` | as Python and Bend, the header has its own label |
| a `Skip` | `skipped`, with a reason: the variants Python and Bend also have (`SyntaxError`, `AlreadyMarked` with and without `replace_existing`, `UnsafeDocComment`, `InvalidText`) in the same words as `drivers/python/src/plan_ids.rs` `reason` (except `InvalidText`, which says "JSDoc": T2); the TS-only ones (`NotOnOwnLine`, `FileCommentAbove`, `DirectiveAbove`, …) as `skip.to_string()`; `UnknownDef` as `unmatched` | the editor shows the sentence. The core matches none of them (checked after T1) |
| environment inputs | capability `environmentInputs` false | the core never sends `vnoc/environmentInputs`; the TS list needs a loaded program |
| precision | `Options::new(style)`: `Precision::Precise`, the context layer on | the analyzer's default (D64) |
| `depth` | `Budget::new(depth, None)`, as Bend | a context past it is not walked and is drawn `cut` |
| a `cut` node, expanded | the core asks for that def as a new entry (as today). TypeScript has no `graph_from` | analyzer 07 §3 "step 2a" |
| sessions | see §4.2: one `Session` per **program**, not per entry file | memory |

## 4. What TypeScript asks that Python and Bend did not

### 4.1 Every thread that calls the analyzer has a 32 MiB stack

A stack overflow aborts the process: one deep file would take the driver down for every file. The analyzer measured (its `tests/stack.rs`,
H7): a 10,000-term `+` chain needs 4 MiB, a 10,000-call method chain 8 MiB; it tells drivers to use **32 MiB** (address space, not memory).
Python's and Bend's drivers run outline and the ID plans on `std::thread::spawn` (2 MiB). The TS driver spawns every thread that calls
`typescript_syntax` or `typescript_analysis` (outline, plans, the worker) with `stack_size(32 << 20)`. A test outlines a 10,000-deep chain
through the binary.

### 4.2 Sessions: one per program, at most three

`Session::open(root, file, options)` loads the program that owns `file` (the nearest `tsconfig.json`/`jsconfig.json`, following references;
none: an inferred project of the file and what it imports). A program is 70–400 MB resident (analyzer `engine/04-ts5.md`: V-NOC's own
frontend 102 MB, vscode `src` 397 MB). Python and Bend key sessions by (root, entry file); for TypeScript that would load the same program once
per file opened.

The rule:

1. For a request on `file`, use a kept session of this root that has a config (`project().config_file()` is `Some`) and whose program holds
   `file` (`project().files()`, kept as a set per session and taken again after each `refresh`). Refresh it; if the file has left its program,
   go on to 2.
2. Otherwise open a new session for `file`. An inferred session (no config) is used only for the file it was opened for.
3. Keep at most **3** sessions per driver, the least recently used dropped first (dropping frees the program).

The worker counts opens, reuses, drops (the `vnoc/test/stats` hook). Tests: two files of one `tsconfig` open one program; a file outside every
config gets its own; a fourth program drops the oldest.

### 4.3 `node_modules` when there is no `.gitignore`

The scan honours `.gitignore` (`scan.rs`, `require_git(false)`), which keeps `node_modules` out of nearly every real project. A folder with
packages installed and no `.gitignore` would be scanned whole (thousands of `.js` files, the scan truncates). Fix without naming a language in
the core: the handshake's `files` gains an optional `skipDirs: ["node_modules"]` (additive, `#[serde(default)]`); the scan skips a folder
of that name for every driver that says it; the watcher too. Python could later say `__pycache__`, `venv`.

### 4.4 Names with `#`, quotes, brackets, spaces

TS qualnames can hold what Python and Bend names never do: `C.#secret`, `api."my-key"`, `C."a b"`, `C."a/b"`, `C.[Symbol.iterator]`,
`default.m`. The location key (`path::qualname#n`, `vnoc-domain/src/location.rs`) parses the occurrence with `rsplit_once('#')` and digits
only; a TS name can never end in `#<digits>` (a private name is an identifier, a quoted one ends in a quote, a computed one in `]`), so the
key round-trips. To prove, not assume: core tests that round-trip each of those names through the key, the CLI's node references (`node_ref.rs`),
search, tours and the canvas (one window test).

### 4.5 A def with nothing to run

An interface, a type alias, an enum, an overload signature in a `.d.ts`: `Session::graph` answers `None` (no entry). The driver answers a tree
of the root alone (no calls), not an error. A file no program holds (`OpenError::NotInProject`, its text names the config) and a config that
does not parse (`ConfigError`) are errors with the analyzer's sentence.

### 4.6 Licences: tsrs's `NOTICE`

tsrs is Apache-2.0 and a derivative of TypeScript; the binary embeds TypeScript's `lib.*.d.ts`. A binary that links it ships tsrs's `NOTICE`
(with TypeScript's third-party notices) and `LICENSE` unchanged (analyzer `ENGINE.md`). `cargo about` gives licence texts, not `NOTICE`
files. `scripts/notices.mjs` gains a generic rule: every crate in any workspace whose source folder has a `NOTICE` file gets it copied,
unchanged, into `THIRD_PARTY_NOTICES.md`. **tsrs keeps its `NOTICE` at the root of its repository**, not in each crate folder (checked in
the cargo git checkout at `13a31a4`): for a crate from a git source the rule looks in the crate's folder and then in each folder above it up to
the root of that checkout; one `NOTICE` file is copied once, naming the crates it covers. The CLI archive must carry the same file (check that it does).

### 4.7 Small things in the extension and webview

- `extension/package.json` `activationEvents`: one `workspaceContains:**/*.<ext>` line per extension (the conformance test names a missing one).
- `webview/src/node-card/languages.ts`: `mts`, `cts` → `typescript` (the rest is there).
- `shared/idLine.ts`: the value of a one-line `/** ID: x*/` loses a trailing `*/` (with a space, `x */`, it is already right).

### 4.8 A text request names its file (found in T1)

The core sends an editor buffer as `text` alone (`driver_host.rs` `outline_text`), and `PlanIdsParams` / `PlanFileIdParams` have no `file`.
Python and Bend never needed it; TypeScript does, because `.tsx` and `.jsx` parse differently from `.ts`: a `.tsx` buffer parsed as `.ts`
has syntax errors and its ID plans are skipped. Fix (T2, first commit): an optional `file` (relative to the root, `/`) on `PlanIdsParams` and
`PlanFileIdParams` (additive, `#[serde(default, skip_serializing_if = "Option::is_none")]`), and `OutlineParams` with `text` **and** `file`
means "this text, of this file". The core fills it wherever it knows the file (every text request goes through `with_client(file, …)`).
Python and Bend ignore it.

### 4.9 Opening a cut node: a def already on the path is `recursive` (found in T2)

The analyzer asks the vnoc side (its 07 §3) to apply the renderer's rule when it grafts the answer for a cut node under that node: a node whose
def is on the path from the root to the cut node is drawn as a leaf, `recursive`, its site and marks kept, no children. vnoc's core never
grafts (`tree_for` answers each entry alone); the canvas does, in `callsOf` (`shared/calls.ts`, used by `webview/src/canvas/layout.ts`), with
no ancestor check. Measured in T2 with `ping`/`pong`: the canvas draws `ping → pong → ping → pong ↻`, one lap too many (the second `ping` is
the root again, not marked), and a cycle longer than `DEPTH_CAP` (32) or cut by the node budget grows one lap per click. Every language has it
(Bend too). Fix in `callsOf`: when a cut node's children come from its callee's own tree, a child whose def (node ID, or location key when it
has none) is an ancestor on the drawn path is `recursive` with no children; the same rule all the way down the grafted tree.

## 5. Steps

One prompt at a time; the next only after the last one reports. Branch `typescript-driver` from `main`. Each step is pushed and CI runs on
all three systems before the next (`gh workflow run ci.yml --ref typescript-driver` until there is a PR).

| Step | What | Where |
|---|---|---|
| **T1** | `drivers/typescript` tiers 1 and 2: handshake (`callTree` false), `vnoc/outline`, `vnoc/planIds`, `vnoc/planFileId`; the 32 MiB threads (§4.1); `conformance/`; `activationEvents`, `languages.ts`, `idLine.ts` (§4.7); measure the cold build, the release binary's size, the VSIX size | `drivers/typescript`, `extension/package.json`, `webview`, `shared` |
| **T2** | `file` on text requests (§4.8); tier 3: `vnoc/callTree` on the worker (§4.2 sessions, §4.5 no-entry, cancel, deadline, `catch_unwind`, test hooks), `callTree` true | `crates/vnoc-driver-protocol`, `crates/vnoc`, `drivers/typescript` |
| **T3a** | the core: `skipDirs` (§4.3); the name round-trips (§4.4); the ancestor rule when a cut node is opened (§4.9); the driver refreshes its sessions before it opens a new one (§4.2, found in T2) | `crates/vnoc-driver-protocol`, `crates/vnoc`, `shared`, `drivers/typescript` |
| **T3b** | packaging: `notices.mjs` and `NOTICE` (§4.6), the CLI archive carries it, the texts that name the languages (extension description, keywords, README, docs 06), the VSIX size | `scripts`, `extension`, docs |
| **T4** | release 0.5.0 together with T3b (no `typescript` window suite: the user, 2026-12-02: the window code is the same for every language, and `bend` covers a non-Python driver): the analyzer's tag `typescript-v0.4.0` is `a223e90`, the pin already (only the comment changes); CHANGELOG; the version bump; PR, merge, tag `v0.5.0`. The by-hand check was done by the user on a local VSIX of `b36938b` (2026-12-02: "it works") | the coding session, then the user |

### As built in T1 (edfc753 – 3ef05cc, reviewed 2026-12-02)

- `src/stack.rs`: the one `spawn` (32 MiB) for every request thread. The stack test outlines a 10,000-term `+` chain and a 10,000-call method
  chain through the binary; set to 2 MiB the driver dies, so the test guards the size.
- The driver already reads an optional `file` from the raw params of all three text methods (§4.8); without one it parses as `.ts`.
- 47 driver tests; conformance passes for all three drivers.
- **Sizes** (release, 8-core Mac): cold build 1 m 24 s; binary 3.3 MB (1.3 MB gzipped) because T1 calls nothing in `typescript-analysis`, so
  the engine is not linked. With the engine linked (a throwaway call, reverted): cold build 2 m 10 s, binary 13.5 MB (4.85 MB gzipped).
  The VSIX was not built.
- The analyzer's `docs/qualnames.md` is stale at the pin: `{ load: () => {} }` **is** a def (`api.load`, method; analyzer `2d8ac8a`, D21).
  `markers.md`: `NotOnOwnLine` skips both declarators of `const a = () => 1, b = () => 2;`, not only the second; an empty file's header is
  `// FileID: x\n`. The tests follow the code. (To tell the analyzer side.)
- `THIRD_PARTY_NOTICES.md` was behind main's locks (dependabot); `3ef05cc` regenerated it with tsrs's crates.
- Cargo prints `error: unclosed table` on every build: a broken-manifest fixture in the analyzer repo, as for Bend. Harmless.

### As built in T2 (df2e41f – 0fb6fb0, reviewed 2026-12-02)

- Part A (`17a74b2`): `file` on `PlanIdsParams` / `PlanFileIdParams`; `outline_text` sends `text` + `file`; `attach.rs` fills it for both
  plans. Those are every place the core builds these params. A core test checks the frame.
- Part B (`a8282a0`): `call_tree.rs` `Sessions` keeps at most `MAX_SESSIONS` = 3, one per program; the least recently used is dropped
  **before** the new one opens, so never four programs at once. `files()` is taken again only when a refresh rebuilt the program.
  **Gap:** a file created after its program was opened is in no kept set, so a new session is opened for it (and an unrelated one evicted);
  that new session then replaces the old one of the same config. Fix in T3a: when no kept session serves the file, refresh the kept configured
  sessions of the root and look again before opening.
- Call sites: at the pin `Frame.call_site` is a `LineSpan` (1-based line, 1-based column in characters), not Bend's byte span; the driver turns
  it into 0-based UTF-16 positions with the analyzer's line rules (`\r\n`, `\n`, a lone `\r`; BOM skipped on line 1). Tested with an emoji and CRLF.
- Declaration files (`.d.ts`, `.d.mts`, `.d.cts`) get no session: their defs are answered root-only from the text. Every `graph() == None` is
  answered from `typescript_syntax::outline` of the file (not `defs_named`, which is `None` for declaration files); unknown def stays `-32602`;
  every `OpenError` is `-32603` "cannot open {file}: {sentence}".
- 77 driver tests. Release binary 13.7 MB (4.92 MB gzipped), cold release build 2 m 27 s.
- On V-NOC's own code: `extension/` `activate` 143 ms first (open + solve, 3,073 nodes), 40 ms second, driver 54 MB; `webview/` `layout`
  100 ms first, 2 ms second, driver 116 MB.
- The cut-node cycle is §4.9.

### As built in T3a (3181430 – b36938b, reviewed 2026-12-02)

- `skipDirs` (`390719c`): `Files.skip_dirs` (`skipDirs`, omitted when empty); `scan::files` takes the set and `filter_entry` skips a folder (never
  a file, never the opened folder) whose own name is in it, case-sensitive, at any depth, for every language; the folder is not listed either.
  `vnoc/languages` reports it; the extension's watcher ignores events under it. The TypeScript driver says `["node_modules"]`.
- Names (`b89b93f`): tests only, nothing failed: the key round-trips every name of §4.4, and the CLI resolves, searches and tours them.
- The ancestor rule (`eaabe51`): `callsOf(store, id, drawn?)`. A call id names a node from its owner down, and a grafted tree's owner is the
  callee, so the id cannot say what is drawn above the graft: the layout passes the drawn path (`above` in `drawCalls`), and `callsOf` marks
  a child whose key is on it `recursive` with no children. Without `drawn`, the path is read from the id. **Decided: keep the id format**
  (ids are the keys of the canvas's expanded and selected state; a new format would reset that state for every language).
- `Sessions::ensure` (`6b6d696`) refreshes the kept configured sessions of the root before opening another; a file created after its
  program opened is served without a new open.

### Re-pinned for 0.6.0 (2026-12-24): the analyzer's `typescript-v0.6.0` (`3fde6c7`)

The pin moves two tags, from `typescript-v0.4.0`. No driver code changes: the wire format is still 2, the stack still 32 MiB, `Session::open` uses the shipped
stubs (React's `memo` and `forwardRef`) by itself.

- **New defs** (`typescript-v0.5.0`): a function written inside the call that a name holds (`const record = Effect.fn("record")(function* …)`), and an arrow in a literal a
  function gives back. A wrapper counts only when its callee is bound at the top of the file (an import, a top-level declaration).
- **Renames**: a def inside a wrapped function, or inside an arrow of an object literal, gained a `.<locals>.` scope. A doc with a marker follows; one attached by name is Missing
  and is relinked. No migration (the user, 2026-12-04).
- **Calls** (`typescript-v0.6.0`): a call of a wrapped name reaches its function; what a call returns is followed.
- **Limit**: a tree whose entry is an inner def does not know what its outer function's variables hold, so `steps.run()` with `const steps = make()` outside stops there.
  Wrapped or plain alike. T3 Code's `ProjectionMaintenance.pruneSteps` is an example: it prints no calls and makes three.
- **Measured** on T3 Code at `82b9c81219`, server and packages, 3,614 files, with Effect's types: 27,229 → 38,256 functions; a call tree of `makeStepRetention` as a whole CLI run
  3.6 → 3.8 s, 505 MB before and after; `vnoc status` 3.2 → 3.5 s.

## 6. To check on the way

- **T1: the first build.** tsrs compiles a checker; the cold build and CI cache matter. If a CI job gets too slow, say so with the numbers;
  do not split jobs without asking.
- **T1: binary and VSIX size.** Write the numbers in "As built". A VSIX limit or a slow install is the user's call.
- **T2: first request time.** Opening a program is 0.13–2.5 s on the measured projects, under the 20 s deadline. A cold call tree on V-NOC's
  frontend is measured and written down.
- **T2: cycles through a cut node.** Analyzer 07 §3 asks the vnoc side to draw a def already on the path as `recursive` when it grafts an answer
  under a cut node. Bend has the same shape; check what the core and the canvas do with `ping`/`pong` at depth 1, and write it down; a fix is
  its own step.
- **Windows:** `/` in every path on the wire, `dunce`, test paths built piece by piece ([`19-ci-cd.md`](19-ci-cd.md)). The analyzer's CI
  runs TypeScript on all three systems.
