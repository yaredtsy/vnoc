//! `here.toml`: who works in this worktree, and on what (`docs/29-tasks/storage/02-the-files.md` §6, `storage/01` §2).
//!
//! It is about one worktree, so it is in that worktree's own git folder (`Place::here_file`), and git removes it with the worktree. It is **not**
//! the store: no lock, no `rev`. It is written whole and atomically, with `toml_edit`, so a key this version does not know and a comment are kept
//! (`storage/02` §7, rule 1).

use std::fs;
use std::io;
use std::path::Path;

use toml_edit::{DocumentMut, Item, value};

use super::id::TaskId;
use super::place::Place;
use crate::userdata::atomic;

/// The name of a person at a terminal with no `here.toml`.
pub const YOU: &str = "you";

#[derive(Debug, thiserror::Error)]
pub enum HereError {
    #[error("could not read {path}: {source}")]
    Io { path: String, source: io::Error },
    #[error("{path} is not TOML: {why}")]
    NotToml { path: String, why: String },
}

/// The file's keys, each absent until written. A key of the wrong type is read as absent and kept as it is until it is written over.
#[derive(Debug, Clone, Default)]
pub struct Here {
    /// the name this worktree's agent works under
    pub who: Option<String>,
    /// git's `user.name`, read once
    pub via: Option<String>,
    /// which program
    pub agent: Option<String>,
    /// the agent's own session id, when a hook or `run` gave it
    pub session: Option<String>,
    /// the task it holds (`model/00` §4)
    pub task: Option<TaskId>,
    /// the leaf it is on
    pub leaf: Option<TaskId>,
    doc: DocumentMut,
}

fn text(doc: &DocumentMut, key: &str) -> Option<String> {
    doc.get(key)?.as_str().map(str::to_string)
}

fn get_task(doc: &DocumentMut, key: &str) -> Option<TaskId> {
    TaskId::parse(doc.get(key)?.as_str()?).ok()
}

fn put(doc: &mut DocumentMut, key: &str, new: Option<&str>) {
    match new {
        Some(new) => {
            if doc.get(key).and_then(Item::as_str) != Some(new) {
                doc[key] = value(new);
            }
        }
        None => {
            doc.remove(key);
        }
    }
}

impl Here {
    /// Reads this worktree's `here.toml`. A file that is not there is [`Here::default`]: nobody is here yet.
    pub fn read(place: &Place) -> Result<Here, HereError> {
        Here::read_file(&place.here_file())
    }

    fn read_file(file: &Path) -> Result<Here, HereError> {
        let path = file.display().to_string();
        let source = match fs::read_to_string(file) {
            Ok(source) => source,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Here::default()),
            Err(source) => return Err(HereError::Io { path, source }),
        };
        let doc: DocumentMut =
            source
                .parse()
                .map_err(|e: toml_edit::TomlError| HereError::NotToml {
                    path,
                    why: e.to_string(),
                })?;
        Ok(Here {
            who: text(&doc, "who"),
            via: text(&doc, "via"),
            agent: text(&doc, "agent"),
            session: text(&doc, "session"),
            task: get_task(&doc, "task"),
            leaf: get_task(&doc, "leaf"),
            doc,
        })
    }

    /// Writes the file (its folder is made if it is missing), keeping what the file held that this version does not know.
    pub fn write(&self, place: &Place) -> Result<(), HereError> {
        let file = place.here_file();
        let mut doc = self.doc.clone();
        put(&mut doc, "who", self.who.as_deref());
        put(&mut doc, "via", self.via.as_deref());
        put(&mut doc, "agent", self.agent.as_deref());
        put(&mut doc, "session", self.session.as_deref());
        put(&mut doc, "task", self.task.as_ref().map(TaskId::as_str));
        put(&mut doc, "leaf", self.leaf.as_ref().map(TaskId::as_str));
        atomic::write_atomic(&file, doc.to_string().as_bytes()).map_err(|source| HereError::Io {
            path: file.display().to_string(),
            source,
        })
    }

    /// Removes the file: nobody works here any more. Nothing to remove is not an error.
    pub fn clear(place: &Place) -> Result<(), HereError> {
        let file = place.here_file();
        match fs::remove_file(&file) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
            Err(source) => Err(HereError::Io {
                path: file.display().to_string(),
                source,
            }),
        }
    }

    /// The name this worktree works under, or `you`: a person at a terminal with no `here.toml`.
    pub fn who(&self) -> &str {
        self.who.as_deref().filter(|w| !w.is_empty()).unwrap_or(YOU)
    }
}

