//! Starts a language driver and talks to it (the wire in plan_vs/07-drivers/01-driver-protocol.md).
//!
//! The drivers, each found by an explicit path, with many requests in flight at once on each (06-drivers.md §4): one task reads every frame
//! of a driver and hands each answer to the request with that `id`. A request that times out, or whose caller goes away, is cancelled with
//! `$/cancelRequest`. A driver that fails or hangs is dropped (its process dies with it) and the next request for one of its files starts a
//! new one. Each driver says which file extensions it owns (`files.extensions`), and every per-file request goes to the owner of the file's
//! extension (docs/23 §5). Finding the drivers (discovery) is `cli::project::discover`'s.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use tokio::io::{
    AsyncBufRead, AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, BufReader,
};
use tokio::process::{Child, Command};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use vnoc_driver_protocol::{
    CallTreeParams, CallTreeResult, InitializeParams, InitializeResult, OutlineParams,
    OutlineResult, PROTOCOL_VERSION, PlanFileIdParams, PlanFileIdResult, PlanIdsParams,
    PlanIdsResult, method,
};

use crate::project::Trust;

/// How long the driver may take to answer `outline`, `planIds`, `planFileId` and the handshake before the request is given up (review C4).
const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

/// A call tree is a real analysis: the driver itself stops one after 20 seconds, and this gives it time to answer.
/// How many of a driver's last stderr lines are kept to explain a failed handshake.
const STDERR_KEPT: usize = 20;

const CALL_TREE_TIMEOUT: Duration = Duration::from_secs(30);

fn timeout_of(method: &str) -> Duration {
    match method {
        method::CALL_TREE | method::EXPAND => CALL_TREE_TIMEOUT,
        _ => REQUEST_TIMEOUT,
    }
}

#[derive(Debug, thiserror::Error)]
pub enum HostError {
    #[error("no driver is configured: set `vnoc.drivers`, `--driver`, or VNOC_DRIVERS")]
    NotConfigured,
    /// No driver owns the file's extension (`None`: the file has none).
    #[error("{}", no_driver_for(.0.as_deref()))]
    NoDriverFor(Option<String>),
    /// A driver that answered its handshake and cannot be used: it does not say which files it owns.
    #[error("the driver is not used: {0}")]
    Unusable(String),
    /// A driver that already failed to start in a host that tries each driver once: why, as it was said then.
    #[error("{0}")]
    FailedBefore(String),
    #[error("the driver is not at {0}: build it with `cargo build` in its folder under drivers/")]
    NotFound(PathBuf),
    /// The driver started and then failed its handshake, and said something on stderr (kept only when the host pipes it).
    #[error("{reason}\n{stderr}")]
    Spawned { reason: String, stderr: String },
    #[error("could not start the driver: {0}")]
    Spawn(#[source] std::io::Error),
    #[error("the driver refused the handshake: {0}")]
    Handshake(String),
    #[error("the driver speaks protocol {got}, this core speaks {PROTOCOL_VERSION}")]
    WrongProtocol { got: u32 },
    #[error("the driver does not implement `{0}`")]
    MissingCapability(&'static str),
    /// A call tree of a driver that says `runsTools`, in a folder that is not trusted (docs/43 §4.2): nothing was sent to the driver.
    #[error(
        "this folder is not trusted, and reading what code calls here runs programs the folder can choose: trust it in Manage Workspace Trust"
    )]
    Untrusted,
    #[error("talking to the driver failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("the driver sent something that is not the protocol: {0}")]
    Protocol(String),
    /// One answer, whole and well framed, whose body could not be read (not JSON, too deeply nested, not the shape asked for). It fails the request it
    /// belongs to and nothing else: the driver is not at fault for the whole connection, so it is kept.
    #[error("the driver's answer could not be read: {0}")]
    BadAnswer(String),
    #[error("the driver stopped: {0}")]
    Closed(String),
    #[error("the driver did not answer `{0}` in time")]
    Timeout(&'static str),
    /// A call tree of a language that loads the project first (`callTreeSeconds`) took longer than it said it might. The driver goes on loading.
    #[error("the project is still being loaded (no answer in {0} s): try again")]
    StillLoading(u64),
    #[error("the driver answered with an error ({code}): {message}")]
    Remote { code: i64, message: String },
}

fn no_driver_for(extension: Option<&str>) -> String {
    match extension {
        Some(e) => format!("no language driver handles `.{e}` files"),
        None => "no language driver handles files without an extension".to_string(),
    }
}

type Reply = Result<Value, HostError>;

/// The requests waiting for an answer, by id. `None` once the driver is gone: nothing can wait any more.
type Waiting = Arc<Mutex<Option<HashMap<u64, oneshot::Sender<Reply>>>>>;

/// The driver's stdin. The lock is held while one frame is written, never while waiting for an answer.
type Writer = Arc<tokio::sync::Mutex<Box<dyn AsyncWrite + Send + Unpin>>>;

/// The driver's two pipes, shared by every request in flight.
struct Wire {
    writer: Writer,
    waiting: Waiting,
    next_id: AtomicU64,
}

pub struct DriverClient {
    wire: Arc<Wire>,
    reader: JoinHandle<()>,
    pub info: InitializeResult,
    _child: Option<Child>, // kill_on_drop: the driver never outlives the core
}

impl DriverClient {
    /// Starts the driver at `path`, does the handshake, and checks it can produce an outline.
    pub async fn start(path: &Path) -> Result<DriverClient, HostError> {
        DriverClient::start_with(path, false).await
    }

    /// As [`start`](DriverClient::start). `keep_stderr`: the driver's stderr is piped, its last [`STDERR_KEPT`] lines are added to the reason when the
    /// handshake fails and dropped otherwise (the CLI: a command that works prints nothing on stderr). Otherwise it is the core's own stderr.
    pub async fn start_with(path: &Path, keep_stderr: bool) -> Result<DriverClient, HostError> {
        if !path.exists() {
            return Err(HostError::NotFound(path.to_path_buf()));
        }
        let mut child = Command::new(path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(if keep_stderr {
                Stdio::piped()
            } else {
                Stdio::inherit()
            })
            .kill_on_drop(true)
            .spawn()
            .map_err(HostError::Spawn)?;
        let stdin = child.stdin.take().expect("piped");
        let stdout = child.stdout.take().expect("piped");
        let said = child.stderr.take().map(|stderr| {
            let tail = Arc::new(Mutex::new(VecDeque::<String>::new()));
            let kept = tail.clone();
            tokio::spawn(async move {
                let mut lines = BufReader::new(stderr).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    let mut kept = kept.lock().unwrap();
                    if kept.len() == STDERR_KEPT {
                        kept.pop_front();
                    }
                    kept.push_back(line);
                }
            });
            tail
        });
        match DriverClient::connect(stdin, stdout, Some(child)).await {
            Ok(client) => Ok(client),
            Err(e) => {
                // give the reader a moment to take what the driver wrote as it died
                tokio::time::sleep(Duration::from_millis(50)).await;
                let said = said
                    .map(|t| {
                        t.lock()
                            .unwrap()
                            .iter()
                            .cloned()
                            .collect::<Vec<_>>()
                            .join("\n")
                    })
                    .unwrap_or_default();
                Err(if said.is_empty() {
                    e
                } else {
                    HostError::Spawned {
                        reason: e.to_string(),
                        stderr: said,
                    }
                })
            }
        }
    }

    /// The handshake over any pair of pipes: the driver's process is `child`, or none for a stand-in in a test.
    async fn connect(
        stdin: impl AsyncWrite + Send + Unpin + 'static,
        stdout: impl AsyncRead + Send + Unpin + 'static,
        child: Option<Child>,
    ) -> Result<DriverClient, HostError> {
        let waiting: Waiting = Arc::new(Mutex::new(Some(HashMap::new())));
        let wire = Arc::new(Wire {
            writer: Arc::new(tokio::sync::Mutex::new(Box::new(stdin))),
            waiting: waiting.clone(),
            next_id: AtomicU64::new(0),
        });
        let reader = tokio::spawn(read_replies(BufReader::new(stdout), waiting));
        match DriverClient::handshake(&wire).await {
            Ok(info) => Ok(DriverClient {
                wire,
                reader,
                info,
                _child: child,
            }),
            Err(e) => {
                reader.abort();
                Err(e)
            }
        }
    }

    async fn handshake(wire: &Arc<Wire>) -> Result<InitializeResult, HostError> {
        let reply = wire
            .request(
                "initialize",
                &InitializeParams {
                    protocol: PROTOCOL_VERSION,
                },
                REQUEST_TIMEOUT,
            )
            .await
            .map_err(|e| match e {
                HostError::Remote { message, .. } => HostError::Handshake(message),
                other => other,
            })?;
        let info: InitializeResult =
            serde_json::from_value(reply).map_err(|e| HostError::Protocol(e.to_string()))?;
        if info.protocol != PROTOCOL_VERSION {
            return Err(HostError::WrongProtocol { got: info.protocol });
        }
        if !info.capabilities.get("outline").copied().unwrap_or(false) {
            return Err(HostError::MissingCapability("outline"));
        }
        wire.send(&json!({ "jsonrpc": "2.0", "method": "initialized", "params": {} }))
            .await?;
        Ok(info)
    }

