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

// ------------------------------------------------------------------------------------------------------------------ the starter page

/// The title a page lists itself under: its `<title>`, else its first `<h1>` (`page` is the text after the frontmatter). `None` when it has neither.
pub fn page_title(page: &str) -> Option<String> {
    read_page(page).title
}

/// The page `doc new --html` starts from (`docs/36-html-docs.md` §5): `{{title}}` is its one placeholder.
const STARTER: &str = include_str!("../../guide/page-starter.html");

/// The starter page with `title` in its `<title>` and its `<h1>`, escaped: a title is text, never markup.
pub fn starter_page(title: &str) -> String {
    STARTER.replace("{{title}}", &escape(title.trim()))
}

/// `text` as the content of an element or a quoted attribute.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

// -------------------------------------------------------------------------------------------------------------------- page warnings

/// What a page has that the viewer will not run or load (`docs/36-html-docs.md` §4): one sentence for each kind of thing, with how many there are when
/// there are several. `page` is the text after the frontmatter. A warning is advice, never a refusal; an empty list is a page the box accepts.
///
/// Comments are skipped, and so is nothing else: the text of a `<script>` is read for `eval(` and `new Function(`, and a `<style>` (and each `style="…"`)
/// for `url(` and `@import`. The scan is one pass, like the one above: it never fails and never panics on bad HTML, and every slice is cut at an
/// ASCII character.
pub fn page_warnings(page: &str) -> Vec<String> {
    let mut found = Found::default();
    let (text, bytes) = (page, page.as_bytes());
    let mut at = 0;
    while let Some(rel) = text[at..].find('<') {
        let lt = at + rel;
        let rest = &text[lt..];
        if let Some(inside) = rest.strip_prefix("<!--") {
            match inside.find("-->") {
                Some(end) => at = lt + 4 + end + 3,
                None => break,
            }
            continue;
        }
        let next = bytes.get(lt + 1).copied().unwrap_or(0);
        if matches!(next, b'!' | b'?' | b'/') {
            match rest.find('>') {
                Some(end) => at = lt + end + 1,
                None => break,
            }
            continue;
        }
        if !next.is_ascii_alphabetic() {
            at = lt + 1;
            continue;
        }
        let name_end = lt
            + 1
            + bytes[lt + 1..]
                .iter()
                .take_while(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b':' | b'_'))
                .count();
        let name = text[lt + 1..name_end].to_ascii_lowercase();
        let Some(gt) = tag_end(text, name_end) else {
            break; // an unclosed tag: nothing after it can be read
        };
        found.tag(&name, &text[name_end..gt]);
        at = gt + 1;
        if name == "script" || name == "style" {
            // the content is text up to the closing tag (or the end, when it is not closed)
            let (content_end, end) =
                find_close(text, &name, at).unwrap_or((text.len(), text.len()));
            let content = &text[at..content_end];
            if name == "script" {
                found.script_text(content);
            } else {
                found.css(content);
            }
            at = end;
        }
    }
    found.lines()
}

/// The things a page does that the box refuses, as they are met.
#[derive(Default)]
struct Found {
    /// `src` of a tag that is not `data:`, by tag name in the order met
    srcs: Vec<(String, Vec<String>)>,
    script_srcs: Vec<String>,
    stylesheets: Vec<String>,
    /// `url(…)` and `@import` of a style that are not `data:`: the value as written
    css_loads: Vec<String>,
    /// the attribute and the tag of each inline handler: `onclick on <button>`
    handlers: Vec<String>,
    /// `eval(` or `new Function(`, as written, one for each place
    evals: Vec<&'static str>,
}

impl Found {
    fn tag(&mut self, name: &str, attrs: &str) {
        for (attr, value) in attributes(attrs) {
            match attr.as_str() {
                "src" if name == "script" => self.script_srcs.push(value),
                "src" if !is_data(&value) => match self.srcs.iter_mut().find(|(n, _)| n == name) {
                    Some((_, values)) => values.push(value),
                    None => self.srcs.push((name.to_string(), vec![value])),
                },
                "href" if name == "link" && is_stylesheet(attrs) => self.stylesheets.push(value),
                "style" => self.css(&decode(&value)),
                a if is_handler(a) => self.handlers.push(format!("{a} on <{name}>")),
                _ => {}
            }
        }
    }

