//! A name looked up in the whole project (`docs/43-rust-driver.md` §4.1): what `Session::open` names when `Session` is no file. It is how a
//! method is typed in Rust, and it needs no index of its own: the search box asks on every keystroke, so a def is looked at closely only when
//! its qualname ends with the last piece of the name.

use vnoc_domain::qualname::{pieces, short_name, split_occurrence, type_of_piece};
use vnoc_domain::{LocationKey, RepoPath, occurrences};
use vnoc_driver_protocol::Def;

use super::Index;
use super::tree::reading_order;

impl Index {
    /// The defs `text` names, in the tree's reading order. The first of these that finds anything is the answer: the qualname is the text; the
    /// qualname ends with the text, whole pieces only; the same with each of the qualname's pieces reduced to its type (`Order::fmt` finds
    /// `<Order as Display>::fmt`). A trailing `#2` keeps only second twins. Several are all given: none is picked.
    pub fn named(&self, text: &str) -> Vec<LocationKey> {
        let (text, nth) = split_occurrence(text);
        let nth: Option<u32> = match nth.map(str::parse) {
            None => None,
            Some(Ok(n)) => Some(n),
            Some(Err(_)) => return Vec::new(),
        };
        let last = short_name(text);
        if last.is_empty() {
            return Vec::new();
        }
        let wanted = pieces(text);
        let mut found: [Vec<(&RepoPath, &Def, u32)>; 3] = Default::default();
        for (path, defs) in &self.files {
            if !defs.iter().any(|d| ends_with_piece(&d.qualname, last)) {
                continue;
            }
            let which = occurrences(defs.iter().map(|d| d.qualname.as_str()));
            for (def, occurrence) in defs.iter().zip(which) {
                if !ends_with_piece(&def.qualname, last) || nth.is_some_and(|n| n != occurrence) {
                    continue;
                }
                if let Some(tier) = tier(&def.qualname, text, &wanted) {
                    found[tier].push((path, def, occurrence));
                }
            }
        }
        let mut best = found
            .into_iter()
            .find(|tier| !tier.is_empty())
            .unwrap_or_default();
        // stable: the defs of one file stay in source order
        best.sort_by(|a, b| reading_order(a.0.as_str(), b.0.as_str()));
        best.into_iter()
            .filter_map(|(path, def, n)| {
                LocationKey::new(path.clone(), def.qualname.clone(), n).ok()
            })
            .collect()
    }
}

/// The cheap look: `qualname` is `last`, or ends with it after a `.` or a `::`.
fn ends_with_piece(qualname: &str, last: &str) -> bool {
    qualname
        .strip_suffix(last)
        .is_some_and(|front| front.is_empty() || front.ends_with(['.', ':']))
}

/// How well `qualname` answers to the name: 0 the same text, 1 the same last pieces, 2 the same once its own are reduced to their types.
fn tier(qualname: &str, text: &str, wanted: &[&str]) -> Option<usize> {
    if qualname == text {
        return Some(0);
    }
    let have = pieces(qualname);
    let end = &have[have.len().checked_sub(wanted.len())?..];
    if end == wanted {
        return Some(1);
    }
    end.iter()
        .zip(wanted)
        .all(|(have, wanted)| type_of_piece(have) == *wanted)
        .then_some(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use vnoc_driver_protocol::{DefKind, Position, Range};

    fn def(qualname: &str) -> Def {
        let at = |line| Position { line, character: 0 };
        Def {
            qualname: qualname.into(),
            name: short_name(qualname).into(),
            kind: DefKind::Function,
            parent: String::new(),
            parent_kind: None,
            range: Range {
                start: at(0),
                end: at(1),
            },
            params: vec![],
            id: None,
            syntax_error: false,
        }
    }

    fn index(files: &[(&str, &[&str])]) -> Index {
        Index::for_tests(
            files
                .iter()
                .map(|(path, names)| {
                    let path = RepoPath::new(*path).unwrap();
                    (path, names.iter().map(|n| def(n)).collect())
                })
                .collect(),
            vec![],
            vec![],
        )
    }

    fn named(index: &Index, text: &str) -> Vec<String> {
        index.named(text).iter().map(ToString::to_string).collect()
    }

    #[test]
    fn the_first_way_that_finds_anything_answers() {
        let index = index(&[
            ("a.rs", &["Session::open", "store::Session::open"]),
            (
                "b.rs",
                &[
                    "<Order as Display>::fmt",
                    "Wrapper<T>::new",
                    "S<u8>::m",
                    "S<u16>::m",
                    "outer::{fn}::inner",
                    "impl T for S",
                    "m::impl T for S",
                    "<S as T>::m",
                ],
            ),
            ("c.py", &["Cart.add", "run.<locals>.step"]),
        ]);
        let table: &[(&str, &[&str])] = &[
            // 1. the qualname is the text: the longer one is not added
            ("Session::open", &["a.rs::Session::open"]),
            // 2. it ends with the text, whole pieces only
            ("store::Session::open", &["a.rs::store::Session::open"]),
            ("ssion::open", &[]),
            ("{fn}::inner", &["b.rs::outer::{fn}::inner"]),
            ("outer::{fn}::inner", &["b.rs::outer::{fn}::inner"]),
            ("<S as T>::m", &["b.rs::<S as T>::m"]),
            ("m::impl T for S", &["b.rs::m::impl T for S"]),
            // 3. the qualname's pieces reduced to their types
            ("Order::fmt", &["b.rs::<Order as Display>::fmt"]),
            ("Wrapper::new", &["b.rs::Wrapper<T>::new"]),
            (
                "S::m",
                &["b.rs::S<u8>::m", "b.rs::S<u16>::m", "b.rs::<S as T>::m"],
            ),
            // never the text's
            ("S<u8>::m", &["b.rs::S<u8>::m"]),
            ("S<u32>::m", &[]),
            ("Order<T>::fmt", &[]),
            // the other languages' names are cut the same way
            ("Cart::add", &["c.py::Cart.add"]),
            // nothing: a path of modules, and a name that is not there
            ("index::Session::open", &[]),
            ("Session::close", &[]),
            ("Session::", &[]),
        ];
        for (text, want) in table {
            assert_eq!(named(&index, text), *want, "{text}");
        }
    }

    /// Twins are listed, `#2` chooses; the order is the tree's: folders first, then files by name, each file in source order.
    #[test]
    fn several_come_in_reading_order_and_a_number_chooses_a_twin() {
        let index = index(&[
            ("a.rs", &["S::m", "S::m"]),
            ("z/b.rs", &["S::m"]),
            ("B.rs", &["S::m"]),
        ]);
        assert_eq!(
            named(&index, "S::m"),
            ["z/b.rs::S::m", "a.rs::S::m", "a.rs::S::m#2", "B.rs::S::m"]
        );
        assert_eq!(named(&index, "S::m#2"), ["a.rs::S::m#2"]);
        assert!(named(&index, "S::m#3").is_empty());
        assert!(named(&index, "S::m#0").is_empty());
    }
}
