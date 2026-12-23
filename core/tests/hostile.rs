//! Files that try to do harm, are damaged, or are very large.

use markdown_core::{outline, render, Place};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn page(text: &str) -> String {
    let html = render(text.as_bytes(), Place::default()).html;
    html[html.find("<main>").unwrap()..].to_string()
}

#[test]
fn nothing_active_is_left() {
    let attacks = [
        "<script>alert(1)</script>", "<img src=x onerror=alert(1)>", "<svg onload=alert(1)><script>x</script></svg>", "<iframe src=\"https://e.example\"></iframe>",
        "<object data=\"https://e.example\"></object><embed src=\"https://e.example\">", "<link rel=stylesheet href=\"https://e.example/a.css\">", "<style>@import 'https://e.example';</style>",
        "<meta http-equiv=refresh content=\"0;url=https://e.example\">", "<base href=\"https://e.example/\">", "<form action=\"https://e.example\"><input type=password name=a autofocus onfocus=alert(1)><button>x</button></form>",
        "<p style=\"background:url(https://e.example)\">x</p>", "<div onclick=alert(1)>x</div>", "<video src=\"https://e.example/a.mp4\" poster=\"https://e.example/b\" autoplay></video>", "<audio src=\"https://e.example\"></audio>",
        "<img srcset=\"https://e.example/a 2x\" src=\"https://e.example/b\">", "<picture><source srcset=\"https://e.example\"><img src=\"https://e.example/b\"></picture>",
        "<math><mtext><style><img src=x onerror=alert(1)></style></mtext></math>", "<noscript><p title=\"</noscript><img src=x onerror=alert(1)>\"></noscript>",
        "<scr<script>ipt>alert(1)</script>", "<table background=\"https://e.example\"><tr><td background=\"https://e.example\">x</table>", "<input type=image src=\"https://e.example\">",
        "<template><script>alert(1)</script></template>", "<a href=x ping=\"https://e.example\">x</a>", "![x](https://e.example/a.png)", "![x](//e.example/a.png)", "![x](\\\\e.example\\a.png)",
        "[![x](https://e.example/a.png)](https://e.example)", "![x](data:text/html,<script>alert(1)</script>)", "<img src=\"data:image/png\">",
    ];
    for attack in attacks {
        for text in [attack.to_string(), format!("text {attack} text"), format!("| a |\n|---|\n| {attack} |"), format!("- > {attack}")] {
            let html = page(&text);
            // What is left as text or as a tooltip does no harm; only tags count.
            for tag in html.split('<').skip(1).map(|t| t.split('>').next().unwrap()) {
                let name = tag.split([' ', '/']).find(|p| !p.is_empty()).unwrap_or("");
                assert!(!["script", "iframe", "object", "embed", "link", "style", "meta", "base", "form", "svg", "video", "audio", "source", "button", "template", "noscript"].contains(&name), "{name} from {text}\n{html}");
                let shown = tag.split(" title=\"").next().unwrap();
                assert!(!shown.contains("e.example"), "address in {tag} from {text}");
                assert!(!shown.contains(" on") && !shown.contains(" style=") && !shown.contains("srcset"), "{tag} from {text}");
            }
        }
    }
}

#[test]
fn links_go_nowhere_else() {
    for target in ["javascript:alert(1)", "JaVaScRiPt:alert(1)", "java\tscript:alert(1)", "&#106;avascript:alert(1)", "file:///etc/passwd", "vbscript:x", "data:text/html,x", "x-apple.systempreferences:", "mdql://page/link/0", "other.md", "/etc/passwd", "//e.example"] {
        for text in [format!("[x](<{target}>)"), format!("<a href=\"{target}\">x</a>")] {
            let html = page(&text);
            assert!(!html.contains("href="), "{text}: {html}");
        }
    }
    let page = render(b"[x](https://a.example/?a=1&b=2) <mailto:me@a.example>", Place::default());
    assert_eq!(page.references.links, ["https://a.example/?a=1&b=2", "mailto:me@a.example"]);
    assert!(!page.html.contains("href=\"https"));
}

/// Marks of trusted parts must not work inside of a tag, and cannot be forged.
#[test]
fn trusted_parts_stay_in_the_text() {
    let html = page("<div title=\"\n\n```\n\" onclick=\"alert(1)\n```\n\n\">x</div>");
    assert!(!html.split('<').any(|t| t.split('>').next().unwrap().contains(" onclick")), "{html}");
    assert!(!page("\u{e000}0000000000000000-0\u{e001} $x$").contains('\u{e000}'));
    assert!(page("![a $x$ b](https://a.example/p.png)").contains("class=\"remote\""));
}

const PNG: &[u8] = b"\x89PNG\r\n\x1a\nrest";

