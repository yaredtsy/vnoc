//! The brief as it is printed: its parts, each line with its source and its size (`docs/29-tasks/loop/1-context/1-the-brief.md`, `loop/4-measure/1-the-ledger.md` §1).
//!
//! One list of lines says it all. [`parts`] makes it from a [`Brief`], and the brief carries it ([`Brief::parts`], [`Brief::size`]). The text ([`print`]), `show --json`,
//! `show --size` ([`sizes`]), the panel's preview and the cut for a hook ([`cut`]) read those lines. No size is counted anywhere else.
//!
//! A size is of the text as printed, with no colour: the characters of a part's lines, each with its newline, divided by four and rounded up. The total is the sum of the
//! parts. The `size` line itself is not counted.

use serde::Serialize;

use super::day;
use super::who::Reader;
use super::brief::{
    Brief, DescriptionFrom, DescriptionLine, InstructionLine, PAGE_WORDS, Plain, Style, Tone, due_text,
};

/// The parts of a brief, from the general to the specific: what the size is counted by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Seven {
    #[serde(rename = "path")]
    Path,
    #[serde(rename = "task")]
    Task,
    #[serde(rename = "context")]
    Context,
    #[serde(rename = "from above")]
    Above,
    #[serde(rename = "beside")]
    Beside,
    #[serde(rename = "more")]
    More,
}

impl Seven {
    pub fn word(self) -> &'static str {
        match self {
            Seven::Path => "path",
            Seven::Task => "task",
            Seven::Context => "context",
            Seven::Above => "from above",
            Seven::Beside => "beside",
            Seven::More => "more",
        }
    }
}

/// The blocks of the text, in the order they are printed: what a line belongs to when something has to be left out of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Block {
    #[default]
    Head,
    Path,
    /// `due`, `assigned`, `proposed:`, the line of a leaf somebody else started
    Fields,
    Blank,
    SentBack,
    Handoff,
    Renamed,
    Description,
    Write,
    UnderIt,
    Leave,
    Check,
    Waits,
    Meets,
    OwnDocuments,
    Context,
    Instructions,
    Rules,
    Skills,
    Documents,
    Beside,
    More,
}

impl Block {
    fn part(self) -> Seven {
        match self {
            Block::Path => Seven::Path,
            Block::Context => Seven::Context,
            Block::Instructions | Block::Rules | Block::Skills | Block::Documents => Seven::Above,
            Block::Beside => Seven::Beside,
            Block::More => Seven::More,
            _ => Seven::Task,
        }
    }
}

/// Where a line is from, so that it can be changed there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
pub struct Origin {
    pub kind: OriginKind,
    /// *this task*, `1 Add likes`, a document's name, a kind's, a node, *commands*
    pub name: String,
    /// for a document of a task above: that task
    #[serde(skip_serializing_if = "Option::is_none")]
    pub of: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum OriginKind {
    #[default]
    Task,
    Document,
    Kind,
    Node,
    Commands,
}

/// What [`Origin::name`] says of the brief's own task.
pub const THIS_TASK: &str = "this task";

impl Origin {
    fn of_kind(kind: OriginKind, name: impl Into<String>) -> Origin {
        Origin {
            kind,
            name: name.into(),
            of: None,
        }
    }
    pub fn this_task() -> Origin {
        Origin::of_kind(OriginKind::Task, THIS_TASK)
    }
    pub fn task(name: impl Into<String>) -> Origin {
        Origin::of_kind(OriginKind::Task, name)
    }
    pub fn kind(name: impl Into<String>) -> Origin {
        Origin::of_kind(OriginKind::Kind, name)
    }
    pub fn node(address: impl Into<String>) -> Origin {
        Origin::of_kind(OriginKind::Node, address)
    }
    pub fn commands() -> Origin {
        Origin::of_kind(OriginKind::Commands, "commands")
    }
    fn document(name: impl Into<String>, from: Option<&DescriptionFrom>) -> Origin {
        Origin {
            kind: OriginKind::Document,
            name: name.into(),
            of: from.map(DescriptionFrom::at),
        }
    }
    fn said(kind: Option<&str>, from: Option<&DescriptionFrom>) -> Origin {
        match (kind, from) {
            (Some(kind), _) => Origin::kind(kind),
            (None, Some(from)) => Origin::task(from.at()),
            (None, None) => Origin::this_task(),
        }
    }
}

/// One line of the brief's text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Line {
    pub text: String,
    pub source: Origin,
    /// its characters, and its newline
    pub chars: usize,
    /// `chars` in tokens, estimated
    pub size: usize,
    #[serde(skip)]
    pub block: Block,
    #[serde(skip)]
    spans: Vec<(Tone, String)>,
}

