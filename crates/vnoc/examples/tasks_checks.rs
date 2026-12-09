//! The checks of step TK0 of the tasks plan (`docs/29-tasks/build/02-phase-0-checks.md`; the answers go where its table "Where the answers go" says).
//! Built for TK0 and kept: a later step measures again with it, on another machine.
//!
//!   tasks_checks place                                  check 1: the common folder, six kinds of repository made in a temp folder
//!   tasks_checks race <dir>                             check 3: two writers and a reader, 200 writes each, in three configurations
//!   tasks_checks built <repo> <base> <head> [opts]      check 4: as built for a commit range; `built cases`, `built ids <file>`, `built landed …`
//!   tasks_checks planfile [file...]                     check 6: a parser for each of the two plan-file forms (not the product's)
//!   tasks_checks store <n> [dir]                        check 8: n task folders, read and folded
//!
//! Checks 2 and 5 and the agent runs of 6 are by hand. Check 7 (the fixture) is run with the existing `vnoc` commands.
//! Every subcommand prints what was expected and what was found. A [measure] prints the median and the number of runs.
//! Nothing here is the product: `place`, the lock loop and the atomic write are small copies (the product's are private to the library), and
//! the plan-file parsers are for counting only. `race-writer` and `race-reader` are `race`'s own children, started by it.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions, TryLockError};
use std::io::{BufRead, BufReader, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use vnoc::tours::hash;
use vnoc_driver_protocol::{
    Def, InitializeResult, OutlineResult, PlanId, PlanIdsResult, PlanIdsParams, TextEdit, method,
};

type Fail = Box<dyn std::error::Error>;

const USAGE: &str = "usage:
  tasks_checks place
  tasks_checks race <dir>
  tasks_checks built <repo> <base> <head> [--driver <path>]... [--path <pathspec>]... [--disk] [--runs <n>]
  tasks_checks built cases --driver <python driver>
  tasks_checks built ids <file>... --driver <typescript driver>
  tasks_checks built landed <repo> <kept> <main> --driver <path>... [--runs <n>]
  tasks_checks planfile [file...]
  tasks_checks store <n|both> [dir]";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match args.first().map(String::as_str) {
        Some("place") if args.len() == 1 => place(),
        Some("race") if args.len() == 2 => race(Path::new(&args[1])),
        Some("race-writer") if args.len() == 5 => race_writer(
            Path::new(&args[1]),
            &args[2],
            args[3].parse().unwrap_or(5),
            args[4] == "1",
        ),
        Some("race-reader") if args.len() == 2 => race_reader(Path::new(&args[1])),
        Some("built") if args.len() >= 2 => built_main(&args[1..]),
        Some("planfile") => planfile(&args[1..]),
        Some("store") if (2..=3).contains(&args.len()) => {
            store(&args[1], args.get(2).map(Path::new))
        }
        _ => Err(USAGE.into()),
    };
    if let Err(message) = result {
        eprintln!("{message}");
        std::process::exit(2);
    }
}

fn ms(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}

/// A fresh, empty folder under the system's temp folder.
fn temp_folder(label: &str) -> Result<PathBuf, Fail> {
    let dir =
        std::env::temp_dir().join(format!("vnoc-tasks-checks-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn median_min_max(samples: &mut [f64]) -> (f64, f64, f64) {
    samples.sort_by(f64::total_cmp);
    let n = samples.len();
    let median = if n % 2 == 1 {
        samples[n / 2]
    } else {
        (samples[n / 2 - 1] + samples[n / 2]) / 2.0
    };
    (median, samples[0], samples[n - 1])
}

/// What `userdata/atomic.rs` `write_atomic` does (a temporary file in the same folder, synced, renamed over the target), as a copy: it is
/// `pub(crate)` there.
fn write_atomic(target: &Path, bytes: &[u8]) -> std::io::Result<()> {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let dir = target.parent().expect("a file has a parent folder");
    fs::create_dir_all(dir)?;
    let tmp = dir.join(format!(
        ".{}.tmp-{}-{}",
        target.file_name().expect("a name").to_string_lossy(),
        std::process::id(),
        N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.sync_all()?;
    }
    fs::rename(&tmp, target)
}

// ----------------------------------------------------------------------------------------------------------------------------------- git

static CEILING: OnceLock<PathBuf> = OnceLock::new();

struct Out {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

impl Out {
    fn ok(&self) -> bool {
        self.code == Some(0)
    }
}

fn git_command(repo: &Path, args: &[&str]) -> Command {
    let null = if cfg!(windows) { "NUL" } else { "/dev/null" };
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(repo)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", null)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_AUTHOR_NAME", "t")
        .env("GIT_AUTHOR_EMAIL", "t@t")
        .env("GIT_COMMITTER_NAME", "t")
        .env("GIT_COMMITTER_EMAIL", "t@t")
        .env("LC_ALL", "C");
    if let Some(ceiling) = CEILING.get() {
        command.env("GIT_CEILING_DIRECTORIES", ceiling);
    }
    command
}

fn git(repo: &Path, args: &[&str]) -> Out {
    match git_command(repo, args).output() {
        Ok(o) => Out {
            code: o.status.code(),
            stdout: String::from_utf8_lossy(&o.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&o.stderr).into_owned(),
        },
        Err(e) => Out {
            code: None,
            stdout: String::new(),
            stderr: e.to_string(),
        },
    }
}

/// Setup that must work.
fn must(repo: &Path, args: &[&str]) -> Result<String, Fail> {
    let out = git(repo, args);
    if out.ok() {
        Ok(out.stdout)
    } else {
        Err(format!("git {args:?} in {}: {}", repo.display(), out.stderr).into())
    }
}

/// The bytes of a file at a commit, as text (`git show <commit>:<path>`; the process is the cost).
fn git_show(repo: &Path, commit: &str, path: &str) -> Result<String, String> {
    let out = git_command(repo, &["show", &format!("{commit}:{path}")])
        .output()
        .map_err(|e| e.to_string())?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).trim().to_string())
    }
}

fn real(p: &Path) -> PathBuf {
    dunce::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
}

// ------------------------------------------------------------------------------------------------------------------------------ 1: place

/// What reading files only gives for an opened folder (`storage/01` §2).
#[derive(Debug)]
struct Found {
    /// this worktree's own git folder
    own: Option<PathBuf>,
    /// git's common folder
    common: Option<PathBuf>,
    /// the store
    store: PathBuf,
}

/// The four steps of `storage/01` §2, with no git process. `ceiling`: the walk up stops there (a test's temp folder is not a project).
fn find_store(opened: &Path, ceiling: &Path) -> Found {
    let opened = real(opened);
    let ceiling = real(ceiling);
    let mut dir = opened.clone();
    let git_root = loop {
        if dir == ceiling {
            break None;
        }
        if fs::symlink_metadata(dir.join(".git")).is_ok() {
            break Some(dir.clone());
        }
        match dir.parent() {
            Some(p) => dir = p.to_path_buf(),
            None => break None,
        }
    };
    let Some(root) = git_root else {
        return Found {
            own: None,
            common: None,
            store: opened.join(".vnoc/local/tasks"),
        };
    };
    let dot_git = root.join(".git");
    let (own, common) = if dot_git.is_dir() {
        (real(&dot_git), real(&dot_git))
    } else {
        let text = fs::read_to_string(&dot_git).unwrap_or_default();
        let target = text.trim().strip_prefix("gitdir:").unwrap_or("").trim();
        let own = real(&root.join(target));
        match fs::read_to_string(own.join("commondir")) {
            Ok(c) => {
                let common = real(&own.join(c.trim()));
                (own, common)
            }
            Err(_) => (own.clone(), own),
        }
    };
    Found {
        store: common.join("vnoc/tasks"),
        own: Some(own),
        common: Some(common),
    }
}

/// The main checkout, from the common folder by reading: its parent when the common folder is named `.git`.
fn main_checkout_by_reading(common: &Path) -> Option<PathBuf> {
    if common.file_name().is_some_and(|n| n == ".git") {
        return common.parent().map(Path::to_path_buf);
    }
    // a submodule's git folder says where its working folder is: `worktree = ../../../sub` in its config
    let config = fs::read_to_string(common.join("config")).ok()?;
    let line = config.lines().find_map(|l| l.trim().strip_prefix("worktree"))?;
    let target = line.trim_start().strip_prefix('=')?.trim();
    Some(real(&common.join(target)))
}

struct Tally {
    ok: u32,
    bad: u32,
}

impl Tally {
    fn said(&mut self, good: bool, label: &str, expected: &str, found: &str) {
        if good {
            self.ok += 1;
        } else {
            self.bad += 1;
        }
        println!(
            "  [{}] {label}\n        expected: {expected}\n        found:    {found}",
            if good { "ok" } else { "DIFFERS" }
        );
    }
}

fn commit_file(repo: &Path, file: &str) -> Result<(), Fail> {
    fs::write(repo.join(file), format!("{file}\n"))?;
    must(repo, &["add", "--", file])?;
    must(repo, &["commit", "-q", "-m", "c"])?;
    Ok(())
}

fn tree_listing(dir: &Path) -> Vec<String> {
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) {
        let Ok(rd) = fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            let rel = p.strip_prefix(base).unwrap_or(&p).to_string_lossy().into_owned();
            if p.is_dir() {
                out.push(format!("{rel}/"));
                walk(base, &p, out);
            } else {
                out.push(format!("{rel} ({} bytes)", fs::metadata(&p).map_or(0, |m| m.len())));
            }
        }
    }
    let mut out = Vec::new();
    walk(dir, dir, &mut out);
    out.sort();
    out
}