    /// The defs of a file the driver reads itself.
    pub async fn outline_file(&self, root: &Path, file: &str) -> Result<OutlineResult, HostError> {
        let params = OutlineParams {
            root: Some(root.to_string_lossy().into_owned()),
            file: Some(file.to_string()),
            ..Default::default()
        };
        self.call(method::OUTLINE, &params).await
    }

    /// The defs of this text, which need not be on disk (the editor's buffer), of `file` (relative to `root`, with `/`): a language may need the name
    /// and the project to read the text right (`.tsx`; the edition of a `Cargo.toml`). `root` is the one `outline_file` sends.
    pub async fn outline_text(
        &self,
        root: &Path,
        file: &str,
        text: &str,
    ) -> Result<OutlineResult, HostError> {
        let params = OutlineParams {
            text: Some(text.to_string()),
            root: Some(root.to_string_lossy().into_owned()),
            file: Some(file.to_string()),
        };
        self.call(method::OUTLINE, &params).await
    }

    pub async fn plan_ids(&self, params: &PlanIdsParams) -> Result<PlanIdsResult, HostError> {
        if !self
            .info
            .capabilities
            .get("ids.plan")
            .copied()
            .unwrap_or(false)
        {
            return Err(HostError::MissingCapability("ids.plan"));
        }
        self.call(method::PLAN_IDS, params).await
    }

    pub async fn plan_file_id(
        &self,
        params: &PlanFileIdParams,
    ) -> Result<PlanFileIdResult, HostError> {
        if !self
            .info
            .capabilities
            .get("ids.file")
            .copied()
            .unwrap_or(false)
        {
            return Err(HostError::MissingCapability("ids.file"));
        }
        self.call(method::PLAN_FILE_ID, params).await
    }

    /// Only [`DriverHost::call_tree`] asks: whether the folder is trusted is checked there.
    async fn call_tree(&self, params: &CallTreeParams) -> Result<CallTreeResult, HostError> {
        if !self
            .info
            .capabilities
            .get("callTree")
            .copied()
            .unwrap_or(false)
        {
            return Err(HostError::MissingCapability("callTree"));
        }
        // a language that loads the project first says how long that may take (docs/43 §4.3): the longer of that and the core's own wait
        let loads = self.info.call_tree_seconds;
        let limit = loads.map_or(CALL_TREE_TIMEOUT, |seconds| {
            CALL_TREE_TIMEOUT.max(Duration::from_secs(seconds.into()))
        });
        match self.call_within(method::CALL_TREE, params, limit).await {
            Err(HostError::Timeout(_)) if loads.is_some() => {
                Err(HostError::StillLoading(limit.as_secs()))
            }
            other => other,
        }
    }

    /// One request, answered within the time its method is given (`timeout_of`).
    async fn call<R: DeserializeOwned>(
        &self,
        method: &'static str,
        params: &impl Serialize,
    ) -> Result<R, HostError> {
        self.call_within(method, params, timeout_of(method)).await
    }

    /// As [`call`](DriverClient::call), answered within `limit`.
    async fn call_within<R: DeserializeOwned>(
        &self,
        method: &'static str,
        params: &impl Serialize,
        limit: Duration,
    ) -> Result<R, HostError> {
        let reply = self.wire.request(method, params, limit).await?;
        // an answer of the wrong shape is one bad answer, not a broken driver
        serde_json::from_value(reply).map_err(|e| HostError::BadAnswer(e.to_string()))
    }
}

impl Drop for DriverClient {
    fn drop(&mut self) {
        self.reader.abort();
    }
}

impl Wire {
    /// Sends a request and waits for its answer, `limit` in all: writing it counts too. When this future is dropped, or the time runs out,
    /// and nobody has answered, the driver is told to stop working on it (`$/cancelRequest`).
    ///
    /// A request that cannot even be written in time means the driver has stopped reading its input: that is a broken connection
    /// (`Closed`, so the host drops the driver), not a slow answer (`Timeout`, which keeps it).
    async fn request(
        self: &Arc<Self>,
        method: &'static str,
        params: &impl Serialize,
        limit: Duration,
    ) -> Reply {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed) + 1;
        let (tx, rx) = oneshot::channel();
        match self.waiting.lock().unwrap().as_mut() {
            Some(waiting) => waiting.insert(id, tx),
            None => return Err(HostError::Closed("it is not running".into())),
        };
        let _pending = Pending {
            wire: self.clone(),
            id,
        };
        let deadline = tokio::time::Instant::now() + limit;
        match tokio::time::timeout_at(
            deadline,
            self.send(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })),
        )
        .await
        {
            Ok(written) => written?,
            Err(_) => return Err(HostError::Closed("it is not reading its input".into())),
        }
        match tokio::time::timeout_at(deadline, rx).await {
            Ok(Ok(reply)) => reply,
            Ok(Err(_)) => Err(HostError::Closed("it stopped answering".into())),
            Err(_) => Err(HostError::Timeout(method)),
        }
    }

    /// Writes one whole frame. It runs as its own task: a caller that goes away halfway through must not leave half a frame in the pipe.
    async fn send(&self, message: &Value) -> Result<(), HostError> {
        let body = serde_json::to_vec(message).map_err(|e| HostError::Protocol(e.to_string()))?;
        let mut frame = format!("Content-Length: {}\r\n\r\n", body.len()).into_bytes();
        frame.extend(body);
        let writer = self.writer.clone();
        tokio::spawn(async move {
            let mut stdin = writer.lock().await;
            stdin.write_all(&frame).await?;
            stdin.flush().await
        })
        .await
        .map_err(|e| HostError::Closed(e.to_string()))??;
        Ok(())
    }
}

/// A request that has been sent and not yet answered. When it goes out of scope with its entry still in `waiting`, nobody answered:
/// the entry is removed (a late answer is ignored) and the driver is told to cancel.
struct Pending {
    wire: Arc<Wire>,
    id: u64,
}

impl Drop for Pending {
    fn drop(&mut self) {
        let unanswered = self
            .wire
            .waiting
            .lock()
            .unwrap()
            .as_mut()
            .is_some_and(|waiting| waiting.remove(&self.id).is_some());
        if !unanswered {
            return;
        }
        // there may be no runtime left (the core is shutting down): then the driver is going away too
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            let (wire, id) = (self.wire.clone(), self.id);
            runtime.spawn(async move {
                let _ = wire.send(&json!({ "jsonrpc": "2.0", "method": "$/cancelRequest", "params": { "id": id } })).await;
            });
        }
    }
}

/// The one reader of the driver's output: each response goes to the request with its `id`. It ends when the driver closes its output or
/// sends something that is not a frame (no `Content-Length`, stray output): everyone still waiting then gets the reason, and so does every later request.
/// A frame that is whole but whose body cannot be read fails only its own request (`unreadable`) and the reader goes on.
async fn read_replies(mut stdout: impl AsyncBufRead + Unpin, waiting: Waiting) {
    let reason = loop {
        let body = match read_body(&mut stdout).await {
            Ok(body) => body,
            Err(HostError::Closed(reason)) => break reason,
            Err(other) => break other.to_string(),
        };
        let msg = match serde_json::from_slice::<Value>(&body) {
            Ok(msg) => msg,
            Err(e) => {
                unreadable(&waiting, &body, &e);
                continue;
            }
        };
        // a notification or a request from the driver: not part of protocol 1
        let Some(id) = msg
            .get("id")
            .and_then(Value::as_u64)
            .filter(|_| msg.get("method").is_none())
        else {
            continue;
        };
        let waiter = waiting
            .lock()
            .unwrap()
            .as_mut()
            .and_then(|waiting| waiting.remove(&id));
        if let Some(tx) = waiter {
            let _ = tx.send(reply_of(&msg));
        } // else: an answer to a request that timed out or was cancelled
    };
    let gone = waiting.lock().unwrap().take();
    for (_, tx) in gone.into_iter().flatten() {
        let _ = tx.send(Err(HostError::Closed(reason.clone())));
    }
}

/// A well-framed body that is not readable JSON. The request it answers gets the error, so the user sees *that* request fail and the driver goes on.
/// Which request: the `id` read out of the raw text when there is one; else, when exactly one request is waiting, that one; else nobody can be told
/// apart, the error is logged, and each request still waiting is answered, or times out, on its own.
fn unreadable(waiting: &Waiting, body: &[u8], error: &serde_json::Error) {
    let id = salvage_id(body);
    tracing::warn!(
        "the driver sent an answer that could not be read ({error}); its request is {}",
        id.map_or("not known".to_string(), |id| id.to_string())
    );
    let mut guard = waiting.lock().unwrap();
    let Some(map) = guard.as_mut() else { return };
    let id = id.or_else(|| (map.len() == 1).then(|| *map.keys().next().expect("one entry")));
    if let Some(tx) = id.and_then(|id| map.remove(&id)) {
        let _ = tx.send(Err(HostError::BadAnswer(error.to_string())));
    }
}

