// When the window says that a folder is not trusted (docs/43 §4.2): once per run of the core, and again for what a person asks for. The core refuses
// every such tree again after each edit (the scheduler asks a failed key that is still wanted again), and that must not bring the message back.
// Plain, no `vscode`: tested with `node --test`.

export class TrustNotice {
  private said = false;
  /** the number of the last click or Retry, and of the last one that was answered with the message */
  private clicks = 0;
  private saidFor = 0;
  /** the keys a person asked for whose request has not started yet, each with its click */
  private readonly asked = new Map<string, number>();
  private wanted = new Set<string>();

  /** The call trees wanted now. `byPerson`: a click made the list what it is, so what is new in it was asked for by a person. */
  want(keys: readonly string[], byPerson: boolean): void {
    const next = new Set(keys);
    if (byPerson) {
      const click = ++this.clicks;
      for (const key of next) if (!this.wanted.has(key)) this.asked.set(key, click);
    }
    this.wanted = next;
    for (const key of this.asked.keys()) if (!next.has(key)) this.asked.delete(key);
  }

  /** A person pressed Retry on this card. */
  retry(key: string): void {
    this.asked.set(key, ++this.clicks);
  }

  /** A request for this key starts: the click that asked for it, or undefined when nobody did (the code changed, the window opened). */
  starts(key: string): number | undefined {
    const click = this.asked.get(key);
    this.asked.delete(key);
    return click;
  }

  /** A request was refused for trust: whether the window says so now. One click that opens several cards is answered once. */
  refused(click: number | undefined): boolean {
    if (click === undefined ? this.said : click <= this.saidFor) return false;
    this.said = true;
    this.saidFor = click ?? this.saidFor;
    return true;
  }

  /** The core was started again: its first refusal is said. */
  restarted(): void {
    this.said = false;
    this.asked.clear();
  }
}
