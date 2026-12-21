//! The documents of a task (`docs/29-tasks/model/07` §4.4, `build/06` FR7): files in its own folder, with any names. No name means anything: a plan can be its own
//! rules, one person keeps one file and another a spec, a plan and notes.
//!
//! What is here is the little that is the same everywhere: which names a file may have, which files are documents, in what order a task's documents are listed, and
//! what a pointer (`docs = ["storage"]`) matches. What a task is told of them is [`super::told`]'s, and how a brief cuts them is [`super::brief`]'s.

use super::task::Doc;

/// The file whose text is a task's words: `plan` in a plan file, and the one a brief's first line under the top is read from. Nothing else is
/// special about it: any file is a document. Of the files that have no `[[doc]]` line it comes after the pages for people and before the rest.
pub const PLAN_FILE: &str = "plan.md";

/// The files of a task's folder that the store keeps for itself: they are not documents and cannot be written as one.
const RESERVED: [&str; 2] = ["task.toml", "log.jsonl"];

/// The longest name a document has, in bytes (a file name is at most 255 on the disks V-NOC runs on, and a path has to fit with the store's own).
const LONGEST: usize = 100;

/// What is wrong with a file name for a document, or `Ok`: it is a file in the task's own folder, so it has no folder in it, nothing a disk of another system refuses, and
/// is none of the files the store keeps there.
pub fn check_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() {
        return Err("a document has a name".to_string());
    }
    if name != name.trim() {
        return Err(format!("`{name}` starts or ends with a space"));
    }
    if name.len() > LONGEST {
        return Err(format!("`{name}` is longer than {LONGEST} characters"));
    }
    if name == "." || name == ".." || name.ends_with('.') {
        return Err(format!("`{name}` is not a file name"));
    }
    if let Some(bad) = name.chars().find(|c| {
        c.is_control() || matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
    }) {
        return Err(format!(
            "`{name}` has `{}` in it: a document is a file in the task's own folder, so its name is a file name and has no folder in it",
            bad.escape_default()
        ));
    }
    if RESERVED.iter().any(|r| r.eq_ignore_ascii_case(name)) {
        return Err(format!("`{name}` is a file the store keeps for the task"));
    }
    Ok(())
}

/// Whether a name ends in `ending` (ASCII, any case). Bytes, so that a name that ends in a letter of another script is no cut in the middle of it.
fn ends_with_ignoring_case(name: &str, ending: &str) -> bool {
    name.len() > ending.len() && name.as_bytes()[name.len() - ending.len()..].eq_ignore_ascii_case(ending.as_bytes())
}

/// Whether a file of a task's folder is a note: a `.md` file.
pub fn is_markdown(name: &str) -> bool {
    ends_with_ignoring_case(name, ".md")
}

/// Whether a file, or a `path`, is **a page for people** (`model/07` §4.4, `build/06` FR9): an `.html` file. A brief names it and never prints it; on screen it opens in the sandboxed viewer
/// of the docs (`docs/36`). A `url` is never one: it is outside the project, and nothing is fetched.
pub fn is_page(name: &str) -> bool {
    ends_with_ignoring_case(name, ".html")
}

/// Whether a file of a task's folder is a document with no line to say so: any `.md` file, and any `.html` file.
pub fn is_document(name: &str) -> bool {
    is_markdown(name) || is_page(name)
}

/// A file of a task's folder, and its text (line ends as `\n`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Text {
    pub name: String,
    pub text: String,
}

/// The order of a file that has no `[[doc]]` line: the pages for people first, then `plan.md`, then by name. (`build/06` DOC1)
fn bare_rank(name: &str) -> (bool, bool, String, &str) {
    (!is_page(name), name != PLAN_FILE, name.to_lowercase(), name)
}

/// The order a task's files with no line are listed in: pages first, then `plan.md`, then by name.
pub fn sort(texts: &mut [Text]) {
    texts.sort_by(|a, b| bare_rank(&a.name).cmp(&bare_rank(&b.name)));
}

/// One of a task's own documents, in the place it has in the list (`build/06` DOC1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Slot {
    /// a `[[doc]]` line, by its place in the task's file
    Line(usize),
    /// a file of the folder that has no line
    Bare(String),
}

/// Whether a line says nothing but which file it is: a document of the folder, with no `name`, no `why`, no `always`. Such a line is only a place in the order, and is not kept
/// where the order is the one the files have without it.
pub fn is_bare_line(line: &Doc) -> bool {
    line.file.as_deref().is_some_and(is_document) && line.path.is_none() && line.url.is_none() && line.name.is_none() && line.why.is_none() && !line.always
}

