import * as fs from "node:fs";
import type { Socket } from "node:net";
import * as os from "node:os";

// Whose the other end of a connection is (docs/38-standalone/03-the-server.md §3). On Linux the browser is started with the one-time address as an
// argument, which every user of the computer can list: so `/enter/` and every WebSocket are for a socket of this person, or of root (the way from
// Windows into WSL). `/proc/net/tcp` and `tcp6` have a row for each socket of this system, with its user. A socket that is in neither is from outside
// it, as a browser on Windows is for WSL.

export interface End {
  /** IPv4 */
  address: string;
  port: number;
}

const little = os.endianness() === "LE";
/** Four bytes as the kernel writes them: one word of the machine, in hexadecimal. */
const word = (bytes: number[]) => (little ? [...bytes].reverse() : bytes).map((byte) => byte.toString(16).padStart(2, "0")).join("").toUpperCase();
const port = (end: End) => end.port.toString(16).padStart(4, "0").toUpperCase();

/** An end as each table writes it: `tcp` as IPv4, `tcp6` as `::ffff:<address>`. */
function written(end: End): [string, string] {
  const four = word(end.address.split(".").map(Number));
  return [`${four}:${port(end)}`, `${word([0, 0, 0, 0])}${word([0, 0, 0, 0])}${word([0, 0, 255, 255])}${four}:${port(end)}`];
}

/**
 * The user of the client's socket of a connection, from the texts of the two tables. `client` and `server` are the two ends as the server has them.
 * `closed`: its program has closed it, and the row no longer says whose it was (the kernel writes user 0). `undefined`: it is in neither table.
 */
export function ownerOf(tcp: string, tcp6: string, client: End, server: End): number | "closed" | undefined {
  const [local, remote] = [written(client), written(server)];
  for (const [at, table] of [tcp, tcp6].entries()) {
    for (const row of table.split("\n")) {
      // sl, local_address, rem_address, st, queues, timer, retrnsmt, uid, timeout, inode
      const fields = row.trim().split(/\s+/);
      if (fields[1] !== local[at] || fields[2] !== remote[at]) continue;
      return fields[9] === "0" ? "closed" : Number(fields[7]);
    }
  }
  return undefined;
}

export interface System {
  platform: NodeJS.Platform;
  uid: number | undefined;
  read(file: string): string;
}

const SYSTEM: System = { platform: process.platform, uid: process.getuid?.(), read: (file) => fs.readFileSync(file, "utf8") };

/** Whether the connection is another user's of this Linux computer, or one that nothing can be said of any more. */
export function isStranger(socket: Socket, { platform, uid, read }: System = SYSTEM): boolean {
  if (platform !== "linux") return false;
  const { remoteAddress, remotePort, localAddress, localPort } = socket;
  if (!remoteAddress || !remotePort || !localAddress || !localPort) return true;
  const table = (file: string) => {
    try {
      return read(file);
    } catch {
      return ""; // a system with no IPv6 has no `tcp6`
    }
  };
  const owner = ownerOf(table("/proc/net/tcp"), table("/proc/net/tcp6"), { address: remoteAddress, port: remotePort }, { address: localAddress, port: localPort });
  return owner !== undefined && owner !== 0 && owner !== uid;
}