fn place() -> Result<(), Fail> {
    let root = temp_folder("place")?;
    let _ = CEILING.set(real(&root));
    let version = git(&root, &["--version"]);
    println!(
        "check 1: the common folder, {} ({}), `{}`",
        std::env::consts::OS,
        std::env::consts::ARCH,
        version.stdout.trim()
    );
    println!("(repositories are made in {}; no global git configuration is read)", root.display());
    let mut t = Tally { ok: 0, bad: 0 };

    // ---- the six kinds
    let main = root.join("main");
    fs::create_dir_all(&main)?;
    must(&main, &["init", "-q", "-b", "main"])?;
    commit_file(&main, "a.txt")?;

    let linked = root.join("linked");
    must(&main, &["worktree", "add", "-q", "-b", "wt", &linked.to_string_lossy()])?;

    let subsrc = root.join("subsrc");
    fs::create_dir_all(&subsrc)?;
    must(&subsrc, &["init", "-q", "-b", "main"])?;
    commit_file(&subsrc, "s.txt")?;
    let parent = root.join("parent");
    fs::create_dir_all(&parent)?;
    must(&parent, &["init", "-q", "-b", "main"])?;
    commit_file(&parent, "p.txt")?;
    must(
        &parent,
        &["-c", "protocol.file.allow=always", "submodule", "add", "-q", &subsrc.to_string_lossy(), "sub"],
    )?;
    let submodule = parent.join("sub");

    let bare = root.join("bare.git");
    must(&root, &["clone", "-q", "--bare", &main.to_string_lossy(), &bare.to_string_lossy()])?;
    let bare_wt = root.join("bare-wt");
    must(&bare, &["worktree", "add", "-q", &bare_wt.to_string_lossy()])?;

    let nogit = root.join("nogit");
    fs::create_dir_all(&nogit)?;

    let nocommit = root.join("nocommit");
    fs::create_dir_all(&nocommit)?;
    must(&nocommit, &["init", "-q", "-b", "main"])?;

    // (label, opened folder, a folder of the main repository to run worktree commands from)
    let kinds: Vec<(&str, PathBuf, Option<PathBuf>)> = vec![
        ("a main checkout", main.clone(), None),
        ("a linked worktree (git worktree add)", linked.clone(), Some(main.clone())),
        ("a submodule", submodule.clone(), None),
        ("a bare repository with one worktree (opened in the worktree)", bare_wt.clone(), Some(bare.clone())),
        ("a folder with no git", nogit.clone(), None),
        ("a repository with no commit yet", nocommit.clone(), None),
    ];

    println!("\n== what reading files only finds, against git ==");
    for (label, opened, _) in &kinds {
        println!("\n{label}: opened {}", opened.display());
        let found = find_store(opened, &root);
        let git_common = git(opened, &["rev-parse", "--path-format=absolute", "--git-common-dir"]);
        let git_dir = git(opened, &["rev-parse", "--path-format=absolute", "--git-dir"]);
        if found.common.is_none() {
            t.said(
                !git_common.ok() && !git_dir.ok(),
                "no `.git` entry anywhere: git agrees there is no repository",
                "git rev-parse fails; the store is <opened>/.vnoc/local/tasks",
                &format!(
                    "git exit {:?} / {:?}; store {}",
                    git_common.code,
                    git_dir.code,
                    found.store.display()
                ),
            );
            continue;
        }
        let common = found.common.clone().unwrap();
        let own = found.own.clone().unwrap();
        let g_common = real(Path::new(git_common.stdout.trim()));
        let g_dir = real(Path::new(git_dir.stdout.trim()));
        t.said(
            common == g_common,
            "the common folder, by reading, against `git rev-parse --git-common-dir`",
            &g_common.display().to_string(),
            &common.display().to_string(),
        );
        t.said(
            own == g_dir,
            "the worktree's own git folder, by reading, against `git rev-parse --git-dir`",
            &g_dir.display().to_string(),
            &own.display().to_string(),
        );
        println!("        the store would be {}", found.store.display());
        // the main checkout, from a linked worktree
        let list = git(opened, &["worktree", "list", "--porcelain"]);
        let first = list.stdout.lines().next().unwrap_or("").to_string();
        let git_main = first.strip_prefix("worktree ").map(|p| real(Path::new(p)));
        let bare_listed = list.stdout.lines().nth(1).is_some_and(|l| l == "bare");
        let read_main = main_checkout_by_reading(&common);
        // a submodule: git lists its own git folder as the "main worktree" (a quirk), so the toplevel answers there
        let quirk = git_main.as_ref().is_some_and(|m| *m == common);
        let git_main = if quirk {
            let top = git(opened, &["rev-parse", "--show-toplevel"]);
            Some(real(Path::new(top.stdout.trim())))
        } else {
            git_main
        };
        let (good, expected) = if bare_listed {
            (read_main.is_none(), "no main checkout (git lists the repository as bare)".to_string())
        } else {
            (
                read_main == git_main,
                format!(
                    "{}{}",
                    git_main.as_ref().map_or("?".into(), |p| p.display().to_string()),
                    if quirk { "  (`git worktree list` names the submodule's git folder here; `rev-parse --show-toplevel` used instead)" } else { "" }
                ),
            )
        };
        t.said(
            good,
            "the main checkout, by reading, against `git worktree list`'s first entry",
            &expected,
            &read_main.map_or("none".into(), |p| p.display().to_string()),
        );
    }

    // ---- not in the plan: the bare folder itself, opened
    println!("\nnot in the plan: the bare repository's own folder, opened (no `.git` entry inside it)");
    let found = find_store(&bare, &root);
    let from_worktree = find_store(&bare_wt, &root);
    println!(
        "  [{}] the same store as its worktree finds\n        its worktree finds: {}\n        the bare folder finds: {}",
        if found.store == from_worktree.store { "ok" } else { "FINDING: the plan is silent, and rule 4 gives a second store" },
        from_worktree.store.display(),
        found.store.display()
    );

    // ---- the store survives
    println!("\n== a folder of ours in git's folder: does anything of git touch it? ==");
    for (label, opened, anchor) in &kinds {
        let found = find_store(opened, &root);
        let (Some(common), Some(own)) = (found.common.clone(), found.own.clone()) else {
            continue;
        };
        println!("\n{label}");
        let store = common.join("vnoc/tasks");
        fs::create_dir_all(&store)?;
        fs::write(store.join("x"), "x\n")?;
        let here = own.join("vnoc/here.toml");
        fs::create_dir_all(here.parent().unwrap())?;
        fs::write(&here, "who = \"a\"\n")?;
        let before = tree_listing(&common.join("vnoc"));
        for (name, args) in [
            ("git gc --prune=now", vec!["gc", "-q", "--prune=now"]),
            ("git worktree prune", vec!["worktree", "prune"]),
            ("git fsck", vec!["fsck"]),
            ("git status --porcelain", vec!["status", "--porcelain"]),
        ] {
            let out = git(opened, &args);
            let nothing = out.stdout.trim().is_empty();
            let good = out.ok() && (nothing || name == "git gc --prune=now");
            t.said(
                good,
                &format!("`{name}` succeeds and says nothing on stdout"),
                "exit 0, stdout empty",
                &format!("exit {:?}, stdout {:?}, stderr {:?}", out.code, out.stdout.trim(), out.stderr.trim()),
            );
        }
        let after = tree_listing(&common.join("vnoc"));
        t.said(
            before == after && store.join("x").is_file(),
            "the store's folder is the same after all four",
            &format!("{before:?}"),
            &format!("{after:?}"),
        );
        t.said(here.is_file(), "here.toml is still there before `worktree remove`", "present", if here.is_file() { "present" } else { "gone" });
        if let Some(anchor) = anchor {
            let out = git(anchor, &["worktree", "remove", "--force", &opened.to_string_lossy()]);
            t.said(
                out.ok() && store.join("x").is_file() && !here.exists(),
                "after `git worktree remove`: the store is there and here.toml is gone",
                "x present, here.toml gone",
                &format!(
                    "exit {:?}; x {}; here.toml {}; {}",
                    out.code,
                    if store.join("x").is_file() { "present" } else { "gone" },
                    if here.exists() { "present" } else { "gone" },
                    out.stderr.trim()
                ),
            );
        }
    }

    // a worktree folder deleted by hand, then prune
    println!("\na linked worktree whose folder is deleted by hand, then `git worktree prune`");
    let hand = root.join("hand");
    must(&main, &["worktree", "add", "-q", "-b", "hand", &hand.to_string_lossy()])?;
    let own = find_store(&hand, &root).own.unwrap();
    fs::create_dir_all(own.join("vnoc"))?;
    fs::write(own.join("vnoc/here.toml"), "who = \"a\"\n")?;
    fs::remove_dir_all(&hand)?;
    let before_prune = own.join("vnoc/here.toml").is_file();
    let out = git(&main, &["worktree", "prune"]);
    let main_store = find_store(&main, &root).store;
    t.said(
        before_prune && out.ok() && !own.join("vnoc/here.toml").exists() && main_store.join("x").is_file(),
        "here.toml is there until the prune, gone after it; the store is untouched",
        "true",
        &format!(
            "there before: {before_prune}; gone after: {}; store x: {}",
            !own.join("vnoc/here.toml").exists(),
            main_store.join("x").is_file()
        ),
    );

    // a clone does not carry the store
    println!("\n`git clone` of the main repository (storage/01 §2: not copied, expected)");
    let cloned = root.join("cloned");
    must(&root, &["clone", "-q", &main.to_string_lossy(), &cloned.to_string_lossy()])?;
    t.said(
        !cloned.join(".git/vnoc").exists() && main_store.join("x").is_file(),
        "the clone has no vnoc/ folder in its .git",
        "absent",
        if cloned.join(".git/vnoc").exists() { "present" } else { "absent" },
    );

    println!("\ncheck 1: {} ok, {} differ", t.ok, t.bad);
    if t.bad == 0 {
        println!("D3 holds on this machine ({}): nothing of git touched the folder.", std::env::consts::OS);
    } else {
        println!("D3 is to be decided again: read the DIFFERS lines above.");
    }
    let _ = fs::remove_dir_all(&root);
    Ok(())
}

// ------------------------------------------------------------------------------------------------------------------------------- 3: race

const WRITES_EACH: u64 = 200;

/// The wait loop of `userdata/lock.rs`: `try_lock` every `retry`, 5 s at most. Returns the lock file and the wait.
fn take_lock(path: &Path, retry: Duration) -> Result<(fs::File, Duration), Fail> {
    let file = OpenOptions::new().create(true).truncate(false).write(true).open(path)?;
    let started = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => return Ok((file, started.elapsed())),
            Err(TryLockError::Error(e)) => return Err(e.into()),
            Err(TryLockError::WouldBlock) => {
                if started.elapsed() >= Duration::from_secs(5) {
                    return Err("the lock was busy for 5 s".into());
                }
                std::thread::sleep(retry);
            }
        }
    }
}

