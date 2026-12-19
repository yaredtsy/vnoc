//! The plan file, on a list of addresses and their texts: no disk, no driver (`build/03` TK5). The rules of `agents/02` §4 and of `model/01` §3 and §4, one
//! test each, and the answer.

use std::collections::HashSet;

use super::*;
use crate::tasks::code::ListCode;
use crate::tasks::here::{By, Env, by};
use crate::tasks::plan::{Plan, fold};
use crate::tasks::task::{Mode, Role, Stored, TaskFile};
use crate::tasks::testplan::{Rows, T};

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

const UNIT: &str = r#"
[[task]]
key         = "u"
title       = "Likes"
description = "people can like a post, and see how many likes it has"
unit        = true
"#;

/// A unit with one leaf, `extra` being the keys of the leaf after its `under`.
fn one_leaf(extra: &str) -> String {
    format!("{UNIT}\n[[task]]\nkey = \"a\"\nunder = \"u\"\n{extra}\n")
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
    assert_eq!(file.tasks.len(), 6, "{file:?}");
    assert_eq!(
        file.tasks[0].due.as_deref(),
        Some("2026-12-20"),
        "the unit's date"
    );
    assert_eq!(file.tasks[3].reads.len(), 1);
    assert_eq!(file.tasks[4].ripples.len(), 1);
    assert_eq!(file.tasks[4].ripples[0].nodes.len(), 1);
    // the same tasks, spelled with every read and every ripple inline
    let inline = block
        .replace(
            "[[task.reads]]\nnode = \"app/discounts.py::Discount\"\nwhy  = \"what a discount holds\"",
            "reads = [ { node = \"app/discounts.py::Discount\", why = \"what a discount holds\" } ]",
        )
        .replace(
            "[[task.reads]]\nnode = \"app/discounts.py::find_discount\"\nwhy  = \"to look the code up\"",
            "reads = [ { node = \"app/discounts.py::find_discount\", why = \"to look the code up\" } ]",
        )
        .replace(
            "[task.ripple]\nmode = \"with\"\nwhy  = \"the test of checkout covers an unknown code\"\n\n[[task.ripple.nodes]]\nchanges = \"tests/test_checkout.py::test_checkout\"\ntie     = \"test\"",
            "ripple = { mode = \"with\", why = \"the test of checkout covers an unknown code\", nodes = [ { changes = \"tests/test_checkout.py::test_checkout\", tie = \"test\" } ] }",
        )
        .replace(
            "[task.ripple]\nmode = \"with\"\nwhy  = \"the app serves the new router\"\n\n[[task.ripple.nodes]]\nadds = \"app/api/app.py::create_app\"\ntie  = \"list\"\nwhy  = \"register the discounts router\"",
            "ripple = { mode = \"with\", why = \"the app serves the new router\", nodes = [ { adds = \"app/api/app.py::create_app\", tie = \"list\", why = \"register the discounts router\" } ] }",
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
        refusals.iter().any(|r| r
            .fix
            .contains("one write; the rest is its ripple, or another leaf")),
        "{refusals:?}"
    );
}

// ------------------------------------------------------------------------------------------------------------------ who, and what state

