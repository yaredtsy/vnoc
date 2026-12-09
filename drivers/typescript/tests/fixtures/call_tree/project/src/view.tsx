import { helper } from "./lib";

export function label(): string {
  return String(helper());
}

export function App() {
  return <div>{label()}</div>;
}
