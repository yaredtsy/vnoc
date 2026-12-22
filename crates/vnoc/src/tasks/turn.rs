//! *Your turn*: everything that waits for a person (`docs/29-tasks/agents/02-commands.md` §1 `turn`, `model/06` E6; `build/03` TK4).
//!
//! Three kinds of thing: a **proposed task** (a plan that nobody approved), a **leaf in review** (finished, and nobody passed it), and an **open question**
//! (an `ask` in a log that has no answer yet), and a **ready task assigned to you** (`assigned`: a question when it has options, a thing to do otherwise). Each has the time it began to wait, and the longest comes first (E6: *how long, and
//! what it holds up*). Nothing here reads a disk: it is given the plan, what is computed of it and the logs.
//!
//! Left for later steps: a situation that is `you` or `confirm` (TK12), a leaf *changed after you passed* (TK6), and the setting `[tasks] review`, which with
//! `task` keeps finished leaves out of this list until their task closes (`model/08` §5; TK6 reads it).

use std::collections::BTreeMap;

use serde::Serialize;

use super::address::Address;
use super::check_run;
use super::compute::{Computed, Shown};
use super::id::TaskId;
use super::log::{Answer, AnswerState, Log, Q, Record, Reword};
use super::plan::Plan;
use super::task::Stored;

/// What a row is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// a task whose plan is not approved
    Proposed,
    /// a leaf that was finished and is not passed
    Review,
    /// a question that is not answered
    Question,
    /// a ready task that is assigned to you (`assigned = "you"`, its own or from above) and has no options: a thing to do, by hand or in code
    Assigned,
    /// what an agent proposed and waits for your yes: a node renamed before it is built (`model/02` §1), or new words for a task (`model/05` §2)
    Proposal,
}

impl Kind {
    pub fn as_str(self) -> &'static str {
        match self {
            Kind::Proposed => "proposed",
            Kind::Review => "review",
            Kind::Question => "question",
            Kind::Assigned => "assigned",
            Kind::Proposal => "proposal",
        }
    }
}

/// One thing that waits for you.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Row {
    pub task: TaskId,
    pub kind: Kind,
    /// UTC, when it began to wait; `None` when nothing in the files says
    pub since: Option<String>,
    /// a question: its words; a leaf in review whose check failed: `check ✗ 1 failed`; else none
    pub text: Option<String>,
    /// a question: the options, and the agent's pick (from 1)
    pub options: Vec<String>,
    pub pick: Option<u32>,
    /// the leaves that wait for this one, not started
    pub holds_up: usize,
    /// a proposal: what it is
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proposal: Option<Proposed>,
}

/// An agent's proposal that waits for your yes, as a list says it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Proposed {
    /// `renamed` · `replanned`: what `answer --of` takes
    pub name: String,
    /// what would change, each with what it says now: `title "Like" → "Like a post"`
    pub words: Vec<String>,
    pub by: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

