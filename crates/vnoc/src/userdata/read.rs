//! Reading `.vnoc/nodes/*/*/` back: every node folder becomes a record, and a broken one becomes a problem, never a failure
//! (one bad file from a merge must not stop the other two hundred docs from loading).

use std::borrow::Cow;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};
use vnoc_domain::{NodeId, NodeToml};

use super::{html_text, layout};

/// The two kinds of doc (`docs/36-html-docs.md`). Decided from the file name, here and nowhere else: a doc is `*.md` or `*.html`, and the
/// code asks for the format only where the content is read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DocFormat {
    #[default]
    Md,
    Html,
}

impl DocFormat {
    /// Both kinds, in the order the endings are tried when a doc is named without one.
    pub const ALL: [DocFormat; 2] = [DocFormat::Md, DocFormat::Html];

    /// The format of a file name inside a node folder; `None` when it is not a doc. The endings are exact and lower case: `a.MD` and `a.htm` are not docs.
    pub fn of_file(name: &str) -> Option<DocFormat> {
        if name.ends_with(".md") {
            Some(DocFormat::Md)
        } else if name.ends_with(".html") {
            Some(DocFormat::Html)
        } else {
            None
        }
    }

    /// The ending, with its dot.
    pub fn ending(self) -> &'static str {
        match self {
            DocFormat::Md => ".md",
            DocFormat::Html => ".html",
        }
    }

    /// `name` without the ending of this format (a title when the doc has none of its own).
    pub fn stem(self, name: &str) -> &str {
        name.strip_suffix(self.ending()).unwrap_or(name)
    }
}

/// What is in one node folder.
#[derive(Debug)]
pub struct NodeRecord {
    pub toml: NodeToml,
    /// file names of the `*.md` and `*.html` files, sorted
    pub docs: Vec<String>,
}

/// Two records are the same when their `node.toml` text and their docs are.
impl PartialEq for NodeRecord {
    fn eq(&self, other: &NodeRecord) -> bool {
        self.docs == other.docs && self.toml.to_string() == other.toml.to_string()
    }
}

/// Something wrong in `.vnoc/`: a line for people, and the file to open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoadProblem {
    pub text: String,
    /// absolute path of the broken file or folder
    pub file: std::path::PathBuf,
}

#[derive(Default)]
pub struct LoadReport {
    pub records: Vec<(NodeId, NodeRecord)>,
    /// one line each, for people: which file, what is wrong
    pub problems: Vec<LoadProblem>,
}

pub fn load_all(root: &Path) -> LoadReport {
    let mut report = LoadReport::default();
    for shard in dirs_in(&layout::nodes_dir(root)) {
        for folder in dirs_in(&shard) {
            let name = folder
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            // folder names are IDs in canonical form: 26 characters, upper case
            let Some(id) = NodeId::parse(&name)
                .ok()
                .filter(|id| id.to_string() == name)
            else {
                report.problems.push(LoadProblem {
                    text: format!("{}: the folder name is not a node ID", shown(root, &folder)),
                    file: folder.clone(),
                });
                continue;
            };
            let file = folder.join("node.toml");
            match fs::read_to_string(&file)
                .map_err(|e| e.to_string())
                .and_then(|text| NodeToml::parse(&text).map_err(|e| e.to_string()))
            {
                Ok(toml) => report.records.push((
                    id,
                    NodeRecord {
                        toml,
                        docs: doc_files(&folder),
                    },
                )),
                Err(e) => report.problems.push(LoadProblem {
                    text: format!("{}: {e}", shown(root, &file)),
                    file: file.clone(),
                }),
            }
        }
    }
    // the tags' descriptions are read here too: a file that does not parse is a problem of `.vnoc/` like a `node.toml` that does not
    report
        .problems
        .extend(super::tags::read_descriptions(root).1);
    report
}

/// A path for people: relative to the repo (`.vnoc/nodes/ab/ID/node.toml`), never the absolute one.
fn shown(root: &Path, path: &Path) -> String {
    let inside = path
        .strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/");
    format!("{}/{inside}", layout::FOLDER)
}

