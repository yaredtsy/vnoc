use std::path::PathBuf;
use std::sync::atomic::Ordering;

use async_lsp::{ErrorCode, ResponseError};

use super::{Core, Work, internal, write_lock};
use crate::identity::{self, EditSink, Env};
use crate::protocol::{
    AttachParams, AttachResult, DocInfo, DocsParams, MovePlan, RelinkParams, RelinkResult,
    RestorePlanParams, TrashInfoResult, TrashItem, TrashParams, WriteIdParams, WriteIdResult,
};
use crate::protocol::{Document, LocateParams, Located};
use crate::userdata::{DocFormat, TrashError, UserData};
use crate::watchdog::timed;
use vnoc_domain::NodeId;

/// Who applies the edit that puts an ID into a file: the client when it said it can, else the core, on disk.
fn edit_sink(core: &Core) -> EditSink {
    if core.state.client_edits.load(Ordering::Acquire) {
        EditSink::Editor(core.client.clone())
    } else {
        EditSink::Disk
    }
}

/// The file the core wrote itself, for the update that follows: nobody else tells it of that change. With an editor on the other end it is the
/// editor's save that does.
fn written_here(edits: &EditSink, document: Option<&Document>) -> Vec<PathBuf> {
    document
        .filter(|_| edits.is_disk())
        .and_then(|d| d.uri.to_file_path().ok())
        .into_iter()
        .collect()
}

/// `vnoc/attach`: see `identity::attach`.
pub(super) fn attach(
    core: &mut Core,
    mut params: AttachParams,
) -> impl std::future::Future<Output = Result<AttachResult, ResponseError>> + Send + use<> {
    let core = core.clone();
    timed("attach", async move {
        // a title that ends in `.html` or `.md` says the kind (docs/39 §1); `format: "html"` is an ask that an ending of `.md` contradicts
        let asked = (params.format == DocFormat::Html)
            .then_some((DocFormat::Html, "format \"html\" asks for an HTML page"));
        let (title, format) = identity::resolve_title(&params.title, asked)
            .map_err(|e| ResponseError::new(ErrorCode::INVALID_PARAMS, e))?;
        params.title = title;
        params.format = format;
        let _one_at_a_time = core.state.attaching.lock().await;
        let project = core
            .state
            .project
            .get()
            .ok_or_else(|| internal("no folder is open"))?;
        let _one_writer = write_lock(project).await?;
        let env = Env {
            project,
            index: &core.state.index,
            host: &core.host,
            edits: edit_sink(&core),
        };
        let written = written_here(&env.edits, params.document.as_ref());
        let options = identity::AttachOptions::editor(params.format);
        let result = identity::attach(env, params, options)
            .await
            .map_err(internal)?
            .result;
        core.spawn_update(Work::Files(written)); // the new node and doc are in `.vnoc/` now: the tree shows them
        Ok(result)
    })
}

/// `vnoc/relink`: see `identity::relink`. A refusal is an `INVALID_PARAMS` answer with the reason.
pub(super) fn relink(
    core: &mut Core,
    params: RelinkParams,
) -> impl std::future::Future<Output = Result<RelinkResult, ResponseError>> + Send + use<> {
    let core = core.clone();
    timed("relink", async move {
        // the same lock as attach: both write an ID and a node.toml
        let _one_at_a_time = core.state.attaching.lock().await;
        let project = core
            .state
            .project
            .get()
            .ok_or_else(|| internal("no folder is open"))?;
        let _one_writer = write_lock(project).await?;
        let env = Env {
            project,
            index: &core.state.index,
            host: &core.host,
            edits: edit_sink(&core),
        };
        let written = written_here(&env.edits, params.document.as_ref());
        let result = identity::relink(env, params)
            .await
            .map_err(|e| match e {
                identity::RelinkError::UserData(_) => internal(e),
                _ => ResponseError::new(ErrorCode::INVALID_PARAMS, e),
            })?
            .result;
        core.spawn_update(Work::Files(written)); // node.toml moved: the tree shows the docs at the new place
        Ok(result)
    })
}

/// `vnoc/writeId`: see `identity::write_id`. A refusal is an `INVALID_PARAMS` answer with the reason.
pub(super) fn write_id(
    core: &mut Core,
    params: WriteIdParams,
) -> impl std::future::Future<Output = Result<WriteIdResult, ResponseError>> + Send + use<> {
    let core = core.clone();
    timed("writeId", async move {
        // the same lock as attach: both write an ID and a node.toml
        let _one_at_a_time = core.state.attaching.lock().await;
        let project = core
            .state
            .project
            .get()
            .ok_or_else(|| internal("no folder is open"))?;
        let _one_writer = write_lock(project).await?;
        let env = Env {
            project,
            index: &core.state.index,
            host: &core.host,
            edits: edit_sink(&core),
        };
        let written = written_here(&env.edits, params.document.as_ref());
        let result = identity::write_id(env, params)
            .await
            .map_err(|e| match e {
                identity::WriteIdError::UserData(_) => internal(e),
                _ => ResponseError::new(ErrorCode::INVALID_PARAMS, e),
            })?
            .result;
        if result.written {
            core.spawn_update(Work::Files(written)); // node.toml changed: the node is found by its ID from now on
        }
        Ok(result)
    })
}

