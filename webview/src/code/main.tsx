import "@vscode/codicons/dist/codicon.css";
import "../tokens.css";
import "./code.css";
// first: what the host sends is heard from the start
import "./state.ts";

import { createRoot } from "react-dom/client";

import { ErrorBoundary } from "../ErrorBoundary.tsx";
import { CodeApp } from "./CodeApp.tsx";

createRoot(document.getElementById("root")!).render(
  <ErrorBoundary>
    <CodeApp />
  </ErrorBoundary>,
);
