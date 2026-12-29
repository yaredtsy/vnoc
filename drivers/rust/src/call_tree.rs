//! `vnoc/callTree`: the calls made by one def, one node per call site. The tree is not merged: that is the core's (docs/14 T2). The solving is
//! `rust_analysis::Session::graph`; `sessions.rs` picks the session, this file runs it and puts the answer in the protocol's shape (paths relative to
//! `root` with `/`, 0-based lines, UTF-16 columns).
//!
//! A def that exists and has nothing to run (an `impl` block, a trait, a module, a type alias, code a `#[cfg]` turns off) is a tree of the def alone,
//! read from the text (docs/43 §3), not an error. So is a def of a file that was not compiled, with a warning that says so (§4.3 point 1).

use std::collections::{BTreeSet, HashMap};
use std::path::Path;
use std::time::Instant;

use analyzer_core::graph::Entry;
use rust_analysis::{Budget, Cancel, Frame, RenderOptions, Sources, WireOptions, WireStyle, wire};
use vnoc_driver_protocol::{
    CallMark, CallNode, CallTarget, CallTreeParams, CallTreeResult, DefKind, Position, Range,
};

use crate::outline::{analyzer_occurrence, kind, scan};
use crate::sessions::{Sessions, holds};
use crate::{Failure, edition, internal, invalid, source, workspace};

/// The wire format versions of the analyzer (`analyzer_core::wire::WIRE_FORMAT_VERSION`, "bumped when a field is added that changes what a node
/// means") that this driver has been checked against. 2 is what the pinned rev reports. Any other number fails
/// `the_wire_format_is_one_this_driver_was_checked_against`: a bump is a reason to read what changed, not to pass.
pub const WIRE_FORMATS_READ: [u32; 1] = [2];

/// The warning of a def in a file that the load does not hold: without it the card says "calls nothing", which is not known.
const NOT_COMPILED: &str = "this file is not part of what was compiled here (no `mod` reaches it, or a `#[cfg]` turns it off), so its calls are not shown";

/// `cancel` is the request's: its flag is the core's `$/cancelRequest`. The deadline is counted from when the session is ready, not from when the
/// request arrived: a load can take a minute and cannot be cancelled (docs/43 §4.3). A fired one cuts what is not walked yet, and the tree says so
/// with `incomplete`.
pub fn call_tree(
    sessions: &mut Sessions,
    params: CallTreeParams,
    cancel: &Cancel,
) -> Result<CallTreeResult, Failure> {
    let no_def = || {
        invalid(format!(
            "no def {} in {}",
            params.entry.qualname, params.file
        ))
    };
    // the protocol counts from 1: a 0 is a malformed request, not a def that is not there
    if params.entry.occurrence == 0 {
        return Err(invalid(format!(
            "occurrence of {} starts at 1, not 0",
            params.entry.qualname
        )));
    }
    if !workspace::stays_inside(&params.file) {
        return Err(invalid(format!("{} is not under the root", params.file)));
    }
    let entry = Entry::Def {
        qualname: &params.entry.qualname,
        occurrence: analyzer_occurrence(params.entry.occurrence)
            .and_then(|n| u16::try_from(n).ok())
            .ok_or_else(no_def)?,
    };
    let budget = Budget::new(params.depth, None);
    let person = !params.background;
    let at = sessions.ensure(&params.root, &params.file, person)?;
    let deadline = cancel
        .clone()
        .with_deadline(Instant::now() + sessions.deadline());
    let result = solve(sessions, at, &params, &entry, &budget, &deadline, no_def);
    if person {
        sessions.used(at);
    }
    result
}

fn solve(
    sessions: &mut Sessions,
    at: usize,
    params: &CallTreeParams,
    entry: &Entry<'_>,
    budget: &Budget,
    cancel: &Cancel,
    no_def: impl Fn() -> Failure,
) -> Result<CallTreeResult, Failure> {
    sessions.counts.solves += 1;
    let session = sessions.session(at);
    let project = session
        .project()
        .ok_or_else(|| internal("the project is gone"))?;
    let mut warnings: Vec<String> = project.warnings().iter().map(ToString::to_string).collect();
    // `None` is "no such def", "a def with nothing to run" and "a file that was not compiled": the text and the project's files tell them apart
    let Some(graph) = session.graph(&params.file, entry, budget, cancel) else {
        if !holds(session, &params.file) {
            warnings.push(NOT_COMPILED.to_string());
        }
        return def_alone(params, warnings, no_def);
    };
    let wire = wire(
        &graph,
        graph.entries.first().ok_or_else(&no_def)?,
        project,
        &WireOptions::new(WireStyle::default(), false, RenderOptions::default()),
    );
    let texts = Texts::read(project, &wire);
    Ok(CallTreeResult {
        root: texts.node(&wire),
        warnings,
    })
}

