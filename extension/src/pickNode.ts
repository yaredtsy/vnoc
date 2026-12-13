import * as vscode from "vscode";

import type { SearchResult } from "@vnoc/shared/messages";

// *Add a leaf* asks for the node it writes (docs/29-tasks/build/01 §6, TK24a): picked from the code's nodes, searched by name. The search is the core's (`vnoc/search`, the sidebar's box): this file
// only shows what it found, and gives the address of the node picked (the tree's id: `path::name`, or a path).

export function pickNode(core: { request(method: "vnoc/search", params: object): Promise<unknown> }, options: { title: string; prompt: string }): Promise<string | undefined> {
  const quick = vscode.window.createQuickPick<vscode.QuickPickItem & { address: string }>();
  quick.title = options.title;
  quick.placeholder = options.prompt;
  quick.ignoreFocusOut = true;
  quick.matchOnDescription = true;
  let asked = 0;
  quick.onDidChangeValue(async (query) => {
    const mine = ++asked;
    if (query.trim() === "") {
      quick.items = [];
      return;
    }
    quick.busy = true;
    try {
      const found = (await core.request("vnoc/search", { query, nodes: 50 })) as SearchResult;
      if (mine === asked) quick.items = found.nodes.map((n) => ({ label: n.name, description: n.path, detail: n.kind, address: n.id, alwaysShow: true }));
    } catch {
      // the core is starting again: the next key asks again
    } finally {
      if (mine === asked) quick.busy = false;
    }
  });
  return new Promise((resolve) => {
    quick.onDidAccept(() => {
      resolve(quick.selectedItems[0]?.address);
      quick.hide();
    });
    quick.onDidHide(() => {
      resolve(undefined);
      quick.dispose();
    });
    quick.show();
  });
}
