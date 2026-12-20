import * as vscode from "vscode";

// The editor tab of one of a task's documents (docs/29-tasks/build/05 TK24a, `build/06` FR7): a file `vnoc-task:/<id>/documents/<name>`, any name (`plan.md`, `spec.md`, `notes.md`), whose text is read from the
// core's panel and that saving writes back through the core (`edit --doc <name> --file`, by you: it writes the text and its log record). A file system and not a content provider because a content provider's document
// cannot be saved. It decides nothing: what it reads and writes are `TaskActions.readDoc` and `saveDoc`, the core's words. The agent's brief is the one other file, read-only.

export const TASK_SCHEME = "vnoc-task";

/** The address of one of a task's own documents: a file of its folder. */
export const docUri = (id: string, name: string): vscode.Uri => vscode.Uri.from({ scheme: TASK_SCHEME, path: `/${id}/documents/${name}` });

/** The address of the brief the agent reads (`vnoc task show <id>`'s text), in a read-only tab (docs/29-tasks/build/05 TK38, `screens/02` §6: *As the agent reads it*). */
export const briefUri = (id: string): vscode.Uri => vscode.Uri.from({ scheme: TASK_SCHEME, path: `/${id}/brief.txt` });

/** Whether an address is the agent's brief and not a document. */
const isBrief = (uri: vscode.Uri): boolean => /^\/[^/]+\/brief\.txt$/.test(uri.path);

/** The task and the file name of a document's address; none for any other address. */
const docOf = (uri: vscode.Uri): { id: string; name: string } | null => {
  const m = /^\/([^/]+)\/documents\/(.+)$/.exec(uri.path);
  return m ? { id: m[1], name: m[2] } : null;
};

/** The task an address is of. */
const idOf = (uri: vscode.Uri): string => uri.path.split("/")[1] ?? "";

/** What the file system reads and writes: a task's documents (and their saves), and the text of the agent's brief, all the core's. */
export interface TaskTexts {
  read(id: string, name: string): Promise<string>;
  save(id: string, name: string, text: string): Promise<void>;
  brief(id: string): Promise<string>;
}

export class TaskPlanFiles implements vscode.FileSystemProvider {
  private readonly changed = new vscode.EventEmitter<vscode.FileChangeEvent[]>();
  readonly onDidChangeFile = this.changed.event;
  /** when each document was last saved here: VS Code compares it with the one it saw, to tell a save over a newer file */
  private readonly saved = new Map<string, number>();
  private readonly texts: TaskTexts;

  constructor(texts: TaskTexts) {
    this.texts = texts;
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
      const text = await this.texts.brief(idOf(uri));
      // read-only: VS Code opens it with no cursor to type with, and a save is refused
      return { type: vscode.FileType.File, ctime: 0, mtime: Date.now(), size: Buffer.byteLength(text), permissions: vscode.FilePermission.Readonly };
    }
    const doc = docOf(uri);
    if (doc === null) return { type: vscode.FileType.Directory, ctime: 0, mtime: 0, size: 0 };
    const text = await this.texts.read(doc.id, doc.name);
    return { type: vscode.FileType.File, ctime: 0, mtime: this.saved.get(`${doc.id}/${doc.name}`) ?? 0, size: Buffer.byteLength(text) };
  }

  readDirectory(): [string, vscode.FileType][] {
    return [];
  }

  createDirectory(): void {
    throw vscode.FileSystemError.NoPermissions("a document is one file");
  }

  async readFile(uri: vscode.Uri): Promise<Uint8Array> {
    const doc = docOf(uri);
    const text = isBrief(uri) || doc === null ? this.texts.brief(idOf(uri)) : this.texts.read(doc.id, doc.name);
    return Buffer.from(await text, "utf8");
  }

  async writeFile(uri: vscode.Uri, content: Uint8Array): Promise<void> {
    const doc = docOf(uri);
    if (isBrief(uri) || doc === null) throw vscode.FileSystemError.NoPermissions("the agent's brief is read, not written: change the task");
    await this.texts.save(doc.id, doc.name, Buffer.from(content).toString("utf8"));
    this.saved.set(`${doc.id}/${doc.name}`, Date.now());
  }

  delete(): void {
    throw vscode.FileSystemError.NoPermissions("a document is not deleted here");
  }

  rename(): void {
    throw vscode.FileSystemError.NoPermissions("a document is not renamed here");
  }
}
