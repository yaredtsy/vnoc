//! Attach a doc to a function, class, file or folder: ID → marker → `node.toml` → doc file (`04-storage/03-writing-safely.md` §3).
//!
//! The order is chosen so that stopping after any step leaves something harmless: a marker without a node folder is an unused ID,
//! and a node folder without a doc is a node with no docs. The marker is written first, and a marker that cannot be written
//! does not stop the attach: the doc is then attached by name (`id_in_code = "no"`).
//!
//! The marker is a docstring line for a function or class (the driver plans it), a header comment for a file (the driver plans it),
//! and a `.vnoc-id` file for a folder (the core writes it: no language is involved).
//!
//! The refusals that are **rules** about a note live here, before anything is written, so every caller has them: a title the node already has
//! (unless `again`), a body that is too big or brings its own frontmatter, a tag or an author V-NOC cannot write (`AttachOptions`).

use std::borrow::Cow;
use std::path::PathBuf;
use std::sync::RwLock;

use vnoc_domain::{
    IdInCode, LocationKey, LocationKeyError, NoFreeId, NodeId, NodeKind, NodeToml, RepoPath,
    first_free_id,
};
use vnoc_driver_protocol::{DefKind, PlanFileIdParams, PlanId, PlanIdsParams, TextEdit};

use super::edits::{EditSink, apply_text_edits};
use super::folder_marker;
use crate::driver_host::DriverHost;
use crate::index::Index;
use crate::project::Project;
use crate::protocol::{AttachParams, AttachResult, Document};
use crate::tours::{self, rebase::Edited};
use crate::userdata::{
    DocFormat, NewDoc, UserData, UserDataError, after_frontmatter, is_tag, page_title,
    without_own_title,
};

