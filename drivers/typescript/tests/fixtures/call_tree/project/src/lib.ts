export function helper(): number {
  return 1;
}

export function twice(x: number): number {
  return helper() + helper() + x;
}

export interface Shape {
  area(): number;
}

export type Id = string;

export enum Color {
  Red,
}
