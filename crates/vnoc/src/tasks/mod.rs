//! Tasks: a plan that knows which code it touches (`docs/29-tasks/`).
//!
//! This step (TK1, `docs/29-tasks/build/03-phase-1-files-and-commands.md`) holds the files' formats and the fold, and nothing that touches a disk:
//!
//! - [`id`]: a task's id, and making one.
//! - [`address`]: the address of a node, planned or real, and what kind it is.
//! - [`task`]: `task.toml` ⇄ [`task::TaskFile`], written with `toml_edit` so a key this version does not know, and a comment, are kept.
//! - [`log`]: the records of `log.jsonl` and `answers.jsonl`, one line each.
//! - [`plan`]: the fold of many `task.toml` into a tree: the places, the numbers, the problems.
//!
//! Nothing outside this folder knows these formats (`storage/02` §7, rule 6).

pub mod address;
pub mod id;
pub mod log;
pub mod plan;
pub mod task;