/// The sub-folders of `dir` that are real folders (a symlink is not followed out of `.vnoc/`); none when `dir` is missing.
fn dirs_in(dir: &Path) -> Vec<std::path::PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return vec![];
    };
    let mut dirs: Vec<_> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| e.path())
        .collect();
    dirs.sort();
    dirs
}

/// The docs of a node folder: the files that end in `.md` or `.html`, both kinds together, sorted by name. (A folder called `x.html` is not one.)
pub(super) fn doc_files(folder: &Path) -> Vec<String> {
    let Ok(entries) = fs::read_dir(folder) else {
        return vec![];
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| DocFormat::of_file(n).is_some())
        .collect();
    names.sort();
    names
}

/// One doc of a node, as the UI lists it.
pub struct DocInfo {
    /// the file name inside the node folder
    pub file: String,
    /// Markdown: the first `# heading`; HTML: the `<title>`, else the first `<h1>`; else the file name without its ending
    pub title: String,
    pub format: DocFormat,
    /// the frontmatter's `author:`, when it has one
    pub author: Option<String>,
    /// the frontmatter's `tags:`, as written (lower-cased), in the order given
    pub tags: Vec<String>,
    pub path: std::path::PathBuf,
}

pub fn docs_of(root: &Path, id: &NodeId) -> Vec<DocInfo> {
    let folder = layout::node_dir(root, id);
    doc_files(&folder)
        .into_iter()
        .map(|file| {
            let path = folder.join(&file);
            let format = DocFormat::of_file(&file).unwrap_or_default();
            let read = fs::read_to_string(&path)
                .map(|text| frontmatter(&text, format))
                .unwrap_or_default();
            DocInfo {
                title: read.title.unwrap_or_else(|| format.stem(&file).to_string()),
                format,
                author: read.author,
                tags: read.tags,
                file,
                path,
            }
        })
        .collect()
}

/// The title of a Markdown doc: the first `# heading` after the frontmatter.
#[cfg(test)]
fn title_of(text: &str) -> Option<String> {
    split_doc(text, DocFormat::Md).0
}

/// What a doc says about itself: its title, and the two optional keys of its frontmatter (`docs/21-agent-cli/04-write-commands.md` §4).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Frontmatter {
    /// Markdown: the first `# heading` after the frontmatter. HTML: the text of `<title>`, else of the first `<h1>`. `None` when there is none
    pub title: Option<String>,
    /// `author: claude-code`
    pub author: Option<String>,
    /// `tags: [plan, billing]`, in the order written, lower-cased
    pub tags: Vec<String>,
}

/// The two optional keys of a doc's frontmatter. They are the same for both formats: the block comes first and says the same.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Keys {
    pub author: Option<String>,
    pub tags: Vec<String>,
}

/// Reads a doc's title (by its `format`), author and tags. A doc without the keys, or with a value this does not understand, has none of them: never an error
/// (a doc is a file anyone may edit by hand).
///
/// The values are read the way V-NOC writes them, and the way a person writes them by hand: `author: <text>` (a pair of quotes around it is taken
/// off), and tags as `tags: [a, b]` on one line (the brackets are optional, so `tags: plan` is one tag) or as a block list:
///
/// ```text
/// tags:
///   - plan
///   - billing
/// ```
///
/// Tags are lower-cased. The first line of a key wins; anything else this does not understand is no tags.
pub fn frontmatter(text: &str, format: DocFormat) -> Frontmatter {
    let Keys { author, tags } = keys(text);
    Frontmatter {
        title: split_doc(text, format).0,
        author,
        tags,
    }
}

