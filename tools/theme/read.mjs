// Writes `ide/shell/theme.css`: the colours VS Code gives a webview in "Dark Modern" and in "Light Modern", for the names our pages and the shell use
// (docs/38-standalone/04-the-shell.md §4). VS Code's theme files do not have them all, so it is asked itself: it is opened once for each theme, with an
// empty profile of its own, shows one webview, and closes. Run by hand when VS Code's look changes:
//
//   node tools/theme/read.mjs
//
// The VS Code is the one the window suite runs in (`extension/src/test/runTest.ts`): VSCODE_EXECUTABLE, else the installed one, else a download.
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import { usedNames } from "./names.mjs";

const repo = join(fileURLToPath(import.meta.url), "..", "..", "..");
const out = join(repo, "ide", "shell", "theme.css");
const { downloadAndUnzipVSCode, runTests } = createRequire(join(repo, "extension", "package.json"))("@vscode/test-electron");

const THEMES = [
  { kind: "dark", name: "Dark Modern" },
  { kind: "light", name: "Light Modern" },
];

// a terminal inside an Electron app, or inside VS Code, sets these: VS Code would then run as Node, or join the window it is in
delete process.env.ELECTRON_RUN_AS_NODE;
for (const key of Object.keys(process.env)) if (key.startsWith("VSCODE_") && key !== "VSCODE_EXECUTABLE") delete process.env[key];

async function executable() {
  if (process.env.VSCODE_EXECUTABLE) return process.env.VSCODE_EXECUTABLE;
  const local = "/Applications/Visual Studio Code.app/Contents/MacOS/Code";
  if (existsSync(local)) return local;
  return downloadAndUnzipVSCode({ cachePath: join(repo, "extension", ".vscode-test") });
}

/** What runs in VS Code: it shows a webview, and writes down what its `<html>` has for each name. */
const ASK = `
const vscode = require("vscode");
const fs = require("node:fs");
exports.run = async () => {
  const names = JSON.parse(process.env.THEME_NAMES);
  const panel = vscode.window.createWebviewPanel("theme", "theme", vscode.ViewColumn.One, { enableScripts: true });
  const read = await new Promise((resolve, reject) => {
    setTimeout(() => reject(new Error("the webview said nothing")), 60000);
    panel.webview.onDidReceiveMessage(resolve);
    panel.webview.html = \`<!doctype html><html><body><script>
      const api = acquireVsCodeApi();
      const names = \${JSON.stringify(names)};
      const look = () => {
        const style = getComputedStyle(document.documentElement);
        if (!style.getPropertyValue("--vscode-editor-background")) return void setTimeout(look, 50);
        api.postMessage({ values: Object.fromEntries(names.map((name) => [name, style.getPropertyValue(name).trim()])), body: document.body.className });
      };
      look();
    </script></body></html>\`;
  });
  fs.writeFileSync(process.env.THEME_OUT, JSON.stringify({ ...read, version: vscode.version, theme: vscode.workspace.getConfiguration("workbench").get("colorTheme") }));
};
`;

const names = usedNames(repo);
const tmp = mkdtempSync(join(tmpdir(), "vnoc-theme-"));
const read = [];
try {
  const extension = join(tmp, "ask");
  mkdirSync(extension);
  writeFileSync(join(extension, "package.json"), JSON.stringify({ name: "ask", publisher: "vnoc", version: "0.0.0", engines: { vscode: "*" }, main: "./ask.js" }));
  writeFileSync(join(extension, "ask.js"), ASK);
  for (const { kind, name } of THEMES) {
    const userData = join(tmp, `user-${kind}`);
    mkdirSync(join(userData, "User"), { recursive: true });
    writeFileSync(join(userData, "User", "settings.json"), JSON.stringify({ "workbench.colorTheme": name, "window.autoDetectColorScheme": false, "telemetry.telemetryLevel": "off", "update.mode": "none" }));
    const answer = join(tmp, `${kind}.json`);
    await runTests({
      vscodeExecutablePath: await executable(),
      extensionDevelopmentPath: extension,
      extensionTestsPath: join(extension, "ask.js"),
      launchArgs: [`--user-data-dir=${userData}`, `--extensions-dir=${join(tmp, `extensions-${kind}`)}`, `--shared-data-dir=${join(tmp, `shared-${kind}`)}`, "--disable-extensions", "--disable-workspace-trust", "--skip-welcome", "--skip-release-notes", "--disable-updates"],
      extensionTestsEnv: { THEME_NAMES: JSON.stringify(names), THEME_OUT: answer },
    });
    const got = JSON.parse(readFileSync(answer, "utf8"));
    if (got.theme !== name || !got.body.split(" ").includes(`vscode-${kind}`)) throw new Error(`VS Code drew "${got.theme}" with the class "${got.body}", not ${name}`);
    read.push({ kind, name, ...got });
  }
} finally {
  rmSync(tmp, { recursive: true, force: true, maxRetries: 5 });
}

/** The declarations of one theme. A name with no value is `initial`: it counts as not set, so that the fallback of `var()` is used. */
const block = ({ kind, values }, indent) => [`${indent}color-scheme: ${kind};`, ...names.map((name) => `${indent}${name}: ${values[name] || "initial"};`)].join("\n");
const rule = (selector, theme, indent = "") => `${indent}${selector} {\n${block(theme, `${indent}  `)}\n${indent}}`;
const [dark, light] = read;

writeFileSync(
  out,
  `/* Written by tools/theme/read.mjs: do not edit by hand. From VS Code ${dark.version}, "${dark.name}" and "${light.name}".
   The server writes \`data-theme\` on <html>: "dark", "light", or "system", which follows the computer. */

/* The names VS Code leaves empty in a theme:
${read.map(({ kind, values }) => `   empty ${kind}: ${names.filter((name) => !values[name]).join(" ")}`).join("\n")}
*/

${rule(':root[data-theme="dark"]', dark)}

${rule(':root[data-theme="light"]', light)}

@media (prefers-color-scheme: dark) {
${rule(':root[data-theme="system"]', dark, "  ")}
}

@media not (prefers-color-scheme: dark) {
${rule(':root[data-theme="system"]', light, "  ")}
}
`,
);
console.log(`${names.length} names from VS Code ${dark.version} in ${out}`);