/// The longest body a doc is made with: a note is a note.
pub const MAX_BODY_BYTES: usize = 256 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum AttachError {
    #[error(transparent)]
    BadKey(#[from] LocationKeyError),
    #[error("`{0}` is not in the index (is the file saved, and does a driver read it?)")]
    NotInIndex(String),
    #[error("the document is not the file of `{0}`")]
    WrongDocument(String),
    #[error("`{0}` needs the open document: its ID goes into the file")]
    MissingDocument(String),
    #[error(transparent)]
    NoFreeId(#[from] NoFreeId),
    #[error(transparent)]
    UserData(#[from] UserDataError),
    #[error("a doc needs a title: one line of text")]
    BadTitle,
    /// the title's ending (`.md` or `.html`) says one kind and something else asked for the other: `asks` is that something, in words
    #[error("the title ends in {ending} but {asks}")]
    TitleEnding { ending: &'static str, asks: String },
    #[error("the body is over 256 KB: a note is at most that")]
    BodyTooLarge,
    #[error(
        "the body starts with its own --- frontmatter block: leave the frontmatter out, V-NOC writes it (node, hint, author, tags)"
    )]
    BodyHasFrontmatter,
    #[error("`{0}` is not a tag: lower-case letters, digits and `-`")]
    BadTag(String),
    #[error("the author is not one line of text")]
    BadAuthor,
    /// The node has a doc with this title already: `path` is that doc's file.
    #[error("this node already has \"{title}\" → {} (edit that file, or --again)", .path.display())]
    TitleTaken { title: String, path: PathBuf },
}

/// What an attach is asked for beyond what the editor's request says (`AttachParams`).
#[derive(Debug, Default)]
pub struct AttachOptions {
    /// Markdown: the text after the heading. HTML: the whole page. Empty for a doc of the heading alone, or of the starter page
    pub body: String,
    /// which kind of doc to make: `<name>.md`, or `<name>.html` (a page)
    pub format: DocFormat,
    /// the frontmatter's `author:`
    pub author: Option<String>,
    /// the frontmatter's `tags:`: lower-case letters, digits and `-`
    pub tags: Vec<String>,
    /// allow a second doc with a title the node already has (it becomes `<name>-2.md` or `<name>-2.html`)
    pub again: bool,
    /// write no ID into the code for this attach, whatever `vnoc.toml` says: the doc is attached by name
    pub no_marker: bool,
}

impl AttachOptions {
    /// What the extension's attach has always done: a second attach with the same title is a second doc, and the project decides on the ID.
    /// `format` is what the request asked for (`AttachParams::format`).
    pub fn editor(format: DocFormat) -> AttachOptions {
        AttachOptions {
            again: true,
            format,
            ..AttachOptions::default()
        }
    }
}

/// The ending of a title that says the kind of doc, in lower case, with the kind it makes.
const TITLE_ENDINGS: [(&str, DocFormat); 2] = [(".html", DocFormat::Html), (".md", DocFormat::Md)];

/// The title rule (`docs/39` §1), the one place: the title trimmed, an ending `.html` or `.md` (any case) taken off, once, and trimmed again.
/// Returns the title that is left, and the kind the ending says (`None` when there is no ending). The title may be empty: the caller refuses it.
pub fn title_without_ending(title: &str) -> (String, Option<DocFormat>) {
    let title = title.trim();
    let lower = title.to_ascii_lowercase();
    for (ending, format) in TITLE_ENDINGS {
        if lower.ends_with(ending) {
            return (
                title[..title.len() - ending.len()].trim().to_string(),
                Some(format),
            );
        }
    }
    (title.to_string(), None)
}

/// The title and the kind of a new doc. `asked` is what else was asked for, when something was, with its words for the refusal
/// (`--html asks for an HTML page`). An ending decides when there is one; an `asked` that disagrees with it is refused, never guessed.
/// Without an ending the kind is `asked`'s, else a note. A title with nothing left after the ending is `BadTitle`.
pub fn resolve_title(
    title: &str,
    asked: Option<(DocFormat, &str)>,
) -> Result<(String, DocFormat), AttachError> {
    let (left, ending) = title_without_ending(title);
    let format = match (ending, asked) {
        (Some(by_ending), Some((by_ask, words))) if by_ending != by_ask => {
            let ending = TITLE_ENDINGS
                .iter()
                .find(|(_, f)| *f == by_ending)
                .map_or(".md", |(e, _)| e);
            return Err(AttachError::TitleEnding {
                ending,
                asks: words.to_string(),
            });
        }
        (Some(format), _) => format,
        (None, Some((format, _))) => format,
        (None, None) => DocFormat::Md,
    };
    if left.is_empty() {
        return Err(AttachError::BadTitle);
    }
    Ok((left, format))
}

/// What a marker wrote, for the caller that says so to its user.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MarkerWritten {
    /// an `ID:` line or a `# FileID:` comment, now at this line (1-based) of the file
    Line(u32),
    /// a `.vnoc-id` file in the folder
    FolderFile,
}

/// What a flow did: the answer the editor gets, and what was written into the code.
#[derive(Debug)]
pub struct Done<T> {
    pub result: T,
    /// `None` when the code was not touched (the node had its ID, or none was allowed, or the marker could not be written)
    pub marker: Option<MarkerWritten>,
}

/// What an attach did.
pub type Attached = Done<AttachResult>;

/// What an attach works with.
pub struct Env<'a> {
    pub project: &'a Project,
    pub index: &'a RwLock<Index>,
    pub host: &'a DriverHost,
    /// who applies the edit that puts an ID into a file: the editor, or the disk
    pub edits: EditSink,
}

/// The document an ID is written into, as `document_for` found it.
pub(super) enum MarkerDoc<'a> {
    /// a folder: its marker is a file the core writes, no document is involved
    Folder,
    Open(Cow<'a, Document>),
    /// the file could not be read as text (`EditSink::Disk` only): the reason, for the notice. The attach goes on by name.
    Unreadable(String),
}

/// What the doc is attached to, with what the index knows of its ID.
pub(super) enum Target {
    Def {
        in_code: Option<NodeId>,
        kind: DefKind,
    },
    File {
        in_code: Option<NodeId>,
    },
    Folder {
        in_code: Option<NodeId>,
    },
}

impl Target {
    pub(super) fn kind(&self) -> NodeKind {
        match self {
            Target::Def {
                kind: DefKind::Class,
                ..
            } => NodeKind::Class,
            Target::Def {
                kind: DefKind::Function,
                ..
            } => NodeKind::Function,
            Target::File { .. } => NodeKind::File,
            Target::Folder { .. } => NodeKind::Folder,
        }
    }

    pub(super) fn in_code(&self) -> Option<NodeId> {
        match self {
            Target::Def { in_code, .. } | Target::File { in_code } | Target::Folder { in_code } => {
                *in_code
            }
        }
    }
}

