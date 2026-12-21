import "@vscode/codicons/dist/codicon.css";
import "@xyflow/react/dist/style.css";
import "./tokens.css";
import "./style.css";

import { createRoot } from "react-dom/client";

import { App } from "./App.tsx";
import { DocsApp } from "./docs/DocsApp.tsx";
import { TaskPage } from "./docs/TaskPage.tsx";
import { pageRefOf } from "./docs/taskPageRef.ts";
import { ErrorBoundary } from "./ErrorBoundary.tsx";
import { TasksPage } from "./taskspage/TasksPage.tsx";
import { TooltipProvider } from "@/components/ui/tooltip.tsx";

// One bundle, four modes: the host says which when it creates the webview (`data-mode` on the root): the canvas, the docs tab, the Tasks page and a task's page for people.
const root = document.getElementById("root")!;
const taskPage = root.dataset.mode === "page" ? pageRefOf(root.dataset) : null;
createRoot(root).render(
  <ErrorBoundary>
    {taskPage !== null ? (
      <TaskPage pageRef={taskPage} />
    ) : root.dataset.mode === "docs" ? (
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
