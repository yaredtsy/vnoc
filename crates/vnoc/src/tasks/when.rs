//! The settings, as the preset `balanced` answers them (`docs/29-tasks/build/03-phase-1-files-and-commands.md`, the top of phase 1; `model/05` §4).
//!
//! A stub: in phase 1 nothing asks the settings table, and every step that would is written to ask [`answer`] and nothing else, so that no step
//! has to be opened again when TK12 fills this file (families, presets, the walk down the tasks). Until then the answer is what `balanced` says.

use std::path::Path;
use std::time::Duration;

use toml_edit::DocumentMut;

use super::kinds;
use super::task::{Children, TaskFile};

/// A key of `[tasks]` that a step asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Setting {
    /// `description-min-words`: how many words a leaf's own description must keep after the role's words and the node's name are dropped (`model/01` §3)
    DescriptionMinWords,
    /// `rule-tag`: the tag that makes a note on a node a rule for whoever writes there (`model/09` §3)
    RuleTag,
}

/// What a setting is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Value {
    Number(usize),
    Word(&'static str),
}

impl Value {
    /// The number; a word is `0`.
    pub fn number(self) -> usize {
        match self {
            Value::Number(n) => n,
            Value::Word(_) => 0,
        }
    }

    /// The word; a number is `""`.
    pub fn word(self) -> &'static str {
        match self {
            Value::Word(w) => w,
            Value::Number(_) => "",
        }
    }
}

/// What the preset `balanced` says of one setting.
pub fn answer(setting: Setting) -> Value {
    match setting {
        Setting::DescriptionMinWords => Value::Number(3),
        Setting::RuleTag => Value::Word("rule"),
    }
}

/// The names of the situations this phase asks about (`model/05` §2): each is a row of the table in TK12, and one answer here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Name {
    /// a `creates` with the name of something else (`plan-check`)
    Similar,
    /// a planned node gets another name or place (`plan-change`)
    Renamed,
    /// an agent changes the title or the description of an approved task under what it holds (`plan-change`)
    Replanned,
    /// a plan or a split **you** wrote (`your-plan`)
    YourPlan,
    /// a parent with more children than its limit (`plan-check`, `model/00` §2)
    Wide,
    /// a parent with one child, where the limit asks for more (`plan-check`)
    Single,
}

/// What a row says: who answers, or what happens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Who {
    /// only you
    You,
    /// the agent proposes, and your click makes it so
    Confirm,
    /// the agent answers, with a why, in its plan
    Agent,
    /// said, and nothing more
    Show,
    /// not asked: the plan is approved as written (`your-plan`)
    Off,
}

/// What `balanced` says of a situation's name: the family's answer (`model/05` §2). One function, which TK12's table replaces.
pub fn who(name: Name) -> Who {
    match name {
        Name::Similar => Who::Agent,
        Name::Renamed | Name::Replanned => Who::Confirm,
        Name::YourPlan => Who::Off,
        // `wide` and `single` have a row of their own: `show` in every preset (`model/05` §2). Said, and never a refusal
        Name::Wide | Name::Single => Who::Show,
    }
}

// ------------------------------------------------------------------------------------------------------------------- where a setting is read from

/// The `[tasks] children` that is built in: two to five (`model/00` §2).
pub const CHILDREN: Children = Children::between(2, 5);

/// Where a setting that holds for the whole project comes from, the nearest first (`model/05` §3): this clone, the project, built in. A task's own line, and its kind's, are nearer than all
/// three (`tasks::told`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Layer {
    /// `<store>/settings.toml`: yours, on this machine
    Clone,
    /// `.vnoc/vnoc.toml`, `[tasks]`: the team's
    Project,
    /// the preset `balanced`
    BuiltIn,
}

impl Layer {
    /// The words a line is from: `(built in)`, `(.vnoc/vnoc.toml)`, `(this clone's settings.toml)`.
    pub fn words(self) -> &'static str {
        match self {
            Layer::Clone => "this clone's settings.toml",
            Layer::Project => kinds::FILE,
            Layer::BuiltIn => "built in",
        }
    }
}

/// The `[tasks] check-timeout` that is built in: how long a check may run at `finish` before it is stopped (`tasks::check_run`).
pub const CHECK_TIMEOUT: Duration = Duration::from_secs(10 * 60);