/// The author and the tags of the frontmatter, as [`frontmatter`] describes them.
pub(super) fn keys(text: &str) -> Keys {
    let mut read = Keys::default();
    let Some((block, _)) = split_frontmatter(text) else {
        return read;
    };
    let (mut saw_author, mut saw_tags) = (false, false);
    let lines: Vec<&str> = block.lines().collect();
    for (at, line) in lines.iter().enumerate() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        match key {
            "author" if !saw_author => {
                saw_author = true;
                let value = unquoted(value);
                read.author = (!value.is_empty()).then(|| value.to_string());
            }
            "tags" if !saw_tags => {
                saw_tags = true;
                let value = value.trim();
                let items: Vec<&str> = if value.is_empty() {
                    // the block form: the `- x` lines that follow (blank lines between them do not end it)
                    lines[at + 1..]
                        .iter()
                        .map(|l| l.trim())
                        .filter(|l| !l.is_empty())
                        .map_while(|l| l.strip_prefix('-'))
                        .collect()
                } else {
                    let value = value
                        .strip_prefix('[')
                        .map_or(value, |inner| inner.strip_suffix(']').unwrap_or(inner));
                    value.split(',').collect()
                };
                read.tags = items
                    .into_iter()
                    .map(|tag| unquoted(tag).to_lowercase())
                    .filter(|tag| !tag.is_empty())
                    .collect();
            }
            _ => {}
        }
    }
    read
}

/// `value` without the space around it and without one pair of matching quotes.
fn unquoted(value: &str) -> &str {
    let value = value.trim();
    for quote in ['"', '\''] {
        if let Some(inner) = value
            .strip_prefix(quote)
            .and_then(|rest| rest.strip_suffix(quote))
        {
            return inner.trim();
        }
    }
    value
}

/// The frontmatter's lines and the text after it: `---` opens the doc and a line of `---` closes it, each line ended by `\n` or `\r\n` (a doc checked
/// out on Windows has the second). `None` when the doc has no frontmatter.
fn split_frontmatter(text: &str) -> Option<(&str, &str)> {
    let rest = text
        .strip_prefix("---\r\n")
        .or_else(|| text.strip_prefix("---\n"))?;
    rest.match_indices("\n---").find_map(|(at, closer)| {
        let after = &rest[at + closer.len()..];
        let after = after
            .strip_prefix("\r\n")
            .or_else(|| after.strip_prefix('\n'))?;
        Some((&rest[..at], after))
    })
}

/// The text after the frontmatter. `None` when the doc has no frontmatter.
pub(crate) fn after_frontmatter(text: &str) -> Option<&str> {
    split_frontmatter(text).map(|(_, after)| after)
}

/// A doc's text cut as search keeps it (`docs/20-search/03-doc-text.md` §1): its title (`None` when there is none, or it is empty) and its body,
/// the text after the frontmatter **without** the title's own words. The frontmatter is in neither. One rule for each format:
///
/// * Markdown: the title is the first `# heading` and the body is the text with that line taken out.
/// * HTML: the title is the `<title>`, else the first `<h1>`; the body is the words of the page (`html_text`), without the title's.
pub(super) fn split_doc(text: &str, format: DocFormat) -> (Option<String>, Cow<'_, str>) {
    let body = after_frontmatter(text).unwrap_or(text);
    match format {
        DocFormat::Md => split_markdown(body),
        DocFormat::Html => {
            let page = html_text::read_page(body);
            (page.title, Cow::Owned(page.body))
        }
    }
}

fn split_markdown(body: &str) -> (Option<String>, Cow<'_, str>) {
    let mut before = 0;
    for line in body.split_inclusive('\n') {
        if let Some(heading) = line.strip_prefix("# ") {
            let title = heading.trim();
            if title.is_empty() {
                break;
            }
            let after = before + line.len();
            return (
                Some(title.to_string()),
                Cow::Owned(format!("{}{}", &body[..before], &body[after..])),
            );
        }
        before += line.len();
    }
    (None, Cow::Borrowed(body))
}

#[cfg(test)]
mod tests {
    use super::{
        DocFormat, Frontmatter, doc_files, docs_of, frontmatter, layout, split_doc, title_of,
    };
    use vnoc_domain::NodeId;

    fn tags(list: &[&str]) -> Vec<String> {
        list.iter().map(|t| t.to_string()).collect()
    }