/// A key with `::` names a def; a bare repo path names a file or a folder (the tree's ids, `index::Node::id`).
pub(super) fn find_target(index: &Index, key: &str) -> Result<(LocationKey, Target), AttachError> {
    let not_in_index = || AttachError::NotInIndex(key.to_string());
    if key.contains("::") {
        let location: LocationKey = key.parse()?;
        let def = index.def_at(&location).ok_or_else(not_in_index)?;
        let in_code = def.id.as_deref().and_then(|text| NodeId::parse(text).ok());
        return Ok((
            location,
            Target::Def {
                in_code,
                kind: def.kind,
            },
        ));
    }
    let path = RepoPath::new(key).map_err(|_| not_in_index())?;
    let whole = LocationKey::new(path.clone(), "", 1).expect("occurrences are 1-based");
    if index.is_file(&path) {
        Ok((
            whole,
            Target::File {
                in_code: index.file_id(&path),
            },
        ))
    } else if index.is_folder(&path) {
        Ok((
            whole,
            Target::Folder {
                in_code: index.folder_id(&path),
            },
        ))
    } else {
        Err(not_in_index())
    }
}

/// What [`ensure_node`] settled: the node's ID, and what was written for it.
#[derive(Debug)]
pub struct Ensured {
    pub id: NodeId,
    pub location: LocationKey,
    pub kind: NodeKind,
    /// whether the ID is in the code now (it was, or the marker was written)
    pub id_in_code: bool,
    /// `None` when the code was not touched (the node had its ID, or none was allowed, or the marker could not be written)
    pub marker: Option<MarkerWritten>,
    /// why the marker could not be written, in words for the user
    pub notice: Option<String>,
}

/// Steps 1 to 3 of an attach, with no doc: the node's ID (the one in the code, else the one its location already has, else a new one), the marker
/// in the code for a node that has none and is allowed one, and `node.toml`. `markers` is the editor's first-time answer (`AttachParams::markers`);
/// `no_marker` is this call's own "no". `before_marker` is asked once the ID is known and before anything is written: an `Err` writes nothing
/// (`attach` refuses a title the node already has there).
pub async fn ensure_node(
    env: &mut Env<'_>,
    key: &str,
    document: Option<&Document>,
    markers: Option<bool>,
    no_marker: bool,
    before_marker: impl FnOnce(&UserData, &NodeId) -> Result<(), AttachError>,
) -> Result<Ensured, AttachError> {
    let (location, target) = find_target(&env.index.read().unwrap(), key)?;
    let document = document_for(env, &target, &location, key, document)?;

    let data = UserData::new(env.project.git_root());
    let settings = data.settings()?;
    // the question is asked once per project: afterwards `vnoc.toml` answers it; `no_marker` is this call's own "no"
    let project_says = if settings.initialized {
        settings.markers
    } else {
        markers.unwrap_or(true)
    };
    let markers_on = project_says && !no_marker;

    // 1. which ID: the one in the code, else the one this location already has, else a new one
    let in_code = target.in_code();
    let existing = if in_code.is_some() {
        None
    } else {
        data.find_node_at(&location)
    };
    let (id, is_new) = match (in_code, existing) {
        (Some(id), _) | (None, Some(id)) => (id, false),
        (None, None) => (first_free_id(&location, |id| data.is_taken(id))?, true),
    };
    before_marker(&data, &id)?;

    // 2. the marker, for a node that has none and is allowed one
    let mut notice = None;
    let mut marker = None;
    let mut id_in_code = in_code.is_some();
    if is_new && markers_on {
        match write_marker(env, &target, &location, &id, &document).await {
            Ok(written) => {
                id_in_code = true;
                marker = Some(written);
            }
            Err(reason) => {
                notice = Some(format!(
                    "The ID could not be written ({reason}); this doc is attached by name."
                ))
            }
        }
    }

    // 3. `.vnoc/`: first time set up, then the node
    data.initialize(markers.unwrap_or(true))?;
    let mut toml = NodeToml::new(&location);
    toml.set_id_in_code(if id_in_code {
        IdInCode::Yes
    } else {
        IdInCode::No
    });
    toml.set_kind(&target.kind());
    data.create_node(&id, &toml)?;
    Ok(Ensured {
        id,
        kind: target.kind(),
        location,
        id_in_code,
        marker,
        notice,
    })
}

