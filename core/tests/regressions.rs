//! Bugs that were found after a release.

use markdown_core::{highlight::highlight, images::picture_type, render, Place};
use std::time::{Duration, Instant};

fn page(text: &str) -> String {
    let html = render(text.as_bytes(), Place::default()).html;
    html[html.find("<main>").unwrap() + 6..html.rfind("</main>").unwrap()].to_string()
}

#[track_caller]
fn has(text: &str, parts: &[&str]) {
    let html = page(text);
    for part in parts {
        assert!(html.contains(part), "no {part}\nin {html}");
    }
}

/// A tag that is only mentioned must not hide the rest of the document.
#[test]
fn mentioned_tags_hide_nothing() {
    for tag in ["title", "textarea", "xmp", "iframe", "noembed", "noframes", "plaintext", "script", "style", "noscript", "template", "select", "svg", "math"] {
        has(&format!("Use the <{tag}> tag.\n\n# After"), &[&format!("&lt;{tag}&gt; tag."), "<h1 id=\"after\">"]);
        has(&format!("<{tag}>\n\n# After\n\nend"), &[&format!("&lt;{tag}&gt;"), "After", "end"]);
        has(&format!("- <{}>\n\n# After", tag.to_uppercase()), &["<h1 id=\"after\">"]);
    }
    for tag in ["video", "audio", "object", "head"] {
        has(&format!("The <{tag}> tag is here.\n\n# After"), &["tag is here", "<h1 id=\"after\">"]);
    }
    has("Use <title> and </title>.", &["&lt;title&gt; and &lt;/title&gt;"]);
    // Whole elements are still left out.
    for html in ["<style>\np { color: red }\n</style>\n\nx", "<script>\n\nalert(1)\n</script>\n\nx", "a <svg><text>red</text></svg> x", "<svg>\n\n<text>red</text>\n\n</svg>\n\nx", "<select><option>red</option></select>\n\nx"] {
        let page = page(html);
        assert!(!page.contains("red") && !page.contains("alert") && page.contains('x'), "{html}: {page}");
    }
}

#[test]
fn old_anchors_work() {
    has("<a name=\"foo\"></a>\n\n[go](#foo)", &["<a id=\"foo\"></a>", "href=\"#foo\""]);
    has("<ol type=\"a\"><li value=\"3\">x</ol>", &["type=\"a\"", "value=\"3\""]);
}

#[test]
fn a_line_at_the_start_is_not_front_matter() {
    has("---\n\nSome text.\n\n---\n\n# After", &["<hr", "<p>Some text.</p>"]);
    has("---\n# Title\n---\ntext", &["<h1 id=\"title\">", "text"]);
    has("---\r\ntitle: x\r\ntags: [\"a, b\", c]\r\n---\r\n# T", &["class=\"front\"", "<span class=\"tag\">a, b</span> <span class=\"tag\">c</span>", "<h1 id=\"t\">"]);
}

#[test]
fn dollars_in_text_are_not_math() {
    has("set $HOME/$USER and $PATH:$X", &["$HOME/$USER and $PATH:$X"]);
    for math in ["the $n$th", "10$\\mu$m", "$x$-axis", "$abc$ x", "$x_{max}$s"] {
        has(math, &["<math"]);
    }
}

#[test]
fn only_an_x_is_a_done_task() {
    has("- [x] a\n- [X] b\n- [ ] c", &["checked disabled> a", "checked disabled> b", "checkbox\" disabled> c"]);
    has("- [-] a\n- [/] b", &["<li>[-] a", "<li>[/] b"]);
}

#[test]
fn languages_in_braces() {
    has("```{.python .numberLines}\nif x:\n```", &["data-language=\"python\"", "<i class=\"k\">if</i>"]);
    has("```{r}\nif (x) y\n```", &["data-language=\"r\"", "<i class=\"k\">if</i>"]);
}

/// This ended the process: a stack overflow cannot be caught.
#[test]
fn deep_formulas() {
    for formula in ["{".repeat(199_000) + "x" + &"}".repeat(199_000), "\\sqrt".repeat(80_000) + "x", "x^{".repeat(100_000)] {
        page(&format!("${formula}$"));
        page(&format!("```math\n{formula}\n```"));
    }
    for part in ["\\sqrt", "{", "\\left(", "x^{", "\\frac{", "\\begin{matrix}", "\\text{", "\\hat"] {
        page(&format!("$${}$$", part.repeat(19_990 / part.len())));
    }
}

