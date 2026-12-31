import * as fs from "node:fs";
import * as path from "node:path";

import { chooseDrivers } from "@vnoc/shared/binaryChoice.ts";

// Where the Rust programs are. For now only `VNOC_PROGRAMS` says it, for development and tests; the packages with the programs come with npm (S8).

export interface Programs {
  /** the core, which is the command line too */
  core: string;
  drivers: string[];
}

export function findPrograms(env: NodeJS.ProcessEnv = process.env): Programs | { error: string } {
  if (!env.VNOC_PROGRAMS) {
    return { error: "V-NOC does not know where its programs are: set VNOC_PROGRAMS to the folder that holds `vnoc` and its drivers. In this repository: `node ide/scripts/programs.mjs` fills ide/.programs/." };
  }
  const folder = path.resolve(env.VNOC_PROGRAMS);
  const windows = process.platform === "win32";
  const core = path.join(folder, windows ? "vnoc.exe" : "vnoc");
  if (!fs.existsSync(core)) return { error: `There is no \`vnoc\` in ${folder} (VNOC_PROGRAMS).` };
  const drivers = chooseDrivers({
    configured: [],
    developing: false,
    driversDir: folder,
    binDir: folder,
    windows,
    list: (dir) => fs.readdirSync(dir),
  });
  // with no driver the core itself says what is wrong, on the page
  return { core, drivers: "error" in drivers ? [] : drivers.paths };
}
