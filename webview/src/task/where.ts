/** The page is the Tasks page (an editor tab of its own): a click there selects a task and brings nothing else up (docs/29-tasks/screens/02 §3). */
export const ON_PAGE = typeof document !== "undefined" && document.getElementById("root")?.dataset.mode === "tasks";