fn task_toml(w: u64, i: u64) -> String {
    let mut text = format!("id = \"k{w:03}\"\nstate = \"doing\"\nn = {}\n", w * 1000 + i);
    for t in 0..8 {
        text.push_str(&format!(
            "\n[[touch]]\nrole = \"changes\"\naddress = \"app/m{t}.py::f{t}\"\nwhy = \"change the thing {t} for write {i}\"\nseen = \"0123456789abcdef\"\n"
        ));
    }
    text.push_str("\n[tail]\nend = true\n");
    text
}

fn read_number(path: &Path) -> Result<u64, Fail> {
    match fs::read_to_string(path) {
        Ok(t) => Ok(t.trim().parse()?),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(0),
        Err(e) => Err(e.into()),
    }
}

/// One writer: 200 times, the lock; `task.toml` rewritten atomically; one line to `log.jsonl`; `rev` + 1 (inside the lock, or after letting it go).
fn race_writer(dir: &Path, name: &str, retry_ms: u64, rev_outside: bool) -> Result<(), Fail> {
    let w: u64 = name.parse()?;
    let mut longest = Duration::ZERO;
    let mut total = Duration::ZERO;
    for i in 0..WRITES_EACH {
        let (lock, waited) = take_lock(&dir.join("lock"), Duration::from_millis(retry_ms))?;
        longest = longest.max(waited);
        total += waited;
        write_atomic(&dir.join("task.toml"), task_toml(w, i).as_bytes())?;
        let mut log = OpenOptions::new().create(true).append(true).open(dir.join("log.jsonl"))?;
        log.write_all(format!("{{\"w\":{w},\"i\":{i}}}\n").as_bytes())?;
        drop(log);
        if rev_outside {
            drop(lock);
            let n = read_number(&dir.join("rev"))?;
            write_atomic(&dir.join("rev"), format!("{}", n + 1).as_bytes())?;
        } else {
            let n = read_number(&dir.join("rev"))?;
            write_atomic(&dir.join("rev"), format!("{}", n + 1).as_bytes())?;
            drop(lock);
        }
    }
    println!("longest_wait_ms={:.1} total_wait_ms={:.1}", ms(longest), ms(total));
    Ok(())
}

