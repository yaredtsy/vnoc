//! What an HTML doc says, as search keeps it (`docs/36-html-docs.md` §1 and §3): its title and the words a person sees on the page.
//!
//! A small hand-written scanner, not a parser: one pass over the text, no tree, no dependency. It never fails and never panics on bad HTML
//! (an unclosed tag, comment, `<script>` or `<title>`, a lone `<`): what it cannot make sense of is dropped or kept as text, and the rest is read
//! on. Every slice is cut at an ASCII `<`, `>`, `;` or `&` (or just after one), so it is on a char boundary whatever the text holds.

/// The page read for search: its title, and its visible text without the title's own words.
pub(super) struct Page {
    /// the text of the first `<title>`, else of the first `<h1>`; `None` when both are missing or empty
    pub title: Option<String>,
    /// the words of the page, blocks on their own lines; the `<title>`'s text is not in it, and the first `<h1>`'s is not when it is the title
    pub body: String,
}

/// Tags that end a line of text, at their opening and at their closing.
const BLOCKS: [&str; 41] = [
    "p",
    "div",
    "li",
    "tr",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "br",
    "hr",
    "section",
    "article",
    "table",
    "pre",
    "blockquote",
    "details",
    "summary",
    "figure",
    "figcaption",
    "ul",
    "ol",
    "dl",
    "dt",
    "dd",
    "header",
    "footer",
    "main",
    "nav",
    "aside",
    "caption",
    "thead",
    "tbody",
    "tfoot",
    "form",
    "fieldset",
    "address",
    "body",
    "html",
    "head",
];

/// Tags that part two words without ending a line: the cells of a row, the labels of a diagram.
const SEPARATORS: [&str; 4] = ["td", "th", "text", "option"];

/// Reads `html` (the page, frontmatter already cut).
pub(super) fn read_page(html: &str) -> Page {
    let mut scan = Scan::new(html, true);
    scan.run();
    let title = scan.title.take().filter(|t| !t.is_empty());
    let (mut body, from_h1) = match (&title, scan.h1.take()) {
        (Some(_), _) => (scan.out, None),
        (None, Some((start, end))) => {
            let mut out = scan.out;
            let text = collapse(&out[start..end]);
            out.replace_range(start..end, "");
            (out, Some(text).filter(|t| !t.is_empty()))
        }
        (None, None) => (scan.out, None),
    };
    body = tidy(&body);
    Page {
        title: title.or(from_h1),
        body,
    }
}

/// The text of a piece of markup on one line: tags out, entities decoded, white space collapsed (the inside of a `<title>`).
fn plain(raw: &str) -> String {
    let mut scan = Scan::new(raw, false);
    scan.run();
    collapse(&scan.out)
}

struct Scan<'a> {
    text: &'a str,
    /// whether `<title>` and `<h1>` are looked for (not inside a title: it holds no title)
    capture: bool,
    out: String,
    /// white space was seen since the last word, and one space is owed before the next
    space: bool,
    /// the first `<title>` outside an `<svg>`, when it was closed
    title: Option<String>,
    seen_title: bool,
    /// the first `<h1>`: where its text starts and ends in `out`
    h1: Option<(usize, usize)>,
    h1_open: Option<usize>,
    seen_h1: bool,
    pre: usize,
    svg: usize,
}