/// `vnoc/locate`: see `identity::locate`. Reads the index and asks the driver about the text it is given; changes nothing.
pub(super) fn locate(
    core: &mut Core,
    params: LocateParams,
) -> impl std::future::Future<Output = Result<Option<Located>, ResponseError>> + Send + use<> {
    let core = core.clone();
    timed("locate", async move {
        let project = core
            .state
            .project
            .get()
            .ok_or_else(|| internal("no folder is open"))?;
        identity::locate(project, &core.state.index, &core.host, params)
            .await
            .map_err(|e| match e {
                identity::LocateError::Driver(_) => internal(e),
                _ => ResponseError::new(ErrorCode::INVALID_PARAMS, e),
            })
    })
}

fn move_plan(plan: crate::userdata::MovePlan) -> MovePlan {
    MovePlan {
        from: plan.from.to_string_lossy().into_owned(),
        to: plan.to.to_string_lossy().into_owned(),
    }
}

fn trash_error(e: TrashError) -> ResponseError {
    match e {
        TrashError::UserData(_) => internal(e),
        _ => ResponseError::new(ErrorCode::INVALID_PARAMS, e),
    }
}

/// `vnoc/trash`: Remove, step 1. Only a Missing node: a node that still has its code keeps its docs (to drop one, delete its `.md` file).
pub(super) fn trash(
    core: &mut Core,
    params: TrashParams,
) -> impl std::future::Future<Output = Result<MovePlan, ResponseError>> + Send + use<> {
    let state = core.state.clone();
    timed("trash", async move {
        let project = state
            .project
            .get()
            .ok_or_else(|| internal("no folder is open"))?;
        let id = NodeId::parse(&params.id)
            .map_err(|e| ResponseError::new(ErrorCode::INVALID_PARAMS, e))?;
        if !state.index.read().unwrap().is_missing(&id) {
            return Err(ResponseError::new(
                ErrorCode::INVALID_PARAMS,
                "that node is not Missing: only a node whose code is gone can be removed",
            ));
        }
        let data = UserData::new(project.git_root());
        let plan = tokio::task::spawn_blocking(move || data.trash_plan(&id))
            .await
            .map_err(internal)?
            .map_err(trash_error)?;
        Ok(move_plan(plan))
    })
}

/// `vnoc/trashList`: the removed nodes, newest first.
pub(super) fn trash_list(
    core: &mut Core,
    _ignored: serde_json::Value,
) -> impl std::future::Future<Output = Result<Vec<TrashItem>, ResponseError>> + Send + use<> {
    let state = core.state.clone();
    timed("trashList", async move {
        let project = state
            .project
            .get()
            .ok_or_else(|| internal("no folder is open"))?;
        let data = UserData::new(project.git_root());
        let entries = tokio::task::spawn_blocking(move || data.trash_list())
            .await
            .map_err(internal)?;
        Ok(entries
            .into_iter()
            .map(|e| TrashItem {
                entry: e.entry,
                id: e.id.to_string(),
                removed_at: e.removed_at,
                docs: e.docs,
                name: e.name,
            })
            .collect())
    })
}

/// `vnoc/trashInfo`: where the trash is, how many entries and how many bytes: what Empty Trash asks about and deletes.
pub(super) fn trash_info(
    core: &mut Core,
    _ignored: serde_json::Value,
) -> impl std::future::Future<Output = Result<TrashInfoResult, ResponseError>> + Send + use<> {
    let state = core.state.clone();
    timed("trashInfo", async move {
        let project = state
            .project
            .get()
            .ok_or_else(|| internal("no folder is open"))?;
        let data = UserData::new(project.git_root());
        let (folder, entries, bytes) = tokio::task::spawn_blocking(move || data.trash_info())
            .await
            .map_err(internal)?;
        Ok(TrashInfoResult {
            folder: folder.to_string_lossy().into_owned(),
            entries,
            bytes,
        })
    })
}

/// `vnoc/restorePlan`: Restore, step 2.
pub(super) fn restore_plan(
    core: &mut Core,
    params: RestorePlanParams,
) -> impl std::future::Future<Output = Result<MovePlan, ResponseError>> + Send + use<> {
    let state = core.state.clone();
    timed("restorePlan", async move {
        let project = state
            .project
            .get()
            .ok_or_else(|| internal("no folder is open"))?;
        let data = UserData::new(project.git_root());
        let plan = tokio::task::spawn_blocking(move || data.restore_plan(&params.entry))
            .await
            .map_err(internal)?
            .map_err(trash_error)?;
        Ok(move_plan(plan))
    })
}

/// `vnoc/docs`: the titles of a node's docs, read from the files.
pub(super) fn docs(
    core: &mut Core,
    params: DocsParams,
) -> impl std::future::Future<Output = Result<Vec<DocInfo>, ResponseError>> + Send + use<> {
    let state = core.state.clone();
    timed("docs", async move {
        let project = state
            .project
            .get()
            .ok_or_else(|| internal("no folder is open"))?;
        let id = NodeId::parse(&params.id)
            .map_err(|e| ResponseError::new(ErrorCode::INVALID_PARAMS, e))?;
        let data = UserData::new(project.git_root());
        let docs = tokio::task::spawn_blocking(move || data.docs_of(&id))
            .await
            .map_err(internal)?;
        Ok(docs
            .into_iter()
            .map(|d| DocInfo {
                file: d.file,
                title: d.title,
                format: d.format,
                path: d.path.to_string_lossy().into_owned(),
                tags: d.tags,
                author: d.author,
            })
            .collect())
    })
}
