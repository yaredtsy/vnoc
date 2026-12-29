//! Cutting a qualified name into its pieces, and so into its short name (`docs/43-rust-driver.md` §4.1). A qualname is opaque to the core
//! everywhere else: this is for a name the index does not have, and for looking a typed name up.
//!
//! The same rule is written once more for the editor (`shared/qualname.ts`), and both are tested against one table
//! (`crates/vnoc-domain/tests/qualname_cases.json`).

/// The name without a trailing `#<digits>` (which same-named def of a file it is), and those digits.
pub fn split_occurrence(name: &str) -> (&str, Option<&str>) {
    match name.rsplit_once('#') {
        Some((whole, n)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => {
            (whole, Some(n))
        }
        _ => (name, None),
    }
}

/// The pieces of a name, a trailing `#<digits>` dropped first: cut at each `.` and `::` that is not inside `<…>`, `(…)`, `[…]` or `{…}`.
/// A piece that starts with `impl ` is the last one and runs to the end. A name whose brackets do not balance is cut once, at its last `.` or
/// `::`, wherever that is. There is always at least one piece.
pub fn pieces(name: &str) -> Vec<&str> {
    let (name, _) = split_occurrence(name);
    balanced_pieces(name).unwrap_or_else(|| last_cut(name))
}

/// `None` when the brackets do not balance.
fn balanced_pieces(name: &str) -> Option<Vec<&str>> {
    let bytes = name.as_bytes();
    let mut found = Vec::new();
    let mut open: Vec<u8> = Vec::new();
    let (mut start, mut at) = (0, 0);
    while at < bytes.len() {
        // every byte looked for is ASCII, so each cut is a char boundary
        if at == start && name[start..].starts_with("impl ") {
            break;
        }
        match bytes[at] {
            b @ (b'<' | b'(' | b'[' | b'{') => open.push(b),
            b')' => (open.pop() == Some(b'(')).then_some(())?,
            b']' => (open.pop() == Some(b'[')).then_some(())?,
            b'}' => (open.pop() == Some(b'{')).then_some(())?,
            // `->` and `=>` close nothing, and a `>` closes only a `<` (`{N > 1}` is a comparison)
            b'>' if at > 0 && matches!(bytes[at - 1], b'-' | b'=') => {}
            b'>' => match open.last() {
                Some(b'<') => {
                    open.pop();
                }
                Some(_) => {}
                None => return None,
            },
            b'.' if open.is_empty() => {
                found.push(&name[start..at]);
                start = at + 1;
            }
            b':' if open.is_empty() && bytes.get(at + 1) == Some(&b':') => {
                found.push(&name[start..at]);
                start = at + 2;
                at += 1;
            }
            _ => {}
        }
        at += 1;
    }
    if !open.is_empty() {
        return None;
    }
    found.push(&name[start..]);
    Some(found)
}

fn last_cut(name: &str) -> Vec<&str> {
    let dot = name.rfind('.').map(|at| (at, 1));
    let colons = name.rfind("::").map(|at| (at, 2));
    match dot.max(colons) {
        Some((at, len)) => vec![&name[..at], &name[at + len..]],
        None => vec![name],
    }
}

/// A step a language writes between a function and what is declared in its body: Python's and TypeScript's `<locals>`, Rust's `{fn}`.
/// It is nobody's name.
pub fn is_step(piece: &str) -> bool {
    piece == "<locals>" || piece == "{fn}"
}

/// The last piece: `m` of `S::m`, `<S as a::T>::m` and `Order.m`; `impl T for S` whole.
pub fn short_name(name: &str) -> &str {
    let name = pieces(name);
    name[name.len() - 1]
}

/// For a def declared in a function's body (`f.<locals>.g`, `outer::{fn}::inner`): its own name and the piece before it that is not a step.
/// `None` for every other name.
pub fn nested(name: &str) -> Option<(&str, &str)> {
    let all = pieces(name);
    if !all.iter().any(|p| is_step(p)) {
        return None;
    }
    let mut named = all.into_iter().rev().filter(|p| !is_step(p));
    let own = named.next()?;
    Some((own, named.next()?))
}

/// The type a piece stands for, without what tells two impls of it apart: `S<T>` is `S`, `<Order as Display>` is `Order`, `<[T]>` is `[T]`.
/// A step and an `impl` header stay as they are.
pub fn type_of_piece(piece: &str) -> &str {
    if is_step(piece) || piece.starts_with("impl ") {
        return piece;
    }
    let self_type = match piece.strip_prefix('<').and_then(|p| p.strip_suffix('>')) {
        Some(inner) => {
            top_level(inner, |at| inner[at..].starts_with(" as ")).map_or(inner, |at| &inner[..at])
        }
        None => piece,
    };
    if !self_type.ends_with('>') {
        return self_type;
    }
    // the generic arguments of the type: its first `<` outside any bracket, not the one that opens a `<A as B>::` in front
    top_level(self_type, |at| at > 0 && self_type.as_bytes()[at] == b'<')
        .map_or(self_type, |at| &self_type[..at])
}

/// The first place in `text`, outside any bracket, that `found` accepts.
fn top_level(text: &str, found: impl Fn(usize) -> bool) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut depth = 0usize;
    for (at, &b) in bytes.iter().enumerate() {
        if depth == 0 && text.is_char_boundary(at) && found(at) {
            return Some(at);
        }
        match b {
            b'<' | b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth = depth.saturating_sub(1),
            b'>' if at == 0 || !matches!(bytes[at - 1], b'-' | b'=') => {
                depth = depth.saturating_sub(1)
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Deserialize)]
    struct Case {
        name: String,
        pieces: Vec<String>,
        short: String,
        nested: Option<(String, String)>,
    }

    #[test]
    fn the_table_of_cases_the_editor_is_tested_against_too() {
        let cases: Vec<Case> =
            serde_json::from_str(include_str!("../tests/qualname_cases.json")).unwrap();
        assert!(cases.len() >= 16);
        for case in cases {
            let name = case.name.as_str();
            assert_eq!(pieces(name), case.pieces, "{name}");
            assert_eq!(short_name(name), case.short, "{name}");
            let nested = nested(name).map(|(own, owner)| (own.to_string(), owner.to_string()));
            assert_eq!(nested, case.nested, "{name}");
        }
    }

    #[test]
    fn a_piece_reduced_to_its_type() {
        for (piece, want) in [
            ("S", "S"),
            ("S<T>", "S"),
            ("S<{N > 1}>", "S"),
            ("<Order as Display>", "Order"),
            ("<Wrapper<T> as From<&[T]>>", "Wrapper"),
            ("<S<b::T> as From<io::Error>>", "S"),
            ("<&S as T>", "&S"),
            ("<[T]>", "[T]"),
            ("<dyn Tr>", "dyn Tr"),
            ("<fn(u8) -> u8 as T>", "fn(u8) -> u8"),
            ("<<A as B>::C<T> as Tr>", "<A as B>::C"),
            ("<locals>", "<locals>"),
            ("{fn}", "{fn}"),
            ("impl From<A> for S<T>", "impl From<A> for S<T>"),
            ("[Symbol.iterator]", "[Symbol.iterator]"),
        ] {
            assert_eq!(type_of_piece(piece), want, "{piece}");
        }
    }

    #[test]
    fn the_occurrence_is_digits_after_the_last_hash() {
        assert_eq!(split_occurrence("S::m#2"), ("S::m", Some("2")));
        assert_eq!(split_occurrence("C.#secret"), ("C.#secret", None));
        assert_eq!(split_occurrence("a#"), ("a#", None));
    }
}
