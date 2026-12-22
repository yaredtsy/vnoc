//! What a test of the tasks needs (`docs/29-tasks/build/03-phase-1-files-and-commands.md` TK4, TK5): the Miniblog fixture copied into a temp repository outside
//! this one, with notes attached by the command line. The store is made by running `plan` (TK5); what `plan` cannot make (a leaf in review, a claim,
//! a question: the work verbs are TK7 and TK8) is written into it by hand, the way `storage/02` lays it out, and not by the code under test.
#![allow(dead_code)]

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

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

/// The folder of a task in the store.
pub fn task_dir(root: &Path, id: &str) -> PathBuf {
    store_dir(root).join("tasks").join(id)
}

/// Rewrites a task's `task.toml` by hand: what the work verbs will one day write (a state, a claim).
pub fn patch_task(root: &Path, id: &str, f: impl FnOnce(&str) -> String) {
    let file = task_dir(root, id).join("task.toml");
    let text = std::fs::read_to_string(&file).unwrap();
    std::fs::write(&file, f(&text)).unwrap();
}

/// Sets the stored `state` of a task, by hand.
pub fn set_state(root: &Path, id: &str, state: &str) {
    patch_task(root, id, |text| {
        let mut done = false;
        let mut out: Vec<String> = text
            .lines()
            .map(|l| {
                if l.starts_with("state = ") {
                    done = true;
                    format!("state = \"{state}\"")
                } else {
                    l.to_string()
                }
            })
            .collect();
        if !done {
            out.insert(0, format!("state = \"{state}\""));
        }
        out.join("\n") + "\n"
    });
}

/// Writes a `[claim]` on a task, by hand: `who` has it.
pub fn set_claim(root: &Path, id: &str, who: &str) {
    patch_task(root, id, |text| {
        format!("{text}\n[claim]\nwho = \"{who}\"\nsince = 2026-12-01T10:00:00Z\n")
    });
}

/// Gives a session its name in the store's `names.toml`, by hand.
pub fn set_name(root: &Path, session: &str, name: &str) {
    let file = store_dir(root).join("names.toml");
    let mut text = std::fs::read_to_string(&file).unwrap_or_default();
    text.push_str(&format!("{session} = \"{name}\"\n"));
    std::fs::write(file, text).unwrap();
}

/// Appends lines (each ending `\n`) to a task's log, by hand.
pub fn append_log(root: &Path, id: &str, lines: &str) {
    use std::io::Write;
    let file = task_dir(root, id).join("log.jsonl");
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(file)
        .unwrap();
    f.write_all(lines.as_bytes()).unwrap();
}

/// Every time a store holds is the same minute: `plan` writes the time it was run, and a golden file must not.
pub fn fix_times(root: &Path) {
    fn walk(dir: &Path) {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path);
                continue;
            }
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name != "task.toml" && name != "log.jsonl" {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            let mut out = String::new();
            let bytes = text.as_bytes();
            let mut i = 0;
            while i < bytes.len() {
                // 2026-12-12T17:51:12Z
                let looks = i + 20 <= bytes.len()
                    && bytes[i..i + 4].iter().all(u8::is_ascii_digit)
                    && bytes[i + 4] == b'-'
                    && bytes[i + 10] == b'T'
                    && bytes[i + 19] == b'Z';
                if looks {
                    out.push_str("2026-12-01T09:30:00Z");
                    i += 20;
                } else {
                    let ch = text[i..].chars().next().unwrap();
                    out.push(ch);
                    i += ch.len_utf8();
                }
            }
            std::fs::write(&path, out).unwrap();
        }
    }
    walk(&store_dir(root).join("tasks"));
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

/// What the work verbs will make, written by hand the way `storage/02` lays it out: one leaf in review (`like`), one doing and asking (`save`, with a claim),
/// one that was handed over (`count`).
pub fn the_work_by_hand(root: &Path, like: &str, save: &str, count: &str) {
    set_state(root, like, "review");
    append_log(
        root,
        like,
        concat!(
            r#"{"type":"finish","id":"e2","by":"claude-A","at":"2026-12-01T11:00:00Z","round":1,"changed":"Like holds user_id and post_id","check":{"command":"pytest tests/test_posts.py","exit":0,"tail":"13 passed"}}"#,
            "\n"
        ),
    );
    set_state(root, save, "doing");
    patch_task(root, save, |t| {
        format!("{t}\n[claim]\nwho = \"claude-A\"\nsince = 2026-12-01T10:00:00Z\n")
    });
    append_log(
        root,
        save,
        concat!(
            r#"{"type":"ask","id":"e2","by":"claude-A","at":"2026-12-01T10:30:00Z","text":"may a user like their own post?","options":["yes","no"],"pick":1,"why":"the plan does not say","kind":"question"}"#,
            "\n"
        ),
    );
    append_log(
        root,
        count,
        concat!(
            r#"{"type":"claim","id":"e2","by":"claude-B","at":"2026-12-01T10:00:00Z","who":"claude-B"}"#,
            "\n",
            r#"{"type":"handoff","id":"e3","by":"claude-B","at":"2026-12-01T10:40:00Z","why":"out-of-context","next":"write test_count_likes first","tried":"a SQL count: the store is a dictionary","watch-out":"a post that does not exist"}"#,
            "\n",
        ),
    );
}
