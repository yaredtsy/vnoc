import * as vscode from "vscode";

import type { Core } from "@vnoc/host/core.ts";
import type { Dialogs } from "@vnoc/host/editor.ts";
import { MENU_NAMES } from "@vnoc/host/menu.ts";
import { saying } from "@vnoc/host/saying.ts";
import type { SessionStore } from "@vnoc/host/session.ts";
import type { VnocWindow } from "@vnoc/host/window.ts";
import { Arguments } from "./arguments";
import type { Surfaces } from "./surfaces";
import type { CliSetup } from "./cliSetup";
import { emptyTrash } from "./trash";
import { absolute } from "./files";

// The `vnoc.*` commands. Those a menu shares with the browser are the window's table (`host/menu.ts`), registered here with VS Code's argument turned into a page's (`arguments.ts`); the rest
// need VS Code. The commands never keep state of their own.

export class Commands {
  private readonly args: Arguments;

  constructor(
    private readonly core: Core,
    private readonly store: SessionStore,
    private readonly panels: Surfaces,
    /** the command in PATH, the coding agents, and the offer made after a first attach (07 §3) */
    private readonly cli: CliSetup,
    /** shows the V-NOC output channel */
    private readonly showLog: () => void,
    /** what a page asks for too: the window's (`host/commands/`) */
    private readonly shared: VnocWindow["commands"],
    private readonly menu: VnocWindow["menu"],
    /** where what goes wrong is said */
    private readonly dialogs: Pick<Dialogs, "say">,
  ) {
    this.args = new Arguments(core, store);
  }

  /** Registers every command, and the cursor follower. */
  register(): vscode.Disposable[] {
    const on = (name: string, run: (arg: unknown, selected?: unknown) => unknown) => vscode.commands.registerCommand(name, saying(this.dialogs, run));
    return [
      // what the menus of the pages and of Needs Attention do: the window's table
      ...MENU_NAMES.map((name) =>
        on(name, async (arg, selected) => {
          const { argument, how } = await this.args.of(name, arg, selected);
          const done = await this.menu[name](argument, how);
          // an unpinned docs tab shows the cursor node: make sure the session has it, also when no cursor has moved since the window opened
          if (name === "vnoc.showDocs") this.args.syncCursor();
          return done;
        }),
      ),
      // Open Canvas takes no node: it brings the canvas up as it was (the title button, the palette). With a node it is Open in Canvas
      on("vnoc.openCanvas", () => void this.panels.showCanvas()),
      on("vnoc.focusJump", (depth) => this.store.dispatch({ type: "focusJump", depth: Number(depth) })),
      on("vnoc.showLog", () => this.showLog()),
      on("vnoc.revealInExplorer", async (arg, selected) => {
        await vscode.commands.executeCommand("revealInExplorer", absolute((await this.args.nodeFor(arg, selected)).path));
      }),
      on("vnoc.openTour", (arg) => this.shared.openTour(arg)),
      on("vnoc.emptyTrash", () => emptyTrash(this.core, this.core.missing.length)),
      // the command line (07 §3): the palette only. Each answers what it did, for the window suite; `setUpAgents` takes `{ agents, confirm: true }` to skip its two questions
      on("vnoc.installCli", () => this.cli.installCli()),
      on("vnoc.uninstallCli", () => this.cli.uninstallCli()),
      on("vnoc.setUpAgents", (arg) => this.cli.setUpAgents(arg)),
      this.args.followCursor(),
    ];
  }

  syncCursor(): void {
    this.args.syncCursor();
  }
}