    fn css(&mut self, css: &str) {
        self.css_loads.extend(css_loads(css));
    }

    fn script_text(&mut self, js: &str) {
        let bytes = js.as_bytes();
        for (at, _) in js.match_indices("eval") {
            let before = at.checked_sub(1).map(|i| bytes[i]);
            let after = js[at + 4..].trim_start();
            if !before.is_some_and(is_identifier_byte) && after.starts_with('(') {
                self.evals.push("eval(");
            }
        }
        for (at, _) in js.match_indices("new") {
            let before = at.checked_sub(1).map(|i| bytes[i]);
            let after = js[at + 3..].trim_start();
            if !before.is_some_and(is_identifier_byte)
                && js[at + 3..].starts_with(char::is_whitespace)
                && after
                    .strip_prefix("Function")
                    .is_some_and(|rest| rest.trim_start().starts_with('('))
            {
                self.evals.push("new Function(");
            }
        }
    }

    fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for (tag, values) in &self.srcs {
            let first = shorten(&values[0]);
            lines.push(format!(
                "<{tag} src=\"{first}\">{}: the viewer loads nothing from a file or the network; put it in the page (inline SVG or a data: URL)",
                times(values.len())
            ));
        }
        if let Some(first) = self.script_srcs.first() {
            lines.push(format!(
                "<script src=\"{}\">{}: a script must be inside the page",
                shorten(first),
                times(self.script_srcs.len())
            ));
        }
        if let Some(first) = self.stylesheets.first() {
            lines.push(format!(
                "<link rel=\"stylesheet\" href=\"{}\">{}: the viewer loads no stylesheet; put the CSS in a <style>",
                shorten(first),
                times(self.stylesheets.len())
            ));
        }
        if let Some(first) = self.css_loads.first() {
            lines.push(format!(
                "{}{} in CSS: the viewer loads nothing from a file or the network; use a data: URL or inline SVG",
                shorten(first),
                times(self.css_loads.len())
            ));
        }
        if let Some(first) = self.handlers.first() {
            let said = match self.handlers.len() {
                1 => format!("an inline handler ({first})"),
                n => format!("{n} inline handlers (the first is {first})"),
            };
            lines.push(format!(
                "{said}: inline handlers do not run in the viewer; use addEventListener in a <script>"
            ));
        }
        if let Some(first) = self.evals.first() {
            lines.push(format!(
                "{first} in a <script>{}: eval and new Function do not run in the viewer",
                times(self.evals.len())
            ));
        }
        lines
    }
}

/// ` (3 times)` when there are several.
fn times(n: usize) -> String {
    if n > 1 {
        format!(" ({n} times)")
    } else {
        String::new()
    }
}

/// A value for a sentence: no longer than 60 characters.
fn shorten(value: &str) -> String {
    let mut chars = value.trim().chars();
    let head: String = chars.by_ref().take(60).collect();
    if chars.next().is_some() {
        format!("{head}…")
    } else {
        head
    }
}

fn is_identifier_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'_' | b'$')
}

fn is_data(value: &str) -> bool {
    value
        .trim_start()
        .get(..5)
        .is_some_and(|head| head.eq_ignore_ascii_case("data:"))
}

/// `onclick`, `onmouseover`: `on` and lower-case letters, at least five characters (the shortest handler is `oncut`; `one` and `once` are not handlers).
fn is_handler(attr: &str) -> bool {
    attr.len() >= 5 && attr.starts_with("on") && attr[2..].bytes().all(|b| b.is_ascii_lowercase())
}

/// Whether the `rel` of a `<link>` (the text of its attributes) says stylesheet.
fn is_stylesheet(attrs: &str) -> bool {
    attributes(attrs).iter().any(|(name, value)| {
        name == "rel"
            && value
                .to_ascii_lowercase()
                .split_whitespace()
                .any(|w| w == "stylesheet")
    })
}

