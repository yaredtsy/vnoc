// A core for the tests of the line to it (`coreLink.test.ts`): JSON-RPC over stdin and stdout, and every message it gets written to a file.
//   node pretendCore.mjs <log file> [stubborn|broken]
// `stubborn` ends for nothing but a kill; `broken` ends before it answers `initialize`.
import { appendFileSync } from "node:fs";

const [log, mode] = process.argv.slice(2);
const send = (message) => {
  const body = JSON.stringify({ jsonrpc: "2.0", ...message });
  process.stdout.write(`Content-Length: ${Buffer.byteLength(body)}\r\n\r\n${body}`);
};

function receive(message) {
  appendFileSync(log, `${JSON.stringify({ pid: process.pid, ...message })}\n`);
  const { id, method } = message;
  if (method === "initialize") {
    if (mode === "broken") process.exit(1);
    send({ id, result: { capabilities: {}, serverInfo: { name: "pretend", version: "9.9.9" } } });
  } else if (method === "shutdown") {
    if (mode !== "stubborn") send({ id, result: null });
  } else if (method === "exit") {
    if (mode !== "stubborn") process.exit(0);
  } else if (method === "$/cancelRequest") send({ id: message.params.id, error: { code: -32800, message: "cancelled" } });
  else if (method === "die") process.exit(1);
  else if (method === "say") {
    send({ method: "vnoc/indexChanged", params: { revision: 5 } });
    send({ id, result: null });
  } else if (method === "echo") send({ id, result: message });
}

let buffer = Buffer.alloc(0);
process.stdin.on("data", (chunk) => {
  buffer = Buffer.concat([buffer, chunk]);
  for (;;) {
    const head = buffer.indexOf("\r\n\r\n");
    if (head < 0) return;
    const length = Number(/Content-Length: (\d+)/.exec(buffer.subarray(0, head).toString())[1]);
    if (buffer.length < head + 4 + length) return;
    receive(JSON.parse(buffer.subarray(head + 4, head + 4 + length).toString()));
    buffer = buffer.subarray(head + 4 + length);
  }
});
if (mode === "stubborn") setInterval(() => {}, 1000);
else process.stdin.on("end", () => process.exit(0));