/// The numeric `"id"` of a response whose body does not parse (too deep, cut, not JSON after it). The first `"id":` followed by digits: a quote inside a
/// JSON string is always escaped, so the unescaped text `"id":` is a key, and the driver writes the response's own `id` before its `result`.
fn salvage_id(body: &[u8]) -> Option<u64> {
    const KEY: &[u8] = b"\"id\"";
    let mut from = 0;
    while let Some(at) = body[from..].windows(KEY.len()).position(|w| w == KEY) {
        let mut i = from + at + KEY.len();
        while body.get(i).is_some_and(|b| b.is_ascii_whitespace()) {
            i += 1;
        }
        if body.get(i) == Some(&b':') {
            i += 1;
            while body.get(i).is_some_and(|b| b.is_ascii_whitespace()) {
                i += 1;
            }
            let digits = body[i..].iter().take_while(|b| b.is_ascii_digit()).count();
            if digits > 0 {
                return std::str::from_utf8(&body[i..i + digits]).ok()?.parse().ok();
            }
        }
        from += at + KEY.len();
    }
    None
}

fn reply_of(msg: &Value) -> Reply {
    match msg.get("error") {
        Some(e) => Err(HostError::Remote {
            code: e["code"].as_i64().unwrap_or(0),
            message: e["message"].as_str().unwrap_or("").to_string(),
        }),
        None => Ok(msg["result"].clone()),
    }
}

/// The extension of a repo or file path, as it is written (`"py"`). `None` for a file without one. Compared exactly, as the scan always did:
/// `.PY` is not a `.py` file (docs/23 §5 does not say otherwise).
pub fn extension_of(file: &str) -> Option<&str> {
    let name = file.rsplit('/').next().unwrap_or(file);
    let (stem, extension) = name.rsplit_once('.')?;
    (!stem.is_empty() && !extension.is_empty()).then_some(extension)
}

/// What the host says about one driver it was given (`vnoc/languages`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Language {
    /// the driver's own name; for one that never answered its handshake, the name of its file without `vnoc-driver-`
    pub name: String,
    pub version: String,
    pub path: PathBuf,
    /// the extensions it claimed, without the dot, whether or not it won them (`warnings` says which it lost)
    pub extensions: Vec<String>,
    /// the folder names it asks the scan to skip
    pub skip_dirs: Vec<String>,
    pub capabilities: BTreeMap<String, bool>,
    /// how long a call tree may take when the driver loads the project first (`callTreeSeconds`); `None` for one that answers quickly
    pub call_tree_seconds: Option<u32>,
    pub state: LanguageState,
    /// why part of what it said is not used (an extension another driver won)
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LanguageState {
    Running,
    /// it did not start, or it stopped: the reason. It is started again by the next request for one of its files.
    Failed(String),
}

/// How a host treats the drivers it was given. The default is the server's: a failed driver is tried again, its stderr is the core's own.
#[derive(Debug, Clone, Copy, Default)]
pub struct Mode {
    /// a driver that failed to start, or stopped, is not started again by this host (a CLI command lives for one run)
    pub once: bool,
    /// the drivers' stderr is kept (the last lines explain a failed handshake) and not shown
    pub keep_stderr: bool,
}

/// One driver the host was given.
struct Slot {
    path: PathBuf,
    mode: Mode,
    state: tokio::sync::Mutex<SlotState>,
    /// how a test starts a stand-in driver instead of a process
    #[cfg(test)]
    starter: Option<Starter>,
}

#[cfg(test)]
type Starter = Arc<
    dyn Fn() -> std::pin::Pin<
            Box<dyn std::future::Future<Output = Result<DriverClient, HostError>> + Send>,
        > + Send
        + Sync,
>;

#[derive(Default)]
struct SlotState {
    client: Option<Arc<DriverClient>>,
    /// What the last handshake that was usable said. Kept when the driver stops: its extensions stay its own, and it is started again for them.
    info: Option<InitializeResult>,
    /// Why there is no running driver: it did not start, or it stopped.
    error: Option<String>,
    warnings: Vec<String>,
    /// a start was tried (whatever came of it)
    tried: bool,
}

impl Slot {
    fn new(path: PathBuf, mode: Mode) -> Slot {
        Slot {
            path,
            mode,
            state: tokio::sync::Mutex::default(),
            #[cfg(test)]
            starter: None,
        }
    }

    /// The running driver, started (again) when there is none. A driver whose handshake has no `files` is not used.
    async fn client(&self) -> Result<Arc<DriverClient>, HostError> {
        let mut state = self.state.lock().await;
        if let Some(client) = state.client.as_ref() {
            return Ok(client.clone());
        }
        if self.mode.once && state.tried {
            return Err(HostError::FailedBefore(
                state
                    .error
                    .clone()
                    .unwrap_or_else(|| "the driver stopped".to_string()),
            ));
        }
        state.tried = true;
        #[cfg(test)]
        let start = match &self.starter {
            Some(starter) => starter().await,
            None => DriverClient::start_with(&self.path, self.mode.keep_stderr).await,
        };
        #[cfg(not(test))]
        let start = DriverClient::start_with(&self.path, self.mode.keep_stderr).await;
        let started = start.and_then(|client| {
            if client.info.files.is_some() {
                Ok(client)
            } else {
                Err(HostError::Unusable(format!(
                    "`{}` does not say which files it owns (`files.extensions`)",
                    client.info.name
                )))
            }
        });
        match started {
            Ok(client) => {
                let client = Arc::new(client);
                tracing::info!(
                    "driver `{}` {} started from {}",
                    client.info.name,
                    client.info.version,
                    self.path.display()
                );
                state.info = Some(client.info.clone());
                state.error = None;
                state.client = Some(client.clone());
                Ok(client)
            }
            Err(e) => {
                // the one `warn` is `start_all`'s; a start made by a request is for the log's detail
                tracing::info!("driver at {} is not used: {e}", self.path.display());
                state.error = Some(e.to_string());
                Err(e)
            }
        }
    }

    /// Drops `broken`, unless another request has already replaced it with a new driver.
    async fn forget(&self, broken: &Arc<DriverClient>, reason: String) {
        let mut state = self.state.lock().await;
        if state
            .client
            .as_ref()
            .is_some_and(|current| Arc::ptr_eq(current, broken))
        {
            state.client = None;
            state.error = Some(reason);
        }
    }
}

/// Which slot owns which extension: fixed by `start_all` from what the handshakes said.
#[derive(Default)]
struct Routes {
    by_extension: HashMap<String, usize>,
    /// the folder names every driver that answered asks the scan to skip (`files.skipDirs`)
    skip_dirs: BTreeSet<String>,
}

/// The drivers it was given, and which of them owns which extension (docs/23 §5). Many requests may be in flight on each at once. A request goes
/// to the driver of its file's extension; a driver that breaks is dropped alone, and started again by the next request for one of its files.
#[derive(Default)]
pub struct DriverHost {
    mode: Mutex<Mode>,
    slots: Mutex<Vec<Arc<Slot>>>,
    /// `None` until `start_all` has run for the current slots
    routes: Mutex<Option<Arc<Routes>>>,
    /// whether the opened folder may choose programs that are run; the project holds the same one
    trust: Trust,
}

impl DriverHost {
    /// The drivers to run, in place of any given before. Nothing is started: `start_all` does (or the first request).
    pub fn set_paths(&self, paths: Vec<PathBuf>) {
        let mode = *self.mode.lock().unwrap();
        *self.slots.lock().unwrap() = paths
            .into_iter()
            .map(|p| Arc::new(Slot::new(p, mode)))
            .collect();
        *self.routes.lock().unwrap() = None;
    }

    /// Whether the person trusts the opened folder: the editor says what VS Code says, a command is run by a person in that folder.
    pub fn set_trusted(&self, trusted: bool) {
        self.trust.set(trusted);
    }

    /// What [`set_trusted`](DriverHost::set_trusted) sets, for the project that is opened beside this host.
    pub fn trust(&self) -> Trust {
        self.trust.clone()
    }

    /// How the drivers given by the next `set_paths` are run.
    pub fn set_mode(&self, mode: Mode) {
        *self.mode.lock().unwrap() = mode;
    }

    /// One driver, or none: `set_paths` with a list of one.
    pub fn set_path(&self, path: Option<PathBuf>) {
        self.set_paths(path.into_iter().collect());
    }

    fn slots(&self) -> Vec<Arc<Slot>> {
        self.slots.lock().unwrap().clone()
    }

