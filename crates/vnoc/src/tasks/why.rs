//! The check of one line: a task's description, and a read's why (`docs/29-tasks/model/01-task-and-touch.md` §3, `model/09` §2, `build/03` TK3,
//! `build/06` FR1).
//!
//! A **description** is one line, at most 120 characters ([`description`]). When it is a leaf's own and the leaf has a write, it must also say something:
//! after the role's words and the node's name are dropped, at least `description-min-words` words are left. A **read's why** is one line and is not held
//! to the count of words (*"an example to follow"* is a good reason), but it is required ([`check`]). A ripple's nodes keep the why they had until FR2:
//! [`check`] holds them to what a write's why was. Every reason is given at once.

use std::fmt;

use super::address::Address;
use super::task::Role;
use super::when::{self, Setting};

/// The longest a description may be.
pub const MAX_CHARS: usize = 120;

/// One thing wrong with a why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reason {
    /// there is none, or it is only white space
    Missing,
    /// a description that is written and empty: leave it out to have the one above
    Empty,
    /// it has a line break: a why is one line
    MoreThanOneLine,
    /// longer than [`MAX_CHARS`]
    TooLong { chars: usize },
    /// a leaf's own line that only repeats the role and the name: `left` words are left, `min` are needed
    SaysNothing { left: usize, min: usize },
}

/// Why a why is refused: every reason at once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhyProblem {
    pub reasons: Vec<Reason>,
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Reason::Missing => f.write_str("it is missing: say in one line why this task needs to look at the node"),
            Reason::Empty => f.write_str("it is empty: say in one line what this task does, or leave it out to have the one of the task above"),
            Reason::MoreThanOneLine => f.write_str("it has more than one line: it is one line"),
            Reason::TooLong { chars } => write!(f, "it is {chars} characters: at most {MAX_CHARS}"),
            Reason::SaysNothing { left, min } => write!(
                f,
                "it only repeats the role and the node's name: {left} word{} left after both are dropped, {min} are needed",
                if *left == 1 { "" } else { "s" }
            ),
        }
    }
}

impl fmt::Display for WhyProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reasons: Vec<String> = self.reasons.iter().map(|r| r.to_string()).collect();
        f.write_str(&reasons.join("; "))
    }
}

impl std::error::Error for WhyProblem {}

/// The words of a line: split at white space, with the marks of punctuation at both ends of each word taken off.
fn words(line: &str) -> Vec<String> {
    line.split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric() && c != '_' && c != '#')
                .to_lowercase()
        })
        .filter(|w| !w.is_empty())
        .collect()
}

/// The words that only say the role: its verb, in the forms a why uses.
fn role_words(role: Role) -> &'static [&'static str] {
    match role {
        Role::Creates => &["create", "creates", "created", "creating"],
        Role::Changes => &["change", "changes", "changed", "changing"],
        Role::Adds => &["add", "adds", "added", "adding"],
        Role::Removes => &["remove", "removes", "removed", "removing"],
        Role::Reads => &["read", "reads"],
        Role::About => &[],
    }
}

/// The ways the node's name is written: the whole name (`Post.body`), the last piece of it (`body`), and for a path its last part (`likes.py`).
fn name_words(address: &Address) -> Vec<String> {
    let mut out = Vec::new();
    match &address.name {
        Some(name) => {
            out.push(name.to_lowercase());
            if let Some(last) = name.rsplit('.').next() {
                out.push(last.to_lowercase());
            }
        }
        None => {
            if let Some(last) = address.path.as_str().rsplit('/').next() {
                out.push(last.to_lowercase());
            }
        }
    }
    out
}

