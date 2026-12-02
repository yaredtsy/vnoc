//! `vnoc-driver-typescript`: speaks the V-NOC driver protocol (plan_vs/07-drivers/01-driver-protocol.md) on stdin / stdout, for TypeScript and
//! JavaScript.
//!
//! stdout IS the protocol. Nothing else may write there, not even a panic message: the two lints below, a stderr-only
//! logger, and the test harness that fails a run on any byte outside a frame keep it that way.
//!
//! `initialize` does not load the analyzer: the first request that needs it pays for it. Every thread that calls the analyzer has 32 MiB of stack (`stack.rs`).
#![deny(clippy::print_stdout, clippy::print_stderr)]

mod file_id;
mod outline;
mod plan_ids;
mod positions;
mod source;
mod stack;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use anyhow::anyhow;
use lsp_server::{Connection, ErrorCode, Message, Request, RequestId, Response};
use serde_json::Value;
use vnoc_driver_protocol::{
    Files, InitializeParams, InitializeResult, OutlineParams, PROTOCOL_VERSION, PlanFileIdParams,
    PlanIdsParams, method,
};

fn main() -> anyhow::Result<()> {
    let filter = tracing_subscriber::EnvFilter::try_from_env("VNOC_LOG")
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn,vnoc_driver_typescript=info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();

    let (conn, io) = Connection::stdio();
    if let Err(refused) = handshake(&conn) {
        // The reason is still on its way out: the writer thread holds stdout's lock until it has written it, so taking the lock
        // waits for the whole reply. (`io.join()` would wait for stdin to close as well, and the core is still holding it open.)
        drop(conn);
        drop(std::io::stdout().lock());
        return Err(refused);
    }

    // The main loop only dispatches (VS-D68). Each request runs on a thread of its own, with the analyzer's stack; every request has a cancel flag, so
    // a cancel, a shutdown or stdin EOF is handled while an analysis runs.
    let in_flight: Arc<Mutex<HashMap<RequestId, Arc<AtomicBool>>>> = Arc::default();
    for msg in &conn.receiver {
        match msg {
            Message::Request(req) => {
                if conn.handle_shutdown(&req)? {
                    break;
                }
                let flag = Arc::new(AtomicBool::new(false));
                in_flight
                    .lock()
                    .unwrap()
                    .insert(req.id.clone(), flag.clone());
                // how an answer gets out, and forgets the request
                let reply = {
                    let (sender, in_flight) = (conn.sender.clone(), in_flight.clone());
                    Arc::new(move |resp: Response| {
                        in_flight.lock().unwrap().remove(&resp.id);
                        let _ = sender.send(Message::Response(resp));
                    })
                };
                let (id, answer) = (req.id.clone(), reply.clone());
                let started = stack::spawn("vnoc-request", move || answer(respond(req, &flag)));
                if let Err(e) = started {
                    // no thread to run it on: an error for this request, and the driver goes on
                    reply(Response::new_err(
                        id,
                        ErrorCode::InternalError as i32,
                        format!("cannot start a thread for this request: {e}"),
                    ));
                }
            }
            Message::Notification(n) if n.method == "$/cancelRequest" => {
                let id = n
                    .params
                    .get("id")
                    .and_then(|v| serde_json::from_value::<RequestId>(v.clone()).ok());
                if let Some(flag) = id.and_then(|id| in_flight.lock().unwrap().get(&id).cloned()) {
                    flag.store(true, Ordering::Relaxed);
                }
            }
            // An unknown notification is ignored: a driver never exits over a message it does not understand.
            Message::Notification(n) => tracing::debug!("ignored notification {}", n.method),
            Message::Response(_) => {}
        }
    }
    // shutdown, `exit`, or stdin EOF: tell running work to stop and leave
    for flag in in_flight.lock().unwrap().values() {
        flag.store(true, Ordering::Relaxed);
    }
    drop(conn);
    io.join()?;
    Ok(())
}

