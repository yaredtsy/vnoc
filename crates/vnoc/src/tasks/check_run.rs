//! Runs a task's `check` (`docs/29-tasks/model/01-task-and-touch.md` §5): one command line, by the system's shell, from the root of the checkout the
//! command was run in, with the end of what it prints kept. **The one process `tasks/` starts**: the rest of the folder reads files.
//!
//! **It never holds the store's lock.** A check runs for as long as it runs, so `finish` runs it before the lock and reads the plan again after.
//!
//! **The limit stops everything the check started**, not only the shell. On Unix the shell leads a process group of its own, and the group is killed; a
//! group of its own does not get a terminal's Ctrl-C, so while a check runs, `SIGINT`, `SIGTERM` and `SIGHUP` kill the group first and then end this
//! process as they would have. On Windows the shell is started suspended, put in a job object and only then let run, so whatever it starts is in the job;
//! the job is terminated at the limit, and by the system itself when this process goes.
//!
//! What gets out: on Unix a process that leaves the group (`setsid`), and, when this process is killed with `SIGKILL`, the whole check.

use std::collections::VecDeque;
use std::io::{self, Read};
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use super::log::{Record, failed_check};

/// How many of the last lines are kept.
pub const TAIL_LINES: usize = 20;

/// How much of one line is kept, in bytes: a line with no end must not fill the memory or the log.
const LINE_BYTES: usize = 2000;

/// How long the output is still read after the command ended: what it left running may hold the pipe open for ever.
const GRACE: Duration = Duration::from_secs(1);

/// The exit of a check that was stopped at its limit: what `timeout` says.
pub const STOPPED: i32 = 124;

/// The exit of a check that could not be started.
const NOT_STARTED: i32 = 127;

/// What one run came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ran {
    pub exit: i32,
    /// the last [`TAIL_LINES`] lines of what it printed, standard output and error as they came
    pub tail: String,
}

/// Runs `command` in `root`, and stops it after `limit`.
pub fn run(command: &str, root: &Path, limit: Duration) -> Ran {
    match start(command, root) {
        Ok((child, tail, ended)) => finish(child, &tail, &ended, limit),
        Err(e) => Ran {
            exit: NOT_STARTED,
            tail: format!("the check did not start: {e}"),
        },
    }
}

/// What a result comes to, in one word and a count: `check ✓ 4 passed`, `check ✗ 1 failed`, `check ✗ exit 2`. The count is the last one the output
/// names (`4 passed`, `1 failed`); an output that names none has none.
pub fn said(exit: i32, tail: &str) -> String {
    if exit == 0 {
        match counted(tail, "passed") {
            Some(n) => format!("check ✓ {n} passed"),
            None => "check ✓".to_string(),
        }
    } else {
        match counted(tail, "failed") {
            Some(n) => format!("check ✗ {n} failed"),
            None => format!("check ✗ exit {exit}"),
        }
    }
}

/// `check ✗ 1 failed` for a task that is finished and whose check failed: what a row, a panel and *Your turn* say of it.
pub fn failed_words(records: &[Record]) -> Option<String> {
    failed_check(records).map(|c| said(c.exit, &c.tail))
}

/// The number right before the last `word` of the output that has one over zero.
fn counted(tail: &str, word: &str) -> Option<u64> {
    let words: Vec<&str> = tail
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    words
        .windows(2)
        .rev()
        .find(|w| w[1] == word && w[0].bytes().all(|b| b.is_ascii_digit()))
        .and_then(|w| w[0].parse().ok())
        .filter(|n| *n > 0)
}

/// The command as it runs: the process, and the tree of what it starts.
struct Running {
    child: std::process::Child,
    tree: os::Tree,
}

/// The end of the output, filled by the thread that reads it.
#[derive(Default)]
struct Tail {
    lines: VecDeque<Vec<u8>>,
    open: Vec<u8>,
}

