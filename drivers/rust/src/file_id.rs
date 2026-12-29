//! The file marker: a `// FileID: <ID>` comment in the file's opening comment, above the first item and above any `//!` (`05-identity/03-files.md` §1).
//!
//! Where it goes and how it is read are `rust_syntax`'s (`header_marker`, `plan_header_marker`); this file puts the answer in the wire's shape.

use analyzer_core::edit::apply;
use rust_syntax::{MarkerStyle, Skip};
use vnoc_driver_protocol::{PlanFileIdParams, PlanFileIdResult, Range, TextEdit, Written};

use crate::positions::Lines;

/// How the file's marker is written: the label is `FileID` (a def's is `ID`); the analyzer writes it as a plain `//` line, never `//!`.
fn style() -> MarkerStyle<'static> {
    MarkerStyle::docstring("FileID")
}

/// The ID text of the first `// FileID:` line among the plain comments before the first token, as written. The header takes no edition.
pub fn read(text: &str) -> Option<String> {
    rust_syntax::header_marker(text, style())
}

pub fn plan(params: PlanFileIdParams) -> PlanFileIdResult {
    let text = params.text.as_str();
    let done = |skipped: Option<String>| PlanFileIdResult {
        version: params.version,
        edits: vec![],
        written: None,
        skipped,
        text_hash: blake3::hash(text.as_bytes()).to_hex().to_string(),
    };
    let edit = match rust_syntax::plan_header_marker(text, &params.id, style()) {
        Ok(edit) => edit,
        Err(Skip::AlreadyMarked { .. }) => return done(Some("already has a FileID".into())),
        Err(other) => return done(Some(other.to_string())),
    };
    let Some(new_text) = apply(text, std::slice::from_ref(&edit)) else {
        return done(Some("the planned edit does not fit the text".into()));
    };

    // The written span is the comment's own line with its line break. The analyzer may insert more around it: an empty `//` line above it, an
    // empty line below it, or the line break the last line of the file did not have.
    let inserted = edit.text;
    let Some(leading) = inserted.find("// FileID:") else {
        return done(Some("the planned edit holds no FileID line".into()));
    };
    let own = &inserted[leading..];
    let written_end = leading + own.find('\n').map_or(own.len(), |i| i + 1);
    let written_text = inserted[leading..written_end].to_string();
    let new = Lines::new(&new_text);
    let position = |byte: usize| new.position(u32::try_from(byte).unwrap_or(u32::MAX));
    let start = edit.at.start as usize + leading;
    let end = edit.at.start as usize + written_end;
    PlanFileIdResult {
        version: params.version,
        edits: vec![TextEdit {
            range: Lines::new(text).range(edit.at),
            new_text: inserted,
        }],
        written: Some(Written {
            id: params.id,
            qualname: String::new(),
            occurrence: 1,
            span: Range {
                start: position(start),
                end: position(end),
            },
            text: written_text,
        }),
        skipped: None,
        text_hash: blake3::hash(new_text.as_bytes()).to_hex().to_string(),
    }
}