/// The rows, the longest waiting first; those with no time last, in the order of the plan.
pub fn your_turn(plan: &Plan, computed: &Computed, logs: &BTreeMap<TaskId, Log>) -> Vec<Row> {
    let mut rows: Vec<(usize, Row)> = Vec::new();
    for (order, id) in plan.depth_first().into_iter().enumerate() {
        let Some(node) = plan.task(&id) else { continue };
        let log = logs.get(&id);
        let shown = computed.shown(&id);
        // each topmost proposed task: what *approve* is about (`model/00` §4)
        let topmost = plan
            .parent(&id)
            .is_none_or(|p| plan.state(p) != Some(Stored::Proposed));
        if topmost && plan.state(&id) == Some(Stored::Proposed) {
            rows.push((
                order,
                Row {
                    task: id.clone(),
                    kind: Kind::Proposed,
                    since: log
                        .and_then(|l| since_state(l, Stored::Proposed))
                        .or_else(|| made_at(log))
                        .or_else(|| node.file.made.clone()),
                    text: None,
                    options: Vec::new(),
                    pick: None,
                    holds_up: 0,
                    proposal: None,
                },
            ));
        }
        if plan.children(&id).is_empty() && shown == Some(Shown::Review) {
            rows.push((
                order,
                Row {
                    task: id.clone(),
                    kind: Kind::Review,
                    since: log.and_then(finished_at),
                    // a failing check does not stop `finish`, and review shows it first (`model/01` §5)
                    text: log.and_then(|l| check_run::failed_words(&l.records)),
                    options: Vec::new(),
                    pick: None,
                    holds_up: computed.waited_for_by(&id).len(),
                    proposal: None,
                },
            ));
        }
        // a task that was dropped took its proposals with it
        if let Some(log) = log
            && shown != Some(Shown::Dropped)
        {
            for (name, answer) in open_proposals(log) {
                let proposed = Proposed {
                    name: name.to_string(),
                    words: proposal_words(answer),
                    by: answer.head.by.clone(),
                    why: answer.why.clone(),
                };
                rows.push((
                    order,
                    Row {
                        task: id.clone(),
                        kind: Kind::Proposal,
                        since: Some(answer.head.at.clone()),
                        text: Some(format!(
                            "{name}: {} ({}){}",
                            proposed.words.join(" · "),
                            proposed.by,
                            proposed
                                .why
                                .as_ref()
                                .map_or(String::new(), |w| format!(" · {w}"))
                        )),
                        options: Vec::new(),
                        pick: None,
                        holds_up: computed.waited_for_by(&id).len(),
                        proposal: Some(proposed),
                    },
                ));
            }
        }
        let mut asked = false;
        if let Some(log) = log {
            for ask in open_asks(log) {
                asked = true;
                rows.push((
                    order,
                    Row {
                        task: id.clone(),
                        kind: Kind::Question,
                        since: Some(ask.head.at.clone()),
                        text: Some(ask.text.clone()),
                        options: ask.options.clone().unwrap_or_default(),
                        pick: ask.pick,
                        holds_up: computed.waited_for_by(&id).len(),
                        proposal: None,
                    },
                ));
            }
        }
        // a ready task assigned to you: no `ask` in a log, the leaf is the question (it has options) or the thing to do (it has none)
        if !asked && plan.children(&id).is_empty() && shown == Some(Shown::NeedsYou) {
            rows.push((
                order,
                Row {
                    task: id.clone(),
                    kind: if node.file.options.is_some() {
                        Kind::Question
                    } else {
                        Kind::Assigned
                    },
                    since: log
                        .and_then(|l| made_at(Some(l)))
                        .or_else(|| node.file.made.clone()),
                    text: (!node.file.title.is_empty()).then(|| node.file.title.clone()),
                    options: node.file.options.clone().unwrap_or_default(),
                    pick: None,
                    holds_up: computed.waited_for_by(&id).len(),
                    proposal: None,
                },
            ));
        }
    }
    // a time written in UTC to the second sorts as text; none sorts last
    rows.sort_by(|(oa, a), (ob, b)| {
        match (&a.since, &b.since) {
            (Some(x), Some(y)) => x.cmp(y),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => std::cmp::Ordering::Equal,
        }
        .then(oa.cmp(ob))
    });
    rows.into_iter().map(|(_, r)| r).collect()
}

/// The `ask` records that no answer closed. An answer closes the one it is `on` unless it is `proposed` (an agent's pick that waits for you) or
/// `reopened`; the last answer of an ask is the one that counts.
fn open_asks(log: &Log) -> Vec<&super::log::Ask> {
    let mut open = Vec::new();
    for record in &log.records {
        let Record::Ask(ask) = record else { continue };
        let last = log.records.iter().rev().find_map(|r| match r {
            Record::Answer(a) if matches!(&a.q, Q::On { on } if *on == ask.head.id) => Some(a),
            _ => None,
        });
        let closed = last.is_some_and(|a| a.state == AnswerState::Answered);
        if !closed {
            open.push(ask);
        }
    }
    open
}

