#!/usr/bin/env node
// Makes the Miniblog the TASKS screens are tried on by hand (docs/29-tasks/build/01 §2: a step that changes a screen ends by running this), and prints the one line that opens it.
//
//   pnpm tasks:try            Miniblog and its three plans
//   pnpm tasks:try --big      beside them, a made-up plan of about 200 tasks (units of new code under `blog/gen/`, parts and leaves, some with a date), the same every time
//   pnpm tasks:try --worked   the likes unit approved, and a few states so that the Board has a card in every column: a leaf done and one doing with its claim (by `take` and
//                             `finish`), a question to answer, and one in review with its finish, **written by hand**: no verb asks for a review yet
//   pnpm tasks:try --agent    for a real session of Claude Code: the likes unit approved and nothing started, `vnoc agent install --agent claude --permissions=project
//                             --no-plugin` run in it and committed (so a second worktree has the same permissions), and, in place of the window's line, the line that
//                             starts `claude` there with this repository's plugin and debug core, and one that makes a second worktree beside it. Nothing in `~/.claude`
//
// It makes `../vnoc-tasks-try/miniblog` fresh: a copy of `crates/vnoc/tests/fixtures/miniblog` made a git repository, and its store made by the built `vnoc task plan` on
// `crates/vnoc/tests/fixtures/miniblog-plan/` (after `vnoc init`, which writes the six kinds into its `.vnoc/vnoc.toml`): the project's task by you, then the three plans (likes, follows, rename) by an agent, as `extension/src/test/suite/turn.test.ts` starts. Three plans
// nobody approved: *Your turn* lists three. `../vnoc-tasks-try/profile` is the window's own settings (`vnoc.drivers`: the release drivers). It writes nothing anywhere else, and the repository's own
// files are not touched.
//
// Needs the debug core (`cargo build -p vnoc`, which the extension's development build starts), the release Python driver (`cargo build --release` in `drivers/python`) and the extension built
// (`pnpm build`); it says which is missing.
import { execFileSync, spawnSync } from "node:child_process";
import { appendFileSync, cpSync, existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "../..");
const out = process.env.VNOC_TRY_DIR ? resolve(process.env.VNOC_TRY_DIR) : resolve(root, "..", "vnoc-tasks-try");
const fixtures = join(root, "crates/vnoc/tests/fixtures");

/** The programs it needs, as paths: the core, the Python driver, VS Code. A missing one is an error that says what to run. */
export function programs() {
  const exe = process.platform === "win32" ? ".exe" : "";
  const found = {
    core: join(root, "target/debug", `vnoc${exe}`),
    driver: process.env.VNOC_DRIVER || join(root, "drivers/python/target/release", `vnoc-driver-python${exe}`),
    code: process.env.VSCODE_EXECUTABLE || ["/Applications/Visual Studio Code.app/Contents/MacOS/Code"].find(existsSync) || "code",
  };
  const missing = [];
  if (!existsSync(found.core)) missing.push(`${found.core}: build it with \`cargo build -p vnoc\``);
  if (!existsSync(found.driver)) missing.push(`${found.driver}: build it with \`cargo build --release\` in drivers/python (or set VNOC_DRIVER)`);
  if (!existsSync(join(root, "extension/dist")) && !existsSync(join(root, "extension/out"))) missing.push("the extension: build it with `pnpm build`");
  if (missing.length > 0) throw new Error(`tasks:try needs what is not built yet:\n  ${missing.join("\n  ")}`);
  return found;
}

const git = (cwd, ...args) => execFileSync("git", ["-c", "user.name=V-NOC try", "-c", "user.email=try@vnoc.invalid", "-c", "commit.gpgsign=false", ...args], { cwd, stdio: "ignore" });

/** `vnoc task plan --file -` on a plan file of the fixture, as you or as an agent's session (`agent`: proposed, a plan nobody approved). Gives the id of the first task it made. */
function plan(p, workspace, file, top, agent) {
  const body = readFileSync(join(fixtures, "miniblog-plan", `${file}.toml`), "utf8").replaceAll('"TOP"', `"${top}"`);
  // yours is not an agent's, whatever runs this: the variables an agent's session has are the command's own
  const env = { ...process.env, VNOC_DRIVER: "", VNOC_DRIVERS: "" };
  for (const name of ["CLAUDECODE", "CLAUDE_CODE_SESSION_ID", "AI_AGENT", "VNOC_AGENT"]) delete env[name];
  if (agent) Object.assign(env, { CLAUDECODE: "1", CLAUDE_CODE_SESSION_ID: "tasks-try" });
  const run = spawnSync(p.core, ["--driver", p.driver, "task", "plan", "--file", "-", "--json", ...(agent ? [] : ["--as", "you"])], { cwd: workspace, input: body, encoding: "utf8", env });
  if (run.status !== 0) throw new Error(`vnoc task plan ${file}: ${run.stderr}${run.stdout}`);
  return JSON.parse(run.stdout).answer.tasks[0].id;
}