/// The reader, with no lock: `rev`, then `task.toml`, then `log.jsonl`, again and again until `<dir>/done` exists; then once more.
fn race_reader(dir: &Path) -> Result<(), Fail> {
    let done = dir.join("done");
    let (mut reads, mut errors) = (0u64, 0u64);
    let (mut toml_bad, mut rev_bad, mut backwards, mut log_broken, mut torn, mut behind) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let mut last_rev = 0u64;
    let (mut final_lines, mut final_distinct) = (0usize, 0usize);
    loop {
        let finished = done.exists();
        // rev
        let rev = match fs::read_to_string(dir.join("rev")) {
            Ok(t) => match t.trim().parse::<u64>() {
                Ok(n) => n,
                Err(_) => {
                    rev_bad += 1;
                    last_rev
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => 0,
            Err(_) => {
                errors += 1;
                last_rev
            }
        };
        if rev < last_rev {
            backwards += 1;
        }
        last_rev = last_rev.max(rev);
        // task.toml
        match fs::read_to_string(dir.join("task.toml")) {
            Ok(t) => {
                let whole = t
                    .parse::<toml_edit::DocumentMut>()
                    .ok()
                    .is_some_and(|d| d["tail"]["end"].as_bool() == Some(true) && d["touch"].as_array_of_tables().is_some_and(|a| a.len() == 8));
                if !whole {
                    toml_bad += 1;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => errors += 1,
        }
        // log.jsonl
        match fs::read(dir.join("log.jsonl")) {
            Ok(bytes) => {
                let text = String::from_utf8_lossy(&bytes);
                if !text.is_empty() && !text.ends_with('\n') {
                    torn += 1;
                }
                let mut ids = BTreeSet::new();
                let mut lines = 0usize;
                for part in text.split('\n').filter(|p| !p.is_empty()) {
                    lines += 1;
                    match serde_json::from_str::<Value>(part).ok().and_then(|v| Some((v.get("w")?.as_u64()?, v.get("i")?.as_u64()?))) {
                        Some(id) => {
                            ids.insert(id);
                        }
                        None => log_broken += 1,
                    }
                }
                if (lines as u64) < rev {
                    behind += 1;
                }
                final_lines = lines;
                final_distinct = ids.len();
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => errors += 1,
        }
        reads += 1;
        if finished {
            println!(
                "reads={reads} errors={errors} toml_bad={toml_bad} rev_bad={rev_bad} rev_backwards={backwards} log_broken={log_broken} log_torn={torn} rev_ahead_of_log={behind} lines={final_lines} distinct={final_distinct} rev={}",
                read_number(&dir.join("rev")).unwrap_or(0)
            );
            return Ok(());
        }
        std::thread::sleep(Duration::from_micros(200));
    }
}

fn race(dir: &Path) -> Result<(), Fail> {
    println!("check 3: two writers and a reader, {WRITES_EACH} writes each, {} ({})", std::env::consts::OS, std::env::consts::ARCH);
    println!("each write: take the lock · rewrite task.toml atomically (8 touches) · add one line to log.jsonl · add one to rev");
    println!("the reader takes no lock and reads rev, task.toml and log.jsonl in a loop (a read that fails or sees half a file is counted)\n");
    for (label, retry_ms, outside) in [
        ("retry 50 ms (userdata/lock.rs RETRY), rev inside the lock", 50u64, false),
        ("retry 5 ms (the tours' TOURS_RETRY), rev inside the lock", 5, false),
        ("retry 5 ms, rev written AFTER the lock is let go (to show what the lock is for)", 5, true),
    ] {
        fs::create_dir_all(dir)?;
        for name in ["task.toml", "log.jsonl", "rev", "lock", "done"] {
            let _ = fs::remove_file(dir.join(name));
        }
        let exe = std::env::current_exe()?;
        let d = dir.to_string_lossy().into_owned();
        let spawn = |args: &[&str]| Command::new(&exe).args(args).stdout(Stdio::piped()).spawn();
        let started = Instant::now();
        let reader = spawn(&["race-reader", &d])?;
        let r = retry_ms.to_string();
        let o = if outside { "1" } else { "0" };
        let writers = [spawn(&["race-writer", &d, "1", &r, o])?, spawn(&["race-writer", &d, "2", &r, o])?];
        let mut says = Vec::new();
        let mut ok = true;
        for w in writers {
            let out = w.wait_with_output()?;
            ok &= out.status.success();
            says.push(String::from_utf8_lossy(&out.stdout).trim().to_string());
        }
        let took = started.elapsed();
        fs::write(dir.join("done"), "")?;
        let out = reader.wait_with_output()?;
        let said = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let field = |from: &str, key: &str| -> String {
            from.split_whitespace().find_map(|kv| kv.strip_prefix(&format!("{key}="))).unwrap_or("?").to_string()
        };
        let longest = says.iter().filter_map(|s| field(s, "longest_wait_ms").parse::<f64>().ok()).fold(0.0, f64::max);
        let waited: f64 = says.iter().filter_map(|s| field(s, "total_wait_ms").parse::<f64>().ok()).sum();
        println!("-- {label}");
        println!("   writers finished ok         {ok}   (both took {:.0} ms together; {waited:.0} ms of that was waiting for the lock)", ms(took));
        println!("   expected                    lines {}, distinct {}, rev {}, nothing broken", 2 * WRITES_EACH, 2 * WRITES_EACH, 2 * WRITES_EACH);
        println!(
            "   found                       lines {}, distinct {}, rev {}",
            field(&said, "lines"),
            field(&said, "distinct"),
            field(&said, "rev")
        );
        println!(
            "   the reader ({} reads)        errors {} · half task.toml {} · rev not a number {} · rev went backwards {} · broken log lines {} · log ended mid-line {} · rev ahead of the log {}",
            field(&said, "reads"),
            field(&said, "errors"),
            field(&said, "toml_bad"),
            field(&said, "rev_bad"),
            field(&said, "rev_backwards"),
            field(&said, "log_broken"),
            field(&said, "log_torn"),
            field(&said, "rev_ahead_of_log")
        );
        println!("   longest wait for the lock   {longest:.1} ms\n");
    }
    println!("Windows: not run here. TK2's race test, in CI on windows-latest, is the answer there.");
    Ok(())
}

// --------------------------------------------------------------------------------------------------------------------------- 4: as built

/// A driver, spoken to on its wire (`Content-Length` frames on stdio) with the test hooks on, so `vnoc/test/stats` can be asked for.
struct RawDriver {
    child: Child,
    stdin: ChildStdin,
    out: BufReader<ChildStdout>,
    next: u64,
    name: String,
    version: String,
    extensions: Vec<String>,
    started_in: Duration,
}

impl RawDriver {
    fn start(path: &Path) -> Result<RawDriver, Fail> {
        let started = Instant::now();
        let mut child = Command::new(path)
            .env("VNOC_TEST_HOOKS", "1")
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("cannot start {}: {e}", path.display()))?;
        let stdin = child.stdin.take().unwrap();
        let out = BufReader::new(child.stdout.take().unwrap());
        let mut d = RawDriver {
            child,
            stdin,
            out,
            next: 0,
            name: String::new(),
            version: String::new(),
            extensions: Vec::new(),
            started_in: Duration::ZERO,
        };
        let init = d.request("initialize", json!({ "protocol": 1 }))?;
        let info: InitializeResult = serde_json::from_value(init)?;
        d.name = info.name;
        d.version = info.version;
        d.extensions = info.files.map(|f| f.extensions).unwrap_or_default();
        d.send(&json!({ "jsonrpc": "2.0", "method": "initialized", "params": {} }))?;
        d.started_in = started.elapsed();
        Ok(d)
    }

    fn send(&mut self, v: &Value) -> Result<(), Fail> {
        let body = serde_json::to_vec(v)?;
        write!(self.stdin, "Content-Length: {}\r\n\r\n", body.len())?;
        self.stdin.write_all(&body)?;
        self.stdin.flush()?;
        Ok(())
    }

    fn request(&mut self, method: &str, params: Value) -> Result<Value, Fail> {
        self.next += 1;
        let id = self.next;
        self.send(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params }))?;
        loop {
            let mut line = String::new();
            self.out.read_line(&mut line)?;
            let len: usize = line.strip_prefix("Content-Length:").ok_or("a stray line from the driver")?.trim().parse()?;
            let mut blank = String::new();
            self.out.read_line(&mut blank)?;
            let mut buf = vec![0u8; len];
            self.out.read_exact(&mut buf)?;
            let msg: Value = serde_json::from_slice(&buf)?;
            if msg.get("id").and_then(Value::as_u64) != Some(id) {
                continue;
            }
            if let Some(e) = msg.get("error") {
                return Err(format!("{method}: {e}").into());
            }
            return Ok(msg["result"].clone());
        }
    }

    fn outline_text(&mut self, file: &str, text: &str) -> Result<OutlineResult, Fail> {
        let r = self.request(method::OUTLINE, json!({ "text": text, "file": file }))?;
        Ok(serde_json::from_value(r)?)
    }

    fn stats(&mut self) -> Result<Value, Fail> {
        self.request("vnoc/test/stats", json!({}))
    }

    fn owns(&self, file: &str) -> bool {
        let ext = file.rsplit_once('.').map_or("", |(_, e)| e);
        self.extensions.iter().any(|e| e == ext)
    }
}

impl Drop for RawDriver {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// One def of one text, with the hash of its lines (ID lines left out, as `tours/hash.rs` does).
#[derive(Clone, Debug)]
struct NodeRow {
    /// the qualname, with `#n` for the n-th def of the same name in the file
    address: String,
    id: Option<String>,
    hash: String,
    lines: u32,
    /// the first line of the def's range, 1-based
    first: u32,
}

fn inside(inner: &Def, outer: &Def) -> bool {
    inner.range.start.line >= outer.range.start.line && inner.range.end.line <= outer.range.end.line
}

fn node_rows(outline: &OutlineResult, text: &str) -> Vec<NodeRow> {
    let mut seen: BTreeMap<&str, u32> = BTreeMap::new();
    let file_id = outline.file_id.as_deref();
    outline
        .defs
        .iter()
        .map(|def| {
            let n = seen.entry(def.qualname.as_str()).or_insert(0);
            *n += 1;
            let mut markers: Vec<&str> = outline.defs.iter().filter(|o| inside(o, def)).filter_map(|o| o.id.as_deref()).collect();
            markers.extend(file_id);
            let (first, last) = (def.range.start.line + 1, def.range.end.line + 1);
            NodeRow {
                address: if *n == 1 { def.qualname.clone() } else { format!("{}#{n}", def.qualname) },
                id: def.id.clone(),
                hash: hash::of(&hash::lines_of(text, first, last), &markers).to_string(),
                lines: last - first + 1,
                first,
            }
        })
        .collect()
}

#[derive(Default, Debug, Clone)]
struct Counts {
    created: Vec<String>,
    removed: Vec<String>,
    changed: Vec<String>,
    same: usize,
}

/// Two outlines of one file compared: by ID, then by address.
fn compare(before: &[NodeRow], after: &[NodeRow]) -> Counts {
    let mut counts = Counts::default();
    let mut used = vec![false; before.len()];
    let mut matched: Vec<Option<usize>> = vec![None; after.len()];
    for (j, a) in after.iter().enumerate() {
        if let Some(id) = &a.id
            && let Some(i) = before.iter().enumerate().position(|(i, b)| !used[i] && b.id.as_ref() == Some(id))
        {
            used[i] = true;
            matched[j] = Some(i);
        }
    }
    for (j, a) in after.iter().enumerate() {
        if matched[j].is_none()
            && let Some(i) = before.iter().enumerate().position(|(i, b)| !used[i] && b.address == a.address)
        {
            used[i] = true;
            matched[j] = Some(i);
        }
    }
    for (j, a) in after.iter().enumerate() {
        match matched[j] {
            None => counts.created.push(a.address.clone()),
            Some(i) if before[i].hash != a.hash => counts.changed.push(a.address.clone()),
            Some(_) => counts.same += 1,
        }
    }
    for (i, b) in before.iter().enumerate() {
        if !used[i] {
            counts.removed.push(b.address.clone());
        }
    }
    counts
}

struct Drivers(Vec<RawDriver>);

impl Drivers {
    fn for_file(&mut self, file: &str) -> Option<&mut RawDriver> {
        self.0.iter_mut().find(|d| d.owns(file))
    }
}

#[derive(Default)]
struct Opts {
    drivers: Vec<PathBuf>,
    paths: Vec<String>,
    disk: bool,
    runs: usize,
    positional: Vec<String>,
}

fn parse_opts(args: &[String]) -> Result<Opts, Fail> {
    let mut o = Opts { runs: 5, ..Opts::default() };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--driver" => o.drivers.push(PathBuf::from(it.next().ok_or("--driver wants a path")?)),
            "--path" => o.paths.push(it.next().ok_or("--path wants a pathspec")?.clone()),
            "--runs" => o.runs = it.next().ok_or("--runs wants a number")?.parse()?,
            "--disk" => o.disk = true,
            other => o.positional.push(other.to_string()),
        }
    }
    Ok(o)
}

fn start_drivers(paths: &[PathBuf]) -> Result<Drivers, Fail> {
    let mut v = Vec::new();
    for p in paths {
        let d = RawDriver::start(p)?;
        println!("driver {} {} ({}) owns .{} (started and shaken hands in {:.1} ms)", d.name, d.version, p.display(), d.extensions.join(" ."), ms(d.started_in));
        v.push(d);
    }
    Ok(Drivers(v))
}

fn built_main(args: &[String]) -> Result<(), Fail> {
    match args[0].as_str() {
        "cases" => {
            let o = parse_opts(&args[1..])?;
            built_cases(&o)
        }
        "ids" => {
            let o = parse_opts(&args[1..])?;
            built_ids(&o)
        }
        "landed" => {
            let o = parse_opts(&args[1..])?;
            if o.positional.len() != 3 {
                return Err(USAGE.into());
            }
            built_landed(&o)
        }
        _ => {
            let o = parse_opts(args)?;
            if o.positional.len() != 3 {
                return Err(USAGE.into());
            }
            built_range(&o)
        }
    }
}

/// One file's result.
struct FileResult {
    status: String,
    path: String,
    old_path: Option<String>,
    driver: bool,
    counts: Counts,
    before_errors: Option<usize>,
    after_errors: Option<usize>,
    note: String,
}

#[derive(Default, Clone, Copy)]
struct Phases {
    diff: f64,
    show: f64,
    outline_before: f64,
    disk: f64,
    outline_after: f64,
    total: f64,
}

/// `git diff --name-status -z -M base head [-- pathspec]`: (status letter, path, old path for a rename).
fn changed_files(repo: &Path, base: &str, head: &str, paths: &[String]) -> Result<Vec<(String, String, Option<String>)>, Fail> {
    let mut args = vec!["diff", "--name-status", "-z", "-M", base, head];
    if !paths.is_empty() {
        args.push("--");
        args.extend(paths.iter().map(String::as_str));
    }
    let out = git(repo, &args);
    if !out.ok() {
        return Err(format!("git diff: {}", out.stderr).into());
    }
    let mut parts = out.stdout.split('\0').filter(|s| !s.is_empty());
    let mut files = Vec::new();
    while let Some(status) = parts.next() {
        let letter = status.chars().next().unwrap_or('?');
        if letter == 'R' || letter == 'C' {
            let old = parts.next().unwrap_or("").to_string();
            let new = parts.next().unwrap_or("").to_string();
            files.push((letter.to_string(), new, Some(old)));
        } else {
            files.push((letter.to_string(), parts.next().unwrap_or("").to_string(), None));
        }
    }
    Ok(files)
}

fn rows_of(driver: &mut RawDriver, file: &str, text: &str) -> Result<(Vec<NodeRow>, usize), Fail> {
    let outline = driver.outline_text(file, text)?;
    Ok((node_rows(&outline, text), outline.syntax_errors.len()))
}

/// The whole of `built` once: what the product would do for a range (`model/04` §4).
fn one_pass(repo: &Path, base: &str, head: &str, o: &Opts, drivers: &mut Drivers) -> Result<(Vec<FileResult>, Phases), Fail> {
    let mut ph = Phases::default();
    let all = Instant::now();
    let t = Instant::now();
    let files = changed_files(repo, base, head, &o.paths)?;
    ph.diff = ms(t.elapsed());
    let mut results = Vec::new();
    for (status, path, old) in files {
        let mut r = FileResult {
            status: status.clone(),
            path: path.clone(),
            old_path: old.clone(),
            driver: drivers.for_file(&path).is_some(),
            counts: Counts::default(),
            before_errors: None,
            after_errors: None,
            note: String::new(),
        };
        if !r.driver {
            r.note = "no driver: not outlined".into();
            results.push(r);
            continue;
        }
        let old_path = old.clone().unwrap_or_else(|| path.clone());
        // before
        let mut before = Vec::new();
        if status != "A" {
            let t = Instant::now();
            let text = git_show(repo, base, &old_path);
            ph.show += ms(t.elapsed());
            match text {
                Ok(text) => {
                    let t = Instant::now();
                    match rows_of(drivers.for_file(&old_path).unwrap(), &old_path, &text) {
                        Ok((rows, errors)) => {
                            before = rows;
                            r.before_errors = Some(errors);
                        }
                        Err(e) => r.note = format!("the driver refused the file at the base: {e}"),
                    }
                    ph.outline_before += ms(t.elapsed());
                }
                Err(e) => r.note = format!("not readable at the base: {e}"),
            }
        }
        // after
        let mut after = Vec::new();
        if status != "D" {
            let t = Instant::now();
            let text = if o.disk {
                fs::read_to_string(repo.join(&path)).map_err(|e| e.to_string())
            } else {
                git_show(repo, head, &path)
            };
            if o.disk {
                ph.disk += ms(t.elapsed());
            } else {
                ph.show += ms(t.elapsed());
            }
            match text {
                Ok(text) => {
                    let t = Instant::now();
                    match rows_of(drivers.for_file(&path).unwrap(), &path, &text) {
                        Ok((rows, errors)) => {
                            after = rows;
                            r.after_errors = Some(errors);
                        }
                        Err(e) => r.note = format!("the driver refused the file now: {e}"),
                    }
                    ph.outline_after += ms(t.elapsed());
                }
                Err(e) => r.note = format!("not readable now: {e}"),
            }
        }
        r.counts = compare(&before, &after);
        results.push(r);
    }
    ph.total = ms(all.elapsed());
    Ok((results, ph))
}

fn built_range(o: &Opts) -> Result<(), Fail> {
    let (repo, base, head) = (Path::new(&o.positional[0]), &o.positional[1], &o.positional[2]);
    println!("check 4: as built for {base}..{head} in {} ({} runs{})", repo.display(), o.runs, if o.disk { ", after-side read from disk" } else { ", after-side read with `git show`" });
    let mut drivers = start_drivers(&o.drivers)?;
    let mut runs: Vec<Phases> = Vec::new();
    let mut last = None;
    for _ in 0..o.runs {
        let (results, ph) = one_pass(repo, base, head, o, &mut drivers)?;
        runs.push(ph);
        last = Some(results);
    }
    let results = last.unwrap_or_default();
    let with_driver = results.iter().filter(|r| r.driver).count();
    println!("\nfiles changed: {} · with a driver: {with_driver} · no driver: {}", results.len(), results.len() - with_driver);
    let (mut created, mut removed, mut changed, mut same) = (0, 0, 0, 0);
    for r in &results {
        created += r.counts.created.len();
        removed += r.counts.removed.len();
        changed += r.counts.changed.len();
        same += r.counts.same;
    }
    println!("nodes: created {created} · removed {removed} · changed {changed} · the same {same}");
    if results.len() <= 25 {
        for r in &results {
            println!(
                "  {:<2} {}{}  +{} -{} ~{} ={}  syntax errors base/now {}/{}{}",
                r.status,
                r.path,
                r.old_path.as_ref().map_or(String::new(), |o| format!(" (from {o})")),
                r.counts.created.len(),
                r.counts.removed.len(),
                r.counts.changed.len(),
                r.counts.same,
                r.before_errors.map_or("-".into(), |n| n.to_string()),
                r.after_errors.map_or("-".into(), |n| n.to_string()),
                if r.note.is_empty() { String::new() } else { format!("  [{}]", r.note) }
            );
        }
    }
    // a `.tsx` at the base, read as `.ts` and as `.tsx`
    for r in results.iter().filter(|r| r.path.ends_with(".tsx") && r.status != "A") {
        let old = r.old_path.clone().unwrap_or_else(|| r.path.clone());
        if let (Ok(text), Some(d)) = (git_show(repo, base, &old), drivers.for_file(&r.path)) {
            let as_tsx = d.outline_text(&old, &text).map(|x| (x.defs.len(), x.syntax_errors.len()));
            let ts_name = old.trim_end_matches('x').to_string();
            let as_ts = d.outline_text(&ts_name, &text).map(|x| (x.defs.len(), x.syntax_errors.len()));
            println!("  .tsx at the base: {old}: as .tsx {:?} · the same text named .ts {:?}  (defs, syntax errors)", as_tsx.ok(), as_ts.ok());
        }
    }
    let col = |f: fn(&Phases) -> f64| -> f64 {
        let mut v: Vec<f64> = runs.iter().map(f).collect();
        median_min_max(&mut v).0
    };
    println!("\n[measure] median of {} runs, ms (the driver is already running; its start is shown above)", runs.len());
    println!("  git diff --name-status                 {:>8.1}", col(|p| p.diff));
    println!("  git show (one process per file)        {:>8.1}", col(|p| p.show));
    println!("  outline_text, the base                 {:>8.1}", col(|p| p.outline_before));
    println!("  read from disk                         {:>8.1}", col(|p| p.disk));
    println!("  outline_text, now                      {:>8.1}", col(|p| p.outline_after));
    let mut totals: Vec<f64> = runs.iter().map(|p| p.total).collect();
    let (median, min, max) = median_min_max(&mut totals);
    println!("  TOTAL                                  {median:>8.1}   (min {min:.1}, max {max:.1}, {} runs)", runs.len());
    for d in &mut drivers.0 {
        match d.stats() {
            Ok(s) => println!("driver {} `vnoc/test/stats`: {s}", d.name),
            Err(e) => println!("driver {} `vnoc/test/stats`: not answered ({e})", d.name),
        }
    }
    Ok(())
}

// ---- `built cases`: what it gives for the seven situations, in a scratch repository

fn built_cases(o: &Opts) -> Result<(), Fail> {
    if o.drivers.is_empty() {
        return Err("built cases wants --driver <python driver>".into());
    }
    let root = temp_folder("cases")?;
    let _ = CEILING.set(real(&root));
    let repo = root.join("repo");
    fs::create_dir_all(&repo)?;
    must(&repo, &["init", "-q", "-b", "main"])?;
    let id_fn = "def moved_with_id():\n    \"\"\"Carries an ID.\n\n    ID: 0Q8V5W4T2F7KX9M3B6D1RZ4H7K\n    \"\"\"\n    return 3\n";
    let put = |name: &str, text: &str| fs::write(repo.join(name), text);
    put("a.py", &format!("def keep():\n    return 1\n\n\ndef moved():\n    return 2\n\n\n{id_fn}"))?;
    put("b.py", "def other():\n    return 9\n")?;
    put("c.py", "from os import path\n\n\ndef uses():\n    return path\n")?;
    put("d.py", "def doomed():\n    return 0\n")?;
    put("e.py", "def renamed_file():\n    return 5\n")?;
    put("notes.txt", "one\n")?;
    put("broken.py", "def broken(:\n    return 1\n")?;
    must(&repo, &["add", "--", "."])?;
    must(&repo, &["commit", "-q", "-m", "base"])?;
    let base = must(&repo, &["rev-parse", "HEAD"])?.trim().to_string();
    // the changes
    put("new.py", "def added_one():\n    return 1\n\n\ndef added_two():\n    return 2\n")?;
    must(&repo, &["rm", "-q", "--", "d.py"])?;
    must(&repo, &["mv", "e.py", "e2.py"])?;
    put("a.py", "def keep():\n    return 1\n")?;
    put("b.py", &format!("def other():\n    return 9\n\n\ndef moved():\n    return 2\n\n\n{id_fn}"))?;
    put("c.py", "import sys\nfrom os import path\n\n\ndef uses():\n    return path\n")?;
    put("notes.txt", "one\ntwo\n")?;
    put("broken.py", "def broken():\n    return 1\n")?;
    must(&repo, &["add", "-A", "--", "."])?;
    must(&repo, &["commit", "-q", "-m", "head"])?;
    let head = must(&repo, &["rev-parse", "HEAD"])?.trim().to_string();
    println!("check 4, by hand: seven cases in a scratch repository ({base:.8}..{head:.8})\n");
    let mut drivers = start_drivers(&o.drivers)?;
    let (results, _) = one_pass(&repo, &base, &head, &Opts { runs: 1, ..Opts::default() }, &mut drivers)?;
    for r in &results {
        println!(
            "  {:<2} {:<10}{}  created {:?} · removed {:?} · changed {:?} · the same {}  syntax errors base/now {}/{}{}",
            r.status,
            r.path,
            r.old_path.as_ref().map_or(String::new(), |o| format!(" (from {o})")),
            r.counts.created,
            r.counts.removed,
            r.counts.changed,
            r.counts.same,
            r.before_errors.map_or("-".into(), |n| n.to_string()),
            r.after_errors.map_or("-".into(), |n| n.to_string()),
            if r.note.is_empty() { String::new() } else { format!("  [{}]", r.note) }
        );
    }
    // a function moved between files: the pass across files, by ID
    let removed: Vec<(&str, &String)> = results.iter().flat_map(|r| r.counts.removed.iter().map(move |n| (r.path.as_str(), n))).collect();
    let created: Vec<(&str, &String)> = results.iter().flat_map(|r| r.counts.created.iter().map(move |n| (r.path.as_str(), n))).collect();
    println!("\nmoved between files: removed {removed:?}; created {created:?}");
    for (commit, file) in [(&base, "a.py"), (&head, "b.py")] {
        if let Ok(text) = git_show(&repo, commit, file)
            && let Some(d) = drivers.for_file(file)
            && let Ok((rows, _)) = rows_of(d, file, &text)
        {
            println!("  ids the driver read in {file} at {commit:.8}: {:?}", rows.iter().map(|r| (r.address.as_str(), r.id.as_deref())).collect::<Vec<_>>());
        }
    }
    println!("  (the plan's rule: no moved without an ID. `moved_with_id` carries an ID, so a pass across files could join the two; `moved` carries none.)");
    let _ = fs::remove_dir_all(&root);
    Ok(())
}

// ---- `built ids`: the hash of a def, before and after IDs are written into the code above it

fn offset_of(text: &str, line: u32, character: u32) -> usize {
    let mut start = 0usize;
    for (n, l) in text.split_inclusive('\n').enumerate() {
        if n as u32 == line {
            let mut units = 0u32;
            for (i, c) in l.char_indices() {
                if units >= character {
                    return start + i;
                }
                units += c.len_utf16() as u32;
            }
            return start + l.trim_end_matches(['\n', '\r']).len();
        }
        start += l.len();
    }
    text.len()
}

fn apply_edits(text: &str, edits: &[TextEdit]) -> String {
    let mut spans: Vec<(usize, usize, &str)> = edits
        .iter()
        .map(|e| (offset_of(text, e.range.start.line, e.range.start.character), offset_of(text, e.range.end.line, e.range.end.character), e.new_text.as_str()))
        .collect();
    spans.sort_by_key(|s| std::cmp::Reverse(s.0));
    let mut out = text.to_string();
    for (a, b, new) in spans {
        out.replace_range(a..b, new);
    }
    out
}

const TS_SAMPLE: &str = "/** Adds two numbers. */\nexport function add(a: number, b: number): number {\n  return a + b;\n}\n\nexport function plain(x: number) {\n  return x;\n}\n\n/**\n * A class.\n *\n * With a second paragraph.\n */\nexport class Box {\n  /** The value. */\n  get(): number {\n    return 1;\n  }\n\n  set(n: number) {\n    return n;\n  }\n}\n\nexport const arrow = (x: number) => x + 1;\n";

fn built_ids(o: &Opts) -> Result<(), Fail> {
    if o.drivers.is_empty() {
        return Err("built ids wants --driver <typescript driver>".into());
    }
    let mut drivers = start_drivers(&o.drivers)?;
    let mut inputs: Vec<(String, String)> = vec![("(built-in sample.ts)".into(), TS_SAMPLE.into())];
    for f in &o.positional {
        inputs.push((f.clone(), fs::read_to_string(f)?));
    }
    println!("check 4: is a def's hash the same before and after an ID is written into the code above it?");
    let (mut total, mut same_all) = (0, 0);
    for (label, text) in &inputs {
        let file = if label.starts_with('(') { "sample.ts".to_string() } else { label.clone() };
        let name = file.rsplit('/').next().unwrap_or(&file).to_string();
        let d = drivers.for_file(&name).ok_or("no driver for this file")?;
        let before_outline = d.outline_text(&name, text)?;
        let before = node_rows(&before_outline, text);
        let ids: Vec<PlanId> = {
            let mut seen: BTreeMap<&str, u32> = BTreeMap::new();
            before_outline
                .defs
                .iter()
                .enumerate()
                .filter(|(_, def)| def.id.is_none())
                .map(|(i, def)| {
                    let n = seen.entry(def.qualname.as_str()).or_insert(0);
                    *n += 1;
                    let _ = i;
                    PlanId { qualname: def.qualname.clone(), occurrence: *n, id: format!("{:0>26}", format!("T{i}K{}", before.len())), replace_existing: false }
                })
                .collect()
        };
        let plan: PlanIdsResult = serde_json::from_value(d.request(
            method::PLAN_IDS,
            serde_json::to_value(PlanIdsParams { text: text.clone(), file: Some(name.clone()), version: 1, ids })?,
        )?)?;
        let new_text = apply_edits(text, &plan.edits);
        let after_outline = d.outline_text(&name, &new_text)?;
        let after = node_rows(&after_outline, &new_text);
        println!("\n{label}: {} defs; IDs written for {}; skipped {}; unmatched {}", before.len(), plan.written.len(), plan.skipped.len(), plan.unmatched.len());
        for b in &before {
            let a = after.iter().find(|a| a.address == b.address);
            let (verdict, shown) = match a {
                Some(a) => (a.hash == b.hash, format!("{} -> {}  lines {} -> {}", b.hash, a.hash, b.lines, a.lines)),
                None => (false, "def not found after".into()),
            };
            total += 1;
            same_all += usize::from(verdict);
            println!("  [{}] {:<28} first line {:>3}  {shown}", if verdict { "same" } else { "CHANGED" }, b.address, b.first);
        }
        if label.starts_with('(') {
            println!("--- the sample, with the IDs written ---\n{new_text}---");
        }
    }
    println!("\n{same_all} of {total} defs have the same hash after the ID is written.");
    Ok(())
}

// ---- `built landed`: for 50 nodes, each one's hash on the main branch against a kept hash

fn built_landed(o: &Opts) -> Result<(), Fail> {
    let (repo, kept, main) = (Path::new(&o.positional[0]), &o.positional[1], &o.positional[2]);
    if o.drivers.is_empty() {
        return Err("built landed wants --driver <path>".into());
    }
    let mut drivers = start_drivers(&o.drivers)?;
    let ext_ok = |d: &mut Drivers, f: &str| d.for_file(f).is_some();
    let listed = must(repo, &["ls-tree", "-r", "--name-only", kept])?;
    let changed: BTreeSet<String> = must(repo, &["diff", "--name-only", kept, main])?.lines().map(String::from).collect();
    let at_main: BTreeSet<String> = must(repo, &["ls-tree", "-r", "--name-only", main])?.lines().map(String::from).collect();
    // 25 nodes from files changed between the two commits, 25 from files that were not, each file present at both
    let mut wanted: Vec<(String, NodeRow)> = Vec::new();
    for (take_changed, quota) in [(true, 25usize), (false, 25)] {
        let mut got = 0;
        for f in listed.lines() {
            if got >= quota {
                break;
            }
            if !ext_ok(&mut drivers, f) || changed.contains(f) != take_changed || !at_main.contains(f) {
                continue;
            }
            let text = git_show(repo, kept, f)?;
            let (rows, _) = rows_of(drivers.for_file(f).unwrap(), f, &text)?;
            for r in rows.into_iter().take(3) {
                if got < quota {
                    wanted.push((f.to_string(), r));
                    got += 1;
                }
            }
        }
    }
    let files: BTreeSet<&String> = wanted.iter().map(|(f, _)| f).collect();
    println!("landed: {} nodes in {} files; the kept hash is each node's at {kept}, main is {main}", wanted.len(), files.len());
    let mut with_log: Vec<f64> = Vec::new();
    let mut plain: Vec<f64> = Vec::new();
    let mut tally = (0usize, 0usize, 0usize, 0usize);
    for run in 0..o.runs {
        let started = Instant::now();
        let mut by_file: BTreeMap<&String, Vec<NodeRow>> = BTreeMap::new();
        for f in &files {
            let text = git_show(repo, main, f)?;
            let (rows, _) = rows_of(drivers.for_file(f).unwrap(), f, &text)?;
            by_file.insert(f, rows);
        }
        let (mut same, mut differs, mut gone) = (0usize, 0usize, 0usize);
        let mut differing_files: BTreeSet<&String> = BTreeSet::new();
        for (f, node) in &wanted {
            let rows = &by_file[f];
            let now = node.id.as_ref().and_then(|id| rows.iter().find(|r| r.id.as_ref() == Some(id))).or_else(|| rows.iter().find(|r| r.address == node.address));
            match now {
                Some(n) if n.hash == node.hash => same += 1,
                Some(_) => {
                    differs += 1;
                    differing_files.insert(f);
                }
                None => gone += 1,
            }
        }
        let first = ms(started.elapsed());
        // the node differs: has a later commit touched its file? (one `git log` per such file)
        let mut later = 0usize;
        for f in &differing_files {
            let out = git(repo, &["log", "--format=%H", "-n", "1", &format!("{kept}..{main}"), "--", f]);
            later += usize::from(!out.stdout.trim().is_empty());
        }
        let second = ms(started.elapsed());
        plain.push(first);
        with_log.push(second);
        if run == 0 {
            tally = (same, differs, gone, later);
        }
    }
    println!("found: the same as kept {} · differs {} · gone {} · (of the files whose nodes differ, with a later commit in `git log`: {})", tally.0, tally.1, tally.2, tally.3);
    let (m1, a1, b1) = median_min_max(&mut plain);
    let (m2, a2, b2) = median_min_max(&mut with_log);
    println!("[measure] median of {} runs, ms (the driver is running):", o.runs);
    println!("  git show + outline + hash for the {} files, compared    {m1:>8.1}   (min {a1:.1}, max {b1:.1})", files.len());
    println!("  the same + one `git log` per file whose nodes differ    {m2:>8.1}   (min {a2:.1}, max {b2:.1})");
    Ok(())
}

// ------------------------------------------------------------------------------------------------------------------------- 6: planfile

const WRITE_KEYS: [&str; 4] = ["creates", "changes", "adds", "removes"];
const TASK_KEYS: [&str; 22] = [
    "key", "title", "under", "kind", "check", "plan", "creates", "changes", "adds", "removes", "node-kind", "why", "reads", "needs", "ripple", "ok", "unit", "step",
    "commit", "type", "options", "closes",
];

fn item_to_json(item: &toml_edit::Item) -> Value {
    use toml_edit::Item;
    match item {
        Item::None => Value::Null,
        Item::Value(v) => value_to_json(v),
        Item::Table(t) => Value::Object(t.iter().map(|(k, v)| (k.to_string(), item_to_json(v))).collect()),
        Item::ArrayOfTables(a) => Value::Array(a.iter().map(|t| Value::Object(t.iter().map(|(k, v)| (k.to_string(), item_to_json(v))).collect())).collect()),
    }
}

fn value_to_json(v: &toml_edit::Value) -> Value {
    use toml_edit::Value as T;
    match v {
        T::String(s) => Value::String(s.value().clone()),
        T::Integer(i) => json!(*i.value()),
        T::Float(f) => json!(*f.value()),
        T::Boolean(b) => Value::Bool(*b.value()),
        T::Datetime(d) => Value::String(d.value().to_string()),
        T::Array(a) => Value::Array(a.iter().map(value_to_json).collect()),
        T::InlineTable(t) => Value::Object(t.iter().map(|(k, v)| (k.to_string(), value_to_json(v))).collect()),
    }
}

/// One task as read: its fields, and where it hangs (the key of its parent, or the path of its place in a nested file).
struct PlanTask {
    label: String,
    parent: Option<String>,
    fields: serde_json::Map<String, Value>,
    has_children: bool,
}

#[derive(Default)]
struct PlanReport {
    form: &'static str,
    parsed: bool,
    parse_error: String,
    tasks: usize,
    /// (task label, problem)
    problems: Vec<(String, String)>,
    multi_write: Vec<String>,
    /// (task label, the why, its words)
    whys: Vec<(String, String, usize)>,
}

fn flatten_nested(tasks: &[Value], parent: Option<&str>, path: &str, out: &mut Vec<PlanTask>, report: &mut PlanReport) {
    for (n, t) in tasks.iter().enumerate() {
        let label = format!("{path}{}", n + 1);
        let Some(obj) = t.as_object() else {
            report.problems.push((label, "a task is not an object".into()));
            continue;
        };
        let mut fields = obj.clone();
        let children = fields.remove("children");
        let kids: Vec<Value> = children.and_then(|c| c.as_array().cloned()).unwrap_or_default();
        out.push(PlanTask { label: label.clone(), parent: parent.map(String::from), fields, has_children: !kids.is_empty() });
        flatten_nested(&kids, Some(&label), &format!("{label}."), out, report);
    }
}

fn check_task(r: &PlanTask, flat: bool, keys_before: &BTreeSet<String>, report: &mut PlanReport) {
    let mut problem = |m: String| report.problems.push((r.label.clone(), m));
    let f = &r.fields;
    for k in f.keys() {
        if !TASK_KEYS.contains(&k.as_str()) {
            problem(format!("unknown key `{k}`"));
        }
    }
    if !flat && f.contains_key("under") {
        problem("`under` in a nested file (the nesting says it)".into());
    }
    if flat {
        if f.get("key").and_then(Value::as_str).is_none() {
            problem("missing `key`".into());
        }
        if let Some(under) = f.get("under") {
            match under.as_str() {
                Some(u) if keys_before.contains(u) => {}
                Some(u) => problem(format!("`under = \"{u}\"` names no earlier key")),
                None => problem("`under` is not a string".into()),
            }
        }
    }
    let writes: Vec<&str> = WRITE_KEYS.iter().copied().filter(|k| f.contains_key(*k)).collect();
    let no_code = f.get("type").and_then(Value::as_str) == Some("no-code");
    if writes.len() > 1 {
        report.multi_write.push(r.label.clone());
        problem(format!("more than one write: {}", writes.join(" + ")));
    }
    if writes.is_empty() {
        if !r.has_children && !no_code {
            problem("no children, no write, and not `type = \"no-code\"`".into());
        }
        if f.get("title").and_then(Value::as_str).is_none_or(str::is_empty) {
            problem("missing `title` (a task with children has one)".into());
        }
    } else {
        if r.has_children {
            problem("a task with a write has children".into());
        }
        match f.get("why").and_then(Value::as_str) {
            Some(w) if !w.trim().is_empty() => {
                let node = writes.first().and_then(|k| f.get(*k)).and_then(Value::as_str).unwrap_or("");
                let name = node.rsplit("::").next().unwrap_or("").to_lowercase();
                let role = writes.first().copied().unwrap_or("");
                let words = w
                    .split_whitespace()
                    .filter(|x| {
                        let x = x.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
                        x != name && x != role && x != "the" && x != "a" && x != "an" && !x.is_empty()
                    })
                    .count();
                report.whys.push((r.label.clone(), w.to_string(), words));
            }
            _ => problem("a leaf with no `why`".into()),
        }
        if f.get("creates").is_some() {
            match f.get("node-kind").and_then(Value::as_str) {
                Some("function" | "class" | "file" | "folder") => {}
                Some(other) => problem(format!("`node-kind = \"{other}\"`: function · class · file · folder")),
                None => problem("`creates` with no `node-kind`".into()),
            }
        }
    }
    if let Some(reads) = f.get("reads") {
        match reads.as_array() {
            None => problem("`reads` is not a list".into()),
            Some(list) => {
                for (i, e) in list.iter().enumerate() {
                    let ok = e.as_object().is_some_and(|o| {
                        o.get("node").and_then(Value::as_str).is_some()
                            && o.get("why").and_then(Value::as_str).is_some_and(|w| !w.trim().is_empty())
                            && o.keys().all(|k| ["node", "why", "from"].contains(&k.as_str()))
                    });
                    if !ok {
                        problem(format!("reads[{i}] is not {{ node, why }}"));
                    }
                }
            }
        }
    }
    if let Some(rip) = f.get("ripple") {
        let ok = rip.as_object().is_some_and(|o| {
            matches!(o.get("mode").and_then(Value::as_str), Some("with" | "after"))
                && o.get("why").and_then(Value::as_str).is_some()
                && o.get("nodes").and_then(Value::as_array).is_some_and(|ns| {
                    !ns.is_empty()
                        && ns.iter().all(|n| {
                            n.as_object().is_some_and(|n| n.keys().filter(|k| WRITE_KEYS.contains(&k.as_str())).count() == 1 && n.get("tie").and_then(Value::as_str).is_some())
                        })
                })
        });
        if !ok {
            problem("`ripple` is not { mode, why, nodes = [ one write + tie ] }".into());
        }
    }
}

/// Reads one plan file in whichever form its extension names.
fn read_plan(path: &str, text: &str) -> PlanReport {
    let json_form = path.ends_with(".json");
    let mut report = PlanReport { form: if json_form { "nested JSON" } else { "flat TOML" }, ..PlanReport::default() };
    let mut reads: Vec<PlanTask> = Vec::new();
    if json_form {
        let value: Value = match serde_json::from_str(text) {
            Ok(v) => v,
            Err(e) => {
                report.parse_error = e.to_string();
                return report;
            }
        };
        let list = value.get("tasks").and_then(Value::as_array).cloned().or_else(|| value.as_array().cloned());
        let Some(list) = list else {
            report.parse_error = "no `tasks` list at the top".into();
            return report;
        };
        report.parsed = true;
        flatten_nested(&list, None, "", &mut reads, &mut report);
    } else {
        let doc = match text.parse::<toml_edit::DocumentMut>() {
            Ok(d) => d,
            Err(e) => {
                report.parse_error = e.to_string().lines().next().unwrap_or("").to_string();
                return report;
            }
        };
        let Some(list) = doc.get("task").and_then(|t| t.as_array_of_tables()) else {
            report.parse_error = "no `[[task]]` at all".into();
            return report;
        };
        report.parsed = true;
        let unders: BTreeSet<String> = list.iter().filter_map(|t| t.get("under").and_then(|u| u.as_str()).map(String::from)).collect();
        for (n, t) in list.iter().enumerate() {
            let fields: serde_json::Map<String, Value> = t.iter().map(|(k, v)| (k.to_string(), item_to_json(v))).collect();
            let key = fields.get("key").and_then(Value::as_str).unwrap_or("").to_string();
            reads.push(PlanTask {
                label: if key.is_empty() { format!("#{}", n + 1) } else { key.clone() },
                parent: fields.get("under").and_then(Value::as_str).map(String::from),
                has_children: unders.contains(&key) && !key.is_empty(),
                fields,
            });
        }
    }
    report.tasks = reads.len();
    let mut keys_before = BTreeSet::new();
    for r in &reads {
        let before = keys_before.clone();
        check_task(r, !json_form, &before, &mut report);
        if let Some(k) = r.fields.get("key").and_then(Value::as_str) {
            keys_before.insert(k.to_string());
        }
        let _ = &r.parent;
    }
    report
}

const SAMPLE_TOML: &str = r#"[[task]]
key   = "unit"
title = "Add discount codes"
kind  = "feature"
check = "pytest"
plan  = '''
A code typed at checkout takes a percentage off the total.
'''

[[task]]
key    = "store"
under  = "unit"
title  = "Store and look up codes"

[[task]]
key       = "discount"
under     = "store"
creates   = "app/discounts.py::Discount"
node-kind = "class"
why       = "a code and the percentage it takes off"

[[task]]
key       = "find"
under     = "store"
creates   = "app/discounts.py::find_discount"
node-kind = "function"
why       = "look a code up; None when it is not known"
reads     = [ { node = "app/discounts.py::Discount", why = "what a discount holds" } ]

[[task]]
key     = "refuse"
under   = "unit"
changes = "app/checkout.py::checkout_order"
why     = "refuse an unknown code before reserving stock"
reads   = [ { node = "app/discounts.py::find_discount", why = "to look the code up" } ]
check   = "pytest tests/test_checkout.py"
ripple  = { mode = "with", why = "the test of checkout covers an unknown code", nodes = [ { changes = "tests/test_checkout.py::test_checkout", tie = "test" } ] }

[[task]]
key       = "router"
under     = "unit"
creates   = "app/api/discounts.py::discounts_router"
node-kind = "function"
why       = "GET /discounts/<code>: is this code known"
ripple    = { mode = "with", why = "the app serves the new router", nodes = [ { adds = "app/api/app.py::create_app", tie = "list", why = "register the discounts router" } ] }
"#;

const SAMPLE_JSON: &str = r#"{ "tasks": [
  { "title": "Add discount codes", "kind": "feature", "check": "pytest", "plan": "A code typed at checkout takes a percentage off the total.",
    "children": [
      { "title": "Store and look up codes", "children": [
          { "creates": "app/discounts.py::Discount", "node-kind": "class", "why": "a code and the percentage it takes off" },
          { "creates": "app/discounts.py::find_discount", "node-kind": "function", "why": "look a code up; None when it is not known",
            "reads": [ { "node": "app/discounts.py::Discount", "why": "what a discount holds" } ] } ] },
      { "changes": "app/checkout.py::checkout_order", "why": "refuse an unknown code before reserving stock", "check": "pytest tests/test_checkout.py",
        "reads": [ { "node": "app/discounts.py::find_discount", "why": "to look the code up" } ],
        "ripple": { "mode": "with", "why": "the test of checkout covers an unknown code", "nodes": [ { "changes": "tests/test_checkout.py::test_checkout", "tie": "test" } ] } },
      { "creates": "app/api/discounts.py::discounts_router", "node-kind": "function", "why": "GET /discounts/<code>: is this code known",
        "ripple": { "mode": "with", "why": "the app serves the new router", "nodes": [ { "adds": "app/api/app.py::create_app", "tie": "list", "why": "register the discounts router" } ] } } ] } ] }"#;