/// The proposals an agent made that no answer of yours closed: of each on the task, the last `answer` while it is still `proposed` and not sent back. A task has one
/// `renamed` and one `replanned`: a new one takes the place of the open one, whatever node it names.
pub fn open_proposals(log: &Log) -> Vec<(&str, &Answer)> {
    let mut last: Vec<(&str, Option<String>, &Answer)> = Vec::new();
    for record in &log.records {
        let Record::Answer(a) = record else { continue };
        let Q::Situation { name, node, .. } = &a.q else {
            continue;
        };
        let node = match name.as_str() {
            "renamed" | "replanned" => None,
            _ => node.as_ref().map(ToString::to_string),
        };
        match last
            .iter_mut()
            .find(|(n, nd, _)| *n == name.as_str() && *nd == node)
        {
            Some(slot) => slot.2 = a,
            None => last.push((name.as_str(), node, a)),
        }
    }
    // a no is a `sent-back` on the proposal
    let refused = |a: &Answer| {
        log.records
            .iter()
            .any(|r| matches!(r, Record::SentBack(s) if s.on == a.head.id))
    };
    last.into_iter()
        .filter(|(_, _, a)| a.state == AnswerState::Proposed && !refused(a))
        .map(|(name, _, a)| (name, a))
        .collect()
}

/// What a proposal would change, each word with what it was when it was written.
pub fn proposal_words(answer: &Answer) -> Vec<String> {
    let node = match &answer.q {
        Q::Situation { node, .. } => node.as_ref(),
        _ => None,
    };
    words(
        node,
        answer.text.as_deref(),
        answer.title.as_ref(),
        answer.description.as_ref(),
    )
}

/// The words of a proposal: a node's new name, a title, a description.
pub fn words(
    node: Option<&Address>,
    new_address: Option<&str>,
    title: Option<&Reword>,
    description: Option<&Reword>,
) -> Vec<String> {
    let mut words = Vec::new();
    if let (Some(node), Some(new)) = (node, new_address) {
        words.push(format!("name `{node}` → `{new}`"));
    }
    let said = |text: &str| match text {
        "" => "none".to_string(),
        text => format!("\"{text}\""),
    };
    for (what, reword) in [("title", title), ("description", description)] {
        if let Some(r) = reword {
            words.push(format!("{what} {} → {}", said(&r.was), said(&r.now)));
        }
    }
    words
}

/// When the task's first line was written.
fn made_at(log: Option<&Log>) -> Option<String> {
    log?.records.iter().find_map(|r| match r {
        Record::Made(m) => Some(m.head.at.clone()),
        _ => None,
    })
}

/// When the task last became this state.
fn since_state(log: &Log, to: Stored) -> Option<String> {
    log.records.iter().rev().find_map(|r| match r {
        Record::State(s) if s.to == to => Some(s.head.at.clone()),
        _ => None,
    })
}

/// When the leaf was last finished: its `finish` record, else the move to `review`.
fn finished_at(log: &Log) -> Option<String> {
    log.records
        .iter()
        .rev()
        .find_map(|r| match r {
            Record::Finish(f) => Some(f.head.at.clone()),
            _ => None,
        })
        .or_else(|| since_state(log, Stored::Review))
}

#[cfg(test)]
mod tests {
    use super::super::code::ListCode;
    use super::super::compute::compute;
    use super::super::log;
    use super::super::testplan::{Rows, T};
    use super::*;

    fn logs(lines: &[(&TaskId, &str)]) -> BTreeMap<TaskId, Log> {
        let mut by: BTreeMap<TaskId, String> = BTreeMap::new();
        for (id, line) in lines {
            let text = by.entry((*id).clone()).or_default();
            text.push_str(line);
            text.push('\n');
        }
        by.into_iter()
            .map(|(id, text)| (id, log::read(&text)))
            .collect()
    }

    fn row_ids(plan: &Plan, rows: &[Row]) -> Vec<(String, &'static str)> {
        rows.iter()
            .map(|r| (plan.label(&r.task), r.kind.as_str()))
            .collect()
    }