/**
 * A made-up plan of about 200 tasks, the same every time (the ids and the times are the store's): four units of new code under `blog/gen/`, five parts each, ten leaves in each part. A leaf *creates* a function in a
 * file of its part, so every name is its own, and the files are implied: no task creates them. The first unit starts with a part of one leaf that creates the folder `blog/gen` (the core makes none), which every leaf of the four waits for. A unit has a description; a part has none, and shows its unit's; a leaf has its own. Two units carry a date (`2026-12-20`, `2027-01-15`), and one leaf its own, later than its unit's. It is a plan file, run once by you: `plan --file -`.
 */
export function bigPlan(top) {
  // the first unit has two files of its own, to see the Documents block on the big plan
  const DOCS_OF_SEARCH = `\n[[task.doc]]\nname = "spec.md"\ntext = """\nA search takes a word and finds the posts that have it in their title or body.\nThe result is ordered by how many times the word is there.\n"""\n\n[[task.doc]]\nname = "notes.md"\ntext = "Tried a full scan of every post: too slow past a thousand posts. Index the words."\n`;
  const units = [
    { key: "search", title: "Search the blog", kind: "feature", due: "2026-12-20" },
    { key: "tags", title: "Tag posts", kind: "feature", due: "2027-01-15" },
    { key: "export", title: "Export a blog", kind: "chore" },
    { key: "stats", title: "Count what is read", kind: "feature" },
  ];
  const out = [];
  for (const [u, unit] of units.entries()) {
    out.push(`[[task]]\nkey = "${unit.key}"\nunder = "${top}"\ntitle = "${unit.title}"\ndescription = "${unit.title.toLowerCase()}: a made-up unit of new code, to try the screens on"\nkind = "${unit.kind}"\n${unit.due ? `due = "${unit.due}"\n` : ""}${u === 0 ? DOCS_OF_SEARCH : ""}`);
    // first, because a leaf that writes in a folder comes after the one that creates it
    if (u === 0) out.push(`[[task]]\nkey = "folder"\nunder = "search"\ntitle = "Make the folder"\n`, `[[task]]\nkey = "folder-0"\nunder = "folder"\ncreates = "blog/gen"\nnode-kind = "folder"\ndescription = "the folder every made-up unit writes into"\n`);
    for (let p = 0; p < 5; p++) {
      out.push(`[[task]]\nkey = "${unit.key}-${p}"\nunder = "${unit.key}"\ntitle = "${unit.title}, part ${p + 1}"\n`);
      for (let l = 0; l < 10; l++) {
        const own = u === 0 && p === 0 && l === 0 ? 'due = "2027-02-01"\n' : "";
        // each step builds on the one before it: what it reads is what it waits for
        const builds = l > 0 ? `\n[[task.reads]]\nnode = "blog/gen/${unit.key}_${p}.py::${unit.key}_${p}_step_${l - 1}"\nwhy = "builds on the step before it"\n` : "";
        out.push(`[[task]]\nkey = "${unit.key}-${p}-${l}"\nunder = "${unit.key}-${p}"\ncreates = "blog/gen/${unit.key}_${p}.py::${unit.key}_${p}_step_${l}"\nnode-kind = "function"\ndescription = "step ${l + 1} of part ${p + 1} of ${unit.title.toLowerCase()}"\n${own}${builds}`);
      }
    }
  }
  return out.join("\n");
}

/** `vnoc task <args>` in the workspace, by you; the text it printed. */
function task(p, workspace, args, input = "") {
  const env = { ...process.env, VNOC_DRIVER: "", VNOC_DRIVERS: "" };
  for (const name of ["CLAUDECODE", "CLAUDE_CODE_SESSION_ID", "AI_AGENT", "VNOC_AGENT"]) delete env[name];
  const run = spawnSync(p.core, ["--driver", p.driver, "task", ...args], { cwd: workspace, input, encoding: "utf8", env });
  if (run.status !== 0) throw new Error(`vnoc task ${args.join(" ")}: ${run.stderr}${run.stdout}`);
  return run.stdout;
}