// ------------------------------------------------------------------------------------------------------------------ who a command is by

/// What a command can tell of who runs it (`storage/02` §6): the flag, the variables, and whether standard input is a terminal.
#[derive(Debug, Clone, Default)]
pub struct Env {
    /// `--as <name>`
    pub as_flag: Option<String>,
    /// `VNOC_AGENT`
    pub vnoc_agent: Option<String>,
    /// the program a known agent's variables name (`claude` for Claude Code's `CLAUDECODE` and `AI_AGENT`)
    pub program: Option<String>,
    /// the agent's own session id
    pub session: Option<String>,
    /// standard input is a terminal
    pub terminal: bool,
}

impl Env {
    /// The environment of this process.
    pub fn from_process(as_flag: Option<&str>) -> Env {
        use std::io::IsTerminal;
        let var = |name: &str| {
            std::env::var(name)
                .ok()
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
        };
        let program = var("CLAUDECODE").map(|_| "claude".to_string()).or_else(|| {
            var("AI_AGENT").map(|a| {
                a.split(['/', ' ', '_'])
                    .next()
                    .unwrap_or("agent")
                    .to_lowercase()
            })
        });
        Env {
            as_flag: as_flag.map(str::to_string),
            vnoc_agent: var("VNOC_AGENT"),
            program,
            // Claude Code's own session id (`storage/02` §6); another program's is TK0 check 5's
            session: var("CLAUDE_CODE_SESSION_ID"),
            terminal: std::io::stdin().is_terminal(),
        }
    }
}

/// Which of the four rules of `storage/02` §6 answered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// a person: `--as you`, or a terminal with no agent's variable
    You,
    /// a named agent, or a known agent program
    Agent,
    /// no flag, no variable, no terminal: treated as an agent, and what only you may do is refused
    Unknown,
}

/// Who a command is by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct By {
    pub kind: Kind,
    /// the name: `you`, `claude-A`, `unknown`
    pub name: String,
    /// a command of yours run inside a known agent program: `you, through claude` (`storage/02` §6, D22)
    pub through: Option<String>,
    /// the agent program (`claude`), when it is known: the name's prefix
    program: Option<String>,
    /// the session id the name is kept under in `names.toml`
    session: Option<String>,
    /// an agent that has no name yet: it takes one with its first write
    needs_name: bool,
}

impl By {
    pub fn is_you(&self) -> bool {
        self.kind == Kind::You
    }

    /// The text of a record's `by`, and of a task's: `you`, `you, through claude`, `claude-A`, `unknown`.
    pub fn text(&self) -> String {
        match &self.through {
            Some(program) => format!("{}, through {program}", self.name),
            None => self.name.clone(),
        }
    }
}

/// The `names.toml` of the store: a session's id → its name.
fn names_doc(text: &str) -> DocumentMut {
    text.parse().unwrap_or_default()
}

fn session_key(program: &str, session: &Option<String>) -> String {
    match session {
        Some(session) => session.clone(),
        // a program that tells no session id has one name for all its sessions here (`TK5` table in `build/03`)
        None => format!("({program})"),
    }
}

/// The first name of the form `<program>-<letter>` that no session has: `claude-A`, `claude-B`, … `claude-Z`, then `claude-AA`.
fn first_free(program: &str, doc: &DocumentMut) -> String {
    let taken: Vec<&str> = doc.iter().filter_map(|(_, v)| v.as_str()).collect();
    let mut n = 0usize;
    loop {
        let mut letters = String::new();
        let mut k = n;
        loop {
            letters.insert(0, (b'A' + (k % 26) as u8) as char);
            if k < 26 {
                break;
            }
            k = k / 26 - 1;
        }
        let name = format!("{program}-{letters}");
        if !taken.contains(&name.as_str()) {
            return name;
        }
        n += 1;
    }
}

