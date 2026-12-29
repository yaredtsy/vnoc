//! `vnoc/callTree`: the calls made by one def, one node per call site. The tree is not merged: that is the core's (docs/14 T2). The solving is
//! `typescript_analysis::Session::graph`; this file picks the session, runs it, and puts the answer in the protocol's shape (paths relative to
//! `root` with `/`, 0-based lines, UTF-16 columns).
//!
//! **Sessions are per program, not per file** (docs/30 §4.2). A `Session` loads the whole program that owns its entry file, and a program is 70 to
//! 400 MB resident (analyzer `docs/03-typescript/engine/04-ts5.md`: V-NOC's own frontend 102 MB, vscode's `src` 397 MB). Keyed by (root, file),
//! every file opened in an editor would load the same program again. So a request for `file` is served by a kept session of this root that has a
//! config (`tsconfig.json` / `jsconfig.json`) and whose program holds `file`; a file no config holds (an inferred project) has a session that serves
//! only it. At most [`MAX_SESSIONS`] are kept; the least recently used goes first.
//!
//! Each request brings the session it uses up to date with the disk (`refresh`), so a saved edit, a new file or a deleted one is seen without opening
//! again. All of this lives on the worker thread (`worker.rs`).
//!
//! A def that exists and has nothing to run (an interface, a type alias, an enum, a signature in a `.d.ts`) is a tree of the def alone (§4.5), not an
//! error.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;

use analyzer_core::graph::Entry;
use lsp_server::ErrorCode;
use typescript_analysis::{
    Budget, Cancel, Frame, Options, RenderOptions, Session, Sources, WireOptions, WireStyle, wire,
};
use vnoc_driver_protocol::{
    CallMark, CallNode, CallTarget, CallTreeParams, CallTreeResult, DefKind, Position, Range,
};

use crate::outline::{analyzer_occurrence, dialect, kind, scan, style};
use crate::source;
use crate::{Failure, invalid};

/// How many programs a driver keeps open at once. Each is 70 to 400 MB (see above), so three is a worst case of about 1.2 GB for someone who works
/// in three large projects; a fourth drops the one used longest ago, which frees its program. A request for a file of a dropped program pays the open
/// again (0.13 to 2.5 s on the analyzer's measured projects).
pub const MAX_SESSIONS: usize = 3;

/// The wire format versions of the analyzer (`analyzer_core::wire::WIRE_FORMAT_VERSION`, "bumped when a field is added that changes what a node
/// means") that this driver has been checked against. 2 is what the pinned rev reports. Any other number fails
/// `the_wire_format_is_one_this_driver_was_checked_against`: a bump is a reason to read what changed, not to pass.
pub const WIRE_FORMATS_READ: [u32; 1] = [2];

/// What the worker has done, for the test hooks (`vnoc/test/stats`) and the log.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Counts {
    /// the solver was started (a request cancelled in the queue, or answered with a def alone, never gets here)
    pub solves: u64,
    /// `Session::open` calls
    pub opens: u64,
    /// a request served by a session that was already open
    pub reuses: u64,
    /// a `refresh` found something changed on the disk and built the program again
    pub refreshes: u64,
    /// sessions given up: the least recently used, one that lost its program, one a newer session of the same config replaced, or a crashed root's
    pub drops: u64,
}

/// One open session, and what it can serve.
struct Kept {
    root: String,
    /// the file the session was opened for
    entry: String,
    /// `Project::config_file()`: `Some` when the program is a config's, which serves every file it holds; `None` for an inferred project
    config: Option<String>,
    /// `Project::files()` as of the last refresh that built the program
    files: HashSet<String>,
    /// when it was last used, by `Sessions::clock`
    used: u64,
    session: Session,
}

impl Kept {
    fn new(root: &str, entry: &str, session: Session, used: u64) -> Kept {
        let mut kept = Kept {
            root: root.to_string(),
            entry: entry.to_string(),
            config: None,
            files: HashSet::new(),
            used,
            session,
        };
        kept.read_program();
        kept
    }

