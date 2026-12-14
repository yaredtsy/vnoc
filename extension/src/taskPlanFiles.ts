import * as vscode from "vscode";

// The editor tab of a task's plan (docs/29-tasks/build/05 TK24a, `build/01` §6): a document `vnoc-task:/<id>/plan.md`, markdown, that the core's `plan.md` is read into and that saving writes back through
// the core (`edit --body-file`, by you: it writes the text and its log record). The task's own rules are the same, `vnoc-task:/<id>/rules.md`, saved through `edit --rules-file` (TK38b). A file system and not a content provider because a content provider's document cannot be saved. It decides nothing:
// what it reads and writes are `TaskActions.readPlan` and `savePlan`, the core's words.

export const TASK_SCHEME = "vnoc-task";

/** The address of a task's plan. */
export const planUri = (id: string): vscode.Uri => vscode.Uri.from({ scheme: TASK_SCHEME, path: `/${id}/plan.md` });

/** The address of a task's own rules: the same kind of tab, saved through the core's `edit --rules-file`. */
export const rulesUri = (id: string): vscode.Uri => vscode.Uri.from({ scheme: TASK_SCHEME, path: `/${id}/rules.md` });

/** The address of the brief the agent reads (`vnoc task show <id>`'s text), in a read-only tab (docs/29-tasks/build/05 TK38, `screens/02` §6: *As the agent reads it*). */
export const briefUri = (id: string): vscode.Uri => vscode.Uri.from({ scheme: TASK_SCHEME, path: `/${id}/brief.txt` });

/** Whether an address is the agent's brief and not a plan. */
const isBrief = (uri: vscode.Uri): boolean => uri.path.endsWith("/brief.txt");

/** Whether an address is a task's rules. */
const isRules = (uri: vscode.Uri): boolean => uri.path.endsWith("/rules.md");

/** The task a plan address is of. */
const idOf = (uri: vscode.Uri): string => uri.path.split("/")[1] ?? "";

/** What the file system reads and writes: a task's plan (and its save), and the text of the agent's brief, all the core's. */
export interface TaskTexts {
  read(id: string): Promise<string>;
  save(id: string, text: string): Promise<void>;
  brief(id: string): Promise<string>;
  readRules(id: string): Promise<string>;
  saveRules(id: string, text: string): Promise<void>;
}

export class TaskPlanFiles implements vscode.FileSystemProvider {
  private readonly changed = new vscode.EventEmitter<vscode.FileChangeEvent[]>();
  readonly onDidChangeFile = this.changed.event;
  /** when each plan was last saved here: VS Code compares it with the one it saw, to tell a save over a newer file */
  private readonly saved = new Map<string, number>();
  private readonly plans: TaskTexts;

  constructor(plans: TaskTexts) {
    this.plans = plans;
  }

  /** The brief is opened again: what is open is read again, so that it is what the core says now and not what it said when the tab was first opened. */
  refreshBrief(id: string): void {
    this.changed.fire([{ type: vscode.FileChangeType.Changed, uri: briefUri(id) }]);
  }

  watch(): vscode.Disposable {
    return new vscode.Disposable(() => {});
  }

  async stat(uri: vscode.Uri): Promise<vscode.FileStat> {
    if (isBrief(uri)) {
      const text = await this.plans.brief(idOf(uri));
      // read-only: VS Code opens it with no cursor to type with, and a save is refused
      return { type: vscode.FileType.File, ctime: 0, mtime: Date.now(), size: Buffer.byteLength(text), permissions: vscode.FilePermission.Readonly };
    }
    if (isRules(uri)) {
      const text = await this.plans.readRules(idOf(uri));
      return { type: vscode.FileType.File, ctime: 0, mtime: this.saved.get(`${idOf(uri)}/rules`) ?? 0, size: Buffer.byteLength(text) };
    }
    if (!uri.path.endsWith("/plan.md")) return { type: vscode.FileType.Directory, ctime: 0, mtime: 0, size: 0 };
    const text = await this.plans.read(idOf(uri));
    return { type: vscode.FileType.File, ctime: 0, mtime: this.saved.get(idOf(uri)) ?? 0, size: Buffer.byteLength(text) };
  }

  readDirectory(): [string, vscode.FileType][] {
    return [];
  }

  createDirectory(): void {
    throw vscode.FileSystemError.NoPermissions("a plan is one file");
  }

  async readFile(uri: vscode.Uri): Promise<Uint8Array> {
    const text = isBrief(uri) ? this.plans.brief(idOf(uri)) : isRules(uri) ? this.plans.readRules(idOf(uri)) : this.plans.read(idOf(uri));
    return Buffer.from(await text, "utf8");
  }

  async writeFile(uri: vscode.Uri, content: Uint8Array): Promise<void> {
    if (isBrief(uri)) throw vscode.FileSystemError.NoPermissions("the agent's brief is read, not written: change the task");
    const id = idOf(uri);
    if (isRules(uri)) {
      await this.plans.saveRules(id, Buffer.from(content).toString("utf8"));
      this.saved.set(`${id}/rules`, Date.now());
      return;
    }
    await this.plans.save(id, Buffer.from(content).toString("utf8"));
    this.saved.set(id, Date.now());
  }

  delete(): void {
    throw vscode.FileSystemError.NoPermissions("a plan is not deleted here");
  }

  rename(): void {
    throw vscode.FileSystemError.NoPermissions("a plan is not renamed here");
  }
}
