//! Who a command is by, and each session's name (`docs/29-tasks/storage/02-the-files.md` §6).
//!
//! A task is held by a **name**: the claim in its `task.toml`. A session's name is kept in the store, in `names.toml`. No folder, worktree or branch is
//! part of either.

use toml_edit::{DocumentMut, Item, value};

/// The name of a person at a terminal.
pub const YOU: &str = "you";

/// Whether a record's `by` is this name. Yours may be written through an agent program: `you, through claude`.
pub fn wrote(by: &str, name: &str) -> bool {
    by == name || (name == YOU && by.starts_with("you,"))
}

/// Who reads an answer. **In an answer to an agent the word *you* is the agent**: the user is *the user* there, and *you* only to the user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reader {
    User,
    Agent,
}

impl Reader {
    /// Who reads what a command by this name prints. A writer that is not known is taken for an agent, as everywhere (`storage/02` §6).
    pub fn of(name: &str) -> Reader {
        if name == YOU { Reader::User } else { Reader::Agent }
    }

    /// The user: `you`, `the user`.
    pub fn user(self) -> &'static str {
        match self {
            Reader::User => YOU,
            Reader::Agent => "the user",
        }
    }

    /// What is the user's: `your`, `the user's`.
    pub fn users(self) -> &'static str {
        match self {
            Reader::User => "your",
            Reader::Agent => "the user's",
        }
    }

    /// A name in a claim, in an `assigned` or in a record's `by`: the user's (`you, through claude` too) as [`Reader::user`] has it to an agent, any other
    /// as it is.
    pub fn name(self, who: &str) -> &str {
        if self == Reader::Agent && wrote(who, YOU) { self.user() } else { who }
    }

    /// A state's word: *needs you* is *needs the user* to an agent.
    pub fn state(self, word: &str) -> &str {
        if self == Reader::Agent && word == "needs you" { "needs the user" } else { word }
    }
}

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

    /// The agent program this name is of: the one whose variables were seen, else the name's own prefix (`claude` of `claude-A`). A task's `assigned`
    /// may name it.
    pub fn program(&self) -> Option<&str> {
        self.program
            .as_deref()
            .or_else(|| self.name.rsplit_once('-').map(|(program, _)| program))
            .filter(|_| self.kind == Kind::Agent)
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

/// The first name of the form `<program>-<letter>` that no session has and that holds no task: `claude-A`, `claude-B`, … `claude-Z`, then `claude-AA`.
/// A name given with `--as` has no line in `names.toml`, so the holders are asked too: a new session must not get a task by getting its name.
fn first_free(program: &str, doc: &DocumentMut, holders: &[&str]) -> String {
    let mut taken: Vec<&str> = doc.iter().filter_map(|(_, v)| v.as_str()).collect();
    taken.extend(holders);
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
/// **4.** not known. `names` is the text of `names.toml`: a session that has a name there keeps it. `holders` are the names that hold a claim
/// ([`Plan::holders`](super::plan::Plan::holders)): a new session is given none of them. Reads; nothing is written ([`take_name`] writes).
pub fn by(env: &Env, names: &str, holders: &[&str]) -> By {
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
            name: known.unwrap_or_else(|| first_free(program, &doc, holders)),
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

/// A session that was cleared goes on under the name of `from`, the one that ran last in its process: the line of `names.toml` goes from the old
/// session to the new one (the text given back is the whole new file). `None` when `from` has no name, or `to` has one already.
pub fn move_name(names: &str, from: &str, to: &str) -> Option<String> {
    let mut doc = names_doc(names);
    if doc.get(to).is_some() {
        return None;
    }
    let name = doc.get(from)?.as_str()?.to_string();
    doc.remove(from);
    doc[to] = value(name);
    Some(doc.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(f: impl FnOnce(&mut Env)) -> Env {
        let mut e = Env::default();
        f(&mut e);
        e
    }

    #[test]
    fn who_a_command_is_by_goes_in_the_order_of_storage_02_section_6() {
        // 1. `--as`, or `VNOC_AGENT`: that agent; `--as you`: you, `through` the program when it is one
        let by_flag = by(&env(|e| e.as_flag = Some("claude-D".to_string())), "", &[]);
        assert_eq!(
            (by_flag.kind, by_flag.name.as_str()),
            (Kind::Agent, "claude-D")
        );
        let by_var = by(
            &env(|e| e.vnoc_agent = Some("codex-B".to_string())),
            "",
            &[],
        );
        assert_eq!(by_var.name, "codex-B");
        let you = by(&env(|e| e.as_flag = Some("you".to_string())), "", &[]);
        assert!(you.is_you() && you.through.is_none());
        let through = by(
            &env(|e| {
                e.as_flag = Some("you".to_string());
                e.program = Some("claude".to_string());
            }),
            "",
            &[],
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
            &[],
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
            &[],
        );
        assert_eq!(
            (program.kind, program.name.as_str()),
            (Kind::Agent, "claude-A")
        );
        // 3. none of these, and a terminal: you
        assert!(by(&env(|e| e.terminal = true), "", &[]).is_you());
        // 4. none of these, and no terminal: not known, treated as an agent
        let nobody = by(&Env::default(), "", &[]);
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
        let first = by(&session("s1"), "", &[]);
        assert_eq!(first.name, "claude-A");
        // the first write takes the name: the whole file, with a line for the session
        let names = take_name(&first, "").expect("a line to write");
        assert_eq!(names, "s1 = \"claude-A\"\n");
        // a second command of that session is that name, and has nothing to write
        let again = by(&session("s1"), &names, &[]);
        assert_eq!(again.name, "claude-A");
        assert_eq!(take_name(&again, &names), None);
        // another session: the first letter that is free
        let other = by(&session("s2"), &names, &[]);
        assert_eq!(other.name, "claude-B");
        let both = take_name(&other, &names).unwrap();
        assert_eq!(both, "s1 = \"claude-A\"\ns2 = \"claude-B\"\n");
        // a name given needs no line
        assert_eq!(
            take_name(
                &by(&env(|e| e.as_flag = Some("claude-Q".to_string())), "", &[]),
                ""
            ),
            None
        );
        // a program that tells no session id has one name here
        let blind = by(&env(|e| e.program = Some("codex".to_string())), "", &[]);
        assert_eq!(
            take_name(&blind, "").unwrap(),
            "\"(codex)\" = \"codex-A\"\n"
        );
        // after Z: AA
        let full: String = ('A'..='Z')
            .map(|c| format!("k{c} = \"claude-{c}\"\n"))
            .collect();
        assert_eq!(by(&session("new"), &full, &[]).name, "claude-AA");
    }

    #[test]
    fn a_new_session_is_given_no_name_that_holds_a_task() {
        let session = env(|e| {
            e.program = Some("claude".to_string());
            e.session = Some("s9".to_string());
        });
        // a name given with `--as` holds a task and has no line in `names.toml`
        assert_eq!(by(&session, "", &["claude-A"]).name, "claude-B");
        assert_eq!(
            by(&session, "s1 = \"claude-B\"\n", &["claude-A", "claude-C"]).name,
            "claude-D"
        );
        // a session that has its name keeps it, holding or not
        assert_eq!(
            by(&session, "s9 = \"claude-A\"\n", &["claude-A"]).name,
            "claude-A"
        );
    }
}