    #[test]
    fn a_doc_reads_its_author_and_tags_and_a_doc_without_them_reads_as_none() {
        let cases: [(&str, Option<&str>, Vec<String>); 14] = [
            (
                "---\nnode: X\nhint: a::b\nauthor: claude-code\ntags: [plan, billing]\n---\n# T\n",
                Some("claude-code"),
                tags(&["plan", "billing"]),
            ),
            ("---\nnode: X\nhint: a::b\n---\n# T\n", None, vec![]),
            ("# T\nno frontmatter at all\n", None, vec![]),
            ("", None, vec![]),
            // CRLF
            (
                "---\r\nnode: X\r\nauthor: a b\r\ntags: [x]\r\n---\r\n# T\r\n",
                Some("a b"),
                tags(&["x"]),
            ),
            // by hand: quotes, no brackets, other case, spaces, empties
            (
                "---\nauthor: \"Claude Code\"\ntags: Plan, 'billing' ,,\n---\n",
                Some("Claude Code"),
                tags(&["plan", "billing"]),
            ),
            // empty values, and the first line of a key wins
            (
                "---\nauthor:\ntags: []\nauthor: late\ntags: [late]\n---\n",
                None,
                vec![],
            ),
            // the block form, indented or not, with quotes, other case, blank lines, and a key after it
            (
                "---\nnode: X\ntags:\n  - Plan\n  - \"billing\"\n\n  - 'v2'\nauthor: z\n---\n",
                Some("z"),
                tags(&["plan", "billing", "v2"]),
            ),
            ("---\ntags:\n- plan\n- x\n---\n", None, tags(&["plan", "x"])),
            // `tags: plan` is one tag
            ("---\ntags: plan\n---\n", None, tags(&["plan"])),
            // a block with nothing the reader knows is no tags, and not an error
            ("---\ntags:\n  plan: yes\n---\n", None, vec![]),
            ("---\ntags:\nauthor: z\n---\n", Some("z"), vec![]),
            // a key inside the body is not the frontmatter's
            (
                "---\nnode: X\n---\nauthor: not me\ntags: [no]\n",
                None,
                vec![],
            ),
            // an unclosed block is no frontmatter
            ("---\nauthor: x\ntags: [y]\n", None, vec![]),
        ];
        for (text, author, expected) in cases {
            let read = frontmatter(text, DocFormat::Md);
            assert_eq!(read.author.as_deref(), author, "{text:?}");
            assert_eq!(read.tags, expected, "{text:?}");
        }
        assert_eq!(
            frontmatter("---\nnode: X\nauthor: a\n---\n# Why\n", DocFormat::Md),
            Frontmatter {
                title: Some("Why".into()),
                author: Some("a".into()),
                tags: vec![]
            }
        );
    }

    #[test]
    fn the_title_is_the_first_heading_after_the_frontmatter() {
        assert_eq!(
            title_of("---\r\nnode: X\r\n---\r\n# Why we parse twice\r\n\r\ntext").as_deref(),
            Some("Why we parse twice")
        );
        assert_eq!(
            title_of("---\nnode: X\nhint: a::b\n---\n# Why we parse twice\n\ntext").as_deref(),
            Some("Why we parse twice")
        );
        assert_eq!(title_of("no frontmatter\n# Here").as_deref(), Some("Here"));
        assert_eq!(title_of("---\nhint: # not a title\n---\ntext only"), None);
        assert_eq!(title_of("## second level only"), None);
    }

