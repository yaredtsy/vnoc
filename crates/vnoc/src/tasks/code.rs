//! Whether a node exists: the one question the module asks of the code (`docs/29-tasks/build/01-order.md` §2, `build/03` TK3, `model/02` §7).
//!
//! Everything in `tasks/` that needs to know whether an address is in the code asks a [`Code`], and nothing else. [`IndexCode`] is the one
//! implementation that touches the index (and, for a node's text and for `named_in`, the files the index was made from); [`ListCode`] is a list of
//! addresses, for tests. Nothing computed (`ghost_tree`, `compute`, `told`) reads a disk: it is given a `&dyn Code`.
//!
//! The geometry of addresses is here too, because every file of TK3 needs it: the chain of nodes above an address ([`chain`]), which node is
//! inside which ([`inside`]), a name split into the classes it sits in ([`split_name`]).

use std::collections::BTreeMap;

use regex::Regex;
use vnoc_domain::{LocationKey, NodeId, RepoPath};

use super::address::{Address, Kind};
use crate::grep::grep;
use crate::index::{Index, Kind as TreeKind, Node};
use crate::node_ref::{Found as Resolved, NodeRef};
use crate::project::Project;
use crate::source::read_text;

/// What is at an address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Found {
    /// the node is in the code; `id` is its permanent ID when it has one, `lines` its first and last line (1-based) when it is a def
    Here {
        kind: Kind,
        id: Option<NodeId>,
        lines: Option<(u32, u32)>,
    },
    /// not there, and these are near it: what the plan may have meant
    Near(Vec<Address>),
    Nothing,
}

impl Found {
    pub fn is_here(&self) -> bool {
        matches!(self, Found::Here { .. })
    }
}

/// The code, as tasks see it.
pub trait Code {
    /// Is there a node at this address? With an ID, the ID is asked first, then the exact address (tours D6's two checks).
    fn find(&self, address: &Address, id: Option<&NodeId>) -> Found;
    /// The text of the node: a def's lines, a file's text. `None` for a folder and for what is not there.
    fn text(&self, address: &Address) -> Option<String>;
    /// The nodes whose text has `name` as a whole word.
    fn named_in(&self, name: &str) -> Vec<Address>;
    /// The functions and classes inside a file or a folder (`model/01` §3: removing a file or a folder removes everything in it): a class, its methods,
    /// the functions nested in a function. Never the node itself and never a file or a folder. Written once: the order of a removal and TK5's
    /// `still-used` both ask it.
    fn nodes_in(&self, address: &Address) -> Vec<Address>;
    /// The functions and classes with this name (`Post.body`, `save_like`) in any file: what `similar` looks for (`model/02` §5). The index's names.
    fn nodes_named(&self, name: &str) -> Vec<Address>;
}

// ------------------------------------------------------------------------------------------------------------------ geometry

/// The extensions a language driver outlines (`model/01` §3, *What a node is, in each language*): a function or a class can be named only in these.
const DRIVER_EXTENSIONS: &[&str] = &[
    "py", "bend", "ts", "tsx", "mts", "cts", "js", "jsx", "mjs", "cjs",
];

/// Whether the file has a driver, so that a function or a class can be named in it.
pub fn has_driver(path: &RepoPath) -> bool {
    crate::driver_host::extension_of(path.as_str()).is_some_and(|e| DRIVER_EXTENSIONS.contains(&e))
}

/// The kind of an address when nothing says: a name is a function; a path with an extension is a file, else a folder.
pub fn infer_kind(address: &Address) -> Kind {
    if address.name.is_some() {
        Kind::Function
    } else if crate::driver_host::extension_of(address.path.as_str()).is_some() {
        Kind::File
    } else {
        Kind::Folder
    }
}

/// The name `C.m` as the classes it sits in and itself: `["C", "C.m"]`. A dot inside quotes, brackets or `<…>` does not split
/// (`api."my-key"`, `C.[Symbol.iterator]`, `outer.<locals>.inner`). A name with `<locals>` in it is one piece: what is above a nested function is
/// a function, not a class.
pub fn split_name(name: &str) -> Vec<String> {
    let (mut depth, mut quote) = (0i32, None::<char>);
    let mut cuts: Vec<usize> = Vec::new();
    for (at, c) in name.char_indices() {
        match (quote, c) {
            (Some(q), c) if c == q => quote = None,
            (Some(_), _) => {}
            (None, '"' | '\'' | '`') => quote = Some(c),
            (None, '[' | '(' | '<' | '{') => depth += 1,
            (None, ']' | ')' | '>' | '}') => depth -= 1,
            (None, '.') if depth == 0 => cuts.push(at),
            _ => {}
        }
    }
    if name.contains("<locals>") {
        return vec![name.to_string()];
    }
    let mut out: Vec<String> = cuts.iter().map(|&at| name[..at].to_string()).collect();
    out.push(name.to_string());
    out
}