impl Tail {
    fn take(&mut self, bytes: &[u8]) {
        for &b in bytes {
            if b == b'\n' {
                let line = std::mem::take(&mut self.open);
                self.push(line);
            } else if self.open.len() < LINE_BYTES {
                self.open.push(b);
            }
        }
    }

    fn push(&mut self, line: Vec<u8>) {
        self.lines.push_back(line);
        if self.lines.len() > TAIL_LINES {
            self.lines.pop_front();
        }
    }

    fn text(&mut self) -> String {
        if !self.open.is_empty() {
            let line = std::mem::take(&mut self.open);
            self.push(line);
        }
        self.lines
            .iter()
            .map(|line| {
                let line = String::from_utf8_lossy(line);
                // a progress line is rewritten with `\r`: what was left on the screen is after the last one
                let line = line.trim_end_matches('\r');
                line.rsplit('\r').next().unwrap_or(line).to_string()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }
}

type Started = (Running, Arc<Mutex<Tail>>, Receiver<()>);

fn start(command: &str, root: &Path) -> io::Result<Started> {
    let (reader, writer) = io::pipe()?;
    let mut shell: Command = os::shell(command);
    shell
        .current_dir(root)
        .stdin(Stdio::null())
        .stdout(writer.try_clone()?)
        .stderr(writer);
    let mut child = shell.spawn()?;
    // the command holds this side of the pipe: with it gone, the reader ends when the last process that writes does
    drop(shell);
    let tree = match os::Tree::hold(&child) {
        Ok(tree) => tree,
        Err(e) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(e);
        }
    };
    let tail = Arc::new(Mutex::new(Tail::default()));
    let (end, ended) = channel();
    let into = Arc::clone(&tail);
    thread::spawn(move || {
        let mut reader = reader;
        let mut buffer = [0u8; 4096];
        loop {
            match reader.read(&mut buffer) {
                Ok(0) => break,
                Ok(n) => into.lock().expect("the tail").take(&buffer[..n]),
                Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
                Err(_) => break,
            }
        }
        let _ = end.send(());
    });
    Ok((Running { child, tree }, tail, ended))
}

fn finish(mut running: Running, tail: &Mutex<Tail>, ended: &Receiver<()>, limit: Duration) -> Ran {
    let started = Instant::now();
    let mut pause = Duration::from_millis(1);
    let status = loop {
        match running.child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if started.elapsed() < limit => {
                thread::sleep(pause);
                pause = (pause * 2).min(Duration::from_millis(25));
            }
            Ok(None) | Err(_) => break None,
        }
    };
    if status.is_none() {
        running.tree.kill();
        let _ = running.child.kill();
        let _ = running.child.wait();
    }
    // what it printed last may still be in the pipe
    if ended.recv_timeout(GRACE) == Err(RecvTimeoutError::Timeout) && status.is_none() {
        running.tree.kill();
    }
    running.tree.release();
    let mut text = tail.lock().expect("the tail").text();
    let exit = match status {
        Some(status) => exit_of(status),
        None => {
            if !text.is_empty() {
                text.push('\n');
            }
            text.push_str(&format!(
                "stopped: it ran past the limit of {}",
                spelled(limit)
            ));
            STOPPED
        }
    };
    Ran { exit, tail: text }
}

/// `90s`, `10m`, `1h`: as `check-timeout` is written.
fn spelled(limit: Duration) -> String {
    let s = limit.as_secs();
    if s > 0 && s.is_multiple_of(3600) {
        format!("{}h", s / 3600)
    } else if s > 0 && s.is_multiple_of(60) {
        format!("{}m", s / 60)
    } else {
        format!("{s}s")
    }
}

/// The exit code; a process ended by a signal has none, and is `128 + signal`, as a shell says it.
fn exit_of(status: ExitStatus) -> i32 {
    status.code().unwrap_or_else(|| os::signal_exit(status))
}