impl<'a> Scan<'a> {
    fn new(text: &'a str, capture: bool) -> Scan<'a> {
        Scan {
            text,
            capture,
            out: String::new(),
            space: false,
            title: None,
            seen_title: false,
            h1: None,
            h1_open: None,
            seen_h1: false,
            pre: 0,
            svg: 0,
        }
    }

    fn run(&mut self) {
        let text = self.text;
        let bytes = text.as_bytes();
        let mut at = 0;
        while at < bytes.len() {
            let Some(rel) = text[at..].find('<') else {
                self.words(&text[at..]);
                return;
            };
            let lt = at + rel;
            self.words(&text[at..lt]);
            let rest = &text[lt..];
            // a comment, to its end; one that is not closed takes the rest of the text
            if let Some(inside) = rest.strip_prefix("<!--") {
                match inside.find("-->") {
                    Some(end) => at = lt + 4 + end + 3,
                    None => return,
                }
                continue;
            }
            let next = bytes.get(lt + 1).copied().unwrap_or(0);
            // `<!doctype …>`, `<?xml …?>`, `<![CDATA[…]]>`: skipped to the next `>`
            if next == b'!' || next == b'?' {
                match rest.find('>') {
                    Some(end) => at = lt + end + 1,
                    None => return,
                }
                continue;
            }
            let closing = next == b'/';
            let name_at = lt + 1 + usize::from(closing);
            if !bytes.get(name_at).is_some_and(u8::is_ascii_alphabetic) {
                // `a < b`, `<3`, `</ `: a `<` that opens nothing is text
                self.words("<");
                at = lt + 1;
                continue;
            }
            let name_end = name_at
                + bytes[name_at..]
                    .iter()
                    .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b':' | b'_'))
                    .count();
            let name = text[name_at..name_end].to_ascii_lowercase();
            // the end of the tag: the first `>` outside quotes (an attribute may hold one)
            let Some(gt) = tag_end(text, name_end) else {
                return; // an unclosed tag: nothing after it can be read
            };
            at = gt + 1;
            if closing {
                self.close(&name);
            } else if let Some(skip) = self.open(&name, at) {
                match skip {
                    Some(to) => at = to,
                    None => return,
                }
            }
        }
    }

    /// An opening tag. `Some(Some(to))`: the tag's content is not page text and ends at `to` (`<script>`, `<style>`, `<title>`);
    /// `Some(None)`: that content is not closed, and the rest of the text with it; `None`: carry on after the tag.
    fn open(&mut self, name: &str, after: usize) -> Option<Option<usize>> {
        match name {
            "script" | "style" => {
                return Some(find_close(self.text, name, after).map(|(_, end)| end));
            }
            "title" if self.svg == 0 => {
                let Some((content_end, end)) = find_close(self.text, "title", after) else {
                    return Some(None);
                };
                if self.capture && !self.seen_title {
                    self.seen_title = true;
                    self.title = Some(plain(&self.text[after..content_end]));
                }
                return Some(Some(end));
            }
            "svg" => self.svg += 1,
            "pre" => self.pre += 1,
            "h1" if self.capture && !self.seen_h1 => {
                self.seen_h1 = true;
                self.h1_open = Some(self.out.len());
            }
            _ => {}
        }
        self.separate(name);
        None
    }

    fn close(&mut self, name: &str) {
        match name {
            "svg" => self.svg = self.svg.saturating_sub(1),
            "pre" => self.pre = self.pre.saturating_sub(1),
            "h1" => {
                if let Some(start) = self.h1_open.take() {
                    self.h1 = Some((start, self.out.len()));
                }
            }
            _ => {}
        }
        self.separate(name);
    }

    fn separate(&mut self, name: &str) {
        if BLOCKS.contains(&name) {
            if !self.out.is_empty() && !self.out.ends_with('\n') {
                let kept = self.out.trim_end_matches(' ').len();
                self.out.truncate(kept);
                self.out.push('\n');
            }
            self.space = false;
        } else if SEPARATORS.contains(&name) {
            self.space = true;
        }
    }

    /// A piece of text between tags: entities decoded, white space collapsed to one space (kept as it is inside `<pre>`).
    fn words(&mut self, raw: &str) {
        if raw.is_empty() {
            return;
        }
        let decoded = decode(raw);
        for c in decoded.chars() {
            if self.pre > 0 && (c == '\n' || c == '\t') {
                self.out.push(c);
            } else if c == '\r' && self.pre > 0 {
                // a CRLF is one line end
            } else if c.is_whitespace() {
                self.space = true;
            } else {
                if self.space && !self.out.is_empty() && !self.out.ends_with(['\n', ' ']) {
                    self.out.push(' ');
                }
                self.space = false;
                self.out.push(c);
            }
        }
    }
}