/// The chain of nodes from the top of the project down to the node: each folder, the file, each class it sits in, and the node itself last. The kind of
/// the last is `kind`; a path with a name has a file at its end, and every piece of a name but the last is a class.
pub fn chain(address: &Address, kind: &Kind) -> Vec<(Address, Kind)> {
    let mut out = Vec::new();
    let segments: Vec<&str> = address.path.as_str().split('/').collect();
    for (i, _) in segments.iter().enumerate() {
        let last = i + 1 == segments.len();
        let Ok(path) = RepoPath::new(segments[..=i].join("/")) else {
            continue;
        };
        let k = match (last, &address.name) {
            (false, _) => Kind::Folder,
            (true, Some(_)) => Kind::File,
            (true, None) => kind.clone(),
        };
        out.push((Address { path, name: None }, k));
    }
    if let Some(name) = &address.name {
        let parts = split_name(name);
        for (i, part) in parts.iter().enumerate() {
            let last = i + 1 == parts.len();
            out.push((
                Address {
                    path: address.path.clone(),
                    name: Some(part.clone()),
                },
                if last { kind.clone() } else { Kind::Class },
            ));
        }
    }
    out
}

/// How two addresses lie to each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lie {
    Same,
    /// the first is inside the second: a function in its file, a file in its folder
    FirstInSecond,
    SecondInFirst,
    Apart,
}

/// Whether `inner` is strictly inside `outer`.
pub fn inside(inner: &Address, outer: &Address) -> bool {
    match (&inner.name, &outer.name) {
        // under a folder or a file: the path says it
        (_, None) => {
            let (i, o) = (inner.path.as_str(), outer.path.as_str());
            (i != o && i.starts_with(o) && i[o.len()..].starts_with('/'))
                || (i == o && inner.name.is_some())
        }
        // inside a class or a function: the same file, the name begins with the outer's
        (Some(i), Some(o)) => {
            inner.path == outer.path
                && i.len() > o.len()
                && i.starts_with(o.as_str())
                && matches!(i.as_bytes()[o.len()], b'.')
        }
        (None, Some(_)) => false,
    }
}

pub fn lie(a: &Address, b: &Address) -> Lie {
    if a == b {
        Lie::Same
    } else if inside(a, b) {
        Lie::FirstInSecond
    } else if inside(b, a) {
        Lie::SecondInFirst
    } else {
        Lie::Apart
    }
}

/// A regular expression for `name` as a whole word: a word character at an edge of the name may not touch another one.
pub fn whole_word(name: &str) -> Option<Regex> {
    if name.is_empty() {
        return None;
    }
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    let before = if word(name.chars().next()) { r"\b" } else { "" };
    let after = if word(name.chars().next_back()) {
        r"\b"
    } else {
        ""
    };
    Regex::new(&format!("{before}{}{after}", regex::escape(name))).ok()
}

// ------------------------------------------------------------------------------------------------------------------ a list, for tests

/// A list of addresses, with their kind and, when a test needs it, their text. No disk, no driver.
#[derive(Debug, Clone, Default)]
pub struct ListCode {
    nodes: BTreeMap<Address, (Kind, Option<String>)>,
}

impl ListCode {
    pub fn new() -> ListCode {
        ListCode::default()
    }