impl Line {
    fn new(block: Block, source: Origin, mut spans: Vec<(Tone, String)>) -> Line {
        // no trailing spaces, whatever a column was padded to
        while let Some((_, last)) = spans.last_mut() {
            last.truncate(last.trim_end().len());
            if !last.is_empty() {
                break;
            }
            spans.pop();
        }
        let text: String = spans.iter().map(|(_, s)| s.as_str()).collect();
        let chars = text.chars().count() + 1;
        Line {
            text,
            source,
            chars,
            size: tokens(chars),
            block,
            spans,
        }
    }

    fn painted(&self, style: &dyn Style) -> String {
        self.spans.iter().map(|(tone, text)| style.paint(*tone, text)).collect()
    }
}

/// One part of a brief: its lines as the text has them, and what they cost to read. A part with no line is not there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Part {
    pub part: Seven,
    pub size: usize,
    pub lines: Vec<Line>,
}

/// Characters as tokens: divided by four, rounded up. An estimate: every number of it is said with `(est.)`.
pub fn tokens(chars: usize) -> usize {
    chars.div_ceil(4)
}

/// The size of the whole: the sum of the parts.
pub fn size_of(parts: &[Part]) -> usize {
    parts.iter().map(|p| p.size).sum()
}

fn part_of<'a>(part: Seven, lines: impl Iterator<Item = &'a Line>) -> Option<Part> {
    let lines: Vec<Line> = lines.filter(|l| l.block.part() == part).cloned().collect();
    (!lines.is_empty()).then(|| Part {
        part,
        size: tokens(lines.iter().map(|l| l.chars).sum()),
        lines,
    })
}

const SEVEN: [Seven; 6] = [
    Seven::Path,
    Seven::Task,
    Seven::Context,
    Seven::Above,
    Seven::Beside,
    Seven::More,
];

fn grouped(lines: &[Line]) -> Vec<Part> {
    SEVEN.iter().filter_map(|p| part_of(*p, lines.iter())).collect()
}

/// The parts of a brief. The brief carries them: [`super::brief::make`] ends with this.
pub fn parts(brief: &Brief, now: i64, to: Reader) -> Vec<Part> {
    grouped(&lay(brief, now, to))
}

/// The lines in the order they are printed: the head, PATH, then the rest of the task's part and the parts after it. The blocks are declared in that order.
fn ordered(brief: &Brief) -> Vec<Line> {
    let mut lines: Vec<Line> = brief.parts.iter().flat_map(|p| p.lines.iter().cloned()).collect();
    lines.sort_by_key(|l| l.block as u8);
    lines
}

/// The line that ends the text.
fn size_line(parts: &[Part], style: &dyn Style) -> String {
    let mut words = vec![format!("{} tokens (est.)", thousands(size_of(parts)))];
    words.extend(parts.iter().map(|p| format!("{} {}", p.part.word(), thousands(p.size))));
    format!(
        " {} {}\n",
        style.paint(Tone::Dim, &format!("{:<11}", "size")),
        words.join(" · ")
    )
}

/// `1210` as `1,210`.
pub fn thousands(n: usize) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

fn text_of(lines: &[Line], style: &dyn Style) -> String {
    let mut out = String::new();
    for line in lines {
        out.push_str(&line.painted(style));
        out.push('\n');
    }
    out.push_str(&size_line(&grouped(lines), style));
    out
}

/// The brief as text, laid out as `agents/02` §3 draws it: the lines of its parts, then their sizes.
pub fn print(brief: &Brief, style: &dyn Style) -> String {
    text_of(&ordered(brief), style)
}

// ------------------------------------------------------------------------------------------------------------------ the layout

/// The lines being laid out.
#[derive(Default)]
struct Out(Vec<Line>);

impl Out {
    /// A row, which is several lines when a word of it has line breaks of its own.
    fn row(&mut self, block: Block, source: &Origin, spans: Vec<(Tone, String)>) {
        let mut rows: Vec<Vec<(Tone, String)>> = vec![Vec::new()];
        for (tone, text) in spans {
            for (i, piece) in text.split('\n').enumerate() {
                if i > 0 {
                    rows.push(Vec::new());
                }
                if !piece.is_empty()
                    && let Some(row) = rows.last_mut()
                {
                    row.push((tone, piece.to_string()));
                }
            }
        }
        for row in rows {
            self.0.push(Line::new(block, source.clone(), row));
        }
    }