/// The tree of a def that has no calls to show: the def alone. `no_def` is the error for a def the file does not have.
fn def_alone(
    params: &CallTreeParams,
    warnings: Vec<String>,
    no_def: impl Fn() -> Failure,
) -> Result<CallTreeResult, Failure> {
    let path = Path::new(&params.root).join(&params.file);
    let text = source::read_text(&path)
        .map_err(|e| internal(format!("cannot read {}: {e}", params.file)))?;
    let found = scan(&text, edition::of(Some(&params.root), Some(&params.file)));
    let def = analyzer_occurrence(params.entry.occurrence)
        .and_then(|n| {
            found
                .defs
                .iter()
                .filter(|d| d.qualname == params.entry.qualname)
                .nth(n)
        })
        .ok_or_else(no_def)?;
    // a marker belongs to the first def of the file that carries it (analyzer D34): the other is identified by where it is, as a def with no marker
    let id = def.marker.clone().filter(|marker| {
        found
            .defs
            .iter()
            .find(|d| d.marker.as_ref() == Some(marker))
            .is_some_and(|first| std::ptr::eq(first, def))
    });
    Ok(CallTreeResult {
        root: CallNode {
            target: CallTarget {
                file: Some(params.file.clone()),
                qualname: def.qualname.clone(),
                occurrence: params.entry.occurrence,
                kind: kind(&def.kind),
                id,
            },
            call_site: None,
            call_site_file: None,
            marks: vec![],
            children: vec![],
        },
        warnings,
    })
}

/// The text of every file a call is made from, as the project holds it (the analyzer's own positions are computed on that text): a node's `call_site`
/// is read in `call_site_file`, which is not always its parent's file.
struct Texts {
    files: HashMap<String, Text>,
}

/// One file's text, and where its lines start (a line ends at `\n`, `\r\n` or a lone `\r`, as the analyzer's `LineIndex` counts them).
struct Text {
    text: String,
    starts: Vec<usize>,
}

impl Text {
    fn new(text: String) -> Text {
        let bytes = text.as_bytes();
        let mut starts = vec![0];
        let mut i = 0;
        while i < bytes.len() {
            match bytes[i] {
                b'\r' if bytes.get(i + 1) == Some(&b'\n') => {
                    i += 2;
                    starts.push(i);
                }
                b'\n' | b'\r' => {
                    i += 1;
                    starts.push(i);
                }
                _ => i += 1,
            }
        }
        Text { text, starts }
    }

    /// The protocol's position of the analyzer's `(line, column)`: both 1-based, the column counted in characters from the line's start (a byte-order
    /// mark is not one). The protocol wants a 0-based line and a column in UTF-16 units.
    fn position(&self, (line, column): (u32, u32)) -> Option<Position> {
        let line = (line as usize).checked_sub(1)?;
        let mut start = *self.starts.get(line)?;
        if line == 0 && self.text.starts_with('\u{feff}') {
            start += '\u{feff}'.len_utf8();
        }
        let character = self.text[start..]
            .chars()
            .take((column as usize).checked_sub(1)?)
            .map(char::len_utf16)
            .sum::<usize>();
        Some(Position {
            line: line as u32,
            character: character as u32,
        })
    }
}

/// A node that is being built: its own fields, and the frames of its children that are not done yet.
struct Open<'f> {
    node: CallNode,
    kids: std::slice::Iter<'f, Frame>,
}

impl Texts {
    fn read(sources: &dyn Sources, wire: &Frame) -> Texts {
        let mut names = BTreeSet::new();
        // a stack, not recursion: a tree can be a thousand levels deep
        let mut pending = vec![wire];
        while let Some(node) = pending.pop() {
            if let (Some(file), Some(_)) = (&node.call_site_file, &node.call_site) {
                // a file outside `root` is not read: `node` drops its site
                if !Path::new(file).is_absolute() {
                    names.insert(file.clone());
                }
            }
            pending.extend(node.children.iter());
        }
        let files = names
            .into_iter()
            .filter_map(|file| {
                let text = sources.text(&file)?;
                Some((file, Text::new(text)))
            })
            .collect();
        Texts { files }
    }

