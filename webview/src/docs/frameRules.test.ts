import assert from "node:assert/strict";
import { test } from "node:test";

import { afterLoad, mayLink, mayPutBack } from "./frameRules.ts";

test("a load is the panel's own while one was asked for, and the count starts again with each new document", () => {
  assert.deepEqual(afterLoad(1), { own: true, expected: 0 });
  assert.deepEqual(afterLoad(2), { own: true, expected: 1 });
  assert.deepEqual(afterLoad(0), { own: false, expected: 0 }); // the page navigated itself
  // a page that navigates away over and over: each time it is put back (one more load asked for), the extra load is the page's, and the count never drifts
  let expected = 1; // the panel filled the frame
  const seen: boolean[] = [];
  for (let cycle = 0; cycle < 4; cycle++) {
    const loaded = afterLoad(expected); // the page's document loads
    expected = loaded.expected;
    seen.push(loaded.own);
    const away = afterLoad(expected); // it sends the frame away: an error page loads
    expected = away.expected;
    seen.push(away.own);
    if (!away.own) expected = 1; // put back
  }
  assert.deepEqual(seen, [true, false, true, false, true, false, true, false]);
  // and the next document starts clean, whatever the last one left
  assert.equal(afterLoad(1).own, true);
});

test("a page is put back three times in a second, then not", () => {
  assert.equal(mayPutBack([], 10_000), true);
  assert.equal(mayPutBack([9_900, 9_950], 10_000), true);
  assert.equal(mayPutBack([9_800, 9_900, 9_950], 10_000), false);
  // the ones older than a second do not count
  assert.equal(mayPutBack([8_000, 8_500, 8_900, 9_950], 10_000), true);
  assert.equal(mayPutBack([9_001, 9_500, 9_999], 10_000), false);
});

test("a link is taken once a second", () => {
  assert.equal(mayLink(0, 5_000), true);
  assert.equal(mayLink(5_000, 5_999), false);
  assert.equal(mayLink(5_000, 6_000), true);
});