/// Who a command is by, in the order of `storage/02` §6: **1.** `--as` or `VNOC_AGENT` · **2.** a known agent program's variables · **3.** a terminal ·
/// **4.** not known. `names` is the text of `names.toml`: a session that has a name there keeps it. Reads; nothing is written ([`take_name`] writes).
pub fn by(env: &Env, names: &str) -> By {
    let named = env.as_flag.as_ref().or(env.vnoc_agent.as_ref());
    if let Some(name) = named {
        if name == YOU {
            return By {
                kind: Kind::You,
                name: YOU.to_string(),
                through: env.program.clone(),
                program: env.program.clone(),
                session: env.session.clone(),
                needs_name: false,
            };
        }
        return By {
            kind: Kind::Agent,
            name: name.clone(),
            through: None,
            program: env.program.clone(),
            session: env.session.clone(),
            needs_name: false,
        };
    }
    if let Some(program) = &env.program {
        let key = session_key(program, &env.session);
        let doc = names_doc(names);
        let known = doc.get(&key).and_then(Item::as_str).map(str::to_string);
        return By {
            kind: Kind::Agent,
            needs_name: known.is_none(),
            name: known.unwrap_or_else(|| first_free(program, &doc)),
            through: None,
            program: Some(program.clone()),
            session: env.session.clone(),
        };
    }
    if env.terminal {
        return By {
            kind: Kind::You,
            name: YOU.to_string(),
            through: None,
            program: None,
            session: None,
            needs_name: false,
        };
    }
    By {
        kind: Kind::Unknown,
        name: "unknown".to_string(),
        through: None,
        program: None,
        session: None,
        needs_name: false,
    }
}

