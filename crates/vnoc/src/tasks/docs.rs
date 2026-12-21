//! The documents of a task (`docs/29-tasks/model/07` §4.4, `build/06` FR7): files in its own folder, with any names. No name means anything: a plan can be its own
//! rules, one person keeps one file and another a spec, a plan and notes.
//!
//! What is here is the little that is the same everywhere: which names a file may have, which files are documents, in what order a task's own are listed, and
//! what a pointer (`docs = ["storage"]`) matches. What a task is told of them is [`super::told`]'s, and how a brief cuts them is [`super::brief`]'s.

/// The file whose text is a task's words: `plan` in a plan file, and the one a brief's first line under the top is read from. It is listed first. Nothing else is
/// special about it: any file is a document.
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

/// The order a task's own files are listed in: `plan.md` first, then by name.
pub fn sort(texts: &mut [Text]) {
    texts.sort_by(|a, b| {
        (a.name != PLAN_FILE, a.name.to_lowercase(), &a.name).cmp(&(
            b.name != PLAN_FILE,
            b.name.to_lowercase(),
            &b.name,
        ))
    });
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
    fn a_markdown_file_is_a_document_with_no_line_and_the_plan_is_listed_first() {
        assert!(
            is_markdown("spec.md")
                && is_markdown("SPEC.MD")
                && !is_markdown("spec.html")
                && !is_markdown(".md")
        );
        let mut texts: Vec<Text> = ["spec.md", "notes.md", "plan.md", "Api.md"]
            .iter()
            .map(|n| Text {
                name: n.to_string(),
                text: String::new(),
            })
            .collect();
        sort(&mut texts);
        assert_eq!(
            texts.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(),
            ["plan.md", "Api.md", "notes.md", "spec.md"]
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
}
