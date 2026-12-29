//! `vnoc-driver-rust`: speaks the V-NOC driver protocol (plan_vs/07-drivers/01-driver-protocol.md) on stdin / stdout, for Rust.
//!
//! stdout IS the protocol. Nothing else may write there, not even a panic message: the two lints below, a stderr-only
//! logger, and the test harness that fails a run on any byte outside a frame keep it that way.
//!
//! Outlines and IDs are answered from the text of one file and its `Cargo.toml`. `vnoc/callTree` loads a Cargo workspace, which runs `cargo` and
//! `rustc` there (docs/43 §4.2): the core sends none for a folder that is not trusted, because the handshake says `runsTools`. Every thread that calls
//! the analyzer has 64 MiB of stack (`stack.rs`).
#![deny(clippy::print_stdout, clippy::print_stderr)]

mod call_tree;
mod edition;
mod file_id;
mod manifest;
mod outline;
mod plan_ids;
mod positions;
mod sessions;
mod source;
mod stack;
mod worker;
mod workspace;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use anyhow::anyhow;
use lsp_server::{Connection, ErrorCode, Message, Request, RequestId, Response};
use rust_analysis::Cancel;
use serde_json::Value;
use vnoc_driver_protocol::{
    Files, InitializeParams, InitializeResult, OutlineParams, PROTOCOL_VERSION, PlanFileIdParams,
    PlanIdsParams, method,
};

fn main() -> anyhow::Result<()> {
    // The engine frees parse trees on a thread of its own, whose stack only this variable sets (docs/43 §4.6). Sound: the first statement of
    // `main`, so no other thread exists that could read or write the environment meanwhile.
    unsafe { std::env::set_var("RUST_MIN_STACK", "67108864") };
    // A core started by `cargo run` hands down the toolchain cargo chose for V-NOC itself, which would beat the opened project's own
    // `rust-toolchain.toml`. Sound for the same reason.
    if passed_down_by_cargo(
        std::env::var("RUSTUP_TOOLCHAIN_SOURCE").ok().as_deref(),
        std::env::var_os("CARGO_MANIFEST_DIR").is_some(),
    ) {
        unsafe { std::env::remove_var("RUSTUP_TOOLCHAIN") };
    }
    let filter = tracing_subscriber::EnvFilter::try_from_env("VNOC_LOG")
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn,vnoc_driver_rust=info"));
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

    // The main loop only dispatches (VS-D68). Outline and the ids run each on a thread of their own, with the analyzer's stack; `vnoc/callTree` goes to
    // the worker, which owns the sessions and answers one at a time (worker.rs). Every request has a cancel flag (and for a call tree the analyzer's
    // `Cancel`), so a cancel, a shutdown or stdin EOF is handled while an analysis runs or waits.
    let wire_format = analyzer_core::wire::WIRE_FORMAT_VERSION;
    if call_tree::WIRE_FORMATS_READ.contains(&wire_format) {
        tracing::info!("analyzer wire format {wire_format}");
    } else {
        tracing::warn!(
            "analyzer wire format {wire_format} is not one this driver was checked against {:?}",
            call_tree::WIRE_FORMATS_READ
        );
    }
    let loaded: sessions::Loaded = Arc::default();
    let worker = worker::spawn(loaded.clone())?;
    let in_flight: Arc<Mutex<HashMap<RequestId, Arc<InFlight>>>> = Arc::default();
    // The way out for an answer, taken away when the driver stops listening. A request that still runs then (a load cannot be cancelled) holds nothing
    // the writer thread waits for, so the process ends at once and takes it along.
    let out = Arc::new(Mutex::new(Some(conn.sender.clone())));
    for msg in &conn.receiver {
        match msg {
            Message::Request(req) => {
                if conn.handle_shutdown(&req)? {
                    break;
                }
                let request = Arc::new(InFlight {
                    flag: Arc::new(AtomicBool::new(false)),
                    cancel: Cancel::new(),
                });
                in_flight
                    .lock()
                    .unwrap()
                    .insert(req.id.clone(), request.clone());
                // how an answer gets out, and forgets the request
                let reply: worker::Reply = {
                    let (out, in_flight) = (out.clone(), in_flight.clone());
                    Arc::new(move |resp: Response| {
                        in_flight.lock().unwrap().remove(&resp.id);
                        // not sent under the lock: a send waits for the writer
                        let sender = out.lock().unwrap().clone();
                        if let Some(sender) = sender {
                            let _ = sender.send(Message::Response(resp));
                        }
                    })
                };
                if req.method == method::CALL_TREE {
                    // the editor's own question about a project that is not loaded is answered here, at once: the worker may be loading another
                    if let Some(refused) = not_loaded(&loaded, &req.params) {
                        reply(Response::new_err(
                            req.id,
                            refused.code as i32,
                            refused.message,
                        ));
                        continue;
                    }
                    let job = worker::Job {
                        id: req.id,
                        params: req.params,
                        flag: request.flag.clone(),
                        cancel: request.cancel.clone(),
                        reply,
                    };
                    let _ = worker.send(worker::Task::CallTree(job));
                } else if test_hooks() && req.method.starts_with("vnoc/test/") {
                    let _ = worker.send(worker::Task::Test {
                        id: req.id,
                        method: req.method,
                        params: req.params,
                        reply,
                    });
                } else {
                    let (id, answer) = (req.id.clone(), reply.clone());
                    let started =
                        stack::spawn("vnoc-request", move || answer(respond(req, &request.flag)));
                    if let Err(e) = started {
                        // no thread to run it on: an error for this request, and the driver goes on
                        reply(Response::new_err(
                            id,
                            ErrorCode::InternalError as i32,
                            format!("cannot start a thread for this request: {e}"),
                        ));
                    }
                }
            }
            Message::Notification(n) if n.method == "$/cancelRequest" => {
                let id = n
                    .params
                    .get("id")
                    .and_then(|v| serde_json::from_value::<RequestId>(v.clone()).ok());
                if let Some(request) = id.and_then(|id| in_flight.lock().unwrap().get(&id).cloned())
                {
                    request.flag.store(true, Ordering::Relaxed);
                    request.cancel.cancel();
                }
            }
            // An unknown notification is ignored: a driver never exits over a message it does not understand.
            Message::Notification(n) => tracing::debug!("ignored notification {}", n.method),
            Message::Response(_) => {}
        }
    }
    // shutdown, `exit`, or stdin EOF: tell running work to stop and leave
    for request in in_flight.lock().unwrap().values() {
        request.flag.store(true, Ordering::Relaxed);
        request.cancel.cancel();
    }
    out.lock().unwrap().take();
    drop(conn);
    // what was sent before is written, the answer to `shutdown` too
    io.join()?;
    Ok(())
}

