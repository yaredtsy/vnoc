//! `check`: what is wrong with the project's documentation, as findings a command prints and CI fails on (docs/21-agent-cli/03-read-commands.md §9).
//!
//! The findings are the index's own answers, each given a path, a sentence and the fix it names: Missing nodes (`Index::missing`), lost `ID:` lines
//! (`Index::lost_markers`), an ID written twice and broken `.vnoc/` files (`Index::problems`, as the NEEDS ATTENTION view lists them), and files the
//! driver could not read (`Index::failed`). So CI and the editor agree. A file that does not parse is a **warning**: a syntax error in the middle of
//! an edit is normal, and it fails nothing.

use std::fs;

use serde::Serialize;
use vnoc_domain::RepoPath;

use crate::index::{Index, Kind};
use crate::project::Project;
use crate::protocol::Problem;
use crate::userdata::{DocFormat, MAX_DOC_BYTES, after_frontmatter, page_warnings};

/// What a finding is about. The words are stable: they are the `kind` of `--json`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum FindingKind {
    /// a documented node whose code is not found
    Missing,
    /// `node.toml` says the ID is in the code and the code has none
    LostMarker,
    /// one ID written in two places
    DuplicateId,
    /// a `node.toml` that does not parse, a folder in `nodes/` that is not a node, a `.vnoc-id` that cannot be read
    Broken,
    /// a file the driver could not outline
    Unread,
    /// an HTML doc that has what the viewer will not run or load (a warning)
    Page,
}

impl FindingKind {
    /// The word of `--json`: snake_case, stable.
    pub fn word(self) -> &'static str {
        match self {
            FindingKind::Missing => "missing",
            FindingKind::LostMarker => "lost_marker",
            FindingKind::DuplicateId => "duplicate_id",
            FindingKind::Broken => "broken",
            FindingKind::Unread => "unread",
            FindingKind::Page => "page",
        }
    }

    /// The words a row of the text starts with: English, for a person (03 §11).
    pub fn label(self) -> &'static str {
        match self {
            FindingKind::Missing => "missing",
            FindingKind::LostMarker => "lost marker",
            FindingKind::DuplicateId => "duplicate ID",
            FindingKind::Broken => "broken",
            FindingKind::Unread => "unread",
            FindingKind::Page => "page",
        }
    }
}

/// One thing `check` found.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Finding {
    pub kind: FindingKind,
    /// whether it fails the check: all but a file that could not be read and a page with warnings
    pub fails: bool,
    /// relative to the opened folder; absolute when the file is not under it (`.vnoc/` above the root)
    pub path: String,
    /// what is wrong, in a sentence
    pub message: String,
    /// what to do about it, as a line to run or to follow
    pub fix: String,
    /// the node's permanent ID, when the finding is about a node
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// the repo path of the file it is about, which `only` is matched against
    #[serde(skip)]
    pub repo_path: Option<RepoPath>,
    // What the text prints (03 §11, one fact per line); `--json` keeps `path`, `message` and `fix`. A location in them is as it is, except in a
    // command (`fix` of a lost marker), where it is quoted (`quote::shell`).
    /// what the row names: the node's location, else its file
    #[serde(skip)]
    pub location: String,
    /// the sentence under the row, with the ID in it
    #[serde(skip)]
    pub said: String,
    /// the fix, cut into lines that fit (the first is what to run; a continuation is indented under it)
    #[serde(skip)]
    pub fix_lines: Vec<String>,
}

/// `1 problem`, `2 problems`.
fn count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// A repo path as it is shown: below the opened folder.
fn below(prefix: &str, repo_path: &str) -> String {
    if prefix.is_empty() {
        return repo_path.to_string();
    }
    repo_path
        .strip_prefix(prefix)
        .and_then(|rest| rest.strip_prefix('/'))
        .unwrap_or(repo_path)
        .to_string()
}

/// The first line of what the driver said, which is the part about the file.
fn first_line(text: &str) -> &str {
    text.lines().next().unwrap_or(text).trim()
}

