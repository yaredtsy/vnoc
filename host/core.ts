import type { LanguageInfo, MissingNode, StructureResult, TreeNode } from "@vnoc/shared/messages";
import type { TourCoreNotifications } from "@vnoc/shared/tours.ts";

import type { Editor } from "./editor.ts";
import { Signal } from "./signal.ts";

// The core is a separate process. Each side starts it in its own way and gives the window a line to it (`CoreLink`); this file holds what came over that line
// and decides what it means. The host never starts a driver: the core owns the drivers.

/** What the core says by itself. */
export type CoreNotifications = TourCoreNotifications & { "vnoc/indexChanged": { revision: number } };

/** The line to the core. VS Code's is a LanguageClient, the server's a vscode-jsonrpc connection. */
export interface CoreLink {
  /** called once, after every `on`. Rejects when the core cannot start */
  start(): Promise<void>;
  /** waits for the start. Aborting `signal` cancels the work in the core too */
  request<T>(method: string, params?: object, signal?: AbortSignal): Promise<T>;
  notify(method: string, params?: object): Promise<void>;
  on<M extends keyof CoreNotifications>(method: M, run: (params: CoreNotifications[M]) => void): void;
  /** each time the core runs, the first time too */
  onRunning(run: () => void): void;
  /** it stopped, and the link will not start it again by itself */
  onStopped(run: (reason: string) => void): void;
  /** the core's version while it runs */
  version(): string | undefined;
  /** whether there is anything to restart: not when the programs were not found */
  canRestart(): boolean;
  restart(): Promise<void>;
  stop(): Promise<void>;
}

/** The running core, and the last structure it sent. */
export class Core {
  /** Resolves when the core is running. Everything that talks to it awaits this first (S1: never block the start). */
  readonly ready: Promise<void>;

  /** The last structure the core sent. The editor menus look the node at the cursor up here. */
  tree: TreeNode | undefined;
  /** The Missing nodes of the last structure: "Attach a Missing Doc Here…" lists them. */
  missing: MissingNode[] = [];
  /** The absolute path of the git root. Node ids and the paths in `vnoc/attach` start there. */
  gitRoot: string | undefined;

  /** What the core said about its drivers (`vnoc/languages`), after it was ready and again after each restart; empty until then. */
  languages: LanguageInfo[] = [];
  private readonly languagesSignal = new Signal<LanguageInfo[]>();
  /** Fires when the core has told which languages it reads: the menus and the watcher are made from it. */
  readonly onLanguages = this.languagesSignal.on;

  /**
   * Which run of the core this is: 1 for the first, one more each time it starts again (a crash, or `restart`). A restarted core counts the index
   * revision from the start again, so a revision from one epoch must never be compared with one from another.
   */
  epoch = 0;
  private readonly restartedSignal = new Signal<void>();
  /** Fires when the core is running again after it was running before: everything held that came from the old one is meaningless. */
  readonly onRestarted = this.restartedSignal.on;

  private readonly structureArrived = new Signal<StructureResult>();
  /** Fires, before `loadStructure()` returns, every time a structure arrives: what the session points at may be gone. */
  readonly onStructure = this.structureArrived.on;

  private readonly toursChangedSignal = new Signal<CoreNotifications["vnoc/toursChanged"]>();
  /** Fires when the core says a tour's file changed, appeared or went (`vnoc/toursChanged`): what is shown of tours is asked for again. It is not the index changing. */
  readonly onToursChanged = this.toursChangedSignal.on;
  private readonly tourPlaceSignal = new Signal<CoreNotifications["vnoc/tourPlaceChanged"]>();
  /** Fires when another process moved a tour's place (`vnoc/tourPlaceChanged`, not sent for this window's own `vnoc/tourGo`). */
  readonly onTourPlaceChanged = this.tourPlaceSignal.on;

  /** Whether the user was told, in this run, that the core is not coming back (03 §5): once, not on every retry. */
  private announced = false;

  private readonly link: CoreLink;
  private readonly editor: Pick<Editor, "folder" | "log" | "coreStopped">;

  constructor(
    link: CoreLink,
    editor: Pick<Editor, "folder" | "log" | "coreStopped">,
    /** the core has a new index: ask for the structure again */
    onIndexChanged: (revision: number) => void,
  ) {
    this.link = link;
    this.editor = editor;
    link.on("vnoc/indexChanged", (p) => onIndexChanged(p.revision));
    link.on("vnoc/toursChanged", (p) => this.toursChangedSignal.fire(p));
    link.on("vnoc/tourPlaceChanged", (p) => this.tourPlaceSignal.fire(p));
    link.onRunning(() => {
      this.announced = false;
      this.epoch++;
      if (this.epoch > 1) {
        this.restartedSignal.fire();
        void this.loadLanguages();
      }
    });
    link.onStopped((reason) => this.announceStop(reason));
    this.ready = link.start();
    this.ready.then(
      () => void this.loadLanguages(),
      (e) => {
        editor.log(String(e));
        this.announceStop(String(e.message ?? e));
      },
    );
  }

  /** Asks the core which languages it reads (it answers once the first build has started every driver), and says them in the log, one line each. */
  private async loadLanguages(): Promise<void> {
    try {
      this.languages = await this.request<LanguageInfo[]>("vnoc/languages");
    } catch (e) {
      this.editor.log(`could not ask which languages are read: ${String(e)}`);
      return;
    }
    for (const l of this.languages) {
      const reason = (l.error ?? "").split("\n")[0];
      const skips = (l.skipDirs ?? []).length > 0 ? `, skips ${l.skipDirs!.join(" ")}` : "";
      this.editor.log(l.state === "running" ? `${l.name} ${l.version}: ${l.extensions.map((e) => `.${e}`).join(" ")}${skips}` : `${l.name}: failed: ${reason}`);
    }
    this.languagesSignal.fire(this.languages);
  }

  private announceStop(reason: string): void {
    if (this.announced) return;
    this.announced = true;
    this.editor.coreStopped(reason, this.link.canRestart() ? () => this.restart() : undefined);
  }

  /** The core's own version (from `initialize`), or undefined when it is not running. A bug report carries it: the extension and the core can differ. */
  version(): string | undefined {
    return this.link.version();
  }

  /** `signal`: aborting it cancels the work in the core. */
  request<T>(method: string, params?: object, signal?: AbortSignal): Promise<T> {
    return this.link.request<T>(method, params, signal);
  }

  notify(method: string, params?: object): Promise<void> {
    return this.link.notify(method, params);
  }

  /** The structure of the opened folder; the canvas, the docs tab and the sidebar all read it through here. It waits for the core's first build. */
  async loadStructure(): Promise<StructureResult> {
    if (!this.editor.folder) throw new Error("Open a folder first: V-NOC shows the code of the folder you opened.");
    const structure = await this.request<StructureResult>("vnoc/structure");
    this.tree = structure.root;
    this.gitRoot = structure.git_root;
    this.missing = structure.missing;
    this.structureArrived.fire(structure);
    return structure;
  }

  /** Stops the core and starts it again (the window suite's way back after it broke the core on purpose). */
  restart(): Promise<void> {
    return this.link.restart();
  }

  stop(): Promise<void> {
    return this.link.stop();
  }
}