    /// One line for each node: `address`, or `address | its text`, or `kind address` with the kind one of `file`, `folder`, `class`, `function`.
    /// Without a kind it is read from the address (a name is a function, a path with an extension is a file, else a folder). What is above a node is
    /// added with it: the folders, the file, and the classes of a dotted name.
    pub fn parse(text: &str) -> ListCode {
        let mut list = ListCode::new();
        for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let (head, body) = match line.split_once('|') {
                Some((h, b)) => (h.trim(), Some(b.trim().to_string())),
                None => (line, None),
            };
            let (kind, address) = match head.split_once(' ') {
                Some((k, a)) if matches!(k, "file" | "folder" | "class" | "function") => {
                    (Some(Kind::parse(k)), a.trim())
                }
                _ => (None, head),
            };
            let address = Address::parse(address).unwrap_or_else(|e| panic!("{line}: {e}"));
            let kind = kind.unwrap_or_else(|| infer_kind(&address));
            for (above, k) in chain(&address, &kind) {
                if above == address {
                    list.nodes
                        .insert(address.clone(), (kind.clone(), body.clone()));
                } else {
                    list.nodes.entry(above).or_insert((k, None));
                }
            }
        }
        list
    }

    /// The addresses in the list, in order.
    pub fn addresses(&self) -> Vec<Address> {
        self.nodes.keys().cloned().collect()
    }
}

impl Code for ListCode {
    fn find(&self, address: &Address, _id: Option<&NodeId>) -> Found {
        if let Some((kind, _)) = self.nodes.get(address) {
            return Found::Here {
                kind: kind.clone(),
                id: None,
                lines: None,
            };
        }
        // near: the same last name somewhere else
        let last = |a: &Address| {
            a.name.as_deref().and_then(|n| {
                split_name(n)
                    .pop()
                    .map(|full| full.rsplit('.').next().unwrap_or(&full).to_lowercase())
            })
        };
        let near: Vec<Address> = match last(address) {
            Some(want) => self
                .nodes
                .keys()
                .filter(|a| last(a).as_deref() == Some(want.as_str()))
                .cloned()
                .collect(),
            None => Vec::new(),
        };
        if near.is_empty() {
            Found::Nothing
        } else {
            Found::Near(near)
        }
    }

    fn text(&self, address: &Address) -> Option<String> {
        self.nodes.get(address)?.1.clone()
    }

    fn named_in(&self, name: &str) -> Vec<Address> {
        let Some(re) = whole_word(name) else {
            return Vec::new();
        };
        self.nodes
            .iter()
            .filter(|(_, (_, text))| text.as_deref().is_some_and(|t| re.is_match(t)))
            .map(|(a, _)| a.clone())
            .collect()
    }

    fn nodes_in(&self, address: &Address) -> Vec<Address> {
        self.nodes
            .iter()
            .filter(|(a, (kind, _))| {
                matches!(kind, Kind::Function | Kind::Class) && inside(a, address)
            })
            .map(|(a, _)| a.clone())
            .collect()
    }

    fn nodes_named(&self, name: &str) -> Vec<Address> {
        self.nodes
            .iter()
            .filter(|(a, (kind, _))| {
                matches!(kind, Kind::Function | Kind::Class) && a.name.as_deref() == Some(name)
            })
            .map(|(a, _)| a.clone())
            .collect()
    }
}

// ------------------------------------------------------------------------------------------------------------------ the index

/// The code as the index has it. The one file of `tasks/` that touches the index.
pub struct IndexCode<'a> {
    project: &'a Project,
    index: &'a Index,
}

impl<'a> IndexCode<'a> {
    pub fn new(project: &'a Project, index: &'a Index) -> IndexCode<'a> {
        IndexCode { project, index }
    }

    /// The reference an address is looked up by.
    fn reference(address: &Address) -> NodeRef {
        match &address.name {
            Some(rest) => NodeRef::Location {
                path: address.path.to_string(),
                rest: rest.clone(),
            },
            None => NodeRef::Path(address.path.to_string()),
        }
    }

    /// What the tree's id of a found node is: a def (`path::qualname#n`) or a path.
    fn here(&self, tree_id: &str) -> Found {
        if tree_id.contains("::") {
            let Ok(location) = tree_id.parse::<LocationKey>() else {
                return Found::Nothing;
            };
            let Some(def) = self.index.def_at(&location) else {
                return Found::Nothing;
            };
            return Found::Here {
                kind: match def.kind {
                    vnoc_driver_protocol::DefKind::Class => Kind::Class,
                    vnoc_driver_protocol::DefKind::Function => Kind::Function,
                },
                id: self.index.node_at(&location),
                lines: Some((def.range.start.line + 1, def.range.end.line + 1)),
            };
        }
        let Ok(path) = RepoPath::new(tree_id) else {
            return Found::Nothing;
        };
        if self.index.is_folder(&path) {
            Found::Here {
                kind: Kind::Folder,
                id: self.index.folder_id(&path),
                lines: None,
            }
        } else if self.index.is_file(&path) {
            Found::Here {
                kind: Kind::File,
                id: self.index.file_id(&path),
                lines: None,
            }
        } else {
            Found::Nothing
        }
    }

    /// The address a tree id names, as a plan writes it: the repo path, and the qualname with `#n` from the second occurrence.
    fn address_of(&self, location: &str) -> Option<Address> {
        let (path, name) = match location.split_once("::") {
            Some((p, n)) => (p, Some(n.to_string())),
            None => (location, None),
        };
        if path == "." || path.is_empty() {
            return None;
        }
        let path = self.project.repo_path(path).ok()?;
        Some(Address { path, name })
    }
}

