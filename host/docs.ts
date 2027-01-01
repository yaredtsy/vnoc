import * as path from "path";

import { docFormat } from "@vnoc/shared/docFormat.ts";

import type { Dialogs, Files, Pages, Show } from "./editor.ts";

// What the doc panel needs from the editor: the text of a doc (with the unsaved typing, where there is an editor), opening a doc or a
// link, and a push of the new text when a doc changes. The panel never reads files and never writes; every path it sends is checked here.

/** Typing is sent to the panel at most this often. */
const PUSH_DEBOUNCE_MS = 150;

export class Docs {
  private readonly timers = new Map<string, NodeJS.Timeout>();
  /** the docs a page was given the text of */
  private readonly given = new Set<string>();
  private readonly gitRoot: () => string | undefined;
  private readonly files: Pick<Files, "text" | "missing">;
  private readonly show: Show;
  private readonly emit: Pages["emit"];
  private readonly say: Dialogs["say"];

  /** `gitRoot` is where `.vnoc/` is; `emit` sends an event to every open V-NOC page. */
  constructor(gitRoot: () => string | undefined, files: Pick<Files, "text" | "missing">, show: Show, emit: Pages["emit"], say: Dialogs["say"]) {
    this.gitRoot = gitRoot;
    this.files = files;
    this.show = show;
    this.emit = emit;
    this.say = say;
  }

  /** A doc is a `.md` or a `.html` file inside `<git root>/.vnoc/nodes/`. The webview names files, so nothing else is ever read for it. */
  private check(file: string): string {
    const nodes = path.join(this.gitRoot() ?? "\0", ".vnoc", "nodes") + path.sep;
    const resolved = path.resolve(file);
    if (!resolved.startsWith(nodes) || docFormat(resolved) === null) throw new Error(`${file} is not a V-NOC doc (.md or .html in .vnoc/nodes/)`);
    return resolved;
  }

  /** The path of a doc, checked: inside `<git root>/.vnoc/nodes/` and a `.md` or `.html`, else an error. Editing a doc (§8) goes through this too. */
  resolve(file: string): string {
    return this.check(file);
  }

  async text(file: string): Promise<string> {
    const doc = this.check(file);
    this.given.add(doc);
    return this.files.text(doc);
  }

  /** "Edit": a normal editor tab beside the canvas. The panel is its live preview. */
  async open(file: string): Promise<void> {
    const doc = this.check(file);
    if (await this.files.missing(doc)) return void this.say("warn", `${path.basename(doc)} is not there any more.`);
    await this.show.file(doc, { beside: true });
  }

  /** A link in a doc: `http(s)` opens in the browser, a relative link opens that file (inside the repository). */
  async openLink(href: string, from: string): Promise<void> {
    if (/^https?:\/\//i.test(href)) {
      await this.show.url(href);
      return;
    }
    const root = this.gitRoot();
    const target = path.resolve(path.dirname(this.check(from)), decodeURIComponent(href.split("#")[0]));
    if (!root || !target.startsWith(root + path.sep)) throw new Error(`${href} points outside the repository`);
    await this.show.file(target);
  }

  /** Sends the new text of a doc to the panel (collected for a moment: typing makes a burst of changes). */
  changed(file: string): void {
    let doc: string;
    try {
      doc = this.check(file);
    } catch {
      return; // not a V-NOC doc
    }
    clearTimeout(this.timers.get(doc));
    this.timers.set(
      doc,
      setTimeout(() => {
        this.timers.delete(doc);
        this.text(doc).then((text) => this.emit("docText", { path: doc, text }), () => {});
      }, PUSH_DEBOUNCE_MS),
    );
  }

  /** Any of them may have changed unseen: the text of each doc that a page was given is sent again. */
  reread(): void {
    this.given.forEach((doc) => this.changed(doc));
  }

  /** The window is going: what waits to be sent is dropped. */
  dispose(): void {
    this.timers.forEach(clearTimeout);
  }
}
