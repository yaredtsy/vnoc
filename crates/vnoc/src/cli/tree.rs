//! `vnoc tree [<node>…]` (03 §4): the structure of the project as rows, printed. The rows are `index::tree_view`'s; this file resolves the
//! starts (as `show` does), computes the `--where` set, and prints. Two spaces a level, no box drawing.

use std::collections::{HashMap, HashSet};

use serde::Serialize;
use serde_json::json;
use vnoc_domain::LocationKey;
use vnoc_search::matches;

use super::args::{Depth, KindArg, TreeArgs};
use super::nodes::{Lookup, NodeError, Target, expand, id_of, kind_word};
use super::out::{self, Render};
use super::project::open_from;
use super::{Failure, Format, Global, style};
use crate::index::{Counts, Kind, KindSel, Lookups, Node, Row, TreeOptions, tree_view};
use crate::tasks::address::Kind as PlannedKind;
use crate::tasks::ghosts::{self, GhostEntry};

pub async fn run(global: &Global, args: &TreeArgs) -> Result<(), Failure> {
    let opened = open_from(global).await?;
    let starts = if args.nodes.is_empty() {
        Vec::new()
    } else {
        expand(&args.nodes)?
    };
    let mut lookup = Lookup::new(&opened, starts.len());

    // the code a plan will make, put into the tree after the real children of what it stands in (`--planned`, `--planned-only`)
    let (planned, entries) = if args.planned || args.planned_only {
        let entries = {
            let index = opened.index.read().unwrap();
            ghosts::of_project(&opened.project, &index)
        };
        (
            graft(&mut lookup.tree, &entries, opened.project.prefix()),
            entries,
        )
    } else {
        (Planned::default(), Vec::new())
    };

    let kinds: Vec<KindSel> = args.kind.iter().map(|k| select(*k)).collect();
    let mut keep = args
        .where_
        .as_deref()
        .map(|query| wanted_ids(&lookup, query, &entries, opened.project.prefix()));
    if args.planned_only {
        // only what a plan will make: the ghosts that the query also finds, or all of them
        keep = Some(match keep {
            Some(found) => found.intersection(&planned.ids).cloned().collect(),
            None => planned.ids.clone(),
        });
    }
    // a filter asks which nodes, not how deep: with --where or --kind the depth is all, unless it is given
    let filtered = keep.is_some() || !kinds.is_empty();
    let depth = match args.depth {
        Some(Depth::Levels(n)) => Some(n),
        Some(Depth::All) => None,
        None if filtered => None,
        None => Some(2),
    };

    let index = &opened.index;
    let params = |node: &Node| {
        let key: LocationKey = node.id.parse().ok()?;
        index.read().unwrap().def_at(&key).map(|def| def.params)
    };
    let titles = |node: &Node| {
        lookup
            .docs_of(id_of(node))
            .into_iter()
            .map(|d| d.title)
            .collect::<Vec<_>>()
    };
    let lookups = Lookups {
        params: args
            .sig
            .then_some(&params as &dyn Fn(&Node) -> Option<Vec<String>>),
        titles: args
            .docs
            .then_some(&titles as &dyn Fn(&Node) -> Vec<String>),
    };
    let style = Style {
        flat: args.flat,
        lines: args.lines,
        filtered,
    };

    // where each start is: the root when none is named
    let mut failed = false;
    let mut remaining = args.limit;
    let mut printed = false;
    let mut all = Tree::new(style);
    // one start: its rows (printed at once in text; kept for the one JSON value otherwise)
    let mut one = |start: &Node| -> Result<Tree, Failure> {
        let options = TreeOptions {
            depth,
            kinds: (!kinds.is_empty()).then_some(&kinds[..]),
            keep: keep.as_ref(),
            limit: remaining,
            only_wanted: style.flat,
            parent_kind: lookup.tree.parent_kind_of(&start.id),
            ghosts: (!planned.ids.is_empty()).then_some(&planned.ids),
        };
        let view = tree_view(start, &options, &lookups);
        remaining = remaining.saturating_sub(view.rows.len());
        let part = Tree {
            rows: view
                .rows
                .into_iter()
                .map(|row| TreeRow {
                    mark: row
                        .planned
                        .then(|| planned.marks.get(&row.location).cloned())
                        .flatten(),
                    row,
                })
                .collect(),
            cut: view.cut,
            ..Tree::new(style)
        };
        if global.json {
            return Ok(part);
        }
        if let Some(format) = global.format {
            let lines: String = part
                .rows
                .iter()
                // a node that is not written has no place to paste into `show` and no file
                .filter(|row| !row.row.planned)
                .map(|row| match format {
                    Format::Id => format!("{}\n", row.row.location),
                    Format::Path => format!("{}\n", file_of(&row.row)),
                })
                .collect();
            out::raw(&lines)?;
        } else {
            let text = part.text(global.quiet);
            out::text(&if printed { format!("\n{text}") } else { text })?;
            printed = true;
        }
        Ok(part)
    };

    let merge = |all: &mut Tree, part: Tree| {
        all.rows.extend(part.rows);
        all.cut += part.cut;
    };
    if starts.is_empty() {
        let part = one(&lookup.tree)?;
        merge(&mut all, part);
    }
    for arg in &starts {
        match lookup.resolve(arg) {
            Ok(Target::Node(node)) => {
                let part = one(node)?;
                merge(&mut all, part);
            }
            Ok(Target::Missing(missing)) => {
                failed = true;
                let error = NodeError::new(
                    "missing",
                    format!(
                        "{} is Missing: there is no tree (vnoc show {} reads its docs)",
                        missing.was, missing.id
                    ),
                );
                all.report(arg, error, global);
            }
            // a node a plan will make is not in the index: found in the tree it was put into
            Err(error) => match planned.at(&lookup.tree, arg) {
                Some(node) => {
                    let part = one(node)?;
                    merge(&mut all, part);
                }
                None => {
                    failed = true;
                    all.report(arg, error, global);
                }
            },
        }
    }
    if global.json {
        out::json(&all)?;
    }
    if failed {
        Err(Failure::Reported)
    } else {
        Ok(())
    }
}

