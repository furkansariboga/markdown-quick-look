//! Tags in the text that would hide what follows them.
//!
//! In "add a <title> to the page" the tag is not closed, and an HTML parser
//! takes the rest of the document for its content. Such tags are shown as text.

use comrak::nodes::{AstNode, NodeValue};
use std::collections::HashMap;

/// Always text, as on GitHub.
const TEXT: &[&str] = &["title", "textarea", "xmp", "iframe", "noembed", "noframes", "plaintext"];
/// Text within a line or if not closed; else `clean` removes them and their content.
const CODE: &[&str] = &["script", "style"];
/// Text if not closed.
const HOLDERS: &[&str] = &["noscript", "template", "select", "svg", "math"];

pub struct RawTags {
    /// How many closing tags of a kind are still to come.
    closing: HashMap<&'static str, usize>,
}

impl RawTags {
    pub fn new<'a>(root: &'a AstNode<'a>) -> Self {
        let mut closing = HashMap::new();
        for node in root.descendants() {
            if let NodeValue::HtmlBlock(comrak::nodes::NodeHtmlBlock { literal, .. }) | NodeValue::HtmlInline(literal) = &node.data().value {
                for (_, name, close) in tags(literal) {
                    *closing.entry(name).or_default() += usize::from(close);
                }
            }
        }
        Self { closing }
    }

    /// The HTML with such tags as text, or None if nothing changes. To be
    /// called for every piece of HTML, in order.
    pub fn visible(&mut self, html: &str, block: bool) -> Option<String> {
        let found: Vec<_> = tags(html).collect();
        let mut out = String::new();
        let mut from = 0;
        let last_close: HashMap<&str, usize> = found.iter().filter(|(_, _, close)| *close).map(|(at, name, _)| (*name, *at)).collect();
        let mut open: HashMap<&str, usize> = HashMap::new();
        for (at, name, close) in &found {
            let left = self.closing.entry(name).or_default();
            *left -= usize::from(*close);
            let as_text = if TEXT.contains(name) {
                true
            } else if CODE.contains(name) {
                !block || !(if *close { open.contains_key(name) } else { last_close.get(name).is_some_and(|last| last > at) })
            } else {
                !*close && *left == 0
            };
            if as_text {
                out += &html[from..*at];
                out += "&lt;";
                from = at + 1;
            } else if !close {
                *open.entry(name).or_default() += 1;
            }
        }
        (from > 0).then(|| out + &html[from..])
    }
}

/// Position, name, and whether it is a closing tag.
fn tags(html: &str) -> impl Iterator<Item = (usize, &'static str, bool)> + '_ {
    html.match_indices('<').filter_map(|(at, _)| {
        let rest = &html.as_bytes()[at + 1..];
        let close = rest.first() == Some(&b'/');
        let rest = &rest[usize::from(close)..];
        let length = rest.iter().position(|b| !b.is_ascii_alphabetic()).unwrap_or(rest.len());
        let name = &rest[..length];
        if rest.get(length).is_some_and(|b| !(b.is_ascii_whitespace() || matches!(b, b'/' | b'>'))) {
            return None;
        }
        let known = TEXT.iter().chain(CODE).chain(HOLDERS).find(|known| known.as_bytes().eq_ignore_ascii_case(name))?;
        Some((at, *known, close))
    })
}
