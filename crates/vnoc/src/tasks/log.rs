//! The lines of `log.jsonl` and `answers.jsonl`: one serde type per record of `docs/29-tasks/storage/02-the-files.md` §4, [`parse_line`] and
//! [`print_line`], and [`read`], the replay of a whole file. Pure: text in, text out.
//!
//! A line is one JSON object with a `type`. [`parse_line`] reads one and never panics: what does not fit its type (an id of the wrong form, a path with
//! `..`, a commit that is not 40 hexadecimal characters, an `answer` with both `option` and `pick`) is a [`LineError`], and [`read`] makes that one
//! problem and goes on. A `type` this version does not know is [`Record::Other`] and is skipped with no problem; a key it does not know in a known
//! record is dropped on reading (a line read is never written back over itself: the log only grows). [`print_line`] writes the keys in the order of
//! §4 (`type`, `id`, `by`, `at`, then the row's own), with no white space, and ends with `\n`: two writers give the same bytes for the same record.
//!
//! The same [`Record`] reads both files: an `answer`'s `q` is one object with one shape in both (§4, §5).

use std::fmt;
use std::num::NonZeroU32;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

use super::address::Address;
use super::id::TaskId;
use super::task::{Stored, Touch};
use crate::tours::hash::Hash;
use crate::tours::record::Commit;

// ------------------------------------------------------------------------------------------------------------------ the id of a record

/// Why a text is not a record's id.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{0}` is not a record id: `e` and a number from 1 (a task's log), or `q` and a number from 1 (`answers.jsonl`), with no leading zero"
)]
pub struct EntryIdError(String);

/// A record's id: `e1`, `e2`… per task, never reused; in `answers.jsonl` `q1`, `q2`… per store.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntryId {
    question: bool,
    number: NonZeroU32,
}

impl EntryId {
    /// `e<n>`; `None` for 0.
    pub fn entry(number: u32) -> Option<EntryId> {
        NonZeroU32::new(number).map(|number| EntryId {
            question: false,
            number,
        })
    }

    /// `q<n>`, a line of `answers.jsonl`; `None` for 0.
    pub fn question(number: u32) -> Option<EntryId> {
        NonZeroU32::new(number).map(|number| EntryId {
            question: true,
            number,
        })
    }

    pub fn parse(text: &str) -> Result<EntryId, EntryIdError> {
        let bad = || EntryIdError(text.to_string());
        let question = match text.as_bytes().first() {
            Some(b'e') => false,
            Some(b'q') => true,
            _ => return Err(bad()),
        };
        let digits = &text[1..];
        if digits.is_empty()
            || !digits.bytes().all(|b| b.is_ascii_digit())
            || digits.starts_with('0')
        {
            return Err(bad());
        }
        let number = digits
            .parse::<u32>()
            .ok()
            .and_then(NonZeroU32::new)
            .ok_or_else(bad)?;
        Ok(EntryId { question, number })
    }

    pub fn number(self) -> u32 {
        self.number.get()
    }

    /// Whether it is a line of `answers.jsonl` (`q…`).
    pub fn is_question(self) -> bool {
        self.question
    }
}

impl fmt::Display for EntryId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}{}",
            if self.question { 'q' } else { 'e' },
            self.number
        )
    }
}

impl FromStr for EntryId {
    type Err = EntryIdError;
    fn from_str(text: &str) -> Result<EntryId, EntryIdError> {
        EntryId::parse(text)
    }
}

impl Serialize for EntryId {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for EntryId {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        EntryId::parse(&String::deserialize(d)?).map_err(de::Error::custom)
    }
}

// ------------------------------------------------------------------------------------------------------------------ the words

/// How a task was made: the first line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum How {
    Plan,
    Add,
}

/// How a task was let go.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReleaseHow {
    Finish,
    HandBack,
    TakenOver,
    Stopped,
}

/// A question, or an approval.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AskKind {
    Question,
    Approval,
}

/// `proposed`: an agent's pick that waits for you (`confirm`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AnswerState {
    Proposed,
    Answered,
    Reopened,
}

/// Why a holder handed a task over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HandoffWhy {
    OutOfContext,
    OutOfTime,
    Stopped,
    TakenOver,
    TooBig,
    Waiting,
}

/// What happened to a touch while the task was worked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TouchHow {
    Added,
    Changed,
    Removed,
    Found,
}

/// Who reopened a finished leaf, and how it came to be known.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ReopenHow {
    Said,
    Noticed,
    SentBack,
}

// ------------------------------------------------------------------------------------------------------------------ what is answered

/// What an `answer` answers (`q`): one object, with one shape in both files.
///
/// - `{"on":"e7"}`: an agent's `ask`.
/// - `{"name":…,"node":…?,"with":…?}`: a question the core asks, about one task: a drift, any situation. `with` is the other task.
/// - `{"name":…,"node":…,"a":…,"b":…}`: a meeting of two tasks, in `answers.jsonl` only (never `with` there). `a` is the task whose id sorts first.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Q {
    On {
        on: EntryId,
    },
    Situation {
        name: String,
        #[serde(skip_serializing_if = "Option::is_none")]
        node: Option<Address>,
        #[serde(rename = "with", skip_serializing_if = "Option::is_none")]
        with: Option<TaskId>,
    },
    Meeting {
        name: String,
        node: Address,
        a: TaskId,
        b: TaskId,
    },
}