    /// Two tasks: one proposed, one approved with a leaf in review, a leaf with an open question and a leaf whose question was answered.
    fn plan() -> (Rows, TaskId, TaskId, TaskId, TaskId, TaskId) {
        let mut r = Rows::new();
        let top = r.top("Minicart");
        let proposed = r.proposed(&top, "Likes");
        r.leaf(
            &proposed,
            "proposed",
            &[T::creates("blog/models/like.py::Like", "what a like holds")],
        );
        let approved = r.group(&top, "Follows");
        let in_review = r.leaf(
            &approved,
            "review",
            &[T::changes(
                "blog/feed.py::build_feed",
                "only followed users",
            )],
        );
        let asking = r.leaf(
            &approved,
            "doing",
            &[T::changes("blog/feed.py::rank_posts", "rank by likes")],
        );
        let answered = r.leaf(
            &approved,
            "doing",
            &[T::changes("blog/text.py::clean_text", "strip tags")],
        );
        (r, proposed, in_review, asking, answered, approved)
    }

    #[test]
    fn a_proposed_unit_a_leaf_in_review_and_an_open_question_are_the_rows_and_an_answered_question_is_not()
     {
        let (rows, proposed, in_review, asking, answered, _) = plan();
        let p = rows.plan();
        let code = ListCode::parse(
            "blog/feed.py::build_feed\nblog/feed.py::rank_posts\nblog/text.py::clean_text",
        );
        let c = compute(&p, &code);
        let ask = |id: &str, at: &str| {
            format!(
                r#"{{"type":"ask","id":"{id}","by":"claude-A","at":"{at}","text":"cancel it, or keep it open?","options":["cancel","keep"],"pick":1,"why":"x","kind":"question"}}"#
            )
        };
        let answer = r#"{"type":"answer","id":"e3","by":"you","at":"2026-12-01T12:00:00Z","q":{"on":"e2"},"pick":1,"why":"stock","state":"answered"}"#;
        let l = logs(&[
            (
                &proposed,
                r#"{"type":"made","id":"e1","by":"claude-A","at":"2026-12-01T09:00:00Z","how":"plan"}"#,
            ),
            (
                &in_review,
                r#"{"type":"finish","id":"e5","by":"claude-A","at":"2026-12-01T11:00:00Z","round":1,"changed":"x"}"#,
            ),
            (&asking, &ask("e2", "2026-12-01T10:00:00Z")),
            (&answered, &ask("e2", "2026-12-01T10:30:00Z")),
            (&answered, answer),
        ]);
        let turn = your_turn(&p, &c, &l);
        assert_eq!(
            row_ids(&p, &turn),
            vec![
                (p.label(&proposed), "proposed"),
                (p.label(&asking), "question"),
                (p.label(&in_review), "review"),
            ],
            "the longest waiting first: 09:00 the plan, 10:00 the question, 11:00 the finish; an answered question is no row ({turn:?})"
        );
        assert_eq!(turn[1].text.as_deref(), Some("cancel it, or keep it open?"));
        assert_eq!(turn[1].options, vec!["cancel", "keep"]);
        assert_eq!(turn[1].pick, Some(1));
    }

    #[test]
    fn a_pick_that_waits_for_you_and_a_reopened_answer_leave_the_question_open() {
        let mut r = Rows::new();
        let top = r.top("Minicart");
        let whole = r.group(&top, "Likes");
        let leaf = r.leaf(
            &whole,
            "doing",
            &[T::changes("blog/feed.py::rank_posts", "rank by likes")],
        );
        let p = r.plan();
        let code = ListCode::parse("blog/feed.py::rank_posts");
        let c = compute(&p, &code);
        let ask = r#"{"type":"ask","id":"e1","by":"claude-A","at":"2026-12-01T10:00:00Z","text":"which?","options":["a","b"],"pick":1,"why":"x","kind":"question"}"#;
        let proposed = r#"{"type":"answer","id":"e2","by":"claude-A","at":"2026-12-01T10:01:00Z","q":{"on":"e1"},"pick":1,"why":"x","state":"proposed"}"#;
        let l = logs(&[(&leaf, ask), (&leaf, proposed)]);
        assert_eq!(row_ids(&p, &your_turn(&p, &c, &l)).len(), 1);
        let reopened = r#"{"type":"answer","id":"e3","by":"you","at":"2026-12-01T10:02:00Z","q":{"on":"e1"},"pick":2,"why":"x","state":"answered"}"#;
        let again = r#"{"type":"answer","id":"e4","by":"you","at":"2026-12-01T10:03:00Z","q":{"on":"e1"},"why":"no","state":"reopened"}"#;
        let l = logs(&[(&leaf, ask), (&leaf, reopened)]);
        assert!(your_turn(&p, &c, &l).is_empty(), "answered");
        let l = logs(&[(&leaf, ask), (&leaf, reopened), (&leaf, again)]);
        assert_eq!(your_turn(&p, &c, &l).len(), 1, "reopened");
    }