fn print_plan(path: &str, r: &PlanReport) {
    println!("{path}: {}", r.form);
    if !r.parsed {
        println!("  does NOT parse: {}", r.parse_error);
        return;
    }
    println!("  parses; {} tasks; {} with a wrong or missing field; {} leaves with more than one write", r.tasks, r.problems.iter().map(|p| &p.0).collect::<BTreeSet<_>>().len(), r.multi_write.len());
    for (task, p) in &r.problems {
        println!("    task {task}: {p}");
    }
}

fn planfile(files: &[String]) -> Result<(), Fail> {
    println!("check 6: a parser for each of the two plan-file forms (not the product's)");
    println!("flat TOML: `agents/02` §4 as written. nested JSON: the same keys, with `children` in place of `key` + `under`, and `{{ \"tasks\": [ … ] }}` at the top.");
    println!("(the plan names the nested form but does not spell it out: this shape is this program's own, chosen as the direct translation)\n");
    if files.is_empty() {
        let a = read_plan("sample.toml", SAMPLE_TOML);
        let b = read_plan("sample.json", SAMPLE_JSON);
        print_plan("sample.toml (the plan's own example, 6 tasks)", &a);
        print_plan("sample.json (the same plan, nested)", &b);
        println!("  expected: both parse, 6 tasks, no problem: found {}/{} tasks, {}/{} problems", a.tasks, b.tasks, a.problems.len(), b.problems.len());
        println!("  expected: the same whys in the same order: {}", if a.whys.iter().map(|w| &w.1).eq(b.whys.iter().map(|w| &w.1)) { "yes" } else { "NO" });
        // refusals
        let bad = [
            ("a misspelled key", SAMPLE_TOML.replace("changes = \"app/checkout", "chnages = \"app/checkout"), "sample.toml"),
            ("two writes on one leaf", SAMPLE_TOML.replace("creates   = \"app/discounts.py::Discount\"", "creates   = \"app/discounts.py::Discount\"\nchanges   = \"app/x.py::y\""), "sample.toml"),
            ("a duplicate key (TOML refuses the file)", SAMPLE_TOML.replace("node-kind = \"class\"", "node-kind = \"class\"\nnode-kind = \"function\""), "sample.toml"),
            ("an `under` that names nothing", SAMPLE_TOML.replace("under  = \"unit\"", "under  = \"nothing\""), "sample.toml"),
            ("a leaf with no why (JSON)", SAMPLE_JSON.replace(", \"why\": \"a code and the percentage it takes off\"", ""), "sample.json"),
            ("a trailing comma (JSON refuses the file)", SAMPLE_JSON.replace("\"register the discounts router\" } ] } } ] } ] }", "\"register the discounts router\" }, ] } } ] } ] }"), "sample.json"),
        ];
        for (what, text, name) in bad {
            let r = read_plan(name, &text);
            println!("\n  expected: refused, with the reason — {what}");
            print_plan(&format!("  (as {name})"), &r);
        }
        return Ok(());
    }
    let mut totals = (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);
    let mut by_form: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for f in files {
        let text = fs::read_to_string(f).map_err(|e| format!("{f}: {e}"))?;
        let r = read_plan(f, &text);
        print_plan(f, &r);
        let e = by_form.entry(r.form).or_default();
        e.0 += 1;
        e.1 += usize::from(r.parsed);
        totals.0 += r.tasks;
        totals.1 += r.problems.iter().map(|p| &p.0).collect::<BTreeSet<_>>().len();
        totals.2 += r.multi_write.len();
        let thin = r.whys.iter().filter(|w| w.2 < 3).count();
        totals.3 += thin;
        totals.4 += r.whys.len();
        totals.5 += usize::from(r.parsed);
        println!("  whys: {} (read them by hand; {} have fewer than 3 words once the role and the node's name are dropped)", r.whys.len(), thin);
        for (task, why, words) in &r.whys {
            println!("    {task:<10} [{words:>2} words] {why}");
        }
    }
    println!("\nsummary: {} files; parse the first time: {}", files.len(), totals.5);
    for (form, (n, ok)) in by_form {
        println!("  {form}: {ok} of {n}");
    }
    println!("  tasks {} · tasks with a wrong or missing field {} · leaves with more than one write {} · whys {} of which under 3 words {}", totals.0, totals.1, totals.2, totals.4, totals.3);
    Ok(())
}

