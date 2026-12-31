import * as fs from "node:fs";
import type { IncomingMessage, ServerResponse } from "node:http";
import * as path from "node:path";

import { HELLO, NUMBER_HEADER, isNumber } from "./guard.ts";
import { VERSION } from "./version.ts";

// What `vnoc ui` asks of a server that runs: `GET /api/hello` first, then `GET /api/health`, `POST /api/open` and `POST /api/stop`. The guard has seen the
// token before anything but `hello` comes here.

const BODY_BYTES = 64 * 1024;

/** The body, or `null` when it is too long: the rest of it is thrown away. */
function bodyOf(request: IncomingMessage): Promise<string | null> {
  return new Promise((resolve, reject) => {
    const parts: Buffer[] = [];
    let length = 0;
    const take = (part: Buffer) => {
      length += part.length;
      if (length <= BODY_BYTES) return parts.push(part);
      request.off("data", take);
      request.resume();
      resolve(null);
    };
    request.on("data", take);
    request.on("end", () => resolve(Buffer.concat(parts).toString("utf8")));
    request.on("error", reject);
  });
}

/** The real path of a folder that is there, when the body names one. */
function folderOf(body: string): { folder: string } | { error: string } {
  let folder: unknown;
  try {
    folder = (JSON.parse(body) as { folder?: unknown }).folder;
  } catch {
    return { error: "The body is not JSON." };
  }
  if (typeof folder !== "string" || !path.isAbsolute(folder)) return { error: "`folder` must be an absolute path." };
  try {
    const real = fs.realpathSync.native(folder);
    if (fs.statSync(real).isDirectory()) return { folder: real };
  } catch {
    // not there
  }
  return { error: `There is no folder ${folder}.` };
}

export interface Api {
  /** the proof that this server knows the token, for the number that was sent */
  prove(number: string): string;
  health(): { open: string[]; stopping: boolean };
  /** adds the folder to the projects and gives the one-time address of its page; `null`: the server is ending */
  open(folder: string): string | null;
  /** called when the answer is on its way: a signal would do on Unix, and Windows has none for it */
  stop(): void;
}

const CALLS: Record<string, "GET" | "POST"> = { [HELLO]: "GET", "/api/health": "GET", "/api/open": "POST", "/api/stop": "POST" };

export function createApi(api: Api) {
  return async (request: IncomingMessage, response: ServerResponse): Promise<void> => {
    const send = (status: number, body: object, headers: Record<string, string> = {}) =>
      void response.writeHead(status, { "Content-Type": "application/json; charset=utf-8", "Cache-Control": "no-store", "X-Content-Type-Options": "nosniff", ...headers }).end(JSON.stringify(body));
    const address = (request.url ?? "").split("?")[0];
    const method = Object.hasOwn(CALLS, address) ? CALLS[address] : undefined;
    if (method === undefined) return send(404, { error: "There is no such call." });
    if (request.method !== method) return send(405, { error: "Not allowed." });
    if (address === HELLO) {
      const number = request.headers[NUMBER_HEADER];
      if (!isNumber(number)) return send(400, { error: "The number is not 32 bytes in base64url." });
      return send(200, { name: "vnoc", version: VERSION, stopping: api.health().stopping, proof: api.prove(number) });
    }
    if (address === "/api/health") return send(200, { name: "vnoc", version: VERSION, ...api.health() });
    if (address === "/api/stop") {
      response.once("close", () => api.stop());
      return send(200, { stopping: true }, { Connection: "close" });
    }

    const body = await bodyOf(request);
    if (body === null) return send(413, { error: "The body is too long." }, { Connection: "close" });
    const asked = folderOf(body);
    if ("error" in asked) return send(400, { error: asked.error });
    const url = api.open(asked.folder);
    if (url === null) return send(503, { error: "V-NOC is stopping." });
    send(200, { url });
  };
}
