# 43. The Rust driver

Rust is the fourth language. Written 2026-12-29 from `language_driver_rs` at its tag `rust-v0.2.0`, which that side made for this driver to
be written against. **R1 to R4 are built** (§8); the merge and the tag `v0.7.0` are left.

```
rust
├── 1. what has to change          a folder and a binary, plus five places where Rust is the first to need something
├── 2. the pin
├── 3. how Rust maps onto the protocol
├── 4. what Rust asks that the other languages did not
│   ├── 4.1  names are full of `::`
│   ├── 4.2  loading a project runs the folder's programs
│   ├── 4.3  loading is slow and big
│   ├── 4.4  a load can succeed with holes
│   ├── 4.5  the edition
│   ├── 4.6  two stack settings
│   └── 4.7  `target/`
├── 5. steps R1 – R4
├── 6. what a Rust tree will not show
├── 7. to check on the way
└── 8. as built
    ├── R1
    ├── R2
    ├── R3a
    ├── R3b
    ├── R3c
    └── R4
```

## 1. What has to change

docs/23 §5 holds: `drivers/rust/` builds `vnoc-driver-rust`, its handshake says `rs`, and the core, the CLI, the extension, packaging and CI
pick it up. The template is `drivers/typescript`. The canvas already colours `rs`. What is new is §4.

The analyzer's side, all at the pin: `docs/04-rust/04-default-resolver/06-rs5-driver-needs.md` (the session),
`languages/rust/docs/qualnames.md`, `markers.md`, `policy.md`, and `languages/rust/ENGINE.md` (every measurement quoted below).

## 2. The pin

- `rust-syntax`, `rust-analysis`, `analyzer-core`: git + `rev = 81489ed2e134609bb10678e079bcc1a542fc5fa4` (the tag `rust-v0.2.0`, on GitHub),
  all three the same rev. Its Rust jobs passed on Linux and Windows; the macOS jobs never got a machine from GitHub, so **our** CI is the
  first macOS run of this code outside the owner's Mac.
- **`Cargo.lock` starts as a copy of `languages/rust/Cargo.lock` at the pin.** A fresh resolve does not compile: it picks
  `unicode-properties` 0.1.5, and the engine needs 0.1.4. R1 depends on `rust-syntax` alone, so cargo drops the engine's entries from it; **R3b
  copies the lock again** when it adds `rust-analysis`.
- Toolchain 1.99.1. `WIRE_FORMAT_VERSION` is 2, as the other drivers read; `wire.rs` is identical to TypeScript's pin.
- The engine is rust-analyzer's published crates (`ra_ap_* =0.0.358`).
- Never build against the checkout by path: read with `git -C ../language_driver_rs show rust-v0.2.0:<path>`.

## 3. How Rust maps onto the protocol

