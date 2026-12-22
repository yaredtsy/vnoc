//! The plan file, on a list of addresses and their texts: no disk, no driver (`build/03` TK5). The rules of `agents/02` §4 and of `model/01` §3 and §4, one
//! test each, and the answer.

use std::collections::HashSet;

use super::*;
use crate::tasks::code::ListCode;
use crate::tasks::log;
use crate::tasks::plan::{Plan, fold};
use crate::tasks::task::{Children, Claim, Role, Stored, TaskFile};
use crate::tasks::testplan::{Rows, T};
use crate::tasks::who::{By, Env, by};

const AGENTS_02: &str = include_str!("../../../../../docs/29-tasks/agents/02-commands.md");

fn code() -> ListCode {
    ListCode::parse(
        "blog/feed.py::rank_posts | def rank_posts(posts): return sorted(posts, key=len)\n\
         blog/feed.py::build_feed | def build_feed(store): return rank_posts(store)\n\
         blog/text.py::clean_text | def clean_text(text): return text.strip()\n\
         blog/api/posts.py::create_post | def create_post(store, data): return clean_text(data['title'])\n\
         blog/api/posts.py::update_post | def update_post(store, data): return clean_text(data['title'])\n\
         blog/api/comments.py::create_comment | def create_comment(store, data): return clean_text(data['body'])\n\
         blog/api/app.py::create_app | def create_app(): return register(posts_router)\n\
         blog/models/post.py::Post | class Post: pass\n\
         blog/store/base.py::Store | class Store: pass\n\
         blog/other.py::count | def count(): return 1\n\
         tests/test_text.py::test_clean_text | def test_clean_text(): assert clean_text(' a ') == 'a'\n\
         tests/test_feed.py::test_rank_posts | def test_rank_posts(): assert rank_posts([]) == []\n\
         tests/test_feed.py",
    )
}

fn you() -> By {
    by(
        &Env {
            as_flag: Some("you".to_string()),
            ..Env::default()
        },
        "",
        &[],
    )
}

fn agent() -> By {
    by(
        &Env {
            program: Some("claude".to_string()),
            session: Some("s1".to_string()),
            ..Env::default()
        },
        "",
        &[],
    )
}

fn ctx<'a>(plan: &'a Plan, code: &'a ListCode, by: &'a By, intent: Intent) -> Ctx<'a> {
    Ctx {
        plan,
        code,
        notes: None,
        by,
        intent,
        taken: plan.depth_first().into_iter().collect::<HashSet<_>>(),
        bare: false,
        now: "2026-12-12T10:00:00Z".to_string(),
        old_plan: None,
    }
}

fn empty() -> Plan {
    fold(Vec::new())
}

/// A file checked as `by`, in an empty plan.
fn run_in(text: &str, plan: &Plan, by: &By, intent: Intent) -> Checked {
    let file = parse(text).unwrap_or_else(|r| panic!("{text}\n{r:?}"));
    check(&file, &ctx(plan, &code(), by, intent))
}

fn run(text: &str) -> Checked {
    run_in(text, &empty(), &you(), Intent::New)
}

/// Every reason, one line each: the task it is about, and the sentence.
fn reasons(c: &Checked) -> Vec<String> {
    c.refusals
        .iter()
        .map(|r| format!("{}: {}", r.task.clone().unwrap_or_default(), r.why))
        .collect()
}

fn refused_with(c: &Checked, word: &str) -> bool {
    c.refusals
        .iter()
        .any(|r| r.why.contains(word) || r.fix.contains(word))
}

fn accepted(c: &Checked) {
    assert!(c.refusals.is_empty(), "{:#?}", c.refusals);
}

const ONE_PLAN: &str = r#"
[[task]]
key         = "u"
title       = "Likes"
description = "people can like a post, and see how many likes it has"
"#;

/// A task with one leaf, `extra` being the keys of the leaf after its `under`.
fn one_leaf(extra: &str) -> String {
    format!("{ONE_PLAN}\n[[task]]\nkey = \"a\"\nunder = \"u\"\n{extra}\n")
}

// ------------------------------------------------------------------------------------------------------------------ the file

#[test]
fn the_example_of_the_plan_file_and_its_inline_spelling_give_the_same_tasks() {
    // the first fenced block of `agents/02` §4 is the example
    let section = AGENTS_02
        .split("## 4. The plan file")
        .nth(1)
        .expect("section 4");
    let block = section
        .split("```toml\n")
        .nth(1)
        .and_then(|b| b.split("\n```").next())
        .expect("the example");
    let file = parse(block).unwrap_or_else(|r| panic!("the example is refused: {r:?}"));
    assert_eq!(file.tasks.len(), 10, "{file:?}");
    assert_eq!(
        file.tasks[0].due.as_deref(),
        Some("2026-12-20"),
        "the unit's date"
    );
    assert_eq!(file.tasks[3].reads.len(), 1);
    // a side effect is a leaf: a list parent, and a leaf for each write under it, with no key of its own
    assert_eq!(file.tasks[5].kind.as_deref(), Some("list"));
    assert_eq!(file.tasks[6].under.as_deref(), Some("tests"));
    assert!(
        file.tasks[6].key.starts_with('#'),
        "{:?}",
        file.tasks[6].key
    );
    // the same tasks, spelled with every read inline
    let inline = block
        .replace(
            "[[task.reads]]\nnode = \"app/discounts.py::Discount\"\nwhy  = \"what a discount holds\"",
            "reads = [ { node = \"app/discounts.py::Discount\", why = \"what a discount holds\" } ]",
        )
        .replace(
            "[[task.reads]]\nnode = \"app/discounts.py::find_discount\"\nwhy  = \"to look the code up\"",
            "reads = [ { node = \"app/discounts.py::find_discount\", why = \"to look the code up\" } ]",
        );
    assert_ne!(inline, block, "the example was not rewritten inline");
    assert_eq!(parse(&inline).unwrap(), file);
}

#[test]
fn a_toml_syntax_error_is_one_refusal_with_its_line_and_reading_stops_there() {
    let text = "[[task]]\nkey = \"a\"\ntitle = = \"x\"\n\n[[task]]\nkey = \"b\"\nchnages = \"x\"\n";
    let refusals = parse(text).unwrap_err();
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    assert!(refusals[0].why.contains("line 3"), "{}", refusals[0].why);
}

#[test]
fn a_misspelled_key_is_refused_with_the_nearest_key_and_a_wrong_form_with_every_other_reason() {
    let refusals = parse("[[task]]\nkey = \"a\"\nchnages = \"x\"\ndescription = 3\n").unwrap_err();
    assert!(
        refusals
            .iter()
            .any(|r| r.why.contains("unknown key `chnages`") && r.fix.contains("`changes`")),
        "{refusals:?}"
    );
    assert!(
        refusals
            .iter()
            .any(|r| r.why.contains("`description` must be text")),
        "{refusals:?}"
    );
    // a key at the top of the file, and a key twice
    let refusals = parse("tasks = 1\n[[task]]\nkey = \"a\"\n[[task]]\nkey = \"a\"\n").unwrap_err();
    assert!(
        refusals
            .iter()
            .any(|r| r.why.contains("unknown key `tasks`") && r.fix.contains("`task`")),
        "{refusals:?}"
    );
    assert!(
        refusals.iter().any(|r| r.why.contains("`a` is used twice")),
        "{refusals:?}"
    );
}

#[test]
fn a_leaf_with_two_writes_is_refused_with_the_rule() {
    let refusals = parse(&one_leaf("creates = \"a.py::f\"\nchanges = \"b.py::g\"")).unwrap_err();
    assert!(
        refusals.iter().any(|r| r.fix.contains(
            "a leaf has one write: put each of the others in a leaf of its own, under a parent"
        )),
        "{refusals:?}"
    );
}

// ------------------------------------------------------------------------------------------------------------------ who, and what state

#[test]
fn a_plan_by_you_is_todo_by_an_agent_proposed_and_a_draft_is_a_draft() {
    let text = format!(
        "{ONE_PLAN}\n[[task]]\nkey = \"a\"\nunder = \"u\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\n\n[[task]]\nkey = \"d\"\nunder = \"u\"\ntitle = \"Later\"\n"
    );
    let mine = run_in(&text, &empty(), &you(), Intent::New);
    accepted(&mine);
    let states: Vec<Stored> = mine.new.iter().map(|n| n.file.state.unwrap()).collect();
    assert_eq!(states, vec![Stored::Todo, Stored::Todo, Stored::Draft]);
    let theirs = run_in(&text, &empty(), &agent(), Intent::New);
    let states: Vec<Stored> = theirs.new.iter().map(|n| n.file.state.unwrap()).collect();
    assert_eq!(
        states,
        vec![Stored::Proposed, Stored::Proposed, Stored::Draft]
    );
    // not known (no flag, no variable, no terminal) is treated as an agent
    let nobody = by(&Env::default(), "", &[]);
    let unknown = run_in(&text, &empty(), &nobody, Intent::New);
    assert_eq!(unknown.new[0].file.state, Some(Stored::Proposed));
    assert_eq!(
        unknown.new[0].file.by.as_deref(),
        Some("unknown"),
        "not known: `by: unknown`"
    );
}

#[test]
fn places_are_the_order_of_the_file_and_the_core_makes_no_task() {
    let text = format!(
        "{ONE_PLAN}\n{}",
        ["f1", "f2", "f3"]
            .iter()
            .map(|n| format!(
                "[[task]]\nkey = \"{n}\"\nunder = \"u\"\ncreates = \"blog/new.py::{n}\"\nnode-kind = \"function\"\ndescription = \"one more thing that the new module keeps for {n}\"\n"
            ))
            .collect::<String>()
    );
    let c = run(&text);
    accepted(&c);
    // the top and the three leaves the file names: no leaf for `blog/new.py`
    let places: Vec<(Option<f64>, String)> = c
        .new
        .iter()
        .map(|n| (n.file.place, n.file.title.clone()))
        .collect();
    assert_eq!(
        places.iter().map(|(p, _)| *p).collect::<Vec<_>>(),
        vec![Some(1.0), Some(1.0), Some(2.0), Some(3.0)]
    );
    assert!(
        c.new
            .iter()
            .all(|n| n.file.title != "new folders and files")
    );
}

// ------------------------------------------------------------------------------------------------------------------ one leaf

#[test]
fn creates_on_an_address_that_exists_is_refused_with_changes_or_reads() {
    let c = run(&one_leaf(
        "creates = \"blog/text.py::clean_text\"\nnode-kind = \"function\"\ndescription = \"clean the text a second time, quietly\"",
    ));
    assert!(
        refused_with(&c, "use `changes` to change it, or `reads` to read it"),
        "{:?}",
        reasons(&c)
    );
}

#[test]
fn a_description_that_says_nothing_is_refused_with_the_rule_and_one_that_is_left_out_is_the_one_above()
 {
    // a leaf's own description that only repeats its role and its node (FR1: `description-min-words`)
    let c = run(&one_leaf(
        "changes = \"blog/feed.py::rank_posts\"\ndescription = \"changes rank_posts\"",
    ));
    assert!(
        refused_with(&c, "only repeats the role and the node's name"),
        "{:?}",
        reasons(&c)
    );
    assert!(refused_with(&c, "the description"), "{:?}", reasons(&c));
    // one that says something is accepted
    accepted(&run(&one_leaf(
        "changes = \"blog/feed.py::rank_posts\"\ndescription = \"changes rank_posts: the newest first on a tie\"",
    )));
    // none: the leaf has the one of the task above it, and nothing is refused
    accepted(&run(&one_leaf("changes = \"blog/feed.py::rank_posts\"")));
}

#[test]
fn a_description_is_one_line_of_at_most_120_characters_on_any_task() {
    let long = "x ".repeat(61);
    let c = run(&one_leaf(&format!(
        "changes = \"blog/feed.py::rank_posts\"\ndescription = \"{}\"",
        long.trim()
    )));
    assert!(
        refused_with(&c, "121 characters: at most 120"),
        "{:?}",
        reasons(&c)
    );
    // a parent is held to the line too, though not to the count of words
    let c = run(&format!(
        "{ONE_PLAN}\n[[task]]\nkey = \"p\"\nunder = \"u\"\ntitle = \"Part\"\ndescription = \"{}\"\n",
        long.trim()
    ));
    assert!(refused_with(&c, "at most 120"), "{:?}", reasons(&c));
    let c = run(&format!(
        "{ONE_PLAN}\n[[task]]\nkey = \"p\"\nunder = \"u\"\ntitle = \"Part\"\ndescription = \"changes it\"\n"
    ));
    accepted(&c);
    let c = run(&format!(
        "{ONE_PLAN}\n[[task]]\nkey = \"p\"\nunder = \"u\"\ntitle = \"Part\"\ndescription = \"  \"\n"
    ));
    assert!(refused_with(&c, "it is empty"), "{:?}", reasons(&c));
}

#[test]
fn a_why_on_a_task_is_an_unknown_key_and_a_read_keeps_its_why() {
    // on a task `why` is a key like any other that is not known: refused as one, and no word of what it was
    for body in [
        "changes = \"blog/feed.py::rank_posts\"\nwhy = \"rank by the count of likes\"",
        "title = \"Part\"\nwhy = \"a part\"",
    ] {
        let refusals = parse(&one_leaf(body)).unwrap_err();
        let said: Vec<String> = refusals
            .iter()
            .map(|r| format!("{} | {}", r.why, r.fix))
            .collect();
        assert!(
            refusals
                .iter()
                .any(|r| r.why.contains("unknown key `why` in a task")),
            "{said:?}"
        );
        assert!(
            said.iter()
                .all(|t| !t.contains("a write has no why") && !t.contains("say it as")),
            "{said:?}"
        );
    }
    // a read has one, and needs it
    accepted(&run(&one_leaf(
        "changes = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\nreads = [ { node = \"blog/text.py::clean_text\", why = \"to see what it strips\" } ]",
    )));
    let c = run(&one_leaf(
        "changes = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\nreads = [ { node = \"blog/text.py::clean_text\" } ]",
    ));
    assert!(refused_with(&c, "it is missing"), "{:?}", reasons(&c));
}

#[test]
fn a_top_task_with_no_description_is_refused_and_one_with_its_own_is_not() {
    // nothing is above a top to give it one (rule S9)
    let c = run("[[task]]\nkey = \"u\"\ntitle = \"Likes\"\n");
    assert!(refused_with(&c, "no description"), "{:?}", reasons(&c));
    assert!(
        refused_with(&c, "`description = "),
        "the fix names the key: {:?}",
        c.refusals
    );
    accepted(&run(
        "[[task]]\nkey = \"u\"\ntitle = \"Likes\"\ndescription = \"people can like a post\"\n",
    ));
    // a leaf that is the top of its plan has its own too
    let c = run("[[task]]\nkey = \"a\"\nchanges = \"blog/feed.py::rank_posts\"\n");
    assert!(refused_with(&c, "no description"), "{:?}", reasons(&c));
}

