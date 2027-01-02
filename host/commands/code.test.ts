import assert from "node:assert/strict";
import * as path from "node:path";
import { test } from "node:test";

import { ROOT, open } from "../pretend.ts";

// Which written files are said to the pages, so that what shows code of one reads it again.

test("a written file is said to the pages when its code was given to one, and any file when no name is known", async (t) => {
  const w = open(t);
  const app = path.join(ROOT, "app.py");
  const deep = path.join(ROOT, "src", "deep.py");
  for (const file of [app, deep]) w.documents.set(file, { content: "x = 1\n", version: 1, dirty: false });
  await w.vnoc.handlers.code({ path: "app.py", range: null });
  await w.vnoc.handlers.code({ path: "src/deep.py", range: null });

  w.vnoc.commands.written([path.join(ROOT, "other.py"), deep]);
  assert.deepEqual(w.sent("codeChanged"), [{ path: "src/deep.py" }]);

  // no name: the folder was lost, or more changed than could be listed
  w.vnoc.commands.written([]);
  assert.deepEqual(w.sent("codeChanged").slice(1), [{ path: "app.py" }, { path: "src/deep.py" }]);
});
