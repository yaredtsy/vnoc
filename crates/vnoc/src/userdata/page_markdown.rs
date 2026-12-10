//! An HTML page as Markdown, for `vnoc doc read` (`docs/39-html-docs-2.md` §2): what an agent needs to learn what the page says, without its CSS and script.
//!
//! Pure: text in, text out, the same page always the same text. The parsing and the Markdown are `htmd`'s (its `html5ever` parser never fails on bad HTML);
//! what a page has that Markdown has not (a diagram, a fold, a picture) is `htmd` handlers registered here, one per table row of §2.

use htmd::HtmlToMarkdown;
use htmd::element_handler::{Context, Element, HandlerResult, Handlers};
use htmd::options::{BulletListMarker, Options};

/// How many labels of a diagram are named before the line ends in ` · …`.
const MAX_LABELS: usize = 20;

/// The Markdown of a page: no `<head>`, `<style>`, `<script>`, `<template>` or `<noscript>`; a diagram as one `Diagram: …` line; a picture as
/// `[image: alt]`; a fold printed open; what is hidden on screen printed. At most one blank line in a row, no line ending in spaces.
pub fn page_markdown(html: &str) -> String {
    // `- item` and `1. item` (one space), and a table's cells as they are, not padded to the width of their column
    let options = Options {
        bullet_list_marker: BulletListMarker::Dash,
        ul_bullet_spacing: 1,
        ol_number_spacing: 1,
        pad_table_cells: false,
        ..Options::default()
    };
    let converter = HtmlToMarkdown::builder()
        .options(options)
        // a `<button>` is a control, not content
        .skip_tags(vec![
            "head", "style", "script", "template", "noscript", "title", "button",
        ])
        .add_handler(LABEL_TAGS.to_vec(), label_handler)
        .add_handler(vec!["svg"], svg_handler)
        .add_handler(vec!["img"], img_handler)
        .add_handler(vec!["br"], br_handler)
        .add_handler(vec!["details"], details_handler)
        .add_handler(vec!["summary"], summary_handler)
        .build();
    // `convert` fails only on a read error of its input, and a `&str` has none
    let markdown = converter.convert(html).unwrap_or_default();
    tidy(&markdown)
}

/// The tags a `class="label"` is looked for on (`htmd` has no handler for "any element"): the inline ones, and the blocks a tag may be written as.
const LABEL_TAGS: [&str; 15] = [
    "span", "small", "b", "i", "em", "strong", "code", "label", "mark", "abbr", "a", "p", "div",
    "section", "dt",
];

/// An element with `label` in its class list (the starter's mono tag: `NOTE`, `BEFORE`) is its text in bold and a space: `**Note** The one thing…`.
/// Any other element is `htmd`'s own. A block (`p`, `div`, `section`, `dt`) is a line of its own: what follows it is the next block.
fn label_handler(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    let is_label = element
        .node
        .attr("class")
        .is_some_and(|class| class.split_whitespace().any(|name| name == "label"));
    if !is_label {
        return handlers.fallback(element);
    }
    let words = collapse(&handlers.walk_children_content(element.node, Context::INLINE));
    if words.is_empty() {
        return Some("".into());
    }
    let block = matches!(element.tag, "p" | "div" | "section" | "dt");
    Some(
        if block {
            format!("\n\n**{words}**\n\n")
        } else {
            format!("**{words}** ")
        }
        .into(),
    )
}

/// The text of a fence line, when it opens or closes a fenced code block: the fence character and how many there are.
fn fence_of(line: &str) -> Option<(char, usize)> {
    let line = line.trim_start();
    let first = line.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let count = line.chars().take_while(|c| *c == first).count();
    (count >= 3).then_some((first, count))
}

