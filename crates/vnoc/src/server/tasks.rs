//! `vnoc/tasks`, `vnoc/task` and `vnoc/tasksChanged` (`docs/29-tasks/build/05` TK21): the TASKS tree and one task's panel, asked of the core, and told when the
//! store moved. What a request answers is `tasks::serve`'s view; this file opens the store, finds the stamp the views are kept under, and starts the poll.
//!
//! A task never moves the index's revision: nothing here asks for an update, takes the project's write lock or writes to the store. The core looks at the
//! store's `rev` once a second (one `stat`, one short read) from the first ask on; the screens hear `vnoc/tasksChanged` when it moved, or when the code the
//! rows were made against did (a ghost the code has now is another row).

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use async_lsp::ResponseError;

use super::{Core, State, blocking, internal, open_project, ready_project, test_millis};
use crate::cli::task::notes;
use crate::index::Index;
use crate::protocol;
use crate::tasks::code::IndexCode;
use crate::tasks::compute::compute;
use crate::tasks::id::TaskId;
use crate::tasks::place::Place;
use crate::tasks::serve::{self, Stamp, TaskAnswer};
use crate::tasks::store::Store;
use crate::tasks::told::ListNotes;
use crate::watchdog::timed;

/// How often the core looks at `rev` while a client has asked for tasks.
const POLL: Duration = Duration::from_secs(1);

/// The store of the project, as a command finds it: from any worktree, by reading files only. Nothing is made.
fn open_store(state: &State) -> Result<Store, ResponseError> {
    let project = open_project(state)?;
    let place = Place::find(project).map_err(internal)?;
    Ok(Store::open(place))
}

/// What a request asks for.
enum Ask {
    Tree,
    Panel(String),
}

/// Answers a request: the view kept under the stamp of the store now, or made from the store and the index.
async fn answer(core: &Core, ask: Ask) -> Result<Arc<serde_json::Value>, ResponseError> {
    let state = core.state.clone();
    open_project(&state)?;
    core.watch_tasks();
    // with no store there is nothing to compute and no index to wait for
    let none = {
        let state = state.clone();
        blocking(move || {
            let store = open_store(&state)?;
            Ok::<_, ResponseError>((!store.exists()).then_some(()))
        })
        .await??
    };
    if none.is_some() {
        let view = match &ask {
            Ask::Tree => serde_json::to_value(serve::no_store()),
            Ask::Panel(_) => serde_json::to_value(TaskAnswer::no_store()),
        }
        .map_err(internal)?;
        return Ok(match ask {
            Ask::Tree => state.tasks.tree(None, || view),
            Ask::Panel(id) => state.tasks.panel(&id, None, || view),
        });
    }
    ready_project(&state).await?;
    blocking(move || {
        let project = open_project(&state)?;
        let store = open_store(&state)?;
        let index = state.index.read().unwrap_or_else(|e| e.into_inner());
        let stamp = serve::stamp(&store, index.revision());
        let view = match ask {
            Ask::Tree => state
                .tasks
                .tree(stamp, || make_tree(&store, project, &index, stamp)),
            Ask::Panel(id) => {
                let made = || make_panel(&store, project, &index, stamp, &id);
                state.tasks.panel(&id, stamp, made)
            }
        };
        Ok(view)
    })
    .await?
}

/// The store, read once, and the code laid under it: the plan, what is computed of it, the notes a brief tells. `f` draws a view from them.
fn with_reading<T>(
    store: &Store,
    project: &crate::project::Project,
    index: &Index,
    f: impl FnOnce(
        &crate::tasks::store::Loaded,
        &crate::tasks::compute::Computed,
        &IndexCode,
        &ListNotes,
    ) -> T,
    with_notes: bool,
) -> T {
    let loaded = store.read();
    let code = IndexCode::new(project, index);
    let computed = compute(&loaded.plan, &code);
    let notes = if with_notes {
        let tree = index.tree(&project.name(), project.prefix());
        notes::load(project, &tree, &loaded.plan, store)
    } else {
        ListNotes::new()
    };
    f(&loaded, &computed, &code, &notes)
}

fn make_tree(
    store: &Store,
    project: &crate::project::Project,
    index: &Index,
    stamp: Option<Stamp>,
) -> serde_json::Value {
    let rev = stamp.map_or(0, |s| s.rev);
    with_reading(
        store,
        project,
        index,
        |loaded, computed, _, _| {
            let logs = serve::claimed_logs(&loaded.plan, store);
            let view = serve::tree(&loaded.plan, &loaded.problems, computed, &logs, rev);
            serde_json::to_value(view).unwrap_or_default()
        },
        false,
    )
}

fn make_panel(
    store: &Store,
    project: &crate::project::Project,
    index: &Index,
    _stamp: Option<Stamp>,
    id: &str,
) -> serde_json::Value {
    with_reading(
        store,
        project,
        index,
        |loaded, computed, code, notes| {
            let found = TaskId::parse(id)
                .ok()
                .and_then(|task| serve::panel(&loaded.plan, computed, code, notes, store, &task));
            let answer = match found {
                Some(task) => TaskAnswer::of(task),
                None => TaskAnswer::no_task(id),
            };
            serde_json::to_value(answer).unwrap_or_default()
        },
        true,
    )
}

/// `vnoc/tasks`: the rows of the tree.
pub(super) fn tasks(
    core: &mut Core,
    _: serde_json::Value,
) -> impl std::future::Future<Output = Result<serde_json::Value, ResponseError>> + Send + use<> {
    let core = core.clone();
    timed("tasks", async move {
        Ok(answer(&core, Ask::Tree).await?.as_ref().clone())
    })
}

/// `vnoc/task`: the panel of one task.
pub(super) fn task(
    core: &mut Core,
    params: protocol::TaskParams,
) -> impl std::future::Future<Output = Result<serde_json::Value, ResponseError>> + Send + use<> {
    let core = core.clone();
    timed("task", async move {
        Ok(answer(&core, Ask::Panel(params.id)).await?.as_ref().clone())
    })
}

impl Core {
    /// Starts the poll of the store's `rev`, once: from the first ask for tasks, for as long as the core runs.
    fn watch_tasks(&self) {
        if self.state.tasks.watching.swap(true, Ordering::SeqCst) {
            return;
        }
        let core = self.clone();
        let every = test_millis("VNOC_TASKS_POLL_MS").unwrap_or(POLL);
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(every).await;
                core.tasks_tick().await;
            }
        });
    }

    /// One look at the store: when it moved from what the editor was last given, the editor is told.
    async fn tasks_tick(&self) {
        let state = self.state.clone();
        let now = blocking(move || {
            let store = open_store(&state).ok()?;
            let code = state.index.read().unwrap_or_else(|e| e.into_inner());
            let stamp = serve::stamp(&store, code.revision());
            state.tasks.moved(stamp).then_some(stamp)
        })
        .await;
        let Ok(Some(stamp)) = now else {
            return;
        };
        let params = protocol::TasksChangedParams {
            rev: stamp.map_or(0, |s| s.rev),
        };
        if let Err(e) = self.client.notify::<protocol::TasksChanged>(params) {
            tracing::warn!("could not tell the editor that tasks changed: {e}");
        }
    }
}
