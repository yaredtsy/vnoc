import "@vscode/codicons/dist/codicon.css";
import "../tokens.css";
import "./code.css";
// first: what the host sends is heard from the start
import "./state.ts";

import { createRoot } from "react-dom/client";

import { ErrorBoundary } from "../ErrorBoundary.tsx";
import { CodeApp } from "./CodeApp.tsx";
import { DiffApp } from "./DiffApp.tsx";

const root = document.getElementById("root")!;
createRoot(root).render(<ErrorBoundary>{root.dataset.mode === "diff" ? <DiffApp /> : <CodeApp />}</ErrorBoundary>);