    /// Starts every driver that is not running, all at once, reads their handshakes, and decides who owns which extension: sorted by the driver's
    /// name, the first claim wins and a later one is a warning (in the log and in that driver's `languages` entry). Never fails: a driver that
    /// could not start says why in `languages`.
    pub async fn start_all(&self) {
        let slots = self.slots();
        let mut starting = tokio::task::JoinSet::new();
        for slot in &slots {
            let slot = slot.clone();
            starting.spawn(async move {
                // one `warn` per driver that could not start, per call (the server's output channel shows it). A once-only host (a command)
                // leaves it to the `info` line of the start itself: a command that works says nothing on stderr
                match slot.client().await {
                    Err(e) if !slot.mode.once => {
                        tracing::warn!("driver at {} is not used: {e}", slot.path.display())
                    }
                    _ => {}
                }
            });
        }
        while starting.join_next().await.is_some() {}

        let mut claimed: Vec<(String, usize, Vec<String>)> = Vec::new();
        let mut skip_dirs = BTreeSet::new();
        for (at, slot) in slots.iter().enumerate() {
            let mut state = slot.state.lock().await;
            state.warnings.clear();
            if let Some(info) = &state.info {
                let extensions = info.files.as_ref().map_or(vec![], |f| f.extensions.clone());
                claimed.push((info.name.clone(), at, extensions));
                if let Some(files) = &info.files {
                    skip_dirs.extend(files.skip_dirs.iter().cloned());
                }
            }
        }
        claimed.sort();
        let mut routes = Routes {
            skip_dirs,
            ..Routes::default()
        };
        for (name, at, extensions) in claimed {
            for extension in extensions {
                match routes.by_extension.get(&extension) {
                    Some(&owner) => {
                        let owner_name = slots[owner]
                            .state
                            .lock()
                            .await
                            .info
                            .as_ref()
                            .map(|i| i.name.clone())
                            .unwrap_or_default();
                        let warning = format!(
                            "`.{extension}` files go to `{owner_name}`, which is first by name: `{name}` claims them too and does not get them"
                        );
                        tracing::warn!("{warning}");
                        slots[at].state.lock().await.warnings.push(warning);
                    }
                    None => {
                        routes.by_extension.insert(extension, at);
                    }
                }
            }
        }
        *self.routes.lock().unwrap() = Some(Arc::new(routes));
    }

    async fn routes(&self) -> Arc<Routes> {
        let known = self.routes.lock().unwrap().clone();
        match known {
            Some(routes) => routes,
            None => {
                self.start_all().await;
                self.routes.lock().unwrap().clone().unwrap_or_default()
            }
        }
    }

    /// The extensions some driver owns (without the dot): what the scan collects. Empty before `start_all`.
    pub fn extensions(&self) -> BTreeSet<String> {
        self.routes
            .lock()
            .unwrap()
            .as_ref()
            .map(|r| r.by_extension.keys().cloned().collect())
            .unwrap_or_default()
    }

    /// The folder names some driver asks the scan to skip (`files.skipDirs`), whatever the language of the files in them. Empty before `start_all`.
    pub fn skip_dirs(&self) -> BTreeSet<String> {
        self.routes
            .lock()
            .unwrap()
            .as_ref()
            .map(|r| r.skip_dirs.clone())
            .unwrap_or_default()
    }

    /// The driver that owns `file`'s extension.
    async fn slot_for(&self, file: &str) -> Result<Arc<Slot>, HostError> {
        let slots = self.slots();
        if slots.is_empty() {
            return Err(HostError::NotConfigured);
        }
        let routes = self.routes().await;
        let extension = extension_of(file);
        extension
            .and_then(|e| routes.by_extension.get(e))
            .and_then(|&at| slots.get(at).cloned())
            .ok_or_else(|| HostError::NoDriverFor(extension.map(str::to_string)))
    }

    /// What the driver of `file` says it can do, running or not; empty when no driver owns the file.
    pub async fn capabilities_for(&self, file: &str) -> BTreeMap<String, bool> {
        let Ok(slot) = self.slot_for(file).await else {
            return BTreeMap::new();
        };
        let state = slot.state.lock().await;
        state
            .info
            .as_ref()
            .map(|i| i.capabilities.clone())
            .unwrap_or_default()
    }

    /// Whether the driver of `file` loads the project before it answers a call tree (it says `callTreeSeconds`).
    pub async fn loads_first(&self, file: &str) -> bool {
        let Ok(slot) = self.slot_for(file).await else {
            return false;
        };
        let state = slot.state.lock().await;
        state
            .info
            .as_ref()
            .is_some_and(|i| i.call_tree_seconds.is_some())
    }

    /// What the running drivers can do: a method is there when any of them has it. For a reader that has one list (the structure answer's).
    pub async fn capabilities(&self) -> BTreeMap<String, bool> {
        let mut all = BTreeMap::new();
        for slot in self.slots() {
            if let Some(client) = slot.state.lock().await.client.as_ref() {
                for (method, has) in &client.info.capabilities {
                    *all.entry(method.clone()).or_insert(false) |= *has;
                }
            }
        }
        all
    }

    /// Every driver the host was given, by name: what it says, and whether it runs (`vnoc/languages`).
    pub async fn languages(&self) -> Vec<Language> {
        let mut languages = Vec::new();
        for slot in self.slots() {
            let state = slot.state.lock().await;
            let running = state.client.is_some();
            let language_state = if running {
                LanguageState::Running
            } else {
                LanguageState::Failed(
                    state
                        .error
                        .clone()
                        .unwrap_or_else(|| "not started".to_string()),
                )
            };
            languages.push(match &state.info {
                Some(info) => Language {
                    name: info.name.clone(),
                    version: info.version.clone(),
                    path: slot.path.clone(),
                    extensions: info.files.as_ref().map_or(vec![], |f| f.extensions.clone()),
                    skip_dirs: info.files.as_ref().map_or(vec![], |f| f.skip_dirs.clone()),
                    capabilities: info.capabilities.clone(),
                    call_tree_seconds: info.call_tree_seconds,
                    state: language_state,
                    warnings: state.warnings.clone(),
                },
                None => Language {
                    name: slot
                        .path
                        .file_stem()
                        .and_then(|s| s.to_str())
                        .map(|s| s.strip_prefix("vnoc-driver-").unwrap_or(s))
                        .unwrap_or_default()
                        .to_string(),
                    version: String::new(),
                    path: slot.path.clone(),
                    extensions: vec![],
                    skip_dirs: vec![],
                    capabilities: BTreeMap::new(),
                    call_tree_seconds: None,
                    state: language_state,
                    warnings: state.warnings.clone(),
                },
            });
        }
        languages.sort_by(|a, b| (&a.name, &a.path).cmp(&(&b.name, &b.path)));
        languages
    }

    /// The outline of one file (repo path relative to `root`), starting its driver on first use.
    pub async fn outline(&self, root: &Path, file: &str) -> Result<OutlineResult, HostError> {
        self.with_client(file, |client| async move {
            client.outline_file(root, file).await
        })
        .await
    }

    /// The outline of this text, a buffer of `file`. Nothing is cached: the text is the editor's buffer, and it changes with every keystroke.
    pub async fn outline_text(
        &self,
        root: &Path,
        file: &str,
        text: &str,
    ) -> Result<OutlineResult, HostError> {
        let text = text.to_string();
        self.with_client(file, |client| async move {
            client.outline_text(root, file, &text).await
        })
        .await
    }

    /// Where the ID lines go in `params.text`, the editor's buffer of `file`.
    pub async fn plan_ids(
        &self,
        file: &str,
        params: &PlanIdsParams,
    ) -> Result<PlanIdsResult, HostError> {
        self.with_client(file, |client| async move { client.plan_ids(params).await })
            .await
    }

    /// Where the file's own ID comment goes in `params.text`, the editor's buffer of `file`.
    pub async fn plan_file_id(
        &self,
        file: &str,
        params: &PlanFileIdParams,
    ) -> Result<PlanFileIdResult, HostError> {
        self.with_client(
            file,
            |client| async move { client.plan_file_id(params).await },
        )
        .await
    }

    /// The calls made by one def of `params.file`: unmerged, as its driver gives them.
    ///
    /// Every call tree request the core makes passes here, so this is where a folder that is not trusted is refused (docs/43 §4.2): a driver that says
    /// `runsTools` is sent nothing.
    pub async fn call_tree(&self, params: &CallTreeParams) -> Result<CallTreeResult, HostError> {
        let trusted = self.trust.is_given();
        self.with_client(&params.file, |client| async move {
            if client.info.runs_tools && !trusted {
                return Err(HostError::Untrusted);
            }
            client.call_tree(params).await
        })
        .await
    }

    /// Runs `request` on the driver of `file`. An error from the driver about this request is returned as is, and so is a timeout (the driver has
    /// been told to cancel, and other requests may be running on it). A broken connection drops that driver alone (its process dies with it) and the
    /// next request for one of its files starts a new one.
    async fn with_client<T, Fut: std::future::Future<Output = Result<T, HostError>>>(
        &self,
        file: &str,
        request: impl FnOnce(Arc<DriverClient>) -> Fut,
    ) -> Result<T, HostError> {
        let slot = self.slot_for(file).await?;
        let client = slot.client().await?;
        let result = request(client.clone()).await;
        if let Err(e @ (HostError::Io(_) | HostError::Protocol(_) | HostError::Closed(_))) = &result
        {
            slot.forget(&client, e.to_string()).await;
        }
        result
    }
}