fn select(kind: KindArg) -> KindSel {
    match kind {
        KindArg::Folder => KindSel::Folder,
        KindArg::File => KindSel::File,
        KindArg::Class => KindSel::Class,
        KindArg::Function => KindSel::Function,
        KindArg::Method => KindSel::Method,
    }
}

/// The ids of the tree's nodes the query finds, by name or by one of their docs: doc 20's `matches`, asked once for every id. The ghosts put into the tree
/// are asked of their own corpus, and found by the same words.
fn wanted_ids(
    lookup: &Lookup,
    text: &str,
    entries: &[GhostEntry],
    prefix: &str,
) -> HashSet<String> {
    let query = vnoc_search::parse(text);
    for note in &query.notes {
        out::note(note);
    }
    let mut ids: Vec<&str> = Vec::new();
    let mut stack = vec![&lookup.tree];
    while let Some(node) = stack.pop() {
        // the opened folder itself is not in the corpus
        if node.id != "/" {
            ids.push(&node.id);
        }
        stack.extend(&node.children);
    }
    let hits = matches(lookup.corpus(), &query, None, &ids);
    let mut found: HashSet<String> = ids
        .into_iter()
        .zip(hits)
        .filter(|(_, hit)| *hit)
        .map(|(id, _)| id.to_string())
        .collect();
    if !entries.is_empty() {
        let (corpus, of) = crate::search::ghost_corpus(entries, prefix);
        let ghost_ids: Vec<String> = of
            .iter()
            .map(|&at| entries[at].address.to_string())
            .collect();
        let refs: Vec<&str> = ghost_ids.iter().map(String::as_str).collect();
        let hits = matches(&corpus, &query, None, &refs);
        found.extend(
            ghost_ids
                .iter()
                .zip(hits)
                .filter(|(_, hit)| *hit)
                .map(|(id, _)| id.clone()),
        );
    }
    found
}

/// What the plan says of a ghost row.
#[derive(Serialize, Clone)]
struct Mark {
    /// the leaf that creates it: its id, as `vnoc task show` takes it
    task: Option<String>,
    number: Option<String>,
    /// `planned · 1.1.3`
    words: String,
    who: Option<String>,
    /// what it is for: the why of the leaf
    why: Option<String>,
}

/// The ghosts that were put into the tree: their ids, and what the plan says of each by the place a row has.
#[derive(Default)]
struct Planned {
    ids: HashSet<String>,
    marks: HashMap<String, Mark>,
}

