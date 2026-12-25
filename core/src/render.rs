//! Markdown to a page.

use crate::images::Place;
use crate::sanitize::{clean, finish, too_costly, References, Trusted};
use crate::tags::RawTags;
use crate::{decode, diagram, escape, frontmatter, highlight};
use comrak::nodes::{AstNode, NodeValue};
use comrak::{Arena, Options};
use math_core::{LatexToMathML, MathCoreConfig, MathDisplay};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// More text than this makes the web view slow. The rest is left out.
pub const MAX_TEXT: usize = 1_000_000;
/// Colors make the page several times larger.
const MAX_COLORED: usize = 600_000;
const MAX_MATH: usize = 400_000;
/// The math library recurses, and a stack overflow cannot be caught.
const MAX_FORMULA: usize = 20_000;
/// The library reads the rest of a formula twice at every bracket that is not
/// closed, so the time doubles with each of them.
const MAX_UNCLOSED: usize = 12;
const TIME_FOR_DIAGRAMS: Duration = Duration::from_millis(2500);
const TIME: Duration = Duration::from_secs(5);
/// Deep nesting makes parsers recurse.
const STACK: usize = 256 << 20;

const HEAD: &str = concat!(
    "<!DOCTYPE html><html><head><meta charset=\"utf-8\">",
    "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src mdql: data:; style-src 'unsafe-inline'; form-action 'none'; base-uri 'none'\">",
    "<meta http-equiv=\"x-dns-prefetch-control\" content=\"off\"><meta name=\"referrer\" content=\"no-referrer\">",
    "<meta name=\"viewport\" content=\"width=device-width\"><style>",
    include_str!("style.css"),
    "</style></head><body><main>"
);
const TAIL: &str = "</main></body></html>";

pub struct Page {
    pub html: String,
    pub references: References,
    pub place: Place,
}

fn options(front_matter: bool) -> Options<'static> {
    let mut options = Options::default();
    let e = &mut options.extension;
    e.strikethrough = true;
    e.table = true;
    e.autolink = true;
    e.tasklist = true;
    e.footnotes = true;
    e.alerts = true;
    e.math_dollars = true;
    e.math_code = true;
    e.shortcodes = true;
    e.cjk_friendly_emphasis = true;
    e.header_id_prefix = Some(String::new());
    e.front_matter_delimiter = front_matter.then(|| "---".into());
    // `clean` makes it safe.
    options.render.r#unsafe = true;
    options.render.tasklist_classes = true;
    options
}

/// Never fails: in the worst case the page shows the plain text.
pub fn render(bytes: &[u8], place: Place) -> Page {
    let cut = bytes.len() > MAX_TEXT * 2;
    let mut text = decode::decode(&bytes[..bytes.len().min(MAX_TEXT * 2)], cut);
    let shortened = cut || text.len() > MAX_TEXT;
    if shortened {
        let mut end = text.len().min(MAX_TEXT);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        // At the end of a line, unless that would drop a very long line.
        text.truncate(text[..end].rfind('\n').filter(|at| end - at < 4000).unwrap_or(end));
    }
    let (sender, receiver) = mpsc::channel();
    let source = text.clone();
    let worker = std::thread::Builder::new().stack_size(STACK).spawn(move || {
        let _ = sender.send(catch_unwind(AssertUnwindSafe(|| body(&source))).ok().flatten());
    });
    let done = worker.ok().and_then(|_| receiver.recv_timeout(TIME).ok()).flatten();
    let (body, references) = done.unwrap_or_else(|| {
        let note = "<p class=\"note\">This file could not be laid out. Here is its text.</p>";
        (format!("{note}<pre class=\"plain\">{}</pre>", escape(&text)), References::default())
    });
    let note = if shortened { "<p class=\"note\">This file is very large. The preview ends here.</p>" } else { "" };
    let body = if text.trim().is_empty() { "<p class=\"empty\">This file is empty.</p>" } else { &body };
    Page { html: [HEAD, body, note, TAIL].concat(), references, place }
}

/// None if the page would take far too long. A thread cannot be stopped from
/// outside, so this has to be known before the slow part starts.
fn body(text: &str) -> Option<(String, References)> {
    let arena = Arena::new();
    let options = options(frontmatter::is_there(text));
    let root = comrak::parse_document(&arena, text, &options);
    let mut trusted = Trusted::new();
    Pieces::new(&mut trusted).replace(root);
    let mut html = String::new();
    let _ = comrak::format_html(root, &options, &mut html);
    if too_costly(&html) {
        return None;
    }
    let mut references = References::default();
    let html = finish(&clean(&html), &trusted, &mut references);
    Some((html, references))
}

/// Replaces the parts of the document that comrak does not draw itself.
struct Pieces<'t> {
    trusted: &'t mut Trusted,
    math: Option<LatexToMathML>,
    math_left: usize,
    color_left: usize,
    diagrams_until: Instant,
}