/// `q` as it is read, before the shape is known.
#[derive(Deserialize)]
struct RawQ {
    on: Option<EntryId>,
    name: Option<String>,
    node: Option<Address>,
    with: Option<TaskId>,
    a: Option<TaskId>,
    b: Option<TaskId>,
}

impl<'de> Deserialize<'de> for Q {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let raw = RawQ::deserialize(d)?;
        let shape =
            "`q` is `on`; or `name` with `node`? and `with`?; or `name`, `node`, `a` and `b`";
        match raw {
            RawQ {
                on: Some(on),
                name: None,
                node: None,
                with: None,
                a: None,
                b: None,
            } => Ok(Q::On { on }),
            RawQ {
                on: None,
                name: Some(name),
                node,
                with,
                a: None,
                b: None,
            } => Ok(Q::Situation { name, node, with }),
            RawQ {
                on: None,
                name: Some(name),
                node: Some(node),
                with: None,
                a: Some(a),
                b: Some(b),
            } => Ok(Q::Meeting { name, node, a, b }),
            _ => Err(de::Error::custom(shape)),
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------ the records

/// The four keys every record has, after its `type`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Head {
    pub id: EntryId,
    /// whose act it was: `you`, an agent's name (`claude-D`), or `vnoc` when the core did it by itself
    pub by: String,
    /// UTC, to the second: `2026-12-01T10:44:00Z`
    pub at: String,
}

impl Head {
    pub fn new(id: EntryId, by: &str, at: &str) -> Head {
        Head {
            id,
            by: by.to_string(),
            at: at.to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Made {
    #[serde(flatten)]
    pub head: Head,
    pub how: How,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    #[serde(flatten)]
    pub head: Head,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<String>,
}

/// A change of the stored state: approved, taken, finished, passed, dropped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StateChange {
    #[serde(flatten)]
    pub head: Head,
    pub from: Stored,
    pub to: Stored,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// Taken.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimRecord {
    #[serde(flatten)]
    pub head: Head,
    pub who: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Release {
    #[serde(flatten)]
    pub head: Head,
    pub how: ReleaseHow,
}

/// A question, open. With no options there is no pick.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ask {
    #[serde(flatten)]
    pub head: Head,
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<String>>,
    /// a number from 1
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pick: Option<u32>,
    pub why: String,
    pub kind: AskKind,
}

/// One thing a proposal would reword: what it said when the proposal was written, and what it would say. A description that is none is empty.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reword {
    pub was: String,
    pub now: String,
}

/// The one record for every answer. It has `option` (a word, for a question the core asks) or `pick` (a number, for an `ask`), never both; neither
/// when it is words (`text`, or a proposal's `title` and `description`) or `reopened`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Answer {
    #[serde(flatten)]
    pub head: Head,
    pub q: Q,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub option: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pick: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// a proposal of new words (`replanned`): each with what it was written against
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<Reword>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<Reword>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
    pub state: AnswerState,
}

/// What a finish ran: the leaf's check.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FinishCheck {
    pub command: String,
    pub exit: i32,
    /// the last lines of the check's output, as one text
    pub tail: String,
}

/// The finish note. `round` is always written, from 1.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Finish {
    #[serde(flatten)]
    pub head: Head,
    pub round: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub changed: Option<String>,
    #[serde(default, rename = "left-out", skip_serializing_if = "Option::is_none")]
    pub left_out: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unexpected: Option<String>,
    /// the why of `finish --nothing`; then `changed`, `left-out` and `unexpected` are absent
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nothing: Option<String>,
    /// absent when the leaf has no check
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check: Option<FinishCheck>,
    /// the worktree's commit when `finish` ran
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<Commit>,
}

/// The written half of the handoff note.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Handoff {
    #[serde(flatten)]
    pub head: Head,
    pub why: HandoffWhy,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tried: Option<String>,
    #[serde(default, rename = "watch-out", skip_serializing_if = "Option::is_none")]
    pub watch_out: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SentBack {
    #[serde(flatten)]
    pub head: Head,
    /// the record that was refused
    pub on: EntryId,
    pub text: String,
    /// what to do instead. `storage/02` §4 does not give its type: it is kept as it was written
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instead: Option<serde_json::Value>,
}

/// The plan changed while working.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TouchRecord {
    #[serde(flatten)]
    pub head: Head,
    pub how: TouchHow,
    pub touch: Touch,
}

/// A touch's hash taken again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seen {
    #[serde(flatten)]
    pub head: Head,
    pub node: Address,
    pub was: Hash,
    pub now: Hash,
}

/// A node as it looked at your pass.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PassedNode {
    pub node: Address,
    pub hash: Hash,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Passed {
    #[serde(flatten)]
    pub head: Head,
    pub nodes: Vec<PassedNode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<Commit>,
}

/// The why of a leaf before and now.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Replan {
    pub was: String,
    pub now: String,
}

/// A finished leaf is worked again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reopen {
    #[serde(flatten)]
    pub head: Head,
    pub round: u32,
    pub why: String,
    pub how: ReopenHow,
    /// the leaf that was in hand
    #[serde(default, rename = "while", skip_serializing_if = "Option::is_none")]
    pub while_in_hand: Option<TaskId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replan: Option<Replan>,
    /// written only when true
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub undo: bool,
}

/// The leaf and round that changed something a finished leaf rested on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Because {
    pub task: TaskId,
    pub round: u32,
}

/// A finished leaf's check, run again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recheck {
    #[serde(flatten)]
    pub head: Head,
    pub because: Because,
    pub command: String,
    pub exit: i32,
    pub tail: String,
}

