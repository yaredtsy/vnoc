//! `vnoc/tasks`, `vnoc/task`, `vnoc/tasksTurn`, `vnoc/tasksTrash`, `vnoc/tasksDo` and `vnoc/tasksChanged` (`docs/29-tasks/build/05` TK21, TK24, TK24a): the TASKS tree, one task's panel,
//! *Your turn* and the trash, asked of the core; one verb of yours (a decision, an `add`, an `edit`, a `move`, a `restore`), done; and told when the store moved. What a request answers is `tasks::serve`'s view; this file opens the store, finds the stamp the views are kept under, and starts the poll.
//!
//! A task never moves the index's revision: nothing here asks for an update or takes the project's write lock, and only `vnoc/tasksDo` writes to the store, with the
//! functions of the commands, under the store's lock. The core looks at the
//! store's `rev` once a second (one `stat`, one short read) from the first ask on; the screens hear `vnoc/tasksChanged` when it moved, or when the code the
//! rows were made against did (a ghost the code has now is another row).

use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use async_lsp::ResponseError;

use super::{Core, State, blocking, internal, open_project, ready_project, test_millis};
use crate::cli::task::{notes, plan as plan_answer, you};
use crate::index::Index;
use crate::protocol;
use crate::tasks::act::{self, NotAnswered, Verb, Who, YesNo};
use crate::tasks::address::Address;
use crate::tasks::backlog::{self, BacklogAsk};
use crate::tasks::beat;
use crate::tasks::board::{self, BoardAsk};
use crate::tasks::code::IndexCode;
use crate::tasks::compute::compute;
use crate::tasks::day::{self, Day};
use crate::tasks::edit::{self, AddSpec, EditSpec, MoveTo};
use crate::tasks::ghosts;
use crate::tasks::id::TaskId;
use crate::tasks::list::{self, ListAsk, NodeAsk};
use crate::tasks::order::{self, Folds, OrderAsk};
use crate::tasks::overview::{self, OverviewAsk};
use crate::tasks::place::Place;
use crate::tasks::plan_file::{Checked, Ctx, Intent, Refusal};
use crate::tasks::serve::{self, DoAnswer, DoRefusal, Stamp, TaskAnswer};
use crate::tasks::store::{Store, StoreError, TrashEntry};
use crate::tasks::task::Role;
use crate::tasks::told::ListNotes;
use crate::tasks::who::{self, Env, Reader};
use crate::tours::time;
use crate::watchdog::timed;

/// How often the core looks at `rev` while a client has asked for tasks.
const POLL: Duration = Duration::from_secs(1);

/// The store of the project, as a command finds it: from any worktree, by reading files only. Nothing is made.
fn open_store(state: &State) -> Result<Store, ResponseError> {
    let project = open_project(state)?;
    let place = Place::find(project).map_err(internal)?;
    Ok(Store::open(place).in_project(project.git_root()))
}

/// What a request asks for.
enum Ask {
    /// the tree, under a focus or whole
    Tree(Option<TaskId>),
    /// the tree about a node: only the tasks that touch it
    TreeOn(Address, Option<TaskId>),
    Panel(String),
    /// *Your turn*, at or under a focus or all of it
    Turn(Option<TaskId>),
    List(ListAsk),
    Overview(OverviewAsk),
    Order(OrderAsk),
    Backlog(BacklogAsk),
    Board(BoardAsk),
    /// what the plan puts on the code, under a node or everywhere
    OnCode(Option<Address>),
    /// the nodes a task lights
    Nodes(TaskId),
}

