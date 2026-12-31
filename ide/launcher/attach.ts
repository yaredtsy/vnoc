import * as http from "node:http";

import { SERVER_FILE, isObject, isServerFile, peek } from "../server/home.ts";

// A server that runs already is asked to open the folder, so that there is one server for all projects (docs/38-standalone/03-the-server.md §2).

/** How long a server has to say that it is one. */
const HEALTH_MS = 2000;
const OPEN_MS = 10_000;

function ask(port: number, token: string, method: "GET" | "POST", at: string, ms: number, body?: string): Promise<{ status: number; body: unknown }> {
  return new Promise((resolve, reject) => {
    const request = http.request(
      // no agent: nothing keeps this process when the answer is there
      { host: "127.0.0.1", port, path: at, method, agent: false, signal: AbortSignal.timeout(ms), headers: { Authorization: `Bearer ${token}` } },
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

/**
 * Asks the server of this home folder to open `folder`, and gives the one-time address of its page. `null`: no server answers, so this process is to be it.
 * A `server.json` that a crash left, or a port that is something else's by now, is no answer.
 */
export async function openInRunning(home: string, folder: string): Promise<string | null> {
  const server = peek(home, SERVER_FILE, isServerFile);
  if (!server) return null;
  const { port, token } = server;
  try {
    const health = await ask(port, token, "GET", "/api/health", HEALTH_MS);
    if (health.status !== 200 || !isObject(health.body) || health.body.name !== "vnoc") return null;
  } catch {
    return null;
  }
  const { status, body } = await ask(port, token, "POST", "/api/open", OPEN_MS, JSON.stringify({ folder }));
  const answer = isObject(body) ? body : {};
  // only an address of that server is opened in the browser
  if (status === 200 && typeof answer.url === "string" && answer.url.startsWith(`http://127.0.0.1:${port}/enter/`)) return answer.url;
  throw new Error(`The V-NOC server that runs did not open the folder: ${typeof answer.error === "string" ? answer.error : `status ${status}`}`);
}
