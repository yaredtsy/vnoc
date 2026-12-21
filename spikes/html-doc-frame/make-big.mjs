// pages/big.html = pages/good.html padded to about 256 KB with real content (rows of a table and paragraphs in a closed <details>), so the
// page has to be parsed and styled, not just carried. Run by run.mjs; the result is kept in pages/ so it can be read.
import { readFileSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const good = readFileSync(join(here, "pages/good.html"), "utf8");
const target = 256 * 1024;
let pad = "";
let i = 0;
while (good.length + pad.length < target - 400) {
  pad += `      <tr><td><code>module_${i}::function_${i}</code></td><td>owns the state of item ${i} and its retries</td><td>${i % 3 === 0 ? "yes" : "no"}</td></tr>\n`;
  i++;
}
const padding = `  <details><summary>All ${i} modules</summary>\n    <table><thead><tr><th>Part</th><th>Owns</th><th>Retries</th></tr></thead><tbody>\n${pad}    </tbody></table>\n  </details>\n`;
const big = good.replace("</main>", `${padding}</main>`).replace("<title>How a request leaves the client</title>", "<title>How a request leaves the client (256 KB)</title>");
writeFileSync(join(here, "pages/big.html"), big);
console.log(`pages/big.html: ${big.length} bytes (${(Buffer.byteLength(big) / 1024).toFixed(1)} KB), ${i} rows`);