    /// Takes what the program is again: after it was built, or built again.
    fn read_program(&mut self) {
        let project = self.session.project();
        self.config = project.and_then(|p| p.config_file()).map(str::to_string);
        self.files = project
            .map(|p| p.files().into_iter().collect())
            .unwrap_or_default();
    }

    /// Whether this session answers for `file` of `root`: a config's program holds it, or it is the file an inferred session was opened for.
    fn serves(&self, root: &str, file: &str) -> bool {
        self.root == root
            && match self.config {
                Some(_) => self.files.contains(file),
                None => self.entry == file,
            }
    }
}

/// The open sessions of the driver, at most [`MAX_SESSIONS`]. Kept on the worker thread that made them.
#[derive(Default)]
pub struct Sessions {
    kept: Vec<Kept>,
    /// counts the uses, so that "least recently used" is a number
    clock: u64,
    pub counts: Counts,
}

impl Sessions {
    /// The session that answers for `file` of `root`, brought up to date with the disk: a kept one if there is one, else a new one. Returns where it is in
    /// `kept`.
    fn ensure(&mut self, root: &str, file: &str) -> Result<usize, Failure> {
        self.clock += 1;
        if let Some(at) = self.kept.iter().position(|k| k.serves(root, file)) {
            let refreshed = self.kept[at].session.refresh();
            if refreshed.reopened {
                self.counts.refreshes += 1;
                self.kept[at].read_program();
            }
            if refreshed.lost.is_some() {
                // no program (the file is gone, the config does not parse): opening again says why, with the analyzer's sentence
                self.drop_at(at);
            } else if self.kept[at].serves(root, file) {
                // (a config's program may have stopped holding the file with this very refresh: then a new session is opened for it, below)
                self.counts.reuses += 1;
                self.kept[at].used = self.clock;
                return Ok(at);
            }
        }
        // no kept session holds `file`. A file made after its program was opened is in no kept set: the programs of this root that have a config may
        // hold it now, and they say so by being brought up to date. Only when none does is another program opened (and an unrelated one dropped).
        self.refresh_configured(root);
        if let Some(at) = self.kept.iter().position(|k| k.serves(root, file)) {
            self.counts.reuses += 1;
            self.kept[at].used = self.clock;
            return Ok(at);
        }
        // the program that is freed first is never alive together with the new one: at most MAX_SESSIONS are open, always
        while self.kept.len() >= MAX_SESSIONS {
            let oldest = self
                .kept
                .iter()
                .enumerate()
                .min_by_key(|(_, k)| k.used)
                .map(|(at, _)| at)
                .expect("a session is kept");
            self.drop_at(oldest);
        }
        let session = Session::open(Path::new(root), Path::new(file), Options::new(style()))
            .map_err(|e| internal(format!("cannot open {file}: {e}")))?;
        self.counts.opens += 1;
        let kept = Kept::new(root, file, session, self.clock);
        // one session per program: an older one of the same config (opened for another file, which no longer holds this one) is the same program
        if let Some(config) = &kept.config {
            let same = |k: &Kept| k.root == root && k.config.as_ref() == Some(config);
            while let Some(old) = self.kept.iter().position(same) {
                self.drop_at(old);
            }
        }
        self.kept.push(kept);
        Ok(self.kept.len() - 1)
    }

    /// Brings every kept session of `root` that has a config up to date with the disk (a rebuild is counted in `refreshes`), and gives up one that lost its
    /// program, as `ensure` does for the one it serves with. An inferred session (no config) serves only the file it was opened for, so it is left alone.
    fn refresh_configured(&mut self, root: &str) {
        let mut at = 0;
        while at < self.kept.len() {
            if self.kept[at].root != root || self.kept[at].config.is_none() {
                at += 1;
                continue;
            }
            let refreshed = self.kept[at].session.refresh();
            if refreshed.reopened {
                self.counts.refreshes += 1;
                self.kept[at].read_program();
            }
            if refreshed.lost.is_some() {
                self.drop_at(at);
            } else {
                at += 1;
            }
        }
    }