/**
 * **A few states** (`--worked`), so that the Board has something in every column: a question to answer under *Store likes* (a plan file's `no-code` leaf), then the likes unit approved
 * by you, then `1.2.3` (the leaf that registers the router: it waits for nothing) taken and finished, and `1.1.2` taken, both by the verbs. Only `1.1.1` in review is written in the store's
 * files, with its finish, as `crates/vnoc/tests/common/tasks.rs`'s `the_work_by_hand` writes it: no verb asks for a review yet.
 */
function worked(p, workspace, likes) {
  const store = join(workspace, ".git/vnoc/tasks/tasks");
  const listing = JSON.parse(task(p, workspace, ["list", "--all", "--json"])).tasks;
  const id = (number) => {
    const found = listing.find((t) => t.number === number);
    if (!found) throw new Error(`--worked: the plan has no task ${number}`);
    return found.id;
  };
  // the question: a leaf that writes no code, in the part *Store likes* (1.1), asked while the plan is still a proposal
  const body = `[[task]]\nkey = "own"\nunder = "${id("1.1")}"\ntitle = "May a user like their own post?"\nno-code = true\nassigned = "you"\noptions = ["yes", "no"]\n`;
  task(p, workspace, ["plan", "--file", "-", "--as", "you"], body);
  task(p, workspace, ["approve", likes, "--as", "you"]);
  const minutes = (n) => new Date(Date.now() - n * 60_000).toISOString().replace(/\.\d+Z$/, "Z");
  const patch = (taskId, f) => {
    const file = join(store, taskId, "task.toml");
    writeFileSync(file, f(readFileSync(file, "utf8")));
  };
  const state = (taskId, to) =>
    patch(taskId, (text) => (/^state = /m.test(text) ? text.replace(/^state = .*$/m, `state = "${to}"`) : `state = "${to}"\n${text}`));
  const log = (taskId, line) => appendFileSync(join(store, taskId, "log.jsonl"), `${JSON.stringify(line)}\n`);
  task(p, workspace, ["take", id("1.2.3"), "--as", "claude-A"]);
  task(p, workspace, ["finish", id("1.2.3"), "--changed", "main.py includes the likes router", "--left-out", "nothing", "--unexpected", "nothing", "--as", "claude-A"]);
  task(p, workspace, ["take", id("1.1.2"), "--as", "claude-A"]);
  state(id("1.1.1"), "review");
  log(id("1.1.1"), { type: "finish", id: "e9", by: "claude-A", at: minutes(25), round: 1, changed: "Like holds user_id and post_id", check: { command: "pytest tests/test_posts.py", exit: 0, tail: "13 passed" } });
}

/** A word of a shell's line, quoted. */
const quoted = (word) => `'${word.replaceAll("'", "'\\''")}'`;

/**
 * **For a real agent** (`--agent`): the likes unit approved by you, nothing started, and V-NOC's files for Claude Code committed, without the plugin: the line that
 * starts the session loads it from this repository, so nothing is written in Claude Code's own folder. Gives the two lines.
 */
function forAnAgent(p, workspace, likes) {
  task(p, workspace, ["approve", likes, "--as", "you"]);
  const env = { ...process.env, VNOC_DRIVER: "", VNOC_DRIVERS: "" };
  const install = spawnSync(p.core, ["agent", "install", "--agent", "claude", "--permissions=project", "--no-plugin"], { cwd: workspace, encoding: "utf8", env });
  if (install.status !== 0) throw new Error(`vnoc agent install: ${install.stderr}${install.stdout}`);
  git(workspace, "add", "-A");
  git(workspace, "commit", "-q", "-m", "set up Claude Code");
  const path = `${join(root, "target/debug")}:`;
  return {
    start: `cd ${quoted(workspace)} && env PATH=${quoted(path)}"$PATH" VNOC_DRIVER=${quoted(p.driver)} claude --plugin-dir ${quoted(join(root, "plugins/vnoc-tasks"))}`,
    worktree: `git -C ${quoted(workspace)} worktree add ${quoted(join(out, "miniblog-2"))}`,
  };
}

