import type { IncomingMessage } from "node:http";

// Who may connect (docs/38-standalone/03-the-server.md §3). The server can give out a person's code, and any website they visit can send requests to
// 127.0.0.1: so this sees every request and every WebSocket before anything else does. The cookie and the token are S4's.

/** Why a request is refused, or `null` when it may pass. `upgrade`: it asks for a WebSocket. */
export function refusal(request: Pick<IncomingMessage, "method" | "headers">, port: number, upgrade: boolean): string | null {
  const host = request.headers.host;
  // a site whose name was pointed at 127.0.0.1 (DNS rebinding) sends its own name here
  if (host !== `127.0.0.1:${port}` && host !== `localhost:${port}`) return `the Host is ${host === undefined ? "missing" : `"${host}"`}, not this server's address`;
  // another site, or another local server on another port. A browser sends `Origin` with every WebSocket and every POST
  if (upgrade || (request.method !== "GET" && request.method !== "HEAD")) {
    const origin = request.headers.origin;
    if (origin !== `http://${host}`) return `the Origin is ${origin === undefined ? "missing" : `"${origin}"`}, not this server's address`;
  }
  return null;
}