/// The index of the `>` that ends the tag whose name ends at `from`: attribute values in quotes may hold a `>`. `None` when the tag is not closed.
fn tag_end(text: &str, from: usize) -> Option<usize> {
    let mut quote: Option<u8> = None;
    for (i, b) in text.as_bytes()[from..].iter().enumerate() {
        match (quote, *b) {
            (Some(q), b) if b == q => quote = None,
            (Some(_), _) => {}
            (None, b'"') => quote = Some(b'"'),
            (None, b'\'') => quote = Some(b'\''),
            (None, b'>') => return Some(from + i),
            (None, _) => {}
        }
    }
    // a quote that never closes took the `>`: the tag ends at the first `>` there is, as a browser would not, but nothing is lost that mattered
    text[from..].find('>').map(|i| from + i)
}

/// The closing tag `</name` after `from`, ignoring case: where the content ends, and where the closing tag does (after its `>`).
/// `None` when it is not there, or its `>` is not.
fn find_close(text: &str, name: &str, from: usize) -> Option<(usize, usize)> {
    let bytes = text.as_bytes();
    let mut at = from;
    while let Some(rel) = text[at..].find("</") {
        let start = at + rel;
        let n = start + 2;
        let end = n + name.len();
        if bytes.len() >= end
            && bytes[n..end].eq_ignore_ascii_case(name.as_bytes())
            && !bytes.get(end).is_some_and(|b| b.is_ascii_alphanumeric())
        {
            let gt = text[end..].find('>')?;
            return Some((start, end + gt + 1));
        }
        at = start + 2;
    }
    None
}