/// What the hooks of an agent's program do (`loop/3-agent/3-hooks.md` §2): which events say or keep something.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hooks {
    pub session_start: bool,
    pub prompt: bool,
    pub edited: bool,
    /// `stop = "remind"`: off unless it is asked for
    pub stop_reminds: bool,
    pub pre_compact: bool,
}

/// Each switch of `[tasks.hooks]`: its key, the word that turns it on and the one that turns it off, and whether it is on built in.
const HOOKS: [(&str, &str, &str, bool); 5] = [
    ("session-start", "on", "off", true),
    ("prompt", "on", "off", true),
    ("edited", "on", "off", true),
    ("stop", "remind", "off", false),
    ("pre-compact", "on", "off", true),
];

/// What the files of settings say of tasks, for the walk to read under the tasks' own lines: `[tasks] children` of `.vnoc/vnoc.toml`, and `children` of `<store>/settings.toml`
/// (the file is all about tasks, so its keys have no `[tasks]` above them, as the `[when]` of `model/05` §3 has none). A line that does not fit is a problem, and the layer says nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    project: Option<Children>,
    this_clone: Option<Children>,
    project_timeout: Option<Duration>,
    clone_timeout: Option<Duration>,
    project_hooks: [Option<bool>; 5],
    clone_hooks: [Option<bool>; 5],
    /// what was wrong in either file, one line each
    pub problems: Vec<String>,
}

/// The name of the clone's file, in a store.
pub const CLONE_FILE: &str = "settings.toml";

impl Settings {
    /// No file says anything: what is built in.
    pub fn none() -> Settings {
        Settings::default()
    }

    /// What the two files say, as text. A text that is not TOML says nothing, and is one problem.
    pub fn parse(project: Option<&str>, this_clone: Option<&str>) -> Settings {
        let mut out = Settings::default();
        if let Some(text) = project {
            out.project = Self::children_of(text, &["tasks"], kinds::FILE, &mut out.problems);
            out.project_timeout =
                Self::timeout_of(text, &["tasks"], kinds::FILE, &mut out.problems);
            out.project_hooks =
                Self::hooks_of(text, &["tasks", "hooks"], kinds::FILE, &mut out.problems);
        }
        if let Some(text) = this_clone {
            out.this_clone = Self::children_of(text, &[], CLONE_FILE, &mut out.problems);
            out.clone_timeout = Self::timeout_of(text, &[], CLONE_FILE, &mut out.problems);
            out.clone_hooks = Self::hooks_of(text, &["hooks"], CLONE_FILE, &mut out.problems);
        }
        out
    }

    /// The `check-timeout` that `text` says at `path`: `"90s"`, `"10m"`, `"1h"`. A file that is not TOML was said by [`Self::children_of`].
    fn timeout_of(
        text: &str,
        path: &[&str],
        file: &str,
        problems: &mut Vec<String>,
    ) -> Option<Duration> {
        let doc: DocumentMut = text.parse().ok()?;
        let mut at = doc.as_item();
        for table in path {
            at = at.get(table)?;
        }
        let item = at.get("check-timeout")?;
        let time = item.as_str().and_then(duration_of);
        if time.is_none() {
            problems.push(format!(
                "{file}: `check-timeout` is a time over zero, as `\"90s\"`, `\"10m\"` or `\"1h\"`"
            ));
        }
        time
    }

    /// How long a check may run: this clone's, else the project's, else built in.
    pub fn check_timeout(&self) -> Duration {
        self.clone_timeout
            .or(self.project_timeout)
            .unwrap_or(CHECK_TIMEOUT)
    }

    /// The switches that `text` says in the table at `path`. A value that is none of a switch's two words is a problem, and says nothing.
    fn hooks_of(
        text: &str,
        path: &[&str],
        file: &str,
        problems: &mut Vec<String>,
    ) -> [Option<bool>; 5] {
        let mut out = [None; 5];
        let Ok(doc) = text.parse::<DocumentMut>() else {
            return out;
        };
        let mut at = doc.as_item();
        for table in path {
            let Some(next) = at.get(table) else {
                return out;
            };
            at = next;
        }
        for (slot, (key, on, off, _)) in out.iter_mut().zip(HOOKS) {
            let Some(item) = at.get(key) else { continue };
            match item.as_str() {
                Some(word) if word == on => *slot = Some(true),
                Some(word) if word == off => *slot = Some(false),
                _ => problems.push(format!(
                    "{file}: `{}.{key}` is `\"{on}\"` or `\"{off}\"`",
                    path.join(".")
                )),
            }
        }
        out
    }