/// The plain text was shown after 5 seconds, while the work went on for minutes.
#[test]
fn deep_nesting_is_seen_at_once() {
    for text in ["> ".repeat(499_000), ">".repeat(999_000), "<div>".repeat(190_000), "<div></x>".repeat(100_000), "<div title=\"</div>\">".repeat(50_000), "<div><!--</div>-->".repeat(50_000), "<b><i><u><s>".repeat(80_000), "&".repeat(999_000), "<style>".repeat(140_000), "a <title>".repeat(100_000)] {
        let start = Instant::now();
        let html = page(&text);
        assert!(start.elapsed() < Duration::from_secs(4), "{} took {:?}", &text[..12], start.elapsed());
        assert!(html.len() > 1000);
    }
    // Ordinary old HTML is not deep.
    assert!(!page(&"<p>text<br><li>x<td><a name=\"x\">\n\n".repeat(25_000)).contains("could not be laid out"));
}

#[test]
fn the_end_of_a_long_line() {
    let html = page(&("Title\n\n".to_string() + &"word ".repeat(400_000)));
    assert!(html.contains("very large") && html.len() > 900_000, "{}", html.len());
}

#[test]
fn long_lines_of_code_are_fast() {
    for (language, code) in [("bash", "${".repeat(290_000)), ("latex", "@\n".repeat(290_000))] {
        let start = Instant::now();
        highlight(language, &code);
        assert!(start.elapsed() < Duration::from_secs(4), "{language} took {:?}", start.elapsed());
    }
}

#[test]
fn escaped_quotes_in_a_shell() {
    let html = highlight("bash", "echo don\\'t\nif true; then x; fi # it's");
    assert!(html.contains("<i class=\"k\">if</i>") && html.contains("<i class=\"c\"># it's</i>"), "{html}");
}

#[test]
fn drawings_from_drawing_programs() {
    let entities = "<?xml version=\"1.0\"?>\n<!DOCTYPE svg PUBLIC \"-//W3C//DTD SVG 1.1//EN\" \"x.dtd\" [\n<!ENTITY ns_svg \"http://www.w3.org/2000/svg\">\n]>\n<svg xmlns=\"&ns_svg;\">";
    let comment = format!("<!--{}--><svg>", " license ".repeat(2000));
    for good in [entities, "<!doctype svg><svg>", comment.as_str()] {
        assert_eq!(picture_type(good.as_bytes()), Some("image/svg+xml"));
    }
    for bad in ["<!DOCTYPE svg><html><svg>", "<!DOCTYPE html><svg>", "<!-- <svg> -->", "<!DOCTYPE svg [ <svg>", "<!--"] {
        assert_eq!(picture_type(bad.as_bytes()), None, "{bad}");
    }
}

/// 24 open brackets took 5 seconds, and every further one twice as long.
#[test]
fn open_brackets_in_formulas() {
    let start = Instant::now();
    for formula in ["[".repeat(60) + "x", "(a".repeat(60), ("(".repeat(10) + "x").repeat(6), "{".to_string() + &"\\langle ".repeat(60) + "}" + &")".repeat(60), "\\{".repeat(60), "⌊".repeat(60), "\\left(".to_string() + &"(".repeat(60) + "\\right)" + &")".repeat(60), "\\begin{matrix}".to_string() + &"(".repeat(60) + "&" + &")".repeat(60) + "\\end{matrix}", "\\lvert ".repeat(60), "\\lparen{}".repeat(60), "\\mathopen{(}".repeat(60), "\\big(".repeat(60)] {
        page(&format!("${formula}$"));
    }
    assert!(start.elapsed() < Duration::from_secs(4), "took {:?}", start.elapsed());
    for formula in ["((((((((((((((((x))))))))))))))))", "[0,1), [1,2), (2,3]", "\\left[ \\left( \\{ x \\} \\right) \\right]", "\\begin{cases} f(x) & [a \\\\ g(x) & b] \\end{cases}"] {
        has(&format!("${formula}$"), &["<math"]);
    }
    has(&("$[0,1)$ ".repeat(40)), &["<math"]);
}

#[test]
fn apostrophes_that_start_no_string() {
    for (language, code, part) in [
        ("yaml", "a: it's # c\nb: 1", "it's <i class=\"c\"># c</i>"),
        ("ini", "a = it's\nb = 'x'", "it's\n"),
        ("matlab", "x = a'; y = 'hi';", "a'; y = <i class=\"s\">'hi'</i>;"),
        ("cpp", "int x = 1'000; char c = 'a';", "<i class=\"n\">1'000</i>;"),
        ("c", "char c = 'a';", "<i class=\"s\">'a'</i>"),
        ("verilog", "a = 4'b01; // c", "b01; <i class=\"c\">// c</i>"),
        ("yaml", "a: 'x'", "<i class=\"s\">'x'</i>"),
    ] {
        let html = highlight(language, code);
        assert!(html.contains(part), "{language}: {html}");
    }
}