/// What a request in flight can be told: the flag every request has, and the analyzer's `Cancel` that a call tree's solver reads.
struct InFlight {
    flag: Arc<AtomicBool>,
    cancel: Cancel,
}

/// The refusal of a `background` request whose project is not loaded (docs/43 §4.3), else `None`.
fn not_loaded(loaded: &sessions::Loaded, params: &Value) -> Option<Failure> {
    if params.get("background").and_then(Value::as_bool) != Some(true) {
        return None;
    }
    let root = params.get("root")?.as_str()?;
    let file = params.get("file")?.as_str()?;
    (!sessions::may_answer(loaded, root, file)).then(|| sessions::not_loaded(file))
}

/// Whether `RUSTUP_TOOLCHAIN` was put there by a proxy or by cargo on the way down, and not by the user. rustup 1.28.2 and later says where its choice
/// came from (`env`: the variable was set already); before, being under `cargo run` or `cargo test` is what tells.
fn passed_down_by_cargo(source: Option<&str>, under_cargo: bool) -> bool {
    match source {
        Some(source) => source != "env",
        None => under_cargo,
    }
}

/// The hooks the driver tests use are off unless the environment says `VNOC_TEST_HOOKS`: a driver in a user's window answers none of them.
fn test_hooks() -> bool {
    std::env::var_os("VNOC_TEST_HOOKS").is_some()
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
        name: "rust".into(),
        version: env!("CARGO_PKG_VERSION").into(),
        // loading a project runs `cargo` and `rustc` in the folder, which can name what they start (docs/43 §4.2), and may take minutes with an empty cargo cache
        runs_tools: true,
        call_tree_seconds: Some(300),
        // present even when small: stock LSP clients refuse a reply without it. Optional methods are announced here.
        capabilities: [
            ("outline", true),
            ("ids.plan", true),
            ("ids.file", true),
            ("callTree", true),
            ("environmentInputs", false),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect(),
        files: Some(Files {
            extensions: vec!["rs".into()],
            // none: `target` is an ordinary module name; the core skips a folder Cargo tagged as a cache (docs/43 §4.7)
            skip_dirs: vec![],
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

fn internal(message: impl Into<String>) -> Failure {
    Failure {
        code: ErrorCode::InternalError,
        message: message.into(),
    }
}

fn outline_request(params: &Value) -> Result<Value, Failure> {
    if params.get("fingerprints").and_then(Value::as_bool) == Some(true) {
        return Err(invalid(
            "`fingerprints` is not supported by this driver version",
        ));
    }
    let p: OutlineParams =
        serde_json::from_value(params.clone()).map_err(|e| invalid(e.to_string()))?;
    let edition = edition::of(p.root.as_deref(), p.file.as_deref());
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
    serde_json::to_value(outline::outline(&text, edition)).map_err(|e| Failure {
        code: ErrorCode::InternalError,
        message: e.to_string(),
    })
}

fn plan_ids_request(params: Value) -> Result<Value, Failure> {
    let params: PlanIdsParams =
        serde_json::from_value(params).map_err(|e| invalid(e.to_string()))?;
    let edition = edition::of(params.root.as_deref(), params.file.as_deref());
    serde_json::to_value(plan_ids::plan(params, edition)?).map_err(|e| Failure {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_toolchain_cargo_chose_is_not_the_users() {
        // `cargo run`: the proxy chose it
        assert!(passed_down_by_cargo(Some("default"), true));
        assert!(passed_down_by_cargo(Some("toolchain-file"), true));
        // the user exported it, also before `cargo run`
        assert!(!passed_down_by_cargo(Some("env"), true));
        assert!(!passed_down_by_cargo(Some("env"), false));
        // a rustup that does not say
        assert!(passed_down_by_cargo(None, true));
        assert!(!passed_down_by_cargo(None, false));
    }
}
