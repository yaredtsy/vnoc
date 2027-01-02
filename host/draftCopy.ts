import { type Copy, DISCARD, PAGES, PANEL_PAGES, SAVE_ALL, type SaveAnswer, busyWith, closeButtons, closeNotice, countingDrafts, countsOnClose, draftNodes, emptyCopy, failedNotice, isEmptyCopy, readCopy, reopenButton, savedAs, settle, sourceOf, startButtons, startNotice, withPage } from "@vnoc/shared/drafts.ts";
import type { Draft, DraftNodes, EditSaveParams, EditSaveResult, Page, PanelPage } from "@vnoc/shared/messages";

import type { Dialogs, Store } from "./editor.ts";

// The host's copy of the drafts of the pages (docs/17-edit-in-canvas.md E6, §7, §8, 9.5c, 9.6): the canvas, the docs tab and the browser's code editor each hold their drafts and feed this copy as they change. A webview
// panel cannot be dirty and cannot veto its own close, so VS Code cannot ask before it closes one: the host acts on the copy only when a page is closed or at start, to ask. Everything it
// decides is `shared/drafts.ts`.

/** The key of the copy in the project's store: a list per page, replaced as a whole each time. */
export const DRAFTS_KEY = "vnoc.drafts";
/** The key of who wrote each page's list last: a page load's own id, or `"host"` for a change made here. It is kept while the list is empty too. */
export const DRAFTS_BY_KEY = "vnoc.draftsBy";

const readBy = (value: unknown): Partial<Record<Page, string>> =>
  Object.fromEntries(PAGES.flatMap((page) => {
    const by = (value as Partial<Record<Page, unknown>> | undefined)?.[page];
    return typeof by === "string" ? [[page, by]] : [];
  }));

/** A notification with buttons: the button pressed, or `undefined` when it was dismissed. A parameter of the copy, so a test can answer it. */
export type Notify = (message: string, ...buttons: string[]) => Promise<string | undefined>;

/** What the copy needs of the rest of the window. */
export interface DraftCopyDeps {
  /** Save on a draft: every row of §6, the question about an ID included */
  save(params: EditSaveParams): Promise<EditSaveResult>;
  /** brings a page up: it asks for its drafts */
  reopen(page: PanelPage): void;
  /** whether a page is open, or a tab of it is waiting to be shown */
  pageOpen(page: PanelPage): boolean;
  /** the nodes with a draft are others than before */
  nodesChanged(nodes: DraftNodes): void;
}

export class DraftCopy {
  private held: Copy;
  /** who wrote each page's list last, so that a page that starts knows whether its own drafts or these are the newer */
  private by: Partial<Record<Page, string>>;
  /** how a notification is shown; a test replaces it */
  private notify: Notify;
  private readonly store: Store;
  private readonly show: Notify;
  private readonly deps: DraftCopyDeps;

  constructor(store: Store, dialogs: Pick<Dialogs, "say">, deps: DraftCopyDeps) {
    this.store = store;
    this.show = (message, ...buttons) => dialogs.say("info", message, buttons);
    this.notify = this.show;
    this.deps = deps;
    this.held = readCopy(store.get(DRAFTS_KEY));
    this.by = readBy(store.get(DRAFTS_BY_KEY));
  }

  /** For a test: how the notifications are shown from now on. No argument: the editor's own dialog. */
  setNotify(notify?: Notify): void {
    this.notify = notify ?? this.show;
  }

  /** One page's drafts. */
  drafts(page: Page): Draft[] {
    return this.held[page];
  }

  /** Every draft of every page (the test suite reads this). */
  get all(): Draft[] {
    return PAGES.flatMap((page) => this.held[page]);
  }

  /** Which nodes each page has a draft of. */
  nodes(): DraftNodes {
    return draftNodes(this.held);
  }

  /** Who wrote this page's list last, or undefined: nobody that said who it was. */
  writtenBy(page: Page): string | undefined {
    return this.by[page];
  }

  /** What a page said (its whole list): that page's list is replaced, the other's is kept. An empty list clears it: the last draft was saved or discarded. `by`: that page's load. */
  replace(page: Page, drafts: unknown, by?: string): void {
    this.wrote(page, by);
    this.set(withPage(this.held, page, readCopy({ [page]: drafts })[page]));
  }

