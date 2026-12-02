/**
 * Adds two numbers.
 * ID: 3RGJ87CMS6TK775XRJV8BW977Y
 */
export function add(a: number, b: number): number {
  return a + b;
}

export const smile = (x: string): string => x + "😀";

/** Greets someone. */
function greet(name: string): string {
  return `hello ${name}`;
}

export class Counter {
  private total = 0;

  /**
   * Counts up.
   */
  increment(by: number = 1): number {
    function clamp(value: number): number {
      return Math.max(value, 0);
    }
    this.total += clamp(by);
    return this.total;
  }
}
