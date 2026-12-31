import * as http from "node:http";

import { HELLO, NUMBER_HEADER, proofOf, same, secret } from "./guard.ts";
import { SERVER_FILE, isObject, isServerFile, peek } from "./home.ts";

// What another process asks of the server of a home folder (docs/38-standalone/03-the-server.md §2): the `vnoc ui` of a terminal, and a second server
// that finds the port taken. Nothing here writes or moves a file. The token is sent only to a port that has proved that it knows it: `server.json` may be
// what a crash left, and the port another program's.

/** How long a server has to say that it is one. */
const HEALTH_MS = 2000;

/** A server that answered: what `server.json` says of it, and what it says itself. */
export interface Running {
  port: number;
  pid: number;
  token: string;
  version: string;
  /** it is ending, and opens nothing more */
  stopping: boolean;
}

type Answer = Promise<{ status: number; body: unknown }>;

/** A call with the token: only for a port that `findServer` gave. */
export const ask = (port: number, token: string, method: "GET" | "POST", at: string, ms: number, body?: string): Answer => call(port, method, at, ms, { Authorization: `Bearer ${token}` }, body);

function call(port: number, method: "GET" | "POST", at: string, ms: number, headers: Record<string, string>, body?: string): Answer {
  return new Promise((resolve, reject) => {
    const request = http.request(
      // no agent: nothing keeps this process when the answer is there
      { host: "127.0.0.1", port, path: at, method, agent: false, signal: AbortSignal.timeout(ms), headers },
      (response) => {
        let text = "";
        response.setEncoding("utf8");
        response.on("data", (part) => (text += part));
        response.on("error", reject);
        response.on("end", () => {
          try {
            resolve({ status: response.statusCode!, body: JSON.parse(text) });
          } catch {
            resolve({ status: response.statusCode!, body: undefined });
          }
        });
      },
    );
    request.on("error", reject);
    request.end(body);
  });
}

/** The server of this home folder, or `null`: none answers. A `server.json` that a crash left, or a port that is something else's by now, is no answer. */
export async function findServer(home: string): Promise<Running | null> {
  const file = peek(home, SERVER_FILE, isServerFile);
  if (!file) return null;
  const { port, pid, token } = file;
  const number = secret();
  try {
    const { status, body } = await call(port, "GET", HELLO, HEALTH_MS, { [NUMBER_HEADER]: number });
    if (status !== 200 || !isObject(body) || body.name !== "vnoc" || typeof body.version !== "string") return null;
    if (typeof body.proof !== "string" || !same(body.proof, proofOf(token, port, number))) return null;
    return { port, pid, token, version: body.version, stopping: body.stopping === true };
  } catch {
    return null;
  }
}

/** The folders of the projects that are open in the server; none when it does not say. */
export async function openFolders({ port, token }: Running): Promise<string[]> {
  try {
    const { body } = await ask(port, token, "GET", "/api/health", HEALTH_MS);
    return isObject(body) && Array.isArray(body.open) ? body.open.filter((one): one is string => typeof one === "string") : [];
  } catch {
    return [];
  }
}
