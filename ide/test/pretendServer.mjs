// A server of another version of V-NOC, for the tests of `vnoc ui` (`background.test.ts`): it says it is one, and ends a little after it is asked to.
//   node pretendServer.mjs <port> <token> <version> <log file> [stubborn|stranger]
// `stubborn` says it stops and does not; `stranger` is not V-NOC by its name.
import { createHmac } from "node:crypto";
import { appendFileSync } from "node:fs";
import { createServer } from "node:http";

const [port, token, version, log, mode] = process.argv.slice(2);
const server = createServer((request, response) => {
  appendFileSync(log, `${request.method} ${request.url} ${request.headers.authorization === `Bearer ${token}` ? "token" : "no token"}\n`);
  const proof = createHmac("sha256", token).update(`${request.headers["x-vnoc-number"]} ${port}`).digest("base64url");
  if (request.url === "/api/hello") return response.end(JSON.stringify({ name: mode === "stranger" ? "other" : "vnoc", version, stopping: false, proof }));
  if (request.url !== "/api/stop") return response.writeHead(404).end("{}");
  response.end(JSON.stringify({ stopping: true }));
  // as a server that stops its cores first: whoever does not wait for the end finds the port taken
  if (mode !== "stubborn") setTimeout(() => process.exit(0), 500);
});
server.listen(Number(port), "127.0.0.1", () => process.stdout.write("listening\n"));
