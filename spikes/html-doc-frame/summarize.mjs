// Prints what out/ holds, for one candidate: the probe's checks, the CSP violations, the canary hits, the driver's observations, the timings.
//   node summarize.mjs A        (after run.mjs)
import { existsSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const out = join(dirname(fileURLToPath(import.meta.url)), "out");
const candidate = process.argv[2] ?? "A";
const read = (f) => (existsSync(join(out, f)) ? readFileSync(join(out, f), "utf8").split("\n").filter(Boolean).map((l) => JSON.parse(l)) : []);
const all = ["dark", "light"].flatMap((t) => read(`results-${candidate}-${t}.jsonl`));
const probe = all.filter((l) => l.page === "probe" && l.type === "frame-msg" && l.data?.type === "probe");

console.log(`## ${candidate}: probe checks`);
for (const l of probe) {
  if (l.data.check === "csp-violation") continue;
  const { type, check, ...rest } = l.data;
  console.log(`${String(check).padEnd(36)} ${JSON.stringify(rest).slice(0, 200)}`);
}
console.log(`\n## ${candidate}: CSP violations the frame reported`);
for (const l of probe) if (l.data.check === "csp-violation") console.log(`${String(l.data.effective).padEnd(16)} ${String(l.data.blocked).slice(0, 64)}`);
console.log(`\n## ${candidate}: canary hits (requests that reached 127.0.0.1)`);
for (const h of read("canary.jsonl").filter((h) => h.label.startsWith(`${candidate}/`))) console.log(`${h.label.padEnd(14)} ${h.method} ${h.url} dest=${h.dest}`);
console.log(`\n## ${candidate}: driver observations`);
for (const l of all.filter((l) => l.from === "driver")) {
  const { t, candidate: _c, page, theme, from, check, ...rest } = l;
  console.log(`${page}/${theme}: ${check}: ${JSON.stringify(rest).slice(0, 330)}`);
}
console.log(`\n## ${candidate}: theme change`);
for (const l of all.filter((l) => l.data?.type === "theme-applied" || l.type === "theme-sent" || l.ev === "theme-changed")) console.log(`${l.theme} ${l.ev ?? l.type} ${JSON.stringify(l.data ?? { kind: l.kind, bg: l.bg })}`);
console.log(`\n## ${candidate}: requests the window's network saw (partial: some are missing)`);
for (const r of read("requests.jsonl").filter((r) => r.label.startsWith(`${candidate}/`) && /vscode-cdn|example\.com\/probe-static\.js/.test(r.url))) console.log(JSON.stringify(r));