/// The order of a task's own documents: its `[[doc]]` lines, in the order they are written; then the files of its folder that have no line, pages first, then `plan.md`, then by name.
/// `files` are the names of the files that are documents (every one of them, a line's too).
pub fn arrange(lines: &[Doc], files: &[String]) -> Vec<Slot> {
    let mut out: Vec<Slot> = (0..lines.len()).map(Slot::Line).collect();
    let mut bare: Vec<&String> = files
        .iter()
        .filter(|f| !lines.iter().any(|l| l.file.as_deref() == Some(f.as_str())))
        .collect();
    bare.sort_by(|a, b| bare_rank(a).cmp(&bare_rank(b)));
    bare.dedup();
    out.extend(bare.into_iter().map(|f| Slot::Bare(f.clone())));
    out
}

/// The lines a task needs for `order` to be its order. **Every document up to the last one that is not where it would be with no line has a line**; what follows is only files with no line.
/// A line that says nothing but its file (`is_bare_line`) is kept only for that. `order` is the documents in the order wanted: a line (`Ok`), or a file of the folder that has none (`Err`).
pub fn lines_for(order: Vec<Result<Doc, String>>) -> Vec<Doc> {
    // the name of a document that is only a place in the order
    let bare = |d: &Result<Doc, String>| match d {
        Ok(line) if is_bare_line(line) => line.file.clone(),
        Ok(_) => None,
        Err(file) => is_document(file).then(|| file.clone()),
    };
    // the longest end of the list that is bare documents in the order the files have with no line
    let mut from = order.len();
    while from > 0 {
        let Some(name) = bare(&order[from - 1]) else { break };
        if let Some(next) = order.get(from).and_then(bare)
            && bare_rank(&name) > bare_rank(&next)
        {
            break;
        }
        from -= 1;
    }
    order
        .into_iter()
        .enumerate()
        .filter_map(|(at, d)| match d {
            Ok(line) => (at < from || !is_bare_line(&line)).then_some(line),
            // a file that is not a document needs its line whatever its place
            Err(file) => (at < from || !is_document(&file)).then_some(Doc {
                file: Some(file),
                path: None,
                url: None,
                why: None,
                name: None,
                always: false,
            }),
        })
        .collect()
}

