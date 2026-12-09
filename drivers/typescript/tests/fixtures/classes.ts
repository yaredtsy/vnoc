export abstract class Shape {
  abstract area(): number;
  constructor(public name: string) {}
  get label(): string {
    return this.name;
  }
  set label(value: string) {}
  static make(): Shape | null {
    return null;
  }
  #secret(): number {
    return 1;
  }
  over(a: string): string;
  over(a: number): number;
  over(a: any): any {
    return a;
  }
  static {
    function init() {}
  }
}

export default class {}
