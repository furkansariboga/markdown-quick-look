//! Makes the HTML safe. Everything that comes from the file goes through
//! ammonia. Then this module puts in the parts that this program made itself
//! (code, math, diagrams), and rewrites links and pictures.

use crate::escape;
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasher, Hasher, RandomState};

pub const PICTURE: &str = "mdql://page/image/";
pub const LINK: &str = "mdql://page/link/";

/// Pieces of finished HTML, and the marks that stand for them in the text.
/// The mark has a random number, so that a file cannot contain it.
pub struct Trusted {
    secret: String,
    pieces: Vec<String>,
}

impl Default for Trusted {
    fn default() -> Self {
        Self::new()
    }
}

impl Trusted {
    pub fn new() -> Self {
        let random = || RandomState::new().build_hasher().finish();
        Self { secret: format!("\u{e000}{:016x}{:016x}-", random(), random()), pieces: Vec::new() }
    }

    pub fn add(&mut self, html: String) -> String {
        self.pieces.push(html);
        format!("{}{}\u{e001}", self.secret, self.pieces.len() - 1)
    }
}

/// What the page refers to by number.
#[derive(Default)]
pub struct References {
    /// Address and alternative text.
    pub images: Vec<(String, String)>,
    pub links: Vec<String>,
}

pub fn clean(html: &str) -> String {
    let mut cleaner = ammonia::Builder::default();
    cleaner
        .add_tags(["input", "section"])
        .add_tag_attributes("input", ["type", "checked"])
        .add_tag_attributes("img", ["align"])
        .add_tag_attributes("ol", ["start", "type", "reversed"])
        .add_tag_attributes("li", ["value"])
        .add_tag_attributes("a", ["name"])
        .add_tag_attributes("details", ["open"])
        .add_generic_attributes(["id", "class", "align", "dir"])
        .add_clean_content_tags(["iframe", "noscript", "template", "svg", "math", "title", "textarea", "select"])
        .rm_tags(["map", "area"])
        .url_schemes(HashSet::from(["http", "https", "mailto", "data"]))
        .link_rel(None);
    cleaner.clean(html).to_string()
}

/// Whether the parser behind `clean` would take seconds: its time grows with
/// the depth at every tag, and with the square of the escapes in one text.
pub fn too_costly(html: &str) -> bool {
    const MAX_COST: usize = 40_000_000;
    const MAX_ESCAPES: usize = 250_000;
    // Without an effect on the depth, or closed by the next one of their kind.
    const FLAT: &[&str] = &["a", "area", "br", "col", "dd", "dt", "embed", "hr", "img", "input", "li", "link", "meta", "option", "p", "param", "source", "td", "th", "tr", "track", "wbr"];
    let mut open: HashMap<String, usize> = HashMap::new();
    let (mut depth, mut cost) = (0, 0);
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        if at > MAX_ESCAPES && rest[..at].bytes().filter(|b| *b == b'&').count() > MAX_ESCAPES {
            return true;
        }
        rest = &rest[at + 1..];
        if rest.starts_with("!--") {
            rest = rest.find("-->").map_or("", |end| &rest[end..]);
            continue;
        }
        let closing = rest.starts_with('/');
        let name = &rest[usize::from(closing)..];
        let name = &name[..name.find(|c: char| c.is_ascii_whitespace() || matches!(c, '/' | '>')).unwrap_or(name.len())];
        if !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
            continue;
        }
        rest = after_attributes(&rest[usize::from(closing) + name.len()..]);
        let name = name.to_ascii_lowercase();
        if !FLAT.contains(&name.as_str()) {
            let count = open.entry(name).or_default();
            if !closing {
                *count += 1;
                depth += 1;
            } else if *count > 0 {
                *count -= 1;
                depth -= 1;
            }
        }
        cost += depth;
        if cost > MAX_COST {
            return true;
        }
    }
    rest.len() > MAX_ESCAPES && rest.bytes().filter(|b| *b == b'&').count() > MAX_ESCAPES
}

/// What follows a tag. A value in quotes may contain `>`.
fn after_attributes(text: &str) -> &str {
    let (mut quote, mut before) = (None, b' ');
    for (i, b) in text.bytes().enumerate() {
        match quote {
            Some(open) if b == open => quote = None,
            Some(_) => {}
            None if b == b'>' => return &text[i + 1..],
            None if matches!(b, b'"' | b'\'') && before == b'=' => quote = Some(b),
            None => {}
        }
        if !b.is_ascii_whitespace() {
            before = b;
        }
    }
    ""
}

/// Goes through the output of `clean`, where every attribute is in double
/// quotes and every `<` in the text is escaped.
pub fn finish(html: &str, trusted: &Trusted, references: &mut References) -> String {
    let mut out = String::with_capacity(html.len() * 2);
    let mut rest = html;
    while let Some(at) = rest.find(['<', '\u{e000}']) {
        out += &rest[..at];
        rest = &rest[at..];
        if let Some(after) = rest.strip_prefix(trusted.secret.as_str()) {
            let end = after.find('\u{e001}').unwrap_or(0);
            if let Some(piece) = after[..end].parse::<usize>().ok().and_then(|n| trusted.pieces.get(n)) {
                out += piece;
            }
            rest = &after[end..];
            rest = rest.strip_prefix('\u{e001}').unwrap_or(rest);
        } else if rest.starts_with('<') {
            let end = tag_end(rest);
            tag(&rest[..end], trusted, references, &mut out);
            rest = &rest[end..];
        } else {
            out.push('\u{fffd}');
            rest = &rest['\u{e000}'.len_utf8()..];
        }
    }
    out + rest
}

