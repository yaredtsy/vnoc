//! When a holder **last moved**, and whether a task is **quiet** (`docs/29-tasks/loop/3-agent/3-hooks.md` §2; `loop/5-build/2-l1.md` commit 8).
//!
//! An edit is a **beat**: `beats/<id>` of the task that is held, touched with no lock and no `rev`. It has no words; the time it was written is all it
//! says. A beat is only read beside a claim: one left from an earlier claim is older than the new claim's `since`, so it says nothing, and nothing
//! removes it.

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io;
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use super::act::tree_of;
use super::ghost_tree::is_dropped;
use super::id::TaskId;
use super::log::{Log, Record};
use super::plan::Plan;
use super::serve::waited_words;
use super::task::Stored;
use super::who::{YOU, wrote};
use crate::tours::time;

/// How long nothing is heard of a held task before it is said to be quiet. Built in until the settings table (TK12).
pub const QUIET: i64 = 10 * 60;

const FOLDER: &str = "beats";

/// The beat of a task that is held, at `now` (seconds since 1970). `dir` is a store that is there.
pub fn touch(dir: &Path, id: &TaskId, now: i64) -> io::Result<()> {
    let folder = dir.join(FOLDER);
    fs::create_dir_all(&folder)?;
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(folder.join(id.as_str()))?;
    file.set_modified(UNIX_EPOCH + Duration::from_secs(now.max(0) as u64))
}

/// Every beat of the store: a task's id and when it was last touched.
pub fn all(dir: &Path) -> BTreeMap<TaskId, i64> {
    let Ok(entries) = fs::read_dir(dir.join(FOLDER)) else {
        return BTreeMap::new();
    };
    entries
        .flatten()
        .filter_map(|e| {
            let id = TaskId::parse(e.file_name().to_str()?).ok()?;
            let at = e.metadata().ok()?.modified().ok()?;
            let secs = at.duration_since(UNIX_EPOCH).ok()?.as_secs();
            Some((id, secs as i64))
        })
        .collect()
}

/// When a holder last moved: the later of the claim's `since`, the last record it wrote on that task or under it, and the beat. **Every place that
/// says it asks here.** `on` is the task the claim is on; `logs` need only hold the tasks at and under it.
pub fn last_moved(
    plan: &Plan,
    logs: &BTreeMap<TaskId, Log>,
    beats: &BTreeMap<TaskId, i64>,
    on: &TaskId,
    who: &str,
) -> Option<String> {
    let since = plan
        .task(on)
        .and_then(|n| n.file.claim.as_ref())
        .and_then(|c| c.since.clone());
    let written = tree_of(plan, on)
        .iter()
        .filter_map(|t| logs.get(t))
        .flat_map(|log| &log.records)
        .filter_map(Record::head)
        .filter(|h| wrote(&h.by, who))
        .map(|h| h.at.clone())
        .max();
    let beat = beats.get(on).map(|at| time::format(*at));
    since.into_iter().chain(written).chain(beat).max()
}

/// The tasks with a claim that asks for work: the claimed task and who holds it. A claim on a task that is done or dropped holds nothing.
pub fn claimed(plan: &Plan) -> Vec<(TaskId, String)> {
    plan.depth_first()
        .into_iter()
        .filter(|id| plan.state(id) != Some(Stored::Done) && !is_dropped(plan, id))
        .filter_map(|id| {
            let who = plan.task(&id)?.file.claim.as_ref()?.who.clone();
            Some((id, who))
        })
        .collect()
}