/// The holder has read the log up to that record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Read {
    #[serde(flatten)]
    pub head: Head,
    pub upto: EntryId,
}

/// One line of a log.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Record {
    Made(Made),
    Note(Note),
    State(StateChange),
    Claim(ClaimRecord),
    Release(Release),
    Ask(Ask),
    Answer(Answer),
    Finish(Finish),
    Handoff(Handoff),
    SentBack(SentBack),
    Touch(TouchRecord),
    Seen(Seen),
    Passed(Passed),
    Reopen(Reopen),
    Recheck(Recheck),
    Read(Read),
    /// a `type` this version does not know: skipped
    #[serde(other)]
    Other,
}

impl Record {
    /// The four keys every record has; `None` for [`Record::Other`].
    pub fn head(&self) -> Option<&Head> {
        Some(match self {
            Record::Made(r) => &r.head,
            Record::Note(r) => &r.head,
            Record::State(r) => &r.head,
            Record::Claim(r) => &r.head,
            Record::Release(r) => &r.head,
            Record::Ask(r) => &r.head,
            Record::Answer(r) => &r.head,
            Record::Finish(r) => &r.head,
            Record::Handoff(r) => &r.head,
            Record::SentBack(r) => &r.head,
            Record::Touch(r) => &r.head,
            Record::Seen(r) => &r.head,
            Record::Passed(r) => &r.head,
            Record::Reopen(r) => &r.head,
            Record::Recheck(r) => &r.head,
            Record::Read(r) => &r.head,
            Record::Other => return None,
        })
    }
}

/// The check of the last `finish`, when it failed and nothing has opened the task again since: what a row and a panel say of it.
pub fn failed_check(records: &[Record]) -> Option<&FinishCheck> {
    records
        .iter()
        .rev()
        .find_map(|r| match r {
            Record::Finish(f) => Some(f.check.as_ref().filter(|c| c.exit != 0)),
            Record::Reopen(_) => Some(None),
            _ => None,
        })
        .flatten()
}

/// The round a leaf is in: the highest `round` of a `finish` or a `reopen`, and 1 for a leaf that has had neither (it is in its first round).
pub fn rounds(records: &[Record]) -> u32 {
    records
        .iter()
        .filter_map(|r| match r {
            Record::Finish(f) => Some(f.round),
            Record::Reopen(r) => Some(r.round),
            _ => None,
        })
        .max()
        .unwrap_or(1)
        .max(1)
}

// ------------------------------------------------------------------------------------------------------------------ a line

/// Why a line is not a record.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct LineError(String);

/// Reads one line (with or without its `\n` or `\r\n`). Never panics.
pub fn parse_line(line: &str) -> Result<Record, LineError> {
    let record: Record = serde_json::from_str(line.trim_end_matches(['\n', '\r']))
        .map_err(|e| LineError(e.to_string()))?;
    check(&record).map_err(LineError)?;
    Ok(record)
}

/// What a line may say that its types cannot.
fn check(record: &Record) -> Result<(), String> {
    match record {
        Record::Ask(ask) => match (&ask.options, ask.pick) {
            (None, Some(_)) => Err("an `ask` with no options has no `pick`".to_string()),
            (Some(options), _) if options.is_empty() => {
                Err("an `ask` with `options` has at least one".to_string())
            }
            (Some(options), Some(pick)) if pick == 0 || pick as usize > options.len() => Err(
                format!("`pick` is a number from 1 to {}, not {pick}", options.len()),
            ),
            _ => Ok(()),
        },
        Record::Answer(answer) => {
            if answer.option.is_some() && answer.pick.is_some() {
                Err("an `answer` has `option` or `pick`, never both".to_string())
            } else if answer.pick == Some(0) {
                Err("`pick` is a number from 1".to_string())
            } else {
                Ok(())
            }
        }
        Record::Finish(finish) => {
            if finish.round == 0 {
                Err("`round` starts at 1".to_string())
            } else if finish.nothing.is_some()
                && (finish.changed.is_some()
                    || finish.left_out.is_some()
                    || finish.unexpected.is_some())
            {
                Err(
                    "a `finish` with `nothing` has no `changed`, `left-out` or `unexpected`"
                        .to_string(),
                )
            } else {
                Ok(())
            }
        }
        Record::Reopen(reopen) if reopen.round == 0 => Err("`round` starts at 1".to_string()),
        Record::Recheck(recheck) if recheck.because.round == 0 => {
            Err("`round` starts at 1".to_string())
        }
        _ => Ok(()),
    }
}

/// One line as it is written: keys in the order of `storage/02` §4, no white space, `\n` at the end. [`Record::Other`] has nothing to write and gives
/// an empty string.
pub fn print_line(record: &Record) -> String {
    if matches!(record, Record::Other) {
        return String::new();
    }
    let mut line = serde_json::to_string(record).expect("a record is always JSON");
    line.push('\n');
    line
}

// ------------------------------------------------------------------------------------------------------------------ a file

/// One line of the file that was skipped, and why. `line` is 1-based.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineProblem {
    pub line: usize,
    pub why: String,
}

/// A log as its file says it is: the records in order, and what was skipped.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Log {
    pub records: Vec<Record>,
    pub problems: Vec<LineProblem>,
}

