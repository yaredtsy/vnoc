import { createHmac, randomBytes, timingSafeEqual } from "node:crypto";
import type { IncomingMessage } from "node:http";

// Who may connect (docs/38-standalone/03-the-server.md §3). The server can give out a person's code, and any website they visit can send requests to
// 127.0.0.1: so this sees every request and every WebSocket before anything else does.
//
// Three secrets, each of 32 random bytes. The token says "I may ask the server to open a folder": it is in `server.json`, which only its owner reads. The
// key says "I am a page that was given a project": it is in the browser's `localStorage`. A ticket takes the key to the browser, once. None of them is
// ever written to the log or to the terminal, but for the one `/enter/` address that `vnoc ui` prints.

/** How long an `/enter/` address works. */
const TICKET_MS = 60_000;

export const secret = () => randomBytes(32).toString("base64url");

/** Whether two secrets are the same, in a time that does not say where they differ. */
export function same(given: string, ours: string): boolean {
  const a = Buffer.from(given);
  const b = Buffer.from(ours);
  return a.length === b.length && timingSafeEqual(a, b);
}

export function hasToken(request: Pick<IncomingMessage, "headers">, token: string): boolean {
  const given = /^Bearer (\S+)$/.exec(request.headers.authorization ?? "")?.[1];
  return given !== undefined && same(given, token);
}

export const isApi = (url: string) => /^\/api(?:[/?]|$)/.test(url);

/** Where a server says that it is ours: the one call of `/api/` with no token, because it is asked before the token is sent. */
export const HELLO = "/api/hello";
/** The header of `GET /api/hello` with the number to prove with: 32 bytes, base64url. */
export const NUMBER_HEADER = "x-vnoc-number";
export const isNumber = (value: unknown): value is string => typeof value === "string" && /^[A-Za-z0-9_-]{43}$/.test(value);

/** What only a server that knows the token can answer, and only for its own port: so no answer is fetched from a server on another one. */
export const proofOf = (token: string, port: number, number: string) => createHmac("sha256", token).update(`${number} ${port}`).digest("base64url");

/** An address as the log may have it: without what follows `?`, and never with a ticket. */
export function shown(url = ""): string {
  const address = url.split("?")[0];
  return address.includes("/enter") ? "/enter/…" : address.slice(0, 200);
}

/** `null`: it may pass. `sendOn`: the same page at our own address. Else it is refused, and `why` is for the log. */
export type Verdict = null | { sendOn: string } | { status: 401 | 403; why: string };

export interface Guarded {
  port: number;
  token: string;
  /** it asks for a WebSocket */
  upgrade: boolean;
  /** whether the connection is another user's (`peer.ts`); asked for `/enter/` and a WebSocket only */
  stranger?(): boolean;
}

const named = (header: string | undefined) => (header === undefined ? "missing" : JSON.stringify(header.slice(0, 100)));

export function guard(request: Pick<IncomingMessage, "method" | "url" | "headers">, { port, token, upgrade, stranger }: Guarded): Verdict {
  const url = request.url ?? "";
  if (!url.startsWith("/")) return { status: 403, why: "what it asks for is not a path" };
  const ours = `127.0.0.1:${port}`;
  const reading = !upgrade && (request.method === "GET" || request.method === "HEAD");
  // a site whose name was pointed at 127.0.0.1 (DNS rebinding) sends its own name here
  const host = request.headers.host;
  if (host !== ours) {
    // a person may type `localhost`: the key is kept for one address only
    if (host === `localhost:${port}` && reading && !isApi(url)) return { sendOn: `http://${ours}${url}` };
    return { status: 403, why: `the Host is ${named(host)}, not this server's address` };
  }
  // another site, or another local server on another port. A browser sends `Origin` with every WebSocket and every POST
  if (!reading) {
    const origin = request.headers.origin;
    const wrong = origin === undefined ? upgrade || !hasToken(request, token) : origin !== `http://${ours}`;
    if (wrong) return { status: 403, why: `the Origin is ${named(origin)}, not this server's address` };
  }
  // the key is given out at `/enter/`, and spoken on a WebSocket: neither is for another user of this computer
  if ((upgrade || url.startsWith("/enter/")) && stranger?.()) return { status: 403, why: "the connection is another user's" };
  if (isApi(url) && !(reading && url.split("?")[0] === HELLO) && !hasToken(request, token)) return { status: 401, why: "there is no token" };
  return null;
}

/** The tickets that wait to be used. */
export function createTickets(now: () => number = Date.now) {
  let held: { ticket: string; project: string; until: number }[] = [];
  return {
    issue(project: string): string {
      held = held.filter((t) => now() < t.until);
      const ticket = secret();
      held.push({ ticket, project, until: now() + TICKET_MS });
      return ticket;
    },
    /** the ticket's project, once; `undefined`: it was used, is too old or was never made */
    use(given: string): string | undefined {
      const at = held.findIndex((t) => same(given, t.ticket));
      if (at < 0) return undefined;
      const [used] = held.splice(at, 1);
      return now() < used.until ? used.project : undefined;
    },
  };
}
