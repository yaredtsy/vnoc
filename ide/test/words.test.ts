import assert from "node:assert/strict";
import { test } from "node:test";

import { noticeText } from "../shell/words.ts";

test("a folder that is not trusted is said in the shell's own words; a core that stays down in the core's", () => {
  const cores = "this folder is not trusted, and reading what code calls here runs programs the folder can choose: trust it in Manage Workspace Trust";
  assert.equal(noticeText("untrusted", cores), "This needs programs that the folder can choose, such as Rust build scripts. Trust it only if you trust its code.");
  assert.equal(noticeText("coreStopped", "it stopped 5 times"), "it stopped 5 times");
});