#[test]
fn a_leaf_with_children_is_refused() {
    let text = format!(
        "{ONE_PLAN}\n[[task]]\nkey = \"p\"\nunder = \"u\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\n\n[[task]]\nkey = \"c\"\nunder = \"p\"\nchanges = \"blog/feed.py::build_feed\"\ndescription = \"feed the ranked posts to the page\"\n"
    );
    let c = run(&text);
    assert!(
        refused_with(&c, "has subtasks and a write"),
        "{:?}",
        reasons(&c)
    );
}

#[test]
fn a_node_that_is_not_there_is_refused_for_every_role_and_a_bare_repository_says_why() {
    for role in ["changes", "adds", "removes"] {
        let c = run(&one_leaf(&format!(
            "{role} = \"blog/nothing.py::nothing\"\ndescription = \"do something with the nothing that is there\""
        )));
        assert!(
            refused_with(&c, "is not in the code and no leaf creates it"),
            "{role}: {:?}",
            reasons(&c)
        );
        assert!(refused_with(&c, "New code is `creates`"), "{role}");
    }
    // a read says how to name the draft that will give it
    let c = run(&one_leaf(
        "changes = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\nreads = [ { node = \"blog/nothing.py::x\", why = \"to look at it\" } ]",
    ));
    assert!(
        refused_with(&c, "`from = \"<draft>\"`"),
        "{:?}",
        reasons(&c)
    );
    // in a bare repository there are no files to find a node in
    let plan = empty();
    let code = ListCode::new();
    let you = you();
    let mut cx = ctx(&plan, &code, &you, Intent::New);
    cx.bare = true;
    let file = parse(&one_leaf(
        "changes = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"",
    ))
    .unwrap();
    let c = check(&file, &cx);
    assert!(
        refused_with(&c, "there are no files here to find the node in"),
        "{:?}",
        reasons(&c)
    );
    // a plan of `creates` is accepted there
    let file = parse(&one_leaf("creates = \"blog/new.py::fresh\"\nnode-kind = \"function\"\ndescription = \"make the first thing the module keeps\"")).unwrap();
    accepted(&check(&file, &cx));
}

#[test]
fn a_creates_needs_a_kind_that_fits_its_address() {
    let c = run(&one_leaf(
        "creates = \"blog/new.py::f\"\ndescription = \"make the first thing the module keeps\"",
    ));
    assert!(refused_with(&c, "has no `node-kind`"), "{:?}", reasons(&c));
    let c = run(&one_leaf(
        "creates = \"blog/new.py::f\"\nnode-kind = \"file\"\ndescription = \"make the first thing the module keeps\"",
    ));
    assert!(refused_with(&c, "does not fit"), "{:?}", reasons(&c));
}

// ------------------------------------------------------------------------------------------------------------------ similar

#[test]
fn a_creates_on_the_name_of_something_else_is_refused_until_it_is_answered_and_the_line_is_kept() {
    let leaf = |ok: &str| {
        one_leaf(&format!(
            "creates = \"blog/new.py::count\"\nnode-kind = \"function\"\ndescription = \"count the posts that a user has liked\"\n{ok}"
        ))
    };
    let c = run(&leaf(""));
    assert!(
        refused_with(&c, "similar: `count` is also at blog/other.py::count"),
        "{:?}",
        reasons(&c)
    );
    assert!(
        c.refusals
            .iter()
            .any(|r| r.fix.contains("ok = { similar ="))
    );
    let c = run(&leaf(
        "ok = { similar = \"this one counts likes, the other counts rows\" }",
    ));
    accepted(&c);
    let task = c.new.iter().find(|n| n.file.write().is_some()).unwrap();
    assert_eq!(
        task.file.ok.get("similar"),
        Some("this one counts likes, the other counts rows")
    );
    assert!(c.answer.tasks.iter().any(|t| {
        t.similar
            .iter()
            .any(|s| s.contains("answered: this one counts likes"))
    }));
}

// ------------------------------------------------------------------------------------------------------------------ a side effect is a leaf

/// A task with a leaf that changes `clean_text`, and under a list one leaf for each of `callers`, each changing the node it names.
fn side_effects(callers: &[&str]) -> String {
    let mut text = one_leaf(
        "changes = \"blog/text.py::clean_text\"\ndescription = \"strip the text of every title and body\"\n",
    );
    text += "\n[[task]]\nkey = \"callers\"\nunder = \"u\"\ntitle = \"update all callers\"\ndescription = \"everyone who calls clean_text takes the new shape\"\nkind = \"list\"\n";
    for node in callers {
        text += &format!("\n[[task]]\nunder = \"callers\"\nchanges = \"{node}\"\n");
    }
    text
}

#[test]
fn a_list_of_callers_is_a_parent_with_a_leaf_for_each_and_no_key_for_a_leaf_nothing_hangs_under() {
    let c = run(&side_effects(&[
        "blog/api/posts.py::create_post",
        "blog/api/posts.py::update_post",
        "blog/api/comments.py::create_comment",
        "tests/test_text.py::test_clean_text",
    ]));
    accepted(&c);
    // the task, its leaf, the list, and the four callers: seven tasks, each caller a leaf with the list's description
    assert_eq!(c.new.len(), 7, "{:?}", c.new.len());
    let callers: Vec<&NewTask> = c
        .new
        .iter()
        .filter(|n| {
            n.file.has_write()
                && n.file.parent
                    == c.new
                        .iter()
                        .find(|m| m.key.as_deref() == Some("callers"))
                        .map(|m| m.id.clone())
        })
        .collect();
    assert_eq!(callers.len(), 4);
    assert!(
        callers.iter().all(|n| n.file.description.is_none()),
        "they say it once, on the list"
    );
}

#[test]
fn a_table_this_version_has_no_key_for_is_refused_like_any_unknown_key_with_no_word_of_what_it_was()
{
    // the word is put together here so that no source file spells a key that is gone
    let word = ["rip", "ple"].concat();
    let text = one_leaf(&format!(
        "changes = \"blog/text.py::clean_text\"\ndescription = \"strip the text of every title and body\"\n[task.{word}]\nmode = \"with\"\n"
    ));
    let refusals = parse(&text).unwrap_err();
    assert!(
        refusals
            .iter()
            .any(|r| r.why == format!("unknown key `{word}` in a task")),
        "{refusals:?}"
    );
    let said: Vec<String> = refusals
        .iter()
        .map(|r| format!("{} {}", r.why, r.fix))
        .collect();
    assert!(
        said.iter()
            .all(|t| !t.contains("no longer") && !t.contains("removed") && !t.contains("used to")),
        "{said:?}"
    );
}

#[test]
fn a_changed_node_is_said_to_be_named_in_so_many_others_and_how_many_of_them_the_plan_changes() {
    // create_post, update_post, create_comment and test_clean_text name `clean_text`: the node itself is not one of the others
    let c = run(&side_effects(&[
        "blog/api/posts.py::create_post",
        "blog/api/posts.py::update_post",
    ]));
    let n = c
        .answer
        .tasks
        .iter()
        .find_map(|t| t.named_in.clone())
        .unwrap();
    assert_eq!((n.others, n.changed), (4, 2));
    // none of them changed
    let c = run(&one_leaf(
        "changes = \"blog/text.py::clean_text\"\ndescription = \"strip the text of every title and body\"",
    ));
    let n = c
        .answer
        .tasks
        .iter()
        .find_map(|t| t.named_in.clone())
        .unwrap();
    assert_eq!((n.others, n.changed), (4, 0));
}

// ------------------------------------------------------------------------------------------------------------------ new folders and files

fn creates(key: &str, node: &str, kind: &str) -> String {
    format!(
        "[[task]]\nkey = \"{key}\"\nunder = \"u\"\ncreates = \"{node}\"\nnode-kind = \"{kind}\"\ndescription = \"the {key} that the new module keeps for the likes\"\n"
    )
}

#[test]
fn three_leaves_in_a_new_file_and_none_for_the_file_make_no_task_and_the_file_is_listed_with_them()
{
    let text = format!(
        "{ONE_PLAN}\n{}{}{}",
        creates("f1", "blog/likes.py::one", "function"),
        creates("f2", "blog/likes.py::two", "function"),
        creates("f3", "blog/likes.py::three", "function"),
    );
    let c = run(&text);
    accepted(&c);
    // the task and the three: the core adds nothing
    assert_eq!(c.new.len(), 4, "{:?}", c.answer.tasks);
    assert!(c.new.iter().all(|n| {
        n.file
            .write()
            .is_none_or(|w| w.node.to_string() != "blog/likes.py")
    }));
    // no leaf waits for a creation leaf: the file is implied, and the first of them makes it
    let first = c
        .answer
        .tasks
        .iter()
        .find(|t| t.line.contains("::one"))
        .unwrap();
    assert!(first.needs.is_empty(), "{:?}", first.needs);
    // the answer lists the file, with the three that write into it, and says it has no task of its own
    let file = c
        .answer
        .new_files
        .iter()
        .find(|n| n.address == "blog/likes.py")
        .expect("the file is listed");
    assert!(file.no_task);
    assert_eq!(file.made_by, None);
    assert_eq!(file.writers.len(), 3, "{file:?}");
    assert!(file.waiting.is_empty());
    // the same file with a leaf for it already: it has its task, and the three wait for it
    let with = format!(
        "{ONE_PLAN}\n{}{}{}",
        creates("file", "blog/likes.py", "file"),
        creates("f1", "blog/likes.py::one", "function"),
        creates("f2", "blog/likes.py::two", "function")
    );
    let c = run(&with);
    accepted(&c);
    assert_eq!(c.new.len(), 4);
    let file = c
        .answer
        .new_files
        .iter()
        .find(|n| n.address == "blog/likes.py")
        .unwrap();
    assert!(!file.no_task && file.writers.is_empty());
    assert_eq!(file.waiting.len(), 2, "{file:?}");
}

#[test]
fn a_new_file_and_a_new_folder_with_two_new_files_get_no_task_and_are_listed_with_their_writers() {
    let alone = format!(
        "{ONE_PLAN}\n{}",
        creates("f1", "blog/likes.py::one", "function")
    );
    let c = run(&alone);
    accepted(&c);
    assert_eq!(c.new.len(), 2, "the unit and the leaf");
    let file = &c.answer.new_files[0];
    assert_eq!(
        (file.address.as_str(), file.no_task),
        ("blog/likes.py", true)
    );
    assert_eq!(file.writers.len(), 1, "one writer is enough");
    // two new files in a new folder: the folder and each file are implied, and no task is made for any of them
    let text = format!(
        "{ONE_PLAN}\n{}{}",
        creates("f1", "blog/likes/a.py::one", "function"),
        creates("f2", "blog/likes/b.py::two", "function"),
    );
    let c = run(&text);
    accepted(&c);
    assert_eq!(c.new.len(), 3, "the unit and the two leaves");
    let listed: Vec<(String, usize, Vec<String>)> = c
        .answer
        .new_files
        .iter()
        .filter(|n| n.kind == "file" || n.kind == "folder")
        .map(|n| (n.address.clone(), n.depth, n.writers.clone()))
        .collect();
    assert_eq!(
        listed,
        vec![
            (
                "blog/likes".to_string(),
                0,
                vec!["1".to_string(), "2".to_string()]
            ),
            ("blog/likes/a.py".to_string(), 1, vec!["1".to_string()]),
            ("blog/likes/b.py".to_string(), 1, vec!["2".to_string()]),
        ]
    );
    assert!(
        c.answer
            .new_files
            .iter()
            .all(|n| n.no_task || n.made_by.is_some())
    );
}

// ------------------------------------------------------------------------------------------------------------------ removing

#[test]
fn a_removal_is_a_write_like_any_other_nothing_asks_what_still_uses_the_node() {
    // `clean_text` is named in `create_post`, which nothing here changes: no refusal, no line of the answer, no answered question
    let c = run(&one_leaf(
        "removes = \"blog/text.py::clean_text\"\ndescription = \"the text is cleaned by the store now\"\n",
    ));
    accepted(&c);
    assert!(
        c.answer.tasks.iter().all(|t| t.answered.is_empty()),
        "{:?}",
        c.answer.tasks
    );
    // the old name of that question is any other name: refused as an unknown one, with the list of the names there are and no word of what it was
    let old = format!("{}-{}", "still", "used");
    let refusals = parse(&format!(
        "{ONE_PLAN}\n[[task]]\nkey = \"a\"\nunder = \"u\"\nremoves = \"blog/text.py::clean_text\"\ndescription = \"the text is cleaned by the store now\"\nok = {{ {old} = \"a word in a comment\" }}\n"
    ))
    .expect_err("an unknown name");
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    assert_eq!(refusals[0].why, format!("`ok` has no answer called `{old}`"));
    assert_eq!(refusals[0].fix, "what a plan can answer in advance: similar · wide · single");
}

// ------------------------------------------------------------------------------------------------------------------ what is used, and drafts

/// A plan with a draft, and a task of another feature that reads two nodes from it.
fn with_draft() -> (Plan, TaskId, TaskId) {
    let mut rows = Rows::new();
    let top = rows.top("Miniblog");
    let search = rows.group(&top, "Search");
    let draft = rows.draft(&search, "Find posts");
    rows.also(&draft, "[[touch]]\nrole = \"about\"\nnode = \"blog/store/posts.py\"\n\n[[touch]]\nrole = \"about\"\nnode = \"blog/feed.py\"");
    let show = rows.group(&top, "Show");
    let reader = rows.leaf(
        &show,
        "todo",
        &[
            T::creates(
                "blog/api/results.py::show_results",
                "the page of results for a word",
            ),
            T::reads("blog/search.py::find", "to get the results for a word").from(&draft),
            T::reads("blog/search.py::mark", "to show the word in each result").from(&draft),
        ],
    );
    (rows.plan(), draft, reader)
}

#[test]
fn a_read_of_what_nothing_creates_is_refused_naming_the_drafts_and_a_from_that_is_a_draft_is_accepted()
 {
    let (plan, draft, _) = with_draft();
    let text = format!(
        "[[task]]\nkey = \"u\"\ntitle = \"U\"\ndescription = \"the unit of the test\"\n[[task]]\nkey = \"a\"\nunder = \"u\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\nreads = [ {{ node = \"blog/nothing.py::x\", why = \"to look at it\"{} }} ]\n",
        ""
    );
    let c = run_in(&text, &plan, &you(), Intent::New);
    assert!(
        refused_with(&c, &format!("({draft})")),
        "the refusal names the drafts: {:?}",
        c.refusals
    );
    let with = text.replace(
        "why = \"to look at it\"",
        &format!("why = \"to look at it\", from = \"{draft}\""),
    );
    accepted(&run_in(&with, &plan, &you(), Intent::New));
    // a `from` that is not a draft
    let (plan2, _, reader) = with_draft();
    let bad = text.replace(
        "why = \"to look at it\"",
        &format!("why = \"to look at it\", from = \"{reader}\""),
    );
    assert!(refused_with(
        &run_in(&bad, &plan2, &you(), Intent::New),
        "which is not a draft"
    ));
}

fn split(extra_on_draft: &str, leaves: &str, draft: &TaskId) -> String {
    format!(
        "[[task]]\nkey = \"{draft}\"\nplan = \"Find posts by a word.\"\n{extra_on_draft}\n{leaves}"
    )
}