    /// The block's name, then its lines under it, the first on the same row. A name is as wide as the widest, `WAITS FOR` in eleven.
    fn named(&mut self, block: Block, name: &str, lines: &[(Origin, String)]) {
        for (i, (source, line)) in lines.iter().enumerate() {
            let head = if i == 0 {
                (Tone::Dim, format!("{name:<11}"))
            } else {
                (Tone::Plain, " ".repeat(11))
            };
            self.row(
                block,
                source,
                vec![(Tone::Plain, " ".to_string()), head, (Tone::Plain, format!(" {line}"))],
            );
        }
    }

    /// `due 2026-12-20`: a word of the head, then what it says.
    fn field(&mut self, source: &Origin, tone: Tone, name: &str, words: String) {
        self.row(
            Block::Fields,
            source,
            vec![
                (Tone::Plain, " ".to_string()),
                (tone, name.to_string()),
                (Tone::Plain, words),
            ],
        );
    }
}

/// Text in columns: each row's first cell is padded to the widest.
fn columns(rows: Vec<(Origin, String, String)>) -> Vec<(Origin, String)> {
    let width = rows.iter().map(|r| r.1.chars().count()).max().unwrap_or(0);
    rows.into_iter()
        .map(|(source, a, b)| {
            let pad = " ".repeat(width - a.chars().count());
            (source, format!("{a}{pad}  {b}").trim_end().to_string())
        })
        .collect()
}

/// The first line of a text that has words, and `…` when more follow.
fn one_line(text: &str) -> String {
    let mut lines = text.lines().map(str::trim).filter(|l| !l.is_empty());
    let first = lines.next().unwrap_or_default().to_string();
    if lines.next().is_some() { format!("{first} …") } else { first }
}

fn lay(brief: &Brief, now: i64, to: Reader) -> Vec<Line> {
    let mut out = Out::default();
    let mine = Origin::this_task();
    head(brief, to, &mut out);
    path(brief, to, &mut out);
    fields(brief, now, to, &mut out);
    out.row(Block::Blank, &mine, Vec::new());
    notices(brief, now, to, &mut out);
    task(brief, to, &mut out);
    documents(brief, &mut out, false);
    context(brief, to, &mut out);
    above(brief, &mut out);
    beside(brief, to, &mut out);
    let more: Vec<(Origin, String)> = brief.more.iter().map(|m| (Origin::commands(), m.clone())).collect();
    out.named(Block::More, "MORE", &more);
    out.0
}

fn head(brief: &Brief, to: Reader, out: &mut Out) {
    let h = &brief.head;
    let name = h.number.clone().unwrap_or_else(|| h.label.clone());
    let mut right = vec![format!("id {}", h.id)];
    if let Some(kind) = &h.kind {
        right.push(kind.clone());
    }
    right.push(to.state(&h.shown).to_string());
    let left = format!(" {name}  {} {}", h.glyph, h.title);
    let pad = 52usize.saturating_sub(left.chars().count()).max(2);
    out.row(
        Block::Head,
        &Origin::this_task(),
        vec![
            (Tone::Strong, left),
            (Tone::Plain, " ".repeat(pad)),
            (Tone::Dim, right.join(" · ")),
        ],
    );
}

/// PATH: every task above, the top first, its title and its description on one line, and who holds it.
fn path(brief: &Brief, to: Reader, out: &mut Out) {
    let rows = brief
        .path
        .iter()
        .enumerate()
        .map(|(i, step)| {
            let name = match (i, &step.number) {
                (0, _) => step.title.clone(),
                (_, Some(number)) => format!("› {number} {}", step.title),
                (_, None) => format!("› {}", step.title),
            };
            let source = Origin::task(match &step.number {
                Some(number) => format!("{number} {}", step.title),
                None => step.title.clone(),
            });
            let mut words: Vec<String> = step.description.as_deref().map(one_line).into_iter().collect();
            if let Some(who) = &step.held_by {
                words.push(format!("held by {}", to.name(who)));
                words.push(format!("{} of {} done", step.done, step.leaves));
            }
            (source, name, words.join(" · "))
        })
        .collect();
    out.named(Block::Path, "PATH", &columns(rows));
}