impl Code for IndexCode<'_> {
    fn find(&self, address: &Address, id: Option<&NodeId>) -> Found {
        // the ID first: it follows a rename; then the exact address
        if let Some(id) = id
            && let Resolved::Node(tree_id) = self.index.resolve_ref(self.project, &NodeRef::Id(*id))
        {
            let found = self.here(&tree_id);
            if found.is_here() {
                return found;
            }
        }
        match self
            .index
            .resolve_ref(self.project, &Self::reference(address))
        {
            Resolved::Node(tree_id) => self.here(&tree_id),
            _ => {
                // near: a file with the same name elsewhere
                let name = address.path.as_str().rsplit('/').next().unwrap_or("");
                let near: Vec<Address> = self
                    .index
                    .files_named(name)
                    .into_iter()
                    .filter(|p| *p != address.path)
                    .map(|path| Address { path, name: None })
                    .collect();
                if near.is_empty() {
                    Found::Nothing
                } else {
                    Found::Near(near)
                }
            }
        }
    }

    fn text(&self, address: &Address) -> Option<String> {
        let Found::Here { kind, lines, .. } = self.find(address, None) else {
            return None;
        };
        if kind == Kind::Folder {
            return None;
        }
        let text = read_text(&self.project.git_root().join(address.path.as_str())).ok()?;
        match lines {
            Some((from, to)) => Some(
                text.lines()
                    .skip(from as usize - 1)
                    .take((to - from + 1) as usize)
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
            None => Some(text),
        }
    }

    fn named_in(&self, name: &str) -> Vec<Address> {
        let Some(re) = whole_word(name) else {
            return Vec::new();
        };
        grep(self.project, self.index, &re, &[])
            .nodes
            .iter()
            .filter_map(|hit| self.address_of(&hit.location))
            .collect()
    }

    fn nodes_in(&self, address: &Address) -> Vec<Address> {
        fn walk(node: &Node, out: &mut Vec<String>) {
            if matches!(node.kind, TreeKind::Class | TreeKind::Function) {
                out.push(node.id.clone());
            }
            for child in &node.children {
                walk(child, out);
            }
        }
        // the tree has the defs of the files the driver outlined, in the order of the code, each as `path::qualname#n`
        let tree = self.index.tree(&self.project.name(), self.project.prefix());
        let mut ids = Vec::new();
        walk(&tree, &mut ids);
        ids.iter()
            .filter_map(|id| self.address_of(id))
            .filter(|a| inside(a, address))
            .collect()
    }

    fn nodes_named(&self, name: &str) -> Vec<Address> {
        fn walk(node: &Node, out: &mut Vec<String>) {
            if matches!(node.kind, TreeKind::Class | TreeKind::Function) {
                out.push(node.id.clone());
            }
            for child in &node.children {
                walk(child, out);
            }
        }
        let tree = self.index.tree(&self.project.name(), self.project.prefix());
        let mut ids = Vec::new();
        walk(&tree, &mut ids);
        ids.iter()
            .filter_map(|id| self.address_of(id))
            .filter(|a| a.name.as_deref() == Some(name))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn a(text: &str) -> Address {
        Address::parse(text).unwrap()
    }

    #[test]
    fn a_name_is_split_into_the_classes_it_sits_in() {
        assert_eq!(split_name("f"), vec!["f"]);
        assert_eq!(split_name("C.m"), vec!["C", "C.m"]);
        assert_eq!(split_name("A.B.m"), vec!["A", "A.B", "A.B.m"]);
        assert_eq!(split_name("C.#secret"), vec!["C", "C.#secret"]);
        assert_eq!(
            split_name("C.[Symbol.iterator]"),
            vec!["C", "C.[Symbol.iterator]"]
        );
        assert_eq!(split_name("api.\"my.key\""), vec!["api", "api.\"my.key\""]);
        assert_eq!(
            split_name("outer.<locals>.inner"),
            vec!["outer.<locals>.inner"],
            "what is above a nested function is a function: one piece"
        );
    }

    #[test]
    fn the_chain_goes_from_the_top_folder_to_the_node() {
        let kinds = |text: &str, kind: Kind| -> Vec<(String, String)> {
            chain(&a(text), &kind)
                .into_iter()
                .map(|(a, k)| (a.to_string(), k.as_str().to_string()))
                .collect()
        };
        let want = |list: &[(&str, &str)]| -> Vec<(String, String)> {
            list.iter()
                .map(|(a, k)| (a.to_string(), k.to_string()))
                .collect()
        };
        assert_eq!(
            kinds("app/models/cart.py::Cart.total", Kind::Function),
            want(&[
                ("app", "folder"),
                ("app/models", "folder"),
                ("app/models/cart.py", "file"),
                ("app/models/cart.py::Cart", "class"),
                ("app/models/cart.py::Cart.total", "function"),
            ])
        );
        assert_eq!(
            kinds("app/discounts", Kind::Folder),
            want(&[("app", "folder"), ("app/discounts", "folder")])
        );
        assert_eq!(
            kinds("app/discounts/store.py", Kind::File),
            want(&[
                ("app", "folder"),
                ("app/discounts", "folder"),
                ("app/discounts/store.py", "file")
            ])
        );
    }

    #[test]
    fn what_is_inside_what() {
        let cases = [
            ("a/b.py::f", "a/b.py", true),
            ("a/b.py", "a", true),
            ("a/b.py::f", "a", true),
            ("a/b.py::C.m", "a/b.py::C", true),
            ("a/b.py::Cx", "a/b.py::C", false),
            ("a/b.py::f", "a/b.py::f", false),
            ("ab/c.py", "a", false),
            ("a/b.py", "a/b.py::f", false),
            ("a/b.py::f", "a/c.py", false),
        ];
        for (inner, outer, want) in cases {
            assert_eq!(inside(&a(inner), &a(outer)), want, "{inner} in {outer}");
        }
    }

    #[test]
    fn a_list_knows_what_is_above_a_node_and_finds_by_whole_word() {
        let code = ListCode::parse(
            "blog/store/posts.py::save_post | def save_post(post): return post.body\n\
             blog/models/post.py::Post.body\n\
             blog/feed.py::rank_posts | sorted by likes_post_count",
        );
        let here = |t: &str| code.find(&a(t), None).is_here();
        assert!(here("blog"));
        assert!(here("blog/store"));
        assert!(
            here("blog/models/post.py::Post"),
            "the class of a dotted name is there"
        );
        assert!(here("blog/models/post.py::Post.body"));
        assert!(!here("blog/store/likes.py"));
        assert_eq!(
            code.find(&a("blog/models/post.py::Post"), None),
            Found::Here {
                kind: Kind::Class,
                id: None,
                lines: None
            }
        );
        assert_eq!(
            code.named_in("post"),
            vec![a("blog/store/posts.py::save_post")]
        );
        assert_eq!(
            code.named_in("save_post"),
            vec![a("blog/store/posts.py::save_post")]
        );
        assert_eq!(
            code.named_in("likes"),
            Vec::<Address>::new(),
            "a part of a word is not the word"
        );
        assert_eq!(
            code.text(&a("blog/feed.py::rank_posts")).as_deref(),
            Some("sorted by likes_post_count")
        );
        assert_eq!(code.find(&a("blog/feed.py::rank"), None), Found::Nothing);
        assert_eq!(
            code.find(&a("blog/other.py::rank_posts"), None),
            Found::Near(vec![a("blog/feed.py::rank_posts")])
        );
    }

    #[test]
    fn the_nodes_in_a_file_or_a_folder_are_its_functions_and_classes_and_nothing_else() {
        let code = ListCode::parse(
            "blog/legacy/counts.py::old_count\n\
             blog/legacy/counts.py::Counter.add\n\
             blog/legacy/more.py::more\n\
             blog/legacy/notes.md\n\
             blog/text.py::clean_text",
        );
        let at = |t: &str| {
            code.nodes_in(&a(t))
                .iter()
                .map(Address::to_string)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            at("blog/legacy/counts.py"),
            vec![
                "blog/legacy/counts.py::Counter",
                "blog/legacy/counts.py::Counter.add",
                "blog/legacy/counts.py::old_count"
            ],
            "a class and its method, and a function"
        );
        assert_eq!(
            at("blog/legacy"),
            vec![
                "blog/legacy/counts.py::Counter",
                "blog/legacy/counts.py::Counter.add",
                "blog/legacy/counts.py::old_count",
                "blog/legacy/more.py::more"
            ],
            "every file of the folder, and not the file no driver reads"
        );
        assert_eq!(
            at("blog/legacy/counts.py::Counter"),
            vec!["blog/legacy/counts.py::Counter.add"]
        );
        assert_eq!(at("blog/legacy/counts.py::old_count"), Vec::<String>::new());
        assert_eq!(at("blog/legacy/notes.md"), Vec::<String>::new());
        assert_eq!(
            at("blog/missing"),
            Vec::<String>::new(),
            "a folder that is not there"
        );
        assert_eq!(
            at("blog/leg"),
            Vec::<String>::new(),
            "a part of a name is not the folder"
        );
    }

    /// A project on disk with a folder `pkg` of two files, and the index a driver would make of it; `pkg/a.py` defines `K.m` twice.
    fn project_on_disk(label: &str) -> (Project, Index) {
        use vnoc_driver_protocol::{Def, DefKind, Position, Range};
        let def = |qualname: &str, kind: DefKind, from: u32, to: u32| {
            let at = |line| Position { line, character: 0 };
            Def {
                qualname: qualname.into(),
                name: qualname.rsplit('.').next().unwrap().into(),
                kind,
                parent: String::new(),
                parent_kind: None,
                range: Range {
                    start: at(from),
                    end: at(to),
                },
                params: vec![],
                id: None,
                syntax_error: false,
            }
        };
        let root = std::env::temp_dir().join(format!("vnoc-code-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        crate::testdir::remove_at_end(&root);
        std::fs::create_dir_all(root.join("pkg")).unwrap();
        std::fs::write(root.join("top.py"), "def top():\n    return 1\n").unwrap();
        std::fs::write(
            root.join("pkg/a.py"),
            "class K:\n    def m(self):\n        return 1\n    def m(self):\n        return 2\n",
        )
        .unwrap();
        std::fs::write(root.join("pkg/b.py"), "def b():\n    return a_name()\n").unwrap();
        let path = |p: &str| RepoPath::new(p).unwrap();
        let index = Index::for_tests(
            vec![
                (path("top.py"), vec![def("top", DefKind::Function, 0, 1)]),
                (
                    path("pkg/a.py"),
                    vec![
                        def("K", DefKind::Class, 0, 4),
                        def("K.m", DefKind::Function, 1, 2),
                        def("K.m", DefKind::Function, 3, 4),
                    ],
                ),
                (path("pkg/b.py"), vec![def("b", DefKind::Function, 0, 1)]),
            ],
            vec![],
            vec![path("pkg")],
        );
        (Project::open(&root).unwrap(), index)
    }

    #[test]
    fn the_index_gives_the_nodes_in_a_file_and_in_a_folder_with_a_second_definition_as_number_two()
    {
        let (project, index) = project_on_disk("nodes-in");
        let code = IndexCode::new(&project, &index);
        let at = |t: &str| {
            code.nodes_in(&a(t))
                .iter()
                .map(Address::to_string)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            at("pkg/a.py"),
            vec!["pkg/a.py::K", "pkg/a.py::K.m", "pkg/a.py::K.m#2"]
        );
        assert_eq!(
            at("pkg"),
            vec![
                "pkg/a.py::K",
                "pkg/a.py::K.m",
                "pkg/a.py::K.m#2",
                "pkg/b.py::b"
            ],
            "the folder, in the order of the code: and not `top.py`"
        );
        assert_eq!(at("pkg/a.py::K"), vec!["pkg/a.py::K.m", "pkg/a.py::K.m#2"]);
        assert_eq!(at("pkg/b.py::b"), Vec::<String>::new());
        assert_eq!(at("nothing"), Vec::<String>::new());
        // the addresses are the ones `find` answers to
        for node in code.nodes_in(&a("pkg")) {
            assert!(code.find(&node, None).is_here(), "{node}");
        }
    }
}