/// What the line a marker is written as is called, by the kind of node: a def has an `ID:` line in its docstring, a file a `# FileID:` comment, a
/// folder a `.vnoc-id` file.
fn marker_of(kind: Kind) -> &'static str {
    match kind {
        Kind::Function | Kind::Class => "`ID:` line",
        Kind::File => "`# FileID:` comment",
        Kind::Folder => "`.vnoc-id` file",
    }
}

/// The marker as the text names it, without code quotes: an `ID:` line, a `# FileID:` comment, a `.vnoc-id` file.
fn marker_words(kind: Kind) -> &'static str {
    match kind {
        Kind::Function | Kind::Class => "ID: line",
        Kind::File => "# FileID: comment",
        Kind::Folder => ".vnoc-id file",
    }
}

/// A problem of the index as a finding of `kind`: its file is made relative to the opened folder, and the line (0-based in the problem) is added to
/// the fix when there is one.
fn from_problem(project: &Project, problem: &Problem, kind: FindingKind) -> Finding {
    let absolute = problem.file.as_deref().map(std::path::Path::new);
    let repo_path = absolute
        .and_then(|file| file.strip_prefix(project.git_root()).ok())
        .and_then(|rel| RepoPath::new(rel.to_string_lossy().replace('\\', "/")).ok());
    // below the opened folder, as a doc file is printed; absolute when `.vnoc/` is not under it (the root is below the git root)
    let path = absolute.map_or_else(String::new, |file| {
        file.strip_prefix(project.open_dir())
            .unwrap_or(file)
            .to_string_lossy()
            .replace('\\', "/")
    });
    let at = match problem.line {
        Some(line) => format!("{path}:{}", line + 1),
        None => path.clone(),
    };
    let fix = match kind {
        FindingKind::DuplicateId => {
            format!(
                "open {at} and delete the `ID:` line of the copy (the node keeps its ID where it was found)"
            )
        }
        // the tags' descriptions are not a node: V-NOC reads that file and never writes it, so the line is the team's to fix
        _ if path.ends_with("tags.toml") => {
            format!("open {at} and fix the line named (V-NOC reads this file and never writes it)")
        }
        _ => format!("open {at}: fix the file, or remove it if it is not a node"),
    };
    // one line: a TOML error runs over several, and the text starts with the file it is about, which the row already says
    let said = first_line(&problem.text);
    let message = [
        Some(path.as_str()),
        repo_path.as_ref().map(RepoPath::as_str),
    ]
    .into_iter()
    .flatten()
    .find_map(|file| {
        said.strip_prefix(file)
            .and_then(|rest| rest.strip_prefix(": "))
    })
    .unwrap_or(said)
    .to_string();
    // the text cuts a long fix in two: what to do, then the reason or the way out
    let fix_lines = match kind {
        FindingKind::DuplicateId => vec![
            format!("open {at} and delete the `ID:` line of the copy"),
            "(the node keeps its ID where it was found)".to_string(),
        ],
        _ => vec![fix.clone()],
    };
    Finding {
        kind,
        fails: true,
        location: path.clone(),
        said: message.clone(),
        fix_lines,
        path,
        message,
        fix,
        id: None,
        repo_path,
    }
}

/// One finding for each HTML doc that has warnings (`page_warnings`), in the doc index's order. The pages are read here, when `check` runs, and not when the
/// index is built: a page is read once for each `check`.
fn page_findings(index: &Index, project: &Project) -> Vec<Finding> {
    let fix = "move what it loads into the page (vnoc guide page)";
    let mut found = Vec::new();
    for (id, _, doc) in index.doc_texts().iter() {
        if doc.format != DocFormat::Html {
            continue;
        }
        let Some(text) = fs::read(&doc.path)
            .ok()
            .filter(|bytes| bytes.len() as u64 <= MAX_DOC_BYTES)
            .and_then(|bytes| String::from_utf8(bytes).ok())
        else {
            continue;
        };
        let warnings = page_warnings(after_frontmatter(&text).unwrap_or(&text));
        if warnings.is_empty() {
            continue;
        }
        let repo_path = doc
            .path
            .strip_prefix(project.git_root())
            .ok()
            .and_then(|rel| RepoPath::new(rel.to_string_lossy().replace('\\', "/")).ok());
        // below the opened folder, as a doc file is printed; absolute when `.vnoc/` is not under it
        let path = doc
            .path
            .strip_prefix(project.open_dir())
            .unwrap_or(&doc.path)
            .to_string_lossy()
            .replace('\\', "/");
        let message = warnings.join("; ");
        found.push(Finding {
            kind: FindingKind::Page,
            fails: false,
            location: path.clone(),
            said: message.clone(),
            fix_lines: vec![fix.to_string()],
            path,
            message,
            fix: fix.to_string(),
            repo_path,
            id: Some(id.to_string()),
        });
    }
    found
}