/** Makes the workspace and the window's profile, fresh. Gives the line that opens it. `big`: with the plan of about 200 tasks beside Miniblog's three. `worked`: the likes unit approved and a few states written by hand. `agent`: in its place, the two lines of `--agent`. */
export function make({ big = false, worked: byHand = false, agent = false } = {}) {
  const p = programs();
  const workspace = join(out, "miniblog");
  const profile = join(out, "profile");
  rmSync(workspace, { recursive: true, force: true });
  rmSync(profile, { recursive: true, force: true });
  mkdirSync(out, { recursive: true });
  cpSync(join(fixtures, "miniblog"), workspace, { recursive: true });
  git(workspace, "init", "-q");
  // `vnoc init`: the project starts as a person starts it, with the six kinds in `.vnoc/vnoc.toml` (`feature`, `bug`, `spike`, `question`, `research`, `by-hand`; the plans' `refactor` has no table: it shows the plain icon)
  const started = spawnSync(p.core, ["--driver", p.driver, "init"], { cwd: workspace, encoding: "utf8" });
  if (started.status !== 0) throw new Error(`vnoc init: ${started.stderr}${started.stdout}`);
  git(workspace, "add", "-A");
  git(workspace, "commit", "-q", "-m", "fixture");
  const top = plan(p, workspace, "miniblog", "", false);
  let likes = "";
  for (const file of ["likes", "follows", "rename"]) {
    const first = plan(p, workspace, file, top, true);
    if (file === "likes") likes = first;
  }
  // the project's task is yours: it holds the words and the rules of the whole, and it is approved, so that each plan under it is what waits for your yes (*Your turn* has each topmost proposed task, and
  // approving a task approves what is proposed under it). A task planned alone has no children to be approved with, so its file is written as an approval would write it: `todo`
  const topFile = join(workspace, ".git/vnoc/tasks/tasks", top, "task.toml");
  writeFileSync(topFile, readFileSync(topFile, "utf8").replace(/^state = "(draft|proposed)"$/m, 'state = "todo"'));
  if (big) {
    const env = { ...process.env, VNOC_DRIVER: "", VNOC_DRIVERS: "" };
    for (const name of ["CLAUDECODE", "CLAUDE_CODE_SESSION_ID", "AI_AGENT", "VNOC_AGENT"]) delete env[name];
    const run = spawnSync(p.core, ["--driver", p.driver, "task", "plan", "--file", "-", "--json", "--as", "you"], { cwd: workspace, input: bigPlan(top), encoding: "utf8", env });
    if (run.status !== 0) throw new Error(`vnoc task plan (the big plan): ${run.stderr}${run.stdout}`);
  }
  if (byHand) worked(p, workspace, likes);
  if (agent) {
    // a second worktree of an earlier try points at the repository that was just removed
    rmSync(join(out, "miniblog-2"), { recursive: true, force: true });
    return forAnAgent(p, workspace, likes);
  }
  mkdirSync(join(profile, "User"), { recursive: true });
  writeFileSync(join(profile, "User/settings.json"), `${JSON.stringify({ "vnoc.drivers": [p.driver], "workbench.startupEditor": "none", "telemetry.telemetryLevel": "off" }, null, 2)}\n`);
  return `env -u ELECTRON_RUN_AS_NODE "${p.code}" --user-data-dir="${profile}" --extensionDevelopmentPath="${join(root, "extension")}" --disable-extensions --disable-workspace-trust --skip-welcome --skip-release-notes "${workspace}"`;
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  try {
    const big = process.argv.includes("--big");
    const byHand = process.argv.includes("--worked");
    if (process.argv.includes("--agent")) {
      if (big || byHand) throw new Error("--agent makes Miniblog as it is, with the likes unit approved: it takes neither --big nor --worked");
      const lines = make({ agent: true });
      console.log(`Miniblog is ready in ${join(out, "miniblog")}: the likes unit approved, nothing started.\nTo start Claude Code on it, with this repository's plugin and core:\n\n${lines.start}\n\nA second worktree beside it, for a second session (the same line, with that folder):\n\n${lines.worktree}\n`);
      process.exit(0);
    }
    const line = make({ big, worked: byHand });
    const plans = byHand ? "three plans (likes approved, and a few states written by hand: a leaf done, one doing, one in review, a question to answer)" : "three plans nobody approved";
    console.log(`Miniblog is ready in ${join(out, "miniblog")}: ${plans}${big ? ", and a made-up plan of about 200 tasks (four plans under Miniblog)" : ""}.\nTo open it in the development build, with the release drivers:\n\n${line}\n`);
  } catch (e) {
    console.error(e.message);
    process.exit(1);
  }
}