const FIND: &str = "[[task]]\nkey = \"s1\"\ncreates = \"blog/search.py::find\"\nnode-kind = \"function\"\ndescription = \"the posts that have a word in their title\"\n";
const MARK: &str = "[[task]]\nkey = \"s2\"\ncreates = \"blog/search.py::mark\"\nnode-kind = \"function\"\ndescription = \"the word, marked in a line of text\"\n";

#[test]
fn a_split_must_answer_each_node_others_read_from_its_draft_and_each_one_unanswered_is_named() {
    let (plan, draft, _) = with_draft();
    let c = run_in(
        &split("", FIND, &draft),
        &plan,
        &you(),
        Intent::Under {
            draft: draft.clone(),
            replace: false,
        },
    );
    assert_eq!(c.refusals.len(), 1, "{:?}", reasons(&c));
    assert!(
        c.refusals[0]
            .why
            .contains("`blog/search.py::mark` is expected of this split and nothing answers it"),
        "{:?}",
        c.refusals
    );
    assert!(
        c.refusals[0].why.contains("show_results") || c.refusals[0].why.contains("read by"),
        "the reader is named: {:?}",
        c.refusals
    );
    // created as named: accepted
    let c = run_in(
        &split("", &format!("{FIND}{MARK}"), &draft),
        &plan,
        &you(),
        Intent::Under {
            draft: draft.clone(),
            replace: false,
        },
    );
    accepted(&c);
    // the draft is a task with subtasks now: its state follows who wrote it
    let re = c.rewritten.iter().find(|r| r.id == draft).unwrap();
    assert_eq!(re.file.state, Some(Stored::Todo));
    assert_eq!(re.texts, vec![("plan.md".to_string(), Some("Find posts by a word.".to_string()))]);
}

#[test]
fn gives_makes_the_reader_follow_and_not_given_makes_its_touch_gone_with_the_why() {
    let (plan, draft, reader) = with_draft();
    let gives = "gives = [ { expected = \"blog/search.py::mark\", node = \"blog/search.py::highlight\", why = \"named for what it does\" } ]";
    let leaves = format!(
        "{FIND}[[task]]\nkey = \"s3\"\ncreates = \"blog/search.py::highlight\"\nnode-kind = \"function\"\ndescription = \"the word, marked in a line of text\"\n"
    );
    let c = run_in(
        &split(gives, &leaves, &draft),
        &plan,
        &you(),
        Intent::Under {
            draft: draft.clone(),
            replace: false,
        },
    );
    accepted(&c);
    let re = c
        .rewritten
        .iter()
        .find(|r| r.id == reader)
        .expect("the reader is rewritten");
    let nodes: Vec<String> = re.file.touches.iter().map(|t| t.node.to_string()).collect();
    assert!(
        nodes.contains(&"blog/search.py::highlight".to_string()),
        "{nodes:?}"
    );
    assert!(!nodes.contains(&"blog/search.py::mark".to_string()));
    assert!(
        c.answer
            .expected
            .iter()
            .any(|e| e.contains("given as `blog/search.py::highlight`"))
    );
    // not given: the reader's touch is gone, with the why
    let not = "not-given = [ { expected = \"blog/search.py::mark\", why = \"the page marks the word itself\" } ]";
    let c = run_in(
        &split(not, FIND, &draft),
        &plan,
        &you(),
        Intent::Under {
            draft: draft.clone(),
            replace: false,
        },
    );
    accepted(&c);
    let re = c.rewritten.iter().find(|r| r.id == reader).unwrap();
    assert!(
        re.file
            .touches
            .iter()
            .all(|t| t.node.to_string() != "blog/search.py::mark"),
        "the read is deleted"
    );
    assert!(
        re.records.iter().any(|p| matches!(
            p,
            Pending::Touch(log::TouchHow::Removed, t)
                if t.node.to_string() == "blog/search.py::mark"
                    && t.why.as_deref() == Some("the page marks the word itself")
        )),
        "its `touch removed` record keeps the why"
    );
    // an answer for a node nobody reads from the draft is refused
    let stray = "not-given = [ { expected = \"blog/search.py::nothing\", why = \"never\" } ]";
    let c = run_in(
        &split(stray, &format!("{FIND}{MARK}"), &draft),
        &plan,
        &you(),
        Intent::Under {
            draft: draft.clone(),
            replace: false,
        },
    );
    assert!(
        refused_with(&c, "no task reads it from this draft"),
        "{:?}",
        reasons(&c)
    );
}

#[test]
fn a_split_against_its_scope_names_what_nothing_writes_and_what_is_outside_and_a_draft_with_no_scope_is_not_checked()
 {
    let (plan, draft, _) = with_draft();
    let both = format!("{FIND}{MARK}");
    let c = run_in(
        &split("", &both, &draft),
        &plan,
        &you(),
        Intent::Under {
            draft: draft.clone(),
            replace: false,
        },
    );
    accepted(&c);
    // the scope is `blog/store/posts.py` and `blog/feed.py`: both new leaves write in `blog/search.py`, and neither scope node is written
    assert!(
        c.answer.scope.iter().any(|s| s.contains(
            "`blog/store/posts.py` is in the scope of the draft and nothing under it writes it"
        )),
        "{:?}",
        c.answer.scope
    );
    assert!(
        c.answer.scope.iter().any(|s| s.contains("out-of-scope")),
        "{:?}",
        c.answer.scope
    );
    // one that writes one of the two: the other is named, and nothing is out of scope
    let inside = format!(
        "{both}[[task]]\nkey = \"s3\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank the found posts by their words\"\n"
    );
    let c = run_in(
        &split("", &inside, &draft),
        &plan,
        &you(),
        Intent::Under {
            draft: draft.clone(),
            replace: false,
        },
    );
    accepted(&c);
    assert!(
        c.answer
            .scope
            .iter()
            .any(|s| s.contains("blog/store/posts.py"))
    );
    assert!(
        !c.answer
            .scope
            .iter()
            .any(|s| s.contains("blog/feed.py` is in the scope"))
    );
    // no scope
    let mut rows = Rows::new();
    let top = rows.top("Miniblog");
    let bare = rows.draft(&top, "Find posts");
    let plan = rows.plan();
    let c = run_in(
        &split("", FIND, &bare),
        &plan,
        &you(),
        Intent::Under {
            draft: bare.clone(),
            replace: false,
        },
    );
    accepted(&c);
    assert!(
        c.answer
            .scope
            .iter()
            .any(|s| s == "not checked: this draft names no code"),
        "{:?}",
        c.answer.scope
    );
}

#[test]
fn a_draft_that_becomes_a_leaf_keeps_its_id_and_its_place_and_its_old_words_are_in_the_log() {
    let mut rows = Rows::new();
    let top = rows.top("Miniblog");
    let whole = rows.group(&top, "Likes");
    let _first = rows.leaf(
        &whole,
        "todo",
        &[T::changes(
            "blog/feed.py::rank_posts",
            "rank by the count of likes",
        )],
    );
    let draft = rows.draft(&whole, "Count them");
    let plan = rows.plan();
    let place = plan.task(&draft).unwrap().file.place;
    let text = format!(
        "[[task]]\nkey = \"{draft}\"\nplan = \"Count the likes of one post.\"\ncreates = \"blog/likes.py::tally\"\nnode-kind = \"function\"\ndescription = \"how many likes a post has, none is zero\"\n"
    );
    let file = parse(&text).unwrap();
    let (code, who) = (code(), you());
    let mut cx = ctx(
        &plan,
        &code,
        &who,
        Intent::Under {
            draft: draft.clone(),
            replace: false,
        },
    );
    cx.old_plan = Some("Count them somehow.".to_string());
    let c = check(&file, &cx);
    accepted(&c);
    let re = c.rewritten.iter().find(|r| r.id == draft).unwrap();
    assert_eq!(re.file.place, place);
    assert_eq!(re.file.state, Some(Stored::Todo));
    assert!(re.file.has_write());
    assert_eq!(re.texts, vec![("plan.md".to_string(), Some("Count the likes of one post.".to_string()))]);
    assert!(
        re.records
            .iter()
            .any(|r| matches!(r, Pending::Note(n) if n.contains("Count them somehow.")))
    );
    assert!(re.records.iter().any(|r| matches!(
        r,
        Pending::State {
            from: Stored::Draft,
            ..
        }
    )));
}

#[test]
fn the_difference_of_a_replace_is_exact_and_a_leaf_in_review_is_kept_or_refused() {
    let mut rows = Rows::new();
    let top = rows.top("Miniblog");
    let whole = rows.group(&top, "Likes");
    let a = rows.leaf(
        &whole,
        "proposed",
        &[T::changes(
            "blog/feed.py::rank_posts",
            "rank by the count of likes",
        )],
    );
    let _b = rows.leaf(
        &whole,
        "proposed",
        &[T::changes(
            "blog/feed.py::build_feed",
            "only the posts that are liked",
        )],
    );
    let plan = rows.plan();
    let text = format!(
        "[[task]]\nkey = \"u\"\nunder = \"{top}\"\ntitle = \"Likes\"\n\
         [[task]]\nkey = \"a\"\nunder = \"u\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank by how many likes a post has\"\n\
         [[task]]\nkey = \"c\"\nunder = \"u\"\nchanges = \"blog/text.py::clean_text\"\ndescription = \"strip the text of a like's note\"\n"
    );
    let _ = a;
    let c = run_in(&text, &plan, &agent(), Intent::Replace(whole.clone()));
    accepted(&c);
    let rows: Vec<(String, String)> = c
        .answer
        .difference
        .iter()
        .map(|d| (d.mark.clone(), d.node.clone()))
        .collect();
    assert_eq!(
        rows,
        vec![
            ("=".to_string(), "✎ blog/feed.py::rank_posts".to_string()),
            ("-".to_string(), "✎ blog/feed.py::build_feed".to_string()),
            ("+".to_string(), "✎ blog/text.py::clean_text".to_string()),
        ],
        "one why changed, one leaf gone, one added"
    );
    assert!(c.answer.difference[0].note.as_deref() == Some("the description changed"));
    let (old, trashed) = c.trash.clone().unwrap();
    assert_eq!(old, whole);
    assert!(trashed.contains(&whole) && trashed.len() == 3);
    // a task with anything approved is refused
    let mut rows = Rows::new();
    let top = rows.top("Miniblog");
    let whole = rows.group(&top, "Likes");
    rows.leaf(
        &whole,
        "todo",
        &[T::changes(
            "blog/feed.py::rank_posts",
            "rank by the count of likes",
        )],
    );
    let plan = rows.plan();
    let c = run_in(&text, &plan, &agent(), Intent::Replace(whole));
    assert!(
        refused_with(
            &c,
            "an approved plan is not swapped under an agent that works on it"
        ),
        "{:?}",
        reasons(&c)
    );
}

#[test]
fn a_second_split_that_drops_a_leaf_in_review_is_refused_for_that_leaf_and_keeps_the_ones_it_names()
{
    let mut rows = Rows::new();
    let top = rows.top("Miniblog");
    let whole = rows.group(&top, "Likes");
    let split = rows.group(&whole, "Count");
    let kept = rows.leaf(
        &split,
        "review",
        &[T::changes(
            "blog/feed.py::rank_posts",
            "rank by the count of likes",
        )],
    );
    let _gone = rows.leaf(
        &split,
        "todo",
        &[T::changes(
            "blog/feed.py::build_feed",
            "only the posts that are liked",
        )],
    );
    let plan = rows.plan();
    // the new split does not write the node in review
    let text = "[[task]]\nkey = \"x\"\nchanges = \"blog/text.py::clean_text\"\ndescription = \"strip the text of a like's note\"\n";
    let c = run_in(
        text,
        &plan,
        &you(),
        Intent::Under {
            draft: split.clone(),
            replace: true,
        },
    );
    assert!(
        refused_with(
            &c,
            "is review and the new split does not write its node `blog/feed.py::rank_posts`"
        ),
        "{:?}",
        reasons(&c)
    );
    // one that keeps it: the old leaf is kept, and is not made again
    let text = "[[task]]\nkey = \"x\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\n[[task]]\nkey = \"y\"\nchanges = \"blog/text.py::clean_text\"\ndescription = \"strip the text of a like's note\"\n";
    let c = run_in(
        text,
        &plan,
        &you(),
        Intent::Under {
            draft: split.clone(),
            replace: true,
        },
    );
    accepted(&c);
    assert_eq!(
        c.new.iter().filter(|n| n.file.has_write()).count(),
        1,
        "only the leaf that is new is made"
    );
    assert!(c.rewritten.iter().any(|r| r.id == kept));
    assert!(
        c.answer.difference.iter().any(|d| d.mark == "kept"),
        "{:?}",
        c.answer.difference
    );
}

// ------------------------------------------------------------------------------------------------------------------ the same plan twice

#[test]
fn the_same_plan_sent_twice_is_answered_already_and_a_file_changed_a_little_is_another_plan() {
    let text = format!(
        "{ONE_PLAN}\n{}",
        creates("f1", "blog/likes.py::one", "function")
    );
    let first = run_in(&text, &empty(), &agent(), Intent::New);
    accepted(&first);
    let files: Vec<(TaskId, TaskFile)> = first
        .new
        .iter()
        .map(|n| (n.id.clone(), n.file.clone()))
        .collect();
    let plan = fold(files);
    let again = run_in(&text, &plan, &agent(), Intent::New);
    let already = again.already.expect("already proposed");
    assert_eq!(already.tasks, 2);
    assert!(already.title.contains("Likes"));
    assert!(again.new.is_empty() && again.refusals.is_empty());
    // a why changed a little: another plan
    let other = text.replace(
        "the f1 that the new module keeps",
        "the f1 that a new module holds",
    );
    let changed = run_in(&other, &plan, &agent(), Intent::New);
    assert!(changed.already.is_none());
}

// ------------------------------------------------------------------------------------------------------------------ the check of every change

#[test]
fn the_one_check_serves_a_change_of_a_task_as_it_serves_a_plan() {
    let first = run(&one_leaf(
        "changes = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"",
    ));
    let plan = fold(
        first
            .new
            .iter()
            .map(|n| (n.id.clone(), n.file.clone()))
            .collect(),
    );
    let leaf = first.new.iter().find(|n| n.file.has_write()).unwrap();
    // a description that says nothing, through `edit`
    let c = crate::tasks::edit::edit(
        &ctx(&plan, &code(), &you(), Intent::New),
        &leaf.id,
        &crate::tasks::edit::EditSpec {
            description: Some("changes rank_posts".to_string()),
            ..Default::default()
        },
    );
    assert!(
        refused_with(&c, "only repeats the role and the node's name"),
        "{:?}",
        reasons(&c)
    );
    // a creation the leaf now makes is held against the code
    let mut file = leaf.file.clone();
    file.description = Some("clean the text a second time, quietly".to_string());
    file.touches[0] = crate::tasks::task::Touch::new(
        Role::Creates,
        crate::tasks::address::Address::parse("blog/text.py::clean_text").unwrap(),
    );
    file.touches[0].kind = Some(crate::tasks::address::Kind::Function);
    let c = check_changed(
        &ctx(&plan, &code(), &you(), Intent::New),
        vec![Rewritten {
            id: leaf.id.clone(),
            file,
            texts: Vec::new(),
            records: Vec::new(),
        }],
    );
    assert!(
        refused_with(&c, "use `changes` to change it"),
        "{:?}",
        reasons(&c)
    );
}