/// Answers a request: the view kept under the stamp of the store now, or made from the store and the index.
async fn answer(core: &Core, ask: Ask) -> Result<Arc<serde_json::Value>, ResponseError> {
    let state = core.state.clone();
    let folder = open_project(&state)?.name();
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
            Ask::Tree(focus) | Ask::TreeOn(_, focus) => {
                serde_json::to_value(serve::no_store(focus.as_ref(), &folder))
            }
            Ask::Panel(_) => serde_json::to_value(TaskAnswer::no_store()),
            Ask::Turn(_) => serde_json::to_value(serve::no_store_turn()),
            Ask::List(ask) => serde_json::to_value(list::no_store(ask, day::today(), &folder)),
            Ask::Overview(ask) => {
                serde_json::to_value(overview::no_store(ask, day::today(), &folder))
            }
            Ask::Order(ask) => serde_json::to_value(order::no_store(ask, day::today(), &folder)),
            Ask::Backlog(ask) => {
                serde_json::to_value(backlog::no_store(ask, day::today(), &folder))
            }
            Ask::Board(ask) => serde_json::to_value(board::no_store(ask, day::today(), &folder)),
            Ask::OnCode(_) => serde_json::to_value(ghosts::no_store()),
            Ask::Nodes(_) => serde_json::to_value(ghosts::no_task_nodes(false)),
        }
        .map_err(internal)?;
        return Ok(match ask {
            Ask::Tree(None) => state.tasks.tree(None, 0, || view),
            Ask::Tree(focus) => state.tasks.tree_on(&tree_key(None, &focus), None, 0, || view),
            Ask::TreeOn(node, focus) => {
                state
                    .tasks
                    .tree_on(&tree_key(Some(&node), &focus), None, 0, || view)
            }
            Ask::Panel(id) => state.tasks.panel(&id, None, 0, || view),
            Ask::Turn(focus) => state.tasks.turn(&focus_key(&focus), None, 0, || view),
            Ask::List(ask) => state.tasks.list(&ask.key(), None, 0, || view),
            Ask::Overview(ask) => state.tasks.overview(&ask.key(), None, 0, || view),
            Ask::Order(ask) => state.tasks.order(&ask.key(), None, 0, || view),
            Ask::Backlog(ask) => state.tasks.backlog(&ask.key(), None, 0, || view),
            Ask::Board(ask) => state.tasks.board(&ask.key(), None, 0, || view),
            Ask::OnCode(under) => state.tasks.on_code(&on_code_key(&under), None, || view),
            Ask::Nodes(id) => state.tasks.task_nodes(&id.to_string(), None, || view),
        });
    }
    ready_project(&state).await?;
    blocking(move || {
        let project = open_project(&state)?;
        let store = open_store(&state)?;
        let index = state.index.read().unwrap_or_else(|e| e.into_inner());
        let stamp = serve::stamp(&store, index.revision());
        // the time the answer is made at: a view that says how long ago is kept under its minute
        let now = day::now();
        let minute = now / 60;
        let view = match ask {
            Ask::Tree(None) => state
                .tasks
                .tree(stamp, minute, || make_tree(&store, project, &index, stamp, None)),
            Ask::Tree(focus) => state.tasks.tree_on(&tree_key(None, &focus), stamp, minute, || {
                make_tree(&store, project, &index, stamp, focus.as_ref())
            }),
            Ask::TreeOn(node, focus) => {
                state
                    .tasks
                    .tree_on(&tree_key(Some(&node), &focus), stamp, minute, || {
                        make_tree_on(&store, project, &index, stamp, &node, focus.as_ref())
                    })
            }
            Ask::Panel(id) => {
                let today = day::today();
                let made = || make_panel(&store, project, &index, today, now, &id);
                state.tasks.panel(&id, stamp, minute, made)
            }
            Ask::Turn(focus) => state.tasks.turn(&focus_key(&focus), stamp, minute, || {
                make_turn(&store, project, &index, stamp, now, focus.as_ref())
            }),
            Ask::List(ask) => {
                let today = day::today();
                state.tasks.list(&ask.key(), stamp, minute, || {
                    make_list(&store, project, &index, stamp, &ask, today, now)
                })
            }
            Ask::Overview(ask) => {
                let today = day::today();
                state.tasks.overview(&ask.key(), stamp, minute, || {
                    make_overview(&store, project, &index, stamp, &ask, today, now)
                })
            }
            Ask::Order(ask) => {
                let today = day::today();
                state.tasks.order(&ask.key(), stamp, minute, || {
                    make_order(&store, project, &index, stamp, &ask, today)
                })
            }
            Ask::Backlog(ask) => {
                let today = day::today();
                state.tasks.backlog(&ask.key(), stamp, minute, || {
                    make_backlog(&store, project, &index, stamp, &ask, today, now)
                })
            }
            Ask::Board(ask) => {
                let today = day::today();
                state.tasks.board(&ask.key(), stamp, minute, || {
                    make_board(&store, project, &index, stamp, &ask, today, now)
                })
            }
            Ask::OnCode(under) => state.tasks.on_code(&on_code_key(&under), stamp, || {
                make_on_code(&store, project, &index, stamp, under.as_ref())
            }),
            Ask::Nodes(id) => state.tasks.task_nodes(&id.to_string(), stamp, || {
                make_task_nodes(&store, project, &index, &id)
            }),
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
    let mut computed = compute(&loaded.plan, &code);
    // quiet moves with the clock: a view that says it is kept under its minute, and the pages ask again each minute
    let beats = beat::all(store.dir());
    computed.quiet = beat::quiet(&loaded.plan, &|id| store.read_log(id), &beats, day::now());
    let notes = if with_notes {
        let tree = index.tree(&project.name(), project.prefix());
        notes::load(project, &tree, &loaded.plan, store)
    } else {
        ListNotes::new()
    };
    f(&loaded, &computed, &code, &notes)
}

/// What a focus is kept under.
fn focus_key(focus: &Option<TaskId>) -> String {
    focus.as_ref().map_or_else(String::new, ToString::to_string)
}

/// What a tree under a focus, or about a node, is kept under.
fn tree_key(node: Option<&Address>, focus: &Option<TaskId>) -> String {
    let node = node.map_or_else(String::new, ToString::to_string);
    format!("{}\0{node}", focus_key(focus))
}

fn make_tree(
    store: &Store,
    project: &crate::project::Project,
    index: &Index,
    stamp: Option<Stamp>,
    focus: Option<&TaskId>,
) -> serde_json::Value {
    let rev = stamp.map_or(0, |s| s.rev);
    with_reading(
        store,
        project,
        index,
        |loaded, computed, _, _| {
            let logs = serve::claimed_logs(&loaded.plan, store);
            let mut view = serve::tree(&loaded.plan, &loaded.problems, computed, &logs, rev, focus);
            if view.project.is_empty() {
                view.project = project.name();
            }
            serde_json::to_value(view).unwrap_or_default()
        },
        false,
    )
}

fn make_tree_on(
    store: &Store,
    project: &crate::project::Project,
    index: &Index,
    stamp: Option<Stamp>,
    node: &Address,
    focus: Option<&TaskId>,
) -> serde_json::Value {
    let rev = stamp.map_or(0, |s| s.rev);
    with_reading(
        store,
        project,
        index,
        |loaded, computed, _, _| {
            let logs = serve::claimed_logs(&loaded.plan, store);
            let mut view = serve::tree_on(
                &loaded.plan,
                &loaded.problems,
                computed,
                &logs,
                rev,
                node,
                project.prefix(),
                focus,
            );
            if view.project.is_empty() {
                view.project = project.name();
            }
            serde_json::to_value(view).unwrap_or_default()
        },
        false,
    )
}

fn make_panel(
    store: &Store,
    project: &crate::project::Project,
    index: &Index,
    today: Day,
    now: i64,
    id: &str,
) -> serde_json::Value {
    with_reading(
        store,
        project,
        index,
        |loaded, computed, code, notes| {
            let found = TaskId::parse(id).ok().and_then(|task| {
                serve::panel(&loaded.plan, computed, code, notes, store, &task, today, now)
            });
            let answer = match found {
                Some(task) => TaskAnswer::of(task),
                None => TaskAnswer::no_task(id),
            };
            serde_json::to_value(answer).unwrap_or_default()
        },
        true,
    )
}

fn make_turn(
    store: &Store,
    project: &crate::project::Project,
    index: &Index,
    stamp: Option<Stamp>,
    now: i64,
    focus: Option<&TaskId>,
) -> serde_json::Value {
    let rev = stamp.map_or(0, |s| s.rev);
    with_reading(
        store,
        project,
        index,
        |loaded, computed, _, _| {
            let logs = serve::turn_logs(&loaded.plan, store);
            let view = serve::turn(&loaded.plan, computed, &logs, now, rev, focus);
            serde_json::to_value(view).unwrap_or_default()
        },
        false,
    )
}

fn make_list(
    store: &Store,
    project: &crate::project::Project,
    index: &Index,
    stamp: Option<Stamp>,
    ask: &ListAsk,
    today: Day,
    now: i64,
) -> serde_json::Value {
    let rev = stamp.map_or(0, |s| s.rev);
    with_reading(
        store,
        project,
        index,
        |loaded, computed, _, _| {
            let logs = list::all_logs(&loaded.plan, store);
            let mut view = list::list(
                &loaded.plan,
                &loaded.problems,
                computed,
                &logs,
                rev,
                ask,
                today,
                now,
            );
            if view.project.is_empty() {
                view.project = project.name();
            }
            serde_json::to_value(view).unwrap_or_default()
        },
        false,
    )
}

fn make_overview(
    store: &Store,
    project: &crate::project::Project,
    index: &Index,
    stamp: Option<Stamp>,
    ask: &OverviewAsk,
    today: Day,
    now: i64,
) -> serde_json::Value {
    let rev = stamp.map_or(0, |s| s.rev);
    with_reading(
        store,
        project,
        index,
        |loaded, computed, _, _| {
            let logs = list::all_logs(&loaded.plan, store);
            let plan_text = ask.focus.as_ref().and_then(|f| store.read_plan(f));
            let mut view = overview::overview(
                &loaded.plan,
                &loaded.problems,
                computed,
                &logs,
                plan_text.as_deref(),
                rev,
                ask,
                today,
                now,
            );
            if view.project.is_empty() {
                view.project = project.name();
            }
            if view.focus.is_none() && view.head.title.is_empty() {
                view.head.title = view.project.clone();
            }
            serde_json::to_value(view).unwrap_or_default()
        },
        false,
    )
}

fn make_order(
    store: &Store,
    project: &crate::project::Project,
    index: &Index,
    stamp: Option<Stamp>,
    ask: &OrderAsk,
    today: Day,
) -> serde_json::Value {
    let rev = stamp.map_or(0, |s| s.rev);
    with_reading(
        store,
        project,
        index,
        |loaded, computed, _, _| {
            let mut view = order::order(&loaded.plan, &loaded.problems, computed, rev, ask, today);
            if view.frame.project.is_empty() {
                view.frame.project = project.name();
            }
            if view.frame.focus.is_none() && view.head.title.is_empty() {
                view.head.title = view.frame.project.clone();
            }
            serde_json::to_value(view).unwrap_or_default()
        },
        false,
    )
}

fn make_backlog(
    store: &Store,
    project: &crate::project::Project,
    index: &Index,
    stamp: Option<Stamp>,
    ask: &BacklogAsk,
    today: Day,
    now: i64,
) -> serde_json::Value {
    let rev = stamp.map_or(0, |s| s.rev);
    with_reading(
        store,
        project,
        index,
        |loaded, computed, _, _| {
            let mut view = backlog::backlog(
                &loaded.plan,
                &loaded.problems,
                computed,
                &|id| store.read_log(id),
                rev,
                ask,
                today,
                now,
            );
            if view.frame.project.is_empty() {
                view.frame.project = project.name();
            }
            if view.frame.focus.is_none() && view.head.title.is_empty() {
                view.head.title = view.frame.project.clone();
            }
            serde_json::to_value(view).unwrap_or_default()
        },
        false,
    )
}

fn make_board(
    store: &Store,
    project: &crate::project::Project,
    index: &Index,
    stamp: Option<Stamp>,
    ask: &BoardAsk,
    today: Day,
    now: i64,
) -> serde_json::Value {
    let rev = stamp.map_or(0, |s| s.rev);
    with_reading(
        store,
        project,
        index,
        |loaded, computed, _, _| {
            let logs = serve::claimed_logs(&loaded.plan, store);
            let mut view = board::board(
                &loaded.plan,
                &loaded.problems,
                computed,
                &logs,
                &|id| store.read_log(id),
                rev,
                ask,
                today,
                now,
            );
            if view.frame.project.is_empty() {
                view.frame.project = project.name();
            }
            if view.frame.focus.is_none() && view.head.title.is_empty() {
                view.head.title = view.frame.project.clone();
            }
            serde_json::to_value(view).unwrap_or_default()
        },
        false,
    )
}

fn on_code_key(under: &Option<Address>) -> String {
    under.as_ref().map_or(String::new(), ToString::to_string)
}

fn make_on_code(
    store: &Store,
    project: &crate::project::Project,
    index: &Index,
    stamp: Option<Stamp>,
    under: Option<&Address>,
) -> serde_json::Value {
    let rev = stamp.map_or(0, |s| s.rev);
    with_reading(
        store,
        project,
        index,
        |loaded, computed, _, _| {
            let view = ghosts::on_code(&loaded.plan, computed, rev, under, project.prefix());
            serde_json::to_value(view).unwrap_or_default()
        },
        false,
    )
}

fn make_task_nodes(
    store: &Store,
    project: &crate::project::Project,
    index: &Index,
    id: &TaskId,
) -> serde_json::Value {
    with_reading(
        store,
        project,
        index,
        |loaded, computed, _, _| {
            let view = ghosts::task_nodes(&loaded.plan, computed, id, project.prefix());
            serde_json::to_value(view).unwrap_or_default()
        },
        false,
    )
}

/// `vnoc/tasksOnCode`: the ghosts, placed, and the marks on the code.
pub(super) fn tasks_on_code(
    core: &mut Core,
    params: protocol::TasksOnCodeParams,
) -> impl std::future::Future<Output = Result<serde_json::Value, ResponseError>> + Send + use<> {
    let core = core.clone();
    timed("tasksOnCode", async move {
        let under = match params
            .under
            .as_deref()
            .filter(|u| !u.is_empty() && *u != "/")
        {
            Some(text) => Some(Address::parse(text).map_err(|e| {
                ResponseError::new(
                    async_lsp::ErrorCode::INVALID_PARAMS,
                    format!("`{text}` is no address: {e}"),
                )
            })?),
            None => None,
        };
        Ok(answer(&core, Ask::OnCode(under)).await?.as_ref().clone())
    })
}

/// `vnoc/taskNodes`: the nodes a task lights on the canvas.
pub(super) fn task_nodes(
    core: &mut Core,
    params: protocol::TaskNodesParams,
) -> impl std::future::Future<Output = Result<serde_json::Value, ResponseError>> + Send + use<> {
    let core = core.clone();
    timed("taskNodes", async move {
        let id = TaskId::parse(&params.id).map_err(|_| {
            ResponseError::new(
                async_lsp::ErrorCode::INVALID_PARAMS,
                format!("`{}` is no task id", params.id),
            )
        })?;
        Ok(answer(&core, Ask::Nodes(id)).await?.as_ref().clone())
    })
}

/// `vnoc/tasksOverview`: the Overview of the Tasks page: where the project, or the task in focus, stands.
pub(super) fn tasks_overview(
    core: &mut Core,
    params: protocol::TasksOverviewParams,
) -> impl std::future::Future<Output = Result<serde_json::Value, ResponseError>> + Send + use<> {
    let core = core.clone();
    timed("tasksOverview", async move {
        let ask = OverviewAsk::from_words(params.focus.as_deref())
            .map_err(|why| ResponseError::new(async_lsp::ErrorCode::INVALID_PARAMS, why))?;
        Ok(answer(&core, Ask::Overview(ask)).await?.as_ref().clone())
    })
}

/// `vnoc/tasksOrder`: the Order of the Tasks page: what comes after what, and the longest chain.
pub(super) fn tasks_order(
    core: &mut Core,
    params: protocol::TasksOrderParams,
) -> impl std::future::Future<Output = Result<serde_json::Value, ResponseError>> + Send + use<> {
    let core = core.clone();
    timed("tasksOrder", async move {
        let arrow = params
            .arrow
            .as_ref()
            .map(|a| (a.from.as_str(), a.to.as_str()));
        let invalid = |why: String| ResponseError::new(async_lsp::ErrorCode::INVALID_PARAMS, why);
        let folds = Folds::from_words(
            params.open.as_deref().unwrap_or(&[]),
            params.folded.as_deref().unwrap_or(&[]),
            params.all.as_deref(),
        )
        .map_err(invalid)?;
        let ask = OrderAsk::from_words(params.focus.as_deref(), params.leaf.as_deref(), arrow)
            .map_err(invalid)?
            .with_folds(folds);
        Ok(answer(&core, Ask::Order(ask)).await?.as_ref().clone())
    })
}

/// `vnoc/tasksBacklog`: the Backlog of the Tasks page: the plans above the line, the ideas ranked below it.
pub(super) fn tasks_backlog(
    core: &mut Core,
    params: protocol::TasksBacklogParams,
) -> impl std::future::Future<Output = Result<serde_json::Value, ResponseError>> + Send + use<> {
    let core = core.clone();
    timed("tasksBacklog", async move {
        let ask = BacklogAsk::from_words(params.focus.as_deref())
            .map_err(|why| ResponseError::new(async_lsp::ErrorCode::INVALID_PARAMS, why))?;
        Ok(answer(&core, Ask::Backlog(ask)).await?.as_ref().clone())
    })
}

/// `vnoc/tasksBoard`: the Board of the Tasks page: where the work is, read only.
pub(super) fn tasks_board(
    core: &mut Core,
    params: protocol::TasksBoardParams,
) -> impl std::future::Future<Output = Result<serde_json::Value, ResponseError>> + Send + use<> {
    let core = core.clone();
    timed("tasksBoard", async move {
        let ask = BoardAsk::from_words(params.focus.as_deref(), params.show.as_deref())
            .map_err(|why| ResponseError::new(async_lsp::ErrorCode::INVALID_PARAMS, why))?;
        Ok(answer(&core, Ask::Board(ask)).await?.as_ref().clone())
    })
}

/// `vnoc/tasksList`: the List of the Tasks page: the rows under a focus, searched, grouped and sorted.
pub(super) fn tasks_list(
    core: &mut Core,
    params: protocol::TasksListParams,
) -> impl std::future::Future<Output = Result<serde_json::Value, ResponseError>> + Send + use<> {
    let core = core.clone();
    timed("tasksList", async move {
        let ask = ListAsk::from_words(
            params.focus.as_deref(),
            params.search.as_deref(),
            params.group.as_deref(),
            params.sort.as_ref().map(|s| (s.by.as_str(), s.desc)),
            params.show.as_deref(),
            node_of(&core, params.node.as_deref())?,
        )
        .map_err(|why| ResponseError::new(async_lsp::ErrorCode::INVALID_PARAMS, why))?;
        Ok(answer(&core, Ask::List(ask)).await?.as_ref().clone())
    })
}

/// `vnoc/tasks`: the rows of the tree.
pub(super) fn tasks(
    core: &mut Core,
    params: serde_json::Value,
) -> impl std::future::Future<Output = Result<serde_json::Value, ResponseError>> + Send + use<> {
    let core = core.clone();
    timed("tasks", async move {
        let params: protocol::TasksParams = if params.is_null() {
            protocol::TasksParams::default()
        } else {
            serde_json::from_value(params).map_err(|e| {
                ResponseError::new(async_lsp::ErrorCode::INVALID_PARAMS, e.to_string())
            })?
        };
        let focus = focus_of(params.focus.as_deref())?;
        let ask = match node_of(&core, params.node.as_deref())? {
            Some(node) => Ask::TreeOn(node.address, focus),
            None => Ask::Tree(focus),
        };
        Ok(answer(&core, ask).await?.as_ref().clone())
    })
}

/// The node a request is about, as an address: none for no node, the root (`/`) or an empty text; a text that is no address is refused. With the opened folder, as the structure shows paths from it.
fn node_of(core: &Core, text: Option<&str>) -> Result<Option<NodeAsk>, ResponseError> {
    let Some(text) = text.filter(|t| !t.is_empty() && *t != "/") else {
        return Ok(None);
    };
    let address = Address::parse(text).map_err(|e| {
        ResponseError::new(
            async_lsp::ErrorCode::INVALID_PARAMS,
            format!("`{text}` is no address: {e}"),
        )
    })?;
    let prefix = open_project(&core.state)?.prefix().to_string();
    Ok(Some(NodeAsk { address, prefix }))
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

/// `vnoc/tasksTurn`: *Your turn*.
pub(super) fn tasks_turn(
    core: &mut Core,
    params: serde_json::Value,
) -> impl std::future::Future<Output = Result<serde_json::Value, ResponseError>> + Send + use<> {
    let core = core.clone();
    timed("tasksTurn", async move {
        let params: protocol::TasksTurnParams = if params.is_null() {
            protocol::TasksTurnParams::default()
        } else {
            serde_json::from_value(params).map_err(|e| {
                ResponseError::new(async_lsp::ErrorCode::INVALID_PARAMS, e.to_string())
            })?
        };
        let ask = Ask::Turn(focus_of(params.focus.as_deref())?);
        Ok(answer(&core, ask).await?.as_ref().clone())
    })
}

/// The focus a request of the TASKS section is about: none for no id; a text that is no task's id is refused.
fn focus_of(text: Option<&str>) -> Result<Option<TaskId>, ResponseError> {
    OverviewAsk::from_words(text)
        .map(|ask| ask.focus)
        .map_err(|why| ResponseError::new(async_lsp::ErrorCode::INVALID_PARAMS, why))
}

/// The button of a proposal's row: `accept-<of>` · `refuse-<of>` is your yes and your no of `vnoc task answer`.
fn answer_of(params: &protocol::TasksDoParams) -> Option<YesNo> {
    let (word, of) = params.verb.split_once('-')?;
    let yes = match word {
        "accept" => true,
        "refuse" => false,
        _ => return None,
    };
    act::ANSWERED.contains(&of).then(|| YesNo {
        yes,
        why: params.line.clone(),
        of: Some(of.to_string()),
    })
}

/// `vnoc task answer`, **by you**, as the command does it.
fn do_answer(
    store: &Store,
    project: &crate::project::Project,
    index: &Index,
    id: &TaskId,
    said_so: &YesNo,
) -> DoAnswer {
    let code = IndexCode::new(project, index);
    let loaded = store.read();
    let who = Who::You { through: None };
    match act::answer_now(store, &code, &who, Reader::User, id, said_so, &time::now()) {
        Ok((answered, _)) => DoAnswer {
            ok: true,
            text: you::answered_text(&loaded.plan, &answered),
            refusals: Vec::new(),
        },
        Err(NotAnswered::Refused(refusals)) => refused(&refusals),
        Err(NotAnswered::Store(e)) => refused(&[Refusal::new(
            None,
            format!("the store could not be written: {e}"),
            "look again: `vnoc task turn`",
        )]),
    }
}

/// A refusal as the screen is told it: every reason, and the text the command would print.
fn refused(refusals: &[Refusal]) -> DoAnswer {
    DoAnswer {
        ok: false,
        text: you::refusal_text(refusals),
        refusals: refusals
            .iter()
            .map(|r| DoRefusal {
                task: r.task.clone(),
                why: r.why.clone(),
                fix: r.fix.clone(),
            })
            .collect(),
    }
}

/// One verb of yours, as the command of that name does it: read the store, ask [`act::act`], and write what it says under the store's lock, **by you**.
fn do_verb(state: &State, params: &protocol::TasksDoParams) -> Result<DoAnswer, ResponseError> {
    let project = open_project(state)?;
    let store = open_store(state)?;
    if !store.exists() {
        return Ok(refused(&[Refusal::new(
            None,
            "there is no store of tasks here yet",
            "`vnoc task plan` makes one",
        )]));
    }
    let index = state.index.read().unwrap_or_else(|e| e.into_inner());
    match params.verb.as_str() {
        "add" | "edit" | "move" => return do_edit(&store, project, &index, params),
        "restore" => return Ok(do_restore(&store, &params.id)),
        _ => {}
    }
    let ids = |texts: &[String]| -> Result<Vec<TaskId>, DoAnswer> {
        texts
            .iter()
            .map(|t| {
                TaskId::parse(t).map_err(|_| {
                    refused(&[Refusal::new(
                        Some(t),
                        format!("`{t}` is no task id"),
                        "see `vnoc task list --all`",
                    )])
                })
            })
            .collect()
    };
    let id = match ids(std::slice::from_ref(&params.id)) {
        Ok(mut found) => found.remove(0),
        Err(refusal) => return Ok(refusal),
    };
    if let Some(said_so) = answer_of(params) {
        return Ok(do_answer(&store, project, &index, &id, &said_so));
    }
    let verb = match params.verb.as_str() {
        "approve" | "approve-without" => {
            let without = match ids(params.without.as_deref().unwrap_or_default()) {
                Ok(found) => found,
                Err(refusal) => return Ok(refusal),
            };
            Verb::Approve { id, without }
        }
        "send-back" => {
            let log = store.read_log(&id);
            Verb::SendBack {
                on: act::proposal_of(&log),
                waiting: act::waiting_on(&log),
                line: params.line.clone().unwrap_or_default(),
                id,
            }
        }
        "drop" => Verb::Drop {
            id,
            why: params.line.clone().unwrap_or_default(),
        },
        "delete" => Verb::Delete { id },
        other => {
            return Ok(refused(&[Refusal::new(
                None,
                format!("`{other}` is not a verb of yours that a button sends"),
                "approve · send-back · drop · delete · accept-<of> · refuse-<of> · add · edit · move · restore",
            )]));
        }
    };
    let who = Who::You { through: None };
    Ok(with_reading(
        &store,
        project,
        &index,
        |loaded, computed, _, _| {
            let done = match act::act(&loaded.plan, computed, &who, &verb) {
                Ok(done) => done,
                Err(refusals) => return refused(&refusals),
            };
            let mut writer = store.clone();
            let now = time::now();
            match writer.write::<Option<TrashEntry>, StoreError>(|change| done.write(change, &now))
            {
                Ok((trash, _)) => DoAnswer {
                    ok: true,
                    text: you::answer_text(&loaded.plan, &done, trash.as_ref(), Reader::User),
                    refusals: Vec::new(),
                },
                Err(e @ (StoreError::Refused(_) | StoreError::NoSuchTask(_))) => {
                    refused(&[Refusal::new(
                        None,
                        e.to_string(),
                        "look again: `vnoc task list --all`",
                    )])
                }
                Err(e) => refused(&[Refusal::new(
                    None,
                    format!("the store could not be written: {e}"),
                    "look again: `vnoc task list --all`",
                )]),
            }
        },
        false,
    ))
}

/// A task id, or the refusal that says it is none.
fn task_id(text: &str) -> Result<TaskId, DoAnswer> {
    TaskId::parse(text).map_err(|_| {
        refused(&[Refusal::new(
            Some(text),
            format!("`{text}` is no task id"),
            "see `vnoc task list --all`",
        )])
    })
}

/// Writes what a check made, under the store's lock, **by you**, and says what the command would: `changed: 1.2`, `planned: …`. A refusal writes nothing.
fn write_checked(store: &Store, checked: &Checked, by: &str) -> DoAnswer {
    if checked.is_refused() {
        return refused(&checked.refusals);
    }
    let mut writer = store.clone();
    let now = time::now();
    match writer.write::<(), StoreError>(|change| checked.write(change, by, &now)) {
        Ok(_) => DoAnswer {
            ok: true,
            text: plan_answer::answer_text(checked, &checked.answer, true, &store.read().plan, Reader::User),
            refusals: Vec::new(),
        },
        Err(e @ (StoreError::Refused(_) | StoreError::NoSuchTask(_))) => refused(&[Refusal::new(
            None,
            e.to_string(),
            "look again: `vnoc task list --all`",
        )]),
        Err(e) => refused(&[Refusal::new(
            None,
            format!("the store could not be written: {e}"),
            "look again: `vnoc task list --all`",
        )]),
    }
}

/// `add`, `edit` and `move`, as the commands of that name do them (`tasks::edit`), **by you**: the same check as a plan's, every reason at once, and nothing written when there is one.
fn do_edit(
    store: &Store,
    project: &crate::project::Project,
    index: &Index,
    params: &protocol::TasksDoParams,
) -> Result<DoAnswer, ResponseError> {
    let loaded = store.read();
    let plan = &loaded.plan;
    let code = IndexCode::new(project, index);
    // an idea about a node (`New Task Here…`) names no task: it is a draft under the one above the tasks, which the plan knows
    let id = if params.verb == "add" && params.about.is_some() && params.id.is_empty() {
        match plan.top() {
            Some(top) => top.clone(),
            None => {
                return Ok(refused(&[Refusal::new(
                    None,
                    "an idea is a draft under a task that has tasks under it, and this plan has none",
                    "`vnoc task add --under <id> \"the idea\"`",
                )]));
            }
        }
    } else {
        match task_id(&params.id) {
            Ok(id) => id,
            Err(refusal) => return Ok(refusal),
        }
    };
    let tree = index.tree(&project.name(), project.prefix());
    let notes = notes::load(project, &tree, plan, store);
    let you = who::by(
        &Env {
            as_flag: Some(who::YOU.to_string()),
            ..Env::default()
        },
        "",
        &[],
    );
    let mut taken: std::collections::HashSet<TaskId> = plan.depth_first().into_iter().collect();
    for entry in store.trashed() {
        taken.extend(entry.tasks);
    }
    let place = Place::find(project).map_err(internal)?;
    let ctx = Ctx {
        plan,
        code: &code,
        notes: Some(&notes),
        by: &you,
        intent: Intent::New,
        taken,
        bare: place.is_bare(),
        now: time::now(),
        old_plan: None,
    };
    let other = |text: &Option<String>| -> Result<Option<TaskId>, DoAnswer> {
        text.as_deref().map(task_id).transpose()
    };
    let checked = match params.verb.as_str() {
        "add" => {
            let role = match params.role.as_deref() {
                None => None,
                Some("creates") => Some(Role::Creates),
                Some("changes") => Some(Role::Changes),
                Some("adds") => Some(Role::Adds),
                Some("removes") => Some(Role::Removes),
                Some(other) => {
                    return Ok(refused(&[Refusal::new(
                        None,
                        format!("`{other}` is not what a leaf does to a node"),
                        "creates · changes · adds · removes",
                    )]));
                }
            };
            edit::add(
                &ctx,
                &AddSpec {
                    title: params.title.clone().unwrap_or_default(),
                    under: Some(id),
                    write: role.zip(params.node.clone()),
                    node_kind: params.node_kind.clone(),
                    description: params.description.clone(),
                    about: params.about.iter().map(|n| (n.clone(), None)).collect(),
                    ..AddSpec::default()
                },
            )
        }
        "edit" => edit::edit(
            &ctx,
            &id,
            &EditSpec {
                title: params.title.clone(),
                description: params.description.clone(),
                doc: params.doc.as_ref().map(|name| edit::DocEdit {
                    name: name.clone(),
                    text: params.text.clone(),
                    remove: params.remove.unwrap_or(false),
                    always: params.always,
                    at: params.at,
                }),
                why: params.why.clone(),
                touch: params.touch.clone(),
                ..EditSpec::default()
            },
        ),
        _ => {
            let to = match (
                other(&params.under),
                other(&params.before),
                other(&params.after),
            ) {
                (Err(refusal), _, _) | (_, Err(refusal), _) | (_, _, Err(refusal)) => {
                    return Ok(refusal);
                }
                (Ok(Some(under)), Ok(None), Ok(None)) => MoveTo::Under(under),
                (Ok(None), Ok(Some(before)), Ok(None)) => MoveTo::Before(before),
                (Ok(None), Ok(None), Ok(Some(after))) => MoveTo::After(after),
                _ => {
                    return Ok(refused(&[Refusal::new(
                        None,
                        "a move says where with one of `under`, `before`, `after`",
                        "`vnoc task move <id> --under <id>`",
                    )]));
                }
            };
            edit::move_to(&ctx, &id, &to)
        }
    };
    Ok(write_checked(store, &checked, &you.text()))
}

/// `restore`: an entry of the trash comes back, as `vnoc task restore` does it, by you. Nothing is overwritten.
fn do_restore(store: &Store, entry: &str) -> DoAnswer {
    let entry = entry.trim().trim_end_matches('/');
    let mut writer = store.clone();
    match writer.restore(entry) {
        Ok(ids) => {
            let after = store.read();
            let first = ids.first().map_or(String::new(), |id| {
                crate::tasks::brief::title_of(&after.plan, id)
            });
            DoAnswer {
                ok: true,
                text: format!(
                    "restored: {first} · {} back from {entry}\n",
                    if ids.len() == 1 {
                        "1 task is".to_string()
                    } else {
                        format!("{} tasks are", ids.len())
                    }
                ),
                refusals: Vec::new(),
            }
        }
        Err(e @ (StoreError::NotInTrash(_) | StoreError::Refused(_))) => {
            let entries: Vec<String> = store.trashed().into_iter().map(|t| t.entry).collect();
            let fix = if entries.is_empty() {
                "the trash is empty".to_string()
            } else {
                format!("in the trash: {}", entries.join(" · "))
            };
            refused(&[Refusal::new(Some(entry), e.to_string(), fix)])
        }
        Err(e) => refused(&[Refusal::new(
            None,
            format!("the store could not be written: {e}"),
            "look again: `vnoc task list --all`",
        )]),
    }
}

/// `vnoc/tasksTrash`: what the trash holds, newest first. A read.
pub(super) fn tasks_trash(
    core: &mut Core,
    _: serde_json::Value,
) -> impl std::future::Future<Output = Result<serde_json::Value, ResponseError>> + Send + use<> {
    let core = core.clone();
    timed("tasksTrash", async move {
        let state = core.state.clone();
        open_project(&state)?;
        let view = blocking(move || {
            let store = open_store(&state)?;
            Ok::<_, ResponseError>(serve::trash(&store, day::now()))
        })
        .await??;
        serde_json::to_value(view).map_err(internal)
    })
}

/// `vnoc/tasksDo`: one verb of yours.
pub(super) fn tasks_do(
    core: &mut Core,
    params: protocol::TasksDoParams,
) -> impl std::future::Future<Output = Result<serde_json::Value, ResponseError>> + Send + use<> {
    let core = core.clone();
    timed("tasksDo", async move {
        let state = core.state.clone();
        open_project(&state)?;
        core.watch_tasks();
        ready_project(&state).await?;
        let answered = {
            let state = state.clone();
            blocking(move || do_verb(&state, &params)).await??
        };
        // the screens hear it now, and not at the next look of the poll
        if answered.ok {
            core.tasks_tick().await;
        }
        serde_json::to_value(answered).map_err(internal)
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