    fn drop_at(&mut self, at: usize) {
        self.kept.remove(at);
        self.counts.drops += 1;
    }

    /// Drops the sessions of a root that may be in a bad state (a request panicked inside one): the next request opens new ones.
    pub fn forget(&mut self, root: &str) {
        let before = self.kept.len();
        self.kept.retain(|k| k.root != root);
        self.counts.drops += (before - self.kept.len()) as u64;
    }

    pub fn len(&self) -> usize {
        self.kept.len()
    }
}

fn internal(message: impl Into<String>) -> Failure {
    Failure {
        code: ErrorCode::InternalError,
        message: message.into(),
    }
}

/// A declaration file (`.d.ts`, `.d.mts`, `.d.cts`): signatures, nothing that runs, and no entry in any program (the analyzer's `Project::files` leaves
/// them out). Its defs are answered from the text, without loading a program for them.
fn is_declaration_file(file: &str) -> bool {
    [".d.ts", ".d.mts", ".d.cts"]
        .iter()
        .any(|ending| file.ends_with(ending))
}

/// `cancel` is the request's: its flag is the core's `$/cancelRequest`, its deadline is counted from when the request arrived (so waiting in the
/// queue counts). A fired one cuts what is not walked yet, and the tree says so with `incomplete`.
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
    let entry = Entry::Def {
        qualname: &params.entry.qualname,
        occurrence: analyzer_occurrence(params.entry.occurrence)
            .and_then(|n| u16::try_from(n).ok())
            .ok_or_else(no_def)?,
    };
    let budget = Budget::new(params.depth, None);

    if is_declaration_file(&params.file) {
        return def_alone(&params, no_def);
    }
    let at = sessions.ensure(&params.root, &params.file)?;
    sessions.counts.solves += 1;
    let session = &sessions.kept[at].session;
    let project = session
        .project()
        .ok_or_else(|| internal("the program is gone"))?;
    // `None` is "no such def" and also "a def with nothing to run" (docs/30 §4.5): the text tells them apart
    let Some(graph) = session.graph(&params.file, &entry, &budget, cancel) else {
        return def_alone(&params, no_def);
    };
    let wire = wire(
        &graph,
        graph.entries.first().ok_or_else(no_def)?,
        project,
        &WireOptions::new(WireStyle::default(), false, RenderOptions::default()),
    );
    let texts = Texts::read(project, &wire);
    Ok(CallTreeResult {
        root: texts.node(&wire),
        warnings: Vec::new(),
    })
}

/// The tree of a def that has no calls to show: the def alone. `no_def` is the error for a def the file does not have.
fn def_alone(
    params: &CallTreeParams,
    no_def: impl Fn() -> Failure,
) -> Result<CallTreeResult, Failure> {
    let dialect = dialect(Some(&params.file))?;
    let path = Path::new(&params.root).join(&params.file);
    let text = source::read_text(&path)
        .map_err(|e| internal(format!("cannot read {}: {e}", params.file)))?;
    let found = scan(&text, dialect);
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
        warnings: Vec::new(),
    })
}

/// The text of every file a call is made from, as the program holds it (the analyzer's own positions are computed on that text): a node's `call_site`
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

    #[test]
    fn declaration_files_are_the_d_ts_family() {
        for yes in ["a.d.ts", "src/types/a.d.mts", "x/y.d.cts"] {
            assert!(is_declaration_file(yes), "{yes}");
        }
        for no in ["a.ts", "d.ts", "a.tsx", "ad.ts", "a.d.tsx"] {
            assert!(!is_declaration_file(no), "{no}");
        }
    }
}