| Question | Answer | Why |
|---|---|---|
| `name`, `files.extensions` | `"rust"`, `["rs"]` | |
| kind `class` (a box) | struct, enum, union, trait, type alias, inline `mod`, **`impl` block** | what holds other things, or is built |
| kind `function` | functions, methods, **`const`, `static`** | a const or static has an initializer that can call functions, and the analyzer can start a tree there. The other choice, `class`, fills "classes" with constants (V-NOC's own code: 347 consts and statics beside 829 types) |
| not listed | `macro_rules!` | postponed: the driver leaves it out of the outline, so no kind is saved for one. Its name ends in `!` and it holds no defs, so leaving it out moves no other def's parent or occurrence |
| qualname, `name` | the analyzer's, as is: `S::m`, `<S as Display>::fmt`, `outer::{fn}::inner`, `impl Display for S` | frozen by the analyzer |
| `parent` | from `Def::parent`: a method's parent is its `impl` block, never the struct (which can be in another file) | many `impl S` in one file share a name; `index/tree.rs` takes the nearest open one, which is right |
| a def's marker | a line `/// ID: <id>` in its doc comment: `MarkerStyle::docstring("ID")` | rustdoc publishes that line; accepted on the analyzer's side |
| the file's marker | `// FileID: <id>` in the opening comment (never `//!`) | |
| a `Skip` | as TypeScript: the shared reasons in the same words, the others as `skip.to_string()`, but where that sentence says "docstring" the driver says "this ID cannot be written into a doc comment"; `UnknownDef` is `unmatched` | |
| no graph (`None`) | a tree of the def alone, answered from the text: an `impl`, a trait, a module, code a `#[cfg]` turns off | as docs/30 §4.5 |
| `depth`, a `cut` node | `Budget::new(depth, None)`; a cut node is asked again as a new entry | as TypeScript |
| `environmentInputs` | false | the session watches `Cargo.toml`, `Cargo.lock` and the toolchain files itself |
| build scripts, proc macros | **off** (`LoadOptions::default()`) | each runs the project's own code and costs a build |

## 4. What Rust asks that the other languages did not

### 4.1 Names are full of `::`

The location key survives (`path::qualname#n` is cut at the *first* `::`). Two other things do not.

**A short name is guessed by cutting the text**, at the last dot or at the last `::`, and neither is right for `S::m` and `<S as a::T>::m` both:

| Where | Used for |
|---|---|
| `crates/vnoc/src/suggest.rs` `last_name`, `asked` | "did you mean" |
| `crates/vnoc-search/src/nearest.rs` | the nearest names |
| `crates/vnoc/src/search.rs` `name_of` | the name of a Missing node |
| `crates/vnoc/src/calls.rs` `short_name_guess` | a call target the index lacks |
| `crates/vnoc/src/tours/view.rs` `nested_name` | a nested function's label (knows `<locals>`, not `{fn}`) |
| `extension/src/saveDraft.ts`, `webview/src/tour/ask.ts`, `webview/src/sidebar/panels.ts` | names in messages, chips, panels |
| `crates/vnoc-search/src/words.rs` | `:`, `<`, `>` and braces are not separators between words |

**One rule for the short name**, written once per side (`crates/vnoc-domain`, `shared/`), with the same table of cases tested on both:

- A trailing `#<digits>` is dropped first.
- The name is cut at each `.` and `::` that is not inside `<…>`, `(…)`, `[…]` or `{…}`. The last piece is the short name.
- `->` and `=>` close nothing, and a `>` closes only when the innermost open bracket is `<` (`<fn(u8) -> u8 as T>::m`, `S<{N > 1}>::m`).
- A piece that starts with `impl ` is the last one and runs to the end (`m::impl T for &a::S` is `impl T for &a::S`).
- A text whose brackets do not balance is cut at its last `.` or `::`, wherever that is.
- The steps `<locals>` and `{fn}` are nobody's name: a nested function's owner is the piece before them.

Where the node is in the index its own `name` is still used.

**`Session::open` is how a Rust person types a method**, in `vnoc show`, in search, in a tour stop. Today it is read as the file `Session`
and the def `open`, and finds nothing. When the part before the first `::` is no **file** (a folder holds no defs, so it does not count), the whole
text is looked up as a name in the project. The first of these that finds anything is the answer:

1. the qualname is the text;
2. the qualname ends with the text, whole pieces only (`Session::open` for `store::Session::open`);
3. the same, with each piece reduced to its type: `S<T>` is `S`, and `<Order as Display>` is `Order`. So `Order::fmt` finds
   `<Order as Display>::fmt`, and `Wrapper::new` finds `Wrapper<T>::new`. Only the
   qualname's pieces are reduced, never the text's: `S<u8>::m` does not find `S<u16>::m`.

One node found is the node. Several are listed and never picked, twins of one name in one file included; `#2` in the text chooses among twins.
A path of modules (`index::build::refresh`, as the compiler prints it) is not looked up: a file is not part of a qualname. It gets the
suggestion by its short name.

**Search.** `vnoc find` and the search box use the same lookup, and show all of several first. A key that has spaces in it is one reference:
on 2026-12-29 `vnoc find 'crates/…/location.rs::<LocationKey as Display>::fmt'` said "no matches" for a key that `vnoc show` opens.

**Quoting.** The CLI's text output prints keys that hold spaces and `<>`, and a person or an agent pastes them into a shell, where `<` and `>`
redirect and can create or empty a file. So a key with a character that a shell reads is printed in **double quotes**, which `cmd`,
PowerShell and the Unix shells all take; in single quotes if it holds `$`, `` ` ``, `"`, `\` or `!`. A location
is never quoted in `--json`, `--format` or a file V-NOC writes. **A command is always quoted, in `--json` too**: the `fix` of `vnoc check --json` is
there to be run.

### 4.2 Loading a project runs the folder's programs

With build scripts and proc macros off, loading still runs `cargo metadata` and `rustc`. **Tested 2026-12-29:** a folder whose
`.cargo/config.toml` says `rustc-wrapper = "<its own script>"` gets that script run by a plain `cargo metadata`. So one click on a call
tree, in a repository somebody just cloned, can run that repository's code. The extension works in Restricted Mode today, and Rust would
break what that promises.

- The handshake gains an optional `runsTools: true` (additive): "a call tree starts programs this folder can choose".
- The extension sends `trusted` in `initializationOptions`; when the user grants trust, the core is restarted.
- In a folder that is not trusted, the core refuses every call tree request (`vnoc/callTree`, `vnoc/hasCalls`, a tour's counts and route) for a driver that says `runsTools`, with one sentence and a way to
  *Manage Workspace Trust*. The window says it once per run of the core, and again only for a person's click: a tree that stays open is asked
  for again after each edit, and that must not bring the message back. The tree, the docs, search and IDs work: they only read text.
- The core reads a missing `trusted` as not trusted.
- The CLI counts as trusted: a person started it in that folder. `vnoc guide` says that call trees on Rust run `cargo`.
- The same trust covers git, whose settings in a folder can name programs too: in a folder that is not trusted the core starts none (docs/26-tours/01 §8).

### 4.3 Loading is slow and big

| Measured by the analyzer | |
|---|---|
| open | 2.4 s (a small workspace), 6.4 – 11 s (ruff, terminusdb, two workspaces) |
| open, when cargo must first download git dependencies | **60 s** |
| the first request after an open / later ones | 0.8 – 1.9 s / tens of milliseconds |
| a saved file | milliseconds |
| memory | 0.5 GB small, 1.0 – 1.75 GB real projects; two of V-NOC's own workspaces 2.1 GB, and 0.26 GB after both were dropped |

TypeScript's rules (three sessions, a 20 s deadline from arrival, 30 s in the core) do not fit. For Rust:

1. **One session per Cargo workspace.** The driver finds the workspace of a file from the manifests: the nearest `Cargo.toml`, then the first
   one above it (never above the root) with a `[workspace]` that does not exclude it, honouring `package.workspace`. V-NOC's own repository has
   five workspaces, so it is the test case. The manifests are a guess, and cargo decides, so a session is known by **what it holds**:
   - a workspace is loaded once. A session answers for every package of its own workspace, or of none, that it has a file of, whichever file it was
     opened from. A crate of the root's workspace that a driver depends on stays the root's;
   - a package that no session holds (cargo refuses a package that lies in the workspace's folder and is no member) is loaded by itself, and that
     load never stands for the workspace;
   - **a file its package's load does not hold** (no `mod` reaches it, or a `#[cfg]` turns its module off, as `#[cfg(windows)] mod win;` does on a
     Mac) loads nothing more. Its tree is the def alone with the warning that this file is not part of what was compiled here, so its calls are not
     shown. Without it the card says "calls nothing", which is wrong.
2. **At most two sessions**, the least recently used dropped before the next opens, and a session nobody asked for 10 minutes is dropped: an
   editor is open all day, and 1.5 GB for one look at a tree in the morning is not acceptable.
3. **The 20 s deadline starts when the session is ready**, not when the request arrives. Opening cannot be cancelled, so a session whose
   request was cancelled or timed out while it opened is kept: the next click finds it ready. When the core goes away the driver ends at once and
   does not finish an open.
4. The handshake gains an optional `callTreeSeconds` (additive); Rust says **300**: with an empty cargo cache a first load took 183 s and 210 s,
   because cargo also fetches what the standard library depends on. The core waits the longer of that and its own 30 s.
5. While it waits the card shows its spinner (it does today); after 3 s its tip says that the Rust project is being loaded.
6. **Only a person's click opens a session.** The canvas asks for calls by itself: a probe of each function card on screen (`vnoc/hasCalls`), a
   prefetch of the selected one, the counts on a tour's cards (`vnoc/tourCalls`), and the sizes in the Ask for a Tour dialog. For Rust each of these would run `cargo` and take 1 GB the
   moment a canvas is drawn. So:
   - `CallTreeParams` gains an optional `background: true` (additive), which the core sets for a probe, a tour's counts and the dialog's sizes. The Rust driver
     answers one only from a session that is open, else at once with an error that says the project is not loaded. The other drivers ignore the
     field. **"At once" holds while another project is being opened**: the answer does not wait behind the open. (One for a project that is loaded does wait its turn.) A background request does not count as use: it neither keeps a session from its 10 minutes nor changes which one is dropped first.
   - A language that gives `callTreeSeconds` gets no prefetch.
   - A card whose calls are not known has no chevron today, so nothing could ever be opened. For such a language it has one, with the tip
     "read what it calls (loads the Rust project)". After the first tree arrives the probes that failed are asked again, and the cards fill in.
   - `vnoc tour route` and `vnoc calls` are a person's.
   - A tree that is open stays asked for, as today: after an edit, and when VS Code starts with it open. The person opened it, and can close it.

The CLI starts a driver per command, so `vnoc calls` on Rust pays the open every time: about 3 – 13 s, and 19 – 22 s on ruff. That is accepted for this release,
measured in R3b, and written in `vnoc guide` so an agent asks for one deep tree and not ten shallow ones.

### 4.4 A load can succeed with holes

Without the `rust-src` component the load works, says nothing, and resolves **74 of 914 method calls**. A tree like that looks complete and
is wrong. The analyzer returns a sentence for each such case (`Project::warnings()`: no `rust-src`, no Rust at all, a toolchain that was
replaced, dependencies that could not be fetched, a `Cargo.lock` that cargo wrote).

- `CallTreeResult` gains an optional `warnings: [string]` (additive). The canvas shows them on the tree's card, the CLI after the tree and in
  `--json`.
- `Project::skipped()` (proc macros are off) is true of nearly every project, so it is not a warning. It goes to the log and to the docs (§6).

### 4.5 The edition

What parses depends on the edition (`async`, `dyn`, `gen` are names in some and keywords in others). It is in the file's `Cargo.toml`, maybe
through `edition.workspace = true`; none means 2015, cargo's own rule; no manifest means the latest. So do a manifest with no `[package]`, an
edition the driver does not know, and `edition.workspace = true` where the workspace gives none.

A text request carries `file` but no root, so the driver cannot find the manifest. `OutlineParams` with `text`, `PlanIdsParams` and
`PlanFileIdParams` gain an optional `root`, which the core fills wherever it fills `file`. The other drivers ignore it (they take `text`
first already).

### 4.6 Two stack settings

A stack overflow aborts the driver for every file. The analyzer measured 14 MiB at 10,000 nested levels (a release build; in a debug build those
chains abort without the second setting too) and asks for:

- **64 MiB** on every thread that calls it (`stack.rs`, twice TypeScript's);
- `RUST_MIN_STACK=67108864` for a thread the engine makes by itself, outlines included. The driver sets it on itself, as the first statement
  of `main`, before any thread exists. **Tested 2026-12-29 on 1.99.1:** set that way it reaches threads made later (a recursion that aborts
  without it finishes). So the core needs no change, and it holds whoever starts the driver.

A test outlines both 10,000-level chains, and one of 40,000 levels, which is the one only the second setting saves.

### 4.7 `target/`

A project with no `.gitignore` would show the generated `.rs` files of `target/`. `skipDirs: ["target"]` is wrong: it skips that name at any
depth and for every language, and `src/target/` is an ordinary module name. Cargo writes a `CACHEDIR.TAG` into its build folder, a standard
file that says "a cache, not content". The scan skips a folder that holds one with the standard's signature line. No language is named, and
other tools' caches are skipped too.

**The events are a second matter.** The extension reports every created or deleted path that has no extension, so a `cargo build` reports what it
writes under `target/`: 85 such paths for one crate with `serde`, 1,175 for `drivers/rust`. The core counts a batch **before** it looks at what the
paths are, and more than 500 mean "read every file again" (`index/build.rs`, `TOO_MANY_TOUCHED`). One build can therefore outline the whole
project again. The count must be of the touched paths that are files of the scan. This helps every language with an ignored build folder.

## 5. Steps

One prompt at a time, each reviewed before the next. Branch `rust-driver` from `main`, in its own worktree. CI on all three systems after each.

| Step | What | Done when |
|---|---|---|
| **R1** (built, §8) | `drivers/rust`: handshake, outline, ID plans (§3); `root` on text requests and the edition (§4.5); the stack (§4.6); `CACHEDIR.TAG` (§4.7); `conformance/`; the `activationEvents` line. No `rust-analysis` yet, so the build is seconds and not minutes | a Rust project shows in the tree, docs attach, and follow a rename |
| **R2** (built, §8) | the watcher's count (§4.7), then names (§4.1): the one short-name rule, `Session::open` as a reference, search, quoting | 600 touched paths outside the scan outline nothing; every row of §4.1 has a test with `S::m`, `<S as T>::m`, `outer::{fn}::inner`, `impl T for S` |
| **R3a** (built, §8) | the core, the CLI and the canvas get ready for a slow language that runs tools: `runsTools` and trust (§4.2), `callTreeSeconds` and `background` (§4.3), `warnings` (§4.4), with a stand-in driver. No engine, so no disk is needed | with the stand-in: an untrusted folder sends the driver no call tree request; a canvas that is only looked at sends background ones only; warnings are on the card, in the CLI's text and in `--json` |
| **R3b** (built, §8) | two corrections to R3a (the trust message once, §4.2; the dialog's sizes in the background, §4.3), then the driver's call trees: `rust-analysis`, the worker, the sessions (§4.3), the stack (§4.6), the sentence in `vnoc guide` | trees in every workspace of V-NOC's own repository; a restricted folder runs nothing (a test with the `rustc-wrapper` folder) |
| **R3c** (built, §8) | corrections to R3b: a session is known by what it holds, a file that is not compiled says so (§4.3 point 1); 300 s; the driver ends at once | a `#[cfg]`-off file loads nothing and carries the warning; a stray package asked first does not make each crate load the workspace again; stdin closed during a load ends the driver within 2 s |
| **R4** (built, §8) | release: notices, README, `vnoc guide`, the extension's description and keywords, CHANGELOG, version bump; a by-hand look on V-NOC and one large project | the user's go, then the tag |

R1 is useful alone (docs on Rust code), and R2 needs only R1. If R3 takes longer than expected, R1 + R2 can be released without call trees.

**The release is 0.7.0, with Rust alone**: a language is a minor version, as TypeScript was in 0.5. It does not wait for tasks (`tasks-plan`); the two
branches touch almost no common file (`search.rs`, `extension/src/core.ts`), so either can merge first.

**Disk.** The analyzer's own debug build of this engine is 6.6 GB with full debug info, 0.9 GB without. `drivers/rust/Cargo.toml` turns debug
info off for dependencies. The Mac had 3.1 GB free after R2 (2026-12-29): enough for R3a, which does not build the engine; **R3b wants about 10 GB free**
(this crate's debug and release builds, the root's, and room for the system).

## 6. What a Rust tree will not show

For the README and `vnoc guide`, in these words or shorter:

- **A call through a trait object or a generic** (`Box<dyn Writer>`, `W: Writer`) stops at the trait: which `impl` runs is not known. If
  the trait's method has a default body, the tree follows the default, also where the type in use overrides it. A concrete type is followed. This is the analyzer's next layer, and later pins improve it with no change here.
- **A `macro_rules!` macro** has no card. A call its body makes to the project's code is shown under the function that uses the macro. A
  function that a macro writes (as `bitflags!` does) has no card.
- **What a proc macro or a build script generates**: neither is run. On terminusdb about 2% of calls.
- **Operators, `?`, `for` and `Drop`** that run the project's code.
- **Code a `#[cfg]` turns off** on this machine has a card and no calls.

## 7. To check on the way

- **After the release: `--depth`.** A function that is also called higher up is drawn one level deeper than asked, in every language: the budget
  limits what is analysed and not what is drawn. The core can cut the tree it prints.

## 8. As built

CI passed on macOS, Linux and Windows with R1, R2 and R3a together (PR #49, `e1fce9d3`, 2026-12-29), and with R3b and R3c
(`79e72fc1`, the same day): the trust test with the real driver ran on all three.

### R1

`896e9cb5` (`root` on text requests), `5664a3b5` (`CACHEDIR.TAG`), `a9d83c17` (`drivers/rust`). Reviewed 2026-12-29.

- **It does what §5 asks.** In a throwaway project, docs were attached to a method, an `impl` block, a trait method, a const and a file. After
  the type, the method and the const were renamed and the file moved, all five docs were on their nodes and the code still compiled.
- **Speed.** 14,997 files outlined in 58 s, of which reading the manifest is about 0.1 ms a file. No cache is needed.
- **Size.** The binary is 10.5 MB in debug and 1.9 MB in release; the first build takes 29 s. The engine comes in R3b.

### R2

`6b4a1daa` (the watcher's count), `9893b22e` (the short name), `0a2c1873` (`Session::open`), `fe773ad2` (search), `1d580bb1` (quoting), `315d0ea1`
(the order of suggestions). Reviewed 2026-12-29.

- **Lookup.** 0.7 – 2.6 ms for one name on ruff (1,982 `.rs` files, 41,526 defs, release build), so it can run on every keystroke.
- **Python's nested functions are quoted too**: `f.<locals>.g` holds `<` and `>`. One line of `guide/tree.md` changed for it.
- **"Did you mean" changed for every language:** a name a few letters away comes before a name that only contains the letters. Without it
  `NodeRef::pth` offered a long test name and never `NodeRef::path`.
- **An exact name answers alone:** `S::m` does not also list `<S as T>::m`, as Rust itself picks the inherent method first.
- **Words, not a reference:** a key with spaces beside a filter (`path::<S as T>::m kind:fn`), and a pasted call with spaces (`<S as T>::m()`).
- **Not quoted:** the refusals of a tour document (their names go into JSON) and the `path:lines` columns of a tour.
- **Wrong in this plan:** it said "never in `--json`", so `vnoc check --json` gives `vnoc repair src/lib.rs::<S as Display>::fmt`, which a shell
  would read as redirects. R3a's first commit quotes it.

### R3a

`43fc93b6` (the quoted `fix`, and a file V-NOC does not read names the extensions it does), `877e8a15` (the fields, the wait, the stand-in
driver), `08c1918d` (trust), `b33f2e71` (the canvas), `cb986156` (warnings), `53528eed`, `e1fce9d3`. Reviewed 2026-12-29.

- **The stand-in** is `crates/vnoc/examples/standin_driver.rs`: a driver that says `runsTools` and `callTreeSeconds` and writes down every
  request it gets. `crates/vnoc/tests/slow.rs` uses it.
- **The gate is one place**, `DriverHost::call_tree`, so no caller can go around it.
- **The other drivers do not say `runsTools`.** Bend's starts nothing. TypeScript's engine can run a "content mapper" a `tsconfig.json`
  names, but only for a caller that hands it a way to start programs, and our driver hands it none (look again when that pin moves). Python's engine
  can run `uv`, and only when the user's own environment has `TY_UV` set; a folder cannot set it.
- **Found in review, corrected in R3b:** two open cards in a folder that is not trusted brought the message back after every edit (2 requests,
  then 4, 6, 8), and opening the Ask for a Tour dialog asked as a person, which would load the project.

### R3b

`aaabdb2a`, `33f61b71` (the two corrections), `e03ce263`, `95cd891b` (the engine), `8a8d07bc` (the toolchain), `435bb2aa` (trust with the real
driver), `e2dfd35f` (thin LTO), `2fed077f` (the guide), `6cba515c`. Reviewed 2026-12-29.

- **Trees in all five workspaces**, 4.4 – 11.9 s for `vnoc calls`, the same with the short `PATH` of an editor started from the Dock.
- **Before the first click** the driver is 3.7 MB and runs no `cargo`. After it, the tree came in about 9 s and the counts filled in.
- **Trust, proven with the real driver:** the folder's `rustc-wrapper` does not run in an untrusted folder, and does run in the same folder trusted.
- **`RUSTUP_TOOLCHAIN`** does reach a user (`cargo run`). The driver removes it when cargo or rustup chose it and keeps it when the user did.
- **Release build:** thin LTO, 2 min 49 s, 15.5 MB (fat: 5 min 53 s, 14.3 MB). The VSIX for one Mac is 32.5 MB.
- **Debug builds** optimise the dependencies: one small tree takes 23 s without it and 4.8 s with it.
- **Found in review, corrected in R3c:** a file that a `#[cfg]` turns off loaded the whole workspace a second time (363 MB, then 684 MB) and its card
  said "calls nothing"; after a stray package was asked first, each crate of the workspace loaded all of it again; the driver stayed until a
  running load ended (17 s in a test with a 15 s load).

### R3c

`ba153238` (a session is known by what it holds), `6926ea61` (300 s), `a62a6bea` (the driver ends at once). Reviewed 2026-12-29 with the trial that
found the faults.

- **A `#[cfg]`-off file** answers at once from the open session (334 MB, then 338 MB) and carries the warning.
- **A stray package asked first**, then three crates of the workspace: two loads, not four.
- **In this repository**: `drivers/rust`, then `crates/vnoc-driver-protocol`, `vnoc` and `vnoc-search` are two loads, and the last two answer in 1.6 s and
  at once.
- **Closing during a load** ends the driver at once. A `cargo metadata` it started ends by itself within seconds.
- **A load that cargo did not make** (it refused the manifest) is dropped and opened anew when the workspace's manifest changes: a refresh there can load
  twice, when cargo below 1.97 first writes `Cargo.lock`.

### R4

`89d0f615` (notices), `70808b20` (the texts), `f7ae25d2` (the changelog), `761be431` (0.7.0), `880512c9`, `5ffc7e1a` (two limits found on ruff). Reviewed
2026-12-29.

- **Sizes, one Mac:** the VSIX is 32.6 MB (0.6.0: 26.0), the CLI archive 28.1 MB (21.7).
- **ruff** (1,982 `.rs` files): `vnoc status` 6 s; three trees 19 – 22 s with `vnoc calls`, the driver at 0.5 – 1.2 GB, on a busy machine.
- **The warning of §4.4, seen for real:** ruff pins a toolchain that had no `rust-src`. The first tree said so and had 95 lines; with the source it had 152.
- **The packaged extension in a clean profile:** refused in Restricted Mode, a tree about 4 s after the folder was trusted, and a doc that stayed on its
  method through a rename.