impl<'t> Pieces<'t> {
    fn new(trusted: &'t mut Trusted) -> Self {
        let config = MathCoreConfig { ignore_unknown_commands: true, ..Default::default() };
        Self {
            trusted,
            math: LatexToMathML::new(config, vec![]).ok(),
            math_left: MAX_MATH,
            color_left: MAX_COLORED,
            diagrams_until: Instant::now() + TIME_FOR_DIAGRAMS,
        }
    }

    fn replace<'a>(&mut self, root: &'a AstNode<'a>) {
        let mut raw = RawTags::new(root);
        for node in root.descendants() {
            if let Some(text) = not_math(node) {
                node.data_mut().value = NodeValue::Text(text.into());
                continue;
            }
            let mut data = node.data_mut();
            let new = match &data.value {
                NodeValue::HtmlBlock(block) => raw.visible(&block.literal, true).map(|html| NodeValue::HtmlBlock(comrak::nodes::NodeHtmlBlock::new(html))),
                NodeValue::HtmlInline(html) => raw.visible(html, false).map(NodeValue::HtmlInline),
                NodeValue::FrontMatter(source) => {
                    let piece = frontmatter::render(source);
                    Some(NodeValue::HtmlBlock(comrak::nodes::NodeHtmlBlock::new(self.mark(piece))))
                }
                NodeValue::CodeBlock(block) => {
                    let piece = self.code_block(&block.info, &block.literal);
                    Some(NodeValue::HtmlBlock(comrak::nodes::NodeHtmlBlock::new(self.mark(piece))))
                }
                NodeValue::Math(math) => {
                    let piece = self.math(&math.literal, math.display_math);
                    Some(NodeValue::HtmlInline(self.trusted.add(piece)))
                }
                _ => None,
            };
            if let Some(new) = new {
                data.value = new;
            }
        }
    }

    fn mark(&mut self, piece: String) -> String {
        self.trusted.add(piece) + "\n"
    }

    fn code_block(&mut self, info: &str, code: &str) -> String {
        // Also ```{r} and ```{.python .numberLines}.
        let language = info.trim_start_matches(['{', '.']).split([' ', ',', '{', '}', '\t']).next().unwrap_or("");
        if language.eq_ignore_ascii_case("math") {
            return format!("<p>{}</p>", self.math(code, true));
        }
        if language.eq_ignore_ascii_case("mermaid") {
            if let Some(picture) = diagram::render(code, self.diagrams_until) {
                return picture;
            }
        }
        let html = if code.len() <= self.color_left {
            self.color_left -= code.len();
            highlight::highlight(language, code)
        } else {
            escape(code)
        };
        let label = if language.is_empty() { String::new() } else { format!(" data-language=\"{}\"", escape(&language.chars().take(24).collect::<String>())) };
        format!("<div class=\"code\"{label}><pre><code>{html}</code></pre></div>")
    }

    fn math(&mut self, source: &str, block: bool) -> String {
        let display = if block { MathDisplay::Block } else { MathDisplay::Inline };
        let converter = self.math.as_ref().filter(|_| source.len() <= self.math_left.min(MAX_FORMULA) && unclosed(source) <= MAX_UNCLOSED);
        self.math_left = self.math_left.saturating_sub(source.len());
        let done = converter.and_then(|c| catch_unwind(AssertUnwindSafe(|| c.convert_with_local_state(source.trim(), display).ok())).ok().flatten());
        match done {
            Some(result) if block => format!("<span class=\"math\">{}</span>", result.mathml),
            Some(result) => result.mathml,
            None => format!("<code class=\"badmath\">{}</code>", escape(source.trim())),
        }
    }
}

