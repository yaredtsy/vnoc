import "@vscode/codicons/dist/codicon.css";
import "@xyflow/react/dist/style.css";
import "./tokens.css";
import "./style.css";

import { createRoot } from "react-dom/client";

import { App } from "./App.tsx";
import { DocsApp } from "./docs/DocsApp.tsx";
import { ErrorBoundary } from "./ErrorBoundary.tsx";
import { TasksPage } from "./taskspage/TasksPage.tsx";
import { TooltipProvider } from "@/components/ui/tooltip.tsx";

// One bundle, three modes: the host says which when it creates the webview (`data-mode` on the root): the canvas, the docs tab and the Tasks page.
const root = document.getElementById("root")!;
createRoot(root).render(
  <ErrorBoundary>
    {root.dataset.mode === "docs" ? (
      <DocsApp />
    ) : root.dataset.mode === "tasks" ? (
      <TooltipProvider>
        <TasksPage />
      </TooltipProvider>
    ) : (
      <App />
    )}
  </ErrorBoundary>,
);
