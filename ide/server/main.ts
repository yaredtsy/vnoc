import type { Programs } from "../launcher/programs.ts";

export interface ServeOptions {
  /** the project's folder, its real path */
  folder: string;
  programs: Programs;
  log(line: string): void;
}

export interface Server {
  url: string;
  stop(): Promise<void>;
}

export async function serve(_options: ServeOptions): Promise<Server> {
  throw new Error("The server is not built yet.");
}