    /// The tree as the protocol's nodes. Not recursive: the answer can be as deep as the analyzer's limit (1,000 levels and more).
    fn node(&self, frame: &Frame) -> CallNode {
        // each node waits on a stack, with the children still to come, until they are done
        let mut stack = vec![self.open(frame)];
        loop {
            let top = stack.last_mut().expect("the root is on the stack");
            match top.kids.next() {
                Some(child) => {
                    let open = self.open(child);
                    stack.push(open);
                }
                None => {
                    let done = stack.pop().expect("just looked at it").node;
                    match stack.last_mut() {
                        Some(parent) => parent.node.children.push(done),
                        None => return done,
                    }
                }
            }
        }
    }

    fn open<'f>(&self, frame: &'f Frame) -> Open<'f> {
        Open {
            node: self.head(frame),
            kids: frame.children.iter(),
        }
    }

    /// A node without its children.
    fn head(&self, frame: &Frame) -> CallNode {
        // the position and the file come from one place, so a site never has a position from one file and the name of another
        let site = frame
            .call_site
            .as_ref()
            .zip(frame.call_site_file.as_deref())
            .and_then(|(span, file)| {
                // a site in a file outside `root` is no site: "a site with no file" then means only a driver from before 7.7 (docs/14 §10.3)
                if Path::new(file).is_absolute() {
                    return None;
                }
                let text = self.files.get(file)?;
                Some((
                    Range {
                        start: text.position(span.start)?,
                        end: text.position(span.end)?,
                    },
                    file.to_string(),
                ))
            });
        let (call_site, call_site_file) = site.unzip();
        CallNode {
            target: target(frame),
            call_site,
            call_site_file,
            marks: frame.marks.iter().filter_map(|m| mark(m)).collect(),
            children: Vec::new(),
        }
    }
}

fn target(frame: &Frame) -> CallTarget {
    CallTarget {
        // relative to the root already; a def outside it (library code) keeps its absolute path, and the protocol says `null`
        file: frame
            .target_file
            .clone()
            .filter(|f| !Path::new(f).is_absolute()),
        qualname: frame.target_qualname.clone(),
        occurrence: u32::from(frame.target_occurrence) + 1,
        kind: frame.target_kind.as_ref().map_or(DefKind::Function, kind),
        id: (!frame.target_id.is_empty()).then(|| frame.target_id.clone()),
    }
}

/// The protocol's word for one of the analyzer's marks. A mark the protocol has no word for is left out (`external` and `unresolved` are the core's
/// business: such a def is not in the project and the core drops it).
fn mark(word: &str) -> Option<CallMark> {
    match word {
        "recursive" => Some(CallMark::Recursive),
        "cut" => Some(CallMark::Cut),
        "incomplete" => Some(CallMark::Incomplete),
        "likely" => Some(CallMark::Likely),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_marks_of_the_wire_have_a_word_each_and_the_likely_one_is_kept() {
        assert_eq!(mark("recursive"), Some(CallMark::Recursive));
        assert_eq!(mark("cut"), Some(CallMark::Cut));
        assert_eq!(mark("incomplete"), Some(CallMark::Incomplete));
        assert_eq!(
            mark("likely"),
            Some(CallMark::Likely),
            "a guess must not look like a certainty"
        );
        assert_eq!(mark("external"), None);
        assert_eq!(mark("something new"), None);
    }

    #[test]
    fn the_wire_format_is_one_this_driver_was_checked_against() {
        let reported = analyzer_core::wire::WIRE_FORMAT_VERSION;
        assert!(
            WIRE_FORMATS_READ.contains(&reported),
            "the analyzer's wire format is {reported}: read what changed, then add it to WIRE_FORMATS_READ"
        );
    }

    #[test]
    fn a_position_is_zero_based_in_utf16_units_with_every_kind_of_line_break() {
        // line 1 has an emoji (one character, two UTF-16 units) before the column; the lines end in \r\n, \r and \n
        let text = Text::new("a\r\n\u{1f600}b\rc\nd".into());
        let at = |line, column| text.position((line, column));
        let pos = |line, character| Some(Position { line, character });
        assert_eq!(at(1, 1), pos(0, 0));
        assert_eq!(at(2, 2), pos(1, 2), "after the emoji: two units");
        assert_eq!(at(3, 1), pos(2, 0), "a lone \\r ends a line");
        assert_eq!(at(4, 1), pos(3, 0));
        assert_eq!(at(5, 1), None, "no such line");
        // a byte-order mark is not a column of line 1
        let mark = Text::new("\u{feff}ab".into());
        assert_eq!(mark.position((1, 2)), pos(0, 1));
    }
}
