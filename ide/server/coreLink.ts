import { type ChildProcess, spawn } from "node:child_process";
import { createInterface } from "node:readline";

import { CancellationTokenSource, type MessageConnection, StreamMessageReader, StreamMessageWriter, createMessageConnection } from "vscode-jsonrpc/node.js";

import type { CoreLink, CoreNotifications } from "@vnoc/host/core.ts";

// The server's line to the core: it starts the process and speaks JSON-RPC over its stdin and stdout. It does what VS Code's `LanguageClient` does for the
// extension (`extension/src/coreLink.ts`): the same `initialize`, the same rule for a core that dies, the same way to stop it. What comes over the line is
// `host/core.ts`'s.

/** VS Code's rule: a core that dies is started again, at most this many times within `WITHIN_MS`. */
const RESTARTS = 4;
const WITHIN_MS = 3 * 60_000;
/** A core that has not ended this long after it was asked to is killed. */
const KILL_AFTER_MS = 2000;

export interface ProcessLinkOptions {
  command: string;
  args: string[];
  /** what `initialize` carries: the drivers, the folder, whether it is trusted. Asked at every start */
  initializationOptions(): object;
  log(line: string): void;
  killAfterMs?: number;
}

/**
 * A write that fails rejects nothing. `vscode-jsonrpc` 8.2.0 throws such a failure again where nobody can catch it, which would end the server and every
 * project of it. It is logged by the library, and what was asked fails when the process has ended.
 */
class Writer extends StreamMessageWriter {
  override write(...message: Parameters<StreamMessageWriter["write"]>): Promise<void> {
    return super.write(...message).catch(() => {});
  }
}

/** One core process. */
interface Run {
  child: ChildProcess;
  connection: MessageConnection;
  /** resolves when the process has ended, or could not be started */
  ended: Promise<string>;
  /** `initialize` was answered */
  up: boolean;
  version?: string;
}

export class ProcessLink implements CoreLink {
  private readonly options: ProcessLinkOptions;
  private run: Run | undefined;
  /** the start that is under way or done: what a request waits for */
  private started: Promise<void> = Promise.resolve();
  private stopping = false;
  /** when the core died, the latest ones */
  private deaths: number[] = [];
  private readonly notifications: [string, (params: unknown) => void][] = [];
  private running: () => void = () => {};
  private stopped: (reason: string) => void = () => {};

  constructor(options: ProcessLinkOptions) {
    this.options = options;
  }

  start(): Promise<void> {
    this.stopping = false;
    return (this.started = this.begin());
  }

  async request<T>(method: string, params?: object, signal?: AbortSignal): Promise<T> {
    await this.started;
    const connection = this.live();
    // aborting sends `$/cancelRequest` for this request, and the core stops the work under it
    const source = signal && new CancellationTokenSource();
    const cancel = () => source!.cancel();
    if (signal?.aborted) cancel();
    signal?.addEventListener("abort", cancel);
    try {
      const token = source?.token;
      // no params is no `params` member: `sendRequest(method, undefined)` goes out as `[null]`, which the core cannot read as "no parameters"
      if (params === undefined) return await (token ? connection.sendRequest<T>(method, token) : connection.sendRequest<T>(method));
      return await (token ? connection.sendRequest<T>(method, params, token) : connection.sendRequest<T>(method, params));
    } finally {
      signal?.removeEventListener("abort", cancel);
      source?.dispose();
    }
  }

  async notify(method: string, params?: object): Promise<void> {
    await this.started;
    const connection = this.live();
    await (params === undefined ? connection.sendNotification(method) : connection.sendNotification(method, params));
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
    return this.run?.up ? this.run.version : undefined;
  }

  canRestart(): boolean {
    return true;
  }

  async restart(): Promise<void> {
    await this.stop();
    this.deaths = [];
    await this.start();
  }

  /** `shutdown` and `exit`, and a kill when the core has not ended in time. */
  async stop(): Promise<void> {
    this.stopping = true;
    const run = this.run;
    if (!run) return;
    const late = setTimeout(() => this.kill(run), this.options.killAfterMs ?? KILL_AFTER_MS);
    if (run.up) {
      run.up = false;
      try {
        await Promise.race([run.connection.sendRequest("shutdown"), run.ended]);
        await run.connection.sendNotification("exit");
      } catch {
        // it has ended already, or ends by the kill
      }
    } else this.kill(run); // it has not answered `initialize`: there is nothing to say to it
    await run.ended;
    clearTimeout(late);
  }

  private live(): MessageConnection {
    if (!this.run?.up) throw new Error("The V-NOC core is not running.");
    return this.run.connection;
  }

  /** Starts a process and greets it. */
  private async begin(): Promise<void> {
    const run = this.spawn();
    this.run = run;
    try {
      const answer = await Promise.race([
        run.connection.sendRequest<{ serverInfo?: { version?: string } }>("initialize", {
          processId: process.pid,
          capabilities: {},
          initializationOptions: this.options.initializationOptions(),
        }),
        run.ended.then((how) => Promise.reject(new Error(`the core ${how}`))),
      ]);
      await run.connection.sendNotification("initialized", {});
      run.version = answer.serverInfo?.version;
    } catch (e) {
      this.kill(run);
      throw e;
    }
    run.up = true;
    this.running();
  }

  private spawn(): Run {
    const { command, args, log } = this.options;
    // a group of its own (not on Windows, where that opens a window): Ctrl+C in the terminal does not reach it, and this server ends it in order
    const child = spawn(command, args, { stdio: ["pipe", "pipe", "pipe"], detached: process.platform !== "win32", windowsHide: true });
    child.stdin!.on("error", () => {}); // a write to a core that has just died: its end says so
    createInterface({ input: child.stderr! }).on("line", (line) => log(line));
    const connection = createMessageConnection(new StreamMessageReader(child.stdout!), new Writer(child.stdin!), {
      error: log,
      warn: log,
      info: log,
      log,
    });
    for (const [method, run] of this.notifications) connection.onNotification(method, run);
    connection.listen();
    const ended = new Promise<string>((resolve) => {
      child.once("exit", (code, signal) => resolve(signal ? `ended by ${signal}` : `ended with code ${code}`));
      child.once("error", (e) => resolve(`could not be started: ${e.message}`));
    });
    const run: Run = { child, connection, ended, up: false };
    void ended.then((how) => {
      const wasUp = run.up;
      run.up = false;
      connection.dispose(); // what was asked and not answered fails now
      if (wasUp && this.run === run) this.died(`the core ${how}`);
    });
    return run;
  }

  /** The core and, where it has a group of its own, its drivers. */
  private kill(run: Run): void {
    if (run.child.exitCode !== null || run.child.signalCode !== null || run.child.pid === undefined) return;
    try {
      if (process.platform === "win32") run.child.kill("SIGKILL");
      else process.kill(-run.child.pid, "SIGKILL");
    } catch {
      // it ended in the meantime
    }
  }

  /** A core ended and nobody asked it to: started again, or given up. */
  private died(how: string): void {
    if (this.stopping) return;
    this.options.log(how);
    const now = Date.now();
    this.deaths.push(now);
    if (this.deaths.length > RESTARTS) {
      if (now - this.deaths[0] <= WITHIN_MS) {
        const reason = `The V-NOC core stopped ${this.deaths.length} times in the last 3 minutes, and is not started again.`;
        this.started = Promise.reject(new Error(reason));
        this.started.catch(() => {});
        this.stopped(reason);
        return;
      }
      this.deaths.shift();
    }
    this.started = this.begin();
    this.started.catch((e: Error) => this.died(e.message));
  }
}