fn fields(brief: &Brief, now: i64, to: Reader, out: &mut Out) {
    let mine = Origin::this_task();
    if let Some(due) = &brief.due {
        let source = due.from.clone().map_or_else(Origin::this_task, Origin::task);
        out.field(&source, Tone::Dim, "due", format!(" {}", due_text(due)));
    }
    if let Some(who) = &brief.assigned {
        let source = Origin::said(who.kind.as_deref(), who.from.as_ref());
        out.field(&source, Tone::Dim, "assigned", format!(" {}{}", to.name(&who.value), who.because()));
    }
    if let Some(no_code) = &brief.no_code {
        let source = Origin::said(no_code.kind.as_deref(), no_code.from.as_ref());
        out.field(&source, Tone::Dim, "no-code", no_code.because());
    }
    if let Some(review) = &brief.review {
        let source = Origin::said(review.kind.as_deref(), review.from.as_ref());
        out.field(&source, Tone::Dim, "review", review.because());
    }
    if let Some(branch) = &brief.branch {
        let source = Origin::said(branch.kind.as_deref(), branch.from.as_ref());
        out.field(&source, Tone::Dim, "branch", format!(" {}{}", branch.value, branch.because()));
    }
    if let Some(experiment) = &brief.experiment {
        let source = Origin::said(experiment.kind.as_deref(), experiment.from.as_ref());
        out.field(&source, Tone::Dim, "experiment", experiment.because());
    }
    if let Some(children) = &brief.children_limit {
        let source = Origin::said(children.kind.as_deref(), children.from.as_ref());
        out.field(&source, Tone::Dim, "children", format!(" {}{}", children.value, children.because()));
    }
    if let Some(reviewers) = &brief.reviewers {
        let source = Origin::said(reviewers.kind.as_deref(), reviewers.from.as_ref());
        let who = if reviewers.value.is_empty() {
            "none".to_string()
        } else {
            reviewers.value.iter().map(|r| to.name(r)).collect::<Vec<_>>().join(", ")
        };
        out.field(&source, Tone::Dim, "reviewers", format!(" {who}{}", reviewers.because()));
    }
    for words in &brief.proposed {
        out.field(&mine, Tone::Dim, "proposed:", format!(" {words}"));
    }
    if let Some(started) = &brief.started {
        out.field(&mine, Tone::Warn, &started.words(now, to), String::new());
    }
}

/// What a person or the last holder left, at the top of what the task says.
fn notices(brief: &Brief, now: i64, to: Reader, out: &mut Out) {
    let mine = Origin::this_task();
    if let Some(sent) = &brief.sent_back {
        let about = sent.about.as_ref().map_or(String::new(), |a| format!(" · refused: {a}"));
        let line = format!("by {} {} · \"{}\"{about}", to.name(&sent.by), day::ago(&sent.at, now), sent.text);
        out.named(Block::SentBack, "SENT BACK", &[(mine.clone(), line)]);
    }
    if let Some(handoff) = &brief.handoff {
        let mut words = Vec::new();
        if let Some(next) = &handoff.next {
            words.push(format!("next: {next}"));
        }
        if let Some(tried) = &handoff.tried {
            words.push(format!("tried: {tried}"));
        }
        if let Some(watch) = &handoff.watch_out {
            words.push(format!("watch out: {watch}"));
        }
        if words.is_empty() {
            words.push(format!("no words from {}", to.name(&handoff.by)));
        }
        words.push(format!("{} {} · {}", handoff.why, to.name(&handoff.by), day::ago(&handoff.at, now)));
        out.named(Block::Handoff, "HANDOFF", &[(mine.clone(), words.join(" · "))]);
    }
    let renamed: Vec<(Origin, String)> = brief
        .since_planned
        .iter()
        .map(|l| (mine.clone(), format!("since planned: {l}")))
        .collect();
    out.named(Block::Renamed, "RENAMED", &renamed);
}

