import * as path from "path";

/** The file of a path below the opened folder. The path comes from a page, so it must stay inside it. */
export function fileIn(folder: string | undefined, relative: string): string {
  if (!folder) throw new Error("Open a folder first.");
  const file = path.resolve(folder, relative);
  if (!file.startsWith(folder + path.sep)) throw new Error(`${relative} is outside the opened folder`);
  return file;
}
