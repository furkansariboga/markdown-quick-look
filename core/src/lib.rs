//! Turns Markdown into one safe HTML page. See `include/markdown_core.h`.

mod decode;
mod diagram;
mod ffi;
mod frontmatter;
pub mod highlight;
pub mod images;
pub mod render;
pub mod sanitize;
mod tags;

pub use images::Place;
pub use render::{outline, render, Page};

pub(crate) fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + text.len() / 8);
    for c in text.chars() {
        match c {
            '&' => out += "&amp;",
            '<' => out += "&lt;",
            '>' => out += "&gt;",
            '"' => out += "&quot;",
            _ => out.push(c),
        }
    }
    out
}
