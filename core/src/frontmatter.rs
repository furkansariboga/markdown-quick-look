//! Shows YAML front matter as a small table. This is not a YAML parser: it
//! understands `key: value` and simple lists, and shows the rest as it is.

use crate::escape;

/// Whether the text starts with front matter, and not with a line across the
/// page that is followed by ordinary Markdown.
pub fn is_there(text: &str) -> bool {
    let mut lines = text.lines().map(str::trim_end);
    if lines.next() != Some("---") {
        return false;
    }
    let mut comments = false;
    for line in lines {
        match line {
            "---" => return !comments,
            "" => {}
            _ if line.starts_with('#') => comments = true,
            _ => return pair(line).is_some() || line.starts_with(['{', '[']) || line == "-" || line.starts_with("- "),
        }
    }
    false
}

fn pair(line: &str) -> Option<(&str, &str)> {
    let nested = line.starts_with([' ', '\t', '-', '#', ']', '}']);
    line.split_once(':').filter(|(key, rest)| !nested && !key.is_empty() && (rest.is_empty() || rest.starts_with([' ', '\t'])))
}

pub fn render(source: &str) -> String {
    let lines: Vec<&str> = source.lines().map(str::trim_end).filter(|l| *l != "---").collect();
    let mut rows: Vec<(&str, Vec<&str>)> = Vec::new();
    for line in lines {
        match (pair(line), rows.last_mut()) {
            (Some((key, value)), _) => rows.push((key.trim_matches(['"', '\'']), vec![value.trim()])),
            (None, Some(row)) => row.1.push(line),
            (None, None) if line.trim().is_empty() || line.starts_with('#') => {}
            (None, None) => return format!("<pre class=\"front\"><code>{}</code></pre>", escape(source.trim())),
        }
    }
    if rows.is_empty() {
        return String::new();
    }
    let mut out = String::from("<table class=\"front\"><tbody>");
    for (key, lines) in rows {
        out += &format!("<tr><th>{}</th><td>{}</td></tr>", escape(key), value(&lines));
    }
    out + "</tbody></table>"
}

fn value(lines: &[&str]) -> String {
    let first = lines[0];
    let rest: Vec<&str> = lines[1..].iter().copied().filter(|l| !l.trim().is_empty()).collect();
    if rest.is_empty() {
        if let Some(list) = first.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            return tags(split_list(list).into_iter());
        }
        return escape(unquote(first));
    }
    if first.is_empty() && rest.iter().all(|l| l.trim_start().strip_prefix("- ").is_some_and(|v| !v.contains(": "))) {
        return tags(rest.iter().map(|l| l.trim_start().trim_start_matches("- ")));
    }
    if matches!(first, "" | "|" | ">" | "|-" | ">-" | "|+" | ">+") {
        return format!("<pre>{}</pre>", escape(&rest.join("\n")));
    }
    format!("<pre>{}</pre>", escape(&lines.join("\n")))
}

/// Splits at commas that are not in quotes.
fn split_list(list: &str) -> Vec<&str> {
    let (mut parts, mut start, mut quote) = (Vec::new(), 0, None);
    for (i, c) in list.char_indices() {
        match (quote, c) {
            (None, ',') => {
                parts.push(&list[start..i]);
                start = i + 1;
            }
            (None, '"' | '\'') if list[start..i].trim().is_empty() => quote = Some(c),
            (Some(open), _) if open == c => quote = None,
            _ => {}
        }
    }
    parts.push(&list[start..]);
    parts
}

fn tags<'a>(values: impl Iterator<Item = &'a str>) -> String {
    values.map(|v| unquote(v.trim())).filter(|v| !v.is_empty()).map(|v| format!("<span class=\"tag\">{}</span>", escape(v))).collect::<Vec<_>>().join(" ")
}

fn unquote(text: &str) -> &str {
    for quote in ['"', '\''] {
        if let Some(inner) = text.strip_prefix(quote).and_then(|t| t.strip_suffix(quote)) {
            return inner;
        }
    }
    text
}