/// `initialize { protocol: 1 }`: refuse a protocol we do not speak, with the reason.
fn handshake(conn: &Connection) -> anyhow::Result<()> {
    let (id, params) = conn.initialize_start()?;
    let asked = serde_json::from_value::<InitializeParams>(params)
        .ok()
        .map(|p| p.protocol);
    if asked != Some(PROTOCOL_VERSION) {
        let reason =
            format!("this driver speaks protocol {PROTOCOL_VERSION}, the core asked for {asked:?}");
        conn.sender.send(Message::Response(Response::new_err(
            id,
            ErrorCode::InvalidRequest as i32,
            reason.clone(),
        )))?;
        return Err(anyhow!(reason));
    }
    let reply = InitializeResult {
        protocol: PROTOCOL_VERSION,
        name: "typescript".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        // present even when small: stock LSP clients refuse a reply without it. Optional methods are announced here.
        capabilities: [
            ("outline", true),
            ("ids.plan", true),
            ("ids.file", true),
            // T2 builds the call tree on a worker
            ("callTree", false),
            // the TypeScript list needs a loaded program
            ("environmentInputs", false),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect(),
        files: Some(Files {
            // exactly `typescript_syntax::Dialect::from_path`
            extensions: ["ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs"]
                .map(String::from)
                .to_vec(),
        }),
    };
    conn.initialize_finish(id, serde_json::to_value(reply)?)?;
    Ok(())
}

fn respond(req: Request, cancel: &AtomicBool) -> Response {
    let cancelled =
        |id| Response::new_err(id, ErrorCode::RequestCanceled as i32, "cancelled".into());
    if cancel.load(Ordering::Relaxed) {
        return cancelled(req.id);
    }
    let result = match req.method.as_str() {
        method::OUTLINE => outline_request(&req.params),
        method::PLAN_IDS => plan_ids_request(req.params.clone()),
        method::PLAN_FILE_ID => plan_file_id_request(req.params.clone()),
        other => {
            return Response::new_err(
                req.id,
                ErrorCode::MethodNotFound as i32,
                format!("unknown method {other}"),
            );
        }
    };
    // A running outline cannot be interrupted: its answer is dropped.
    if cancel.load(Ordering::Relaxed) {
        return cancelled(req.id);
    }
    match result {
        Ok(v) => Response::new_ok(req.id, v),
        Err(e) => Response::new_err(req.id, e.code as i32, e.message),
    }
}

struct Failure {
    code: ErrorCode,
    message: String,
}

fn invalid(message: impl Into<String>) -> Failure {
    Failure {
        code: ErrorCode::InvalidParams,
        message: message.into(),
    }
}

/// The `file` a request may carry besides its text: a path, only for its extension (the dialect). The protocol's own params do not name it for `planIds`
/// and `planFileId`, so it is read from the raw params; a request without one is a `.ts` buffer.
fn file_of(params: &Value) -> Option<&str> {
    params.get("file").and_then(Value::as_str)
}

fn outline_request(params: &Value) -> Result<Value, Failure> {
    if params.get("fingerprints").and_then(Value::as_bool) == Some(true) {
        return Err(invalid(
            "`fingerprints` is not supported by this driver version",
        ));
    }
    let p: OutlineParams =
        serde_json::from_value(params.clone()).map_err(|e| invalid(e.to_string()))?;
    let dialect = outline::dialect(file_of(params))?;
    let text = match (p.text, p.root, p.file) {
        (Some(text), _, _) => text,
        (None, Some(root), Some(file)) => {
            source::read_text(&std::path::Path::new(&root).join(&file)).map_err(|e| Failure {
                code: ErrorCode::InternalError,
                message: format!("cannot read {file}: {e}"),
            })?
        }
        _ => return Err(invalid("give `text`, or `root` and `file`")),
    };
    serde_json::to_value(outline::outline(&text, dialect)).map_err(|e| Failure {
        code: ErrorCode::InternalError,
        message: e.to_string(),
    })
}

fn plan_ids_request(params: Value) -> Result<Value, Failure> {
    let dialect = outline::dialect(file_of(&params))?;
    let params: PlanIdsParams =
        serde_json::from_value(params).map_err(|e| invalid(e.to_string()))?;
    serde_json::to_value(plan_ids::plan(params, dialect)?).map_err(|e| Failure {
        code: ErrorCode::InternalError,
        message: e.to_string(),
    })
}

fn plan_file_id_request(params: Value) -> Result<Value, Failure> {
    let params: PlanFileIdParams =
        serde_json::from_value(params).map_err(|e| invalid(e.to_string()))?;
    serde_json::to_value(file_id::plan(params)).map_err(|e| Failure {
        code: ErrorCode::InternalError,
        message: e.to_string(),
    })
}