/// `&amp; &lt; &gt; &quot; &#39; &apos; &nbsp;` and `&#NN;` / `&#xHH;`. Anything else is left as it was written.
fn decode(raw: &str) -> String {
    if !raw.contains('&') {
        return raw.to_string();
    }
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        // the longest entity worth looking for is about ten characters: `&#x10FFFF;`
        let found = rest[1..]
            .char_indices()
            .take(10)
            .find(|(_, c)| *c == ';')
            .and_then(|(semi, _)| entity(&rest[1..1 + semi]).map(|c| (c, semi + 2)));
        match found {
            Some((c, len)) => {
                out.push(c);
                rest = &rest[len..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// What the text between `&` and `;` stands for.
fn entity(name: &str) -> Option<char> {
    match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "nbsp" => Some('\u{a0}'),
        _ => {
            let digits = name.strip_prefix('#')?;
            let code = match digits.strip_prefix(['x', 'X']) {
                Some(hex) if !hex.is_empty() => u32::from_str_radix(hex, 16).ok()?,
                Some(_) => return None,
                None => digits.parse::<u32>().ok()?,
            };
            char::from_u32(code).filter(|c| *c != '\0')
        }
    }
}

/// White space, all of it, as one space between words; none at the ends.
fn collapse(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// The body's lines without the white space at their ends and without the empty ones.
fn tidy(text: &str) -> String {
    text.lines()
        .map(str::trim_end)
        .filter(|l| !l.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn body(html: &str) -> String {
        read_page(html).body
    }

    #[test]
    fn the_words_of_a_page_are_found_and_its_markup_is_not() {
        let page = r#"<!doctype html><html lang="en"><head><meta charset="utf-8"><title>Flow</title>
<style>.card { color: red; margin: 0 }</style></head>
<body class="wide"><div id="main" class="card"><p data-x="a > b">A word in a paragraph.</p>
<table><tr><td>cell one</td><td>cell two</td></tr></table>
<ul><li>an item</li></ul>
<svg viewBox="0 0 10 10"><rect class="box"/><text x="1">diagram label</text><text>second label</text></svg>
<!-- a hidden comment --><script>const retryCounter = 3; function go() {}</script></div></body></html>"#;
        let body = body(page);
        for word in [
            "A word in a paragraph.",
            "cell one cell two",
            "an item",
            "diagram label second label",
        ] {
            assert!(body.contains(word), "{word:?} in {body:?}");
        }
        for not in [
            "div",
            "class",
            "card",
            "color",
            "margin",
            "retryCounter",
            "function",
            "hidden comment",
            "main",
            "Flow",
            "viewBox",
            "wide",
        ] {
            assert!(!body.contains(not), "{not:?} in {body:?}");
        }
    }

    #[test]
    fn blocks_are_on_their_own_lines() {
        assert_eq!(
            body(
                "<h2>One</h2><p>Two <b>bold</b> and <i>it</i>alic</p><div>Three</div>Four<br>Five<ul><li>a</li><li>b</li></ul>"
            ),
            "One\nTwo bold and italic\nThree\nFour\nFive\na\nb"
        );
        assert_eq!(body("<p>a</p>\n\n\n<p>b</p>\n<p></p><p>c</p>"), "a\nb\nc");
        assert_eq!(
            body("<pre>line 1\n  line 2</pre><p>x</p>"),
            "line 1\nline 2\nx",
            "a <pre> keeps its line ends"
        );
    }

    #[test]
    fn entities_are_decoded_and_an_unknown_one_stays() {
        assert_eq!(
            body(
                "<p>a &amp; b &lt;c&gt; &quot;d&quot; &#39;e&#39; &apos;f&apos; g&nbsp;h &#65;&#x42;&#X43; &#233;</p>"
            ),
            "a & b <c> \"d\" 'e' 'f' g h ABC é"
        );
        assert_eq!(
            body("<p>&copy; &unknown; &#xZZ; &#; &#x; &#0; &#1114112; & &amp &#65</p>"),
            "&copy; &unknown; &#xZZ; &#; &#x; &#0; &#1114112; & &amp &#65"
        );
        // a decoded `<` is text, not a tag
        assert_eq!(
            body("<p>&lt;script&gt;x&lt;/script&gt;</p>"),
            "<script>x</script>"
        );
    }

    #[test]
    fn the_title_is_the_title_else_the_first_h1_and_what_is_between_tags_is_text() {
        let title = |html: &str| read_page(html).title;
        assert_eq!(title("<title>T</title><h1>H</h1>").as_deref(), Some("T"));
        assert_eq!(title("<h1>H</h1><p>x</p>").as_deref(), Some("H"));
        assert_eq!(title("<p>x</p>"), None);
        assert_eq!(
            title("<title>  A &amp; B  </title>").as_deref(),
            Some("A & B")
        );
        assert_eq!(
            title("<h1>Flow of <code>retry</code></h1>").as_deref(),
            Some("Flow of retry")
        );
        assert_eq!(
            title("<h1>Two\n   lines</h1>").as_deref(),
            Some("Two lines")
        );
        assert_eq!(
            title("<!-- <title>no</title> --><h1>Yes</h1>").as_deref(),
            Some("Yes")
        );
        assert_eq!(title("<title></title><h1>Yes</h1>").as_deref(), Some("Yes"));
        assert_eq!(
            title("<title>  \n </title><h1>Yes</h1>").as_deref(),
            Some("Yes")
        );
        assert_eq!(title("<h1></h1><h1>Second</h1>"), None, "the first h1 only");
        assert_eq!(
            title("<script>var a = '<title>no</title><h1>no</h1>';</script><style>/* <h1>no</h1> */</style><h1>Yes</h1>")
                .as_deref(),
            Some("Yes")
        );
        assert_eq!(title("<TITLE>Upper</TITLE>").as_deref(), Some("Upper"));
        assert_eq!(
            title("<title>With <b>tags</b></title>").as_deref(),
            Some("With tags")
        );
        // a `<title>` of an SVG is its tooltip, not the page's
        assert_eq!(
            title("<svg><title>tooltip</title></svg><title>Page</title>").as_deref(),
            Some("Page")
        );
    }

    #[test]
    fn the_titles_words_are_not_repeated_in_the_body() {
        let page = read_page(
            "<html><head><title>The title</title></head><body><h1>The heading</h1><p>text</p></body></html>",
        );
        assert_eq!(page.title.as_deref(), Some("The title"));
        assert_eq!(
            page.body, "The heading\ntext",
            "a title from <title>: the h1 stays"
        );
        let page = read_page(
            "<html><head><meta charset=utf-8></head><body><h1>The heading</h1><p>text</p><h1>Another</h1></body></html>",
        );
        assert_eq!(page.title.as_deref(), Some("The heading"));
        assert_eq!(
            page.body, "text\nAnother",
            "a title from the h1: its words are not in the body"
        );
    }

    #[test]
    fn bad_html_does_not_panic_and_reads_what_it_can() {
        // unclosed script, style, title, comment, tag
        assert_eq!(body("<p>before</p><script>var a = 1; <p>inside"), "before");
        assert_eq!(body("<p>before</p><style>p { color: red"), "before");
        assert_eq!(body("<p>before</p><!-- never closed <p>inside"), "before");
        assert_eq!(body("<p>before</p><p class=\"x"), "before");
        assert_eq!(body("<p>before</p><div"), "before");
        let page = read_page("<title>never closed<p>x");
        assert_eq!((page.title, page.body.as_str()), (None, ""));
        // a `<` and a `>` in text
        assert_eq!(body("<p>a < b and c > d</p>"), "a < b and c > d");
        assert_eq!(body("1 <3 2 </ 3 <"), "1 <3 2 </ 3 <");
        assert_eq!(body("<"), "<");
        assert_eq!(body("<<<p>x</p>"), "<<\nx");
        assert_eq!(body("</p></div></nonsense>text<br/>more"), "text\nmore");
        // an attribute with a `>` in it, and a quote that is never closed
        assert_eq!(body(r#"<a href="x" title="a > b">link</a>"#), "link");
        assert_eq!(body("<a title='open>text"), "text");
        // CRLF, non-ASCII, emoji
        assert_eq!(
            body("<p>one</p>\r\n<p>two\r\nthree</p>\r\n"),
            "one\ntwo three"
        );
        assert_eq!(
            body("<p>café 日本語のメモ 🎉 ü</p><p>naïve &#128512;</p>"),
            "café 日本語のメモ 🎉 ü\nnaïve 😀"
        );
        assert_eq!(body("日本語<b>の</b>メモ<"), "日本語のメモ<");
        assert_eq!(body("<p>é&é;🎉&"), "é&é;🎉&");
        assert_eq!(read_page("").body, "");
        assert_eq!(read_page("<<>").body, "<<>");
    }

    #[test]
    fn a_page_of_a_quarter_megabyte_is_read_in_one_pass() {
        let mut page = String::from("<html><head><title>Big</title></head><body>");
        let mut i = 0;
        while page.len() < 256 * 1024 {
            page.push_str(&format!(
                "<div class=\"row\"><p>item number {i} &amp; its <b>words</b></p><!-- c --><script>var x{i}=1;</script></div>\n"
            ));
            i += 1;
        }
        page.push_str("</body></html>");
        let started = std::time::Instant::now();
        let read = read_page(&page);
        assert!(started.elapsed().as_secs() < 5);
        assert_eq!(read.title.as_deref(), Some("Big"));
        assert!(
            read.body
                .starts_with("item number 0 & its words\nitem number 1 &")
        );
        assert!(read.body.contains(&format!("item number {} &", i - 1)));
        assert!(!read.body.contains("var x"));
        assert!(!read.body.contains("class"));
        // a page of nothing but unclosed `<` and `<!--` does not go quadratic
        let nasty = "<!-- <a <b ".repeat(30_000);
        let _ = read_page(&nasty);
        let nasty = "<script>".repeat(30_000);
        let _ = read_page(&nasty);
        let nasty = "</scrip".repeat(30_000);
        let _ = read_page(&format!("<script>{nasty}"));
    }
}