/// The attributes of a tag, given the text between its name and its `>`: lower-case names, values as written (entities kept) without their quotes;
/// an attribute with no value has an empty one.
fn attributes(attrs: &str) -> Vec<(String, String)> {
    let bytes = attrs.as_bytes();
    let mut found = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        while at < bytes.len() && (bytes[at].is_ascii_whitespace() || bytes[at] == b'/') {
            at += 1;
        }
        let start = at;
        while at < bytes.len()
            && !matches!(bytes[at], b'=' | b'/')
            && !bytes[at].is_ascii_whitespace()
        {
            at += 1;
        }
        if start == at {
            at += 1; // a stray `=`: skipped
            continue;
        }
        let name = attrs[start..at].to_ascii_lowercase();
        let mut look = at;
        while look < bytes.len() && bytes[look].is_ascii_whitespace() {
            look += 1;
        }
        if bytes.get(look) != Some(&b'=') {
            found.push((name, String::new()));
            continue;
        }
        look += 1;
        while look < bytes.len() && bytes[look].is_ascii_whitespace() {
            look += 1;
        }
        let value = match bytes.get(look) {
            Some(&quote @ (b'"' | b'\'')) => {
                let from = look + 1;
                let end = bytes[from..]
                    .iter()
                    .position(|b| *b == quote)
                    .map_or(bytes.len(), |i| from + i);
                at = (end + 1).min(bytes.len());
                &attrs[from..end]
            }
            _ => {
                let end = bytes[look..]
                    .iter()
                    .position(u8::is_ascii_whitespace)
                    .map_or(bytes.len(), |i| look + i);
                at = end;
                &attrs[look..end]
            }
        };
        found.push((name, value.to_string()));
    }
    found
}

/// What a piece of CSS loads: each `@import` and each `url(…)` that is not `data:` and not a `#fragment` of the page itself, as written
/// (`url(logo.png)`, `@import a.css`). CSS comments are skipped.
fn css_loads(css: &str) -> Vec<String> {
    let mut loads = Vec::new();
    let bytes = css.as_bytes();
    let starts = |at: usize, word: &str| {
        bytes
            .get(at..at + word.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(word.as_bytes()))
    };
    let mut at = 0;
    while at < bytes.len() {
        if starts(at, "/*") {
            match css[at + 2..].find("*/") {
                Some(end) => at += 2 + end + 2,
                None => break,
            }
        } else if starts(at, "@import") {
            let (value, taken) = css_value(&css[at + 7..]);
            at += 7 + taken;
            if !value.is_empty() && !is_data(&value) {
                loads.push(format!("@import {value}"));
            }
        } else if starts(at, "url(") && !(at > 0 && is_name_byte(bytes[at - 1])) {
            let (value, taken) = css_value(&css[at + 3..]);
            at += 3 + taken;
            if !value.is_empty() && !is_data(&value) && !value.starts_with('#') {
                loads.push(format!("url({value})"));
            }
        } else {
            at += 1;
        }
    }
    loads
}

/// A letter, digit, `-` or `_`: before `url(` it makes a longer name (`my-url(`).
fn is_name_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_')
}