/// Outside code fences: no line ends in spaces, and no more than one blank line in a row. Inside a fence (from its opening line to its closing one) every
/// line is kept as the page has it. The text ends in one newline (nothing for an empty page).
fn tidy(markdown: &str) -> String {
    let mut out = String::with_capacity(markdown.len());
    let mut blank = false;
    let mut open: Option<(char, usize)> = None;
    for line in markdown.lines() {
        if let Some((mark, count)) = open {
            out.push_str(line);
            out.push('\n');
            // the closing fence: the same character, at least as many, and nothing else
            if fence_of(line).is_some_and(|(m, n)| m == mark && n >= count)
                && line.trim().chars().all(|c| c == mark)
            {
                open = None;
            }
            continue;
        }
        let line = line.trim_end();
        if line.is_empty() {
            blank = true;
            continue;
        }
        if blank && !out.is_empty() {
            out.push('\n');
        }
        blank = false;
        open = fence_of(line);
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// The text of a node and everything in it, in document order.
fn text_of(node: &htmd::node::Node<'_>, into: &mut String) {
    if let Some(text) = node.text() {
        into.push_str(&text);
    }
    for child in &node.children() {
        text_of(&child, into);
    }
}

fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Every `<text>` (and the first `<title>`) below an `<svg>`, in the page's order.
fn svg_parts(node: &htmd::node::Node<'_>, labels: &mut Vec<String>, title: &mut Option<String>) {
    for child in &node.children() {
        match child.tag_name() {
            Some("text") => {
                let mut raw = String::new();
                text_of(&child, &mut raw);
                let label = collapse(&raw);
                if !label.is_empty() && !labels.contains(&label) {
                    labels.push(label);
                }
            }
            Some("title") if title.is_none() => {
                let mut raw = String::new();
                text_of(&child, &mut raw);
                let words = collapse(&raw);
                if !words.is_empty() {
                    *title = Some(words);
                }
            }
            _ => svg_parts(&child, labels, title),
        }
    }
}

/// `Diagram: <title or aria-label> · <label> · <label> …`, or `Diagram (no labels)`.
fn svg_handler(_: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    let mut labels = Vec::new();
    let mut title = None;
    svg_parts(element.node, &mut labels, &mut title);
    let title = title.or_else(|| {
        element
            .node
            .attr("aria-label")
            .map(|label| collapse(&label))
            .filter(|label| !label.is_empty())
    });
    let more = labels.len() > MAX_LABELS;
    labels.truncate(MAX_LABELS);
    let mut parts: Vec<String> = title.into_iter().chain(labels).collect();
    if parts.is_empty() {
        return Some("\n\nDiagram (no labels)\n\n".into());
    }
    if more {
        parts.push("…".into());
    }
    Some(format!("\n\nDiagram: {}\n\n", parts.join(" · ")).into())
}

/// A line break in a table cell is a space (a pipe table has one line per row); anywhere else it is `htmd`'s.
fn br_handler(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    let mut up = element.node.parent();
    while let Some(node) = up {
        match node.tag_name() {
            Some("td" | "th") => return Some(" ".into()),
            Some("table") => break,
            _ => up = node.parent(),
        }
    }
    handlers.fallback(element)
}

/// `[image: <alt>]`, or `[image]`: never the `src`, which may be a `data:` URL of kilobytes.
fn img_handler(_: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    let alt = element.node.attr("alt").map(|alt| collapse(&alt));
    Some(
        match alt.filter(|alt| !alt.is_empty()) {
            Some(alt) => format!("[image: {alt}]"),
            None => "[image]".to_string(),
        }
        .into(),
    )
}

/// A fold is printed open: its summary in bold, then everything in it.
fn details_handler(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    let inside = handlers.walk_children_content(element.node, Context::BLOCK);
    Some(format!("\n\n{}\n\n", inside.trim()).into())
}

fn summary_handler(handlers: &dyn Handlers, element: &Element) -> Option<HandlerResult> {
    let words = collapse(&handlers.walk_children_content(element.node, Context::INLINE));
    if words.is_empty() {
        return Some("".into());
    }
    Some(format!("\n\n**{words}**\n\n").into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn head_style_script_template_and_noscript_are_nothing() {
        let page = "<!doctype html><html><head><meta charset=utf-8><title>Secret title</title><style>p { color: red }</style></head>\
            <body><p>Hello</p><script>var x = 1;</script><template><p>in a template</p></template><noscript>no script</noscript></body></html>";
        assert_eq!(page_markdown(page), "Hello\n");
    }

    #[test]
    fn headings_paragraphs_lists_emphasis_code_links_and_quotes_are_markdown() {
        let page = "<h1>One</h1><p>A <strong>bold</strong> and <em>soft</em> word, <code>code</code>, and <a href=\"https://example.com/x?a=1\">a link</a>.</p>\
            <h2>Two</h2><ul><li>first</li><li>second</li></ul><ol><li>a</li><li>b</li></ol><blockquote><p>quoted</p></blockquote>";
        let md = page_markdown(page);
        for line in [
            "# One",
            "A **bold** and *soft* word, `code`, and [a link](https://example.com/x?a=1).",
            "## Two",
            "- first",
            "- second",
            "> quoted",
        ] {
            assert!(md.lines().any(|l| l == line), "{line:?} in\n{md}");
        }
        assert!(md.contains("\n1. a\n2. b\n"), "{md}");
    }

    #[test]
    fn a_pre_is_a_fenced_block_with_its_language_from_the_pre_or_the_code() {
        let on_code = page_markdown(
            "<pre><code class=\"language-rust\">fn main() {\n    run();\n}\n</code></pre>",
        );
        assert_eq!(on_code, "```rust\nfn main() {\n    run();\n}\n```\n");
        let on_pre = page_markdown("<pre class=\"language-python\"><code>x = 1\n</code></pre>");
        assert!(on_pre.starts_with("```python\nx = 1\n```"), "{on_pre}");
        let none = page_markdown("<pre><code>plain\n</code></pre>");
        assert_eq!(none, "```\nplain\n```\n");
    }

    #[test]
    fn a_table_is_a_pipe_table_and_a_cell_line_break_is_a_space() {
        let md = page_markdown(
            "<div class=\"scroll\"><table><thead><tr><th>Part</th><th>Does</th></tr></thead>\
             <tbody><tr><td><code>a</code></td><td>one<br>two</td></tr></tbody></table></div>",
        );
        let lines: Vec<&str> = md.lines().collect();
        assert_eq!(lines.len(), 3, "{md}");
        assert!(
            lines[0].starts_with("| Part") && lines[0].contains("| Does"),
            "{md}"
        );
        assert!(lines[1].starts_with("| -"), "{md}");
        assert!(
            lines[2].contains("`a`") && lines[2].contains("one two"),
            "{md}"
        );
    }

    #[test]
    fn a_details_is_printed_open_with_its_summary_in_bold() {
        let md = page_markdown(
            "<p>before</p><details><summary>The  detail</summary><p>Inside it.</p></details><p>after</p>",
        );
        assert_eq!(md, "before\n\n**The detail**\n\nInside it.\n\nafter\n");
        let open = page_markdown("<details open><summary>S</summary>x</details>");
        assert_eq!(open, "**S**\n\nx\n");
    }

    #[test]
    fn what_is_hidden_on_screen_is_printed() {
        let md = page_markdown(
            "<ol><li>one</li><li hidden>two</li></ol><div hidden>apart</div><div style=\"display:none\">gone on screen</div>",
        );
        for word in ["one", "two", "apart", "gone on screen"] {
            assert!(md.contains(word), "{word:?} in\n{md}");
        }
    }

    #[test]
    fn an_svg_is_one_line_with_its_title_or_label_and_its_texts_once_each() {
        let with_label = "<svg aria-label=\"A calls B\"><rect/><text>A</text><text>  B\n b </text><text>A</text></svg>";
        assert_eq!(page_markdown(with_label), "Diagram: A calls B · A · B b\n");
        // the `<title>` wins over `aria-label`
        let titled = "<svg aria-label=\"label\"><title>The title</title><text x=\"1\"><tspan>one</tspan> <tspan>two</tspan></text></svg>";
        assert_eq!(page_markdown(titled), "Diagram: The title · one two\n");
        // no title and no label: the texts alone
        assert_eq!(
            page_markdown("<svg><text>X</text><text>Y</text></svg>"),
            "Diagram: X · Y\n"
        );
        // a title and no texts
        assert_eq!(
            page_markdown("<svg aria-label=\"Only a label\"><rect/></svg>"),
            "Diagram: Only a label\n"
        );
        // nothing at all
        assert_eq!(
            page_markdown("<svg><rect/><path d=\"M0 0\"/></svg>"),
            "Diagram (no labels)\n"
        );
        // at most 20 texts, then ` · …`
        let many: String = (1..=25).map(|n| format!("<text>t{n}</text>")).collect();
        let line = page_markdown(&format!("<svg>{many}</svg>"));
        assert!(line.starts_with("Diagram: t1 · t2 · "), "{line}");
        assert!(line.ends_with(" · t20 · …\n"), "{line}");
        assert!(!line.contains("t21"), "{line}");
        // exactly 20 has no ellipsis
        let twenty: String = (1..=20).map(|n| format!("<text>t{n}</text>")).collect();
        assert!(page_markdown(&format!("<svg>{twenty}</svg>")).ends_with(" · t20\n"));
        // inside a figure it is a line of its own
        let fig = page_markdown(
            "<figure><svg><text>A</text></svg><figcaption>Caption</figcaption></figure>",
        );
        assert_eq!(fig, "Diagram: A\n\nCaption\n");
    }

    #[test]
    fn an_image_is_its_alt_in_brackets_and_never_its_data_url() {
        assert_eq!(
            page_markdown("<p><img src=\"https://example.com/a.png\" alt=\"The chart\"></p>"),
            "[image: The chart]\n"
        );
        assert_eq!(page_markdown("<p><img src=\"x.png\"></p>"), "[image]\n");
        assert_eq!(
            page_markdown("<p><img src=\"x.png\" alt=\"\"></p>"),
            "[image]\n"
        );
        let data = format!(
            "<p>See <img src=\"data:image/png;base64,{}\" alt=\"Logo\"> here</p>",
            "A".repeat(3000)
        );
        let md = page_markdown(&data);
        assert_eq!(md, "See [image: Logo] here\n");
        assert!(!md.contains("data:"));
    }

    #[test]
    fn anything_else_is_its_text() {
        assert_eq!(
            page_markdown("<div><span class=\"tag\">Note</span> text <mark>marked</mark></div>"),
            "Note text marked\n"
        );
    }

    #[test]
    fn an_element_with_class_label_is_its_text_in_bold_and_a_space() {
        assert_eq!(
            page_markdown(
                "<div class=\"callout\"><span class=\"label\">Note</span>The one thing.</div>"
            ),
            "**Note** The one thing.\n"
        );
        // among other classes, on another tag, with inner markup and white space
        assert_eq!(
            page_markdown("<p><b class=\"x label y\">  Be   fore\n</b> How it was.</p>"),
            "**Be fore** How it was.\n"
        );
        // a block label is a line of its own, and the paragraph after it follows
        assert_eq!(
            page_markdown("<div><p class=\"label\">After</p><p>How it is.</p></div>"),
            "**After**\n\nHow it is.\n"
        );
        // `labelled` and `my-label` are not `label`
        assert_eq!(
            page_markdown("<p><span class=\"labelled my-label\">no</span> bold</p>"),
            "no bold\n"
        );
        // an empty label is nothing
        assert_eq!(
            page_markdown("<p><span class=\"label\"> </span>x</p>"),
            "x\n"
        );
    }

    #[test]
    fn a_button_is_nothing_and_what_is_around_it_stays() {
        assert_eq!(
            page_markdown(
                "<ol><li>one</li><li>two</li></ol><div><button type=\"button\">Back</button> <button>Next</button><span>1 / 2</span></div>"
            ),
            "1. one\n2. two\n\n1 / 2\n"
        );
        assert_eq!(page_markdown("<button>Only</button>"), "");
    }

    #[test]
    fn code_in_a_fence_is_kept_exactly_and_the_text_outside_is_tidied() {
        let page = "<p>before   </p><pre><code class=\"language-py\">a = 1   \n\n\nb = 2\n</code></pre><p>after   </p>";
        let md = page_markdown(page);
        assert_eq!(md, "before\n\n```py\na = 1   \n\n\nb = 2\n```\n\nafter\n");
        // a tilde fence, and a fence the code itself holds a shorter fence in
        let tidy_in = "```\ncode  \n\n\n~~~\nmore  \n```\n\n\n\nafter  \n";
        assert_eq!(
            tidy(tidy_in),
            "```\ncode  \n\n\n~~~\nmore  \n```\n\nafter\n"
        );
        assert_eq!(tidy("~~~\nx  \n\n\ny\n~~~\n"), "~~~\nx  \n\n\ny\n~~~\n");
        assert_eq!(tidy("````\n```\n\n\n````\nz\n"), "````\n```\n\n\n````\nz\n");
    }

    #[test]
    fn at_most_one_blank_line_in_a_row_and_no_line_ends_in_spaces() {
        let md = page_markdown(
            "<p>a   </p><br><br><br><p>b</p><div>\n\n\n</div><p>c <br> d</p><details><summary>S</summary></details>",
        );
        assert!(!md.contains("\n\n\n"), "{md:?}");
        assert!(md.lines().all(|l| l == l.trim_end()), "{md:?}");
        assert!(md.ends_with('\n') && !md.ends_with("\n\n"), "{md:?}");
        assert!(!md.starts_with('\n'), "{md:?}");
    }

    #[test]
    fn it_is_deterministic_and_never_fails() {
        let page = include_str!("../../guide/page-starter.html");
        assert_eq!(page_markdown(page), page_markdown(page));
        assert_eq!(page_markdown(""), "");
        // bad HTML: unclosed tags, a lone `<`, an unclosed script
        for bad in [
            "<p>one<div>two",
            "a < b",
            "<script>var x",
            "<svg><text>x",
            "<table><tr><td>x",
            "</p></div>",
            "<details><summary>",
        ] {
            let _ = page_markdown(bad);
        }
    }

    #[test]
    fn the_starter_page_is_its_words_with_no_css_and_one_diagram_line() {
        let page = include_str!("../../guide/page-starter.html").replace("{{title}}", "Flow");
        let md = page_markdown(&page);
        // no CSS, no script, no comment
        for gone in [
            "var(--vnoc",
            "{ color",
            "querySelectorAll",
            "<style",
            "<script",
            "A V-NOC page: one file",
        ] {
            assert!(!md.contains(gone), "{gone:?} in\n{md}");
        }
        assert!(md.len() < 2500, "{} bytes", md.len());
        // the headings of the page
        for heading in [
            "# Flow",
            "## Callouts",
            "## Table",
            "## Code",
            "## Compare",
            "## Steps",
            "## Diagram",
            "## Fold",
            "## Stepper",
        ] {
            assert!(md.lines().any(|l| l == heading), "{heading:?} in\n{md}");
        }
        // the table is a pipe table, with its code in backticks
        assert!(
            md.lines()
                .any(|l| l.starts_with("| Part") && l.contains("| Fails with")),
            "{md}"
        );
        assert!(md.lines().any(|l| l.starts_with("| `first`")), "{md}");
        // the code block is fenced
        assert!(md.contains("```\ndef retry(call, tries=3):\n"), "{md}");
        // the diagram is one line: the label first, then the texts of the drawing
        let diagrams: Vec<&str> = md.lines().filter(|l| l.starts_with("Diagram:")).collect();
        assert_eq!(diagrams.len(), 1, "{md}");
        assert!(
            diagrams[0].ends_with(" · Caller · retry_policy · Gateway · 5xx"),
            "{}",
            diagrams[0]
        );
        assert!(
            diagrams[0].contains("Caller calls retry_policy"),
            "{}",
            diagrams[0]
        );
        // the fold is printed open
        assert!(
            md.contains("**The detail most readers can skip**\n\nA `details` keeps"),
            "{md}"
        );
        // a label is bold, then its words; a button is not content
        assert!(
            md.contains("**Note** The one thing to remember from this page.\n"),
            "{md}"
        );
        assert!(
            md.contains("**Careful** What breaks if this is ignored.\n"),
            "{md}"
        );
        assert!(
            md.contains("**Before**") && md.contains("**After**"),
            "{md}"
        );
        assert!(!md.lines().any(|l| l.trim() == "Back Next"), "{md}");
        // lists with one space, a table not padded
        assert!(
            md.contains("\n1. **The first thing that happens.** A line about it.\n"),
            "{md}"
        );
        assert!(
            md.contains("\n1. The request arrives.\n2. The policy decides to retry.\n"),
            "{md}"
        );
        assert!(
            md.contains("| `first` | What it does. | What goes wrong. |"),
            "{md}"
        );
        // the stepper's steps, all of them
        assert!(
            md.contains("The request arrives.") && md.contains("The gateway answers."),
            "{md}"
        );
        assert!(!md.contains("\n\n\n") && md.lines().all(|l| l == l.trim_end()));
    }
}
