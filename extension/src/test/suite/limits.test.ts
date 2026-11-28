import * as assert from "assert";

import { patience, until, waitFor } from "./util";

// A wait ends before Mocha's limit does, and says so (`util.patience`, and `index.ts`, which tells it when the limit will strike).

suite("limits of a wait", () => {
  test("a wait of 20 s in a test limited to 5 s fails with the wait's own message, not Mocha's", async function () {
    this.timeout(5_000);
    const began = Date.now();
    const failed = await until("a thing that never comes", () => false, 20_000).then(
      () => null,
      (e: Error) => e,
    );
    assert.ok(failed, "the wait did not fail");
    assert.match(failed.message, /^timed out waiting for a thing that never comes \(cut to \d+ s by the test's limit; the wait allows \d+ s\)$/);
    assert.ok(Date.now() - began < 5_000, `the wait took ${Date.now() - began} ms: Mocha's limit would have struck first`);
  });

  test("the same for the async wait", async function () {
    this.timeout(5_000);
    const failed = await waitFor("an answer that never comes", async () => false, 20_000).then(
      () => null,
      (e: Error) => e,
    );
    assert.match(failed?.message ?? "", /^timed out waiting for an answer that never comes \(cut to \d+ s by the test's limit; the wait allows \d+ s\)$/);
  });

  test("a wait that ends by its own deadline says nothing of a limit", async function () {
    this.timeout(30_000);
    const over = patience("a short wait", 1);
    assert.strictEqual(over(), null);
    await new Promise((resolve) => setTimeout(resolve, 20));
    // 1 ms scaled by the slowdown is far under the 28 s the limit leaves: the wait's own deadline is the one that ended it
    assert.strictEqual(over(), "timed out waiting for a short wait");
  });
});