struct Folder(PathBuf);
impl Folder {
    fn new(name: &str) -> Self {
        let path = std::env::temp_dir().join(format!("mdq-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        Self(path.canonicalize().unwrap())
    }
    fn put(&self, name: &str, content: &[u8]) {
        let path = self.0.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, content).unwrap();
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn pictures_are_only_read_nearby() {
    let folder = Folder::new("near");
    folder.put("home/doc/a b.png", PNG);
    folder.put("home/ğ.png", PNG);
    folder.put("home/doc/secret.png", b"password = 1");
    folder.put("home/doc/key.svg", b"<html><svg></svg></html>");
    folder.put("outside.png", PNG);
    folder.put("home2/x.png", PNG);
    let home = folder.0.join("home");
    std::os::unix::fs::symlink(folder.0.join("outside.png"), home.join("doc/link.png")).unwrap();
    std::os::unix::fs::symlink(home.join("ğ.png"), home.join("doc/good.png")).unwrap();
    assert!(std::process::Command::new("mkfifo").arg(home.join("doc/pipe.png")).status().unwrap().success());
    let place = Place { folder: home.join("doc"), home: home.clone() };
    for good in ["a%20b.png", "a b.png?raw=true", "./a%20b.png", "../ğ.png", "../%C4%9F.png", "good.png"] {
        assert_eq!(place.load(good).unwrap(), (PNG.to_vec(), "image/png"), "{good}");
    }
    for bad in ["secret.png", "key.svg", "link.png", "pipe.png", "../../outside.png", "../../home2/x.png", "%2e%2e/%2e%2e/outside.png", "../../../../../../etc/passwd", "/etc/passwd", ".", "..", "", "a\0.png", "missing.png", "/dev/zero", "../../../../../../../../net/host/x.png"] {
        assert!(place.load(bad).is_none(), "{bad}");
    }
    assert!(place.load(folder.0.join("outside.png").to_str().unwrap()).is_none());
    // In a repository, a slash is its top, and nothing above it is read.
    fs::create_dir(home.join("doc/.git")).unwrap();
    folder.put("home/doc/deep/x.md", b"");
    let place = Place { folder: home.join("doc/deep"), home };
    assert!(place.load("/a b.png").is_some());
    assert!(place.load("../a b.png").is_some());
    assert!(place.load("../../ğ.png").is_none());
}

fn timed(name: &str, text: &[u8], limit: Duration) -> String {
    let start = Instant::now();
    let html = render(text, Place::default()).html;
    let _ = outline(text);
    let took = start.elapsed();
    println!("{name}: {} KB in {} ms, page {} KB", text.len() / 1000, took.as_millis(), html.len() / 1000);
    assert!(took < limit, "{name} took {took:?}");
    assert!(html.ends_with("</main></body></html>"));
    html
}

#[test]
fn damaged_and_deep() {
    let limit = Duration::from_secs(20);  // 8 s for the page, 8 s for the thumbnail
    assert!(timed("empty", b"", limit).contains("This file is empty"));
    timed("not text", &(0..200_000u32).map(|i| (i.wrapping_mul(2654435761) >> 13) as u8).collect::<Vec<_>>(), limit);
    let sample = include_bytes!("../../tests/samples/more.md");
    for end in (0..sample.len()).step_by(211) {
        render(&sample[..end], Place::default());
    }
    for (name, text) in [
        ("quotes", "> ".repeat(20_000) + "x"),
        ("lists", (0..2000).map(|i| " ".repeat(i * 2) + "- x\n").collect()),
        ("brackets", "[".repeat(100_000)),
        ("images", "![".repeat(50_000) + &"](x)".repeat(50_000)),
        ("emphasis", "*a **b ".repeat(30_000)),
        ("tags", "<div>".repeat(50_000)),
        ("inline tags", "x<b>".repeat(50_000)),
        ("backticks", (1..700).map(|n| "`".repeat(n) + " ").collect()),
        ("math", format!("${}x{}$", "{".repeat(20_000), "}".repeat(20_000))),
        ("fractions", format!("$${}$$", "\\frac{1}{".repeat(3000))),
        ("macros", "$$\\def\\a{\\b\\b}\\def\\b{\\c\\c}\\def\\c{\\a\\a}\\a$$".into()),
        ("diagram", format!("```mermaid\nflowchart TD\n{}\n```", (0..3000).map(|i| format!("a{i} --> a{}\n", (i * 7) % 3000)).collect::<String>())),
        ("footnotes", (0..5000).map(|i| format!("[^{i}] \n\n[^{i}]: x[^{i}]\n\n")).collect()),
        ("wide table", format!("|{}\n|{}\n{}", "a|".repeat(2000), "-|".repeat(2000), "|x\n".repeat(2000))),
        ("quote in code", format!("```js\n{}\n```", "'\"`${".repeat(20_000))),
    ] {
        timed(name, text.as_bytes(), limit);
    }
}

#[test]
fn large_files() {
    let part = "## Heading\n\nSome *text* with `code`, a [link](https://a.example) and more words to fill the line.\n\n| a | b |\n|---|---|\n| 1 | 2 |\n\n```rust\nfn main() { println!(\"x\"); }\n```\n\n";
    let html = timed("large", part.repeat(1_900_000 / part.len()).as_bytes(), Duration::from_secs(12));
    assert!(!html.contains("could not be laid out") && !html.contains("very large"));
    let html = timed("huge", part.repeat(30_000_000 / part.len()).as_bytes(), Duration::from_secs(12));
    assert!(html.contains("very large") && !html.contains("could not be laid out"));
}