#[test]
fn a_needs_a_move_and_the_marks_of_a_task_by_hand_are_checked_too() {
    let first = run(&format!(
        "{ONE_PLAN}\n{}{}",
        creates("f1", "blog/likes.py::one", "function"),
        creates("f2", "blog/more.py::two", "function")
    ));
    let plan = fold(
        first
            .new
            .iter()
            .map(|n| (n.id.clone(), n.file.clone()))
            .collect(),
    );
    let leaves: Vec<&NewTask> = first.new.iter().filter(|n| n.file.has_write()).collect();
    let (a, b) = (&leaves[0].id, &leaves[1].id);
    // a need by hand, then the opposite one: a loop is refused with it named
    let with_need = crate::tasks::edit::need(
        &ctx(&plan, &code(), &you(), Intent::New),
        a,
        b,
        Some("legal must say yes first"),
        false,
    );
    accepted(&with_need);
    let mut files: Vec<(TaskId, TaskFile)> = first
        .new
        .iter()
        .map(|n| (n.id.clone(), n.file.clone()))
        .collect();
    files.iter_mut().find(|(i, _)| i == a).unwrap().1 = with_need.rewritten[0].file.clone();
    let plan2 = fold(files);
    let loop_ = crate::tasks::edit::need(
        &ctx(&plan2, &code(), &you(), Intent::New),
        b,
        a,
        Some("and the other way"),
        false,
    );
    assert!(
        refused_with(&loop_, "a loop of needs"),
        "{:?}",
        reasons(&loop_)
    );
    // no why, no need
    let none =
        crate::tasks::edit::need(&ctx(&plan, &code(), &you(), Intent::New), a, b, None, false);
    assert!(refused_with(&none, "says why"));
    // a task cannot go under what hangs on it
    let c = crate::tasks::edit::move_to(
        &ctx(&plan, &code(), &you(), Intent::New),
        &first.new[0].id,
        &crate::tasks::edit::MoveTo::Under(leaves[0].id.clone()),
    );
    assert!(
        refused_with(&c, "cannot go under itself"),
        "{:?}",
        reasons(&c)
    );
}

// ------------------------------------------------------------------------------------------------------------------ the rename of a ghost

#[test]
fn a_rename_by_you_is_made_at_once_and_the_readers_follow_and_by_an_agent_it_is_a_proposal_on_the_leaf()
 {
    let text = format!(
        "{ONE_PLAN}\n{}[[task]]\nkey = \"r\"\nunder = \"u\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\nreads = [ {{ node = \"blog/likes.py::tally\", why = \"how many likes a post has\" }} ]\n",
        creates("c", "blog/likes.py::tally", "function")
    );
    let first = run(&text);
    accepted(&first);
    let plan = fold(
        first
            .new
            .iter()
            .map(|n| (n.id.clone(), n.file.clone()))
            .collect(),
    );
    let giver = first
        .new
        .iter()
        .find(|n| n.file.write().is_some_and(|w| w.role == Role::Creates))
        .unwrap();
    let reader = first
        .new
        .iter()
        .find(|n| n.file.write().is_some_and(|w| w.role == Role::Changes))
        .unwrap();
    // the core wrote who gives what the reader reads
    assert_eq!(
        reader
            .file
            .touches
            .iter()
            .find(|t| t.role == Role::Reads)
            .unwrap()
            .from,
        Some(giver.id.clone())
    );
    let new = "blog/likes.py::like_count";
    let c = crate::tasks::edit::rename(
        &ctx(&plan, &code(), &you(), Intent::New),
        &giver.id,
        new,
        None,
    );
    accepted(&c);
    let giver_now = c.rewritten.iter().find(|r| r.id == giver.id).unwrap();
    assert_eq!(giver_now.file.write().unwrap().node.to_string(), new);
    let reader_now = c.rewritten.iter().find(|r| r.id == reader.id).unwrap();
    assert!(
        reader_now
            .file
            .touches
            .iter()
            .any(|t| t.node.to_string() == new)
    );
    assert!(reader_now.records.iter().any(|r| matches!(r, Pending::Note(n) if n == "since planned: `blog/likes.py::tally` is now `blog/likes.py::like_count`")));
    // by an agent whose name holds a task above it: a proposal, and nothing changes
    let whole = plan
        .parent(&giver.id)
        .cloned()
        .expect("a task above the giver");
    // the plan with a claim on one task, by the name the agent has
    let held_by_the_agent = |held: &TaskId| {
        fold(
            first
                .new
                .iter()
                .map(|n| {
                    let mut file = n.file.clone();
                    if n.id == *held {
                        file.claim = Some(Claim {
                            who: agent().name,
                            via: None,
                            since: None,
                        });
                    }
                    (n.id.clone(), file)
                })
                .collect(),
        )
    };
    for held in [&giver.id, &whole] {
        let held = held_by_the_agent(held);
        let c = crate::tasks::edit::rename(
            &ctx(&held, &code(), &agent(), Intent::New),
            &giver.id,
            new,
            Some("it counts, it does not fetch"),
        );
        accepted(&c);
        assert_eq!(c.rewritten.len(), 1, "only the giver, and only to say so");
        assert_eq!(
            c.rewritten[0].file.write().unwrap().node.to_string(),
            "blog/likes.py::tally",
            "no address changed"
        );
        assert!(
            matches!(&c.rewritten[0].records[0], Pending::Proposal { name, text, .. } if name == "renamed" && text == new)
        );
    }
    // on a leaf that its name does not hold, and under no task it holds: refused
    let other = held_by_the_agent(&reader.id);
    let c = crate::tasks::edit::rename(
        &ctx(&other, &code(), &agent(), Intent::New),
        &giver.id,
        new,
        None,
    );
    assert!(
        refused_with(&c, "is not under a task claude-A holds"),
        "{:?}",
        reasons(&c)
    );
    // a node that is built has no rename
    let c = crate::tasks::edit::rename(
        &ctx(&plan, &code(), &you(), Intent::New),
        &reader.id,
        new,
        None,
    );
    assert!(
        refused_with(&c, "only the node a leaf creates"),
        "{:?}",
        reasons(&c)
    );
}

// ------------------------------------------------------------------------------------------------------------------ export

#[test]
fn an_exported_plan_is_read_back_as_the_same_plan() {
    let text = format!(
        "{ONE_PLAN}\n{}[[task]]\nkey = \"r\"\nunder = \"u\"\nchanges = \"blog/text.py::clean_text\"\ndescription = \"strip the text of every title and body\"\nplan = \"Words.\"\n\n[[task]]\nkey = \"callers\"\nunder = \"u\"\ntitle = \"update all callers\"\ndescription = \"everyone who calls clean_text takes the new shape\"\nkind = \"list\"\n\n[[task]]\nunder = \"callers\"\nchanges = \"blog/api/posts.py::create_post\"\n",
        creates("c", "blog/likes.py::tally", "function")
    );
    let first = run(&text);
    accepted(&first);
    let plan = fold(
        first
            .new
            .iter()
            .map(|n| (n.id.clone(), n.file.clone()))
            .collect(),
    );
    let plans = first
        .new
        .iter()
        .filter_map(|n| n.texts.iter().find(|(name, _)| name == "plan.md").map(|(_, p)| (n.id.clone(), p.clone())))
        .collect();
    let out = crate::tasks::edit::export(&plan, None, &plans);
    let file = parse(&out).unwrap_or_else(|r| panic!("{out}\n{r:?}"));
    let again = run_in(&out, &empty(), &you(), Intent::New);
    accepted(&again);
    // the same tasks: the same titles, writes and whys, in the same order
    let shape = |c: &Checked| -> Vec<(String, Option<String>)> {
        c.new
            .iter()
            .map(|n| {
                (
                    format!(
                        "{}|{}",
                        n.file.title,
                        n.file.write().map_or(String::new(), |w| format!(
                            "{} {}",
                            w.role.as_str(),
                            w.node
                        ))
                    ),
                    n.file.description.clone(),
                )
            })
            .collect()
    };
    assert_eq!(shape(&again), shape(&first));
    assert_eq!(file.tasks.len(), first.new.len());
}

// ------------------------------------------------------------------------------------------------------------------ drafts, and a creation leaf that comes late

#[test]
fn a_unit_of_three_drafts_is_accepted_and_nothing_is_ready_and_a_split_leaves_the_other_two_alone()
{
    let text = format!(
        "{ONE_PLAN}\n{}",
        ["one", "two", "three"]
            .iter()
            .map(|k| format!("[[task]]\nkey = \"{k}\"\nunder = \"u\"\ntitle = \"The {k} part\"\nplan = \"What the {k} part is for.\"\n"))
            .collect::<String>()
    );
    let c = run_in(&text, &empty(), &agent(), Intent::New);
    accepted(&c);
    let states: Vec<Option<Stored>> = c.new.iter().map(|n| n.file.state).collect();
    assert_eq!(
        states,
        vec![
            Some(Stored::Proposed),
            Some(Stored::Draft),
            Some(Stored::Draft),
            Some(Stored::Draft)
        ]
    );
    let plan = fold(
        c.new
            .iter()
            .map(|n| (n.id.clone(), n.file.clone()))
            .collect(),
    );
    let code = code();
    let computed = crate::tasks::compute::compute(&plan, &code);
    assert!(
        plan.leaf_ids().iter().all(|l| !computed.is_ready(l)),
        "a draft is never ready"
    );
    // `--under` on one: its subtasks are proposed, and the other two are not written again
    let two = c
        .new
        .iter()
        .find(|n| n.file.title == "The two part")
        .unwrap()
        .id
        .clone();
    let split = format!("[[task]]\nkey = \"{two}\"\nplan = \"The two part, said now.\"\n{FIND}");
    let c = run_in(
        &split,
        &plan,
        &agent(),
        Intent::Under {
            draft: two.clone(),
            replace: false,
        },
    );
    accepted(&c);
    assert_eq!(c.new.iter().filter(|n| n.file.has_write()).count(), 1);
    assert!(c.new.iter().all(|n| n.file.state == Some(Stored::Proposed)));
    assert_eq!(
        c.rewritten.len(),
        1,
        "only the draft that was split is written again"
    );
    assert_eq!(c.rewritten[0].id, two);
    assert_eq!(c.rewritten[0].file.state, Some(Stored::Proposed));
}

#[test]
fn a_second_leaf_that_writes_in_a_new_file_later_makes_no_task_and_the_answer_lists_the_file_with_both()
 {
    // one leaf alone in a new file, not started: a second leaf in it, added later, adds the leaf it names and nothing else
    let first = run(&format!(
        "{ONE_PLAN}\n{}",
        creates("f1", "blog/likes.py::one", "function")
    ));
    accepted(&first);
    let plan = fold(
        first
            .new
            .iter()
            .map(|n| (n.id.clone(), n.file.clone()))
            .collect(),
    );
    let whole = first.new[0].id.clone();
    let second = format!(
        "[[task]]\nkey = \"f2\"\nunder = \"{whole}\"\ncreates = \"blog/likes.py::two\"\nnode-kind = \"function\"\ndescription = \"the second thing the module of likes keeps\"\n"
    );
    let c = run_in(&second, &plan, &you(), Intent::New);
    accepted(&c);
    assert_eq!(
        c.new.len(),
        1,
        "the leaf it names, and no step, no creation leaf"
    );
    let file = c
        .answer
        .new_files
        .iter()
        .find(|n| n.address == "blog/likes.py")
        .expect("the file is listed");
    assert_eq!((file.no_task, file.writers.len()), (true, 2), "{file:?}");
    // a branch that is a draft, split with two leaves in a new file: the same, under the branch
    let mut rows = Rows::new();
    let top = rows.top("Miniblog");
    let whole = rows.group(&top, "Search");
    let branch = rows.draft(&whole, "Find posts");
    let plan = rows.plan();
    let both = format!(
        "[[task]]\nkey = \"{branch}\"\nplan = \"Find posts by a word.\"\n{}{}",
        creates_bare("a", "blog/search.py::find"),
        creates_bare("b", "blog/search.py::mark")
    );
    let c = run_in(
        &both,
        &plan,
        &you(),
        Intent::Under {
            draft: branch.clone(),
            replace: false,
        },
    );
    accepted(&c);
    assert_eq!(c.new.len(), 2, "the two leaves the file names: {:?}", c.new);
    assert!(
        c.new
            .iter()
            .all(|n| n.file.parent.as_ref() == Some(&branch))
    );
}

fn creates_bare(key: &str, node: &str) -> String {
    format!(
        "[[task]]\nkey = \"{key}\"\ncreates = \"{node}\"\nnode-kind = \"function\"\ndescription = \"the {key} that the new module keeps for the search\"\n"
    )
}

// ------------------------------------------------------------------------------------------------------------------ a rename: the field, and its users

/// The rename of a field: a leaf for the class, and a list of `users` with a leaf for each.
fn rename(users: &[&str]) -> String {
    let mut text = one_leaf(
        "changes = \"blog/models/post.py::Post\"\ndescription = \"the field body becomes text, and excerpt reads it\"\n",
    );
    text += "\n[[task]]\nkey = \"users\"\nunder = \"u\"\ntitle = \"update every user of the field\"\ndescription = \"everything that reads or writes a post's body says text\"\nkind = \"list\"\n";
    for node in users {
        text += &format!("\n[[task]]\nunder = \"users\"\nchanges = \"{node}\"\n");
    }
    text
}

fn with_posts() -> ListCode {
    ListCode::parse(
        "blog/models/post.py::Post | class Post: self.body = body\n\
         blog/models/post.py::Post.excerpt | def excerpt(self): return self.body[:40]\n\
         blog/feed.py::rank_posts | def rank_posts(posts: list[Post]): return sorted(posts, key=lambda post: len(post.body))\n\
         blog/feed.py::build_feed | def build_feed(store) -> list[Post]: return [{'body': p.excerpt()} for p in rank(store)]\n\
         blog/api/posts.py::show_post | def show_post(store) -> Post: return {'body': post.body}\n\
         migrations/0002_posts.py::upgrade | def upgrade(schema): schema['post'] = ['id', 'body']\n\
         blog/other.py::nothing | def nothing(): return 1",
    )
}

fn run_with(text: &str, code: &ListCode) -> Checked {
    let file = parse(text).unwrap_or_else(|r| panic!("{text}\n{r:?}"));
    let plan = empty();
    let who = you();
    check(&file, &ctx(&plan, code, &who, Intent::New))
}