    #[test]
    fn a_plan_with_nothing_waiting_has_no_rows() {
        let mut r = Rows::new();
        let top = r.top("Minicart");
        let whole = r.group(&top, "Likes");
        r.leaf(
            &whole,
            "todo",
            &[T::changes("blog/feed.py::rank_posts", "rank by likes")],
        );
        let p = r.plan();
        let code = ListCode::parse("blog/feed.py::rank_posts");
        let c = compute(&p, &code);
        assert!(your_turn(&p, &c, &BTreeMap::new()).is_empty());
    }

    #[test]
    fn a_ready_task_assigned_to_you_is_a_row_a_question_when_it_has_options_and_the_research_that_is_not_yours_is_none()
     {
        let mut r = Rows::new();
        let top = r.top("Minicart");
        let whole = r.group(&top, "Likes");
        // by hand: `no-code`, assigned to you; a question: the same with options; research: `no-code`, assigned to nobody
        let by_hand = r.raw(
            Some(&whole),
            None,
            "title = \"try it on a real blog\"\nno-code = true\nassigned = \"you\"\nstate = \"todo\"\n",
            &[],
        );
        let own = r.raw(
            Some(&whole),
            None,
            "title = \"may a user like their own post?\"\nno-code = true\nassigned = \"you\"\nstate = \"todo\"\noptions = [\"yes\", \"no\"]\n",
            &[],
        );
        r.raw(
            Some(&whole),
            None,
            "title = \"how does the feed rank today?\"\nno-code = true\nstate = \"todo\"\n",
            &[],
        );
        // a leaf that writes code, under a task assigned to you: assigned from above, three levels down
        let part = r.raw(
            Some(&whole),
            None,
            "title = \"the store\"\nassigned = \"you\"\n",
            &[],
        );
        let coded = r.leaf(
            &part,
            "todo",
            &[T::changes("blog/feed.py::rank_posts", "rank by likes")],
        );
        // one that is not ready: it waits for the question
        let waiting = r.leaf(
            &part,
            "todo",
            &[T::changes("blog/text.py::clean_text", "strip the tags")],
        );
        r.needs(&waiting, &own);
        // assigned to an agent: not yours
        let theirs = r.raw(
            Some(&whole),
            None,
            "title = \"write the docs\"\nno-code = true\nassigned = \"claude\"\nstate = \"todo\"\n",
            &[],
        );
        let p = r.plan();
        let code = ListCode::parse("blog/feed.py::rank_posts\nblog/text.py::clean_text");
        let c = compute(&p, &code);
        let turn = your_turn(&p, &c, &BTreeMap::new());
        let rows = row_ids(&p, &turn);
        assert!(rows.contains(&(p.label(&by_hand), "assigned")), "{rows:?}");
        assert!(rows.contains(&(p.label(&own), "question")), "{rows:?}");
        assert!(rows.contains(&(p.label(&coded), "assigned")), "{rows:?}");
        assert_eq!(
            rows.len(),
            3,
            "not the research, not the one for claude, not the one that waits: {rows:?}"
        );
        assert!(
            !rows
                .iter()
                .any(|(l, _)| *l == p.label(&theirs) || *l == p.label(&waiting))
        );
        let question = turn.iter().find(|row| row.task == own).unwrap();
        assert_eq!(question.options, vec!["yes", "no"]);
    }
}
