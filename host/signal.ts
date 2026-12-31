// An event with listeners. It delivers as VS Code's `EventEmitter` does, because what moved into `host/` was written against that: the listeners hear it in
// the order of `on`; one that throws is logged and the others still run; an event fired inside a listener reaches a listener only after the event before it
// did (the one before is delivered to everyone left first, then the new one). A listener added while an event is delivered does not hear that one.

export interface Subscription {
  dispose(): void;
}

interface Listener<T> {
  /** null once disposed: a delivery that is under way skips it */
  run: ((value: T) => void) | null;
}

export class Signal<T> {
  private readonly log: (error: unknown) => void;
  private readonly listeners: Listener<T>[] = [];
  /** the event being delivered, and who has not had it yet */
  private delivering: { value: T; rest: Listener<T>[] } | null = null;

  constructor(log: (error: unknown) => void = console.error) {
    this.log = log;
  }

  readonly on = (run: (value: T) => void): Subscription => {
    const listener: Listener<T> = { run };
    this.listeners.push(listener);
    return {
      dispose: () => {
        listener.run = null;
        const at = this.listeners.indexOf(listener);
        if (at >= 0) this.listeners.splice(at, 1);
      },
    };
  };

  fire(value: T): void {
    if (this.delivering) this.deliver(this.delivering);
    const delivery = { value, rest: [...this.listeners] };
    this.delivering = delivery;
    this.deliver(delivery);
    this.delivering = null;
  }

  private deliver(delivery: { value: T; rest: Listener<T>[] }): void {
    for (let listener = delivery.rest.shift(); listener; listener = delivery.rest.shift()) {
      try {
        listener.run?.(delivery.value);
      } catch (e) {
        this.log(e);
      }
    }
  }
}
