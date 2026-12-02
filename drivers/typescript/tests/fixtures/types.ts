export interface Writer {
  write(text: string): void;
  other: number;
}

export interface Overloaded {
  parse(a: string): string;
  parse(a: number): number;
}

export enum Color {
  Red,
  Green,
}

export const enum Mode {
  A,
}

export type Pair = [number, number];

export namespace A.B {
  export function f() {}
}

namespace N {
  export function g() {}
}

declare module "lodash" {
  function chunk(): void;
}

declare module "@scope/pkg" {
  function h(): void;
}

declare global {
  function gl(): void;
}