  clear(page: Page): void {
    this.wrote(page, "host");
    this.set(withPage(this.held, page, []));
  }

  private wrote(page: Page, by: string | undefined): void {
    if (this.by[page] === by) return;
    const { [page]: _before, ...rest } = this.by;
    this.by = by === undefined ? rest : { ...rest, [page]: by };
    this.store.set(DRAFTS_BY_KEY, this.by);
  }

  /** Whether `asking` may not edit this doc because the other page has a draft of it (§8). */
  busy(path: string, asking: PanelPage): boolean {
    return busyWith(this.held, path, asking, (page) => this.deps.pageOpen(page));
  }

  private set(next: Copy): void {
    const before = JSON.stringify(this.nodes());
    this.held = next;
    this.store.set(DRAFTS_KEY, isEmptyCopy(next) ? undefined : next);
    const nodes = this.nodes();
    if (JSON.stringify(nodes) !== before) this.deps.nodesChanged(nodes);
  }

  /**
   * A page was closed. Drafts that count: a notification at once, with Save All, Reopen and Discard, naming the page; dismissed or ignored, the copy stays and the drafts come back the next
   * time the page opens. Nothing counts (an Edit nothing was typed into): there is nothing to lose, and an untouched draft would only be stale when the page opens again, so its list goes.
   */
  async onPageClosed(page: PanelPage): Promise<void> {
    const counting = countingDrafts(this.held[page]);
    if (counting.length === 0) return this.clear(page);
    const answer = await this.notify(closeNotice(counting.length, page), ...closeButtons(page));
    if (answer === SAVE_ALL) await this.saveAll([page]);
    else if (answer === reopenButton(page)) this.deps.reopen(page);
    else if (answer === DISCARD) this.clear(page);
  }

  /**
   * The extension started (a window reload or a new window): the pages that have drafts that count and are not open, said in one notification (the canvas, the docs tab, or V-NOC for both);
   * Reopen brings those pages back, Discard clears their lists. Save All is not offered here.
   */
  async atStart(): Promise<void> {
    const pages = PANEL_PAGES.filter((page) => countingDrafts(this.held[page]).length > 0 && !this.deps.pageOpen(page));
    const source = sourceOf(pages);
    if (source === null) return;
    const n = pages.reduce((sum, page) => sum + countingDrafts(this.held[page]).length, 0);
    const answer = await this.notify(startNotice(n, source), ...startButtons(source));
    if (answer === reopenButton(source)) pages.forEach((page) => this.deps.reopen(page));
    else if (answer === DISCARD) pages.forEach((page) => this.clear(page));
  }

  /**
   * Save All: each draft that counts goes through Save, one after the other (two in one file: the first changes the version, so the second takes §6's second row). Saved or written, it leaves
   * the copy; a conflict or a gone function stays in that state, and a save the user cancelled or that failed stays as it was. What stays is said in a second notification, with the reopen button.
   */
  private async saveAll(pages: PanelPage[]): Promise<void> {
    let failed = 0;
    for (const page of pages) {
      const drafts = this.held[page];
      const answers: (SaveAnswer | "error" | undefined)[] = [];
      for (const d of drafts) {
        if (!countsOnClose(d)) {
          answers.push(undefined);
          continue;
        }
        try {
          answers.push(savedAs(await this.deps.save({ ...(d.kind ? { kind: d.kind } : {}), key: d.key, path: d.path, range: d.range, version: d.version, base: d.base, prefix: d.prefix, eol: d.eol, text: d.text })));
        } catch {
          answers.push("error");
        }
      }
      const settled = settle(drafts, answers);
      this.wrote(page, "host");
      this.set(withPage(this.held, page, settled.remaining));
      failed += settled.failed;
    }
    const source = sourceOf(pages)!;
    if (failed > 0 && (await this.notify(failedNotice(failed, source), reopenButton(source))) === reopenButton(source)) pages.forEach((page) => this.deps.reopen(page));
  }
}

export { emptyCopy };