/// The reasons a line is refused: one line; at most [`MAX_CHARS`] when `long` is asked; and, for a leaf's own line, a count of what it says beyond the
/// role's word and the node's name.
fn judge(text: &str, long: bool, count: Option<(Role, &Address)>) -> Vec<Reason> {
    let mut reasons = Vec::new();
    if text.contains(['\n', '\r']) {
        reasons.push(Reason::MoreThanOneLine);
    }
    if long {
        let chars = text.chars().count();
        if chars > MAX_CHARS {
            reasons.push(Reason::TooLong { chars });
        }
    }
    if let Some((role, address)) = count {
        let dropped: Vec<String> = role_words(role)
            .iter()
            .map(|w| w.to_string())
            .chain(name_words(address))
            .collect();
        let left = words(text)
            .into_iter()
            .filter(|w| !dropped.contains(w))
            .count();
        let min = when::answer(Setting::DescriptionMinWords).number();
        if left < min {
            reasons.push(Reason::SaysNothing { left, min });
        }
    }
    reasons
}

fn verdict(reasons: Vec<Reason>) -> Result<(), WhyProblem> {
    if reasons.is_empty() {
        Ok(())
    } else {
        Err(WhyProblem { reasons })
    }
}

/// Checks the why of one touch: a read's, or a ripple node's own. `why` is what the file has: `None` or empty is *missing*.
pub fn check(why: Option<&str>, role: Role, address: &Address) -> Result<(), WhyProblem> {
    let text = why.map(str::trim).unwrap_or("");
    if text.is_empty() {
        return Err(WhyProblem {
            reasons: vec![Reason::Missing],
        });
    }
    let write = role.is_write();
    verdict(judge(text, write, write.then_some((role, address))))
}

