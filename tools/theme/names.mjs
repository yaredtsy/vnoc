// The `--vscode-*` names our pages and the shell use, read from their files: `read.mjs` asks VS Code for them, and `ide/test/theme.test.ts` wants each in
// `ide/shell/theme.css`. Not the fonts: those are `ide/server/http.ts`'s.
import { readFileSync, readdirSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const repo = join(fileURLToPath(import.meta.url), "..", "..", "..");
const FOLDERS = ["webview/src", "ide/shell"];
/** what the tool writes: it is not a user of a name */
const WRITTEN = "theme.css";

/** Sorted. A name in a comment that ends in a dash (`--vscode-*`) is none. */
export function usedNames(root = repo) {
  const names = new Set();
  const read = (folder) => {
    for (const entry of readdirSync(folder, { withFileTypes: true })) {
      const file = join(folder, entry.name);
      if (entry.isDirectory()) read(file);
      else if (/\.(css|ts|tsx)$/.test(entry.name) && !/\.test\.ts$/.test(entry.name) && entry.name !== WRITTEN) {
        for (const [name] of readFileSync(file, "utf8").matchAll(/--vscode-[A-Za-z0-9-]+/g)) {
          if (!name.endsWith("-") && !name.includes("-font-")) names.add(name);
        }
      }
    }
  };
  for (const folder of FOLDERS) read(join(root, folder));
  return [...names].sort();
}