#[test]
fn a_rename_is_a_leaf_for_the_class_and_a_list_with_a_leaf_for_each_user_and_says_how_many_nodes_name_it()
 {
    let code = with_posts();
    let c = run_with(
        &rename(&["blog/feed.py::rank_posts", "blog/api/posts.py::show_post"]),
        &code,
    );
    accepted(&c);
    // the task, the class, the list and its two users
    assert_eq!(c.new.len(), 5);
    // every touch is on a leaf of its own
    assert!(
        c.new
            .iter()
            .all(|n| n.file.touches.iter().filter(|t| t.role.is_write()).count() <= 1)
    );
    let n = c
        .answer
        .tasks
        .iter()
        .find_map(|t| t.named_in.clone())
        .unwrap();
    // the nodes that name `Post`, but for the class and what is in it: rank_posts, build_feed and show_post; the plan changes two of them
    assert_eq!((n.others, n.changed), (3, 2));
    // a line, never a refusal: with no leaf for any user it is the same line
    let alone = run_with(&rename(&[]), &code);
    accepted(&alone);
    let n = alone
        .answer
        .tasks
        .iter()
        .find_map(|t| t.named_in.clone())
        .unwrap();
    assert_eq!((n.others, n.changed), (3, 0));
}

// ------------------------------------------------------------------------------------------------------------------ what a task allows (TK24a)

/// A plan of a task with a part, two leaves under it, and a leaf directly under the task.
fn plan_to_edit() -> (Plan, Vec<(String, TaskId)>) {
    let text = format!(
        "{ONE_PLAN}\n[[task]]\nkey = \"p\"\nunder = \"u\"\ntitle = \"Clean the text\"\n\n[[task]]\nkey = \"a\"\nunder = \"p\"\nchanges = \"blog/text.py::clean_text\"\ndescription = \"strip the text of every title and body\"\n\n[[task]]\nkey = \"b\"\nunder = \"p\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\n\n[[task]]\nkey = \"c\"\nunder = \"u\"\nchanges = \"blog/feed.py::build_feed\"\ndescription = \"feed the ranked posts to the page\"\n"
    );
    let first = run(&text);
    accepted(&first);
    let plan = fold(
        first
            .new
            .iter()
            .map(|n| (n.id.clone(), n.file.clone()))
            .collect(),
    );
    let named = first
        .new
        .iter()
        .map(|n| (n.key.clone().unwrap_or_default(), n.id.clone()))
        .collect();
    (plan, named)
}

#[test]
fn a_task_allows_an_edit_exactly_when_its_command_accepts_it() {
    use crate::tasks::edit::{AddSpec, EditSpec, MoveTo, add, allows, edit, move_to};
    let (plan, _) = plan_to_edit();
    let code = code();
    let you = you();
    let ctx = ctx(&plan, &code, &you, Intent::New);
    let mut seen = 0;
    for id in plan.depth_first() {
        let allowed = allows(&plan, &id);
        let label = plan.label(&id);
        let says = |what: &str, checked: &Checked| {
            assert_eq!(
                !checked.is_refused(),
                match what {
                    "add" => allowed.add,
                    "title" => allowed.title,
                    "description" => allowed.description,
                    "documents" => allowed.documents,
                    _ => allowed.moves,
                },
                "{label}: {what}: allows says {allowed:?}, the command says {:?}",
                reasons(checked)
            );
        };
        says(
            "add",
            &add(
                &ctx,
                &AddSpec {
                    title: "A part".to_string(),
                    under: Some(id.clone()),
                    ..AddSpec::default()
                },
            ),
        );
        says(
            "title",
            &edit(
                &ctx,
                &id,
                &EditSpec {
                    title: Some("A new title".to_string()),
                    ..EditSpec::default()
                },
            ),
        );
        says(
            "description",
            &edit(
                &ctx,
                &id,
                &EditSpec {
                    description: Some("strip the text of every title and body, again".to_string()),
                    ..EditSpec::default()
                },
            ),
        );
        // a why is the why of one touch: the edit is allowed when some touch of the task takes it
        let some_touch_takes_a_why = plan.touches(&id).iter().any(|t| {
            !edit(
                &ctx,
                &id,
                &EditSpec {
                    why: Some("what the node is needed for, again".to_string()),
                    touch: Some(t.node.to_string()),
                    ..EditSpec::default()
                },
            )
            .is_refused()
        });
        assert_eq!(
            some_touch_takes_a_why, allowed.why,
            "{label}: why: allows says {allowed:?}"
        );
        says(
            "documents",
            &edit(
                &ctx,
                &id,
                &EditSpec {
                    doc: Some(crate::tasks::edit::DocEdit {
                        name: "spec.md".to_string(),
                        text: Some("Words for the spec.\n".to_string()),
                        ..Default::default()
                    }),
                    ..EditSpec::default()
                },
            ),
        );
        // a move beside a sibling: the one it has, or none to try with a task that has none
        let siblings: Vec<TaskId> = match plan.parent(&id) {
            Some(p) => plan.children(p).to_vec(),
            None => plan.roots().to_vec(),
        };
        if let Some(sibling) = siblings.iter().find(|s| **s != id) {
            says("move", &move_to(&ctx, &id, &MoveTo::After(sibling.clone())));
        }
        seen += 1;
    }
    assert_eq!(seen, plan.depth_first().len());
}

#[test]
fn nothing_hangs_on_a_leaf() {
    use crate::tasks::edit::{AddSpec, MoveTo, add, allows, move_to};
    let (plan, named) = plan_to_edit();
    let id = |key: &str| named.iter().find(|(k, _)| k == key).unwrap().1.clone();
    let (part, leaf, other) = (id("p"), id("a"), id("c"));
    let (code, you) = (code(), you());
    let ctx = ctx(&plan, &code, &you, Intent::New);
    // what the screens are told
    assert!(
        allows(&plan, &part).add && allows(&plan, &part).description && !allows(&plan, &part).why
    );
    // a leaf that writes has a description to edit and no why: a write has none
    let a_leaf = allows(&plan, &leaf);
    assert!(!a_leaf.add && a_leaf.description && !a_leaf.why && a_leaf.moves);
    // and the commands say the same, with the rule, and write nothing
    let under_leaf = add(
        &ctx,
        &AddSpec {
            title: "child".to_string(),
            under: Some(leaf.clone()),
            ..AddSpec::default()
        },
    );
    assert!(
        refused_with(&under_leaf, "is a leaf") && under_leaf.new.is_empty(),
        "{:?}",
        reasons(&under_leaf)
    );
    let moved = move_to(&ctx, &other, &MoveTo::Under(leaf.clone()));
    assert!(refused_with(&moved, "is a leaf"), "{:?}", reasons(&moved));
    let before_leaf = move_to(&ctx, &other, &MoveTo::Before(leaf.clone()));
    accepted(&before_leaf);
}

// ------------------------------------------------------------------------------------------------------------------ due

#[test]
fn a_date_in_a_plan_file_is_written_on_its_task_and_one_that_is_not_a_day_is_refused() {
    let text = "[[task]]\nkey = \"u\"\ntitle = \"Likes\"\ndescription = \"people can like a post\"\ndue = \"2026-12-20\"\n\n[[task]]\nkey = \"a\"\nunder = \"u\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\ndue = \"2026-12-10\"\n";
    let c = run(text);
    accepted(&c);
    let whole = c.new.iter().find(|n| n.file.parent.is_none()).unwrap();
    let leaf = c.new.iter().find(|n| n.file.has_write()).unwrap();
    assert_eq!(whole.file.due.as_deref(), Some("2026-12-20"));
    assert_eq!(leaf.file.due.as_deref(), Some("2026-12-10"));
    assert!(
        whole.file.print().contains("due = \"2026-12-20\"\n"),
        "{}",
        whole.file.print()
    );
    // a TOML date with no quotes is a day too
    let bare = text.replace("due = \"2026-12-20\"", "due = 2026-12-20");
    assert_eq!(
        run(&bare)
            .new
            .iter()
            .find(|n| n.file.parent.is_none())
            .unwrap()
            .file
            .due
            .as_deref(),
        Some("2026-12-20")
    );
    // not a day: refused with the reason, in the file and in a plan made of it
    for bad in ["2026-13-01", "2026-02-30", "soon"] {
        let refusals = parse(&text.replace("2026-12-20", bad)).unwrap_err();
        assert_eq!(refusals.len(), 1, "{bad}: {refusals:?}");
        assert!(
            refusals[0]
                .why
                .contains(&format!("`due = \"{bad}\"` is not a day")),
            "{}",
            refusals[0].why
        );
        assert!(
            refusals[0].fix.contains("2026-12-20"),
            "{}",
            refusals[0].fix
        );
    }
    let refusals = parse("[[task]]\nkey = \"a\"\ndue = 20261220\n").unwrap_err();
    assert!(
        refusals
            .iter()
            .any(|r| r.why.contains("`due` must be text")),
        "{refusals:?}"
    );
    // a date is part of what a plan is: the same plan with another date is not "the same plan sent twice"
    let by_agent = run_in(text, &empty(), &agent(), Intent::New);
    let plan = fold(
        by_agent
            .new
            .iter()
            .map(|n| (n.id.clone(), n.file.clone()))
            .collect(),
    );
    let again = run_in(text, &plan, &agent(), Intent::New);
    assert!(
        again.already.is_some() && again.new.is_empty(),
        "the same plan"
    );
    let moved = run_in(
        &text.replace("2026-12-20", "2026-12-21"),
        &plan,
        &agent(),
        Intent::New,
    );
    assert!(moved.already.is_none(), "another date is another plan");
}

