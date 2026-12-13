import * as vscode from "vscode";

// The editor tab of a task's plan (docs/29-tasks/build/05 TK24a, `build/01` §6): a document `vnoc-task:/<id>/plan.md`, markdown, that the core's `plan.md` is read into and that saving writes back through
// the core (`edit --body-file`, by you: it writes the text and its log record). A file system and not a content provider because a content provider's document cannot be saved. It decides nothing:
// what it reads and writes are `TaskActions.readPlan` and `savePlan`, the core's words.

export const TASK_SCHEME = "vnoc-task";

/** The address of a task's plan. */
export const planUri = (id: string): vscode.Uri => vscode.Uri.from({ scheme: TASK_SCHEME, path: `/${id}/plan.md` });

/** The task a plan address is of. */
const idOf = (uri: vscode.Uri): string => uri.path.split("/")[1] ?? "";

export class TaskPlanFiles implements vscode.FileSystemProvider {
  private readonly changed = new vscode.EventEmitter<vscode.FileChangeEvent[]>();
  readonly onDidChangeFile = this.changed.event;
  /** when each plan was last saved here: VS Code compares it with the one it saw, to tell a save over a newer file */
  private readonly saved = new Map<string, number>();
  private readonly plans: { read(id: string): Promise<string>; save(id: string, text: string): Promise<void> };

  constructor(plans: { read(id: string): Promise<string>; save(id: string, text: string): Promise<void> }) {
    this.plans = plans;
  }

  watch(): vscode.Disposable {
    return new vscode.Disposable(() => {});
  }

  async stat(uri: vscode.Uri): Promise<vscode.FileStat> {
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
    return Buffer.from(await this.plans.read(idOf(uri)), "utf8");
  }

  async writeFile(uri: vscode.Uri, content: Uint8Array): Promise<void> {
    const id = idOf(uri);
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