/// What the task is to do: its own words, what it writes or what hangs under it, what it leaves, its check, what it waits for and who it meets.
fn task(brief: &Brief, to: Reader, out: &mut Out) {
    let mine = Origin::this_task();
    let own: Option<&DescriptionLine> = brief.description.as_ref().filter(|d| d.from.is_none());

    // a task that writes says its description on its WRITE line; any other says it here. One from above is in PATH.
    if brief.write.is_empty()
        && let Some(d) = own
    {
        out.named(Block::Description, "DESCRIPTION", &[(mine.clone(), d.text.clone())]);
    }

    let mut write = Vec::new();
    for w in &brief.write {
        let glyph = match w.role.as_str() {
            "creates" => "+",
            "changes" => "✎",
            "adds" => "⊕",
            "removes" => "−",
            _ => "·",
        };
        let said = own.map(|d| d.text.as_str()).unwrap_or_default();
        write.push((mine.clone(), format!("{glyph} {}     {said}", w.node)));
        if !w.notes.is_empty() {
            write.push((Origin::node(&w.node), format!("    notes: {}     {}", quoted(&w.notes), w.command)));
        }
        if let Some(rest) = &w.rest_of_file {
            write.push((mine.clone(), format!("+ {rest}")));
        }
        for implied in &w.implied {
            write.push((mine.clone(), format!("+ {implied}")));
        }
    }
    out.named(Block::Write, "WRITE", &write);

    let children = brief
        .children
        .iter()
        .map(|c| {
            (
                c.source.clone(),
                format!("{} {}", c.label, c.title),
                format!("{} · {} of {}", to.state(&c.shown), c.done, c.leaves),
            )
        })
        .collect();
    out.named(Block::UnderIt, "UNDER IT", &columns(children));

    if let Some(leave) = &brief.leave {
        out.named(Block::Leave, "LEAVE", &[(mine.clone(), leave.clone())]);
    }
    if let Some(check) = &brief.check {
        let source = brief.check_source.clone().unwrap_or_else(Origin::this_task);
        out.named(Block::Check, "CHECK", &[(source, check.clone())]);
    }

    let waits = brief
        .waits
        .iter()
        .map(|w| {
            let who = match &w.held_by {
                Some(who) => format!("{} has it, {}", to.name(who), to.state(&w.shown)),
                None => format!("{}, nobody has it", to.state(&w.shown)),
            };
            let what = if w.nodes.is_empty() {
                w.why.clone().unwrap_or_default()
            } else {
                w.nodes.join(" · ")
            };
            (w.source.clone(), w.on.to_string(), format!("{what}  ({who})"))
        })
        .collect();
    out.named(Block::Waits, "WAITS FOR", &columns(waits));

    let meets = brief
        .meets
        .iter()
        .map(|m| {
            let who = match &m.mine {
                Some(mine) => format!("{mine} ~ {}", m.with),
                None => m.with.clone(),
            };
            (m.source.clone(), who, format!("{} · {}", m.node, m.name))
        })
        .collect();
    out.named(Block::Meets, "MEETS", &columns(meets));
}

fn quoted(notes: &[String]) -> String {
    notes.iter().map(|n| format!("\"{n}\"")).collect::<Vec<_>>().join(" · ")
}

/// Each node it reads: the why, and where that node is.
fn context(brief: &Brief, to: Reader, out: &mut Out) {
    let mut lines = Vec::new();
    for c in &brief.context {
        let source = Origin::node(&c.node);
        let why = c.why.as_deref().map(|w| format!("{w} · ")).unwrap_or_default();
        let says = match to {
            Reader::User => &c.says,
            Reader::Agent => &c.says_to_agent,
        };
        lines.push((source.clone(), format!("· {}     {why}{says}", c.node)));
        if !c.notes.is_empty() {
            lines.push((source, format!("      notes: {}     {}", quoted(&c.notes), c.command)));
        }
    }
    out.named(Block::Context, "CONTEXT", &lines);
}

/// What holds for it from above: the instructions of its kinds, the rules on the code it writes, its skills, the documents of the tasks above.
fn above(brief: &Brief, out: &mut Out) {
    let instructions: Vec<(Origin, String)> = brief
        .instructions
        .iter()
        .map(|i| (Origin::kind(&i.kind), InstructionLine::said(i)))
        .collect();
    out.named(Block::Instructions, "INSTRUCTIONS", &instructions);

    let mut rules = Vec::new();
    for rule in &brief.rules.code {
        if rule.collapsed {
            rules.push((
                rule.source.clone(),
                format!(
                    "{}   {} · vnoc task show {} --rules   ← {}",
                    rule.from,
                    rule.lines.first().map_or("", String::as_str),
                    brief.head.id,
                    rule.because
                ),
            ));
            continue;
        }
        let last = rule.lines.len().saturating_sub(1);
        for (i, line) in rule.lines.iter().enumerate() {
            let from = if i == 0 { rule.from.as_str() } else { "" };
            let because = if i == last {
                format!("   ← {}", rule.because)
            } else {
                String::new()
            };
            rules.push((rule.source.clone(), format!("{from:<24}  {line}{because}")));
        }
    }
    out.named(Block::Rules, "RULES", &rules);

    let skills = brief
        .skills
        .iter()
        .map(|s| (s.source.clone(), s.name.clone(), s.because.clone()))
        .collect();
    out.named(Block::Skills, "SKILLS", &columns(skills));
    documents(brief, out, true);
}