/// The tasks that are quiet, each with its words (`quiet for 40 min`): a task an agent holds, and the leaves it has started under it, when nothing was
/// heard of it for [`QUIET`]. A leaf that is only reserved is never quiet, and neither is what you hold.
pub fn quiet(
    plan: &Plan,
    log_of: &dyn Fn(&TaskId) -> Log,
    beats: &BTreeMap<TaskId, i64>,
    now: i64,
) -> BTreeMap<TaskId, String> {
    let mut out = BTreeMap::new();
    for (on, who) in claimed(plan) {
        if who == YOU {
            continue;
        }
        let under = tree_of(plan, &on);
        let logs: BTreeMap<TaskId, Log> = under.iter().map(|t| (t.clone(), log_of(t))).collect();
        let Some(moved) =
            last_moved(plan, &logs, beats, &on, &who).and_then(|at| time::parse(&at))
        else {
            continue;
        };
        if now - moved < QUIET {
            continue;
        }
        let words = format!("quiet for {}", waited_words(moved, now));
        for task in under {
            let started = plan.children(&task).is_empty()
                && plan.state(&task) == Some(Stored::Doing)
                && plan.holder_of(&task).is_some_and(|(at, _)| at == on);
            if started {
                out.insert(task, words.clone());
            }
        }
        out.insert(on, words);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::testplan::{Rows, T};
    use super::*;

    fn at(text: &str) -> i64 {
        time::parse(text).unwrap()
    }

    fn claim(rows: &mut Rows, task: &TaskId, who: &str) {
        rows.also(task, &format!("[claim]\nwho = \"{who}\"\nsince = 2026-12-01T09:00:00Z"));
    }

    #[test]
    fn the_task_held_and_its_started_leaf_are_quiet_after_ten_minutes_and_a_reserved_leaf_never() {
        let mut rows = Rows::new();
        let top = rows.top("Blog");
        let likes = rows.group(&top, "Add likes");
        let started = rows.leaf(&likes, "doing", &[T::changes("a.py::a", "a")]);
        let reserved = rows.leaf(&likes, "todo", &[T::changes("a.py::b", "b")]);
        claim(&mut rows, &likes, "claude-A");
        let plan = rows.plan();
        let none = |_: &TaskId| Log::default();
        let beats = BTreeMap::new();
        assert!(quiet(&plan, &none, &beats, at("2026-12-01T09:09:59Z")).is_empty());
        let said = quiet(&plan, &none, &beats, at("2026-12-01T09:40:00Z"));
        assert_eq!(said.get(&likes).map(String::as_str), Some("quiet for 40 min"));
        assert_eq!(said.get(&started).map(String::as_str), Some("quiet for 40 min"));
        assert_eq!(said.len(), 2, "{said:?}");
        assert!(!said.contains_key(&reserved));
        // a beat is heard: of the task held, not of the leaf
        let beats = BTreeMap::from([(likes.clone(), at("2026-12-01T09:35:00Z"))]);
        assert!(quiet(&plan, &none, &beats, at("2026-12-01T09:40:00Z")).is_empty());
        // what you hold is never quiet
        let mut rows = Rows::new();
        let top = rows.top("Blog");
        let mine = rows.leaf(&top, "doing", &[T::changes("a.py::a", "a")]);
        claim(&mut rows, &mine, YOU);
        assert!(quiet(&rows.plan(), &none, &BTreeMap::new(), at("2026-12-02T09:00:00Z")).is_empty());
    }

    #[test]
    fn last_moved_is_the_latest_of_the_claim_the_holders_record_and_the_beat() {
        let mut rows = Rows::new();
        let top = rows.top("Blog");
        let leaf = rows.leaf(&top, "doing", &[T::changes("a.py::a", "a")]);
        claim(&mut rows, &leaf, "claude-A");
        let plan = rows.plan();
        let note = |by: &str, when: &str| {
            super::super::log::read(&format!(
                "{{\"type\":\"note\",\"id\":\"e1\",\"by\":\"{by}\",\"at\":\"{when}\",\"text\":\"x\"}}\n"
            ))
        };
        let moved = |logs: &BTreeMap<TaskId, Log>, beats: &BTreeMap<TaskId, i64>| {
            last_moved(&plan, logs, beats, &leaf, "claude-A").unwrap()
        };
        let none = BTreeMap::new();
        assert_eq!(moved(&BTreeMap::new(), &none), "2026-12-01T09:00:00Z");
        let theirs = BTreeMap::from([(leaf.clone(), note("you", "2026-12-01T09:30:00Z"))]);
        assert_eq!(moved(&theirs, &none), "2026-12-01T09:00:00Z", "another's record is no move");
        let own = BTreeMap::from([(leaf.clone(), note("claude-A", "2026-12-01T09:20:00Z"))]);
        assert_eq!(moved(&own, &none), "2026-12-01T09:20:00Z");
        let beats = BTreeMap::from([(leaf.clone(), at("2026-12-01T09:25:00Z"))]);
        assert_eq!(moved(&own, &beats), "2026-12-01T09:25:00Z");
        let older = BTreeMap::from([(leaf.clone(), at("2026-12-01T08:00:00Z"))]);
        assert_eq!(moved(&own, &older), "2026-12-01T09:20:00Z", "an earlier claim's beat says nothing");
    }
}
