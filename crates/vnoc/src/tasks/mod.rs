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
//! The second step (TK2) is the first that touches the disk:
//!
//! - [`place`]: where the store is, found by reading files only, from any worktree.
//! - [`store`]: reading it, writing it under one lock with `rev`, the trash.
//! - [`who`]: who a command is by, and each session's name.
//!
//! The third step (TK3) holds what is computed from them, with no disk:
//!
//! - [`code`]: whether a node exists, asked of a [`code::Code`] and nowhere else; [`code::IndexCode`] is the one file that touches the index.
//! - [`ghost_tree`]: the planned nodes laid over the code, built in memory and never stored.
//! - [`ghosts`]: the ghosts as entries a search, a tree and a structure can name (TK9), and what stands on the code (TK25a).
//! - [`compute`]: ghosts, needs, the order inside a task, ready and waiting, what a task waits for, a parent's state.
//! - [`why`]: the check of one line: a task's description, a read's why.
//! - [`told`]: what a task is told: the code's rules, the work's rules, skills, context.
//! - [`when`]: the settings, as the preset `balanced` answers them (a stub until TK12).
//!
//! The fourth step (TK4) reads:
//!
//! - [`brief`]: what `vnoc task show` prints, as data and as text.
//! - [`turn`]: *Your turn*, everything that waits for a person.
//! - [`path`]: the way from a task to another, or to the task that writes a node, and what is true at its end.
//!
//! The fifth step (TK5) writes:
//!
//! - [`plan_file`]: the plan file read ([`plan_file::parse`]), every rule asked of it at once ([`plan_file::check`], one function for every change to a
//!   task) and the change written; [`similar`] holds a `creates` against the code and the ghosts; [`edit`] is `add`, `edit`, `move`, `need`, `export`.
//! - [`who`] knows who a command is by (`storage/02` §6), and writes `names.toml` with the change, under the store's lock.
//!
//! The sixth step (TK6) is your verbs on a plan:
//!
//! - [`act`]: `approve`, `send-back`, `drop` and `delete` as a state machine with no disk, the arrows as data, and what each would write.
//!
//! The work verbs (`docs/29-tasks/loop/5-build/2-l1.md`):
//!
//! - [`work`]: what `next` and `take` give, and what `finish` and `hand-back` are about, with no disk.
//! - [`check_run`]: a task's check, run by the system's shell: the one process this folder starts.
//! - [`commits`]: the commit points, and what `finish` says of them. No commit is ever made here.
//!
//! The first screens (TK21) are asked for views, built from what the reads above build:
//!
//! - [`serve`]: the rows of the TASKS tree and the panel of one task, ready to draw; what the core keeps of them between two asks.
//!
//! The Tasks page's views are asked for what they draw: [`list`] is the List (focus, search, group, sort) and [`overview`] the Overview, where the project, or the
//! task in focus, stands; [`order`] is the Order, what comes after what, and the longest chain, [`backlog`] the Backlog, the ideas ranked and the plans above the line, and [`board`] the Board, where the work is (read only).
//!
//! Nothing outside this folder knows these formats (`storage/02` §7, rule 6).

pub mod act;
pub mod address;
pub mod backlog;
pub mod beat;
pub mod board;
pub mod brief;
pub mod check_run;
pub mod code;
pub mod commits;
pub mod compute;
pub mod day;
pub mod docs;
pub mod edit;
pub mod frame;
pub mod ghost_tree;
pub mod ghosts;
pub mod hook;
pub mod id;
pub mod kinds;
pub mod list;
pub mod log;
pub mod news;
pub mod onnode;
pub mod order;
pub mod overview;
pub mod parts;
pub mod path;
pub mod place;
pub mod plan;
pub mod plan_file;
pub mod sections;
pub mod serve;
pub mod sessions;
pub mod similar;
pub mod store;
pub mod task;
pub mod told;
pub mod turn;
pub mod when;
pub mod who;
pub mod why;
pub mod work;

#[cfg(test)]
mod testgit;
#[cfg(test)]
mod testplan;
