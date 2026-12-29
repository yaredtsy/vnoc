//! `vnoc/outline`: every def of a document, flat, in source order, parents before children. The shape is `plan_vs/07-drivers/01-driver-protocol.md` §5.
//! The defs are the analyzer's (`rust_syntax::outline`); this file puts them in the protocol's shape. How Rust maps onto it: docs/43 §3.

use rust_syntax::{DefKind as Kind, Edition, MarkerStyle, Outline};
use vnoc_driver_protocol::{Def, DefKind, OutlineResult, SyntaxError};

use crate::file_id;
use crate::positions::Lines;

/// How a def's marker is written: an `ID: …` line in the `///` comments of the def.
pub fn style() -> MarkerStyle<'static> {
    MarkerStyle::docstring("ID")
}

/// The analyzer's outline of a text, as it is: `plan_ids` needs its defs.
pub fn scan(text: &str, edition: Edition) -> Outline {
    rust_syntax::outline(text, edition, style())
}

/// The protocol counts same-named defs from 1, the analyzer's list is in source order: the n-th def of a name is index n - 1. `None` for 0 (there is no
/// such def).
pub fn analyzer_occurrence(protocol: u32) -> Option<usize> {
    usize::try_from(protocol.checked_sub(1)?).ok()
}

/// The protocol knows two kinds (the core's enum is open, hence the `_`). What runs, or has an initializer that can call, is a function; what
/// holds other things or is built (a struct, enum, union, trait, type alias, inline `mod`, `impl` block, and anything the analyzer adds) is a box.
pub fn kind(kind: &Kind) -> DefKind {
    match kind {
        Kind::Function | Kind::Method => DefKind::Function,
        Kind::Other(other) if other == "const" || other == "static" => DefKind::Function,
        _ => DefKind::Class,
    }
}

/// A `macro_rules!` is not listed yet (docs/43 §3). Its name ends in `!` and it holds no defs, so leaving it out moves no other def's parent or
/// occurrence.
pub fn listed(kind: &Kind) -> bool {
    !matches!(kind, Kind::Other(other) if other == "macro")
}

pub fn outline(text: &str, edition: Edition) -> OutlineResult {
    let found = scan(text, edition);
    let lines = Lines::new(text);
    let defs = found
        .defs
        .iter()
        .filter(|d| listed(&d.kind))
        .map(|d| {
            // an index into the analyzer's whole list, the unlisted ones included
            let parent = d.parent.and_then(|i| found.defs.get(i));
            Def {
                qualname: d.qualname.clone(),
                name: d.name.clone(),
                kind: kind(&d.kind),
                parent: parent.map_or_else(String::new, |p| p.qualname.clone()),
                parent_kind: parent.map(|p| kind(&p.kind)),
                range: lines.range(d.range),
                params: d.params.clone(),
                id: d.marker.clone(),
                syntax_error: d.syntax_error,
            }
        })
        .collect();
    let syntax_errors = found
        .syntax_errors
        .iter()
        .map(|e| SyntaxError {
            range: lines.range(e.range),
            message: e.message.clone(),
        })
        .collect();
    // the outline's own `file_marker` is not used: the header has its own label (`FileID`)
    OutlineResult {
        defs,
        file_id: file_id::read(text),
        syntax_errors,
    }
}