#[test]
fn a_plan_by_you_is_todo_by_an_agent_proposed_and_a_draft_is_a_draft() {
    let text = format!(
        "{UNIT}\n[[task]]\nkey = \"a\"\nunder = \"u\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\n\n[[task]]\nkey = \"d\"\nunder = \"u\"\ntitle = \"Later\"\n"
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
    let nobody = by(&Env::default(), "");
    let unknown = run_in(&text, &empty(), &nobody, Intent::New);
    assert_eq!(unknown.new[0].file.state, Some(Stored::Proposed));
    assert_eq!(
        unknown.new[0].file.by.as_deref(),
        Some("unknown"),
        "not known: `by: unknown`"
    );
}

#[test]
fn places_are_the_order_of_the_file_and_a_step_made_by_the_core_is_at_place_0() {
    let text = format!(
        "{UNIT}\n{}",
        ["f1", "f2", "f3"]
            .iter()
            .map(|n| format!(
                "[[task]]\nkey = \"{n}\"\nunder = \"u\"\ncreates = \"blog/new.py::{n}\"\nnode-kind = \"function\"\ndescription = \"one more thing that the new module keeps for {n}\"\n"
            ))
            .collect::<String>()
    );
    let c = run(&text);
    accepted(&c);
    let places: Vec<(Option<f64>, String)> = c
        .new
        .iter()
        .filter(|n| !n.file.auto)
        .map(|n| (n.file.place, n.file.title.clone()))
        .collect();
    assert_eq!(
        places.iter().map(|(p, _)| *p).collect::<Vec<_>>(),
        vec![Some(1.0), Some(1.0), Some(2.0), Some(3.0)]
    );
    let step = c
        .new
        .iter()
        .find(|n| n.file.step && n.file.auto)
        .expect("a step the core made");
    assert_eq!(step.file.place, Some(0.0));
    assert!(step.file.commit.is_none(), "the core never places a commit");
    assert!(
        c.answer
            .steps_without_commit
            .iter()
            .any(|s| s.contains("new folders and files"))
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
        "{UNIT}\n[[task]]\nkey = \"p\"\nunder = \"u\"\ntitle = \"Part\"\ndescription = \"{}\"\n",
        long.trim()
    ));
    assert!(refused_with(&c, "at most 120"), "{:?}", reasons(&c));
    let c = run(&format!(
        "{UNIT}\n[[task]]\nkey = \"p\"\nunder = \"u\"\ntitle = \"Part\"\ndescription = \"changes it\"\n"
    ));
    accepted(&c);
    let c = run(&format!(
        "{UNIT}\n[[task]]\nkey = \"p\"\nunder = \"u\"\ntitle = \"Part\"\ndescription = \"  \"\n"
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
        "{UNIT}\n[[task]]\nkey = \"p\"\nunder = \"u\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\n\n[[task]]\nkey = \"c\"\nunder = \"p\"\nchanges = \"blog/feed.py::build_feed\"\ndescription = \"feed the ranked posts to the page\"\n"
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

// ------------------------------------------------------------------------------------------------------------------ the ripple

fn ripple_of(nodes: &[(&str, &str)], extra: &str) -> String {
    let mut text = one_leaf(&format!(
        "changes = \"blog/text.py::clean_text\"\ndescription = \"strip the text of every title and body\"\n{extra}\n[task.ripple]\nmode = \"with\"\nwhy = \"every caller of clean_text\"\n"
    ));
    for (node, tie) in nodes {
        text += &format!("\n[[task.ripple.nodes]]\nchanges = \"{node}\"\ntie = \"{tie}\"\n");
    }
    text
}

#[test]
fn a_ripple_node_with_no_tie_is_refused_and_one_that_does_not_name_the_leafs_node_until_it_is_answered()
 {
    // no tie
    let text = one_leaf(
        "changes = \"blog/text.py::clean_text\"\ndescription = \"strip the text of every title and body\"\n[task.ripple]\nmode = \"with\"\nwhy = \"every caller of clean_text\"\n[[task.ripple.nodes]]\nchanges = \"blog/api/posts.py::create_post\"\n",
    );
    assert!(refused_with(&run(&text), "has no `tie`"));
    // a node that names `clean_text`
    accepted(&run(&ripple_of(
        &[("blog/api/posts.py::create_post", "caller")],
        "",
    )));
    // one that does not
    let c = run(&ripple_of(&[("blog/feed.py::rank_posts", "caller")], ""));
    assert!(
        refused_with(
            &c,
            "untied: the ripple node `blog/feed.py::rank_posts` (tie `caller`) does not name `clean_text`"
        ),
        "{:?}",
        reasons(&c)
    );
    // answered on that node, and the line is kept on the node
    let mut text = ripple_of(&[("blog/feed.py::rank_posts", "caller")], "");
    text.push_str("ok = { untied = \"it sorts what clean_text cleaned\" }\n");
    let c = run(&text);
    accepted(&c);
    let ripple = c.new.iter().find(|n| n.file.is_ripple()).unwrap();
    assert_eq!(
        ripple.file.touches[0].ok.get("untied"),
        Some("it sorts what clean_text cleaned")
    );
}

#[test]
fn a_ripple_has_a_mode_a_why_two_at_most_one_of_each_mode_and_no_reads() {
    let text = one_leaf(
        "changes = \"blog/text.py::clean_text\"\ndescription = \"strip the text of every title and body\"\n[task.ripple]\nwhy = \"every caller\"\n",
    );
    assert!(refused_with(&run(&text), "has no `mode`"));
    let three = one_leaf(
        "changes = \"blog/text.py::clean_text\"\ndescription = \"strip the text of every title and body\"\n[[task.ripple]]\nmode = \"with\"\nwhy = \"a\"\n[[task.ripple]]\nmode = \"after\"\nwhy = \"b\"\n[[task.ripple]]\nmode = \"after\"\nwhy = \"c\"\n",
    );
    assert!(
        refused_with(&run(&three), "has 3 ripples"),
        "{:?}",
        reasons(&run(&three))
    );
    // a read in a ripple, and children of a ripple, are keys it does not have
    let with_read = ripple_of(&[("blog/api/posts.py::create_post", "caller")], "")
        .replace("tie = \"caller\"", "tie = \"caller\"\nreads = []");
    assert!(
        parse(&with_read)
            .unwrap_err()
            .iter()
            .any(|r| r.why.contains("unknown key `reads` in a node of a ripple"))
    );
    let children = with_read.replace("reads = []", "children = []");
    assert!(
        parse(&children)
            .unwrap_err()
            .iter()
            .any(|r| r.why.contains("unknown key `children`"))
    );
}

#[test]
fn a_with_ripple_of_four_nodes_needs_wide_ripple_and_the_same_as_after_does_not() {
    let four = [
        ("blog/api/posts.py::create_post", "caller"),
        ("blog/api/posts.py::update_post", "caller"),
        ("blog/api/comments.py::create_comment", "caller"),
        ("tests/test_text.py::test_clean_text", "test"),
    ];
    let c = run(&ripple_of(&four, ""));
    assert!(
        refused_with(&c, "wide-ripple: the `with` ripple has 4 nodes"),
        "{:?}",
        reasons(&c)
    );
    assert!(
        c.refusals
            .iter()
            .any(|r| r.fix.contains("can it be `after`?") && r.fix.contains("ripple · after")),
        "the picture of the three steps"
    );
    let text = ripple_of(&four, "").replace("why = \"every caller of clean_text\"\n", "why = \"every caller of clean_text\"\nok = { wide-ripple = \"the callers break at once\" }\n");
    let c = run(&text);
    accepted(&c);
    assert_eq!(c.answer.widest[0].count, 4);
    assert_eq!(
        c.answer.widest[0].answered.as_deref(),
        Some("the callers break at once")
    );
    // the same, `after`: accepted with no more words
    let after = ripple_of(&four, "").replace("mode = \"with\"", "mode = \"after\"");
    accepted(&run(&after));
}

#[test]
fn a_changed_node_is_said_to_be_named_in_so_many_others_beside_the_ripples_count() {
    let c = run(&ripple_of(
        &[("blog/api/posts.py::create_post", "caller")],
        "",
    ));
    let n = c
        .answer
        .tasks
        .iter()
        .find_map(|t| t.named_in.clone())
        .unwrap();
    // create_post, update_post, create_comment and test_clean_text: the node itself is not one of the others
    assert_eq!((n.others, n.ripple), (4, 1));
}

#[test]
fn the_widest_ripples_are_on_top_and_a_test_tie_is_a_test() {
    let c = run(&ripple_of(
        &[("blog/api/posts.py::create_post", "test")],
        "",
    ));
    assert!(
        refused_with(&c, "has the tie `test` and is not a test"),
        "{:?}",
        reasons(&c)
    );
}

// ------------------------------------------------------------------------------------------------------------------ new folders and files

fn creates(key: &str, node: &str, kind: &str) -> String {
    format!(
        "[[task]]\nkey = \"{key}\"\nunder = \"u\"\ncreates = \"{node}\"\nnode-kind = \"{kind}\"\ndescription = \"the {key} that the new module keeps for the likes\"\n"
    )
}

#[test]
fn three_leaves_in_a_new_file_and_none_for_the_file_get_one_creation_leaf_that_they_wait_for() {
    let text = format!(
        "{UNIT}\n{}{}{}",
        creates("f1", "blog/likes.py::one", "function"),
        creates("f2", "blog/likes.py::two", "function"),
        creates("f3", "blog/likes.py::three", "function"),
    );
    let c = run(&text);
    accepted(&c);
    let appended: Vec<&NewTask> = c
        .new
        .iter()
        .filter(|n| n.file.auto && !n.file.step)
        .collect();
    assert_eq!(appended.len(), 1, "one creation leaf");
    let touch = appended[0].file.write().unwrap();
    assert_eq!(
        (touch.role, touch.node.to_string()),
        (Role::Creates, "blog/likes.py".to_string())
    );
    assert!(touch.why.is_none(), "a write has no why");
    assert!(
        appended[0]
            .file
            .description
            .as_deref()
            .unwrap()
            .starts_with("holds one, two, three"),
        "{:?}",
        appended[0].file.description
    );
    let marked: Vec<&String> = c
        .answer
        .tasks
        .iter()
        .filter(|t| t.appended)
        .map(|t| &t.line)
        .collect();
    assert_eq!(marked.len(), 1);
    // the three wait for it
    let waiting = c
        .answer
        .tasks
        .iter()
        .filter(|t| {
            t.needs
                .iter()
                .any(|n| n.nodes.contains(&"blog/likes.py".to_string()))
        })
        .count();
    assert_eq!(waiting, 3);
    assert!(
        c.answer
            .new_files
            .iter()
            .any(|n| n.address == "blog/likes.py" && n.appended)
    );
    // the same file with a leaf for it already: nothing is appended
    let with = format!(
        "{UNIT}\n{}{}{}",
        creates("file", "blog/likes.py", "file"),
        creates("f1", "blog/likes.py::one", "function"),
        creates("f2", "blog/likes.py::two", "function")
    );
    let c = run(&with);
    accepted(&c);
    assert!(c.new.iter().all(|n| !n.file.auto), "nothing appended");
}

#[test]
fn one_leaf_alone_in_a_new_file_gets_none_and_a_new_folder_with_two_new_files_gets_one_for_the_folder_too()
 {
    let alone = format!(
        "{UNIT}\n{}",
        creates("f1", "blog/likes.py::one", "function")
    );
    let c = run(&alone);
    accepted(&c);
    assert!(
        c.new.iter().all(|n| !n.file.auto),
        "nothing appended for one leaf alone"
    );
    // two new files in a new folder: the folder is needed by more than one leaf, and the files by one each
    let text = format!(
        "{UNIT}\n{}{}",
        creates("f1", "blog/likes/a.py::one", "function"),
        creates("f2", "blog/likes/b.py::two", "function"),
    );
    let c = run(&text);
    accepted(&c);
    let made: Vec<String> = c
        .new
        .iter()
        .filter(|n| n.file.auto && !n.file.step)
        .map(|n| n.file.write().unwrap().node.to_string())
        .collect();
    assert_eq!(
        made,
        vec!["blog/likes".to_string()],
        "a leaf for the folder, and none for the files (one leaf each)"
    );
    // the files' leaves wait for the folder's
    assert!(
        c.answer
            .tasks
            .iter()
            .filter(|t| !t.appended && t.line.contains("likes/"))
            .all(|t| !t.needs.is_empty())
    );
}

// ------------------------------------------------------------------------------------------------------------------ removing

#[test]
fn a_removal_with_a_caller_that_nothing_changes_is_named_and_refused_until_it_is_answered() {
    let removal = |extra: &str| {
        one_leaf(&format!(
            "removes = \"blog/text.py::clean_text\"\ndescription = \"the text is cleaned by the store now\"\n{extra}"
        ))
    };
    let c = run(&removal(""));
    assert!(refused_with(&c, "still-used: "), "{:?}", reasons(&c));
    assert!(
        refused_with(
            &c,
            "`clean_text` is still named in `blog/api/posts.py::create_post`, which nothing here changes"
        ),
        "{:?}",
        reasons(&c)
    );
    // answered
    let c = run(&removal(
        "ok = { still-used = \"a word in a comment, no call\" }",
    ));
    accepted(&c);
    assert_eq!(
        c.new
            .iter()
            .find(|n| n.file.has_write())
            .unwrap()
            .file
            .ok
            .get("still-used"),
        Some("a word in a comment, no call")
    );
}

#[test]
fn a_removal_with_every_caller_in_its_ripple_or_changed_by_an_earlier_leaf_is_accepted_and_a_helper_must_be_named_by_the_leaf()
 {
    let mut text = one_leaf(
        "removes = \"blog/text.py::clean_text\"\ndescription = \"the text is cleaned by the store now\"\n[task.ripple]\nmode = \"with\"\nwhy = \"its callers stop calling it\"\n",
    );
    for n in [
        "blog/api/posts.py::create_post",
        "blog/api/posts.py::update_post",
        "blog/api/comments.py::create_comment",
        "tests/test_text.py::test_clean_text",
    ] {
        text += &format!("\n[[task.ripple.nodes]]\nchanges = \"{n}\"\ntie = \"caller\"\n");
    }
    // four `with` nodes: the answer to the width is needed too
    let c = run(&text.replace("why = \"its callers stop calling it\"\n", "why = \"its callers stop calling it\"\nok = { wide-ripple = \"callers of a removed function do not run\" }\n"));
    accepted(&c);
    // a helper that the leaf's node does not name is `untied`
    let helper = one_leaf(
        "changes = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\n[task.ripple]\nmode = \"with\"\nwhy = \"a helper goes\"\n[[task.ripple.nodes]]\nremoves = \"blog/text.py::clean_text\"\ntie = \"helper\"\n",
    );
    let c = run(&helper);
    assert!(
        refused_with(
            &c,
            "untied: the ripple node `blog/text.py::clean_text` (tie `helper`)"
        ),
        "{:?}",
        reasons(&c)
    );
}

// ------------------------------------------------------------------------------------------------------------------ what is used, and drafts

/// A plan with a draft, and a unit of another feature that reads two nodes from it.
fn with_draft() -> (Plan, TaskId, TaskId) {
    let mut rows = Rows::new();
    let top = rows.top("Miniblog");
    let search = rows.unit(&top, "Search");
    let draft = rows.draft(&search, "Find posts");
    rows.also(&draft, "[[touch]]\nrole = \"about\"\nnode = \"blog/store/posts.py\"\n\n[[touch]]\nrole = \"about\"\nnode = \"blog/feed.py\"");
    let show = rows.unit(&top, "Show");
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
        "[[task]]\nkey = \"u\"\ntitle = \"U\"\ndescription = \"the unit of the test\"\nunit = true\n[[task]]\nkey = \"a\"\nunder = \"u\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\nreads = [ {{ node = \"blog/nothing.py::x\", why = \"to look at it\"{} }} ]\n",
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
    assert_eq!(re.plan.as_deref(), Some("Find posts by a word."));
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
            .any(|t| t.skip.as_deref() == Some("the page marks the word itself"))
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
    let unit = rows.unit(&top, "Likes");
    let _first = rows.leaf(
        &unit,
        "todo",
        &[T::changes(
            "blog/feed.py::rank_posts",
            "rank by the count of likes",
        )],
    );
    let draft = rows.draft(&unit, "Count them");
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
    assert_eq!(re.plan.as_deref(), Some("Count the likes of one post."));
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
    let unit = rows.unit(&top, "Likes");
    let a = rows.leaf(
        &unit,
        "proposed",
        &[T::changes(
            "blog/feed.py::rank_posts",
            "rank by the count of likes",
        )],
    );
    let _b = rows.leaf(
        &unit,
        "proposed",
        &[T::changes(
            "blog/feed.py::build_feed",
            "only the posts that are liked",
        )],
    );
    let plan = rows.plan();
    let text = format!(
        "[[task]]\nkey = \"u\"\nunder = \"{top}\"\ntitle = \"Likes\"\nunit = true\n\
         [[task]]\nkey = \"a\"\nunder = \"u\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank by how many likes a post has\"\n\
         [[task]]\nkey = \"c\"\nunder = \"u\"\nchanges = \"blog/text.py::clean_text\"\ndescription = \"strip the text of a like's note\"\n"
    );
    let _ = a;
    let c = run_in(&text, &plan, &agent(), Intent::Replace(unit.clone()));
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
    assert_eq!(old, unit);
    assert!(trashed.contains(&unit) && trashed.len() == 3);
    // a unit with anything approved is refused
    let mut rows = Rows::new();
    let top = rows.top("Miniblog");
    let unit = rows.unit(&top, "Likes");
    rows.leaf(
        &unit,
        "todo",
        &[T::changes(
            "blog/feed.py::rank_posts",
            "rank by the count of likes",
        )],
    );
    let plan = rows.plan();
    let c = run_in(&text, &plan, &agent(), Intent::Replace(unit));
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
    let unit = rows.unit(&top, "Likes");
    let split = rows.group(&unit, "Count");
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
        "{UNIT}\n{}",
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
    // a ripple of four through `edit` is not asked for, but a creation the leaf now makes is held against the code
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
            plan: None,
            rules: None,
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
fn an_edit_gives_an_appended_leaf_a_real_description_and_the_mark_goes() {
    let text = format!(
        "{UNIT}\n{}{}",
        creates("f1", "blog/likes.py::one", "function"),
        creates("f2", "blog/likes.py::two", "function")
    );
    let first = run(&text);
    let plan = fold(
        first
            .new
            .iter()
            .map(|n| (n.id.clone(), n.file.clone()))
            .collect(),
    );
    let appended = first
        .new
        .iter()
        .find(|n| n.file.auto && !n.file.step)
        .unwrap();
    let c = crate::tasks::edit::edit(
        &ctx(&plan, &code(), &you(), Intent::New),
        &appended.id,
        &crate::tasks::edit::EditSpec {
            description: Some("the module of likes, the one place the page asks".to_string()),
            ..Default::default()
        },
    );
    accepted(&c);
    let re = c.rewritten.iter().find(|r| r.id == appended.id).unwrap();
    assert!(!re.file.auto, "the mark goes");
    assert_eq!(
        re.file.description.as_deref(),
        Some("the module of likes, the one place the page asks")
    );
}

#[test]
fn a_needs_a_move_and_the_marks_of_a_task_by_hand_are_checked_too() {
    let first = run(&format!(
        "{UNIT}\n{}{}",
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
        "{UNIT}\n{}[[task]]\nkey = \"r\"\nunder = \"u\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\nreads = [ {{ node = \"blog/likes.py::tally\", why = \"how many likes a post has\" }} ]\n",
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
    // by an agent that holds the unit: a proposal, and nothing changes
    let unit = plan.unit_of(&giver.id);
    let c = crate::tasks::edit::rename(
        &ctx(&plan, &code(), &agent(), Intent::New),
        &giver.id,
        new,
        Some("it counts, it does not fetch"),
        unit.as_ref(),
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
    // on a leaf of another unit: refused
    let c = crate::tasks::edit::rename(
        &ctx(&plan, &code(), &agent(), Intent::New),
        &giver.id,
        new,
        None,
        Some(&reader.id),
    );
    assert!(
        refused_with(&c, "not in a unit this worktree holds"),
        "{:?}",
        reasons(&c)
    );
    // a node that is built has no rename
    let c = crate::tasks::edit::rename(
        &ctx(&plan, &code(), &you(), Intent::New),
        &reader.id,
        new,
        None,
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
        "{UNIT}\n{}[[task]]\nkey = \"r\"\nunder = \"u\"\nchanges = \"blog/text.py::clean_text\"\ndescription = \"strip the text of every title and body\"\nplan = \"Words.\"\n[task.ripple]\nmode = \"after\"\nwhy = \"every caller of clean_text\"\n[[task.ripple.nodes]]\nchanges = \"blog/api/posts.py::create_post\"\ntie = \"caller\"\n",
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
        .filter_map(|n| n.plan.clone().map(|p| (n.id.clone(), p)))
        .collect();
    let out = crate::tasks::edit::export(&plan, None, &plans);
    let file = parse(&out).unwrap_or_else(|r| panic!("{out}\n{r:?}"));
    let again = run_in(&out, &empty(), &you(), Intent::New);
    accepted(&again);
    // the same tasks: the same titles, writes, whys and ripples, in the same order
    let shape = |c: &Checked| -> Vec<(String, Option<String>, Option<Mode>)> {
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
                    n.file.write().and_then(|w| w.why.clone()),
                    n.file.mode,
                )
            })
            .collect()
    };
    assert_eq!(shape(&again), shape(&first));
    assert_eq!(
        file.tasks.len(),
        first
            .new
            .iter()
            .filter(|n| !n.file.is_ripple() && !n.file.auto)
            .count()
    );
}

// ------------------------------------------------------------------------------------------------------------------ drafts, and a creation leaf that comes late

#[test]
fn a_unit_of_three_drafts_is_accepted_and_nothing_is_ready_and_a_split_leaves_the_other_two_alone()
{
    let text = format!(
        "{UNIT}\n{}",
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
fn a_creation_leaf_that_is_needed_late_is_appended_at_place_0_or_in_a_new_step_under_the_branch_that_needs_it()
 {
    // one leaf alone in a new file, not started: a second leaf in it, added later, makes the core append the creation leaf, at the front
    let first = run(&format!(
        "{UNIT}\n{}",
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
    let unit = first.new[0].id.clone();
    let second = format!(
        "[[task]]\nkey = \"f2\"\nunder = \"{unit}\"\ncreates = \"blog/likes.py::two\"\nnode-kind = \"function\"\ndescription = \"the second thing the module of likes keeps\"\n"
    );
    let c = run_in(&second, &plan, &you(), Intent::New);
    accepted(&c);
    let step = c
        .new
        .iter()
        .find(|n| n.file.step && n.file.auto)
        .expect("a step is made");
    assert_eq!(
        (step.file.place, step.file.parent.clone()),
        (Some(0.0), Some(unit.clone()))
    );
    let file_leaf = c
        .new
        .iter()
        .find(|n| n.file.auto && !n.file.step)
        .expect("a creation leaf");
    assert_eq!(
        file_leaf.file.write().unwrap().node.to_string(),
        "blog/likes.py"
    );
    // a unit whose step is done (or begun) is not opened again: the branch that needs the file gets a step of its own, at place 0
    let mut rows = Rows::new();
    let top = rows.top("Miniblog");
    let unit = rows.unit(&top, "Search");
    let old_step = rows.step0(&unit);
    rows.leaf(
        &old_step,
        "done",
        &[T::creates_folder(
            "blog/old",
            "the folder that was the first step",
        )],
    );
    let branch = rows.draft(&unit, "Find posts");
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
    let step = c
        .new
        .iter()
        .find(|n| n.file.step && n.file.auto)
        .expect("a new step");
    assert_eq!(
        (step.file.place, step.file.parent.clone()),
        (Some(0.0), Some(branch)),
        "under the branch, and not under the unit"
    );
}

fn creates_bare(key: &str, node: &str) -> String {
    format!(
        "[[task]]\nkey = \"{key}\"\ncreates = \"{node}\"\nnode-kind = \"function\"\ndescription = \"the {key} that the new module keeps for the search\"\n"
    )
}

// ------------------------------------------------------------------------------------------------------------------ the word a ripple says

fn rename(extra: &str, nodes: &[(&str, &str)]) -> String {
    let mut text = one_leaf(&format!(
        "changes = \"blog/models/post.py::Post\"\ndescription = \"the field body becomes text, and excerpt reads it\"\n[task.ripple]\nmode = \"after\"\nwhy = \"who reads post.body\"\n{extra}\n"
    ));
    for (node, tie) in nodes {
        text += &format!("\n[[task.ripple.nodes]]\nchanges = \"{node}\"\ntie = \"{tie}\"\n");
    }
    text
}

fn with_body() -> ListCode {
    ListCode::parse(
        "blog/models/post.py::Post | class Post: self.body = body\n\
         blog/models/post.py::Post.excerpt | def excerpt(self): return self.body[:40]\n\
         blog/feed.py::rank_posts | def rank_posts(posts): return sorted(posts, key=lambda post: len(post.body))\n\
         blog/feed.py::build_feed | def build_feed(store): return [{'body': p.excerpt()} for p in rank(store)]\n\
         blog/api/posts.py::show_post | def show_post(store): return {'body': post.body}\n\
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
fn a_ripple_with_names_is_tied_by_the_word_and_a_node_that_says_neither_the_word_nor_the_leafs_node_is_untied()
 {
    let code = with_body();
    // without `names` the users say `post.body`, and not `Post`: untied, as before
    let plain = run_with(&rename("", &[("blog/feed.py::rank_posts", "user")]), &code);
    assert!(
        refused_with(
            &plain,
            "untied: the ripple node `blog/feed.py::rank_posts` (tie `user`) does not name `Post`"
        ),
        "{:?}",
        reasons(&plain)
    );
    // with `names = "body"`: tied by the word
    let said = run_with(
        &rename(
            "names = \"body\"",
            &[
                ("blog/feed.py::rank_posts", "user"),
                ("blog/api/posts.py::show_post", "user"),
            ],
        ),
        &code,
    );
    accepted(&said);
    let ripple = said.new.iter().find(|n| n.file.is_ripple()).unwrap();
    assert_eq!(ripple.file.names, vec!["body".to_string()]);
    // a node that says neither: untied, naming the word
    let none = run_with(
        &rename("names = \"body\"", &[("blog/other.py::nothing", "user")]),
        &code,
    );
    assert!(
        refused_with(&none, "does not name `body`"),
        "{:?}",
        reasons(&none)
    );
    // a list: tied if it names any of them
    let list = run_with(
        &rename(
            "names = [\"body\", \"text\"]",
            &[("blog/feed.py::rank_posts", "user")],
        ),
        &code,
    );
    accepted(&list);
    let list = run_with(
        &rename(
            "names = [\"words\", \"text\"]",
            &[("blog/feed.py::rank_posts", "user")],
        ),
        &code,
    );
    assert!(
        refused_with(&list, "does not name `words` or `text`"),
        "{:?}",
        reasons(&list)
    );
    // the word is kept when the file is written again, and exported
    let plan = fold(
        said.new
            .iter()
            .map(|n| (n.id.clone(), n.file.clone()))
            .collect(),
    );
    let out = crate::tasks::edit::export(&plan, None, &Default::default());
    assert!(out.contains("names = [\"body\"]"), "{out}");
    assert_eq!(
        parse(&out).unwrap().tasks[1].ripples[0].names,
        vec!["body".to_string()]
    );
}

#[test]
fn named_in_searches_the_word_a_ripple_says_and_stays_a_line() {
    let code = with_body();
    let c = run_with(
        &rename(
            "names = \"body\"",
            &[
                ("blog/feed.py::rank_posts", "user"),
                ("blog/api/posts.py::show_post", "user"),
            ],
        ),
        &code,
    );
    accepted(&c);
    let n = c
        .answer
        .tasks
        .iter()
        .find_map(|t| t.named_in.clone())
        .unwrap();
    // the nodes that name `body`, but for the leaf and what is in it: rank_posts, build_feed, show_post and upgrade
    assert_eq!(
        (n.others, n.ripple, n.words.clone()),
        (4, 2, vec!["body".to_string()])
    );
    // without `names`, the node's own name: `Post` is named in no other node here
    let c = run_with(
        &rename("", &[("blog/feed.py::rank_posts", "user")]).replace(
            "tie = \"user\"",
            "tie = \"user\"\nok = { untied = \"it reads post.body\" }",
        ),
        &code,
    );
    let n = c
        .answer
        .tasks
        .iter()
        .find_map(|t| t.named_in.clone())
        .unwrap();
    assert!(n.words.is_empty(), "no word said: the node's own name");
    accepted(&c);
}

#[test]
fn a_node_that_only_names_the_word_is_no_refusal_when_it_is_left_out() {
    let code = with_body();
    // `build_feed` and `upgrade` name `body` and are not in the ripple: nothing asks for them (the agent finds the ripple; `named in` says how many there are)
    let c = run_with(
        &rename(
            "names = \"body\"",
            &[
                ("blog/feed.py::rank_posts", "user"),
                ("blog/api/posts.py::show_post", "user"),
            ],
        ),
        &code,
    );
    accepted(&c);
    let ripple = c.new.iter().find(|n| n.file.is_ripple()).unwrap();
    let nodes: Vec<String> = ripple
        .file
        .touches
        .iter()
        .map(|t| t.node.to_string())
        .collect();
    assert!(!nodes.contains(&"blog/feed.py::build_feed".to_string()));
}

// ------------------------------------------------------------------------------------------------------------------ what a task allows (TK24a)

/// A plan of a unit with a part, two leaves under it (one with a ripple), and a leaf directly under the unit.
fn plan_to_edit() -> (Plan, Vec<(String, TaskId)>) {
    let text = format!(
        "{UNIT}\n[[task]]\nkey = \"p\"\nunder = \"u\"\ntitle = \"Clean the text\"\n\n[[task]]\nkey = \"a\"\nunder = \"p\"\nchanges = \"blog/text.py::clean_text\"\ndescription = \"strip the text of every title and body\"\n[task.ripple]\nmode = \"with\"\nwhy = \"every caller of clean_text\"\n[[task.ripple.nodes]]\nchanges = \"blog/api/posts.py::create_post\"\ntie = \"caller\"\n\n[[task]]\nkey = \"b\"\nunder = \"p\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\n\n[[task]]\nkey = \"c\"\nunder = \"u\"\nchanges = \"blog/feed.py::build_feed\"\ndescription = \"feed the ranked posts to the page\"\n"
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
                    "plan" => allowed.plan,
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
            "plan",
            &edit(
                &ctx,
                &id,
                &EditSpec {
                    plan: Some("Words for the plan.\n".to_string()),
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
fn nothing_hangs_on_a_leaf_or_a_ripple_and_a_ripple_has_no_words_of_its_own() {
    use crate::tasks::edit::{AddSpec, EditSpec, MoveTo, add, allows, edit, move_to};
    let (plan, named) = plan_to_edit();
    let id = |key: &str| named.iter().find(|(k, _)| k == key).unwrap().1.clone();
    let (part, leaf, other) = (id("p"), id("a"), id("c"));
    let ripple = plan.ripples(&leaf)[0].clone();
    let (code, you) = (code(), you());
    let ctx = ctx(&plan, &code, &you, Intent::New);
    // what the screens are told
    assert!(
        allows(&plan, &part).add && allows(&plan, &part).description && !allows(&plan, &part).why
    );
    // a leaf that writes has a description to edit and no why: a write has none
    let a_leaf = allows(&plan, &leaf);
    assert!(!a_leaf.add && a_leaf.description && !a_leaf.why && a_leaf.moves);
    let r = allows(&plan, &ripple);
    assert!(
        !r.add && !r.title && !r.description && !r.plan && !r.moves,
        "{r:?}"
    );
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
    let title = edit(
        &ctx,
        &ripple,
        &EditSpec {
            title: Some("x".to_string()),
            ..EditSpec::default()
        },
    );
    assert!(
        refused_with(&title, "no title, description or plan of its own"),
        "{:?}",
        reasons(&title)
    );
}

// ------------------------------------------------------------------------------------------------------------------ due

#[test]
fn a_date_in_a_plan_file_is_written_on_its_task_and_one_that_is_not_a_day_is_refused() {
    let text = "[[task]]\nkey = \"u\"\ntitle = \"Likes\"\ndescription = \"people can like a post\"\nunit = true\ndue = \"2026-12-20\"\n\n[[task]]\nkey = \"a\"\nunder = \"u\"\nchanges = \"blog/feed.py::rank_posts\"\ndescription = \"rank by the count of likes\"\ndue = \"2026-12-10\"\n";
    let c = run(text);
    accepted(&c);
    let unit = c.new.iter().find(|n| n.file.unit).unwrap();
    let leaf = c.new.iter().find(|n| n.file.has_write()).unwrap();
    assert_eq!(unit.file.due.as_deref(), Some("2026-12-20"));
    assert_eq!(leaf.file.due.as_deref(), Some("2026-12-10"));
    assert!(
        unit.file.print().contains("due = \"2026-12-20\"\n"),
        "{}",
        unit.file.print()
    );
    // a TOML date with no quotes is a day too
    let bare = text.replace("due = \"2026-12-20\"", "due = 2026-12-20");
    assert_eq!(
        run(&bare)
            .new
            .iter()
            .find(|n| n.file.unit)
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
    let unit = first.new.iter().find(|n| n.file.unit).unwrap().id.clone();
    let (code, you, agent) = (code(), you(), agent());
    let set = |ctx: &Ctx, text: &str| {
        crate::tasks::edit::edit(
            ctx,
            &unit,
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
                if id == unit {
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
    // a ripple has its leaf's
    let leaf = first
        .new
        .iter()
        .find(|n| n.file.has_write())
        .unwrap()
        .id
        .clone();
    let ripple_plan = {
        let mut files: Vec<_> = plan
            .depth_first()
            .into_iter()
            .map(|id| (id.clone(), plan.task(&id).unwrap().file.clone()))
            .collect();
        let mut ripple = TaskFile::parse(&format!(
            "type = \"ripple\"\nof = \"{leaf}\"\nmode = \"with\"\nwhy = \"x\"\nstate = \"todo\"\n[[touch]]\nrole = \"changes\"\nnode = \"blog/feed.py::build_feed\"\ntie = \"caller\"\n"
        ))
        .unwrap();
        ripple.state = Some(Stored::Todo);
        files.push((TaskId::parse("r001").unwrap(), ripple));
        fold(files)
    };
    let c = crate::tasks::edit::edit(
        &ctx(&ripple_plan, &code, &you, Intent::New),
        &TaskId::parse("r001").unwrap(),
        &crate::tasks::edit::EditSpec {
            due: Some("2026-12-20".to_string()),
            ..crate::tasks::edit::EditSpec::default()
        },
    );
    assert!(
        refused_with(&c, "a ripple has no date of its own"),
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