    #[test]
    fn a_doc_splits_into_its_title_and_its_body() {
        let cases: [(&str, Option<&str>, &str); 13] = [
            // with frontmatter: the body starts after it, without the title's line
            (
                "---\nnode: X\nhint: a::b\n---\n# Why\n\ntext\n",
                Some("Why"),
                "\ntext\n",
            ),
            // without frontmatter
            ("# Why\ntext\n", Some("Why"), "text\n"),
            // no heading: all of the text after the frontmatter
            (
                "---\nnode: X\n---\njust text\nmore\n",
                None,
                "just text\nmore\n",
            ),
            ("just text", None, "just text"),
            // a heading that is not the first line is still the first heading; the lines around it stay
            ("intro\n# Later\noutro\n", Some("Later"), "intro\noutro\n"),
            // `## ` is not a title
            ("## Second\ntext\n", None, "## Second\ntext\n"),
            // a `# ` inside the frontmatter is not a title, and the frontmatter is not in the body
            ("---\n# comment\nhint: # no\n---\ntext\n", None, "text\n"),
            ("---\n# comment\n---\n# Real\ntext", Some("Real"), "text"),
            // an empty heading is no title, and stays in the body
            ("# \ntext\n", None, "# \ntext\n"),
            // CRLF frontmatter, and the title's own line end is not part of the title
            (
                "---\r\nnode: X\r\n---\r\n# Why\r\n\r\ntext\r\n",
                Some("Why"),
                "\r\ntext\r\n",
            ),
            // a CRLF body, no frontmatter
            ("# Why\r\ntext\r\n", Some("Why"), "text\r\n"),
            // mixed line ends: opened with CRLF and closed with LF, and the other way round
            ("---\r\nnode: X\n---\n# Why\ntext", Some("Why"), "text"),
            ("---\nnode: X\r\n---\r\ntext\r\n", None, "text\r\n"),
        ];
        for (text, title, body) in cases {
            let (got_title, got_body) = split_doc(text, DocFormat::Md);
            assert_eq!(got_title.as_deref(), title, "{text:?}");
            assert_eq!(got_body, body, "{text:?}");
        }
    }