/// A session's first write takes its name: written into `names.toml` (the text given back is the whole new file), under the lock the caller holds
/// (`Change::put_names`). Returns `None` when the session has its name already, or needs none.
pub fn take_name(by: &By, names: &str) -> Option<String> {
    if !by.needs_name {
        return None;
    }
    let program = by.program.as_ref()?;
    let mut doc = names_doc(names);
    let key = session_key(program, &by.session);
    if doc.get(&key).is_some() {
        return None;
    }
    doc[key.as_str()] = value(by.name.as_str());
    Some(doc.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tasks::testgit::{fresh, git, real, repo};

    fn nogit(label: &str) -> (PathBuf, Place) {
        let root = fresh(label);
        let place = Place::NoGit { root: root.clone() };
        (root, place)
    }

    use std::path::PathBuf;

    fn env(f: impl FnOnce(&mut Env)) -> Env {
        let mut e = Env::default();
        f(&mut e);
        e
    }

    #[test]
    fn who_a_command_is_by_goes_in_the_order_of_storage_02_section_6() {
        // 1. `--as`, or `VNOC_AGENT`: that agent; `--as you`: you, `through` the program when it is one
        let by_flag = by(&env(|e| e.as_flag = Some("claude-D".to_string())), "");
        assert_eq!(
            (by_flag.kind, by_flag.name.as_str()),
            (Kind::Agent, "claude-D")
        );
        let by_var = by(&env(|e| e.vnoc_agent = Some("codex-B".to_string())), "");
        assert_eq!(by_var.name, "codex-B");
        let you = by(&env(|e| e.as_flag = Some("you".to_string())), "");
        assert!(you.is_you() && you.through.is_none());
        let through = by(
            &env(|e| {
                e.as_flag = Some("you".to_string());
                e.program = Some("claude".to_string());
            }),
            "",
        );
        assert_eq!(
            (through.is_you(), through.text()),
            (true, "you, through claude".to_string())
        );
        // the flag wins over the variable, which wins over a terminal
        let both = by(
            &env(|e| {
                e.as_flag = Some("you".to_string());
                e.vnoc_agent = Some("codex-B".to_string());
                e.terminal = true;
            }),
            "",
        );
        assert!(both.is_you());
        // 2. a known agent program: an agent, named from its session
        let program = by(
            &env(|e| {
                e.program = Some("claude".to_string());
                e.session = Some("s1".to_string());
                e.terminal = true;
            }),
            "",
        );
        assert_eq!(
            (program.kind, program.name.as_str()),
            (Kind::Agent, "claude-A")
        );
        // 3. none of these, and a terminal: you
        assert!(by(&env(|e| e.terminal = true), "").is_you());
        // 4. none of these, and no terminal: not known, treated as an agent
        let nobody = by(&Env::default(), "");
        assert_eq!(
            (nobody.kind, nobody.name.as_str(), nobody.is_you()),
            (Kind::Unknown, "unknown", false)
        );
    }

    #[test]
    fn one_session_keeps_one_name_and_another_takes_the_first_free_one() {
        let session = |s: &str| {
            env(|e| {
                e.program = Some("claude".to_string());
                e.session = Some(s.to_string());
            })
        };
        let first = by(&session("s1"), "");
        assert_eq!(first.name, "claude-A");
        // the first write takes the name: the whole file, with a line for the session
        let names = take_name(&first, "").expect("a line to write");
        assert_eq!(names, "s1 = \"claude-A\"\n");
        // a second command of that session is that name, and has nothing to write
        let again = by(&session("s1"), &names);
        assert_eq!(again.name, "claude-A");
        assert_eq!(take_name(&again, &names), None);
        // another session: the first letter that is free
        let other = by(&session("s2"), &names);
        assert_eq!(other.name, "claude-B");
        let both = take_name(&other, &names).unwrap();
        assert_eq!(both, "s1 = \"claude-A\"\ns2 = \"claude-B\"\n");
        // a name given needs no line
        assert_eq!(
            take_name(
                &by(&env(|e| e.as_flag = Some("claude-Q".to_string())), ""),
                ""
            ),
            None
        );
        // a program that tells no session id has one name here
        let blind = by(&env(|e| e.program = Some("codex".to_string())), "");
        assert_eq!(
            take_name(&blind, "").unwrap(),
            "\"(codex)\" = \"codex-A\"\n"
        );
        // after Z: AA
        let full: String = ('A'..='Z')
            .map(|c| format!("k{c} = \"claude-{c}\"\n"))
            .collect();
        assert_eq!(by(&session("new"), &full).name, "claude-AA");
    }

    #[test]
    fn with_no_file_nobody_is_here_and_the_name_is_you() {
        let (_root, place) = nogit("here-withnofile");
        let here = Here::read(&place).unwrap();
        assert_eq!(here.who(), "you");
        assert!(here.task.is_none() && here.leaf.is_none());
        Here::clear(&place).unwrap(); // nothing to remove is not an error
    }

    #[test]
    fn it_is_written_read_and_cleared() {
        let (root, place) = nogit("here-itiswritte");
        let here = Here {
            who: Some("claude-D".to_string()),
            via: Some("yared".to_string()),
            agent: Some("claude".to_string()),
            task: Some(TaskId::parse("k2b0").unwrap()),
            leaf: Some(TaskId::parse("k7f3").unwrap()),
            ..Here::default()
        };
        here.write(&place).unwrap();
        let file = root.join(".vnoc/local/tasks-here.toml");
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            "who = \"claude-D\"\nvia = \"yared\"\nagent = \"claude\"\ntask = \"k2b0\"\nleaf = \"k7f3\"\n"
        );
        let back = Here::read(&place).unwrap();
        assert_eq!(back.who(), "claude-D");
        assert_eq!(
            (back.task, back.leaf),
            (here.task.clone(), here.leaf.clone())
        );
        assert_eq!(back.session, None);
        Here::clear(&place).unwrap();
        assert!(!file.exists());
        assert_eq!(Here::read(&place).unwrap().who(), "you");
    }

    #[test]
    fn a_key_this_version_does_not_know_and_a_comment_are_kept_and_a_cleared_key_goes() {
        let (root, place) = nogit("here-akeythisv");
        let file = root.join(".vnoc/local/tasks-here.toml");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(
            &file,
            "# mine\nwho = \"claude-A\"\nleaf = \"k7f3\"\nfuture = 3\n",
        )
        .unwrap();
        let mut here = Here::read(&place).unwrap();
        here.leaf = None;
        here.session = Some("0b6e".to_string());
        here.write(&place).unwrap();
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            "# mine\nwho = \"claude-A\"\nfuture = 3\nsession = \"0b6e\"\n"
        );
    }

    #[test]
    fn a_file_that_is_not_toml_is_an_error_naming_it() {
        let (root, place) = nogit("here-afilethat");
        let file = root.join(".vnoc/local/tasks-here.toml");
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(&file, "who = = =").unwrap();
        let err = Here::read(&place).unwrap_err();
        assert!(err.to_string().contains("tasks-here.toml"), "{err}");
    }

    #[test]
    fn a_worktrees_here_toml_is_its_own() {
        let root = fresh("here-wt");
        let main = root.join("main");
        repo(&root, &main);
        let linked = root.join("linked");
        git(
            &root,
            &main,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "wt",
                linked.to_str().unwrap(),
            ],
        );
        let place = |dir: &Path| Place::find(&crate::project::Project::open(dir).unwrap()).unwrap();
        let (a, b) = (place(&main), place(&linked));
        let here = Here {
            who: Some("claude-B".to_string()),
            ..Here::default()
        };
        here.write(&b).unwrap();
        assert_eq!(Here::read(&b).unwrap().who(), "claude-B");
        assert_eq!(
            Here::read(&a).unwrap().who(),
            "you",
            "the main checkout's is another file"
        );
        assert!(real(&b.here_file()).starts_with(real(&main.join(".git/worktrees"))));
        git(
            &root,
            &main,
            &["worktree", "remove", "--force", linked.to_str().unwrap()],
        );
        assert!(!b.here_file().exists(), "gone with the worktree");
    }
}