/// The documents of the task itself (`from_above` false), or those of the tasks above it.
fn documents(brief: &Brief, out: &mut Out, from_above: bool) {
    let docs = &brief.documents;
    let block = if from_above { Block::Documents } else { Block::OwnDocuments };
    let because = |from: &Option<DescriptionFrom>, extra: &[String]| -> String {
        let mut words = vec![match from {
            None => THIS_TASK.to_string(),
            Some(from) => format!("from {}", from.at()),
        }];
        words.extend(extra.iter().cloned());
        words.join(" · ")
    };
    let mut lines = Vec::new();
    for file in docs.files.iter().filter(|f| f.from.is_some() == from_above) {
        let source = Origin::document(&file.name, file.from.as_ref());
        let extra: Vec<String> = [file.always.then(|| "always".to_string()), file.why.clone()]
            .into_iter()
            .flatten()
            .collect();
        let because = because(&file.from, &extra);
        if file.missing {
            lines.push((source, format!("{:<24}  (not in the task's folder)   ← {because}", file.name)));
        } else if file.collapsed {
            lines.push((
                source,
                format!(
                    "{:<24}  {} lines · vnoc task show {} --docs   ← {because}",
                    file.name, file.count, brief.head.id
                ),
            ));
        } else if file.lines.is_empty() {
            lines.push((source, format!("{:<24}  (empty)   ← {because}", file.name)));
        } else {
            let last = file.lines.len() - 1;
            for (i, line) in file.lines.iter().enumerate() {
                let name = if i == 0 { file.name.as_str() } else { "" };
                let arrow = if i == last { format!("   ← {because}") } else { String::new() };
                lines.push((source.clone(), format!("{name:<24}  {line}{arrow}")));
            }
        }
    }
    let unknown = docs.unknown.iter().filter(|_| !from_above).map(|name| {
        (
            Origin::this_task(),
            format!("docs = \"{name}\""),
            "no task above has a document of that name".to_string(),
        )
    });
    let rows = docs
        .links
        .iter()
        .filter(|d| d.from.is_some() == from_above)
        .map(|d| {
            // a page says what it is first: it is the one thing a brief names that a person reads on screen
            let extra: Vec<String> = d.page.then(|| PAGE_WORDS.to_string()).into_iter().chain(d.why.iter().cloned()).collect();
            (
                Origin::document(&d.at, d.from.as_ref()),
                d.at.clone(),
                format!("{}   ← {}", extra.join(" · "), because(&d.from, &[])).trim_start().to_string(),
            )
        })
        .chain(unknown)
        .collect();
    lines.extend(columns(rows));
    out.named(block, "DOCUMENTS", &lines);
}

/// How wide a line of BESIDE is, about, before the next sibling goes to the next line.
const BESIDE_WIDTH: usize = 96;

fn beside(brief: &Brief, to: Reader, out: &mut Out) {
    let Some(beside) = &brief.beside else {
        return;
    };
    let mut rows: Vec<String> = Vec::new();
    for t in &beside.tasks {
        let number = t.number.clone().unwrap_or_else(|| t.id.clone());
        let item = format!("{number} {} {}  {}", t.mark, t.title, to.state(t.state));
        match rows.last_mut() {
            Some(row) if row.chars().count() + 4 + item.chars().count() <= BESIDE_WIDTH => {
                *row += "    ";
                *row += &item;
            }
            _ => rows.push(item),
        }
    }
    if !beside.counts.is_empty() {
        let all: usize = beside.counts.iter().map(|c| c.tasks).sum();
        let counts: Vec<String> = beside.counts.iter().map(|c| format!("{} {}", c.tasks, to.state(c.state))).collect();
        rows.push(format!(
            "{} tasks: {} · vnoc task outline {}",
            thousands(all),
            counts.join(" · "),
            beside.under
        ));
    }
    let rows: Vec<(Origin, String)> = rows.into_iter().map(|r| (beside.source.clone(), r)).collect();
    out.named(Block::Beside, "BESIDE", &rows);
}

// ------------------------------------------------------------------------------------------------------------------ the cut

/// How short a long line may be cut.
const SHORTEST: usize = 100;

/// The blocks of the task's part that may be left out whole, the first to go first. The head, the notices, DESCRIPTION, WRITE and UNDER IT are never left out.
const MAY_GO: [Block; 5] = [Block::OwnDocuments, Block::Meets, Block::Waits, Block::Check, Block::Leave];

/// The characters of the text these lines make, the `size` line with them.
fn length(lines: &[Line]) -> usize {
    text_of(lines, &Plain).chars().count()
}

/// One line in place of the lines that `gone` picks, where the first of them was.
fn leave_out(lines: &[Line], gone: impl Fn(&Line) -> bool, label: &str, command: &str) -> Option<Vec<Line>> {
    let at = lines.iter().position(&gone)?;
    let block = lines[at].block;
    let line = Line::new(
        block,
        Origin::commands(),
        vec![(Tone::Plain, format!(" {label:<11} left out: {command}"))],
    );
    let mut out: Vec<Line> = lines.iter().filter(|l| !gone(l)).cloned().collect();
    out.insert(at, line);
    Some(out)
}