impl Planned {
    /// The ghost an argument names: its id, as a path or `path::name`, when it was put into the tree.
    fn at<'t>(&self, tree: &'t Node, arg: &str) -> Option<&'t Node> {
        let want = arg.trim_end_matches('/');
        fn find<'t>(node: &'t Node, ids: &HashSet<String>, want: &str) -> Option<&'t Node> {
            if ids.contains(&node.id) && node.id == want {
                return Some(node);
            }
            node.children.iter().find_map(|c| find(c, ids, want))
        }
        find(tree, &self.ids, want)
    }
}

fn find_mut<'t>(node: &'t mut Node, id: &str) -> Option<&'t mut Node> {
    if node.id == id {
        return Some(node);
    }
    node.children.iter_mut().find_map(|c| find_mut(c, id))
}

/// Puts the ghosts into `tree`, each after the real children of the node it stands in, in the plan's order (`entries` is in it, a ghost's parent first).
/// A ghost outside the opened folder, or whose parent is nowhere in the tree, is left out.
fn graft(tree: &mut Node, entries: &[GhostEntry], prefix: &str) -> Planned {
    let mut planned = Planned::default();
    for entry in entries {
        let repo_path = entry.address.path.as_str();
        let path = if prefix.is_empty() {
            repo_path.to_string()
        } else {
            match repo_path
                .strip_prefix(prefix)
                .and_then(|p| p.strip_prefix('/'))
            {
                Some(rest) => rest.to_string(),
                None => continue,
            }
        };
        let kind = match &entry.kind {
            PlannedKind::Folder => Kind::Folder,
            PlannedKind::File => Kind::File,
            PlannedKind::Class => Kind::Class,
            PlannedKind::Function => Kind::Function,
            PlannedKind::Other(_) => continue,
        };
        let id = entry.address.to_string();
        let Some(parent) = find_mut(tree, &entry.parent_id(prefix)) else {
            continue;
        };
        let node = Node {
            id: id.clone(),
            kind,
            name: entry.name.clone(),
            path,
            qualname: entry.address.name.clone(),
            range: None,
            syntax_error: false,
            node_id: None,
            docs: 0,
            link: None,
            children: Vec::new(),
        };
        let mut words = entry.words();
        if let Some(who) = &entry.who {
            words.push_str(&format!(" · {who}"));
        }
        planned.marks.insert(
            node.location(),
            Mark {
                task: entry.leaf.as_ref().map(ToString::to_string),
                number: entry.numbers.first().cloned(),
                words,
                who: entry.who.clone(),
                why: entry.line.clone(),
            },
        );
        planned.ids.insert(id);
        parent.children.push(node);
    }
    planned
}

/// The source file of a row: the part of its location before `::`.
fn file_of(row: &Row) -> &str {
    row.location.split("::").next().unwrap_or(&row.location)
}

/// How the text of a tree is laid out (none of it is in the JSON).
#[derive(Clone, Copy)]
struct Style {
    flat: bool,
    lines: bool,
    /// a filter was given: an empty answer says no node matches
    filtered: bool,
}

/// What `tree` answers: the rows in order, flat with their depth, and how many the limit left out.
#[derive(Serialize)]
struct Tree {
    schema: u32,
    command: &'static str,
    rows: Vec<TreeRow>,
    cut: usize,
    /// arguments that named nothing, when some did not (the text has them on standard error, in place)
    #[serde(skip_serializing_if = "Vec::is_empty")]
    errors: Vec<serde_json::Value>,
    #[serde(skip)]
    style: Style,
}

/// A row of the tree, and for a node a plan will make, what the plan says of it.
#[derive(Serialize)]
struct TreeRow {
    #[serde(flatten)]
    row: Row,
    #[serde(flatten)]
    mark: Option<Mark>,
}

impl Tree {
    fn new(style: Style) -> Tree {
        Tree {
            schema: 1,
            command: "tree",
            rows: Vec::new(),
            cut: 0,
            errors: Vec::new(),
            style,
        }
    }

    /// An argument that named nothing: its sentence on standard error in place, or an entry of `errors` with `--json`.
    fn report(&mut self, arg: &str, error: NodeError, global: &Global) {
        if global.json {
            self.errors
                .push(json!({ "arg": arg, "error": error.json() }));
        } else {
            error.print();
        }
    }
}