#[test]
fn edit_due_writes_the_date_and_its_note_and_none_takes_it_off_and_an_agent_is_refused() {
    let first = run(&one_leaf(
        "changes = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"",
    ));
    let plan = fold(
        first
            .new
            .iter()
            .map(|n| (n.id.clone(), n.file.clone()))
            .collect(),
    );
    let whole = first
        .new
        .iter()
        .find(|n| n.file.parent.is_none())
        .unwrap()
        .id
        .clone();
    let (code, you, agent) = (code(), you(), agent());
    let set = |ctx: &Ctx, text: &str| {
        crate::tasks::edit::edit(
            ctx,
            &whole,
            &crate::tasks::edit::EditSpec {
                due: Some(text.to_string()),
                ..crate::tasks::edit::EditSpec::default()
            },
        )
    };
    let c = set(&ctx(&plan, &code, &you, Intent::New), "2026-12-20");
    accepted(&c);
    assert_eq!(c.rewritten.len(), 1);
    assert_eq!(c.rewritten[0].file.due.as_deref(), Some("2026-12-20"));
    let notes: Vec<String> = c.rewritten[0]
        .records
        .iter()
        .filter_map(|r| match r {
            Pending::Note(text) => Some(text.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(notes, ["due was none, now 2026-12-20"]);
    // another date, then none
    let plan2 = fold(
        plan.depth_first()
            .into_iter()
            .map(|id| {
                let mut file = plan.task(&id).unwrap().file.clone();
                if id == whole {
                    file.due = Some("2026-12-20".to_string());
                }
                (id, file)
            })
            .collect(),
    );
    let c = set(&ctx(&plan2, &code, &you, Intent::New), "2027-01-05");
    assert!(
        matches!(&c.rewritten[0].records[0], Pending::Note(t) if t == "due was 2026-12-20, now 2027-01-05"),
        "{:?}",
        c.rewritten[0].records
    );
    let c = set(&ctx(&plan2, &code, &you, Intent::New), "none");
    accepted(&c);
    assert_eq!(c.rewritten[0].file.due, None);
    assert!(
        matches!(&c.rewritten[0].records[0], Pending::Note(t) if t == "due was 2026-12-20, now none")
    );
    // the same date again changes nothing, and writes no note
    let c = set(&ctx(&plan2, &code, &you, Intent::New), "2026-12-20");
    accepted(&c);
    assert!(
        c.rewritten.iter().all(|r| r.records.is_empty()),
        "{:?}",
        c.rewritten[0].records
    );
    // not a day: every reason, nothing written
    let c = set(&ctx(&plan, &code, &you, Intent::New), "2026-13-01");
    assert!(
        refused_with(&c, "is not a day") && c.rewritten.is_empty(),
        "{:?}",
        reasons(&c)
    );
    // an agent's is refused, and says whose a date is
    let c = set(&ctx(&plan, &code, &agent, Intent::New), "2026-12-20");
    assert!(
        refused_with(&c, "a date is yours") && c.rewritten.is_empty(),
        "{:?}",
        reasons(&c)
    );
}

// ------------------------------------------------------------------------------------------------------------------ edit --description, edit --why (FR1)

#[test]
fn edit_description_works_on_a_parent_and_on_a_leaf_and_an_empty_one_takes_it_away() {
    use crate::tasks::edit::{EditSpec, edit};
    let (plan, named) = plan_to_edit();
    let id = |key: &str| named.iter().find(|(k, _)| k == key).unwrap().1.clone();
    let (part, leaf) = (id("p"), id("b"));
    let (code, you) = (code(), you());
    let ctx = ctx(&plan, &code, &you, Intent::New);
    let said = |id: &TaskId, text: &str| {
        edit(
            &ctx,
            id,
            &EditSpec {
                description: Some(text.to_string()),
                ..EditSpec::default()
            },
        )
    };
    // a parent
    let c = said(&part, "the text is cleaned in one place");
    accepted(&c);
    let re = c.rewritten.iter().find(|r| r.id == part).unwrap();
    assert_eq!(
        re.file.description.as_deref(),
        Some("the text is cleaned in one place")
    );
    assert!(
        re.records
            .iter()
            .any(|r| matches!(r, Pending::Note(n) if n.starts_with("description was \"\", now"))),
        "the log says what it was and what it is now"
    );
    // a leaf
    let c = said(&leaf, "rank by the count of likes, then the newest first");
    accepted(&c);
    assert_eq!(
        c.rewritten[0].file.description.as_deref(),
        Some("rank by the count of likes, then the newest first")
    );
    // a line that says nothing is refused, as in a plan
    let c = said(&leaf, "changes rank_posts");
    assert!(
        refused_with(&c, "only repeats the role"),
        "{:?}",
        reasons(&c)
    );
    // an empty one takes it away: the leaf has the one above it
    let c = said(&leaf, "");
    accepted(&c);
    assert!(c.rewritten[0].file.description.is_none());
    // the top has nothing above it: it keeps its own
    let top = plan.roots()[0].clone();
    let c = said(&top, "");
    assert!(refused_with(&c, "no description"), "{:?}", reasons(&c));
}

#[test]
fn edit_why_needs_a_touch_and_that_touch_is_a_read() {
    use crate::tasks::edit::{EditSpec, edit};
    let first = run(&one_leaf(
        "changes = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\nreads = [ { node = \"blog/text.py::clean_text\", why = \"to see what it strips\" } ]",
    ));
    accepted(&first);
    let plan = fold(
        first
            .new
            .iter()
            .map(|n| (n.id.clone(), n.file.clone()))
            .collect(),
    );
    let leaf = first.new.iter().find(|n| n.file.has_write()).unwrap();
    let (code, you) = (code(), you());
    let ctx = ctx(&plan, &code, &you, Intent::New);
    let why = |touch: Option<&str>| {
        edit(
            &ctx,
            &leaf.id,
            &EditSpec {
                why: Some("what it strips from the text".to_string()),
                touch: touch.map(str::to_string),
                ..EditSpec::default()
            },
        )
    };
    // no touch: refused, with the command that works
    let c = why(None);
    assert!(
        refused_with(&c, "needs `--touch <node>`"),
        "{:?}",
        reasons(&c)
    );
    assert!(!refused_with(&c, "--description"), "{:?}", reasons(&c));
    // the write: refused as any touch with no why to edit, and nothing is said of a key that is gone
    let c = why(Some("blog/feed.py::rank_posts"));
    assert!(refused_with(&c, "is not a read"), "{:?}", reasons(&c));
    assert!(!refused_with(&c, "--description"), "{:?}", reasons(&c));
    assert!(!refused_with(&c, "a write has no why"), "{:?}", reasons(&c));
    // the read: changed
    let c = why(Some("blog/text.py::clean_text"));
    accepted(&c);
    let re = c.rewritten.iter().find(|r| r.id == leaf.id).unwrap();
    let read = re
        .file
        .touches
        .iter()
        .find(|t| t.role == Role::Reads)
        .unwrap();
    assert_eq!(read.why.as_deref(), Some("what it strips from the text"));
}

#[test]
fn a_stored_file_with_a_why_on_its_write_loads_with_no_problem() {
    use crate::tasks::task::TaskFile;
    let file = TaskFile::parse(
        "description = \"rank by the count of likes\"\nstate = \"todo\"\n\n[[touch]]\nrole = \"changes\"\nnode = \"blog/feed.py::rank_posts\"\nwhy = \"a why a write does not have\"\n\n[[touch]]\nrole = \"reads\"\nnode = \"blog/text.py::clean_text\"\nwhy = \"what it strips\"\n",
    )
    .unwrap();
    // nothing looks for it: the key is kept as any key of a touch is
    assert_eq!(file.problems, Vec::<String>::new());
    // the rest of the file loaded
    assert_eq!(file.touches.len(), 2);
    assert_eq!(
        file.description.as_deref(),
        Some("rank by the count of likes")
    );
}

// ------------------------------------------------------------------------------------------------------------------ no-code and assigned

/// The tasks of a checked file, folded: what `plan` would write.
fn folded(c: &Checked) -> Plan {
    fold(
        c.new
            .iter()
            .map(|n| (n.id.clone(), n.file.clone()))
            .collect(),
    )
}

/// The id of the task a key of the file was made into.
fn id_of_key(c: &Checked, key: &str) -> TaskId {
    c.new
        .iter()
        .find(|n| n.key.as_deref() == Some(key))
        .unwrap_or_else(|| panic!("no task with the key {key}"))
        .id
        .clone()
}

const WITH_NO_CODE: &str = r#"
[[task]]
key         = "top"
title       = "Likes"
description = "people can like a post, and see how many likes it has"
assigned    = "claude"

[[task]]
key         = "store"
under       = "top"
title       = "Store them"
description = "where a like is kept"

[[task]]
key         = "look"
under       = "top"
title       = "How does the feed rank today?"
description = "read the feed and say how it orders posts"
no-code     = true

[[task]]
key         = "own"
under       = "top"
title       = "May a user like their own post?"
description = "decide, before the route that writes a like"
no-code     = true
assigned    = "you"
options     = ["yes", "no"]

[[task]]
key         = "try"
under       = "top"
title       = "Try it on a real blog"
description = "use the feature by hand for a day"
no-code     = true
assigned    = "you"

[[task]]
key         = "idea"
under       = "top"
title       = "Notify the author of a like"
description = "the author hears of a like"

[[task]]
key         = "deep"
under       = "store"
title       = "In a table"
description = "a table of likes"

[[task]]
key         = "deeper"
under       = "deep"
title       = "The columns"
description = "who liked what"

[[task]]
under       = "deeper"
changes     = "blog/feed.py::rank_posts"
description = "rank by the count of likes"
"#;

#[test]
fn research_a_question_a_thing_done_by_hand_and_an_idea_are_read_and_an_idea_is_a_draft() {
    let c = run(WITH_NO_CODE);
    accepted(&c);
    let plan = folded(&c);
    let state = |key: &str| plan.state(&id_of_key(&c, key));
    assert_eq!(state("look"), Some(Stored::Todo), "research");
    assert_eq!(state("own"), Some(Stored::Todo), "a question");
    assert_eq!(state("try"), Some(Stored::Todo), "a thing done by hand");
    assert_eq!(state("idea"), Some(Stored::Draft), "no write, no `no-code`");
    let file = |key: &str| &plan.task(&id_of_key(&c, key)).unwrap().file;
    assert_eq!(file("look").no_code, Some(true));
    assert_eq!(file("look").assigned, None);
    assert_eq!(file("own").assigned.as_deref(), Some("you"));
    assert_eq!(file("own").options.as_ref().map(Vec::len), Some(2));
    assert_eq!(file("idea").no_code, None);
}

#[test]
fn assigned_from_the_top_reaches_a_leaf_three_levels_down_with_its_source() {
    let c = run(WITH_NO_CODE);
    accepted(&c);
    let plan = folded(&c);
    let leaf = plan
        .leaf_ids()
        .into_iter()
        .find(|l| plan.task(l).unwrap().file.has_write())
        .unwrap();
    assert_eq!(
        plan.path_to(&leaf).len(),
        5,
        "the top, store, deep, deeper, the leaf"
    );
    let held = crate::tasks::told::assigned(&plan, &leaf).unwrap();
    assert_eq!(held.value, "claude");
    assert_eq!(held.from, Some(id_of_key(&c, "top")));
    // a task with its own line is its own; research has none above it that says it is not
    let own = id_of_key(&c, "own");
    let held = crate::tasks::told::assigned(&plan, &own).unwrap();
    assert_eq!((held.value.as_str(), held.from), ("you", None));
    // the nearest wins: it is yours, and it is not the top's
    assert!(crate::tasks::told::is_yours(&plan, &own));
    assert!(!crate::tasks::told::is_yours(&plan, &leaf));
}

#[test]
fn options_without_no_code_is_refused_and_with_it_from_above_is_not() {
    let c = run(&one_leaf("options = [\"yes\", \"no\"]\n"));
    assert_eq!(
        reasons(&c),
        vec!["a: `options` on a task that is not `no-code`: only a task that writes no code is a question".to_string()]
    );
    assert_eq!(
        c.refusals[0].fix,
        "write `no-code = true` on it (or on a task above it)"
    );
    // `no-code` on a task above gives it
    let text = "[[task]]\nkey = \"u\"\ntitle = \"Likes\"\ndescription = \"people can like a post\"\nno-code = true\n\n[[task]]\nkey = \"q\"\nunder = \"u\"\ntitle = \"May a user like their own post?\"\noptions = [\"yes\", \"no\"]\n";
    accepted(&run(text));
    // one option is not a question
    let c = run(&one_leaf("no-code = true\noptions = [\"yes\"]\n"));
    assert!(
        refused_with(&c, "at least two options"),
        "{:?}",
        reasons(&c)
    );
}

#[test]
fn research_may_read_and_a_draft_may_not() {
    let read = "reads = [ { node = \"blog/feed.py::rank_posts\", why = \"to see how it orders posts\" } ]\n";
    // research: `no-code`, with `reads`
    let c = run(&one_leaf(&format!(
        "no-code = true\ndescription = \"read the feed and say how it orders posts\"\n{read}"
    )));
    accepted(&c);
    let plan = folded(&c);
    let id = id_of_key(&c, "a");
    assert_eq!(plan.state(&id), Some(Stored::Todo));
    let roles: Vec<_> = plan
        .task(&id)
        .unwrap()
        .file
        .touches
        .iter()
        .map(|t| (t.role, t.node.to_string()))
        .collect();
    assert_eq!(
        roles,
        vec![(Role::Reads, "blog/feed.py::rank_posts".to_string())]
    );
    // `no-code` from above gives it too
    let text = format!(
        "{ONE_PLAN}\n[[task]]\nkey = \"n\"\nunder = \"u\"\ntitle = \"Look\"\ndescription = \"look before building\"\nno-code = true\n\n[[task]]\nkey = \"a\"\nunder = \"n\"\ndescription = \"read the feed\"\n{read}"
    );
    accepted(&run(&text));
    // a draft: no write, no `no-code`: its scope is `about`
    let c = run(&one_leaf(&format!("description = \"an idea\"\n{read}")));
    assert!(
        refused_with(&c, "a draft has none, its scope is `about`"),
        "{:?}",
        reasons(&c)
    );
    assert!(
        c.refusals[0].fix.contains("no-code = true"),
        "{}",
        c.refusals[0].fix
    );
}

#[test]
fn a_write_under_a_no_code_task_is_refused_whether_the_line_is_its_own_or_from_above() {
    // its own
    let c = run(&one_leaf(
        "no-code = true\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\n",
    ));
    assert_eq!(
        reasons(&c),
        vec!["a: is `no-code` and has a write: a task that writes no code has no write (take the write out, or write `no-code = false`)".to_string()]
    );
    // from above
    let text = "[[task]]\nkey = \"u\"\ntitle = \"Likes\"\ndescription = \"people can like a post\"\nno-code = true\n\n[[task]]\nkey = \"m\"\nunder = \"u\"\ntitle = \"Rank\"\n\n[[task]]\nkey = \"a\"\nunder = \"m\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\n";
    let c = run(text);
    // a top has no number and no key here: it is named by its id
    let said = reasons(&c);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("a: has a write under "), "{said:?}");
    assert!(
        said[0].ends_with(", which is `no-code`: nothing under it writes code (put the task under another task, or write `no-code = false` on it)"),
        "{said:?}"
    );
    // `no-code = false` says this one writes
    let text = text.replace(
        "changes = \"blog/feed.py::rank_posts\"",
        "no-code = false\nchanges = \"blog/feed.py::rank_posts\"",
    );
    accepted(&run(&text));
}

#[test]
fn the_keys_a_task_once_had_are_unknown_keys_and_no_word_says_what_they_were() {
    let finding = ["clo", "ses"].concat();
    let (whole, step) = (["un", "it"].concat(), ["st", "ep"].concat());
    for (key, line) in [
        (whole.as_str(), format!("{whole} = true")),
        (step.as_str(), format!("{step} = true")),
        ("type", "type = \"no-code\"".to_string()),
        (finding.as_str(), format!("{finding} = \"agent\"")),
        (
            "run",
            "run = { agent = \"claude\", model = \"sonnet\" }".to_string(),
        ),
    ] {
        let refusals = parse(&one_leaf(&format!("{line}\n"))).unwrap_err();
        assert_eq!(
            refusals.iter().map(|r| r.why.as_str()).collect::<Vec<_>>(),
            vec![format!("unknown key `{key}` in a task")],
            "{key}"
        );
        // the fix is the one of any unknown key: the nearest known key, or the list of them. Never a word of what it was
        for r in &refusals {
            for gone in ["was", "removed", "no longer", "instead", "replaced"] {
                assert!(
                    !r.why.contains(gone) && !r.fix.contains(gone),
                    "{key}: {r:?}"
                );
            }
        }
    }
    // `[task.run]` as a table is the same
    let refusals = parse(&format!(
        "{ONE_PLAN}\n[[task]]\nkey = \"a\"\nunder = \"u\"\n\n[task.run]\nagent = \"claude\"\n"
    ))
    .unwrap_err();
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    assert_eq!(refusals[0].why, "unknown key `run` in a task");
}

// ------------------------------------------------------------------------------------------------------------------ documents

#[test]
fn rules_is_an_unknown_key_of_a_task_with_no_word_of_what_it_was() {
    let refusals = parse(&one_leaf("rules = \"stage files by path\"\n")).unwrap_err();
    assert_eq!(
        refusals.iter().map(|r| r.why.as_str()).collect::<Vec<_>>(),
        vec!["unknown key `rules` in a task"]
    );
    for r in &refusals {
        for gone in ["was", "removed", "no longer", "instead", "replaced", "rules.md"] {
            assert!(!r.why.contains(gone) && !r.fix.contains(gone), "{r:?}");
        }
    }
}

const WITH_DOCS: &str = r#"
[[task]]
key         = "u"
title       = "Likes"
description = "people can like a post, and see how many likes it has"
plan        = "The words of the top."

[[task.doc]]
name   = "conventions.md"
text   = "stage files by path\nnever touch snapshots by hand"
always = true

[[task.doc]]
name = "spec.md"
text = "the spec"

[[task.doc]]
name = "design.html"
text = "<p>the page</p>"
why  = "the layout"

[[task.doc]]
path   = "docs/payments/webhooks.md"
name   = "webhooks"
why    = "the events we must handle"
always = true

[[task.doc]]
url = "https://docs.example.com/api"

[[task]]
key     = "a"
under   = "u"
changes = "blog/feed.py::rank_posts"
description = "rank the posts that have the most likes first"
"#;

#[test]
fn a_task_doc_with_a_text_is_a_file_of_the_task_and_a_path_or_a_url_is_a_line_and_the_lines_say_only_what_they_need() {
    let c = run(WITH_DOCS);
    accepted(&c);
    let top = c.new.iter().find(|n| n.key.as_deref() == Some("u")).unwrap();
    // the files, in the order they are told: `plan` is plan.md, then each doc with a text
    assert_eq!(
        top.texts,
        vec![
            ("plan.md".to_string(), "The words of the top.".to_string()),
            ("conventions.md".to_string(), "stage files by path\nnever touch snapshots by hand".to_string()),
            ("spec.md".to_string(), "the spec".to_string()),
            ("design.html".to_string(), "<p>the page</p>".to_string()),
        ]
    );
    // a line for `always`, one for a file that is not `.md`, and the path and the url; none for `spec.md`
    type Line<'a> = (Option<&'a str>, Option<&'a str>, Option<&'a str>, bool);
    let lines: Vec<Line> = top
        .file
        .docs
        .iter()
        .map(|d| (d.file.as_deref(), d.path.as_deref(), d.url.as_deref(), d.always))
        .collect();
    assert_eq!(
        lines,
        vec![
            (Some("conventions.md"), None, None, true),
            (Some("design.html"), None, None, false),
            (None, Some("docs/payments/webhooks.md"), None, true),
            (None, None, Some("https://docs.example.com/api"), false),
        ]
    );
    assert_eq!(top.file.docs[2].name.as_deref(), Some("webhooks"));
    let leaf = c.new.iter().find(|n| n.key.as_deref() == Some("a")).unwrap();
    assert!(leaf.texts.is_empty() && leaf.file.docs.is_empty());
}

const WITH_PAGES: &str = r#"
[[task]]
key         = "u"
title       = "Likes"
description = "people can like a post, and see how many likes it has"

[[task.doc]]
name = "likes-flow.html"
text = "<p>the path of a like</p><script>document.title = 'x'</script>"

[[task.doc]]
name   = "map.html"
text   = "<p>the whole map</p>"
always = true

[[task.doc]]
path = "docs/flow/likes.html"
name = "the flow"

[[task.doc]]
name = "notes.md"
text = "a note"

[[task]]
key         = "a"
under       = "u"
changes     = "blog/feed.py::rank_posts"
description = "rank the posts that have the most likes first"
"#;

#[test]
fn a_task_doc_that_is_a_page_is_a_file_of_the_task_with_no_line_as_a_note_is_and_always_and_a_path_page_are_lines() {
    let c = run(WITH_PAGES);
    accepted(&c);
    let top = c.new.iter().find(|n| n.key.as_deref() == Some("u")).unwrap();
    assert_eq!(
        top.texts.iter().map(|(name, _)| name.as_str()).collect::<Vec<_>>(),
        ["likes-flow.html", "map.html", "notes.md"],
        "each page is a file of the task's folder"
    );
    assert!(top.texts[0].1.contains("<script>"), "the page is written as it is");
    // a line only for what a file needs said: `always` for `map.html`, and the path; none for `likes-flow.html` and none for the note
    let lines: Vec<(Option<&str>, Option<&str>, bool)> = top.file.docs.iter().map(|d| (d.file.as_deref(), d.path.as_deref(), d.always)).collect();
    assert_eq!(lines, vec![(Some("map.html"), None, true), (None, Some("docs/flow/likes.html"), false)]);
    // what the answer says each leaf is told: a page is not told in full, so it is no document of that list and no line of the forty (the leaf's only document above it is `map.html`, a page)
    assert!(c.answer.told.is_empty(), "{:?}", c.answer.told.iter().map(|t| (&t.documents, t.document_lines)).collect::<Vec<_>>());
}

#[test]
fn a_task_doc_that_is_two_things_none_or_a_file_with_no_name_or_a_folder_in_it_is_refused_with_the_form() {
    for (doc, said) in [
        ("[[task.doc]]\nwhy = \"x\"\n", "has a `text`, a `path` or a `url`"),
        ("[[task.doc]]\nname = \"a.md\"\ntext = \"x\"\npath = \"docs/a.md\"\n", "one of `text`, `path` and `url`, not two"),
        ("[[task.doc]]\ntext = \"x\"\n", "with a `text` has a `name`"),
        ("[[task.doc]]\nname = \"../a.md\"\ntext = \"x\"\n", "no folder in it"),
        ("[[task.doc]]\nname = \"task.toml\"\ntext = \"x\"\n", "the store keeps"),
        ("[[task.doc]]\nname = \"a.md\"\ntext = \"  \"\n", "is empty"),
        ("[[task.doc]]\nname = \"a.md\"\ntext = \"x\"\n[[task.doc]]\nname = \"a.md\"\ntext = \"y\"\n", "written twice"),
        ("plan = \"x\"\n[[task.doc]]\nname = \"plan.md\"\ntext = \"y\"\n", "written twice"),
        ("[[task.doc]]\nfile = \"a.md\"\n", "unknown key `file`"),
    ] {
        let text = format!("[[task]]\nkey = \"u\"\ntitle = \"Likes\"\ndescription = \"people can like a post, and see how many likes it has\"\n{doc}");
        let refusals = parse(&text).expect_err(doc);
        assert!(refusals.iter().any(|r| r.why.contains(said)), "{doc}: {refusals:?}");
    }
}

#[test]
fn an_edit_of_a_document_writes_it_marks_it_and_takes_it_away_and_an_agent_may_do_each_too() {
    use crate::tasks::edit::{DocEdit, EditSpec, edit};
    let c = run(WITH_DOCS);
    accepted(&c);
    let plan = folded(&c);
    let (code, you, agent) = (code(), you(), agent());
    let top = id_of_key(&c, "u");
    let leaf = id_of_key(&c, "a");
    let spec = |name: &str, text: Option<&str>, remove: bool, always: Option<bool>| EditSpec {
        doc: Some(DocEdit { name: name.to_string(), text: text.map(str::to_string), remove, always, at: None }),
        ..EditSpec::default()
    };
    let cx = ctx(&plan, &code, &you, Intent::New);
    // a file written: a `.md` file with nothing to say has no line
    let e = edit(&cx, &leaf, &spec("notes.md", Some("a note\n"), false, None));
    accepted(&e);
    assert_eq!(e.rewritten[0].texts, vec![("notes.md".to_string(), Some("a note\n".to_string()))]);
    assert!(e.rewritten[0].file.docs.is_empty());
    assert!(e.rewritten[0].records.iter().any(|r| matches!(r, Pending::Note(n) if n == "edited notes.md")));
    // `--always` writes the line; a name that is neither `.md` nor `.html` has one whatever
    let e = edit(&cx, &leaf, &spec("rules.md", Some("no globals"), false, Some(true)));
    accepted(&e);
    assert_eq!(e.rewritten[0].file.docs.len(), 1);
    assert_eq!((e.rewritten[0].file.docs[0].file.as_deref(), e.rewritten[0].file.docs[0].always), (Some("rules.md"), true));
    let e = edit(&cx, &leaf, &spec("scratch.txt", Some("x"), false, None));
    accepted(&e);
    assert_eq!(e.rewritten[0].file.docs[0].file.as_deref(), Some("scratch.txt"));
    // a page is written as a note is, and has no line either: an `.html` file of the folder is a document
    let e = edit(&cx, &leaf, &spec("page.html", Some("<p>x</p>"), false, None));
    accepted(&e);
    assert_eq!(e.rewritten[0].texts, vec![("page.html".to_string(), Some("<p>x</p>".to_string()))]);
    assert!(e.rewritten[0].file.docs.is_empty(), "{:?}", e.rewritten[0].file.docs);
    let e = edit(&cx, &leaf, &spec("page.html", Some("<p>x</p>"), false, Some(true)));
    accepted(&e);
    assert_eq!((e.rewritten[0].file.docs[0].file.as_deref(), e.rewritten[0].file.docs[0].always), (Some("page.html"), true), "always is the one line a page needs");
    // `--always false` takes the mark off, and the document stays where it was: its line is the place it has in the order, so it stays while a line comes after it
    let e = edit(&cx, &top, &spec("conventions.md", None, false, Some(false)));
    accepted(&e);
    let kept = e.rewritten[0].file.docs.iter().position(|d| d.file.as_deref() == Some("conventions.md")).expect("it is still first");
    assert_eq!((kept, e.rewritten[0].file.docs[kept].always), (0, false), "{:?}", e.rewritten[0].file.docs);
    // `--remove` takes the file and its line away
    let e = edit(&cx, &top, &spec("design.html", None, true, None));
    accepted(&e);
    assert_eq!(e.rewritten[0].texts, vec![("design.html".to_string(), None)]);
    assert!(e.rewritten[0].file.docs.iter().all(|d| d.file.as_deref() != Some("design.html")));
    // a name with a folder in it, no word of what to do, and a remove that also writes, are refused
    assert!(refused_with(&edit(&cx, &top, &spec("../x.md", Some("x"), false, None)), "no folder in it"));
    assert!(refused_with(&edit(&cx, &top, &spec("x.md", None, false, None)), "says which document, and not what to do with it"));
    assert!(refused_with(&edit(&cx, &top, &spec("x.md", Some("x"), true, None)), "takes the document away"));
    // an agent writes any document, one that reaches everything under the task too: nothing is refused for a line
    let ax = ctx(&plan, &code, &agent, Intent::New);
    accepted(&edit(&ax, &leaf, &spec("notes.md", Some("a note"), false, None)));
    for spec in [
        spec("rules.md", Some("x"), false, Some(true)),
        spec("conventions.md", Some("x"), false, None),
        spec("conventions.md", None, false, Some(false)),
        spec("conventions.md", None, true, None),
    ] {
        accepted(&edit(&ax, &top, &spec));
    }
}

#[test]
fn an_edit_places_a_document_and_the_lines_say_only_what_the_files_cannot() {
    use crate::tasks::edit::{DocEdit, EditSpec, edit};
    use crate::tasks::told::ListNotes;
    let c = run(WITH_DOCS);
    accepted(&c);
    let plan = folded(&c);
    let (code, you, agent) = (code(), you(), agent());
    let top = id_of_key(&c, "u");
    // the folder as the plan file made it: plan.md, conventions.md, spec.md, design.html; the lines are conventions.md, design.html, the path and the url
    let mut notes = ListNotes::new();
    for n in &c.new {
        for (name, text) in &n.texts {
            notes = notes.file(&n.id, name, text);
        }
    }
    let at = |name: &str, n: Option<usize>, remove: bool| EditSpec {
        doc: Some(DocEdit { name: name.to_string(), text: None, remove, always: None, at: n }),
        ..EditSpec::default()
    };
    fn with<'a>(plan: &'a Plan, code: &'a ListCode, by: &'a By, notes: &'a ListNotes) -> Ctx<'a> {
        Ctx { notes: Some(notes), ..ctx(plan, code, by, Intent::New) }
    }
    let lines = |e: &Checked| -> Vec<String> {
        e.rewritten[0].file.docs.iter().map(|d| d.file.clone().or_else(|| d.name.clone()).or_else(|| d.url.clone()).unwrap_or_default()).collect()
    };
    let cx = with(&plan, &code, &you, &notes);
    // a file with no line is placed first: it gets one, and the lines that were are after it; `plan.md` has none and stays where the files with no line are
    let e = edit(&cx, &top, &at("spec.md", Some(1), false));
    accepted(&e);
    assert_eq!(lines(&e), ["spec.md", "conventions.md", "design.html", "webhooks", "https://docs.example.com/api"]);
    assert!(e.rewritten[0].records.iter().any(|r| matches!(r, Pending::Note(n) if n == "spec.md is document 1")));
    // a document that is a line moves down: the files with no line that it passes get lines, so that each stays in its place
    let e = edit(&cx, &top, &at("conventions.md", Some(6), false));
    accepted(&e);
    assert_eq!(lines(&e), ["design.html", "webhooks", "https://docs.example.com/api", "plan.md", "spec.md", "conventions.md"]);
    // a place it already has changes nothing, and writes no line: `plan.md` is the fifth, the first of the files with no line
    let e = edit(&cx, &top, &at("plan.md", Some(5), false));
    accepted(&e);
    assert_eq!(lines(&e), ["conventions.md", "design.html", "webhooks", "https://docs.example.com/api"]);
    assert!(!e.rewritten[0].records.iter().any(|r| matches!(r, Pending::Note(n) if n.contains("is document"))), "{:?}", e.rewritten[0].records);
    // a path with a name is placed by its name
    let e = edit(&cx, &top, &at("webhooks", Some(1), false));
    accepted(&e);
    assert_eq!(lines(&e)[0], "webhooks");
    // there are six: a place past them, none, a document that is not there, and a place with a remove, are refused, each naming what would work
    assert!(refused_with(&edit(&cx, &top, &at("spec.md", Some(7), false)), "has 6 documents of its own"));
    assert!(refused_with(&edit(&cx, &top, &at("spec.md", Some(0), false)), "the first document is 1"));
    assert!(refused_with(&edit(&cx, &top, &at("nothing.md", Some(1), false)), "has no document called `nothing.md` to place"));
    assert!(refused_with(&edit(&cx, &top, &at("spec.md", Some(1), true)), "does not write it, mark it or place it"));
    // an agent places a document too
    accepted(&edit(&with(&plan, &code, &agent, &notes), &top, &at("spec.md", Some(2), false)));
}

#[test]
fn assigned_is_text_and_not_empty_and_no_code_is_true_or_false() {
    for (line, said) in [
        ("assigned = 3", "`assigned` must be text"),
        ("assigned = \"  \"", "`assigned` is empty"),
        ("no-code = \"yes\"", "`no-code` must be true or false"),
    ] {
        let refusals = parse(&one_leaf(&format!("{line}\n"))).unwrap_err();
        assert!(
            refusals.iter().any(|r| r.why.contains(said)),
            "{line}: {refusals:?}"
        );
    }
}

#[test]
fn an_edit_sets_and_takes_off_assigned_and_no_code_and_refuses_no_code_on_a_write() {
    use crate::tasks::edit::{EditSpec, edit};
    let c = run(WITH_NO_CODE);
    accepted(&c);
    let plan = folded(&c);
    let (code, you) = (code(), you());
    let cx = ctx(&plan, &code, &you, Intent::New);
    let spec = |assigned: Option<&str>, no_code: Option<bool>| EditSpec {
        assigned: assigned.map(str::to_string),
        no_code,
        ..EditSpec::default()
    };
    // a parent: the lines are on any task
    let store = id_of_key(&c, "store");
    let e = edit(&cx, &store, &spec(Some("you"), None));
    accepted(&e);
    let re = e.rewritten.iter().find(|r| r.id == store).unwrap();
    assert_eq!(re.file.assigned.as_deref(), Some("you"));
    // `none` takes the line off, and the one above holds again
    let top = id_of_key(&c, "top");
    let e = edit(&cx, &top, &spec(Some("none"), None));
    accepted(&e);
    assert_eq!(e.rewritten[0].file.assigned, None);
    assert!(
        e.rewritten[0]
            .records
            .iter()
            .any(|r| matches!(r, Pending::Note(n) if n == "assigned was claude, now none")),
        "{:?}",
        e.rewritten[0].records
    );
    // empty is no word
    let e = edit(&cx, &store, &spec(Some(" "), None));
    assert!(
        refused_with(&e, "says who does the task"),
        "{:?}",
        reasons(&e)
    );
    // `no-code` on research that has nothing under it: fine; on a task with a write under it: refused, with the leaf
    let look = id_of_key(&c, "look");
    accepted(&edit(&cx, &look, &spec(None, Some(false))));
    let e = edit(&cx, &store, &spec(None, Some(true)));
    assert_eq!(
        reasons(&e),
        vec![format!(
            "{}: `--no-code true` on a task that has a write ({}) under it: nothing under a `no-code` task writes code",
            plan.label(&store),
            plan.label(
                &plan
                    .leaf_ids()
                    .into_iter()
                    .find(|l| plan.task(l).unwrap().file.has_write())
                    .unwrap()
            )
        )]
    );
}

#[test]
fn a_draft_is_turned_into_a_question_by_a_plan_under_it_and_it_keeps_the_lines_it_was_given() {
    let mut rows = Rows::new();
    let top = rows.top("Miniblog");
    let draft = rows.draft(&top, "Should a user like their own post?");
    let plan = rows.plan();
    assert_eq!(plan.state(&draft), Some(Stored::Draft));
    let text = format!(
        "[[task]]\nkey = \"{draft}\"\ndescription = \"decide, before the leaf that writes a like\"\nno-code = true\nassigned = \"you\"\noptions = [\"yes\", \"no\"]\n"
    );
    let under = || Intent::Under {
        draft: draft.clone(),
        replace: false,
    };
    let c = run_in(&text, &plan, &you(), under());
    accepted(&c);
    let re = c.rewritten.iter().find(|r| r.id == draft).unwrap();
    assert_eq!(re.file.state, Some(Stored::Todo));
    assert_eq!(re.file.no_code, Some(true));
    assert_eq!(re.file.assigned.as_deref(), Some("you"));
    assert_eq!(re.file.options.as_ref().map(Vec::len), Some(2));
    // and it is a question now, not a draft: the plan reads it so
    let after = fold(vec![(draft.clone(), re.file.clone())]);
    assert_eq!(after.state(&draft), Some(Stored::Todo));
    // the same file without `no-code` leaves a draft with options: refused
    let bad = text.replace("no-code = true\n", "");
    let c = run_in(&bad, &plan, &you(), under());
    assert!(
        refused_with(&c, "`options` on a task that is not `no-code`"),
        "{:?}",
        reasons(&c)
    );
}

// ------------------------------------------------------------------------------------------------------------------ review and branch

#[test]
fn review_and_branch_are_read_on_any_task_of_a_plan_file_and_kept() {
    let text = "[[task]]\nkey = \"u\"\ntitle = \"Likes\"\ndescription = \"people can like a post, and see how many likes it has\"\nreview = true\nbranch = \"likes\"\n\n[[task]]\nkey = \"a\"\nunder = \"u\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank the posts that have the most likes first\"\nreview = false\n";
    let c = run(text);
    accepted(&c);
    let (top, leaf) = (id_of_key(&c, "u"), id_of_key(&c, "a"));
    let file = |id: &TaskId| c.new.iter().find(|n| n.id == *id).unwrap().file.clone();
    assert_eq!((file(&top).review, file(&top).branch.as_deref()), (Some(true), Some("likes")));
    assert_eq!((file(&leaf).review, file(&leaf).branch), (Some(false), None));
    // by the walk: the leaf says false itself, and the branch is the top's
    let plan = folded(&c);
    assert!(!crate::tasks::told::is_reviewed(&plan, &leaf));
    let held = crate::tasks::told::branch(&plan, &leaf).unwrap();
    assert_eq!((held.value.as_str(), held.from), ("likes", Some(top)));
    // and they print back as they were written
    assert!(file(&leaf).print().contains("review = false"), "{}", file(&leaf).print());
}

#[test]
fn an_edit_sets_review_and_branch_says_false_under_a_reviewed_task_and_none_takes_the_line_off() {
    use crate::tasks::edit::{EditSpec, edit};
    let text = "[[task]]\nkey = \"u\"\ntitle = \"Likes\"\ndescription = \"people can like a post\"\nreview = true\nbranch = \"likes\"\n\n[[task]]\nkey = \"a\"\nunder = \"u\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank the posts that have the most likes first\"\n";
    let c = run(text);
    accepted(&c);
    let plan = folded(&c);
    let (code, you) = (code(), you());
    let cx = ctx(&plan, &code, &you, Intent::New);
    let (top, leaf) = (id_of_key(&c, "u"), id_of_key(&c, "a"));
    let spec = |review: Option<&str>, branch: Option<&str>| EditSpec {
        review: review.map(str::to_string),
        branch: branch.map(str::to_string),
        ..EditSpec::default()
    };
    // `false` on a leaf under a reviewed top: this one is not, and the log says so
    let e = edit(&cx, &leaf, &spec(Some("false"), None));
    accepted(&e);
    assert_eq!(e.rewritten[0].file.review, Some(false));
    assert!(e.rewritten[0].records.iter().any(|r| matches!(r, Pending::Note(n) if n == "review was not written, now false")), "{:?}", e.rewritten[0].records);
    // `none` takes the top's line off, and nothing is reviewed
    let e = edit(&cx, &top, &spec(Some("none"), Some("none")));
    accepted(&e);
    assert_eq!((e.rewritten[0].file.review, e.rewritten[0].file.branch.clone()), (None, None));
    assert!(e.rewritten[0].records.iter().any(|r| matches!(r, Pending::Note(n) if n == "review was true, now none")));
    assert!(e.rewritten[0].records.iter().any(|r| matches!(r, Pending::Note(n) if n == "branch was likes, now none")));
    // a branch on a leaf, and `true` on a parent
    let e = edit(&cx, &leaf, &spec(Some("true"), Some("rank-by-likes")));
    accepted(&e);
    assert_eq!((e.rewritten[0].file.review, e.rewritten[0].file.branch.as_deref()), (Some(true), Some("rank-by-likes")));
    // a word that is none of the three, and a branch with no name, are refused with the form
    let e = edit(&cx, &leaf, &spec(Some("yes"), None));
    assert!(refused_with(&e, "`--review yes` is not `true`, `false` or `none`"), "{:?}", reasons(&e));
    let e = edit(&cx, &leaf, &spec(None, Some(" ")));
    assert!(refused_with(&e, "`--branch` names the branch"), "{:?}", reasons(&e));
}

#[test]
fn the_answer_says_once_that_nothing_here_commits_and_says_nothing_when_a_task_a_kind_or_a_task_above_does() {
    let line = "nothing here commits";
    let c = run(&one_leaf("changes = \"blog/feed.py::rank_posts\"\ndescription = \"rank the posts that have the most likes first\"\n"));
    accepted(&c);
    assert_eq!(c.answer.notices.iter().filter(|n| n.starts_with(line)).count(), 1, "{:?}", c.answer.notices);
    // a task above the leaf says it
    let committed = "[[task]]\nkey = \"u\"\ntitle = \"Likes\"\ndescription = \"people can like a post\"\ncommit = \"likes: show them\"\n\n[[task]]\nkey = \"a\"\nunder = \"u\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank the posts that have the most likes first\"\n";
    let c = run(committed);
    accepted(&c);
    assert!(!c.answer.notices.iter().any(|n| n.starts_with(line)), "{:?}", c.answer.notices);
    // and the leaf alone, with `commit = true`
    let c = run(&one_leaf("changes = \"blog/feed.py::rank_posts\"\ndescription = \"rank the posts that have the most likes first\"\ncommit = true\n"));
    accepted(&c);
    assert!(!c.answer.notices.iter().any(|n| n.starts_with(line)), "{:?}", c.answer.notices);
}

#[test]
fn the_notices_said_once_are_a_plans_and_a_change_by_hand_says_none_of_them() {
    use crate::tasks::edit::{AddSpec, EditSpec, add, edit, need};
    let text = one_leaf("changes = \"blog/feed.py::rank_posts\"\ndescription = \"rank the posts that have the most likes first\"\n");
    let c = run(&text);
    accepted(&c);
    let said = |c: &Checked| c.answer.notices.iter().any(|n| n.starts_with("nothing here commits") || n.starts_with("nothing in this plan is reviewed"));
    assert!(said(&c), "a plan says them: {:?}", c.answer.notices);
    let plan = folded(&c);
    let (code, you) = (code(), you());
    let cx = ctx(&plan, &code, &you, Intent::New);
    let leaf = id_of_key(&c, "a");
    let top = id_of_key(&c, "u");
    // an edit
    let e = edit(&cx, &leaf, &EditSpec { description: Some("rank the posts with the most likes first".to_string()), ..EditSpec::default() });
    accepted(&e);
    assert!(e.answer.notices.is_empty(), "{:?}", e.answer.notices);
    // a task made by hand
    let a = add(&cx, &AddSpec { title: "Another".to_string(), under: Some(top.clone()), description: Some("another thing the likes need".to_string()), ..AddSpec::default() });
    accepted(&a);
    assert!(a.answer.notices.is_empty(), "{:?}", a.answer.notices);
    // a need
    let n = need(&cx, &leaf, &top, Some("by hand"), false);
    assert!(n.answer.notices.is_empty(), "{:?}", n.answer.notices);
}

/// A top, a part `p` under it with `n` leaves and `part_rest` on the part, and a leaf `q` beside the part (so that the top has two children and is inside the limit).
fn limit_plan(n: usize, part_rest: &str) -> String {
    let mut text = String::from(
        "[[task]]\nkey = \"u\"\ntitle = \"Likes\"\ndescription = \"people can like a post, and see how many likes it has\"\n\n",
    );
    text += &format!("[[task]]\nkey = \"p\"\nunder = \"u\"\ntitle = \"Store them\"\ndescription = \"keep the likes where the feed can read them\"\n{part_rest}\n");
    for i in 0..n {
        text += &format!("[[task]]\nunder = \"p\"\ncreates = \"blog/store/likes.py::step_{i}\"\nnode-kind = \"function\"\ndescription = \"make the step number {i} of storing likes\"\n\n");
    }
    text += "[[task]]\nkey = \"q\"\nunder = \"u\"\ncreates = \"blog/feed.py::show_likes\"\nnode-kind = \"function\"\ndescription = \"show how many likes a post has in the feed\"\n";
    text
}

#[test]
fn a_parent_with_more_children_than_its_limit_is_named_wide_and_one_with_a_single_child_is_named_single_and_neither_is_refused() {
    // six under a limit of five
    let c = run(&limit_plan(6, ""));
    accepted(&c);
    let seen: Vec<(&str, &str, usize)> = c.answer.outside.iter().map(|o| (o.situation.as_str(), o.title.as_str(), o.count)).collect();
    assert_eq!(seen, vec![("wide", "Store them", 6)], "{:?}", c.answer.outside);
    assert_eq!(c.answer.outside[0].says, "6 children under Store them: group them");
    assert_eq!((c.answer.outside[0].limit.as_str(), c.answer.outside[0].from.as_str()), ("2–5", "built in"));
    assert_eq!(c.answer.outside[0].answered, None);
    // five is inside it
    let c = run(&limit_plan(5, ""));
    accepted(&c);
    assert!(c.answer.outside.is_empty(), "{:?}", c.answer.outside);
    // one child is not a split
    let c = run(&limit_plan(1, ""));
    accepted(&c);
    assert_eq!(c.answer.outside.len(), 1, "{:?}", c.answer.outside);
    assert_eq!((c.answer.outside[0].situation.as_str(), c.answer.outside[0].says.as_str()), ("single", "1 child under Store them: is it a split?"));
    // two under a least of three are under the minimum too, with their count and the limit
    let c = run(&limit_plan(2, "children = { min = 3 }\n"));
    accepted(&c);
    assert_eq!(c.answer.outside.len(), 1, "{:?}", c.answer.outside);
    let o = &c.answer.outside[0];
    assert_eq!((o.situation.as_str(), o.count, o.says.as_str(), o.limit.as_str()), ("single", 2, "2 children under Store them: the limit is 3–5", "3–5"));
    assert_eq!(o.from, "at least: this task · at most: built in");
    // three are inside it
    let c = run(&limit_plan(3, "children = { min = 3 }\n"));
    accepted(&c);
    assert!(c.answer.outside.is_empty(), "{:?}", c.answer.outside);
}

#[test]
fn ok_answers_wide_and_single_in_advance_and_the_answer_prints_it_and_a_plain_list_or_a_wider_limit_is_not_named() {
    let c = run(&limit_plan(7, "ok = { wide = \"a plain list of the places that store a like\" }\n"));
    accepted(&c);
    assert_eq!(c.answer.outside.len(), 1);
    assert_eq!(c.answer.outside[0].answered.as_deref(), Some("a plain list of the places that store a like"));
    // it is kept on the task
    assert_eq!(c.new.iter().find(|t| t.key.as_deref() == Some("p")).unwrap().file.ok.get("wide"), Some("a plain list of the places that store a like"));
    let c = run(&limit_plan(1, "ok = { single = \"the rest comes with the next plan\" }\n"));
    accepted(&c);
    assert_eq!(c.answer.outside[0].answered.as_deref(), Some("the rest comes with the next plan"));
    // `children = "any"` on the parent: a plain list is not named, however long
    let c = run(&limit_plan(12, "children = \"any\"\n"));
    accepted(&c);
    assert!(c.answer.outside.is_empty(), "{:?}", c.answer.outside);
    // `{ max = 9 }` wins over the setting for nine, and names ten
    let c = run(&limit_plan(9, "children = { max = 9 }\n"));
    accepted(&c);
    assert!(c.answer.outside.is_empty(), "{:?}", c.answer.outside);
    let c = run(&limit_plan(10, "children = { max = 9 }\n"));
    accepted(&c);
    // the side it leaves out is the next line's: the least of two is built in, and the answer says both
    assert_eq!(
        (c.answer.outside[0].situation.as_str(), c.answer.outside[0].limit.as_str(), c.answer.outside[0].from.as_str()),
        ("wide", "2–9", "at most: this task · at least: built in")
    );
    assert_eq!(c.new.iter().find(|t| t.key.as_deref() == Some("p")).unwrap().file.children, Some(Children::Between { min: None, max: Some(9) }));
}

#[test]
fn children_that_is_not_a_limit_is_refused_with_the_form_and_a_dropped_or_changed_parent_by_hand_says_none_of_it() {
    use crate::tasks::edit::{AddSpec, EditSpec, add, edit};
    for (line, said) in [
        ("children = \"many\"\n", "is not a limit"),
        ("children = { min = 6, max = 5 }\n", "is more than `max = 5`"),
        ("children = {}\n", "says `min`, `max` or both"),
        ("children = { most = 5 }\n", "has no key `most`"),
        ("children = 5\n", "`children`"),
    ] {
        let text = limit_plan(2, line);
        let refusals = match parse(&text) {
            Err(r) => r,
            Ok(file) => check(&file, &ctx(&empty(), &code(), &you(), Intent::New)).refusals,
        };
        assert!(
            refusals.iter().any(|r| r.why.contains(said) && r.fix.contains("children = \"any\"")),
            "{line}: {refusals:?}"
        );
    }
    // a plan names the parents it touches: a wide parent of a stored plan, and a task added to it by hand, say none of it
    let c = run(&limit_plan(6, ""));
    let plan = folded(&c);
    let (code, you) = (code(), you());
    let cx = ctx(&plan, &code, &you, Intent::New);
    let part = id_of_key(&c, "p");
    let a = add(&cx, &AddSpec { title: "One more".to_string(), under: Some(part.clone()), description: Some("one more thing the likes need".to_string()), ..AddSpec::default() });
    accepted(&a);
    assert!(a.answer.outside.is_empty(), "{:?}", a.answer.outside);
    let e = edit(&cx, &part, &EditSpec { description: Some("keep the likes where the feed reads them".to_string()), ..EditSpec::default() });
    accepted(&e);
    assert!(e.answer.outside.is_empty(), "{:?}", e.answer.outside);
}

#[test]
fn a_review_that_is_not_a_flag_and_a_branch_that_is_empty_are_refused_with_the_form() {
    let bad = parse(&one_leaf("review = \"yes\"\n")).expect_err("review is a flag");
    assert!(bad.iter().any(|r| r.why.contains("`review`")), "{bad:?}");
    let bad = parse(&one_leaf("branch = \"  \"\n")).expect_err("a branch has a name");
    assert!(bad.iter().any(|r| r.why.contains("`branch` is empty") && r.fix.contains("branch = \"fix-stock-leak\"")), "{bad:?}");
}

#[test]
fn the_answer_says_once_that_nothing_is_reviewed_and_says_nothing_when_a_task_a_kind_or_a_task_above_does() {
    let line = "nothing in this plan is reviewed";
    let c = run(&one_leaf("changes = \"blog/feed.py::rank_posts\"\ndescription = \"rank the posts that have the most likes first\"\n"));
    accepted(&c);
    assert_eq!(c.answer.notices.iter().filter(|n| n.starts_with(line)).count(), 1, "{:?}", c.answer.notices);
    // a task of the plan says it
    let reviewed = "[[task]]\nkey = \"u\"\ntitle = \"Likes\"\ndescription = \"people can like a post\"\nreview = true\n\n[[task]]\nkey = \"a\"\nunder = \"u\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank the posts that have the most likes first\"\n";
    let c = run(reviewed);
    accepted(&c);
    assert!(!c.answer.notices.iter().any(|n| n.starts_with(line)), "{:?}", c.answer.notices);
}