/// The value that starts `text` after white space: a quoted string, `url(…)` (its inside), or the characters up to a `)`, `;` or white space.
/// The value without its quotes, and how many bytes it took (the `)` that closes a `url(` included).
fn css_value(text: &str) -> (String, usize) {
    let lead = text.len() - text.trim_start().len();
    let mut rest = &text[lead..];
    let mut taken = lead;
    let in_url = rest
        .get(..4)
        .is_some_and(|h| h.eq_ignore_ascii_case("url("))
        || rest.starts_with('(');
    if in_url {
        let open = if rest.starts_with('(') { 1 } else { 4 };
        rest = &rest[open..];
        taken += open;
        let gap = rest.len() - rest.trim_start().len();
        rest = &rest[gap..];
        taken += gap;
    }
    let (value, used) = match rest.chars().next() {
        Some(quote @ ('"' | '\'')) => {
            let body = &rest[1..];
            match body.find(quote) {
                Some(end) => (&body[..end], end + 2),
                None => (body, rest.len()),
            }
        }
        _ => {
            let end = rest
                .find(|c: char| c == ')' || c == ';' || c.is_whitespace())
                .unwrap_or(rest.len());
            (&rest[..end], end)
        }
    };
    taken += used;
    if in_url {
        // up to the `)`, which closes it
        match text[taken..].find(')') {
            Some(close) => taken += close + 1,
            None => taken = text.len(),
        }
    }
    (value.trim().to_string(), taken)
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

    // ------------------------------------------------------------------------------------------------ page warnings and the starter page

    fn warned(page: &str) -> Vec<String> {
        page_warnings(page)
    }

    fn only(page: &str) -> String {
        let all = warned(page);
        assert_eq!(all.len(), 1, "{page:?}: {all:?}");
        all.into_iter().next().unwrap()
    }

    #[test]
    fn a_src_that_is_not_a_data_url_is_said_once_for_each_tag() {
        assert_eq!(
            only(r#"<img src="logo.png">"#),
            "<img src=\"logo.png\">: the viewer loads nothing from a file or the network; put it in the page (inline SVG or a data: URL)"
        );
        // a second tag name is a second line; the same tag again is counted, and the first value is the one named
        let many = warned(
            r#"<img src="a.png"><IMG SRC='b.png'><iframe src=https://x.test/y></iframe><audio src="c.mp3"></audio><img src="data:image/png;base64,AAAA">"#,
        );
        assert_eq!(many.len(), 3, "{many:?}");
        assert!(
            many[0].starts_with("<img src=\"a.png\"> (2 times): "),
            "{many:?}"
        );
        assert!(
            many[1].starts_with("<iframe src=\"https://x.test/y\">: "),
            "{many:?}"
        );
        assert!(many[2].starts_with("<audio src=\"c.mp3\">: "), "{many:?}");
        // a data: URL is the page's own
        assert!(
            warned(r#"<img src="data:image/svg+xml;utf8,<svg/>"><img src=" DATA:text/plain,x">"#)
                .is_empty()
        );
        // a long value is cut
        let long = warned(&format!("<img src=\"{}\">", "x".repeat(200)));
        assert!(
            long[0].contains(&format!("{}…\"", "x".repeat(60))),
            "{long:?}"
        );
    }

    #[test]
    fn a_script_src_a_stylesheet_and_what_a_style_loads_each_have_their_line() {
        assert_eq!(
            only(r#"<script src="app.js"></script>"#),
            "<script src=\"app.js\">: a script must be inside the page"
        );
        // a script's src is not also a src line, and a data: one is still not inside the page
        assert_eq!(
            warned(r#"<script src="data:text/javascript,1"></script><script src=a.js></script>"#),
            ["<script src=\"data:text/javascript,1\"> (2 times): a script must be inside the page"]
        );
        assert_eq!(
            only(r#"<link rel="stylesheet" href="site.css">"#),
            "<link rel=\"stylesheet\" href=\"site.css\">: the viewer loads no stylesheet; put the CSS in a <style>"
        );
        assert_eq!(
            only(r#"<link href=site.css REL="preload Stylesheet">"#)
                .split(':')
                .next()
                .unwrap(),
            "<link rel=\"stylesheet\" href=\"site.css\">"
        );
        // another kind of link is not a stylesheet
        assert!(
            warned(r#"<link rel="icon" href="x.png"><link rel="canonical" href="https://x.test">"#)
                .is_empty()
        );
        for (page, said) in [
            (
                "<style>body { background: url(bg.png) }</style>",
                "url(bg.png)",
            ),
            (
                "<style>body { background: URL( 'bg.png' ) }</style>",
                "url(bg.png)",
            ),
            (
                r#"<style>@import "theme.css";</style>"#,
                "@import theme.css",
            ),
            (
                "<style>@import url(https://x.test/t.css);</style>",
                "@import https://x.test/t.css",
            ),
            (
                r#"<p style="background:url(&quot;bg.png&quot;)">x</p>"#,
                "url(bg.png)",
            ),
            (
                r#"<p style='background-image: url(bg.png)'>x</p>"#,
                "url(bg.png)",
            ),
        ] {
            let line = only(page);
            assert!(
                line.starts_with(said) && line.contains(" in CSS: "),
                "{page:?}: {line}"
            );
        }
        let counted = only(
            "<style>a{background:url(a.png)} b{background:url(b.png)} @import 'c.css';</style>",
        );
        assert!(
            counted.starts_with("url(a.png) (3 times) in CSS: "),
            "{counted}"
        );
        // data: URLs, `#fragments` of the page, comments and longer names are not loads
        assert!(
            warned(
                "<style>a{background:url(data:image/png;base64,AAAA)} b{fill:url(#grad)} /* url(x.png) @import 'x.css' */ c{my-url(x.png)} @import url(\"data:text/css,a{}\");</style>"
            )
            .is_empty()
        );
        assert!(
            warned(r#"<p style="fill:url(#g); background:url('data:image/png;base64,AA')">x</p>"#)
                .is_empty()
        );
    }

    #[test]
    fn an_inline_handler_is_counted_and_its_first_is_named() {
        assert_eq!(
            only(r#"<button onclick="go()">x</button>"#),
            "an inline handler (onclick on <button>): inline handlers do not run in the viewer; use addEventListener in a <script>"
        );
        let three = only(r#"<a ONCLICK=x>1</a><div onmouseover='y' onclick="z">2</div>"#);
        assert!(
            three.starts_with("3 inline handlers (the first is onclick on <a>): "),
            "{three}"
        );
        // not handlers: names that only begin with `on`, data attributes, the same words in text, in a comment or in another attribute's value
        assert!(
            warned(
                r#"<details open><p data-onclick="x" class="onclick" title='onclick="x"'>onclick="x"</p><div on="x" one="y" on-click="z"></div><!-- <b onclick=x> --></details>"#
            )
            .is_empty()
        );
    }

    #[test]
    fn eval_and_new_function_in_a_script_are_said_once_with_a_count() {
        assert_eq!(
            only("<script>const f = eval('1');</script>"),
            "eval( in a <script>: eval and new Function do not run in the viewer"
        );
        let both = only(
            "<script>eval (a); window.eval(b); const g = new  Function('x', 'return x'); x = new Function (y);</script>",
        );
        assert!(
            both.starts_with("eval( in a <script> (4 times): "),
            "{both}"
        );
        // other words that contain them, and the same text outside a script
        assert!(
            warned(
                "<script>medieval(1); retrieval (2); evaluate(3); const f = eval; renew Function(1); var knew = new Functional(); $eval(x);</script><p>eval(x) and new Function(y)</p>"
            )
            .is_empty()
        );
        // an unclosed script is read to the end
        assert_eq!(warned("<script>eval(x)").len(), 1);
    }

    #[test]
    fn a_page_with_nothing_to_say_has_no_warnings_and_a_plain_link_is_no_warning() {
        assert!(warned("").is_empty());
        assert!(warned("<!doctype html><html><head><title>T</title><style>p{color:red}</style></head><body><h1>T</h1><p>words</p><script>document.title = 'x';</script></body></html>").is_empty());
        assert!(warned(r##"<a href="https://example.com/x">out</a> <a href="notes/other.md">in</a> <a href="#top">up</a> <svg><use href="#a"/></svg>"##).is_empty());
        // a comment hides what is in it, to its end
        assert!(
            warned(r#"<!-- <script src="a.js"></script> <img src=x.png> <button onclick="y()"> --><p>ok</p>"#).is_empty()
        );
        // and an unclosed one hides the rest
        assert!(warned(r#"<p>ok</p><!-- <img src="x.png">"#).is_empty());
        // kinds come in the order of the sentences: src, script, stylesheet, CSS, handler, eval
        let all = warned(
            r#"<img src="a.png"><script src="a.js">eval(1)</script><link rel=stylesheet href=a.css><style>a{b:url(a.png)}</style><i onclick=x></i><script>eval(2)</script>"#,
        );
        let starts: Vec<&str> = all
            .iter()
            .map(|l| l.split([':', '(']).next().unwrap())
            .collect();
        assert_eq!(starts.len(), 6, "{all:?}");
        assert!(
            all[0].starts_with("<img")
                && all[1].starts_with("<script src")
                && all[2].starts_with("<link")
        );
        assert!(
            all[3].starts_with("url(")
                && all[4].starts_with("an inline handler")
                && all[5].starts_with("eval(")
        );
    }

    #[test]
    fn bad_html_does_not_make_the_warnings_panic() {
        for page in [
            "<",
            "<<<",
            "<img",
            "<img src=",
            "<img src=\"x",
            "<img src='x.png",
            "<a href=\"x\" onclick",
            "<a onclick=>",
            "<a =x src=y/>",
            "<script",
            "<script>",
            "<script>eval(",
            "<script>new",
            "<script>new Function",
            "<style>",
            "<style>url(",
            "<style>url(\"",
            "<style>@import",
            "<style>@import url(",
            "<style>/*",
            "<link rel=",
            "<link rel=stylesheet href",
            "<p style=\"background:url(",
            "<!--",
            "<!",
            "<?",
            "</",
            "</script",
            "<script></scrip",
            "<p>日本語 <img src=\"日本語.png\"> é<b onclick=é>🎉</b>",
            "<style>é{background:url(日本語.png)} 日本語 @import 'é'; ü</style>",
            "<script>日本語 eval(é); 🎉 new Function(日本語)</script>",
            "<p style=\"é:url(日本語\">x</p>",
        ] {
            let _ = page_warnings(page);
        }
        // and a quarter of a megabyte of it does not go quadratic
        for unit in [
            "<img src=\"",
            "<script>eval(",
            "<style>url(",
            "<!-- <a ",
            "<a onclick",
            "@import ",
            "<link rel=",
        ] {
            let page = unit.repeat(256 * 1024 / unit.len());
            let started = std::time::Instant::now();
            let _ = page_warnings(&page);
            assert!(started.elapsed().as_secs() < 5, "{unit:?}");
        }
    }

    #[test]
    fn the_starter_page_has_no_warnings_and_its_title_is_in_the_title_and_the_heading_only() {
        assert!(STARTER.len() < 12 * 1024, "{} bytes", STARTER.len());
        assert!(
            page_warnings(STARTER).is_empty(),
            "{:?}",
            page_warnings(STARTER)
        );
        assert!(page_warnings(&starter_page("T")).is_empty());
        // the one placeholder is in `<title>` and `<h1>`
        assert_eq!(STARTER.matches("{{").count(), 2);
        assert!(STARTER.contains("<title>{{title}}</title>"));
        assert!(STARTER.contains("<h1>{{title}}</h1>"));
        let page = starter_page("How a retry flows");
        assert!(!page.contains("{{"));
        let read = read_page(&page);
        assert_eq!(read.title.as_deref(), Some("How a retry flows"));
        // no network and no files: nothing in it is a src, an import or a handler
        assert!(!STARTER.contains("@import") && !STARTER.contains("http"));
        // the dev-tool look: colours and fonts only from the variables (Geist, with the system's fonts after it, for a plain browser)
        for var in ["--vnoc-font:", "--vnoc-mono:", "--vnoc-pixel:"] {
            assert!(STARTER.contains(var), "{var}");
        }
        assert!(STARTER.contains("\"Geist Pixel\", \"Geist Mono\", ui-monospace, monospace"));
        // Geist Pixel is for the page title and the section labels, nowhere else
        assert_eq!(
            STARTER.matches("var(--vnoc-pixel)").count(),
            2,
            "h1 and h2 only"
        );
        // a name in code never breaks in two: no `overflow-wrap: anywhere`, and code in a table does not wrap
        assert!(!STARTER.contains("overflow-wrap: anywhere"));
        assert!(STARTER.contains("td code, th code { white-space: nowrap; }"));
        // the starter keeps every part the guide names
        for part in [
            ".callout",
            ".scroll",
            "pre",
            ".compare",
            "ol.steps",
            "details",
            "figure.diagram",
            ".stepper",
        ] {
            assert!(STARTER.contains(part), "{part}");
        }
        // its diagram is drawn the way the guide asks: a viewBox about 360 wide, text of 16 units in the mono font
        assert!(STARTER.contains("viewBox=\"0 0 360 "));
        assert!(
            STARTER.contains(".diagram text { fill: currentColor; font: 16px var(--vnoc-mono);")
        );
    }

    #[test]
    fn a_title_is_escaped_in_the_starter_page_and_reads_back_the_same() {
        let title = "A <b> & \"c\" 'd'";
        let page = starter_page(title);
        assert!(page.contains("<title>A &lt;b&gt; &amp; &quot;c&quot; &#39;d&#39;</title>"));
        assert!(page.contains("<h1>A &lt;b&gt; &amp; &quot;c&quot; &#39;d&#39;</h1>"));
        assert!(!page.contains("<b>"));
        assert_eq!(read_page(&page).title.as_deref(), Some(title));
        assert!(page_warnings(&page).is_empty());
        // a title that holds the placeholder is just text; the spaces round it go
        let odd = starter_page("  {{title}}  ");
        assert!(odd.contains("<title>{{title}}</title>"));
        assert_eq!(read_page(&odd).title.as_deref(), Some("{{title}}"));
    }
}