/// The number of opening brackets without a closing one in the same part of the
/// formula. Groups, cells and rows are parts; a bracket cannot reach out of them.
fn unclosed(source: &str) -> usize {
    const OPEN: &str = "([⌈⌊⌜⌞⎰❲⟅⟦⟨⟪⟬⟮⦃⦅⦇⦉⦋⦍⦏⦑⦓⦕⦗⧘⧚⧼";
    const CLOSE: &str = ")]⌉⌋⌝⌟⎱❳⟆⟧⟩⟫⟭⟯⦄⦆⦈⦊⦌⦎⦐⦒⦔⦖⦘⧙⧛⧽";
    const OPEN_NAMES: &[&str] = &["{", "lAngle", "lBrace", "lVert", "lang", "langle", "lbrace", "lbrack", "lceil", "lfloor", "lgroup", "llangle", "llbracket", "llcorner", "lmoustache", "llparenthesis", "lparen", "lvert", "ulcorner", "mathopen"];
    const CLOSE_NAMES: &[&str] = &["}", "rAngle", "rBrace", "rVert", "rang", "rangle", "rbrace", "rbrack", "rceil", "rfloor", "rgroup", "rrangle", "rrbracket", "lrcorner", "rmoustache", "rrparenthesis", "rparen", "rvert", "urcorner", "mathclose"];
    let mut total = 0;
    let mut parts = vec![0usize];
    let mut rest = source;
    // The bracket after \left and the like is not looked for.
    let mut fixed = false;
    while let Some(c) = rest.chars().next() {
        let length = match rest.strip_prefix('\\') {
            Some(name) => 1 + name.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(name.len()).max(name.chars().next().map_or(0, char::len_utf8)),
            None => c.len_utf8(),
        };
        let (token, after) = rest.split_at(length);
        rest = after;
        if c.is_whitespace() {
            continue;
        }
        let name = token.strip_prefix('\\');
        let fixed_now = std::mem::replace(&mut fixed, matches!(name, Some("left" | "right" | "middle")));
        let part = parts.last_mut().expect("never empty");
        let opens = name.map_or(OPEN.contains(c), |n| OPEN_NAMES.contains(&n));
        let closes = name.map_or(CLOSE.contains(c), |n| CLOSE_NAMES.contains(&n));
        if opens && !fixed_now {
            *part += 1;
        } else if closes && !fixed_now {
            *part = part.saturating_sub(1);
        } else if matches!(token, "&" | "\\\\") {
            total += std::mem::take(part);
        } else if token == "{" || matches!(name, Some("left" | "begin")) {
            parts.push(0);
        } else if (token == "}" || matches!(name, Some("right" | "end"))) && parts.len() > 1 {
            total += parts.pop().unwrap_or(0);
        }
    }
    total + parts.iter().sum::<usize>()
}

/// The text of a formula that is none: in `$HOME/$USER`, only the first two
/// dollars and words look like one. But `the $n$th` is a formula.
fn not_math<'a>(node: &'a AstNode<'a>) -> Option<String> {
    let data = node.data();
    let NodeValue::Math(math) = &data.value else { return None };
    let words = math.literal.split(|c: char| !c.is_ascii_alphabetic()).any(|w| w.len() > 2);
    if !math.dollar_math || math.display_math || !words || math.literal.contains(['\\', '^', '_', '{']) {
        return None;
    }
    let touches = |other: Option<&'a AstNode<'a>>, last: bool| {
        other.is_some_and(|n| match &n.data().value {
            NodeValue::Text(t) => if last { t.chars().next_back() } else { t.chars().next() }.is_some_and(|c| c.is_alphanumeric() || c == '_'),
            _ => false,
        })
    };
    (touches(node.previous_sibling(), true) || touches(node.next_sibling(), false)).then(|| format!("${}$", math.literal))
}

/// The start of the document as lines for a small picture: a letter for the
/// kind, and the text. Cells of a table are separated by U+001F.
pub fn outline(bytes: &[u8]) -> String {
    const ENOUGH: usize = 16_000;
    let cut = bytes.len() > ENOUGH;
    let text = decode::decode(&bytes[..bytes.len().min(ENOUGH)], cut);
    let (sender, receiver) = mpsc::channel();
    let source = text.clone();
    let worker = std::thread::Builder::new().stack_size(STACK).spawn(move || {
        let _ = sender.send(catch_unwind(AssertUnwindSafe(|| outline_of(&source))).ok());
    });
    let done = worker.ok().and_then(|_| receiver.recv_timeout(TIME).ok()).flatten();
    done.filter(|o| !o.is_empty()).unwrap_or_else(|| text.lines().take(60).map(|l| format!("p{l}\n")).collect())
}

fn outline_of(text: &str) -> String {
    let arena = Arena::new();
    let root = comrak::parse_document(&arena, text, &options(frontmatter::is_there(text)));
    let mut out = String::new();
    let mut lines = 0;
    let mut add = |kind: char, text: &str| {
        let text = text.split_whitespace().take(120).collect::<Vec<_>>().join(" ");
        if !text.is_empty() && lines < 70 {
            lines += 1;
            out.push(kind);
            out.push_str(&text);
            out.push('\n');
        }
    };
    for node in root.descendants() {
        match &node.data().value {
            NodeValue::Heading(h) => add((b'0' + h.level.min(4)) as char, &node.collect_text()),
            NodeValue::CodeBlock(block) => block.literal.lines().take(20).for_each(|l| add('c', l)),
            NodeValue::TableRow(_) => add('t', &node.children().map(|c| c.collect_text().split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\u{1f}")),
            NodeValue::Paragraph => {
                let kind = node.parent().map_or('p', |parent| match &parent.data().value {
                    NodeValue::Item(_) => 'l',
                    NodeValue::TaskItem(task) => if task.symbol.is_some() { 'x' } else { 'o' },
                    NodeValue::BlockQuote | NodeValue::Alert(_) => 'q',
                    _ => 'p',
                });
                add(kind, &node.collect_text());
            }
            _ => {}
        }
    }
    out
}