// --------------------------------------------------------------------------------------------------------------------------- 8: a big store

struct TaskRead {
    id: String,
    parent: Option<String>,
    place: i64,
    state: String,
    touches: usize,
}

/// Read every `task.toml` under `<store>/tasks/`, parse, and fold into a tree with a roll-up of the states under each task.
fn read_and_fold(store: &Path) -> Result<(usize, usize, BTreeMap<String, usize>), Fail> {
    let mut tasks: Vec<TaskRead> = Vec::new();
    for entry in fs::read_dir(store.join("tasks"))? {
        let text = fs::read_to_string(entry?.path().join("task.toml"))?;
        let doc = text.parse::<toml_edit::DocumentMut>()?;
        tasks.push(TaskRead {
            id: doc["id"].as_str().unwrap_or("").to_string(),
            parent: doc.get("parent").and_then(|p| p.as_str()).map(String::from),
            place: doc.get("place").and_then(|p| p.as_integer()).unwrap_or(0),
            state: doc["state"].as_str().unwrap_or("").to_string(),
            touches: doc.get("touch").and_then(|t| t.as_array_of_tables()).map_or(0, |a| a.len()),
        });
    }
    let mut children: BTreeMap<&str, Vec<&TaskRead>> = BTreeMap::new();
    let mut roots = Vec::new();
    for t in &tasks {
        match &t.parent {
            Some(p) => children.entry(p.as_str()).or_default().push(t),
            None => roots.push(t),
        }
    }
    for list in children.values_mut() {
        list.sort_by_key(|t| t.place);
    }
    fn walk<'a>(t: &'a TaskRead, children: &BTreeMap<&str, Vec<&'a TaskRead>>, states: &mut BTreeMap<String, usize>, depth: usize, deepest: &mut usize) {
        *states.entry(t.state.clone()).or_default() += 1;
        *deepest = (*deepest).max(depth);
        for c in children.get(t.id.as_str()).into_iter().flatten() {
            walk(c, children, states, depth + 1, deepest);
        }
    }
    let mut states = BTreeMap::new();
    let mut deepest = 0;
    for r in &roots {
        walk(r, &children, &mut states, 0, &mut deepest);
    }
    let touches: usize = tasks.iter().map(|t| t.touches).sum();
    let _ = deepest;
    Ok((tasks.len(), touches, states))
}

