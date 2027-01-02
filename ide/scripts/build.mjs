// `ide/dist/`: the three bundles and the pages (docs/38-standalone/02-the-parts.md).
//   vnoc.js            the launcher and the server, for Node
//   shell/shell.js     the page around the pages (and shell.css, theme.css, look.css and the icon of its tab)
//   shell/bridge.js    the script in front of each page
//   pages/             what `vnoc-webview` built, copied: build it first
import { cpSync, existsSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import * as esbuild from "esbuild";

import { codiconsCss } from "./codicons.mjs";
import { menusOf } from "./menus.mjs";

const ide = join(fileURLToPath(import.meta.url), "..", "..");
const dist = join(ide, "dist");
const pages = join(ide, "..", "extension", "media", "webview");
/** the code editor, which only the browser has */
const code = join(ide, "..", "webview", "dist-code");

if (![join(pages, "assets", "index.js"), join(pages, "assets", "sidebar.js"), join(code, "assets", "code.js")].every((file) => existsSync(file))) {
  console.error("The pages are not built: run `pnpm --filter vnoc-webview build` first.");
  process.exit(1);
}
rmSync(dist, { recursive: true, force: true });

const common = { absWorkingDir: ide, bundle: true, logLevel: "warning" };
const browser = { ...common, platform: "browser", target: "es2022", minify: true, define: { "process.env.NODE_ENV": '"production"' } };
await Promise.all([
  esbuild.build({
    ...common,
    entryPoints: ["launcher/vnoc.ts"],
    outfile: "dist/vnoc.js",
    platform: "node",
    format: "esm",
    target: "node22",
    // it has a native part, one for each system: it is installed beside ours, not bundled
    external: ["@parcel/watcher"],
    // `ws` is CommonJS and requires Node's own modules
    banner: { js: 'import { createRequire } from "node:module";\nconst require = createRequire(import.meta.url);' },
  }),
  esbuild.build({ ...browser, entryPoints: { shell: "shell/main.tsx" }, outdir: "dist/shell", format: "esm", jsx: "automatic" }),
  esbuild.build({ ...browser, entryPoints: ["shell/bridge.ts"], outfile: "dist/shell/bridge.js", format: "iife" }),
]);
cpSync(pages, join(dist, "pages"), { recursive: true });
// its script, its style and its chunks, beside the other pages'; nothing of it has a name of theirs that says something else
cpSync(join(code, "assets"), join(dist, "pages", "assets"), { recursive: true, force: false });
writeFileSync(join(dist, "shell", "menus.json"), JSON.stringify(menusOf(JSON.parse(readFileSync(join(ide, "..", "extension", "package.json"), "utf8")))));
writeFileSync(join(dist, "shell", "codicons.css"), codiconsCss(readFileSync(join(pages, "assets", "index.css"), "utf8")));
cpSync(join(ide, "..", "extension", "media", "icon.png"), join(dist, "shell", "icon.png"));
// the shell's bundle has it inside; the pages in their frames link it
cpSync(join(ide, "shell", "theme.css"), join(dist, "shell", "theme.css"));
// the browser's own look: the shell and each page link it, after the others
cpSync(join(ide, "shell", "look.css"), join(dist, "shell", "look.css"));
