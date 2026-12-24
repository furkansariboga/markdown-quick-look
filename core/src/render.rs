//! Markdown to a page.

use crate::images::Place;
use crate::sanitize::{clean, finish, References, Trusted};
use crate::{decode, diagram, escape, frontmatter, highlight};
use comrak::nodes::{AstNode, NodeValue};
use comrak::{Arena, Options};
use math_core::{LatexToMathML, MathCoreConfig, MathDisplay};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// More text than this makes the web view slow. The rest is left out.
pub const MAX_TEXT: usize = 2_000_000;
/// Colors make the page several times larger.
const MAX_COLORED: usize = 600_000;
const MAX_MATH: usize = 400_000;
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

fn options() -> Options<'static> {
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
    e.front_matter_delimiter = Some("---".into());
    options.parse.relaxed_tasklist_matching = true;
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
        text.truncate(text[..end].rfind('\n').unwrap_or(end));
    }
    let (sender, receiver) = mpsc::channel();
    let source = text.clone();
    let worker = std::thread::Builder::new().stack_size(STACK).spawn(move || {
        let _ = sender.send(catch_unwind(AssertUnwindSafe(|| body(&source))).ok());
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

fn body(text: &str) -> (String, References) {
    let arena = Arena::new();
    let options = options();
    let root = comrak::parse_document(&arena, text, &options);
    let mut trusted = Trusted::new();
    Pieces::new(&mut trusted).replace(root);
    let mut html = String::new();
    let _ = comrak::format_html(root, &options, &mut html);
    let mut references = References::default();
    let html = finish(&clean(&html), &trusted, &mut references);
    (html, references)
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
        for node in root.descendants() {
            let mut data = node.data_mut();
            let new = match &data.value {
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
        let language = info.split([' ', ',', '{', '\t']).next().unwrap_or("");
        if language.eq_ignore_ascii_case("math") {
            return format!("<p>{}</p>", self.math(code, true));
        }
        if language.eq_ignore_ascii_case("mermaid") {
            let left = self.diagrams_until.saturating_duration_since(Instant::now());
            if let Some(picture) = (!left.is_zero()).then(|| diagram::render(code, left)).flatten() {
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
        let converter = self.math.as_ref().filter(|_| source.len() <= self.math_left);
        self.math_left = self.math_left.saturating_sub(source.len());
        let done = converter.and_then(|c| catch_unwind(AssertUnwindSafe(|| c.convert_with_local_state(source.trim(), display).ok())).ok().flatten());
        match done {
            Some(result) if block => format!("<span class=\"math\">{}</span>", result.mathml),
            Some(result) => result.mathml,
            None => format!("<code class=\"badmath\">{}</code>", escape(source.trim())),
        }
    }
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
    let root = comrak::parse_document(&arena, text, &options());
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
