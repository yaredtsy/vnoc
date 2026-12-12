//! What a test of the tasks needs (`docs/29-tasks/build/03-phase-1-files-and-commands.md` TK4): the Miniblog fixture copied into a temp repository outside this
//! one, with notes attached by the command line, and a store written from hand-made `task.toml`, `plan.md`, `rules.md` and `log.jsonl` files.
//!
//! The store is written the way `storage/02` lays it out, and not by the code under test. TK5 gives `plan`, and then a test may make its store by running it.
#![allow(dead_code)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

/// One task of a hand-made store.
pub struct Task {
    pub id: &'static str,
    pub toml: &'static str,
    pub plan: Option<&'static str>,
    pub rules: Option<&'static str>,
    pub log: Option<&'static str>,
}

/// A task with nothing but its `task.toml`.
pub const fn task(id: &'static str, toml: &'static str) -> Task {
    Task {
        id,
        toml,
        plan: None,
        rules: None,
        log: None,
    }
}

impl Task {
    pub const fn plan(mut self, text: &'static str) -> Task {
        self.plan = Some(text);
        self
    }
    pub const fn rules(mut self, text: &'static str) -> Task {
        self.rules = Some(text);
        self
    }
    pub const fn log(mut self, text: &'static str) -> Task {
        self.log = Some(text);
        self
    }
}

/// The fixture, copied (`.git` made) into `dir`: a repository outside this one, so that its git root is itself.
pub fn miniblog_copy(dir: &Path, fixture: &Path) {
    copy_dir(fixture, dir);
    let out = Command::new("git")
        .args(["init", "-q"])
        .current_dir(dir)
        .output()
        .expect("git runs");
    assert!(out.status.success(), "git init: {out:?}");
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_dir(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// Where the store of a repository is: git's own folder (`storage/01` §2).
pub fn store_dir(root: &Path) -> PathBuf {
    root.join(".git").join("vnoc").join("tasks")
}

/// Writes a store: `store.toml`, `rev`, and a folder for each task. Nothing is written by the code under test.
pub fn write_store(root: &Path, tasks: &[Task]) {
    let store = store_dir(root);
    std::fs::create_dir_all(store.join("tasks")).unwrap();
    std::fs::write(store.join("store.toml"), "format = 1\n").unwrap();
    std::fs::write(store.join("rev"), "1").unwrap();
    for task in tasks {
        let dir = store.join("tasks").join(task.id);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("task.toml"), task.toml).unwrap();
        if let Some(plan) = task.plan {
            std::fs::write(dir.join("plan.md"), plan).unwrap();
        }
        if let Some(rules) = task.rules {
            std::fs::write(dir.join("rules.md"), rules).unwrap();
        }
        if let Some(log) = task.log {
            std::fs::write(dir.join("log.jsonl"), log).unwrap();
        }
    }
}

/// Every file of the store with its bytes, in order: what a read must leave as it was.
pub fn snapshot(root: &Path) -> Vec<(String, Vec<u8>)> {
    fn walk(dir: &Path, base: &Path, out: &mut Vec<(String, Vec<u8>)>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        let mut entries: Vec<_> = entries.flatten().collect();
        entries.sort_by_key(|e| e.file_name());
        for entry in entries {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, base, out);
            } else {
                let name = path
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((name, std::fs::read(&path).unwrap()));
            }
        }
    }
    let mut out = Vec::new();
    walk(&root.join(".git").join("vnoc"), root, &mut out);
    out
}

/// Runs `command` with `body` on its standard input.
pub fn with_stdin(mut command: Command, body: &str) -> Output {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("vnoc starts");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(body.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

/// Puts `skills: [..]` into the header of the note a command wrote (the command has no flag for it): the note's file, found from the output it printed.
pub fn add_skills(note: &Path, skills: &[&str]) {
    let text = std::fs::read_to_string(note).unwrap();
    let text = text.replacen(
        "\n---\n",
        &format!("\nskills: [{}]\n---\n", skills.join(", ")),
        1,
    );
    std::fs::write(note, text).unwrap();
}