fn read_logs(store: &Path) -> Result<(usize, BTreeMap<String, usize>), Fail> {
    let mut lines = 0;
    let mut types: BTreeMap<String, usize> = BTreeMap::new();
    for entry in fs::read_dir(store.join("tasks"))? {
        let text = fs::read_to_string(entry?.path().join("log.jsonl"))?;
        for line in text.lines() {
            let v: Value = serde_json::from_str(line)?;
            *types.entry(v["type"].as_str().unwrap_or("?").to_string()).or_default() += 1;
            lines += 1;
        }
    }
    Ok((lines, types))
}

fn make_store(store: &Path, n: usize) -> Result<(), Fail> {
    let _ = fs::remove_dir_all(store);
    for i in 0..n {
        let dir = store.join(format!("tasks/k{i:04x}"));
        fs::create_dir_all(&dir)?;
        let mut toml = format!("id = \"k{i:04x}\"\n");
        if i > 0 {
            toml.push_str(&format!("parent = \"k{:04x}\"\n", (i - 1) / 6));
        }
        toml.push_str(&format!("title = \"Task number {i}\"\nplace = {}\nstate = \"{}\"\nkind = \"feature\"\n", i % 6, ["todo", "doing", "review", "done", "proposed"][i % 5]));
        for t in 0..8 {
            toml.push_str(&format!(
                "\n[[touch]]\nrole = \"{}\"\naddress = \"app/module{}.py::function_{}\"\nwhy = \"change what function {t} does for task {i}\"\nseen = \"0123456789abcdef\"\n",
                ["changes", "reads", "creates", "adds"][t % 4],
                (i + t) % 60,
                t
            ));
        }
        fs::write(dir.join("task.toml"), toml)?;
        fs::write(dir.join("plan.md"), format!("The words of task {i}.\n"))?;
        let mut log = String::new();
        for l in 0..50 {
            log.push_str(&format!("{{\"type\":\"{}\",\"at\":{},\"by\":\"claude-a\",\"text\":\"a note of some length, line {l} of task {i}\"}}\n", ["note", "step", "touch"][l % 3], 1_700_000_000 + l));
        }
        fs::write(dir.join("log.jsonl"), log)?;
    }
    Ok(())
}

