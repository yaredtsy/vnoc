import * as vscode from "vscode";

import { type Attention, type AttentionRow, drawRow } from "@vnoc/host/attention.ts";

// NEEDS ATTENTION, under STRUCTURE: VS Code's tree view over the window's rows (`host/attention.ts`), which say what is there and what a click does.

export class AttentionView implements vscode.TreeDataProvider<AttentionRow> {
  private readonly changed = new vscode.EventEmitter<void>();
  readonly onDidChangeTreeData = this.changed.event;

  private readonly rows: Attention;

  constructor(rows: Attention) {
    this.rows = rows;
    rows.onChange(() => this.changed.fire());
  }

  getChildren(row?: AttentionRow): AttentionRow[] {
    return this.rows.children(row);
  }

  getTreeItem(row: AttentionRow): vscode.TreeItem {
    const drawn = drawRow(row);
    const item = new vscode.TreeItem(drawn.label, drawn.group ? vscode.TreeItemCollapsibleState.Expanded : vscode.TreeItemCollapsibleState.None);
    item.id = drawn.id;
    item.description = drawn.description;
    if (drawn.icon) item.iconPath = new vscode.ThemeIcon(drawn.icon);
    item.tooltip = drawn.tooltip;
    item.contextValue = drawn.context;
    if (drawn.open) item.command = { ...drawn.open, arguments: [row] };
    return item;
  }
}