pub async fn attach(
    mut env: Env<'_>,
    params: AttachParams,
    options: AttachOptions,
) -> Result<Attached, AttachError> {
    check_note(&params.title, &options)?;
    // a title the node has is refused before anything is written
    let refuse_a_title_held = |data: &UserData, id: &NodeId| {
        if options.again {
            return Ok(());
        }
        refuse_titles_held(data, id, &params.title, &options)
    };
    let ensured = ensure_node(
        &mut env,
        &params.key,
        params.document.as_ref(),
        params.markers,
        options.no_marker,
        refuse_a_title_held,
    )
    .await?;

    // 4. the doc
    let data = UserData::new(env.project.git_root());
    let location = &ensured.location;
    let hint = if location.qualname().is_empty() {
        location.path().to_string()
    } else {
        location.to_string()
    };
    // V-NOC writes the title as the heading of a note: a body that starts with it is not given it twice. A page has no heading of V-NOC's.
    let (body, title_line_dropped) = match options.format {
        DocFormat::Md => without_own_title(&params.title, &options.body),
        DocFormat::Html => (options.body.as_str(), false),
    };
    let doc: PathBuf = data.create_doc(
        &ensured.id,
        &NewDoc {
            title: &params.title,
            hint: &hint,
            body,
            author: options.author.as_deref().map(str::trim),
            tags: &once_each(&options.tags),
            format: options.format,
        },
    )?;

    Ok(Done {
        result: AttachResult {
            id: ensured.id.to_string(),
            doc: doc.to_string_lossy().into_owned(),
            id_in_code: ensured.id_in_code,
            notice: ensured.notice,
            title_line_dropped,
        },
        marker: ensured.marker,
    })
}

/// The titles a new doc would be listed under: `title`, and for a page given as a body also its own (`<title>`, else the first `<h1>`). If a doc of the
/// node has either, that is `TitleTaken`. A page with no title of its own is checked by `title` alone.
fn refuse_titles_held(
    data: &UserData,
    id: &NodeId,
    title: &str,
    options: &AttachOptions,
) -> Result<(), AttachError> {
    title_held(data, id, title)?;
    if options.format == DocFormat::Html
        && let Some(own) = page_title(&options.body)
    {
        title_held(data, id, &own)?;
    }
    Ok(())
}

/// A doc of the node with this title, of either kind (a Markdown "Flow" refuses a page "Flow" and the other way round), is an error that names its file.
/// The titles are compared trimmed and in lower case.
fn title_held(data: &UserData, id: &NodeId, title: &str) -> Result<(), AttachError> {
    match data
        .docs_of(id)
        .into_iter()
        .find(|doc| doc.title.trim().to_lowercase() == title.trim().to_lowercase())
    {
        Some(held) => Err(AttachError::TitleTaken {
            title: held.title,
            path: held.path,
        }),
        None => Ok(()),
    }
}

/// The rules about the note itself, asked before anything is read or written.
pub fn check_note(title: &str, options: &AttachOptions) -> Result<(), AttachError> {
    let one_line = |text: &str| !text.trim().is_empty() && !text.chars().any(char::is_control);
    if !one_line(title) {
        return Err(AttachError::BadTitle);
    }
    if options.author.as_deref().is_some_and(|a| !one_line(a)) {
        return Err(AttachError::BadAuthor);
    }
    if let Some(bad) = options.tags.iter().find(|tag| !is_tag(tag)) {
        return Err(AttachError::BadTag(bad.clone()));
    }
    if options.body.len() > MAX_BODY_BYTES {
        return Err(AttachError::BodyTooLarge);
    }
    // blank lines before it do not hide it; a lone `---` (a rule) with no closing line is Markdown, not a frontmatter block
    if after_frontmatter(options.body.trim_start()).is_some() {
        return Err(AttachError::BodyHasFrontmatter);
    }
    Ok(())
}

/// `tags` with a tag given twice kept once, in the order first given.
fn once_each(tags: &[String]) -> Vec<String> {
    let mut seen: Vec<String> = Vec::with_capacity(tags.len());
    for tag in tags {
        if !seen.contains(tag) {
            seen.push(tag.clone());
        }
    }
    seen
}