/// The brief in at most `most` characters, for a hook, whose program cuts what it says at its own limit. Under the limit it is the text of [`print`], letter for letter.
/// Over it, whole parts are left out, each with one line and its command: BESIDE, then what is from above, then CONTEXT, then PATH. Then of the task's own part its
/// documents, what it meets, what it waits for, its check and what it leaves. What is left is cut inside, with a line that says so.
///
/// It has no caller yet but its tests: the hook (L1, commit 8) is the first.
pub fn cut(brief: &Brief, most: usize) -> String {
    let mut lines = ordered(brief);
    if length(&lines) <= most {
        return print(brief, &Plain);
    }
    let id = &brief.head.id;
    let show = format!("vnoc task show {id}");

    let parent = brief.path.last().map_or(id, |p| &p.id);
    let top = brief.path.first().map_or(id, |p| &p.id);
    let parts = [
        (Seven::Beside, "BESIDE", format!("vnoc task outline {parent}")),
        (Seven::Above, "FROM ABOVE", show.clone()),
        (Seven::Context, "CONTEXT", show.clone()),
        (Seven::Path, "PATH", format!("vnoc task path {id} --to {top}")),
    ];
    for (part, label, command) in &parts {
        if let Some(shorter) = leave_out(&lines, |l| l.block.part() == *part, label, command) {
            lines = shorter;
            if length(&lines) <= most {
                return text_of(&lines, &Plain);
            }
        }
    }

    for block in MAY_GO {
        let (label, command) = match block {
            Block::OwnDocuments => ("DOCUMENTS", format!("{show} --docs")),
            Block::Meets => ("MEETS", show.clone()),
            Block::Waits => ("WAITS FOR", show.clone()),
            Block::Check => ("CHECK", show.clone()),
            _ => ("LEAVE", show.clone()),
        };
        if let Some(shorter) = leave_out(&lines, |l| l.block == block, label, &command)
            && length(&shorter) < length(&lines)
        {
            lines = shorter;
            if length(&lines) <= most {
                return text_of(&lines, &Plain);
            }
        }
    }

    cut_inside(lines, most, &show)
}

/// The line that says a block was cut inside.
fn marker(block: Block, show: &str) -> Line {
    Line::new(
        block,
        Origin::commands(),
        vec![(Tone::Plain, format!("{}… cut: {show}", " ".repeat(13)))],
    )
}

/// Put the block's marker after its last line, once.
fn mark(lines: &mut Vec<Line>, block: Block, show: &str) {
    let marker = marker(block, show);
    if lines.iter().any(|l| l.block == block && l.text == marker.text) {
        return;
    }
    if let Some(last) = lines.iter().rposition(|l| l.block == block) {
        lines.insert(last + 1, marker);
    }
}

/// What never goes whole is made shorter: the long lines first, then the last lines of the biggest block, and at the very end the text itself. Characters are counted,
/// and no cut falls inside one.
fn cut_inside(mut lines: Vec<Line>, most: usize, show: &str) -> String {
    // long lines, the longest first, each only as short as it must be
    loop {
        let over = length(&lines).saturating_sub(most);
        if over == 0 {
            return text_of(&lines, &Plain);
        }
        let longest = lines
            .iter()
            .enumerate()
            .filter(|(_, l)| l.chars > SHORTEST + 1)
            .max_by_key(|(_, l)| l.chars);
        let Some((at, line)) = longest else {
            break;
        };
        let block = line.block;
        // room for the marker and the `…`
        let keep = (line.chars - 1)
            .saturating_sub(over + marker(block, show).chars + 1)
            .max(SHORTEST - 1);
        let short = format!("{}…", line.text.chars().take(keep).collect::<String>().trim_end());
        lines[at] = Line::new(block, line.source.clone(), vec![(Tone::Plain, short)]);
        mark(&mut lines, block, show);
    }

    // then whole lines, from the end of the block that is biggest; a block keeps its first line, which has its name
    while length(&lines) > most {
        let first = |block: Block| lines.iter().position(|l| l.block == block);
        let droppable: Vec<usize> = (0..lines.len())
            .filter(|&i| first(lines[i].block) != Some(i) && lines[i].text != marker(lines[i].block, show).text)
            .collect();
        let size = |block: Block| lines.iter().filter(|l| l.block == block).map(|l| l.chars).sum::<usize>();
        let Some(&at) = droppable.iter().max_by_key(|&&i| (size(lines[i].block), i)) else {
            break;
        };
        let block = lines[at].block;
        lines.remove(at);
        mark(&mut lines, block, show);
    }

    text_of(&lines, &Plain).chars().take(most).collect()
}

