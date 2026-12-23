//! Every feature of the format, and the encodings.

use markdown_core::{outline, render, Place};

fn page(text: &str) -> String {
    main_part(&render(text.as_bytes(), Place::default()).html)
}

fn main_part(html: &str) -> String {
    let start = html.find("<main>").unwrap() + 6;
    html[start..html.rfind("</main>").unwrap()].to_string()
}

#[track_caller]
fn has(text: &str, parts: &[&str]) {
    let html = page(text);
    for part in parts {
        assert!(html.contains(part), "no {part}\nin {html}");
    }
}

#[test]
fn text() {
    has("**a** *b* ~~c~~ `d` <https://x.org> www.x.org :tada:", &["<strong>a</strong>", "<em>b</em>", "<del>c</del>", "<code>d</code>", "title=\"https://x.org\"", "title=\"http://www.x.org\"", "🎉"]);
    has("Setext\n===\n\na  \nb\n\n---", &["<h1 id=\"setext\">Setext<a", "<br", "<hr"]);
    has("> quote\n\n3. x\n4. y", &["<blockquote>", "<ol start=\"3\">"]);
}

#[test]
fn headings_can_be_linked_to() {
    has("## Çok güzel, değil mi?\n\n[x](#çok-güzel-değil-mi)", &["id=\"çok-güzel-değil-mi\"", "<a href=\"#%C3%A7ok-g%C3%BCzel-de%C4%9Fil-mi\">x</a>"]);
}

#[test]
fn tables() {
    has("| a | b |\n|:-:|--:|\n| 1 | 2 \\| 3 |", &["<table>", "<th align=\"center\">a</th>", "<td align=\"right\">2 | 3</td>"]);
}

#[test]
fn tasks() {
    has("- [x] a\n- [ ] b", &["<li class=\"task-list-item\"><input type=\"checkbox\" checked disabled> a", "<input type=\"checkbox\" disabled> b"]);
}

#[test]
fn footnotes() {
    has("a[^n]\n\n[^n]: note", &["href=\"#fn-n\"", "id=\"fn-n\"", "href=\"#fnref-n\"", "id=\"fnref-n\""]);
}

#[test]
fn alerts() {
    for kind in ["note", "tip", "important", "warning", "caution"] {
        has(&format!("> [!{}]\n> text", kind.to_uppercase()), &[&format!("markdown-alert-{kind}"), "markdown-alert-title"]);
    }
}

#[test]
fn code() {
    has("```rust\nfn main() { let s = \"<b>\"; } // x\n```", &["data-language=\"rust\"", "<i class=\"k\">fn</i>", "<i class=\"f\">main</i>", "<i class=\"s\">&quot;&lt;b&gt;&quot;</i>", "<i class=\"c\">// x</i>"]);
    has("```yaml\na:\n  b: 1\n```", &["<i class=\"p\">a</i>", "<i class=\"p\">b</i>", "<i class=\"n\">1</i>"]);
    has("```nothing\n<b>\n```\n\n    indented", &["&lt;b&gt;", "indented"]);
}

/// The colors must not change the code.
#[test]
fn highlighting_keeps_the_text() {
    let sources = [include_str!("../src/highlight.rs"), include_str!("../src/style.css"), include_str!("../../tests/samples/more.md"), "'", "\"", "\\", "$", "${", "<", "<a", "&", "#", "@", "'\\", "\"\\", "ğ'ü\"ş", "-- [", "key:", "- ", "=", "[["];
    for name in "rust c cpp objc csharp java kotlin swift go js python ruby php perl lua r julia bash powershell batch sql dart scala haskell ocaml elixir erlang clojure zig matlab dockerfile make cmake hcl graphql proto solidity verilog vhdl fortran asm vim nginx typst json yaml toml ini html css scss diff latex".split(' ') {
        for source in sources {
            let html = markdown_core::highlight::highlight(name, source);
            let mut text = String::new();
            let mut rest = html.as_str();
            while let Some(at) = rest.find('<') {
                text += &rest[..at];
                rest = &rest[at + rest[at..].find('>').unwrap() + 1..];
            }
            text += rest;
            let text = text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&amp;", "&");
            assert_eq!(text, source, "{name}");
        }
    }
}

#[test]
fn math() {
    has("$x^2$ and\n\n$$\\frac{1}{2}$$", &["<math", "<msup>", "<mfrac>", "class=\"math\""]);
    has("```math\n\\sqrt{2}\n```", &["<msqrt>"]);
    has("It costs $5 and $10.", &["$5 and $10"]);
    has("$\\frac{$", &["badmath"]);
}

#[test]
fn diagrams() {
    has("```mermaid\nflowchart LR\n  A --> B\n```", &["class=\"diagram\"", "prefers-color-scheme: dark", "data:image/svg+xml,"]);
    has("```mermaid\nthis is no diagram\n```", &["data-language=\"mermaid\"", "this is no diagram"]);
}

#[test]
fn front_matter() {
    has("---\ntitle: \"A & B\"\ntags:\n  - x\n  - y\nnested:\n  a: 1\n---\n\n# T", &["class=\"front\"", "<th>title</th><td>A &amp; B</td>", "<span class=\"tag\">y</span>", "a: 1", "<h1 id=\"t\">T<a"]);
    has("---\n- just a list\n---\ntext", &["just a list", "text"]);
}

#[test]
fn html() {
    has("<details><summary>s</summary>\n\n**b**\n\n</details>\n\nH<sub>2</sub>O <kbd>K</kbd>", &["<details>", "<summary>s</summary>", "<strong>b</strong>", "</details>", "<sub>2</sub>", "<kbd>K</kbd>"]);
    has("<p align=\"center\"><img src=\"a.png\" width=\"40\"></p>", &["align=\"center\"", "src=\"mdql://page/image/0\"", "width=\"40\""]);
}

#[test]
fn encodings() {
    let text = "# Başlık: ğüşıöç İĞ\n\nIşık, çiçek ve gökyüzü. Bugün hava çok güzel değil mi?\n";
    let expect = |bytes: Vec<u8>, name: &str| {
        let html = render(&bytes, Place::default()).html;
        assert!(html.contains("Başlık: ğüşıöç İĞ"), "{name}: {}", main_part(&html));
    };
    expect(text.into(), "UTF-8");
    expect([b"\xef\xbb\xbf", text.as_bytes()].concat(), "UTF-8 with a mark");
    let units = |swap: bool| text.encode_utf16().flat_map(move |u| if swap { u.to_be_bytes() } else { u.to_le_bytes() }).collect::<Vec<u8>>();
    expect([&[0xff, 0xfe][..], &units(false)].concat(), "UTF-16 LE");
    expect([&[0xfe, 0xff][..], &units(true)].concat(), "UTF-16 BE");
    expect(units(false), "UTF-16 LE without a mark");
    expect(units(true), "UTF-16 BE without a mark");
    expect(encoding_rs::WINDOWS_1254.encode(text).0.into_owned(), "Windows-1254");
    let mut damaged = text.as_bytes().to_vec();
    damaged.push(0xff);
    expect(damaged, "UTF-8 with a damaged byte");
}

#[test]
fn outlines() {
    let lines = outline(b"# T\n\ntext\n\n- a\n- [x] b\n- [ ] c\n\n> q\n\n```\ncode\n```\n\n|h|i|\n|-|-|\n|1|2|\n");
    assert_eq!(lines, "1T\nptext\nla\nxb\noc\nqq\nccode\nth\u{1f}i\nt1\u{1f}2\n");
    assert_eq!(outline(b""), "");
}
