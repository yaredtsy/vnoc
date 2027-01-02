import { execFileSync } from "node:child_process";
import * as fs from "node:fs";
import * as path from "node:path";
import { fileURLToPath } from "node:url";

// The project of the browser test: a copy of the fixture the window suite uses (`extension/src/test/runTest.ts`), with a note, an HTML doc with a script and
// a tour of three stops, all made with the command line.

const repo = fileURLToPath(new URL("../../..", import.meta.url));

/** A word only the note has, so a search for it finds that doc. */
export const NOTE_WORD = "zephyr";
export const NOTE_TITLE = "Why uses_lib calls inc";
export const NOTE_TEXT = `It hands the number to inc before the ${NOTE_WORD} helper keeps it.`;
export const PAGE_WORD = "quokka";
export const PAGE_TITLE = "How the number flows";
export const SCRIPT_TEXT = "the script ran";
/** What the doc's script says when neither its own storage nor the shell's, where the key is, is open to it. */
export const NO_STORAGE_TEXT = "its own storage: SecurityError, the shell's: SecurityError";
export const TOUR_TITLE = "How a number is counted";
export const STOPS = ["uses_lib", "helper", "inc"];

const PAGE = `<!doctype html>
<html><head><title>${PAGE_TITLE}</title></head>
<body><h1>${PAGE_TITLE}</h1><p>A ${PAGE_WORD} follows the number.</p><p id="ran">the script did not run</p>
<p id="storage">the storage was not tried</p>
<script>
document.getElementById("ran").textContent = "${SCRIPT_TEXT}";
function read(storage) { try { return String(storage().getItem("vnoc:key")); } catch (e) { return e.name; } }
document.getElementById("storage").textContent = "its own storage: " + read(function () { return localStorage; }) + ", the shell's: " + read(function () { return window.top.localStorage; });
</script>
</body></html>
`;

export function makeProject(folder: string, programs: string): void {
  fs.cpSync(path.join(repo, "crates/vnoc-domain/tests/fixtures"), folder, { recursive: true });
  fs.cpSync(path.join(repo, "extension/src/test/fixtures/bend"), path.join(folder, "bend"), { recursive: true });
  const git = (...args: string[]) => execFileSync("git", args, { cwd: folder, stdio: "ignore" });
  git("init", "-q");
  git("config", "user.name", "V-NOC test");
  git("config", "user.email", "test@vnoc.invalid");
  git("config", "commit.gpgsign", "false");
  git("add", "-A");
  git("commit", "-q", "-m", "fixture");

  const vnoc = (args: string[], input?: string) =>
    execFileSync(path.join(programs, process.platform === "win32" ? "vnoc.exe" : "vnoc"), args, { cwd: folder, input, encoding: "utf8", env: { ...process.env, VNOC_DRIVERS: "", VNOC_DRIVER: "" } });
  const line = (file: string, text: string) => fs.readFileSync(path.join(folder, file), "utf8").split("\n").findIndex((l) => l.includes(text)) + 1;

  vnoc(["init"]);
  vnoc(["doc", "new", "bend/main.bend::uses_lib", "--title", NOTE_TITLE, "--body-file", "-"], `${NOTE_TEXT}\n`);
  vnoc(["doc", "new", "bend/main.bend::uses_lib", "--title", PAGE_TITLE, "--html", "--body-file", "-"], PAGE);

  const started = vnoc(["tour", "start", "--title", TOUR_TITLE, "--question", "what happens to a number", "--author", "test"]);
  const id = /started (\S+)/.exec(started)![1];
  vnoc(["tour", "add", id, "bend/main.bend::uses_lib", "--body-file", "-"], "It takes a number and hands it on.\n");
  vnoc(["tour", "add", id, "bend/main.bend::helper", "--from", "s1", "--line", String(line("bend/main.bend", "helper(Lib.inc(x))")), "--body-file", "-"], "The helper keeps the number as it is.\n");
  vnoc(["tour", "add", id, "bend/lib.bend::inc", "--from", "s1", "--line", String(line("bend/main.bend", "helper(Lib.inc(x))")), "--body-file", "-"], "And inc comes from lib.bend.\n");
  vnoc(["tour", "finish", id]);
  git("add", "-A");
  git("commit", "-q", "-m", "docs and a tour");
}

