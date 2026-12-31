import * as fs from "fs";
import * as path from "path";
import * as vscode from "vscode";
import { CloseAction, type ErrorHandler, LanguageClient, State, TransportKind } from "vscode-languageclient/node";

import { chooseBinary, chooseDrivers } from "@vnoc/shared/binaryChoice.ts";
import type { CoreLink, CoreNotifications } from "@vnoc/host/core.ts";

// VS Code's line to the core: this extension starts the process (vscode-languageclient is only a very good JSON-RPC-over-stdio client here, we use
// its custom-request API and none of the language features). What comes over the line is `host/core.ts`'s.

/**
 * A binary path: the setting if set; from source (F5 or the window suite) the build folder of this repository (`extension/` sits next to `target/` and
 * `drivers/`) and nothing else; installed, `<extension>/bin/`. From source it never falls back to `bin/`: that may hold a copy from an old packaging run,
 * and running it fails with a message about the wrong thing. In Restricted Mode VS Code hands us the default instead of a workspace value
 * (`restrictedConfigurations` in package.json), so a cloned repo cannot choose which program we run.
 */
function binary(ctx: vscode.ExtensionContext, setting: string, name: string, devPath: string[], label: string, buildHint: string): string {
  const exe = process.platform === "win32" ? `${name}.exe` : name;
  const chosen = chooseBinary({
    configured: vscode.workspace.getConfiguration("vnoc").get<string>(setting),
    // the window test suite runs in Test mode: it must use the build folder too, or it would test a stale `bin/`
    developing: ctx.extensionMode !== vscode.ExtensionMode.Production,
    fromSource: path.join(ctx.extensionPath, "..", ...devPath.slice(0, -1), exe),
    packaged: path.join(ctx.extensionPath, "bin", exe),
    exists: fs.existsSync,
    buildHint,
    label,
  });
  if ("error" in chosen) throw new Error(chosen.error);
  return chosen.path;
}

/**
 * The driver paths: `vnoc.drivers`, else `vnoc.driver.path` (deprecated: a list of one); else, from source, every driver built in `drivers/<language>/target/debug`
 * and, installed, every driver in `bin/`. The same restricted-mode rule as `binary()`: the settings are the default's in an untrusted workspace.
 */
function driverPaths(ctx: vscode.ExtensionContext): string[] {
  const settings = vscode.workspace.getConfiguration("vnoc");
  const listed = (settings.get<string[]>("drivers") ?? []).filter((p) => p);
  const single = settings.get<string>("driver.path");
  const chosen = chooseDrivers({
    configured: listed.length > 0 ? listed : single ? [single] : [],
    developing: ctx.extensionMode !== vscode.ExtensionMode.Production,
    driversDir: path.join(ctx.extensionPath, "..", "drivers"),
    binDir: path.join(ctx.extensionPath, "bin"),
    windows: process.platform === "win32",
    list: (dir) => {
      try {
        return fs.readdirSync(dir);
      } catch {
        return [];
      }
    },
  });
  if ("error" in chosen) throw new Error(chosen.error);
  return chosen.paths;
}

export class LanguageClientLink implements CoreLink {
  private client: LanguageClient | undefined;
  private started: Promise<void> | undefined;
  private readonly notifications: [string, (params: unknown) => void][] = [];
  private running: () => void = () => {};
  private stopped: (reason: string) => void = () => {};

  /** The core and the drivers this extension runs (`binary()`'s and `driverPaths()`'s choice), once started: the command line is made from the same files (07 §3). */
  binaryPath: string | undefined;
  driverPaths: string[] = [];

  constructor(
    private readonly ctx: vscode.ExtensionContext,
    private readonly output: vscode.OutputChannel,
  ) {}

  start(): Promise<void> {
    return (this.started = this.connect());
  }

  private async connect(): Promise<void> {
    const folder = vscode.workspace.workspaceFolders?.[0];
    const core = binary(this.ctx, "server.path", "vnoc", ["target", "debug", "vnoc"], "The V-NOC core", "build it: `cargo build -p vnoc`");
    const drivers = driverPaths(this.ctx).map((p) => path.resolve(p));
    this.binaryPath = path.resolve(core);
    this.driverPaths = drivers;
    // the client's own handler decides when to restart; when it gives up, the user hears it once, from us, with buttons (its own message is only logged)
    let defaults: ErrorHandler | undefined;
    const errorHandler: ErrorHandler = {
      error: (error, message, count) => defaults!.error(error, message, count),
      closed: async () => {
        const result = await defaults!.closed();
        if (result.action !== CloseAction.DoNotRestart) return result;
        this.stopped(result.message ?? "the core closed the connection.");
        return { ...result, handled: true };
      },
    };
    this.client = new LanguageClient(
      "vnoc",
      "V-NOC core",
      { command: core, transport: TransportKind.stdio },
      // not a language server: no document selector. The drivers' paths, the opened folder and whether it is trusted travel to the core in `initializationOptions`:
      // a function, which the client calls at every `initialize`, so a core started again after trust was granted hears of it (an object is copied once, here)
      { documentSelector: [], outputChannel: this.output, errorHandler, initializationOptions: () => ({ drivers, root: folder?.uri.fsPath, trusted: vscode.workspace.isTrusted }) },
    );
    defaults = this.client.createDefaultErrorHandler();
    this.client.onDidChangeState(({ newState }) => {
      if (newState === State.Running) this.running();
    });
    for (const [method, run] of this.notifications) this.client.onNotification(method, run);
    await this.client.start();
    this.output.appendLine(`core started: ${core}\ndrivers: ${drivers.join(path.delimiter)}`);
  }

  async request<T>(method: string, params?: object, signal?: AbortSignal): Promise<T> {
    await this.started;
    // aborting sends `$/cancelRequest` for this request, and the core stops the work under it
    const source = signal && new vscode.CancellationTokenSource();
    const cancel = () => source!.cancel();
    if (signal?.aborted) cancel();
    signal?.addEventListener("abort", cancel);
    try {
      const token = source?.token;
      // no params is no params: `sendRequest(method, undefined)` goes out as `[null]`, which the core cannot read as "no parameters" (`vnoc/tours`, `vnoc/tourCounts`)
      if (params === undefined) return await (token ? this.client!.sendRequest<T>(method, token) : this.client!.sendRequest<T>(method));
      return await (token ? this.client!.sendRequest<T>(method, params, token) : this.client!.sendRequest<T>(method, params));
    } finally {
      signal?.removeEventListener("abort", cancel);
      source?.dispose();
    }
  }

  async notify(method: string, params?: object): Promise<void> {
    await this.started;
    await this.client?.sendNotification(method, params);
  }

  on<M extends keyof CoreNotifications>(method: M, run: (params: CoreNotifications[M]) => void): void {
    this.notifications.push([method, run as (params: unknown) => void]);
  }

  onRunning(run: () => void): void {
    this.running = run;
  }

  onStopped(run: (reason: string) => void): void {
    this.stopped = run;
  }

  version(): string | undefined {
    return this.client?.state === State.Running ? this.client.initializeResult?.serverInfo?.version : undefined;
  }

  canRestart(): boolean {
    return this.client !== undefined;
  }

  async restart(): Promise<void> {
    await this.client?.restart();
  }

  /** The folder has just been trusted: the core hears it at `initialize`, so it starts again. A core that could not start stays stopped. */
  async trustGranted(): Promise<void> {
    await this.started;
    await this.restart();
  }

  async stop(): Promise<void> {
    await this.client?.stop();
  }
}