// ------------------------------------------------------------------------------------------------------------------ the sizes, by source

/// `show <id> --size`: each part by source, and what is named and not printed (`loop/4-measure/1-the-ledger.md` §1).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Sizes {
    pub id: String,
    pub size: usize,
    pub parts: Vec<PartSizes>,
    pub if_opened: Vec<IfOpened>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PartSizes {
    pub part: Seven,
    pub size: usize,
    pub sources: Vec<SourceSize>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SourceSize {
    #[serde(flatten)]
    pub source: Origin,
    pub chars: usize,
    pub size: usize,
}

/// A document the brief names and does not print.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct IfOpened {
    pub name: String,
    /// none when it is not there
    pub size: Option<usize>,
}

pub fn sizes(brief: &Brief) -> Sizes {
    let parts = brief
        .parts
        .iter()
        .map(|p| {
            let mut sources: Vec<SourceSize> = Vec::new();
            for line in &p.lines {
                match sources.iter_mut().find(|s| s.source == line.source) {
                    Some(s) => s.chars += line.chars,
                    None => sources.push(SourceSize {
                        source: line.source.clone(),
                        chars: line.chars,
                        size: 0,
                    }),
                }
            }
            for s in &mut sources {
                s.size = tokens(s.chars);
            }
            PartSizes {
                part: p.part,
                size: p.size,
                sources,
            }
        })
        .collect();
    let docs = &brief.documents;
    let named = docs
        .files
        .iter()
        .filter(|f| f.collapsed || f.missing)
        .map(|f| (f.file.clone(), f.chars))
        .chain(docs.links.iter().filter(|l| l.kind != "url").map(|l| (l.at.clone(), l.chars)));
    let mut if_opened: Vec<IfOpened> = Vec::new();
    for (name, chars) in named {
        if !if_opened.iter().any(|o| o.name == name) {
            if_opened.push(IfOpened {
                name,
                size: chars.map(tokens),
            });
        }
    }
    Sizes {
        id: brief.head.id.clone(),
        size: brief.size,
        parts,
        if_opened,
    }
}

/// The text of `show --size`.
pub fn print_sizes(brief: &Brief, style: &dyn Style) -> String {
    let sizes = sizes(brief);
    let h = &brief.head;
    let name = h.number.clone().unwrap_or_else(|| h.label.clone());
    let left = format!(" {name} {} {}", h.glyph, h.title);
    let pad = 37usize.saturating_sub(left.chars().count()).max(2);
    let mut out = format!(
        "{}{}{} tokens (est.)\n",
        style.paint(Tone::Strong, &left),
        " ".repeat(pad),
        thousands(sizes.size)
    );
    for part in &sizes.parts {
        let mut rows: Vec<String> = Vec::new();
        for s in &part.sources {
            if s.source.kind == OriginKind::Commands {
                continue;
            }
            let item = match (s.source.kind, &s.source.of) {
                (OriginKind::Kind, _) => format!("{} {} (kind)", s.source.name, thousands(s.size)),
                (_, Some(of)) => format!("{} {} ({of})", s.source.name, thousands(s.size)),
                _ => format!("{} {}", s.source.name, thousands(s.size)),
            };
            join(&mut rows, item);
        }
        let head = format!("   {:<11}{:>7}", part.part.word(), thousands(part.size));
        for (i, row) in rows.iter().enumerate() {
            let head = if i == 0 { head.clone() } else { " ".repeat(head.chars().count()) };
            out.push_str(&format!("{head}      {row}\n"));
        }
        if rows.is_empty() {
            out.push_str(&format!("{head}\n"));
        }
    }
    if !sizes.if_opened.is_empty() {
        let mut rows: Vec<String> = Vec::new();
        for o in &sizes.if_opened {
            join(
                &mut rows,
                match o.size {
                    Some(size) => format!("{} +{} (named, not printed)", o.name, thousands(size)),
                    None => format!("{} not there", o.name),
                },
            );
        }
        for (i, row) in rows.iter().enumerate() {
            let head = if i == 0 { " if opened   " } else { "             " };
            out.push_str(&format!("{head}{row}\n"));
        }
    }
    out
}

/// Add an item to the last row, joined by `·`, or start a row when it would be too long.
fn join(rows: &mut Vec<String>, item: String) {
    match rows.last_mut() {
        Some(row) if row.chars().count() + 3 + item.chars().count() <= 76 => {
            *row += " · ";
            *row += &item;
        }
        _ => rows.push(item),
    }
}
