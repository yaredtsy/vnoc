import { helper, twice } from "./lib";

export function main(): number {
  return twice(helper());
}

export function ping(n: number): number {
  return n > 0 ? pong(n - 1) : 0;
}

export function pong(n: number): number {
  return ping(n);
}

export function top(): number {
  return a();
}

function a(): number {
  return b();
}

function b(): number {
  return c();
}

function c(): number {
  return helper();
}

export class Counter {
  private n = 0;

  bump(): number {
    this.n++;
    return this.read();
  }

  read(): number {
    return this.n;
  }
}