#[cfg(unix)]
mod os {
    use std::io;
    use std::os::unix::process::{CommandExt, ExitStatusExt};
    use std::process::{Child, Command, ExitStatus};
    use std::sync::atomic::{AtomicI32, Ordering};

    /// The group of the check that runs now, for the handler: `0` when none does.
    static GROUP: AtomicI32 = AtomicI32::new(0);

    const SIGNALS: [libc::c_int; 3] = [libc::SIGINT, libc::SIGTERM, libc::SIGHUP];

    pub fn shell(command: &str) -> Command {
        let mut shell = Command::new("sh");
        shell.arg("-c").arg(command).process_group(0);
        shell
    }

    pub fn signal_exit(status: ExitStatus) -> i32 {
        status.signal().map_or(-1, |s| 128 + s)
    }

    /// Kill the check's group, then end as this signal ends a process. Only calls that a signal handler may make.
    extern "C" fn pass_on(signal: libc::c_int) {
        let group = GROUP.load(Ordering::SeqCst);
        // SAFETY: `kill`, `signal` and `raise` are async-signal-safe, and take plain numbers
        unsafe {
            if group > 0 {
                libc::kill(-group, libc::SIGKILL);
            }
            libc::signal(signal, libc::SIG_DFL);
            libc::raise(signal);
        }
    }

    pub struct Tree {
        group: i32,
        /// what each signal did before
        was: [libc::sighandler_t; 3],
    }

    impl Tree {
        pub fn hold(child: &Child) -> io::Result<Tree> {
            let group = i32::try_from(child.id()).map_err(io::Error::other)?;
            GROUP.store(group, Ordering::SeqCst);
            let handler: extern "C" fn(libc::c_int) = pass_on;
            let was = SIGNALS.map(|signal| {
                // SAFETY: the handler makes only async-signal-safe calls; what was there is put back by `release`
                unsafe {
                    let was = libc::signal(signal, handler as libc::sighandler_t);
                    // a signal that was ignored (`nohup`) stays ignored
                    if was == libc::SIG_IGN {
                        libc::signal(signal, libc::SIG_IGN);
                    }
                    was
                }
            });
            Ok(Tree { group, was })
        }

        pub fn kill(&self) {
            // SAFETY: a signal to the group this process made
            unsafe {
                libc::kill(-self.group, libc::SIGKILL);
            }
        }

        pub fn release(self) {
            for (signal, was) in SIGNALS.into_iter().zip(self.was) {
                if was != libc::SIG_ERR {
                    // SAFETY: what `signal` gave back in `hold`
                    unsafe {
                        libc::signal(signal, was);
                    }
                }
            }
            GROUP.store(0, Ordering::SeqCst);
        }
    }
}