/// Every finding, in the order of the table of 03 §9: Missing, lost markers, IDs twice, broken files, files that could not be read, pages with warnings; each group in
/// the order the index gives it (by path). `only` keeps the findings in those files (a Missing node counts for the last file it was known in).
pub fn check(index: &Index, project: &Project, only: Option<&[RepoPath]>) -> Vec<Finding> {
    let prefix = project.prefix();
    let mut found: Vec<Finding> = Vec::new();

    for node in index.missing() {
        let was = if node.qualname.is_empty() {
            below(prefix, &node.path)
        } else {
            format!("{}::{}", below(prefix, &node.path), node.qualname)
        };
        let docs = count(node.docs, "doc", "docs");
        found.push(Finding {
            kind: FindingKind::Missing,
            fails: true,
            location: was.clone(),
            said: format!("its code is not found (ID {}); {docs}", node.id),
            fix_lines: vec![
                format!("vnoc relink {} <node>", node.id),
                "or remove it in VS Code if the code is gone".to_string(),
            ],
            path: below(prefix, &node.path),
            message: format!(
                "documented code not found: was {was} · ID {} · {docs}",
                node.id
            ),
            fix: format!(
                "vnoc relink {} <node> if the code moved; remove it in VS Code if the code is gone",
                node.id
            ),
            repo_path: RepoPath::new(node.path.clone()).ok(),
            id: Some(node.id),
        });
    }

    for lost in index.lost_markers() {
        let location = if lost.qualname.is_empty() {
            below(prefix, &lost.path)
        } else {
            format!("{}::{}", below(prefix, &lost.path), lost.qualname)
        };
        found.push(Finding {
            kind: FindingKind::LostMarker,
            fails: true,
            location: location.clone(),
            said: format!(
                "its {} is gone (ID {}); found by its name only",
                marker_words(lost.kind),
                lost.id
            ),
            fix_lines: vec![format!("vnoc repair {}", crate::quote::shell(&location))],
            path: below(prefix, &lost.path),
            message: format!(
                "the {} of {location} is gone (ID {}): the node was found by its name only",
                marker_of(lost.kind),
                lost.id
            ),
            // a command is there to be run, so it is quoted here too: unquoted, a shell reads the `<` of `<S as Display>::fmt` as a redirect
            fix: format!("vnoc repair {}", crate::quote::shell(&location)),
            repo_path: RepoPath::new(lost.path.clone()).ok(),
            id: Some(lost.id),
        });
    }

    let git_root = project.git_root();
    for problem in index.duplicate_ids(git_root) {
        found.push(from_problem(project, &problem, FindingKind::DuplicateId));
    }
    for problem in index.broken(git_root) {
        found.push(from_problem(project, &problem, FindingKind::Broken));
    }

    for failed in index.failed() {
        found.push(Finding {
            kind: FindingKind::Unread,
            fails: false,
            location: below(prefix, &failed.path),
            said: format!("the driver could not read it: {}", first_line(&failed.error)),
            fix_lines: vec![
                "fix the file; V-NOC reads it again when it parses".to_string(),
                "(a warning: it does not fail the check)".to_string(),
            ],
            path: below(prefix, &failed.path),
            message: format!("the driver could not read it: {}", first_line(&failed.error)),
            fix: "fix the file; V-NOC reads it again when it parses (a warning: it does not fail the check)".to_string(),
            repo_path: RepoPath::new(failed.path.clone()).ok(),
            id: None,
        });
    }

    found.extend(page_findings(index, project));

    if let Some(only) = only {
        found.retain(|f| {
            f.repo_path
                .as_ref()
                .is_some_and(|path| only.iter().any(|keep| keep == path))
        });
    }
    found
}
