import * as vscode from "vscode";

import type { Dialogs, PickItem, PickOptions } from "@vnoc/host/editor.ts";

// A list to pick from and a box to type in (`host/editor.ts`), as VS Code has them. Both stay open when the focus goes elsewhere: from the ⋯ of a page the menu gives the focus back to the page
// a moment after they open, and one that closed with the focus would be gone at once.

export const pick: Dialogs["pick"] = async <T extends PickItem>(items: T[], options: PickOptions<T>) => {
  const rows = items.map((item) => ({
    item: item as T,
    label: item.label,
    description: item.description,
    detail: item.detail,
    picked: item.picked,
    ...(item.icon ? { iconPath: new vscode.ThemeIcon(item.icon) } : {}),
    ...(item.heading ? { kind: vscode.QuickPickItemKind.Separator } : {}),
  }));
  const matchOnDescription = options.match?.includes("description") ?? false;
  const matchOnDetail = options.match?.includes("detail") ?? false;
  if (!options.onActive) {
    return (await vscode.window.showQuickPick(rows, { title: options.title, placeHolder: options.placeholder, matchOnDescription, matchOnDetail, ignoreFocusOut: true }))?.item;
  }
  // a list that shows what each row is about as it is moved through (Go to Call Site) is a box of our own
  const onActive = options.onActive;
  return new Promise<T | undefined>((resolve) => {
    const box = vscode.window.createQuickPick<(typeof rows)[number]>();
    box.title = options.title;
    box.placeholder = options.placeholder;
    box.matchOnDescription = matchOnDescription;
    box.matchOnDetail = matchOnDetail;
    box.ignoreFocusOut = true;
    box.items = rows;
    box.onDidChangeActive(([row]) => row && onActive(row.item));
    box.onDidAccept(() => {
      resolve(box.selectedItems[0]?.item);
      box.hide();
    });
    box.onDidHide(() => {
      resolve(undefined);
      box.dispose();
    });
    box.show();
  });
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