    fn scratch(label: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("vnoc-read-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        crate::testdir::remove_at_end(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    const HTML_FRONT: &str =
        "---\nnode: 0Q8V5W4T2F7KX9M3B6D1RZ4H7K\nauthor: claude\ntags: [Plan, flow]\n---\n";

    fn html_title(page: &str) -> Option<String> {
        split_doc(page, DocFormat::Html).0
    }

    #[test]
    fn a_doc_is_a_md_or_an_html_file_and_nothing_else() {
        let dir = scratch("files");
        for name in [
            "b.html",
            "a.md",
            "c.htm",
            "d.MD",
            "e.txt",
            "E.HTML",
            "node.toml",
        ] {
            std::fs::write(dir.join(name), "x").unwrap();
        }
        std::fs::create_dir(dir.join("f.html")).unwrap();
        std::fs::create_dir(dir.join("g.md")).unwrap();
        assert_eq!(doc_files(&dir), ["a.md", "b.html"]);
        assert!(doc_files(&dir.join("missing")).is_empty());
        std::fs::write(dir.join("0.html"), "x").unwrap();
        std::fs::write(dir.join("z.md"), "x").unwrap();
        assert_eq!(
            doc_files(&dir),
            ["0.html", "a.md", "b.html", "z.md"],
            "both kinds, sorted by file name"
        );
    }

    #[test]
    fn the_format_comes_from_the_file_name() {
        assert_eq!(DocFormat::of_file("a.md"), Some(DocFormat::Md));
        assert_eq!(DocFormat::of_file("a.html"), Some(DocFormat::Html));
        for not in [
            "a.htm", "a.MD", "a.HTML", "a.txt", "html", ".md.bak", "a.md ",
        ] {
            assert_eq!(DocFormat::of_file(not), None, "{not:?}");
        }
        assert_eq!(DocFormat::Html.stem("flow.html"), "flow");
        assert_eq!(DocFormat::Md.stem("flow.html"), "flow.html");
        assert_eq!(DocFormat::default(), DocFormat::Md);
    }

    #[test]
    fn an_html_doc_has_the_title_of_its_page() {
        assert_eq!(
            html_title("<title>From title</title><h1>H</h1>").as_deref(),
            Some("From title")
        );
        assert_eq!(html_title("<h1>From h1</h1>").as_deref(), Some("From h1"));
        assert_eq!(html_title("<p>neither</p>"), None);
        assert_eq!(
            html_title("<title>  A &amp; B  </title>").as_deref(),
            Some("A & B")
        );
        assert_eq!(
            html_title("<h1>Flow of <code>retry</code></h1>").as_deref(),
            Some("Flow of retry")
        );
        assert_eq!(
            html_title("<!-- <title>no</title> --><h1>Yes</h1>").as_deref(),
            Some("Yes")
        );
        assert_eq!(
            html_title("<title></title><h1>Yes</h1>").as_deref(),
            Some("Yes")
        );
        // the frontmatter is not the page: a `<title>` written in it does not count, and a `# heading` is not a title in HTML
        assert_eq!(
            html_title("---\nnode: X\nhint: <title>no</title>\n---\n<h1>Yes</h1>").as_deref(),
            Some("Yes")
        );
        assert_eq!(html_title("# not a title\n<p>x</p>"), None);
        // and the other way: `<h1>` in a Markdown doc is not a title
        assert_eq!(
            split_doc("<h1>x</h1>\n# Real\n", DocFormat::Md)
                .0
                .as_deref(),
            Some("Real")
        );
        assert_eq!(split_doc("<title>x</title>\n", DocFormat::Md).0, None);
    }

    #[test]
    fn an_html_doc_has_the_same_frontmatter() {
        let page = format!(
            "{HTML_FRONT}<!doctype html><html><head><title>Flow</title></head><body><h1>Flow</h1></body></html>"
        );
        let read = frontmatter(&page, DocFormat::Html);
        assert_eq!(
            read,
            Frontmatter {
                title: Some("Flow".into()),
                author: Some("claude".into()),
                tags: tags(&["plan", "flow"])
            }
        );
        // CRLF frontmatter
        let crlf = "---\r\nnode: X\r\nauthor: a b\r\ntags: [x]\r\n---\r\n<h1>Why</h1>\r\n";
        let read = frontmatter(crlf, DocFormat::Html);
        assert_eq!(
            (read.title.as_deref(), read.author.as_deref(), read.tags),
            (Some("Why"), Some("a b"), tags(&["x"]))
        );
        // no frontmatter: none of the keys; and a `tags:` line in the page is not the frontmatter's
        let bare = frontmatter("<h1>Why</h1><p>author: me\ntags: [no]</p>", DocFormat::Html);
        assert_eq!((bare.author, bare.tags), (None, vec![]));
        // the body of an HTML doc is cut after the frontmatter, and has none of it
        let text = format!("{HTML_FRONT}<p>words</p>");
        let (_, body) = split_doc(&text, DocFormat::Html);
        assert_eq!(body, "words");
    }

    #[test]
    fn docs_of_lists_both_kinds_with_their_format_title_author_and_tags() {
        let root = scratch("docs-of");
        let id = NodeId::parse("0Q8V5W4T2F7KX9M3B6D1RZ4H7K").unwrap();
        let folder = layout::node_dir(&root, &id);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(
            folder.join("a-note.md"),
            "---\nnode: X\nauthor: me\n---\n# A note\n",
        )
        .unwrap();
        std::fs::write(
            folder.join("flow.html"),
            format!("{HTML_FRONT}<title>The flow</title>"),
        )
        .unwrap();
        std::fs::write(folder.join("plain.html"), "<p>no title at all</p>").unwrap();
        std::fs::write(folder.join("plain.md"), "no heading").unwrap();
        std::fs::write(folder.join("c.htm"), "<h1>not a doc</h1>").unwrap();
        let docs = docs_of(&root, &id);
        let seen: Vec<_> = docs
            .iter()
            .map(|d| {
                (
                    d.file.as_str(),
                    d.format,
                    d.title.as_str(),
                    d.author.as_deref(),
                    d.tags.clone(),
                )
            })
            .collect();
        assert_eq!(
            seen,
            [
                ("a-note.md", DocFormat::Md, "A note", Some("me"), vec![]),
                (
                    "flow.html",
                    DocFormat::Html,
                    "The flow",
                    Some("claude"),
                    tags(&["plan", "flow"])
                ),
                ("plain.html", DocFormat::Html, "plain", None, vec![]),
                ("plain.md", DocFormat::Md, "plain", None, vec![]),
            ],
            "the fallback title drops the file's own ending, and only that"
        );
    }
}