/// Whether a pointer (`docs = ["storage"]`) names a document: by its `name`, else by its file's name, with or without `.md` or `.html`.
pub fn is_pointed_at(pointer: &str, name: Option<&str>, file: Option<&str>) -> bool {
    if name == Some(pointer) {
        return true;
    }
    file.is_some_and(|f| f == pointer || f.strip_suffix(".md") == Some(pointer) || f.strip_suffix(".html") == Some(pointer))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn any_file_name_in_the_folder_is_a_name_and_a_folder_or_a_file_the_store_keeps_is_not() {
        for good in [
            "plan.md",
            "spec.md",
            "notes.md",
            "rules.md",
            "design.html",
            "Why we chose it.md",
            "a",
            "v2-notes.md",
        ] {
            assert_eq!(check_name(good), Ok(()), "{good}");
        }
        for (bad, said) in [
            ("", "has a name"),
            ("  ", "has a name"),
            (" a.md", "starts or ends with a space"),
            ("../x.md", "no folder in it"),
            ("docs/x.md", "no folder in it"),
            ("a\\b.md", "no folder in it"),
            ("a:b.md", "no folder in it"),
            ("what?.md", "no folder in it"),
            ("..", "is not a file name"),
            ("x.", "is not a file name"),
            ("task.toml", "the store keeps"),
            ("LOG.JSONL", "the store keeps"),
        ] {
            let why = check_name(bad).expect_err(bad);
            assert!(why.contains(said), "{bad}: {why}");
        }
        assert!(check_name(&"a".repeat(101)).is_err());
    }

    #[test]
    fn a_markdown_file_is_a_document_with_no_line_and_the_pages_are_listed_first_then_the_plan_then_by_name() {
        assert!(
            is_markdown("spec.md")
                && is_markdown("SPEC.MD")
                && !is_markdown("spec.html")
                && !is_markdown(".md")
        );
        let mut texts: Vec<Text> = ["spec.md", "notes.md", "plan.md", "Api.md", "flow.html"]
            .iter()
            .map(|n| Text {
                name: n.to_string(),
                text: String::new(),
            })
            .collect();
        sort(&mut texts);
        assert_eq!(
            texts.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(),
            ["flow.html", "plan.md", "Api.md", "notes.md", "spec.md"]
        );
    }

    #[test]
    fn a_pointer_names_a_document_by_its_name_or_by_its_file_with_or_without_md_or_html() {
        assert!(is_pointed_at("storage", Some("storage"), None));
        assert!(is_pointed_at("storage", None, Some("storage.md")));
        assert!(is_pointed_at("storage.md", None, Some("storage.md")));
        assert!(is_pointed_at("likes-flow", None, Some("likes-flow.html")));
        assert!(is_pointed_at("likes-flow.html", None, Some("likes-flow.html")));
        assert!(!is_pointed_at("storage", Some("other"), Some("other.md")));
        assert!(!is_pointed_at("storage", None, None));
    }

    #[test]
    fn an_html_file_is_a_page_and_a_document_with_no_line_as_a_md_file_is_and_any_other_file_is_neither() {
        for page in ["likes-flow.html", "FLOW.HTML", "a.b.Html"] {
            assert!(is_page(page) && is_document(page) && !is_markdown(page), "{page}");
        }
        for note in ["spec.md", "SPEC.MD"] {
            assert!(is_markdown(note) && is_document(note) && !is_page(note), "{note}");
        }
        for other in ["notes.txt", ".html", ".md", "flow.htm", "flow.html.bak", "page.xhtml", "html"] {
            assert!(!is_document(other), "{other}");
        }
        // a name that ends in a letter of another script is not cut in the middle of it
        assert!(!is_document("a€b") && !is_document("日本語"));
        assert!(is_page("日本語.html"));
    }

    fn line(file: &str) -> Doc {
        Doc { file: Some(file.to_string()), path: None, url: None, why: None, name: None, always: false }
    }

    fn names(slots: &[Slot], lines: &[Doc]) -> Vec<String> {
        slots.iter().map(|s| match s {
            Slot::Line(i) => lines[*i].file.clone().or_else(|| lines[*i].path.clone()).unwrap_or_default(),
            Slot::Bare(f) => f.clone(),
        }).collect()
    }

    #[test]
    fn the_lines_come_first_in_their_order_and_the_files_with_no_line_after_them_pages_first_then_the_plan_then_by_name() {
        let files: Vec<String> = ["spec.md", "plan.md", "flow.html", "Api.md", "rules.md", "notes.md"].iter().map(|f| f.to_string()).collect();
        // no line: the page, the plan, then by name
        assert_eq!(names(&arrange(&[], &files), &[]), ["flow.html", "plan.md", "Api.md", "notes.md", "rules.md", "spec.md"]);
        // a line puts a file first, in the order the lines are written, and a path is a line too
        let mut path = line("x");
        path.file = None;
        path.path = Some("docs/a.md".to_string());
        let lines = [line("spec.md"), path, line("rules.md")];
        assert_eq!(names(&arrange(&lines, &files), &lines), ["spec.md", "docs/a.md", "rules.md", "flow.html", "plan.md", "Api.md", "notes.md"]);
        // a line that names a file that is not there is a place in the order all the same
        let lines = [line("gone.md")];
        assert_eq!(names(&arrange(&lines, &files), &lines)[0], "gone.md");
    }

    #[test]
    fn a_line_is_kept_only_for_what_the_files_cannot_say() {
        let bare = |f: &str| Err::<Doc, String>(f.to_string());
        let ok = |f: &str| Ok::<Doc, String>(line(f));
        let said = |order: Vec<Result<Doc, String>>| lines_for(order).into_iter().map(|d| d.file.unwrap_or_default()).collect::<Vec<_>>();
        // in the order the files have, none needs a line, and the lines that say nothing else go
        assert!(said(vec![bare("flow.html"), bare("plan.md"), ok("notes.md"), ok("spec.md")]).is_empty());
        // out of that order, every document up to the last one that is out of its place has a line, and the files after it have none
        assert_eq!(said(vec![bare("spec.md"), bare("flow.html"), bare("plan.md"), bare("notes.md")]), ["spec.md"], "the files after it are in the order they have with no line");
        assert_eq!(said(vec![bare("plan.md"), bare("flow.html"), bare("notes.md")]), ["plan.md"]);
        // a line that says more is kept wherever it is
        let mut always = line("notes.md");
        always.always = true;
        assert_eq!(lines_for(vec![bare("flow.html"), Ok(always)]).len(), 2);
        // a file that is not a document needs its line
        assert_eq!(said(vec![bare("scratch.txt")]), ["scratch.txt"]);
    }
}