/// A function, class or file marker is an edit of the node's own file: the open document (the editor), or the file itself (`Disk`, when no
/// document is given). A folder has no document.
pub(super) fn document_for<'a>(
    env: &Env<'_>,
    target: &Target,
    location: &LocationKey,
    key: &str,
    document: Option<&'a Document>,
) -> Result<MarkerDoc<'a>, AttachError> {
    let path = env.project.git_root().join(location.path().as_str());
    match (target, document) {
        (Target::Folder { .. }, _) => Ok(MarkerDoc::Folder),
        (_, Some(document)) => {
            if document.uri.to_file_path().ok() != Some(path) {
                return Err(AttachError::WrongDocument(key.to_string()));
            }
            Ok(MarkerDoc::Open(Cow::Borrowed(document)))
        }
        (_, None) if env.edits.is_disk() => Ok(match Document::from_disk(&path) {
            Ok(document) => MarkerDoc::Open(Cow::Owned(document)),
            Err(e) => MarkerDoc::Unreadable(e.to_string()),
        }),
        (_, None) => Err(AttachError::MissingDocument(key.to_string())),
    }
}

/// Writes the ID where the node is: the driver plans a def's or a file's line and the sink applies it; the core writes a folder's `.vnoc-id`.
/// `Err` says why not, in words for the user.
pub(super) async fn write_marker(
    env: &mut Env<'_>,
    target: &Target,
    location: &LocationKey,
    id: &NodeId,
    document: &MarkerDoc<'_>,
) -> Result<MarkerWritten, String> {
    match (target, document) {
        (_, MarkerDoc::Unreadable(reason)) => Err(reason.clone()),
        (Target::Def { .. }, MarkerDoc::Open(document)) => {
            write_def_marker(env, location, id, document).await
        }
        (Target::File { .. }, MarkerDoc::Open(document)) => {
            write_file_marker(env, location, id, document).await
        }
        _ => write_folder_marker(env.project.git_root(), location.path(), id)
            .map(|()| MarkerWritten::FolderFile),
    }
}

/// Plans the `ID:` line with the driver and has the sink apply it. `Err` says why not, in words for the user.
async fn write_def_marker(
    env: &mut Env<'_>,
    location: &LocationKey,
    id: &NodeId,
    document: &Document,
) -> Result<MarkerWritten, String> {
    let ask = PlanIdsParams {
        text: document.text.clone(),
        file: Some(location.path().as_str().to_string()),
        root: Some(env.project.git_root().to_string_lossy().into_owned()),
        version: i64::from(document.version),
        ids: vec![PlanId {
            qualname: location.qualname().to_string(),
            occurrence: location.occurrence(),
            id: id.to_string(),
            replace_existing: false,
        }],
    };
    let plan = env
        .host
        .plan_ids(location.path().as_str(), &ask)
        .await
        .map_err(|e| e.to_string())?;
    if let Some(skipped) = plan.skipped.first() {
        return Err(skipped.reason.clone());
    }
    if plan.edits.is_empty() {
        return Err("the function is not in the open document".into());
    }
    apply_edits(
        env,
        document,
        location.path(),
        "V-NOC: add an ID",
        &plan.edits,
    )
    .await?;
    let first = plan.written.first().map(|w| w.span.start);
    Ok(MarkerWritten::Line(line_of(first, &plan.edits)))
}

/// The 1-based line of what was written: where the plan says it is (in the new text), else where the first edit begins.
fn line_of(written: Option<vnoc_driver_protocol::Position>, edits: &[TextEdit]) -> u32 {
    written
        .or_else(|| edits.first().map(|e| e.range.start))
        .map_or(1, |at| at.line + 1)
}

/// Plans the `# FileID:` comment with the driver and has the sink apply it.
async fn write_file_marker(
    env: &mut Env<'_>,
    location: &LocationKey,
    id: &NodeId,
    document: &Document,
) -> Result<MarkerWritten, String> {
    let ask = PlanFileIdParams {
        text: document.text.clone(),
        file: Some(location.path().as_str().to_string()),
        root: Some(env.project.git_root().to_string_lossy().into_owned()),
        version: i64::from(document.version),
        id: id.to_string(),
    };
    let plan = env
        .host
        .plan_file_id(location.path().as_str(), &ask)
        .await
        .map_err(|e| e.to_string())?;
    if let Some(reason) = plan.skipped {
        return Err(reason);
    }
    apply_edits(
        env,
        document,
        location.path(),
        "V-NOC: add a file ID",
        &plan.edits,
    )
    .await?;
    let first = plan.written.as_ref().map(|w| w.span.start);
    Ok(MarkerWritten::Line(line_of(first, &plan.edits)))
}

