//! `vnoc/outline`: every def of a document, flat, in source order, parents before children. The shape is `plan_vs/07-drivers/01-driver-protocol.md` §5.
//! The defs are the analyzer's (`typescript_syntax::outline`); this file puts them in the protocol's shape.

use lsp_server::ErrorCode;
use typescript_syntax::{Dialect, MarkerStyle, Outline};
use vnoc_driver_protocol::{Def, DefKind, OutlineResult, SyntaxError};

use crate::Failure;
use crate::file_id;
use crate::positions::Lines;

/// The grammar to parse with. `file` is the document's path, when the request says what it is (`Dialect::from_path`: `.tsx` and `.ts` parse
/// differently). The core's text-only requests carry no path: they parse as `.ts` (docs/30 §3 is silent on this; see the T1 report).
pub fn dialect(file: Option<&str>) -> Result<Dialect, Failure> {
    match file {
        None => Ok(Dialect::Ts),
        Some(file) => Dialect::from_path(file).ok_or_else(|| Failure {
            code: ErrorCode::InvalidParams,
            message: format!("{file} is not a TypeScript or JavaScript file"),
        }),
    }
}

/// How a def's marker is written: an `ID: …` line in the JSDoc block above the def.
pub fn style() -> MarkerStyle<'static> {
    MarkerStyle::docstring("ID")
}

/// The analyzer's outline of a text, as it is: `plan_ids` needs its defs.
pub fn scan(text: &str, dialect: Dialect) -> Outline {
    typescript_syntax::outline(text, dialect, style())
}

/// The protocol counts same-named defs from 1, the analyzer's list is in source order: the n-th def of a name is index n - 1. `None` for 0 (there is no
/// such def).
pub fn analyzer_occurrence(protocol: u32) -> Option<usize> {
    usize::try_from(protocol.checked_sub(1)?).ok()
}

/// The protocol knows two kinds: a class, and everything else that runs (the core's enum is open, hence the `_`). A function and a method are
/// functions; a class, an interface, an enum, a namespace and a type alias (and anything the analyzer adds) are boxes: a box that has children
/// (`Writer.write` under `Writer`) or none (an enum).
pub fn kind(kind: &typescript_syntax::DefKind) -> DefKind {
    match kind {
        typescript_syntax::DefKind::Function | typescript_syntax::DefKind::Method => {
            DefKind::Function
        }
        _ => DefKind::Class,
    }
}

pub fn outline(text: &str, dialect: Dialect) -> OutlineResult {
    let found = scan(text, dialect);
    let lines = Lines::new(text);
    let defs = found
        .defs
        .iter()
        .map(|d| {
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
