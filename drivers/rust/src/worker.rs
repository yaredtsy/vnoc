//! The one thread that owns the sessions.
//!
//! `vnoc/callTree` is sent here. The worker keeps the loaded projects (`sessions.rs`: one per workspace, at most two), brings the one a request uses up
//! to date with the disk, and answers one request at a time. It wakes by itself to drop a project nobody asked for. Outline, `planIds` and
//! `planFileId` stay on their own threads (`main.rs`): they need no session.
//!
//! A request that is cancelled while it waits in the queue is answered `-32800` without being run. One that panics is answered with an error, its
//! root's sessions are dropped (they may be half way through a change), and the worker goes on with the next.
//!
//! Its stack is 64 MiB like every thread that calls the analyzer (`stack.rs`).

use std::any::Any;
use std::io;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::time::{Duration, Instant};

use lsp_server::{ErrorCode, RequestId, Response};
use rust_analysis::Cancel;
use serde_json::{Value, json};
use vnoc_driver_protocol::CallTreeParams;

use crate::call_tree::call_tree;
use crate::sessions::{Loaded, Sessions};
use crate::{Failure, invalid, stack};

/// How an answer leaves the worker: the main loop gives each job the way to its own connection.
pub type Reply = Arc<dyn Fn(Response) + Send + Sync>;

pub struct Job {
    pub id: RequestId,
    pub params: Value,
    /// set by `$/cancelRequest`, and when the driver shuts down
    pub flag: Arc<AtomicBool>,
    /// the same request as the solver sees it: `cancel()` is called with the flag
    pub cancel: Cancel,
    pub reply: Reply,
}

pub enum Task {
    CallTree(Job),
    /// a request of the test hooks (`VNOC_TEST_HOOKS=1`): it goes through the same queue, so it is ordered with the call trees
    Test {
        id: RequestId,
        method: String,
        params: Value,
        reply: Reply,
    },
}

/// Starts the worker; an `Err` is a thread the system would not give.
pub fn spawn(loaded: Loaded) -> io::Result<Sender<Task>> {
    let (tx, rx) = channel();
    stack::spawn("vnoc-call-tree", move || run(rx, loaded))?;
    Ok(tx)
}

fn run(queue: Receiver<Task>, loaded: Loaded) {
    let mut sessions = Sessions::new(loaded);
    loop {
        sessions.expire();
        let task = match sessions.next_expiry() {
            Some(at) => match queue.recv_timeout(at.saturating_duration_since(Instant::now())) {
                Ok(task) => task,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => break,
            },
            None => match queue.recv() {
                Ok(task) => task,
                Err(_) => break,
            },
        };
        // one that expired while the queue was quiet or the worker busy is gone before the request sees it
        sessions.expire();
        match task {
            Task::CallTree(job) => serve(&mut sessions, job, |sessions, params, cancel| {
                let params: CallTreeParams =
                    serde_json::from_value(params).map_err(|e| invalid(e.to_string()))?;
                to_value(call_tree(sessions, params, cancel)?)
            }),
            Task::Test {
                id,
                method,
                params,
                reply,
            } => reply(test_hook(&mut sessions, id, &method, params)),
        }
    }
}

fn cancelled(id: RequestId) -> Response {
    Response::new_err(id, ErrorCode::RequestCanceled as i32, "cancelled".into())
}

fn to_value(result: impl serde::Serialize) -> Result<Value, Failure> {
    serde_json::to_value(result).map_err(|e| crate::internal(e.to_string()))
}

/// Runs one request on the worker: not at all if it was cancelled while it waited, inside a catch for a panic, and its answer dropped if it was
/// cancelled while it ran. A project it loaded is kept either way.
fn serve(
    sessions: &mut Sessions,
    job: Job,
    run: impl FnOnce(&mut Sessions, Value, &Cancel) -> Result<Value, Failure>,
) {
    let Job {
        id,
        params,
        flag,
        cancel,
        reply,
    } = job;
    // cancelled while it waited: never run (the solver would have cut it at once, but a project would still have been loaded)
    if flag.load(Ordering::Relaxed) {
        return reply(cancelled(id));
    }
    let root = params
        .get("root")
        .and_then(Value::as_str)
        .map(str::to_string);
    let outcome = catch_unwind(AssertUnwindSafe(|| run(sessions, params, &cancel)));
    let result = outcome.unwrap_or_else(|payload| {
        if let Some(root) = &root {
            sessions.forget(root);
        }
        Err(crate::internal(format!(
            "the analysis crashed: {}",
            panic_message(&payload)
        )))
    });
    // a running solve is stopped by the cancel; whatever it made is dropped
    if flag.load(Ordering::Relaxed) {
        return reply(cancelled(id));
    }
    reply(match result {
        Ok(v) => Response::new_ok(id, v),
        Err(e) => Response::new_err(id, e.code as i32, e.message),
    });
}

fn panic_message(payload: &Box<dyn Any + Send>) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| s.to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "no message".into())
}

/// The test hooks that need the worker: `vnoc/test/stats`, `vnoc/test/hold { ms }` (keeps the worker busy, so a request can be queued behind it),
/// `vnoc/test/panic { root? }` (a request that panics, inside the same wrapper a call tree runs in), and `vnoc/test/idle`, `vnoc/test/deadline` and
/// `vnoc/test/load_delay { ms }`, which replace the 10 minutes and the 20 s and make every load take longer.
fn test_hook(sessions: &mut Sessions, id: RequestId, method: &str, params: Value) -> Response {
    let ms = || Duration::from_millis(params.get("ms").and_then(Value::as_u64).unwrap_or(0));
    match method {
        "vnoc/test/stats" => {
            let c = sessions.counts;
            Response::new_ok(
                id,
                json!({
                    "solves": c.solves,
                    "opens": c.opens,
                    "reuses": c.reuses,
                    "reloads": c.reloads,
                    "drops": c.drops,
                    "sessions": sessions.len(),
                }),
            )
        }
        "vnoc/test/hold" => {
            std::thread::sleep(ms());
            Response::new_ok(id, Value::Null)
        }
        "vnoc/test/idle" => {
            sessions.set_idle(ms());
            Response::new_ok(id, Value::Null)
        }
        "vnoc/test/deadline" => {
            sessions.set_deadline(ms());
            Response::new_ok(id, Value::Null)
        }
        "vnoc/test/load_delay" => {
            sessions.set_load_delay(ms());
            Response::new_ok(id, Value::Null)
        }
        "vnoc/test/panic" => {
            let root = params
                .get("root")
                .and_then(Value::as_str)
                .map(str::to_string);
            let crashed = catch_unwind(AssertUnwindSafe(|| -> () {
                panic!("a test hook panicked on purpose")
            }));
            if let Some(root) = root {
                sessions.forget(&root);
            }
            match crashed {
                Err(payload) => Response::new_err(
                    id,
                    ErrorCode::InternalError as i32,
                    format!("the analysis crashed: {}", panic_message(&payload)),
                ),
                Ok(()) => Response::new_ok(id, Value::Null),
            }
        }
        other => Response::new_err(
            id,
            ErrorCode::MethodNotFound as i32,
            format!("unknown method {other}"),
        ),
    }
}