/// Writes `.vnoc-id` in the folder. The core does it itself: nobody has it open, and no language is involved.
fn write_folder_marker(
    git_root: &std::path::Path,
    folder: &RepoPath,
    id: &NodeId,
) -> Result<(), String> {
    folder_marker::write(&git_root.join(folder.as_str()), id).map_err(|e| match e.kind() {
        std::io::ErrorKind::AlreadyExists => format!(
            "the folder already has a {} that V-NOC cannot read",
            folder_marker::FILE_NAME
        ),
        _ => e.to_string(),
    })
}

/// The one place a marker edit is applied (checked: it is the only caller of `EditSink::apply`). The tours that have a stop in the file are
/// told what happened to it, so V-NOC's own edit does not make them stale (`docs/26-tours/01-on-disk.md` §7). A tour never fails the edit.
async fn apply_edits(
    env: &mut Env<'_>,
    document: &Document,
    path: &RepoPath,
    label: &str,
    edits: &[TextEdit],
) -> Result<(), String> {
    env.edits.apply(document, label, edits).await?;
    match apply_text_edits(&document.text, edits) {
        Ok(after) => {
            let edited = Edited {
                path,
                before: &document.text,
                after: &after,
                edits,
            };
            let vnoc_root = tours::store::vnoc_root(env.project.git_root());
            if let Err(e) =
                tours::rebase::rebase(&vnoc_root, env.project, env.index, env.host, &edited).await
            {
                tracing::warn!("tours: the tours in {path} were not rebased after the edit: {e}");
            }
        }
        Err(e) => tracing::warn!("tours: the edited text of {path} could not be made: {e}"),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with_body(body: &str) -> AttachOptions {
        AttachOptions {
            body: body.into(),
            ..AttachOptions::default()
        }
    }

    #[test]
    fn a_title_the_node_has_is_taken_by_either_kind_and_the_editor_asks_for_what_it_wants() {
        let dir = std::env::temp_dir().join(format!("vnoc-attach-title-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        crate::testdir::remove_at_end(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let data = UserData::new(&dir);
        data.initialize(true).unwrap();
        let location = LocationKey::new(RepoPath::new("a.py").unwrap(), "f", 1).unwrap();
        let id = first_free_id(&location, |_| false).unwrap();
        data.create_node(&id, &NodeToml::new(&location)).unwrap();
        let make = |title: &str, format| {
            data.create_doc(
                &id,
                &NewDoc {
                    title,
                    hint: "a.py::f",
                    body: "",
                    author: None,
                    tags: &[],
                    format,
                },
            )
            .unwrap()
        };
        let held = |title: &str| title_held(&data, &id, title);
        assert!(held("Flow").is_ok());
        let md = make("Flow", DocFormat::Md);
        // a note called Flow refuses a page called Flow, whatever the case and the spaces round it
        for title in ["Flow", " flow ", "FLOW"] {
            assert!(
                matches!(held(title), Err(AttachError::TitleTaken { path, .. }) if path == md),
                "{title:?}"
            );
        }
        assert!(held("Flows").is_ok());
        // and a page called Retry refuses a note called Retry
        let page_path = make("Retry", DocFormat::Html);
        assert!(
            matches!(held("retry"), Err(AttachError::TitleTaken { title, path }) if title == "Retry" && path == page_path)
        );
        // a page given as a body is also listed under its own title: that one counts too, unless the title is the only one it has
        let by = |format, body: &str| AttachOptions {
            format,
            body: body.into(),
            ..AttachOptions::default()
        };
        let page = |title: &str| format!("<title>{title}</title><p>x</p>");
        let held_by =
            |title: &str, options: &AttachOptions| refuse_titles_held(&data, &id, title, options);
        assert!(matches!(
            held_by("Other", &by(DocFormat::Html, &page(" FLOW "))),
            Err(AttachError::TitleTaken { path, .. }) if path == md
        ));
        assert!(matches!(
            held_by("Other", &by(DocFormat::Html, "<h1>Retry</h1>")),
            Err(AttachError::TitleTaken { path, .. }) if path == page_path
        ));
        assert!(matches!(
            held_by("flow", &by(DocFormat::Html, &page("New"))),
            Err(AttachError::TitleTaken { .. })
        ));
        assert!(held_by("Other", &by(DocFormat::Html, &page("New"))).is_ok());
        assert!(held_by("Other", &by(DocFormat::Html, "<p>no title</p>")).is_ok());
        assert!(held_by("Other", &by(DocFormat::Html, "")).is_ok());
        // a Markdown body is not read for a page title
        assert!(held_by("Other", &by(DocFormat::Md, &page("Flow"))).is_ok());
        // the editor asks for a note unless the request says page, and a second doc with a held title is its habit
        assert_eq!(AttachOptions::editor(DocFormat::Md).format, DocFormat::Md);
        assert_eq!(
            AttachOptions::editor(DocFormat::Html).format,
            DocFormat::Html
        );
        assert!(AttachOptions::editor(DocFormat::Md).again);
        assert_eq!(AttachOptions::default().format, DocFormat::Md);
    }

    #[test]
    fn a_title_ending_decides_the_kind_and_is_taken_off() {
        let none = |t: &str| resolve_title(t, None).unwrap();
        let (md, html) = (DocFormat::Md, DocFormat::Html);
        // the table of docs/39 §1
        assert_eq!(none("flow.html"), ("flow".to_string(), html));
        assert_eq!(none("flow.md"), ("flow".to_string(), md));
        assert_eq!(none("Flow"), ("Flow".to_string(), md));
        assert_eq!(none("  Flow.HTML  "), ("Flow".to_string(), html));
        assert_eq!(none("Flow.Md"), ("Flow".to_string(), md));
        // no ending: the button (`asked`) decides
        assert_eq!(
            resolve_title("flow", Some((html, "x"))).unwrap(),
            ("flow".to_string(), html)
        );
        // an ending that agrees with what was asked is no conflict
        assert_eq!(
            resolve_title("flow.html", Some((html, "x"))).unwrap(),
            ("flow".to_string(), html)
        );
        // one ending only, and what is left is trimmed again
        assert_eq!(none("a.md.html"), ("a.md".to_string(), html));
        assert_eq!(none("a.html.md"), ("a.html".to_string(), md));
        assert_eq!(none("a .html"), ("a".to_string(), html));
        // a dot or the word alone is a title
        assert_eq!(none("html"), ("html".to_string(), md));
        assert_eq!(none("my.htmlx"), ("my.htmlx".to_string(), md));
        // nothing left after the ending: refused as an empty title is
        for empty in ["", "  ", ".html", " .md ", ".HTML", " . md"] {
            let r = resolve_title(empty, None);
            if empty == " . md" {
                // `. md` is not an ending: it is a title
                assert!(r.is_ok(), "{empty:?}");
            } else {
                assert!(matches!(r, Err(AttachError::BadTitle)), "{empty:?}");
            }
        }
        // the ending against what else was asked: both are named
        let e = resolve_title("flow.md", Some((html, "--html asks for an HTML page"))).unwrap_err();
        assert_eq!(
            e.to_string(),
            "the title ends in .md but --html asks for an HTML page"
        );
        let e = resolve_title(
            "flow.html",
            Some((md, "--body-file notes.md asks for a note")),
        )
        .unwrap_err();
        assert_eq!(
            e.to_string(),
            "the title ends in .html but --body-file notes.md asks for a note"
        );
    }

    #[test]
    fn a_tag_given_twice_is_kept_once_in_the_order_first_given() {
        let tags = |list: &[&str]| list.iter().map(|t| t.to_string()).collect::<Vec<_>>();
        assert_eq!(
            once_each(&tags(&["plan", "billing", "plan", "x", "billing"])),
            tags(&["plan", "billing", "x"])
        );
        assert_eq!(once_each(&[]), Vec::<String>::new());
    }

    #[test]
    fn the_rules_about_a_note_are_asked_before_anything_is_written() {
        let ok = AttachOptions::default();
        assert!(check_note("Why we parse twice", &ok).is_ok());
        for bad in ["", "  ", "two\nlines", "tab\there"] {
            assert!(
                matches!(check_note(bad, &ok), Err(AttachError::BadTitle)),
                "{bad:?}"
            );
        }
        // the size: exactly 256 KB is a note, one byte more is not
        assert!(check_note("T", &with_body(&"x".repeat(MAX_BODY_BYTES))).is_ok());
        assert!(matches!(
            check_note("T", &with_body(&"x".repeat(MAX_BODY_BYTES + 1))),
            Err(AttachError::BodyTooLarge)
        ));
        // a body with its own frontmatter block; a lone `---` is a rule
        for body in ["---\na: b\n---\n", "\n \n---\r\na: b\r\n---\r\ntext"] {
            assert!(
                matches!(
                    check_note("T", &with_body(body)),
                    Err(AttachError::BodyHasFrontmatter)
                ),
                "{body:?}"
            );
        }
        for body in ["---\nno closing line\n", "text\n---\na: b\n---\n", ""] {
            assert!(check_note("T", &with_body(body)).is_ok(), "{body:?}");
        }
        // tags
        let tagged = |tags: &[&str]| AttachOptions {
            tags: tags.iter().map(|t| t.to_string()).collect(),
            ..AttachOptions::default()
        };
        assert!(check_note("T", &tagged(&["plan", "v2", "why-not", "2024"])).is_ok());
        for bad in ["Plan", "two words", "", "under_score", "caf\u{e9}", "a/b"] {
            assert!(
                matches!(check_note("T", &tagged(&["plan", bad])), Err(AttachError::BadTag(t)) if t == bad),
                "{bad:?}"
            );
        }
        // the author
        let by = |author: &str| AttachOptions {
            author: Some(author.into()),
            ..AttachOptions::default()
        };
        assert!(check_note("T", &by("claude-code")).is_ok());
        assert!(check_note("T", &by("Ana Perez")).is_ok());
        for bad in ["", " ", "a\nb"] {
            assert!(
                matches!(check_note("T", &by(bad)), Err(AttachError::BadAuthor)),
                "{bad:?}"
            );
        }
    }

    /// docs/43 §4.5: every text request says its root, the one `outline_file` sends, so a driver can read the project's settings.
    #[tokio::test]
    async fn the_text_requests_of_an_attach_and_a_locate_say_their_root() {
        use crate::driver_host::tests::{connected, preset};
        use serde_json::json;

        let dir = std::env::temp_dir().join(format!("vnoc-attach-root-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        crate::testdir::remove_at_end(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let project = Project::open(&dir).unwrap();
        let root = project.git_root().to_string_lossy().into_owned();
        let index = RwLock::new(Index::default());
        let host = DriverHost::default();
        let (client, mut fake) = connected().await;
        preset(&host, vec![client]).await;

        let document = Document {
            uri: async_lsp::lsp_types::Url::from_file_path(project.git_root().join("a.fake"))
                .unwrap(),
            version: 3,
            text: "fn f\n".into(),
        };
        let id = NodeId::parse("0000000000000000000000000A").unwrap();
        let def: LocationKey = "a.fake::f".parse().unwrap();
        let mut env = Env {
            project: &project,
            index: &index,
            host: &host,
            edits: EditSink::Disk,
        };

        // each answer refuses, so that nothing is written
        let refusal = |skipped: serde_json::Value| json!({ "version": 3, "edits": [], "written": null, "skipped": skipped, "unmatched": [], "text_hash": "" });
        let (written, frame) =
            tokio::join!(write_def_marker(&mut env, &def, &id, &document), async {
                let frame = fake.read().await;
                let skipped = json!([{ "qualname": "f", "occurrence": 1, "reason": "no" }]);
                let mut answer = refusal(skipped);
                answer["written"] = json!([]);
                fake.answer(&frame["id"], answer).await;
                frame
            });
        assert_eq!(written.err().as_deref(), Some("no"));
        assert_eq!(frame["method"], "vnoc/planIds");
        assert_eq!(frame["params"]["file"], "a.fake");
        assert_eq!(frame["params"]["root"], root.as_str());

        // the file marker reads only the key's path
        let (written, frame) =
            tokio::join!(write_file_marker(&mut env, &def, &id, &document), async {
                let frame = fake.read().await;
                fake.answer(&frame["id"], refusal(json!("no"))).await;
                frame
            });
        assert_eq!(written.err().as_deref(), Some("no"));
        assert_eq!(frame["method"], "vnoc/planFileId");
        assert_eq!(frame["params"]["file"], "a.fake");
        assert_eq!(frame["params"]["root"], root.as_str());

        let asked = crate::identity::locate::locate(
            &project,
            &index,
            &host,
            crate::protocol::LocateParams {
                key: "a.fake::f".into(),
                document,
            },
        );
        let (found, frame) = tokio::join!(asked, async {
            let frame = fake.read().await;
            fake.answer(
                &frame["id"],
                json!({ "defs": [], "file_id": null, "syntax_errors": [] }),
            )
            .await;
            frame
        });
        assert!(found.expect("answered").is_none());
        assert_eq!(frame["method"], "vnoc/outline");
        assert_eq!(frame["params"]["file"], "a.fake");
        assert_eq!(frame["params"]["root"], root.as_str());
        assert_eq!(frame["params"]["text"], "fn f\n");
    }
}