/// Checks the description of one task: one line of at most [`MAX_CHARS`] characters, for every task. `leaf_write` is the write of a leaf whose own
/// description this is: the count of words is kept for it (`model/01` §3). A parent's, and a leaf's with no write, are held to the line alone.
pub fn description(text: &str, leaf_write: Option<(Role, &Address)>) -> Result<(), WhyProblem> {
    let text = text.trim();
    if text.is_empty() {
        return Err(WhyProblem {
            reasons: vec![Reason::Empty],
        });
    }
    verdict(judge(text, true, leaf_write))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(text: &str) -> Address {
        Address::parse(text).unwrap()
    }

    fn reasons(why: Option<&str>, role: Role, node: &str) -> Vec<Reason> {
        match check(why, role, &a(node)) {
            Ok(()) => vec![],
            Err(p) => p.reasons,
        }
    }

    #[test]
    fn a_why_that_only_repeats_the_role_and_the_name_is_refused() {
        let node = "blog/feed.py::rank_posts";
        // (why, role, node, the reasons)
        let cases: Vec<(&str, Role, &str, Vec<Reason>)> = vec![
            (
                "changes rank_posts",
                Role::Changes,
                node,
                vec![Reason::SaysNothing { left: 0, min: 3 }],
            ),
            (
                "update function",
                Role::Changes,
                "blog/feed.py::checkout_order",
                vec![Reason::SaysNothing { left: 2, min: 3 }],
            ),
            (
                "changes the rank_posts function",
                Role::Changes,
                node,
                vec![Reason::SaysNothing { left: 2, min: 3 }],
            ),
            (
                "rank by likes, the newest first on a tie",
                Role::Changes,
                node,
                vec![],
            ),
            (
                "keeps `rank_posts` stable on a tie",
                Role::Changes,
                node,
                vec![],
            ),
            // a name written with its path or its class is dropped too
            (
                "Post.body is renamed",
                Role::Changes,
                "blog/models/post.py::Post.body",
                vec![Reason::SaysNothing { left: 2, min: 3 }],
            ),
            (
                "creates likes.py",
                Role::Creates,
                "blog/store/likes.py",
                vec![Reason::SaysNothing { left: 0, min: 3 }],
            ),
        ];
        for (why, role, node, want) in cases {
            assert_eq!(reasons(Some(why), role, node), want, "{why:?}");
        }
    }

    #[test]
    fn one_line_at_most_120_characters() {
        let node = "blog/feed.py::rank_posts";
        let long = "rank the posts by their number of likes and then by the time they were written and then by the name of the author, then by id";
        assert!(long.chars().count() > 120);
        assert_eq!(
            reasons(Some(long), Role::Changes, node),
            vec![Reason::TooLong {
                chars: long.chars().count()
            }]
        );
        let exactly = "x".repeat(MAX_CHARS - 14) + " one two three";
        assert_eq!(exactly.chars().count(), MAX_CHARS);
        assert_eq!(reasons(Some(&exactly), Role::Changes, node), vec![]);
        // 121 characters is one too many
        let over = format!("{exactly}z");
        assert_eq!(over.chars().count(), MAX_CHARS + 1);
        assert_eq!(
            reasons(Some(&over), Role::Changes, node),
            vec![Reason::TooLong {
                chars: MAX_CHARS + 1
            }]
        );
        assert_eq!(
            reasons(
                Some("rank by likes\nthen the newest first"),
                Role::Changes,
                node
            ),
            vec![Reason::MoreThanOneLine]
        );
    }

    #[test]
    fn every_reason_is_given_at_once() {
        let two_lines_and_nothing = "changes rank_posts\nand more";
        let r = reasons(
            Some(two_lines_and_nothing),
            Role::Changes,
            "blog/feed.py::rank_posts",
        );
        assert_eq!(
            r,
            vec![
                Reason::MoreThanOneLine,
                Reason::SaysNothing { left: 2, min: 3 }
            ]
        );
        let text = check(
            Some(two_lines_and_nothing),
            Role::Changes,
            &a("blog/feed.py::rank_posts"),
        )
        .unwrap_err()
        .to_string();
        assert!(
            text.contains("more than one line") && text.contains("only repeats"),
            "{text}"
        );
    }

    #[test]
    fn a_reads_why_is_required_and_is_not_held_to_the_count_of_words() {
        let node = "blog/models/base.py::Model";
        assert_eq!(reasons(Some("to follow"), Role::Reads, node), vec![]);
        assert_eq!(
            reasons(Some("an example to follow"), Role::Reads, node),
            vec![]
        );
        assert_eq!(reasons(None, Role::Reads, node), vec![Reason::Missing]);
        assert_eq!(
            reasons(Some("   "), Role::Reads, node),
            vec![Reason::Missing]
        );
        assert_eq!(
            reasons(Some("one\ntwo"), Role::Reads, node),
            vec![Reason::MoreThanOneLine]
        );
        // a read is not held to 120 characters either: it is one line
        let long = "a ".repeat(100);
        assert_eq!(reasons(Some(&long), Role::Reads, node), vec![]);
        // a write with none is missing too
        assert_eq!(reasons(None, Role::Changes, node), vec![Reason::Missing]);
    }
    fn described(text: &str, leaf_write: Option<(Role, &str)>) -> Vec<Reason> {
        let address = leaf_write.map(|(_, node)| a(node));
        match description(text, leaf_write.map(|(role, _)| role).zip(address.as_ref())) {
            Ok(()) => vec![],
            Err(p) => p.reasons,
        }
    }

    #[test]
    fn a_description_is_one_line_of_120_characters_for_every_task() {
        let long = "x ".repeat(61);
        assert_eq!(long.trim().chars().count(), 121);
        // a parent, or a leaf with no write: the line alone, no count of words
        assert_eq!(described(&long, None), vec![Reason::TooLong { chars: 121 }]);
        assert_eq!(described("a small blog", None), vec![]);
        assert_eq!(described("two\nlines", None), vec![Reason::MoreThanOneLine]);
        assert_eq!(described("  ", None), vec![Reason::Empty]);
    }

    #[test]
    fn the_count_of_words_holds_for_the_description_of_a_leaf_that_writes() {
        let write = Some((Role::Changes, "blog/store/likes.py::save_like"));
        assert_eq!(
            described("changes save_like", write),
            vec![Reason::SaysNothing { left: 0, min: 3 }]
        );
        assert_eq!(
            described("keep one like, a second from one user does nothing", write),
            vec![]
        );
        // the same words on a parent are fine: it has no node to repeat
        assert_eq!(described("changes save_like", None), vec![]);
    }
}