#[cfg(windows)]
mod os {
    use std::io;
    use std::os::windows::io::AsRawHandle;
    use std::os::windows::process::CommandExt;
    use std::process::{Child, Command, ExitStatus};

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
    };
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
        JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
        SetInformationJobObject, TerminateJobObject,
    };
    use windows_sys::Win32::System::Threading::{
        CREATE_SUSPENDED, OpenThread, ResumeThread, THREAD_SUSPEND_RESUME,
    };

    pub fn shell(command: &str) -> Command {
        let mut shell = Command::new("cmd");
        // `/s`: the outer quotes are taken off and the line is run as it was written; `/d`: no AutoRun of this machine
        shell
            .raw_arg(format!("/d /s /c \"{command}\""))
            .creation_flags(CREATE_SUSPENDED);
        shell
    }

    pub fn signal_exit(_: ExitStatus) -> i32 {
        -1
    }

    /// The job the check and everything it starts are in.
    pub struct Tree {
        job: HANDLE,
    }

    impl Tree {
        pub fn hold(child: &Child) -> io::Result<Tree> {
            // SAFETY: no attributes and no name; the handle is closed by `Drop`
            let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
            if job.is_null() {
                return Err(io::Error::last_os_error());
            }
            let tree = Tree { job };
            tree.limits(JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE)?;
            // SAFETY: both handles are open
            if unsafe { AssignProcessToJobObject(job, child.as_raw_handle() as HANDLE) } == 0 {
                return Err(io::Error::last_os_error());
            }
            resume(child.id())?;
            Ok(tree)
        }

        fn limits(&self, flags: u32) -> io::Result<()> {
            // SAFETY: a plain C structure, all zeros is no limit
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
            info.BasicLimitInformation.LimitFlags = flags;
            // SAFETY: the structure is the one the class names, with its own size
            let ok = unsafe {
                SetInformationJobObject(
                    self.job,
                    JobObjectExtendedLimitInformation,
                    (&raw const info).cast(),
                    size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                )
            };
            if ok == 0 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        }

        pub fn kill(&self) {
            // SAFETY: the job is open
            unsafe {
                TerminateJobObject(self.job, 1);
            }
        }

        /// The check ended by itself: what it left running is left, as on Unix.
        pub fn release(self) {
            let _ = self.limits(0);
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            // SAFETY: opened in `hold`, closed once
            unsafe {
                CloseHandle(self.job);
            }
        }
    }

    /// Lets a process that was started suspended run: its one thread is found and resumed.
    fn resume(process: u32) -> io::Result<()> {
        // SAFETY: a snapshot of the system's threads; its handle is closed below
        let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0) };
        if snapshot == INVALID_HANDLE_VALUE {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: a plain C structure; its size is set before it is used
        let mut entry: THREADENTRY32 = unsafe { std::mem::zeroed() };
        entry.dwSize = size_of::<THREADENTRY32>() as u32;
        let mut resumed = false;
        // SAFETY: the snapshot is open and `entry` has its size
        let mut more = unsafe { Thread32First(snapshot, &mut entry) };
        while more != 0 {
            if entry.th32OwnerProcessID == process {
                // SAFETY: a thread of the process we started, suspended and so still there
                unsafe {
                    let thread = OpenThread(THREAD_SUSPEND_RESUME, 0, entry.th32ThreadID);
                    if !thread.is_null() {
                        resumed |= ResumeThread(thread) != u32::MAX;
                        CloseHandle(thread);
                    }
                }
            }
            // SAFETY: as above
            more = unsafe { Thread32Next(snapshot, &mut entry) };
        }
        // SAFETY: opened above
        unsafe {
            CloseHandle(snapshot);
        }
        if resumed {
            Ok(())
        } else {
            Err(io::Error::other("the started shell could not be let run"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: Duration = Duration::from_secs(60);

    fn here(command: &str) -> Ran {
        run(command, &std::env::temp_dir(), LONG)
    }

    #[test]
    fn a_check_passes_or_fails_with_its_exit_and_both_of_its_outputs() {
        let passed = here("echo 3 passed");
        assert_eq!((passed.exit, passed.tail.trim_end()), (0, "3 passed"));
        let failed = here(if cfg!(windows) {
            "echo 1 failed 1>&2& exit /b 3"
        } else {
            "echo 1 failed >&2; exit 3"
        });
        assert_eq!((failed.exit, failed.tail.trim_end()), (3, "1 failed"));
        let none = here("no-such-program-of-anyone");
        assert_ne!(none.exit, 0, "{}", none.tail);
    }

    #[test]
    fn it_runs_in_the_root_it_is_given_and_its_quotes_are_the_shells() {
        let root = std::env::temp_dir().join(format!("vnoc-check-root-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("a file.txt"), "found it\n").unwrap();
        let read = if cfg!(windows) {
            "type \"a file.txt\""
        } else {
            "cat \"a file.txt\""
        };
        let ran = run(read, &root, LONG);
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!((ran.exit, ran.tail.trim_end()), (0, "found it"));
    }

    #[cfg(unix)]
    #[test]
    fn the_last_twenty_lines_are_kept_and_a_line_with_no_end_too() {
        let ran =
            here("i=1; while [ $i -le 30 ]; do echo line $i; i=$((i+1)); done; printf 'no end'");
        let lines: Vec<&str> = ran.tail.lines().collect();
        assert_eq!(lines.len(), TAIL_LINES);
        assert_eq!((lines[0], lines[19]), ("line 12", "no end"));
        let long = here("head -c 100000 /dev/zero | tr '\\0' x");
        assert_eq!(long.tail.len(), LINE_BYTES);
        let progress = here("printf '10%%\\r50%%\\rdone\\r\\n'");
        assert_eq!(progress.tail, "done");
    }

    #[cfg(unix)]
    #[test]
    fn past_its_limit_the_check_and_what_it_started_are_stopped() {
        let root = std::env::temp_dir().join(format!("vnoc-check-limit-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let began = Instant::now();
        // the shell waits for a child of its child: killing the shell alone would leave the `sleep`
        let ran = run(
            "echo began; sh -c 'sleep 30 & echo $! > pid; wait'",
            &root,
            Duration::from_secs(1),
        );
        assert!(
            began.elapsed() < Duration::from_secs(10),
            "{:?}",
            began.elapsed()
        );
        assert_eq!(ran.exit, STOPPED);
        assert_eq!(ran.tail, "began\nstopped: it ran past the limit of 1s");
        let pid: i32 = std::fs::read_to_string(root.join("pid"))
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        let _ = std::fs::remove_dir_all(&root);
        // a killed process is there until it is reaped: by init, soon
        let gone = (0..200).any(|_| {
            thread::sleep(Duration::from_millis(10));
            // SAFETY: signal 0 only asks whether the process is there
            unsafe { libc::kill(pid, 0) != 0 }
        });
        assert!(gone, "the sleep {pid} is still running");
    }

    #[cfg(windows)]
    #[test]
    fn past_its_limit_the_check_and_what_it_started_are_stopped() {
        let began = Instant::now();
        // the inner `cmd` and its `ping` hold the pipe: only the job ends them
        let ran = run(
            "echo began& cmd /c ping -n 30 127.0.0.1 >nul",
            &std::env::temp_dir(),
            Duration::from_secs(1),
        );
        assert!(
            began.elapsed() < Duration::from_secs(10),
            "{:?}",
            began.elapsed()
        );
        assert_eq!(ran.exit, STOPPED);
        assert!(
            ran.tail.ends_with("stopped: it ran past the limit of 1s"),
            "{}",
            ran.tail
        );
    }

    #[cfg(unix)]
    #[test]
    fn what_a_check_leaves_running_does_not_keep_finish_waiting() {
        let began = Instant::now();
        let ran = here("sleep 20 & echo left");
        assert_eq!((ran.exit, ran.tail.as_str()), (0, "left"));
        assert!(
            began.elapsed() < Duration::from_secs(10),
            "{:?}",
            began.elapsed()
        );
    }

    #[test]
    fn a_result_is_said_with_the_count_the_output_names() {
        assert_eq!(said(0, "=== 4 passed in 0.1s ==="), "check ✓ 4 passed");
        assert_eq!(said(0, "all good"), "check ✓");
        assert_eq!(
            said(1, "=== 1 failed, 3 passed in 0.1s ==="),
            "check ✗ 1 failed"
        );
        assert_eq!(
            said(1, "test result: FAILED. 2 passed; 1 failed; 0 ignored"),
            "check ✗ 1 failed"
        );
        assert_eq!(said(2, "0 failed"), "check ✗ exit 2");
        assert_eq!(
            said(STOPPED, "stopped: it ran past the limit of 1s"),
            "check ✗ exit 124"
        );
    }

    #[test]
    fn a_limit_is_said_as_it_is_written() {
        let said: Vec<String> = [1, 90, 600, 7200]
            .map(Duration::from_secs)
            .map(spelled)
            .to_vec();
        assert_eq!(said, ["1s", "90s", "10m", "2h"]);
    }
}