    /// What the hooks do: each switch from this clone's file, else the project's, else built in.
    pub fn hooks(&self) -> Hooks {
        let on = |i: usize| {
            self.clone_hooks[i]
                .or(self.project_hooks[i])
                .unwrap_or(HOOKS[i].3)
        };
        Hooks {
            session_start: on(0),
            prompt: on(1),
            edited: on(2),
            stop_reminds: on(3),
            pre_compact: on(4),
        }
    }

    /// The `children` that `text` says at `path` (the tables above it), read as a task's line is read.
    fn children_of(text: &str, path: &[&str], file: &str, problems: &mut Vec<String>) -> Option<Children> {
        let doc: DocumentMut = match text.parse() {
            Ok(doc) => doc,
            Err(e) => {
                problems.push(format!("{file} is not valid, so its settings are left out: {e}"));
                return None;
            }
        };
        let mut at = doc.as_item();
        for table in path {
            at = at.get(table)?;
        }
        let value = at.get("children")?.as_value()?;
        // read as the line of a task is: one reading, one set of sentences
        let line = TaskFile::parse(&format!("children = {value}"))
            .unwrap_or_else(|_| TaskFile::new());
        for problem in &line.problems {
            problems.push(format!("{file}: {problem}"));
        }
        line.children
    }

    /// The settings of the project whose git root this is and of the store of this clone. A file that is not there says nothing.
    pub fn read(git_root: &Path, store_dir: &Path) -> Settings {
        let project = std::fs::read_to_string(git_root.join(kinds::FILE)).ok();
        let this_clone = std::fs::read_to_string(store_dir.join(CLONE_FILE)).ok();
        Settings::parse(project.as_deref(), this_clone.as_deref())
    }

    /// `[tasks] children`, from the nearest of this clone, the project and built in, and which of the three it is.
    pub fn children(&self) -> (Children, Layer) {
        match (self.this_clone, self.project) {
            (Some(c), _) => (c, Layer::Clone),
            (None, Some(c)) => (c, Layer::Project),
            (None, None) => (CHILDREN, Layer::BuiltIn),
        }
    }

    /// Every `children` line the files have, the nearest first, and built in last: what a side a nearer line leaves out falls back on (`tasks::told::children`).
    pub fn children_lines(&self) -> Vec<(Children, Layer)> {
        let mut lines = Vec::new();
        if let Some(c) = self.this_clone {
            lines.push((c, Layer::Clone));
        }
        if let Some(c) = self.project {
            lines.push((c, Layer::Project));
        }
        lines.push((CHILDREN, Layer::BuiltIn));
        lines
    }
}