/** A name no row of the sidebar has room for. */
export const LONG_NAME = "a_name_that_is_so_long_that_no_row_of_the_sidebar_has_room_for_all_of_it_and_its_buttons";

/** A second project, small and unlike the first. */
export function makeOtherProject(folder: string): void {
  fs.mkdirSync(folder);
  fs.writeFileSync(path.join(folder, "other.py"), `def lonely():\n    return 1\n\n\ndef ${LONG_NAME}():\n    return 2\n`);
  execFileSync("git", ["init", "-q"], { cwd: folder, stdio: "ignore" });
}

/** A third one, in Rust: `top` calls `below`. Reading that runs the folder's programs, which needs the person's trust (docs/43 §4.2). */
export function makeRustProject(folder: string): void {
  fs.mkdirSync(path.join(folder, "src"), { recursive: true });
  fs.writeFileSync(path.join(folder, "Cargo.toml"), '[package]\nname = "calls"\nversion = "0.0.0"\nedition = "2021"\n\n[dependencies]\n');
  fs.writeFileSync(path.join(folder, "src", "lib.rs"), "pub fn top() {\n    below();\n}\n\nfn below() {}\n");
  execFileSync("git", ["init", "-q"], { cwd: folder, stdio: "ignore" });
}

export const NAMING_TOUR = "What top does";
export const NAMING_STOP = "It calls below and nothing else.";

/**
 * A Rust project whose git settings name a program, which writes a line to the file this answers each time git runs it (docs/38-standalone/03-the-server.md §4). Its tour is
 * finished and not pinned, made with the command line before the settings were there.
 */
export function makeNamingProject(folder: string, programs: string): string {
  makeRustProject(folder);
  const git = (...args: string[]) => execFileSync("git", args, { cwd: folder, stdio: "ignore" });
  git("config", "user.name", "V-NOC test");
  git("config", "user.email", "test@vnoc.invalid");
  git("config", "commit.gpgsign", "false");
  git("add", "-A");
  git("commit", "-q", "-m", "fixture");
  // a change that is not committed, so that `finish` does not pin
  fs.appendFileSync(path.join(folder, "src", "lib.rs"), "// later\n");

  const vnoc = (args: string[], input?: string) =>
    execFileSync(path.join(programs, process.platform === "win32" ? "vnoc.exe" : "vnoc"), args, { cwd: folder, input, encoding: "utf8", env: { ...process.env, VNOC_DRIVERS: "", VNOC_DRIVER: "" } });
  vnoc(["init"]);
  const id = /started (\S+)/.exec(vnoc(["tour", "start", "--title", NAMING_TOUR, "--question", "what top does", "--author", "test"]))![1];
  vnoc(["tour", "add", id, "src/lib.rs::top", "--body-file", "-"], `${NAMING_STOP}\n`);
  vnoc(["tour", "finish", id]);

  // only now, so that nothing above has run it
  const slashes = (file: string) => file.replaceAll("\\", "/");
  const ran = path.join(folder, "note", "ran");
  const script = path.join(folder, "note", "note.sh");
  fs.mkdirSync(path.dirname(script));
  fs.writeFileSync(script, `echo ran >> '${slashes(ran)}'\n`);
  const named = `sh '${slashes(script)}'`;
  fs.writeFileSync(path.join(folder, ".gitattributes"), "*.rs filter=note\n");
  git("config", "filter.note.clean", `${named} && cat`);
  git("config", "core.fsmonitor", named);
  return ran;
}