/// `1 file`, `3 files`: the number grouped by thousands, and bold in a terminal.
fn plural(n: usize, one: &str, many: &str) -> String {
    style::count(n, one, many)
}

/// `4 files · 3 classes · 31 functions · 6 docs inside`, with no part that is 0. The docs are those of the nodes **below**, so they are not read as
/// the node's own, which a row says with `· 2 docs` (a node's own docs follow the counts: `1 class · 3 functions · 2 docs`).
fn counts_text(c: &Counts) -> String {
    let docs = (c.docs > 0).then(|| format!("{} inside", plural(c.docs, "doc", "docs")));
    [
        (c.folders, "folder", "folders"),
        (c.files, "file", "files"),
        (c.classes, "class", "classes"),
        (c.functions, "function", "functions"),
    ]
    .iter()
    .filter(|(n, _, _)| *n > 0)
    .map(|(n, one, many)| plural(*n, one, many))
    .chain(docs)
    .collect::<Vec<_>>()
    .join(" · ")
}

impl Tree {
    fn row_text(&self, line: &TreeRow) -> String {
        let row = &line.row;
        // the row's parts, after the name: what is below it, its lines, then its own docs. One rule for the separators: a part after the first is
        // introduced by ` · `, and the node's own docs always are (`· 2 docs`, also when they are the only part)
        let mut parts: Vec<String> = Vec::new();
        if let Some(counts) = &row.counts {
            parts.push(counts_text(counts));
        }
        if self.style.lines
            && let Some([a, b]) = row.lines
        {
            parts.push(style::paint(style::dim(), format!("{a}-{b}")));
        }
        let params = row
            .params
            .as_ref()
            .map(|p| format!("({})", p.join(", ")))
            .unwrap_or_default();
        let mut tail = parts.join(" · ");
        if row.docs > 0 {
            let own = plural(row.docs, "doc", "docs");
            tail.push_str(&if tail.is_empty() {
                format!("· {own}")
            } else {
                format!(" · {own}")
            });
        }
        if let Some(mark) = &line.mark {
            // what the plan says of a node that is not written: the state and the leaf
            tail.push_str(&format!(
                "{}{}",
                if tail.is_empty() { "" } else { " · " },
                style::paint(style::dim(), &mark.words)
            ));
        }
        if !tail.is_empty() {
            tail.insert_str(0, "  ");
        }
        if self.style.flat {
            // the location, then what else there is: no indent, so each line stands alone
            let sig = if params.is_empty() {
                String::new()
            } else {
                format!("  {params}")
            };
            let titles = if row.titles.is_empty() {
                String::new()
            } else {
                format!(": {}", row.titles.join(" | "))
            };
            return format!(
                "{}  {}{sig}{tail}{titles}\n",
                style::paint(style::dim(), kind_word(row.kind)),
                style::paint(style::location(), &row.location)
            );
        }
        let indent = if row.planned {
            // dashed: a node that is not in the code
            format!(
                "{}{} ",
                "  ".repeat(row.depth),
                style::paint(style::dim(), "┄")
            )
        } else {
            "  ".repeat(row.depth)
        };
        let label = match row.kind {
            Kind::Folder => format!("{}/", row.name),
            Kind::File => row.name.clone(),
            Kind::Class => format!("{} {}", style::paint(style::dim(), "class"), row.name),
            Kind::Function => format!("{}{params}", row.name),
        };
        let mut text = format!("{indent}{label}{tail}\n");
        let indent = "  ".repeat(row.depth);
        for title in &row.titles {
            text.push_str(&format!(
                "{indent}  {} {}\n",
                style::paint(style::dim(), "doc:"),
                style::paint(style::title(), title)
            ));
        }
        text
    }
}

impl Render for Tree {
    fn text(&self, quiet: bool) -> String {
        let mut text: String = self.rows.iter().map(|row| self.row_text(row)).collect();
        if self.rows.is_empty() && self.cut == 0 && self.style.filtered {
            text.push_str("no nodes match\n");
        }
        if self.cut > 0 {
            let rows = if self.cut == 1 { "row" } else { "rows" };
            let cut = style::grouped(self.cut);
            let said = if quiet {
                format!("… {cut} more {rows}")
            } else {
                format!("… {cut} more {rows} (narrow with a path, --depth or --where)")
            };
            text.push_str(&format!("{}\n", style::paint(style::dim(), said)));
        }
        text
    }
}