/// One frame's body, read whole. The framing errors here (stray output, no `Content-Length`, a closed pipe) are fatal: after them nothing says where the
/// next frame starts.
async fn read_body(stdout: &mut (impl AsyncBufRead + Unpin)) -> Result<Vec<u8>, HostError> {
    let mut len: Option<usize> = None;
    loop {
        let mut line = String::new();
        if stdout.read_line(&mut line).await? == 0 {
            return Err(HostError::Closed("it closed its output".into()));
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        match line.strip_prefix("Content-Length:") {
            Some(n) => len = n.trim().parse().ok(),
            None => {
                return Err(HostError::Protocol(format!(
                    "stray output on the driver's stdout: {line:?}"
                )));
            }
        }
    }
    let len = len.ok_or_else(|| HostError::Protocol("a frame without Content-Length".into()))?;
    let mut buf = vec![0u8; len];
    stdout.read_exact(&mut buf).await?;
    Ok(buf)
}

/// A frame as JSON: framing errors as `read_body`'s, and a body that does not parse is `Protocol` (only the tests read frames this way; the reader
/// of the driver's answers treats an unreadable body as one failed request).
#[cfg(test)]
async fn read_frame(stdout: &mut (impl AsyncBufRead + Unpin)) -> Result<Value, HostError> {
    serde_json::from_slice(&read_body(stdout).await?)
        .map_err(|e| HostError::Protocol(e.to_string()))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use tokio::io::{DuplexStream, ReadHalf, WriteHalf, split};

    /// The driver's side of the pipes: a stand-in that reads the core's frames and answers as the test says.
    pub(crate) struct Fake {
        from_core: BufReader<ReadHalf<DuplexStream>>,
        to_core: WriteHalf<DuplexStream>,
    }

    impl Fake {
        pub(crate) async fn read(&mut self) -> Value {
            read_frame(&mut self.from_core)
                .await
                .expect("the core sent a frame")
        }

        async fn write(&mut self, message: Value) {
            let body = serde_json::to_vec(&message).unwrap();
            self.to_core
                .write_all(format!("Content-Length: {}\r\n\r\n", body.len()).as_bytes())
                .await
                .unwrap();
            self.to_core.write_all(&body).await.unwrap();
            self.to_core.flush().await.unwrap();
        }

        /// A frame whose body is these bytes, whatever they are.
        async fn write_raw(&mut self, body: &[u8]) {
            self.to_core
                .write_all(format!("Content-Length: {}\r\n\r\n", body.len()).as_bytes())
                .await
                .unwrap();
            self.to_core.write_all(body).await.unwrap();
            self.to_core.flush().await.unwrap();
        }

        pub(crate) async fn answer(&mut self, id: &Value, result: Value) {
            self.write(json!({ "jsonrpc": "2.0", "id": id, "result": result }))
                .await;
        }

        /// `initialize`, then `initialized`; `extra` are keys added to what the driver says of itself.
        async fn handshake(&mut self, extra: Value) {
            let init = self.read().await;
            assert_eq!(init["method"], "initialize");
            let capabilities =
                json!({ "outline": true, "ids.plan": true, "ids.file": true, "callTree": true });
            let mut said = json!({ "protocol": PROTOCOL_VERSION, "name": "fake", "version": "0", "capabilities": capabilities, "files": { "extensions": ["fake"] } });
            for (key, value) in extra.as_object().into_iter().flatten() {
                said[key] = value.clone();
            }
            self.answer(&init["id"], said).await;
            assert_eq!(self.read().await["method"], "initialized");
        }
    }

    pub(crate) async fn connected() -> (Arc<DriverClient>, Fake) {
        connected_saying(json!({})).await
    }

    /// As [`connected`], with a driver that says these keys of itself too.
    pub(crate) async fn connected_saying(extra: Value) -> (Arc<DriverClient>, Fake) {
        let (core_out, fake_in) = tokio::io::duplex(64 * 1024);
        let (fake_out, core_in) = tokio::io::duplex(64 * 1024);
        let (from_core, _) = split(fake_in);
        let (_, to_core) = split(fake_out);
        let mut fake = Fake {
            from_core: BufReader::new(from_core),
            to_core,
        };
        let (client, ()) = tokio::join!(
            async {
                DriverClient::connect(core_out, core_in, None)
                    .await
                    .expect("the handshake works")
            },
            fake.handshake(extra)
        );
        (Arc::new(client), fake)
    }

    /// A host with one slot per client, each already running and owning what its handshake said.
    pub(crate) async fn preset(host: &DriverHost, clients: Vec<Arc<DriverClient>>) {
        let mut slots = Vec::new();
        let mut routes = Routes::default();
        for (at, client) in clients.into_iter().enumerate() {
            let slot = Slot::new(PathBuf::from(format!("driver-{at}")), Mode::default());
            for extension in &client.info.files.as_ref().unwrap().extensions {
                routes.by_extension.entry(extension.clone()).or_insert(at);
            }
            *slot.state.lock().await = SlotState {
                info: Some(client.info.clone()),
                client: Some(client),
                ..SlotState::default()
            };
            slots.push(Arc::new(slot));
        }
        *host.slots.lock().unwrap() = slots;
        *host.routes.lock().unwrap() = Some(Arc::new(routes));
    }

    /// The running driver of the host's first slot.
    async fn held(host: &DriverHost) -> Option<Arc<DriverClient>> {
        let slot = host.slots()[0].clone();
        slot.state.lock().await.client.clone()
    }

    fn asked(n: u32) -> Value {
        json!({ "n": n })
    }

    /// docs/30 §4.8, docs/43 §4.5: an editor buffer goes to the driver with the name of its file, so a language that reads `.tsx` and `.ts`
    /// differently can tell them apart, and with the root, so a language whose settings live in the project (Rust's edition) can find them.
    #[tokio::test]
    async fn an_outline_of_text_names_its_file_and_its_root() {
        let (client, mut fake) = connected().await;
        let asked = {
            let client = client.clone();
            tokio::spawn(async move {
                client
                    .outline_text(Path::new("/p"), "src/ui/a.tsx", "let a;")
                    .await
            })
        };
        let frame = fake.read().await;
        assert_eq!(frame["method"], method::OUTLINE);
        assert_eq!(
            frame["params"],
            json!({ "text": "let a;", "root": "/p", "file": "src/ui/a.tsx" })
        );
        fake.answer(
            &frame["id"],
            json!({ "defs": [], "file_id": null, "syntax_errors": [] }),
        )
        .await;
        asked.await.unwrap().expect("answered");
    }

    fn a_tree_asked_of(
        client: &Arc<DriverClient>,
    ) -> JoinHandle<Result<CallTreeResult, HostError>> {
        let client = client.clone();
        tokio::spawn(async move {
            client
                .call_tree(&CallTreeParams {
                    root: "/p".into(),
                    file: "a.fake".into(),
                    entry: vnoc_driver_protocol::CallEntry {
                        qualname: "f".into(),
                        occurrence: 1,
                    },
                    depth: None,
                    background: false,
                })
                .await
        })
    }

    fn a_tree() -> Value {
        json!({ "root": { "target": { "file": "a.fake", "qualname": "f", "occurrence": 1, "kind": "function", "id": null }, "call_site": null } })
    }

    /// docs/43 §4.3: a language that loads its project first says how long a tree may take, and the core waits that long.
    #[tokio::test(start_paused = true)]
    async fn a_tree_that_takes_longer_than_the_cores_wait_arrives_from_a_driver_that_said_so() {
        let (client, mut fake) = connected_saying(json!({ "callTreeSeconds": 120 })).await;
        let asked = a_tree_asked_of(&client);
        let frame = fake.read().await;
        tokio::time::sleep(Duration::from_secs(100)).await;
        fake.answer(&frame["id"], a_tree()).await;
        assert_eq!(asked.await.unwrap().unwrap().root.target.qualname, "f");

        // past what it said: the project is still being loaded, and the driver is told to stop answering this one
        let asked = a_tree_asked_of(&client);
        fake.read().await;
        let refused = asked.await.unwrap().unwrap_err();
        assert!(matches!(refused, HostError::StillLoading(120)), "{refused}");
        assert_eq!(
            refused.to_string(),
            "the project is still being loaded (no answer in 120 s): try again"
        );
        assert_eq!(fake.read().await["method"], "$/cancelRequest");
    }

    /// A driver that says nothing keeps the core's 30 s and its words; one that says less than that is waited for the 30 s all the same.
    #[tokio::test(start_paused = true)]
    async fn a_tree_of_any_other_driver_is_waited_for_thirty_seconds() {
        let (client, mut fake) = connected().await;
        let started = tokio::time::Instant::now();
        let asked = a_tree_asked_of(&client);
        fake.read().await;
        let refused = asked.await.unwrap().unwrap_err();
        assert!(matches!(refused, HostError::Timeout(_)), "{refused}");
        assert_eq!(started.elapsed().as_secs(), 30);

        let (client, mut fake) = connected_saying(json!({ "callTreeSeconds": 5 })).await;
        let asked = a_tree_asked_of(&client);
        let frame = fake.read().await;
        tokio::time::sleep(Duration::from_secs(20)).await;
        fake.answer(&frame["id"], a_tree()).await;
        assert!(asked.await.unwrap().is_ok());
    }

    #[tokio::test]
    async fn two_requests_answered_in_reverse_order_each_get_their_own_answer() {
        let (client, mut fake) = connected().await;
        let ask = |n: u32| {
            let client = client.clone();
            tokio::spawn(async move { client.call::<Value>(method::OUTLINE, &asked(n)).await })
        };
        let (one, two) = (ask(1), ask(2));

        let (first, second) = (fake.read().await, fake.read().await);
        assert_ne!(first["id"], second["id"]);
        // the later request is answered first; each answer carries the `n` of the request it belongs to
        for request in [&second, &first] {
            fake.answer(&request["id"], json!({ "echo": request["params"]["n"] }))
                .await;
        }

        assert_eq!(one.await.unwrap().unwrap(), json!({ "echo": 1 }));
        assert_eq!(two.await.unwrap().unwrap(), json!({ "echo": 2 }));
    }

    #[tokio::test]
    async fn a_request_that_times_out_is_cancelled_and_its_late_answer_is_ignored() {
        let (client, mut fake) = connected().await;
        let slow = client
            .wire
            .request(method::OUTLINE, &asked(1), Duration::from_millis(50))
            .await;
        assert!(
            matches!(slow, Err(HostError::Timeout(m)) if m == method::OUTLINE),
            "{slow:?}"
        );

        let request = fake.read().await;
        let cancel = fake.read().await;
        assert_eq!(
            (
                cancel["method"].as_str(),
                &cancel["params"]["id"],
                cancel.get("id")
            ),
            (Some("$/cancelRequest"), &request["id"], None),
            "a notification naming the request"
        );
        assert!(
            client
                .wire
                .waiting
                .lock()
                .unwrap()
                .as_ref()
                .unwrap()
                .is_empty(),
            "nothing is waiting any more"
        );

        // the answer comes anyway, then the answer to the next request: only the second is used
        fake.answer(&request["id"], json!("late")).await;
        let next = tokio::spawn({
            let client = client.clone();
            async move { client.call::<Value>(method::OUTLINE, &asked(2)).await }
        });
        let second = fake.read().await;
        fake.answer(&second["id"], json!("on time")).await;
        assert_eq!(next.await.unwrap().unwrap(), json!("on time"));
    }

    #[tokio::test]
    async fn a_request_whose_caller_goes_away_is_cancelled() {
        let (client, mut fake) = connected().await;
        let task = tokio::spawn({
            let client = client.clone();
            async move { client.call::<Value>(method::CALL_TREE, &asked(1)).await }
        });
        let request = fake.read().await;
        task.abort();
        let _ = task.await;

        let cancel = fake.read().await;
        assert_eq!(
            (cancel["method"].as_str(), &cancel["params"]["id"]),
            (Some("$/cancelRequest"), &request["id"])
        );
    }

    #[tokio::test]
    async fn a_driver_that_dies_fails_every_waiting_request_and_the_next_one() {
        let (client, mut fake) = connected().await;
        let ask = |n: u32| {
            let client = client.clone();
            tokio::spawn(async move { client.call::<Value>(method::OUTLINE, &asked(n)).await })
        };
        let (one, two) = (ask(1), ask(2));
        fake.read().await;
        fake.read().await;

        drop(fake); // the driver's process ends: its output closes
        for waiting in [one, two] {
            assert!(matches!(waiting.await.unwrap(), Err(HostError::Closed(_))));
        }
        let after = client.call::<Value>(method::OUTLINE, &asked(3)).await;
        assert!(matches!(after, Err(HostError::Closed(_))), "{after:?}");
    }

    #[tokio::test]
    async fn only_the_driver_that_broke_is_forgotten() {
        let (old, _fake_old) = connected().await;
        let (new, _fake_new) = connected().await;
        let host = DriverHost::default();
        preset(&host, vec![new.clone()]).await;

        let slot = host.slots()[0].clone();
        slot.forget(&old, "late".into()).await; // a late failure of the old driver must not drop the new one
        assert!(held(&host).await.is_some());
        slot.forget(&new, "gone".into()).await;
        assert!(held(&host).await.is_none());
    }

    #[tokio::test]
    async fn a_timeout_keeps_the_driver_and_a_broken_connection_drops_it() {
        let (client, mut fake) = connected().await;
        let host = DriverHost::default();
        preset(&host, vec![client]).await;

        let slow = host
            .with_client("a.fake", |client| async move {
                client
                    .wire
                    .request(method::OUTLINE, &asked(1), Duration::from_millis(50))
                    .await
            })
            .await;
        assert!(matches!(slow, Err(HostError::Timeout(_))), "{slow:?}");
        assert!(
            held(&host).await.is_some(),
            "other requests may be running on it: it stays"
        );

        // the same driver answers the next request
        let next = host.with_client("a.fake", |client| async move {
            client.call::<Value>(method::OUTLINE, &asked(2)).await
        });
        let answer = async {
            // the first request, its cancel and the second request arrive in no fixed order: answer the second
            loop {
                let frame = fake.read().await;
                if frame["method"] == method::OUTLINE && frame["params"]["n"] == 2 {
                    fake.answer(&frame["id"], json!("still here")).await;
                    break fake;
                }
            }
        };
        let (next, fake) = tokio::join!(next, answer);
        assert_eq!(next.unwrap(), json!("still here"));

        drop(fake);
        let gone = host
            .with_client("a.fake", |client| async move {
                client.call::<Value>(method::OUTLINE, &asked(3)).await
            })
            .await;
        // the write may fail before the reader has seen the driver's output close: either way the connection is broken
        assert!(
            matches!(gone, Err(HostError::Closed(_) | HostError::Io(_))),
            "{gone:?}"
        );
        assert!(
            held(&host).await.is_none(),
            "a driver that is gone is dropped, and the next request starts a new one"
        );
    }

    #[tokio::test]
    async fn a_driver_that_stops_reading_fails_the_request_in_time_and_is_dropped() {
        let (client, _fake) = connected().await; // the fake never reads again, so a request bigger than the pipe cannot be written
        let host = DriverHost::default();
        preset(&host, vec![client]).await;

        let big = json!({ "pad": "x".repeat(200_000) });
        let stuck = host.with_client("a.fake", |client| async move {
            client
                .wire
                .request(method::OUTLINE, &big, Duration::from_millis(50))
                .await
        });
        let stuck = tokio::time::timeout(Duration::from_secs(5), stuck)
            .await
            .expect("the limit covers the write: it does not hang");
        assert!(matches!(stuck, Err(HostError::Closed(_))), "{stuck:?}");
        assert!(
            held(&host).await.is_none(),
            "nothing else would end a driver that is stuck"
        );
    }

    #[test]
    fn a_call_tree_is_given_more_time_than_an_outline() {
        let limits: Vec<_> = [
            method::OUTLINE,
            method::PLAN_IDS,
            method::PLAN_FILE_ID,
            method::CALL_TREE,
        ]
        .map(timeout_of)
        .into();
        assert_eq!(
            limits,
            [
                REQUEST_TIMEOUT,
                REQUEST_TIMEOUT,
                REQUEST_TIMEOUT,
                CALL_TREE_TIMEOUT
            ]
        );
        assert_eq!(
            (REQUEST_TIMEOUT.as_secs(), CALL_TREE_TIMEOUT.as_secs()),
            (10, 30)
        );
    }

    // ── one unreadable answer fails its request, not the driver ─────────────────────────────────────────────────────────

    /// A host that holds this connected client, as `with_client` needs.
    async fn hosted() -> (DriverHost, Arc<DriverClient>, Fake) {
        let (client, fake) = connected().await;
        let host = DriverHost::default();
        preset(&host, vec![client.clone()]).await;
        (host, client, fake)
    }

    /// The next request is answered, on the same driver (the pointer is the one that was there, and nothing was started again).
    async fn next_request_is_answered(
        host: &DriverHost,
        client: &Arc<DriverClient>,
        fake: &mut Fake,
    ) {
        let next = host.with_client("a.fake", |c| async move {
            c.call::<Value>(method::OUTLINE, &asked(2)).await
        });
        let answer = async {
            loop {
                let frame = fake.read().await;
                if frame["method"] == method::OUTLINE && frame["params"]["n"] == 2 {
                    fake.answer(&frame["id"], json!("fine")).await;
                    break;
                }
            }
        };
        let (next, ()) = tokio::join!(next, answer);
        assert_eq!(next.unwrap(), json!("fine"));
        assert!(
            Arc::ptr_eq(&held(host).await.expect("the driver is still held"), client),
            "the same driver: it was never restarted"
        );
    }

    #[tokio::test]
    async fn a_well_framed_body_that_is_not_json_fails_its_request_with_a_readable_message_and_the_next_one_is_answered()
     {
        let (host, client, mut fake) = hosted().await;
        let first = host.with_client("a.fake", |c| async move {
            c.call::<Value>(method::OUTLINE, &asked(1)).await
        });
        let garbage = async {
            let request = fake.read().await;
            // the id is in the text, so the right request is the one that fails
            fake.write_raw(
                format!(
                    r#"{{"jsonrpc":"2.0","id":{},"result":{{ this is not json"#,
                    request["id"]
                )
                .as_bytes(),
            )
            .await;
        };
        let (first, ()) = tokio::join!(first, garbage);
        let error = first.unwrap_err();
        assert!(matches!(error, HostError::BadAnswer(_)), "{error:?}");
        assert!(
            error
                .to_string()
                .starts_with("the driver's answer could not be read: "),
            "{error}"
        );
        next_request_is_answered(&host, &client, &mut fake).await;
    }

    #[tokio::test]
    async fn a_body_with_no_id_fails_the_one_request_that_is_waiting_and_the_driver_goes_on() {
        let (host, client, mut fake) = hosted().await;
        let first = host.with_client("a.fake", |c| async move {
            c.call::<Value>(method::OUTLINE, &asked(1)).await
        });
        let garbage = async {
            fake.read().await;
            fake.write_raw(b"not json at all").await;
        };
        let (first, ()) = tokio::join!(first, garbage);
        assert!(matches!(first, Err(HostError::BadAnswer(_))), "{first:?}");
        next_request_is_answered(&host, &client, &mut fake).await;
    }

    #[tokio::test]
    async fn with_two_requests_waiting_a_body_with_no_id_cannot_say_which_so_both_keep_waiting_for_their_own_answers()
     {
        let (client, mut fake) = connected().await;
        let ask = |n: u32| {
            let client = client.clone();
            tokio::spawn(async move { client.call::<Value>(method::OUTLINE, &asked(n)).await })
        };
        let (one, two) = (ask(1), ask(2));
        let (a, b) = (fake.read().await, fake.read().await);
        fake.write_raw(b"{ nonsense").await;
        fake.answer(&a["id"], json!("a")).await;
        fake.answer(&b["id"], json!("b")).await;
        let mut answers = vec![one.await.unwrap().unwrap(), two.await.unwrap().unwrap()];
        answers.sort_by_key(|v| v.as_str().unwrap().to_string());
        assert_eq!(
            answers,
            [json!("a"), json!("b")],
            "neither was failed for something it did not cause"
        );
    }

    #[tokio::test]
    async fn an_answer_nested_deeper_than_the_parser_allows_fails_its_request_and_not_the_driver() {
        // the real case: a call tree of a long chain (valid JSON, 200 levels): serde_json's limit is 128
        let (host, client, mut fake) = hosted().await;
        let first = host.with_client("a.fake", |c| async move {
            c.call::<Value>(method::CALL_TREE, &asked(1)).await
        });
        let deep = async {
            let request = fake.read().await;
            let body = format!(
                r#"{{"jsonrpc":"2.0","id":{},"result":{}{}}}"#,
                request["id"],
                "[".repeat(200),
                "]".repeat(200)
            );
            fake.write_raw(body.as_bytes()).await;
        };
        let (first, ()) = tokio::join!(first, deep);
        let error = first.unwrap_err();
        assert!(
            matches!(&error, HostError::BadAnswer(m) if m.contains("recursion limit")),
            "{error:?}"
        );
        next_request_is_answered(&host, &client, &mut fake).await;
    }

    #[tokio::test]
    async fn an_answer_of_the_wrong_shape_is_one_bad_answer_too() {
        let (host, client, mut fake) = hosted().await;
        let first = host.with_client("a.fake", |c| async move {
            c.call::<Vec<u32>>(method::OUTLINE, &asked(1)).await
        });
        let wrong = async {
            let request = fake.read().await;
            fake.answer(&request["id"], json!("a string, not a list"))
                .await;
        };
        let (first, ()) = tokio::join!(first, wrong);
        assert!(matches!(first, Err(HostError::BadAnswer(_))), "{first:?}");
        next_request_is_answered(&host, &client, &mut fake).await;
    }

    #[tokio::test]
    async fn a_frame_without_content_length_still_ends_the_driver() {
        let (host, _client, mut fake) = hosted().await;
        let first = host.with_client("a.fake", |c| async move {
            c.call::<Value>(method::OUTLINE, &asked(1)).await
        });
        let broken = async {
            fake.read().await;
            fake.to_core.write_all(b"\r\n").await.unwrap(); // a header block with nothing in it: no Content-Length
            fake.to_core.flush().await.unwrap();
        };
        let (first, ()) = tokio::join!(first, broken);
        assert!(matches!(first, Err(HostError::Closed(_))), "{first:?}");
        assert!(
            held(&host).await.is_none(),
            "after a framing error nothing says where the next frame starts: the driver is dropped"
        );
    }

    #[tokio::test]
    async fn stray_output_on_the_drivers_stdout_still_ends_it() {
        let (host, _client, mut fake) = hosted().await;
        let first = host.with_client("a.fake", |c| async move {
            c.call::<Value>(method::OUTLINE, &asked(1)).await
        });
        let stray = async {
            fake.read().await;
            fake.to_core
                .write_all(b"hello from a print statement\r\n")
                .await
                .unwrap();
            fake.to_core.flush().await.unwrap();
        };
        let (first, ()) = tokio::join!(first, stray);
        assert!(matches!(first, Err(HostError::Closed(_))), "{first:?}");
        assert!(held(&host).await.is_none());
    }

    #[test]
    fn the_id_of_a_response_is_read_out_of_text_that_does_not_parse() {
        let table: &[(&str, Option<u64>)] = &[
            (r#"{"jsonrpc":"2.0","id":7,"result":{ oops"#, Some(7)),
            (r#"{"id" : 42 , "result": [[[["#, Some(42)),
            (r#"{"result":"x","id":9"#, Some(9)),
            (
                r#"{"jsonrpc":"2.0","result":"has \"id\":5 inside a string"#,
                None,
            ),
            (r#"{"id":"a-string-id"}"#, None),
            (r#"{"id":null,"error":{"code":1}"#, None),
            ("not json", None),
            ("", None),
        ];
        for (body, expected) in table {
            assert_eq!(salvage_id(body.as_bytes()), *expected, "{body}");
        }
    }

    // ── several drivers (docs/23 §5) ────────────────────────────────────────────────────────────────────────────────────

    /// How a stand-in driver behaves, and how often it was started.
    #[derive(Clone, Default)]
    struct Script {
        /// the extensions it announces; `None`: it announces no `files` at all
        extensions: Option<&'static [&'static str]>,
        /// the folder names it asks the scan to skip (`files.skipDirs`); none: it says no such key
        skip_dirs: &'static [&'static str],
        /// the first start fails to spawn
        fails_to_start: bool,
        /// the first driver started stops when its first request arrives
        dies_on_first_request: bool,
        starts: Arc<std::sync::atomic::AtomicUsize>,
    }

    /// A stand-in driver that answers every outline with one def named like the driver, so the test sees who answered.
    async fn stand_in(name: &'static str, script: &Script, first: bool) -> DriverClient {
        let (core_out, fake_in) = tokio::io::duplex(64 * 1024);
        let (fake_out, core_in) = tokio::io::duplex(64 * 1024);
        let (from_core, _) = split(fake_in);
        let (_, to_core) = split(fake_out);
        let mut fake = Fake {
            from_core: BufReader::new(from_core),
            to_core,
        };
        let (extensions, skip_dirs, dies) = (
            script.extensions,
            script.skip_dirs,
            script.dies_on_first_request && first,
        );
        tokio::spawn(async move {
            let init = fake.read().await;
            let mut result = json!({ "protocol": PROTOCOL_VERSION, "name": name, "version": "1", "capabilities": { "outline": true, "callTree": name == "bend" } });
            if let Some(extensions) = extensions {
                result["files"] = json!({ "extensions": extensions });
                if !skip_dirs.is_empty() {
                    result["files"]["skipDirs"] = json!(skip_dirs);
                }
            }
            fake.answer(&init["id"], result).await;
            fake.read().await; // initialized
            while let Ok(request) = read_frame(&mut fake.from_core).await {
                if dies {
                    return;
                }
                let def = json!({ "qualname": name, "name": name, "kind": "function", "parent": "", "range": { "start": { "line": 0, "character": 0 }, "end": { "line": 0, "character": 1 } } });
                fake.answer(
                    &request["id"],
                    json!({ "defs": [def], "syntax_errors": [] }),
                )
                .await;
            }
        });
        DriverClient::connect(core_out, core_in, None)
            .await
            .expect("the handshake works")
    }

    /// A host of stand-ins, one per `(name, script)`, in this order.
    fn fleet(drivers: &[(&'static str, Script)]) -> DriverHost {
        let host = DriverHost::default();
        let slots = drivers
            .iter()
            .map(|(name, script)| {
                let (name, script) = (*name, script.clone());
                let mut slot = Slot::new(
                    PathBuf::from(format!("vnoc-driver-{name}")),
                    Mode::default(),
                );
                slot.starter = Some(Arc::new(move || {
                    let script = script.clone();
                    Box::pin(async move {
                        let time = script
                            .starts
                            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        if script.fails_to_start && time == 0 {
                            return Err(HostError::Spawn(std::io::Error::other("no such file")));
                        }
                        Ok(stand_in(name, &script, time == 0).await)
                    })
                }));
                Arc::new(slot)
            })
            .collect();
        *host.slots.lock().unwrap() = slots;
        host
    }

    fn script(extensions: &'static [&'static str]) -> Script {
        Script {
            extensions: Some(extensions),
            ..Script::default()
        }
    }

    /// Who answers the outline of `file`.
    async fn answered_by(host: &DriverHost, file: &str) -> Result<String, HostError> {
        let outline = host.outline(Path::new("."), file).await?;
        Ok(outline.defs[0].qualname.clone())
    }

    #[tokio::test]
    async fn two_drivers_each_get_the_files_of_their_extensions() {
        let host = fleet(&[
            ("python", script(&["py", "pyi"])),
            ("bend", script(&["bend"])),
        ]);
        host.start_all().await;
        assert_eq!(
            host.extensions(),
            BTreeSet::from(["bend", "py", "pyi"].map(String::from))
        );
        for (file, driver) in [
            ("a.py", "python"),
            ("pkg/b.pyi", "python"),
            ("c.bend", "bend"),
            ("deep/er/d.bend", "bend"),
        ] {
            assert_eq!(answered_by(&host, file).await.unwrap(), driver, "{file}");
        }
        assert!(host.capabilities_for("c.bend").await["callTree"]);
        assert!(!host.capabilities_for("a.py").await["callTree"]);
        assert!(
            host.capabilities().await["callTree"],
            "the union: some driver has it"
        );
    }

    #[tokio::test]
    async fn the_first_request_starts_the_drivers_without_start_all() {
        let host = fleet(&[("bend", script(&["bend"]))]);
        assert_eq!(answered_by(&host, "x.bend").await.unwrap(), "bend");
    }

    #[tokio::test]
    async fn a_file_no_driver_owns_says_so_in_words() {
        let host = fleet(&[("python", script(&["py"]))]);
        let error = answered_by(&host, "notes.txt").await.unwrap_err();
        assert!(
            matches!(&error, HostError::NoDriverFor(Some(e)) if e == "txt"),
            "{error:?}"
        );
        assert_eq!(error.to_string(), "no language driver handles `.txt` files");
        let error = answered_by(&host, "Makefile").await.unwrap_err();
        assert_eq!(
            error.to_string(),
            "no language driver handles files without an extension"
        );
        // a dot file is a name, not an extension
        assert!(matches!(
            answered_by(&host, ".py").await,
            Err(HostError::NoDriverFor(None))
        ));
        // an extension is compared as it is written
        assert!(matches!(
            answered_by(&host, "A.PY").await,
            Err(HostError::NoDriverFor(Some(_)))
        ));
        // and with no driver at all, nothing is configured
        assert!(matches!(
            DriverHost::default().outline(Path::new("."), "a.py").await,
            Err(HostError::NotConfigured)
        ));
    }

    #[tokio::test]
    async fn the_folders_every_driver_asks_to_skip_are_one_set_and_each_is_reported_with_its_own() {
        let host = fleet(&[
            (
                "typescript",
                Script {
                    skip_dirs: &["node_modules", "dist"],
                    ..script(&["ts"])
                },
            ),
            ("python", script(&["py"])),
            (
                "bend",
                Script {
                    skip_dirs: &["dist"],
                    ..script(&["bend"])
                },
            ),
        ]);
        assert!(host.skip_dirs().is_empty(), "nothing before `start_all`");
        host.start_all().await;
        assert_eq!(
            host.skip_dirs(),
            BTreeSet::from(["dist", "node_modules"].map(String::from)),
            "the union over every driver, for every language"
        );
        let languages = host.languages().await;
        let by_name = |n: &str| languages.iter().find(|l| l.name == n).unwrap();
        assert_eq!(by_name("typescript").skip_dirs, ["node_modules", "dist"]);
        assert!(by_name("python").skip_dirs.is_empty());
        assert_eq!(by_name("bend").skip_dirs, ["dist"]);
    }

    #[tokio::test]
    async fn two_claims_of_one_extension_go_to_the_first_by_name_and_the_other_is_warned() {
        // given in the order zebra, alpha: the name decides, not the order
        let host = fleet(&[("zebra", script(&["x", "z"])), ("alpha", script(&["x"]))]);
        host.start_all().await;
        assert_eq!(answered_by(&host, "f.x").await.unwrap(), "alpha");
        assert_eq!(answered_by(&host, "f.z").await.unwrap(), "zebra");
        let languages = host.languages().await;
        let names: Vec<&str> = languages.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(names, ["alpha", "zebra"], "by name");
        assert!(languages[0].warnings.is_empty());
        let [warning] = &languages[1].warnings[..] else {
            panic!("one warning: {:?}", languages[1].warnings)
        };
        assert!(
            warning.contains("`.x`") && warning.contains("`alpha`"),
            "{warning}"
        );
        assert_eq!(
            languages[1].extensions,
            ["x", "z"],
            "what it claimed, whether or not it won it"
        );
    }

    #[tokio::test]
    async fn a_driver_that_does_not_say_which_files_it_owns_is_not_used() {
        let host = fleet(&[("old", Script::default()), ("bend", script(&["bend"]))]);
        host.start_all().await;
        assert_eq!(host.extensions(), BTreeSet::from(["bend".to_string()]));
        let languages = host.languages().await;
        let old = languages.iter().find(|l| l.name == "old").unwrap();
        assert!(old.extensions.is_empty());
        assert!(
            matches!(&old.state, LanguageState::Failed(why) if why.contains("`files.extensions`")),
            "{old:?}"
        );
        assert_eq!(answered_by(&host, "a.bend").await.unwrap(), "bend");
    }

    #[tokio::test]
    async fn a_driver_that_cannot_start_does_not_stop_the_other_and_is_tried_again() {
        let broken = Script {
            fails_to_start: true,
            ..script(&["py"])
        };
        let host = fleet(&[("python", broken.clone()), ("bend", script(&["bend"]))]);
        host.start_all().await;
        assert_eq!(answered_by(&host, "a.bend").await.unwrap(), "bend");
        let languages = host.languages().await;
        let python = languages.iter().find(|l| l.name == "python").unwrap();
        assert!(
            matches!(&python.state, LanguageState::Failed(why) if why.contains("no such file")),
            "{python:?}"
        );
        assert!(python.extensions.is_empty(), "it never said what it owns");
        // its files have no owner until it has said so: a new start_all (every index build) tries it again
        assert!(matches!(
            answered_by(&host, "a.py").await,
            Err(HostError::NoDriverFor(Some(_)))
        ));
        host.start_all().await;
        assert_eq!(answered_by(&host, "a.py").await.unwrap(), "python");
        assert_eq!(broken.starts.load(std::sync::atomic::Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn a_driver_that_dies_mid_request_takes_only_its_language_down_and_comes_back() {
        let dying = Script {
            dies_on_first_request: true,
            ..script(&["py"])
        };
        let host = fleet(&[("python", dying.clone()), ("bend", script(&["bend"]))]);
        host.start_all().await;
        let error = answered_by(&host, "a.py").await.unwrap_err();
        assert!(
            matches!(error, HostError::Closed(_) | HostError::Io(_)),
            "{error:?}"
        );
        // the other language never noticed
        assert_eq!(answered_by(&host, "a.bend").await.unwrap(), "bend");
        let languages = host.languages().await;
        let python = languages.iter().find(|l| l.name == "python").unwrap();
        assert!(
            matches!(python.state, LanguageState::Failed(_)),
            "{python:?}"
        );
        assert_eq!(python.extensions, ["py"], "it still owns its extension");
        // the next request for its files starts it again
        assert_eq!(answered_by(&host, "b.py").await.unwrap(), "python");
        assert_eq!(dying.starts.load(std::sync::atomic::Ordering::SeqCst), 2);
        let languages = host.languages().await;
        assert!(languages.iter().all(|l| l.state == LanguageState::Running));
    }

    #[tokio::test]
    async fn set_path_is_a_list_of_one_or_none() {
        let host = DriverHost::default();
        host.set_path(Some(PathBuf::from("/no/such/vnoc-driver-python")));
        host.start_all().await;
        let [language] = &host.languages().await[..] else {
            panic!("one driver")
        };
        assert_eq!(language.name, "python", "named by its file until it speaks");
        assert!(
            matches!(&language.state, LanguageState::Failed(why) if why.contains("is not at")),
            "{language:?}"
        );
        host.set_path(None);
        assert!(host.languages().await.is_empty());
        assert!(host.extensions().is_empty());
    }

    #[test]
    fn the_extension_is_what_follows_the_last_dot_of_the_name() {
        for (file, expected) in [
            ("a.py", Some("py")),
            ("dir.d/a.bend", Some("bend")),
            ("a.tar.gz", Some("gz")),
            ("dir.d/Makefile", None),
            (".gitignore", None),
            ("trailing.", None),
            ("Nat.double.bend", Some("bend")),
        ] {
            assert_eq!(extension_of(file), expected, "{file}");
        }
    }
}
