import { spawn } from "node:child_process";

/** Opens an address in the person's browser. Where nothing can open one, the printed address is what is left: nothing fails. */
export function openBrowser(url: string): void {
  const [program, args] =
    process.platform === "darwin" ? ["open", [url]] : process.platform === "win32" ? ["cmd", ["/c", "start", '""', url]] : ["xdg-open", [url]];
  const child = spawn(program, args, { stdio: "ignore", detached: true, windowsVerbatimArguments: process.platform === "win32" });
  child.on("error", () => {});
  child.unref();
}