fn tag_end(text: &str) -> usize {
    let mut quoted = false;
    for (i, b) in text.bytes().enumerate() {
        match b {
            b'"' => quoted = !quoted,
            b'>' if !quoted => return i + 1,
            _ => {}
        }
    }
    text.len()
}

fn tag(source: &str, trusted: &Trusted, references: &mut References, out: &mut String) {
    let name = source[1..].split([' ', '>', '/']).next().unwrap_or("");
    match name {
        "img" => picture(&attributes(source), references, out),
        "a" => link(&attributes(source), references, out),
        // Never a field to type in.
        "input" => {
            let checked = attributes(source).iter().any(|(k, _)| k == "checked");
            *out += if checked { "<input type=\"checkbox\" checked disabled>" } else { "<input type=\"checkbox\" disabled>" };
        }
        // A mark inside of a tag is not in the text. It must not become HTML there.
        _ if source.contains(trusted.secret.as_str()) => *out += &source.replace(trusted.secret.as_str(), ""),
        _ => *out += source,
    }
}

/// The attributes, with their values still escaped.
fn attributes(tag: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut rest = tag.find(' ').map_or("", |at| &tag[at..]);
    while let Some((name, after)) = rest.split_once("=\"") {
        let Some((value, next)) = after.split_once('"') else { break };
        found.push((name.trim().to_ascii_lowercase(), value.to_string()));
        rest = next;
    }
    found
}

fn value<'a>(attributes: &'a [(String, String)], name: &str) -> &'a str {
    attributes.iter().find(|(k, _)| k == name).map_or("", |(_, v)| v)
}

/// Copies attributes that only change the look.
fn keep(attributes: &[(String, String)], names: &[&str], out: &mut String) {
    for (name, value) in attributes {
        if names.contains(&name.as_str()) && !value.contains('\u{e000}') {
            *out += &format!(" {name}=\"{value}\"");
        }
    }
}

fn picture(found: &[(String, String)], references: &mut References, out: &mut String) {
    let source = unescape(value(found, "src"));
    let source = source.trim();
    let alt = value(found, "alt").split('\u{e000}').next().unwrap_or("");
    let address = if scheme(source) == Some("data") {
        data_picture(source).then(|| escape(source))
    } else if scheme(source).is_some() || source.starts_with("//") || source.starts_with("\\") || source.is_empty() {
        None
    } else {
        references.images.push((source.to_string(), unescape(alt)));
        Some(format!("{PICTURE}{}", references.images.len() - 1))
    };
    let Some(address) = address else {
        let text = if alt.trim().is_empty() { "image" } else { alt };
        *out += &format!("<span class=\"remote\" title=\"Not loaded: {}\">{text}</span>", escape(&shorten(source)));
        return;
    };
    *out += &format!("<img src=\"{address}\" alt=\"{alt}\"");
    keep(found, &["width", "height", "align", "title", "id"], out);
    out.push('>');
}

fn data_picture(source: &str) -> bool {
    let start = source.get(..32.min(source.len())).unwrap_or("").to_ascii_lowercase();
    ["png", "jpeg", "jpg", "gif", "webp", "svg+xml", "bmp", "avif"]
        .iter()
        .any(|kind| start.strip_prefix("data:image/").and_then(|s| s.strip_prefix(kind)).is_some_and(|s| s.starts_with([';', ','])))
}

fn link(found: &[(String, String)], references: &mut References, out: &mut String) {
    let target = unescape(value(found, "href"));
    let target = target.trim();
    *out += "<a";
    // Older documents mark places with <a name>.
    if value(found, "id").is_empty() && !value(found, "name").contains('\u{e000}') && !value(found, "name").is_empty() {
        *out += &format!(" id=\"{}\"", value(found, "name"));
    }
    keep(found, &["id", "class", "aria-label", "align"], out);
    if target.starts_with('#') {
        *out += &format!(" href=\"{}\"", escape(target));
        keep(found, &["title"], out);
    } else if matches!(scheme(target), Some("http" | "https" | "mailto")) {
        // The page does not get the address, so that nothing can look it up.
        references.links.push(target.to_string());
        *out += &format!(" href=\"{LINK}{}\" title=\"{}\"", references.links.len() - 1, escape(&shorten(target)));
    } else if !target.is_empty() {
        *out += &format!(" title=\"{}\"", escape(&shorten(target)));
    }
    out.push('>');
}

fn scheme(address: &str) -> Option<&'static str> {
    let (name, _) = address.split_once(':')?;
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b"+-.".contains(&b)) {
        return None;
    }
    Some(["http", "https", "mailto", "data"].into_iter().find(|known| name.eq_ignore_ascii_case(known)).unwrap_or("other"))
}

fn shorten(text: &str) -> String {
    if text.chars().count() > 300 { text.chars().take(299).chain(['…']).collect() } else { text.to_string() }
}

fn unescape(text: &str) -> String {
    text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&nbsp;", "\u{a0}").replace("&amp;", "&")
}
