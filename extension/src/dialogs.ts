import * as vscode from "vscode";

import type { Dialogs, PickItem } from "@vnoc/host/editor.ts";

// A list to pick from and a box to type in (`host/editor.ts`), as VS Code has them. Both stay open when the focus goes elsewhere: from the ⋯ of a page the menu gives the focus back to the page
// a moment after they open, and one that closed with the focus would be gone at once.

export const pick: Dialogs["pick"] = async <T extends PickItem>(items: T[], options: Parameters<Dialogs["pick"]>[1]) => {
  const rows = items.map((item) => ({
    item: item as T,
    label: item.label,
    description: item.description,
    detail: item.detail,
    picked: item.picked,
    ...(item.icon ? { iconPath: new vscode.ThemeIcon(item.icon) } : {}),
    ...(item.heading ? { kind: vscode.QuickPickItemKind.Separator } : {}),
  }));
  const picked = await vscode.window.showQuickPick(rows, {
    title: options.title,
    placeHolder: options.placeholder,
    matchOnDescription: options.match?.includes("description") ?? false,
    matchOnDetail: options.match?.includes("detail") ?? false,
    ignoreFocusOut: true,
    onDidSelectItem: (row) => options.onActive?.((row as (typeof rows)[number]).item),
  });
  return picked?.item;
};

export const input: Dialogs["input"] = (options) =>
  new Promise((resolve) => {
    const box = vscode.window.createInputBox();
    let choice = 0;
    /** the person has typed, or pressed Enter: from then on a problem is said */
    let touched = false;
    let shown = "";
    const show = (text: string) => {
      const words = options.words(text, choice);
      if (touched) box.validationMessage = words.problem;
      const now = JSON.stringify([words.title, words.prompt, words.button]);
      if (now === shown) return; // the box already says it: typing does not redraw the button
      shown = now;
      box.title = words.title;
      box.prompt = words.prompt;
      box.buttons = words.button ? [{ iconPath: new vscode.ThemeIcon(words.button.icon), tooltip: words.button.tooltip }] : [];
    };
    show(options.value);
    box.value = options.value;
    box.ignoreFocusOut = true;
    let answered = false;
    const finish = (answer: { value: string; choice: number } | undefined) => {
      if (answered) return;
      answered = true;
      resolve(answer);
      box.dispose();
    };
    box.onDidTriggerButton(() => {
      choice++;
      show(box.value);
    });
    box.onDidChangeValue((text) => {
      touched = true;
      show(text);
    });
    box.onDidAccept(() => {
      const { problem } = options.words(box.value, choice);
      if (problem === undefined) return finish({ value: box.value, choice });
      touched = true;
      box.validationMessage = problem;
    });
    box.onDidHide(() => finish(undefined));
    box.show();
  });