/// Replays a file. A line that does not parse is one problem and is skipped; a `type` this version does not know is skipped with none; a blank line
/// is nothing; `\r\n` ends a line like `\n`; a last piece with no `\n` is not read yet (a writer was killed mid-line, or is writing this moment).
pub fn read(text: &str) -> Log {
    let mut log = Log::default();
    let complete = text
        .split_inclusive('\n')
        .filter(|piece| piece.ends_with('\n'));
    for (n, piece) in complete.enumerate() {
        let line = piece[..piece.len() - 1]
            .strip_suffix('\r')
            .unwrap_or(&piece[..piece.len() - 1]);
        if line.trim().is_empty() {
            continue;
        }
        match parse_line(line) {
            Ok(Record::Other) => {}
            Ok(record) => log.records.push(record),
            Err(e) => log.problems.push(LineProblem {
                line: n + 1,
                why: e.to_string(),
            }),
        }
    }
    log
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tasks::task::tests::fences;

    /// The one line of each type of §4, and the `answers.jsonl` line of §5, taken from the document itself, so that the two cannot drift apart.
    fn examples() -> Vec<String> {
        let blocks = fences("## 4. `log.jsonl`", "## 5. The store's own files", "json");
        assert_eq!(blocks.len(), 1);
        let mut lines: Vec<String> = blocks[0].lines().map(str::to_string).collect();
        let doc = include_str!("../../../../docs/29-tasks/storage/02-the-files.md");
        let from = doc
            .find("`{\"type\":\"answer\",\"id\":\"q12\"")
            .expect("the answers.jsonl line")
            + 1;
        let to = from + doc[from..].find("}`").expect("its end") + 1;
        lines.push(doc[from..to].to_string());
        lines
    }

    fn type_of(line: &str) -> String {
        let v: serde_json::Value = serde_json::from_str(line).unwrap();
        v["type"].as_str().unwrap().to_string()
    }

    #[test]
    fn each_example_line_of_storage_02_parses_and_prints_back_byte_for_byte() {
        let lines = examples();
        assert_eq!(
            lines.len(),
            17,
            "sixteen types, and the line of answers.jsonl"
        );
        for text in &lines {
            let record = parse_line(text).unwrap_or_else(|e| panic!("{text}: {e}"));
            assert_ne!(record, Record::Other, "{text}");
            let printed = print_line(&record);
            assert_eq!(printed, format!("{text}\n"), "prints as it was written");
            assert_eq!(parse_line(&printed).unwrap(), record, "{text}");
        }
        let mut types: Vec<String> = lines.iter().map(|l| type_of(l)).collect();
        types.sort();
        types.dedup();
        assert_eq!(
            types,
            [
                "answer",
                "ask",
                "claim",
                "finish",
                "handoff",
                "made",
                "note",
                "passed",
                "read",
                "recheck",
                "release",
                "reopen",
                "seen",
                "sent-back",
                "state",
                "touch"
            ],
            "every type of the table has its line"
        );
        let all = lines.join("\n") + "\n";
        let log = read(&all);
        assert_eq!(log.problems, vec![]);
        assert_eq!(log.records.len(), 17);
    }

    #[test]
    fn the_examples_are_read_into_their_fields() {
        let records: Vec<Record> = examples().iter().map(|l| parse_line(l).unwrap()).collect();
        let Record::Claim(claim) = &records[2] else {
            panic!()
        };
        assert_eq!(claim.who, "claude-D");
        let Record::Touch(touch) = &records[4] else {
            panic!()
        };
        assert_eq!(
            (touch.how, touch.touch.node.to_string().as_str()),
            (TouchHow::Added, "app/payments.py::CardDeclined")
        );
        let Record::Ask(ask) = &records[6] else {
            panic!()
        };
        assert_eq!(
            (ask.pick, ask.kind, ask.options.as_ref().unwrap().len()),
            (Some(1), AskKind::Question, 2)
        );
        let Record::Answer(answer) = &records[7] else {
            panic!()
        };
        assert_eq!(
            answer.q,
            Q::On {
                on: EntryId::entry(7).unwrap()
            }
        );
        assert_eq!((answer.pick, answer.option.as_deref()), (Some(1), None));
        let Record::Finish(finish) = &records[9] else {
            panic!()
        };
        assert_eq!((finish.round, finish.check.as_ref().unwrap().exit), (1, 0));
        let Record::Reopen(reopen) = &records[12] else {
            panic!()
        };
        assert_eq!(
            (reopen.round, reopen.how, reopen.undo),
            (2, ReopenHow::SentBack, false)
        );
        let Record::Handoff(handoff) = &records[13] else {
            panic!()
        };
        assert_eq!(handoff.why, HandoffWhy::OutOfContext);
        let Record::Recheck(recheck) = &records[14] else {
            panic!()
        };
        assert_eq!(
            (
                recheck.because.task.as_str(),
                recheck.because.round,
                recheck.exit
            ),
            ("k4c1", 1, 1)
        );
        let Record::Answer(meeting) = &records[16] else {
            panic!()
        };
        assert_eq!(meeting.head.id.to_string(), "q12");
        assert!(meeting.head.id.is_question());
        assert!(
            matches!(&meeting.q, Q::Meeting { name, a, b, .. } if name == "both-change" && a.as_str() == "k4c1" && b.as_str() == "k7f3")
        );
        assert_eq!(meeting.option.as_deref(), Some("a-first"));
    }

    const HEAD: &str = r#""id":"e1","by":"you","at":"2026-12-01T10:44:00Z""#;

    fn line(type_and_rest: &str) -> String {
        let (kind, rest) = type_and_rest.split_once(' ').unwrap_or((type_and_rest, ""));
        format!(
            "{{\"type\":\"{kind}\",{HEAD}{}{rest}}}",
            if rest.is_empty() { "" } else { "," }
        )
    }

    #[test]
    fn an_answer_of_each_form_of_q_prints_and_parses_back_to_itself() {
        let cases = [
            // an agent's question
            r#"answer "q":{"on":"e7"},"pick":2,"state":"answered""#,
            // a question the core asks about one task: a name; with a node; with the other task
            r#"answer "q":{"name":"still-right"},"option":"still-right","why":"the node did not change","state":"answered""#,
            r#"answer "q":{"name":"changed-under","node":"app/a.py::f"},"option":"replanned","state":"proposed""#,
            r#"answer "q":{"name":"read-changed","node":"app/a.py::f","with":"k4c1"},"option":"ok","state":"answered""#,
            // a meeting of two tasks
            r#"answer "q":{"name":"both-change","node":"app/a.py::f","a":"k4c1","b":"k7f3"},"option":"no-effect","state":"answered""#,
            // words, and a reopened one
            r#"answer "q":{"on":"e7"},"text":"neither: ask me later","state":"answered""#,
            r#"answer "q":{"name":"both-change","node":"app/a.py::f","a":"k4c1","b":"k7f3"},"why":"it changed","state":"reopened""#,
        ];
        for case in cases {
            let text = line(case);
            let record = parse_line(&text).unwrap_or_else(|e| panic!("{text}: {e}"));
            assert_eq!(print_line(&record), format!("{text}\n"));
            assert_eq!(parse_line(&print_line(&record)).unwrap(), record);
        }
        let meeting = parse_line(&line(cases[4])).unwrap();
        assert!(matches!(
            meeting,
            Record::Answer(Answer {
                q: Q::Meeting { .. },
                ..
            })
        ));
        let situation = parse_line(&line(cases[3])).unwrap();
        assert!(matches!(
            situation,
            Record::Answer(Answer {
                q: Q::Situation { with: Some(_), .. },
                ..
            })
        ));
    }

    #[test]
    fn a_q_of_no_shape_is_refused_and_so_is_an_answer_with_both_option_and_pick() {
        let bad_q = [
            ("an empty q", r#"{}"#),
            ("on and a name", r#"{"on":"e7","name":"x"}"#),
            (
                "a name with a only",
                r#"{"name":"x","node":"a.py::f","a":"k4c1"}"#,
            ),
            (
                "a meeting with `with`",
                r#"{"name":"x","node":"a.py::f","a":"k4c1","b":"k7f3","with":"k1a2"}"#,
            ),
            (
                "a meeting with no node",
                r#"{"name":"x","a":"k4c1","b":"k7f3"}"#,
            ),
            ("an `on` that is not a record id", r#"{"on":"7"}"#),
            ("a node with ..", r#"{"name":"x","node":"../a.py::f"}"#),
            ("a task that is not an id", r#"{"name":"x","with":"NO!"}"#),
            ("not an object", r#""e7""#),
        ];
        for (what, q) in bad_q {
            let text = line(&format!(r#"answer "q":{q},"state":"answered""#));
            assert!(parse_line(&text).is_err(), "{what}: {text}");
        }
        for (what, keys) in [
            ("both option and pick", r#""option":"ok","pick":1"#),
            ("a pick of 0", r#""pick":0"#),
            ("a state that is not one", r#""state":"done""#),
        ] {
            let state = if keys.contains("state") {
                ""
            } else {
                r#","state":"answered""#
            };
            let text = line(&format!(r#"answer "q":{{"on":"e7"}},{keys}{state}"#));
            let e = parse_line(&text).expect_err(what);
            if what == "both option and pick" {
                assert!(e.to_string().contains("never both"), "{e}");
            }
        }
        // no q, no state
        assert!(parse_line(&line(r#"answer "state":"answered""#)).is_err());
        assert!(parse_line(&line(r#"answer "q":{"on":"e7"}"#)).is_err());
    }

    #[test]
    fn a_claim_is_a_name_and_a_finish_with_no_check_parses_and_one_with_no_round_does_not() {
        let claim = parse_line(&line(r#"claim "who":"claude-A""#)).unwrap();
        let Record::Claim(c) = &claim else { panic!() };
        assert_eq!(c.who, "claude-A");
        assert_eq!(
            print_line(&claim),
            format!("{}\n", line(r#"claim "who":"claude-A""#))
        );

        let finish = line(r#"finish "round":1,"changed":"x""#);
        let parsed = parse_line(&finish).unwrap();
        assert!(matches!(&parsed, Record::Finish(f) if f.check.is_none() && f.commit.is_none()));
        assert_eq!(print_line(&parsed), format!("{finish}\n"));
        let nothing = line(r#"finish "round":2,"nothing":"the node needed no change""#);
        assert_eq!(
            print_line(&parse_line(&nothing).unwrap()),
            format!("{nothing}\n")
        );

        for (what, bad) in [
            ("no round", line(r#"finish "changed":"x""#)),
            ("round 0", line(r#"finish "round":0"#)),
            ("a round that is text", line(r#"finish "round":"1""#)),
            (
                "nothing and changed",
                line(r#"finish "round":1,"changed":"x","nothing":"y""#),
            ),
            (
                "a check with no exit",
                line(r#"finish "round":1,"check":{"command":"c","tail":"t"}"#),
            ),
            (
                "a check whose tail is a list",
                line(r#"finish "round":1,"check":{"command":"c","exit":0,"tail":["a"]}"#),
            ),
            (
                "a commit of 7 characters",
                line(r#"finish "round":1,"commit":"c41e7a9""#),
            ),
        ] {
            assert!(parse_line(&bad).is_err(), "{what}: {bad}");
        }
    }

    #[test]
    fn a_line_with_an_unknown_key_parses_and_the_key_is_dropped_on_printing() {
        let cases = [
            (
                r#"note "text":"x","future":{"a":[1]}"#,
                r#"note "text":"x""#,
            ),
            (
                r#"release "how":"finish","extra":1"#,
                r#"release "how":"finish""#,
            ),
            (
                r#"answer "q":{"on":"e7","extra":1},"pick":1,"state":"answered","mood":"x""#,
                r#"answer "q":{"on":"e7"},"pick":1,"state":"answered""#,
            ),
        ];
        for (read, printed) in cases {
            let record = parse_line(&line(read)).unwrap_or_else(|e| panic!("{read}: {e}"));
            assert_eq!(print_line(&record), format!("{}\n", line(printed)));
        }
    }

    #[test]
    fn the_keys_come_in_the_order_of_the_table_whatever_order_they_were_read_in() {
        let scrambled = r#"{"commit":"c41e7a92d05b3f8e1a6c9d2b4f7e0a3c5d8b1e69","check":{"tail":"t","exit":0,"command":"c"},"left-out":"b","changed":"a","round":3,"at":"2026-12-01T10:58:44Z","by":"claude-D","type":"finish","id":"e10","unexpected":"c"}"#;
        assert_eq!(
            print_line(&parse_line(scrambled).unwrap()),
            "{\"type\":\"finish\",\"id\":\"e10\",\"by\":\"claude-D\",\"at\":\"2026-12-01T10:58:44Z\",\"round\":3,\"changed\":\"a\",\"left-out\":\"b\",\"unexpected\":\"c\",\"check\":{\"command\":\"c\",\"exit\":0,\"tail\":\"t\"},\"commit\":\"c41e7a92d05b3f8e1a6c9d2b4f7e0a3c5d8b1e69\"}\n"
        );
    }

    #[test]
    fn a_touch_record_nests_the_touch_in_the_order_of_a_touch() {
        let text = line(
            r#"touch "how":"found","touch":{"role":"changes","node":"app/a.py::g","id":"0Q8V5W4T2F7KX9M3B6D1RZ4H7K","kind":"function","why":"w","seen":"5d20a1c47be093f2","found":true,"from":"k3d8"}"#,
        );
        let record = parse_line(&text).unwrap();
        assert_eq!(print_line(&record), format!("{text}\n"));
        let scrambled =
            line(r#"touch "touch":{"node":"a.py::g","role":"reads","why":"w"},"how":"added""#);
        assert_eq!(
            print_line(&parse_line(&scrambled).unwrap()),
            format!(
                "{}\n",
                line(r#"touch "how":"added","touch":{"role":"reads","node":"a.py::g","why":"w"}"#)
            )
        );
        assert!(
            parse_line(&line(
                r#"touch "how":"added","touch":{"role":"teleports","node":"a.py::g"}"#
            ))
            .is_err()
        );
    }

    #[test]
    fn an_ask_has_options_and_a_pick_inside_them_or_neither() {
        let ok = line(r#"ask "text":"q?","why":"w","kind":"approval""#);
        assert_eq!(print_line(&parse_line(&ok).unwrap()), format!("{ok}\n"));
        let with =
            line(r#"ask "text":"q?","options":["a","b","c"],"pick":3,"why":"w","kind":"question""#);
        assert_eq!(print_line(&parse_line(&with).unwrap()), format!("{with}\n"));
        for (what, bad) in [
            (
                "a pick with no options",
                line(r#"ask "text":"q?","pick":1,"why":"w","kind":"question""#),
            ),
            (
                "a pick past the options",
                line(r#"ask "text":"q?","options":["a"],"pick":2,"why":"w","kind":"question""#),
            ),
            (
                "a pick of 0",
                line(r#"ask "text":"q?","options":["a"],"pick":0,"why":"w","kind":"question""#),
            ),
            (
                "no options in a list",
                line(r#"ask "text":"q?","options":[],"why":"w","kind":"question""#),
            ),
            (
                "a pick that is text",
                line(r#"ask "text":"q?","options":["a"],"pick":"1","why":"w","kind":"question""#),
            ),
            ("no why", line(r#"ask "text":"q?","kind":"question""#)),
            (
                "a kind that is not one",
                line(r#"ask "text":"q?","why":"w","kind":"riddle""#),
            ),
        ] {
            assert!(parse_line(&bad).is_err(), "{what}: {bad}");
        }
    }

    #[test]
    fn the_words_of_each_record_are_the_ones_of_the_table() {
        for why in [
            "out-of-context",
            "out-of-time",
            "stopped",
            "taken-over",
            "too-big",
            "waiting",
        ] {
            let text = line(&format!(r#"handoff "why":"{why}""#));
            assert_eq!(
                print_line(&parse_line(&text).unwrap()),
                format!("{text}\n"),
                "{why}"
            );
        }
        for how in ["finish", "hand-back", "taken-over", "stopped"] {
            let text = line(&format!(r#"release "how":"{how}""#));
            assert_eq!(
                print_line(&parse_line(&text).unwrap()),
                format!("{text}\n"),
                "{how}"
            );
        }
        for how in ["said", "noticed", "sent-back"] {
            let text = line(&format!(r#"reopen "round":2,"why":"w","how":"{how}""#));
            assert_eq!(
                print_line(&parse_line(&text).unwrap()),
                format!("{text}\n"),
                "{how}"
            );
        }
        for how in ["plan", "add"] {
            let text = line(&format!(r#"made "how":"{how}""#));
            assert_eq!(
                print_line(&parse_line(&text).unwrap()),
                format!("{text}\n"),
                "{how}"
            );
        }
        for (from, to) in [
            ("draft", "proposed"),
            ("proposed", "todo"),
            ("todo", "doing"),
            ("doing", "review"),
            ("review", "done"),
            ("done", "doing"),
            ("doing", "dropped"),
        ] {
            let text = line(&format!(r#"state "from":"{from}","to":"{to}""#));
            assert_eq!(print_line(&parse_line(&text).unwrap()), format!("{text}\n"));
        }
        for (what, bad) in [
            ("a why that is not one", line(r#"handoff "why":"tired""#)),
            ("a how that is not one", line(r#"release "how":"fled""#)),
            (
                "a reopen how that is not one",
                line(r#"reopen "round":2,"why":"w","how":"shouted""#),
            ),
            ("a made how that is not one", line(r#"made "how":"import""#)),
            (
                "a state that is not stored",
                line(r#"state "from":"todo","to":"ready""#),
            ),
            ("a made with no how", line("made")),
        ] {
            assert!(parse_line(&bad).is_err(), "{what}: {bad}");
        }
    }

    #[test]
    fn a_reopen_keeps_what_was_in_hand_the_plan_it_changed_and_an_undo() {
        let text = line(
            r#"reopen "round":3,"why":"w","how":"said","while":"k4c1","replan":{"was":"a","now":"b"},"undo":true"#,
        );
        let record = parse_line(&text).unwrap();
        assert_eq!(print_line(&record), format!("{text}\n"));
        let Record::Reopen(r) = record else { panic!() };
        assert_eq!(
            (
                r.while_in_hand.unwrap().as_str(),
                r.undo,
                r.replan.unwrap().now.as_str()
            ),
            ("k4c1", true, "b")
        );
    }

    #[test]
    fn a_sent_back_keeps_what_to_do_instead_as_it_was_written() {
        for instead in [r#""the other first""#, "2", r#"{"option":"b-first"}"#] {
            let text = line(&format!(
                r#"sent-back "on":"e10","text":"no","instead":{instead}"#
            ));
            assert_eq!(
                print_line(&parse_line(&text).unwrap()),
                format!("{text}\n"),
                "{instead}"
            );
        }
    }

    #[test]
    fn the_values_that_fail_their_type_make_the_line_an_error() {
        let good = "c41e7a92d05b3f8e1a6c9d2b4f7e0a3c5d8b1e69";
        let passed = |extra: &str| {
            line(&format!(
                r#"passed "nodes":[{{"node":"app/a.py::f","hash":"a19c4e7b20d5f386"}}]{extra}"#
            ))
        };
        assert!(parse_line(&passed(&format!(r#","commit":"{good}""#))).is_ok());
        for (what, bad) in [
            (
                "a commit of 39 characters",
                passed(&format!(r#","commit":"{}""#, &good[..39])),
            ),
            (
                "a commit in capitals",
                passed(&format!(r#","commit":"{}""#, good.to_uppercase())),
            ),
            (
                "an option as a commit",
                passed(r#","commit":"--output=/etc/passwd-0000000000000000""#),
            ),
            ("a ref as a commit", passed(r#","commit":"HEAD""#)),
            (
                "a hash of 15 characters",
                line(r#"passed "nodes":[{"node":"a.py::f","hash":"a19c4e7b20d5f38"}]"#),
            ),
            (
                "a hash with a letter past f",
                line(r#"passed "nodes":[{"node":"a.py::f","hash":"g19c4e7b20d5f386"}]"#),
            ),
            (
                "a node with ..",
                line(r#"passed "nodes":[{"node":"../a.py::f","hash":"a19c4e7b20d5f386"}]"#),
            ),
            (
                "nodes that are not a list",
                line(r#"passed "nodes":"a.py::f""#),
            ),
            (
                "a seen with a hash that is text",
                line(r#"seen "node":"a.py::f","was":"x","now":"5d20a1c47be093f2""#),
            ),
            ("a read upto a task", line(r#"read "upto":"k7f3""#)),
            ("a read upto e0", line(r#"read "upto":"e0""#)),
            (
                "a recheck because a task only",
                line(r#"recheck "because":"k4c1","command":"c","exit":1,"tail":"t""#),
            ),
            (
                "a recheck exit that is text",
                line(
                    r#"recheck "because":{"task":"k4c1","round":1},"command":"c","exit":"1","tail":"t""#,
                ),
            ),
            ("a claim with no who", line("claim")),
            ("a note with no text", line("note")),
            ("a note whose text is a number", line(r#"note "text":3"#)),
            (
                "a time that is a number",
                r#"{"type":"note","id":"e1","by":"you","at":5,"text":"x"}"#.to_string(),
            ),
            (
                "no by",
                r#"{"type":"note","id":"e1","at":"x","text":"x"}"#.to_string(),
            ),
            (
                "an id that is a task's",
                r#"{"type":"note","id":"k7f3","by":"you","at":"x","text":"x"}"#.to_string(),
            ),
        ] {
            assert!(parse_line(&bad).is_err(), "{what}: {bad}");
        }
    }

    #[test]
    fn a_line_that_is_not_a_record_is_an_error_and_never_a_panic() {
        for (text, what) in [
            ("", "empty"),
            ("   ", "blank"),
            ("not json", "text"),
            ("[]", "an array"),
            ("42", "a number"),
            ("null", "null"),
            ("{", "cut off"),
            (r#"{"id":"e1"}"#, "no type"),
            (r#"{"type":5}"#, "a type that is not text"),
            (r#"{"type":"note"}"#, "keys missing"),
        ] {
            assert!(parse_line(text).is_err(), "{what}: {text}");
        }
    }

    #[test]
    fn a_type_this_version_does_not_know_is_other_and_prints_nothing() {
        for text in [
            r#"{"type":"beat","id":"e5","by":"x","at":"y"}"#,
            r#"{"type":"Note"}"#,
            r#"{"type":""}"#,
            r#"{"type":"future","anything":[1,2]}"#,
        ] {
            assert_eq!(parse_line(text).unwrap(), Record::Other, "{text}");
        }
        assert_eq!(print_line(&Record::Other), "");
        assert!(Record::Other.head().is_none());
    }

    #[test]
    fn a_claim_record_with_no_who_is_one_problem_and_the_rest_of_the_log_is_read() {
        let note = line(r#"note "text":"x""#);
        let text = format!("{note}\n{}\n{note}\n", line("claim"));
        let log = read(&text);
        assert_eq!(log.records.len(), 2);
        assert_eq!(log.problems.len(), 1, "{:?}", log.problems);
        assert_eq!(log.problems[0].line, 2);
        assert!(
            log.problems[0].why.contains("who"),
            "{}",
            log.problems[0].why
        );
    }

    #[test]
    fn a_file_is_replayed_line_by_line() {
        let note = |n: u32| {
            line(&format!(r#"note "text":"line {n}""#)).replace("\"e1\"", &format!("\"e{n}\""))
        };
        // a broken middle line is one problem and the rest loads; an unknown type is skipped with no problem; a blank line is nothing
        let text = format!(
            "{}\n{}\n\n{}\n{{\"type\":\"future\"}}\n{}\n",
            note(1),
            "this is not json",
            note(2),
            note(3)
        );
        let log = read(&text);
        assert_eq!(log.records.len(), 3);
        assert_eq!(log.problems.len(), 1);
        assert_eq!(log.problems[0].line, 2);
        assert!(log.records.iter().all(|r| matches!(r, Record::Note(_))));

        // `\r\n` ends a line like `\n`
        let crlf = format!("{}\r\n{}\r\n", note(1), note(2));
        let log = read(&crlf);
        assert_eq!((log.records.len(), log.problems.len()), (2, 0));

        // a last line with no `\n` is not read yet, and is no problem
        let cut = format!("{}\n{}", note(1), note(2));
        let log = read(&cut);
        assert_eq!((log.records.len(), log.problems.len()), (1, 0));
        let half = format!("{}\n{{\"type\":\"note\",\"id\":\"e2\",\"by\":\"yo", note(1));
        let log = read(&half);
        assert_eq!((log.records.len(), log.problems.len()), (1, 0));

        // nothing at all
        assert_eq!(read(""), Log::default());
        assert_eq!(read("\n\n"), Log::default());
    }

    #[test]
    fn a_log_is_the_lines_printed_one_after_the_other_and_reads_back_the_same() {
        let lines = examples();
        let records: Vec<Record> = lines.iter().map(|l| parse_line(l).unwrap()).collect();
        let text: String = records.iter().map(print_line).collect();
        let log = read(&text);
        assert_eq!(log.records, records);
        assert_eq!(log.problems, vec![]);
    }

    #[test]
    fn the_round_of_a_leaf_is_the_highest_of_its_finishes_and_reopens() {
        let at = |text: &str| parse_line(text).unwrap();
        let finish = |n: u32| at(&line(&format!(r#"finish "round":{n}"#)));
        let reopen = |n: u32| {
            at(&line(&format!(
                r#"reopen "round":{n},"why":"w","how":"said""#
            )))
        };
        assert_eq!(
            rounds(&[]),
            1,
            "a leaf nobody has finished is in its first round"
        );
        assert_eq!(rounds(&[at(&line(r#"note "text":"x""#))]), 1);
        assert_eq!(rounds(&[finish(1)]), 1);
        assert_eq!(rounds(&[finish(1), reopen(2)]), 2);
        assert_eq!(
            rounds(&[finish(1), reopen(2), finish(2), reopen(3), finish(3)]),
            3
        );
        assert_eq!(rounds(&[reopen(3), finish(1)]), 3);
    }

    #[test]
    fn the_ids_of_a_log_and_of_answers_jsonl() {
        for (text, question, number) in [
            ("e1", false, 1),
            ("e10", false, 10),
            ("q1", true, 1),
            ("q12", true, 12),
        ] {
            let id = EntryId::parse(text).unwrap();
            assert_eq!(
                (id.is_question(), id.number()),
                (question, number),
                "{text}"
            );
            assert_eq!(id.to_string(), text);
            assert_eq!(serde_json::to_string(&id).unwrap(), format!("\"{text}\""));
        }
        for bad in [
            "",
            "e",
            "e0",
            "e01",
            "q0",
            "E1",
            "x1",
            "1",
            "e-1",
            "e1.5",
            "e 1",
            "k7f3",
            "e99999999999",
            "e1\n",
        ] {
            assert!(EntryId::parse(bad).is_err(), "{bad:?}");
        }
        assert_eq!(EntryId::entry(0), None);
        assert_eq!(EntryId::question(0), None);
        assert!(EntryId::entry(2).unwrap() < EntryId::entry(10).unwrap());
    }
}