fn store(n: &str, dir: Option<&Path>) -> Result<(), Fail> {
    let sizes: Vec<usize> = if n == "both" { vec![300, 2000] } else { vec![n.parse()?] };
    let base = match dir {
        Some(d) => d.to_path_buf(),
        None => temp_folder("store")?,
    };
    println!("check 8: a big store, {} ({}); each task: a task.toml of 8 touches and a log.jsonl of 50 lines", std::env::consts::OS, std::env::consts::ARCH);
    let purge = Command::new("purge").output();
    let can_purge = purge.as_ref().is_ok_and(|o| o.status.success());
    println!(
        "cold = after `purge`: {}",
        if can_purge { "available".to_string() } else { format!("NOT available here (`purge` {}); \"first\" below is the first read in a new process of files just written, which the system's cache still holds", purge.map_or_else(|e| e.to_string(), |o| String::from_utf8_lossy(&o.stderr).trim().to_string())) }
    );
    let runs = 9;
    for size in sizes {
        let store = base.join(format!("store-{size}"));
        let made = Instant::now();
        make_store(&store, size)?;
        println!("\nn = {size} (written in {:.0} ms)", ms(made.elapsed()));
        for with_logs in [false, true] {
            let work = |_: ()| -> Result<f64, Fail> {
                let t = Instant::now();
                let (tasks, _, _) = read_and_fold(&store)?;
                assert_eq!(tasks, size);
                if with_logs {
                    let (lines, _) = read_logs(&store)?;
                    assert_eq!(lines, size * 50);
                }
                Ok(ms(t.elapsed()))
            };
            if can_purge {
                let _ = Command::new("purge").output();
            }
            let first = work(())?;
            let mut samples: Vec<f64> = (0..runs).map(|_| work(())).collect::<Result<_, _>>()?;
            let (median, min, max) = median_min_max(&mut samples);
            println!(
                "  [measure] {}  first {:>7.1} ms · warm median {:>7.1} ms (min {:.1}, max {:.1}, {runs} runs)",
                if with_logs { "task.toml + every log.jsonl  " } else { "task.toml only (read, parse, fold)" },
                first,
                median,
                min,
                max
            );
        }
        // where the time goes: reading the files, parsing them (toml_edit), folding the tree
        let mut split: Vec<(f64, f64, f64)> = Vec::new();
        for _ in 0..runs {
            let t = Instant::now();
            let mut texts = Vec::with_capacity(size);
            for entry in fs::read_dir(store.join("tasks"))? {
                texts.push(fs::read_to_string(entry?.path().join("task.toml"))?);
            }
            let read = ms(t.elapsed());
            let t = Instant::now();
            let docs: Vec<toml_edit::DocumentMut> = texts.iter().map(|x| x.parse().expect("parses")).collect();
            let parse = ms(t.elapsed());
            let t = Instant::now();
            let mut by_parent: BTreeMap<String, usize> = BTreeMap::new();
            for d in &docs {
                *by_parent.entry(d.get("parent").and_then(|p| p.as_str()).unwrap_or("").to_string()).or_default() += 1;
            }
            let fold = ms(t.elapsed());
            split.push((read, parse, fold));
        }
        let med = |f: fn(&(f64, f64, f64)) -> f64| {
            let mut v: Vec<f64> = split.iter().map(f).collect();
            median_min_max(&mut v).0
        };
        println!("  [measure] task.toml only, split: read {:.1} ms · parse {:.1} ms · fold {:.1} ms (medians of {runs})", med(|x| x.0), med(|x| x.1), med(|x| x.2));
        let (tasks, touches, states) = read_and_fold(&store)?;
        println!("  folded: {tasks} tasks, {touches} touches, states {states:?}");
        let (lines, types) = read_logs(&store)?;
        println!("  logs: {lines} lines, types {types:?}");
        if dir.is_none() {
            let _ = fs::remove_dir_all(&store);
        }
    }
    println!("\nthe plan's line: 300 tasks over about 20 ms means `list` and `next` read task.toml files only; a one-shot is near 30 ms (21.05 §3).");
    if dir.is_none() {
        let _ = fs::remove_dir_all(&base);
    }
    Ok(())
}
