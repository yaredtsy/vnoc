// Fills `ide/.programs/` with what this repository has built, to run `ide/` from source: `VNOC_PROGRAMS=ide/.programs node ide/dist/vnoc.js ui`.
//   vnoc                  from target/debug
//   vnoc-driver-*         from drivers/*/target/debug
// Hard links, not symbolic ones: the core looks for its drivers beside its REAL path, and a symbolic link would lead it back to target/debug, where there
// is none. So run this again after a `cargo build`. Copies on Windows, and where a link cannot be made.
import { copyFileSync, existsSync, linkSync, mkdirSync, rmSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

import { findDrivers } from "../../scripts/drivers.mjs";

const ide = join(fileURLToPath(import.meta.url), "..", "..");
const out = join(ide, ".programs");
const exe = (name) => (process.platform === "win32" ? `${name}.exe` : name);

const built = [
  { name: "vnoc", folder: join(ide, "..", "target", "debug"), build: "cargo build -p vnoc" },
  ...findDrivers().map((d) => ({ name: d.program, folder: join(d.dir, "target", "debug"), build: `cargo build, in drivers/${d.name}` })),
];
const missing = built.filter((p) => !existsSync(join(p.folder, exe(p.name))));
if (missing.length > 0) {
  console.error(missing.map((p) => `${p.name} is not built: ${p.build}`).join("\n"));
  process.exit(1);
}

rmSync(out, { recursive: true, force: true });
mkdirSync(out);
for (const { name, folder } of built) {
  const from = join(folder, exe(name));
  const to = join(out, exe(name));
  if (process.platform === "win32") copyFileSync(from, to);
  else {
    try {
      linkSync(from, to);
    } catch {
      copyFileSync(from, to);
    }
  }
}
console.log(`${built.length} programs in ${out}`);