/// A whole number with its unit, `s`, `m` or `h`, over zero.
fn duration_of(text: &str) -> Option<Duration> {
    let text = text.trim();
    let unit = text.chars().last()?;
    let seconds = match unit {
        's' => 1,
        'm' => 60,
        'h' => 60 * 60,
        _ => return None,
    };
    let number: u64 = text[..text.len() - 1].parse().ok()?;
    (number > 0).then(|| number.checked_mul(seconds).map(Duration::from_secs))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balanced_has_the_agent_answer_the_checks_of_a_plan_and_a_plan_by_you_is_approved() {
        assert_eq!(who(Name::Similar), Who::Agent);
        assert_eq!(
            (who(Name::Renamed), who(Name::Replanned)),
            (Who::Confirm, Who::Confirm)
        );
        assert_eq!(who(Name::YourPlan), Who::Off);
        assert_eq!((who(Name::Wide), who(Name::Single)), (Who::Show, Who::Show));
    }

    #[test]
    fn balanced_says_three_words_and_the_tag_rule() {
        assert_eq!(answer(Setting::DescriptionMinWords).number(), 3);
        assert_eq!(answer(Setting::RuleTag).word(), "rule");
    }

    #[test]
    fn children_are_two_to_five_built_in_and_the_clone_beats_the_project() {
        let none = Settings::none();
        assert_eq!(none.children(), (CHILDREN, Layer::BuiltIn));
        let project = Settings::parse(Some("[tasks]\nchildren = { min = 1, max = 8 }\n"), None);
        assert_eq!(project.children(), (Children::between(1, 8), Layer::Project));
        // the clone's file has no `[tasks]` above its keys; it is nearer than the project's
        let both = Settings::parse(Some("[tasks]\nchildren = { max = 8 }\n"), Some("children = \"any\"\n"));
        assert_eq!(both.children(), (Children::Any, Layer::Clone));
        assert!(both.problems.is_empty(), "{:?}", both.problems);
    }

    #[test]
    fn a_children_line_that_does_not_fit_is_a_problem_and_its_layer_says_nothing() {
        let bad = Settings::parse(Some("[tasks]\nchildren = { min = 6, max = 5 }\n"), Some("children = \"many\"\n"));
        assert_eq!(bad.children(), (CHILDREN, Layer::BuiltIn));
        assert_eq!(bad.problems.len(), 2, "{:?}", bad.problems);
        assert!(bad.problems[0].starts_with(".vnoc/vnoc.toml: `children`") && bad.problems[0].contains("more than"), "{:?}", bad.problems);
        assert!(bad.problems[1].starts_with("settings.toml: `children`") && bad.problems[1].contains("not a limit"), "{:?}", bad.problems);
        let not_toml = Settings::parse(Some("format = ["), None);
        assert_eq!(not_toml.problems.len(), 1);
    }

    #[test]
    fn every_hook_is_on_but_stop_and_the_clone_beats_the_project_and_a_wrong_word_is_a_problem() {
        let built = Settings::none().hooks();
        assert_eq!(
            (built.session_start, built.prompt, built.edited, built.stop_reminds, built.pre_compact),
            (true, true, true, false, true)
        );
        let both = Settings::parse(
            Some("[tasks.hooks]\nsession-start = \"off\"\nedited = \"off\"\nstop = \"remind\"\n"),
            Some("[hooks]\nedited = \"on\"\n"),
        );
        let hooks = both.hooks();
        assert_eq!(
            (hooks.session_start, hooks.edited, hooks.stop_reminds, hooks.prompt),
            (false, true, true, true)
        );
        assert!(both.problems.is_empty(), "{:?}", both.problems);
        let bad = Settings::parse(Some("[tasks.hooks]\nstop = \"on\"\nprompt = false\n"), Some("[hooks]\npre-compact = \"no\"\n"));
        assert_eq!(bad.hooks(), built);
        assert_eq!(
            bad.problems,
            [
                ".vnoc/vnoc.toml: `tasks.hooks.prompt` is `\"on\"` or `\"off\"`",
                ".vnoc/vnoc.toml: `tasks.hooks.stop` is `\"remind\"` or `\"off\"`",
                "settings.toml: `hooks.pre-compact` is `\"on\"` or `\"off\"`",
            ]
        );
    }

    #[test]
    fn a_check_may_run_ten_minutes_and_the_clone_beats_the_project() {
        assert_eq!(Settings::none().check_timeout(), CHECK_TIMEOUT);
        let project = Settings::parse(Some("[tasks]\ncheck-timeout = \"2h\"\n"), None);
        assert_eq!(project.check_timeout(), Duration::from_secs(7200));
        let both = Settings::parse(
            Some("[tasks]\ncheck-timeout = \"2h\"\n"),
            Some("check-timeout = \"90s\"\n"),
        );
        assert_eq!(both.check_timeout(), Duration::from_secs(90));
        for bad in ["10", "\"10\"", "\"0s\"", "\"m\"", "\"1d\"", "\"-1m\""] {
            let s = Settings::parse(Some(&format!("[tasks]\ncheck-timeout = {bad}\n")), None);
            assert_eq!(s.check_timeout(), CHECK_TIMEOUT, "{bad}");
            assert_eq!(s.problems.len(), 1, "{bad}: {:?}", s.problems);
        }
    }
}
