//! Mermaid diagrams. The result is shown as a picture, not as a part of the
//! page, so that nothing in it can act on the page.

use merman::svg::RenderResourcePolicy;
use merman::{OperationControl, RenderOutput, RenderRequest, Renderer, SvgEnvironment, SvgRequest};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::Duration;

const MAX_SOURCE: usize = 50_000;

pub fn render(source: &str, limit: Duration) -> Option<String> {
    if source.len() > MAX_SOURCE {
        return None;
    }
    let light = picture(source, false, limit)?;
    let dark = picture(source, true, limit)?;
    Some(format!(
        "<p class=\"diagram\"><picture><source media=\"(prefers-color-scheme: dark)\" srcset=\"{}\"><img src=\"{}\" alt=\"Diagram\"></picture></p>",
        address(&dark),
        address(&light)
    ))
}

fn picture(source: &str, dark: bool, limit: Duration) -> Option<String> {
    catch_unwind(AssertUnwindSafe(|| {
        let themed;
        let source = if dark && !source.contains("%%{") && !source.trim_start().starts_with("---") {
            themed = format!("%%{{init: {{\"theme\": \"dark\"}}}}%%\n{source}");
            &themed
        } else {
            source
        };
        let request = SvgRequest {
            environment: SvgEnvironment::deterministic().with_resource_policy(RenderResourcePolicy::interactive()),
            ..SvgRequest::default()
        };
        let control = OperationControl::new().with_deadline(limit);
        match Renderer::new().render(RenderRequest::svg(source, control, request)).ok()? {
            RenderOutput::Svg(Some(svg)) => Some(svg.into_parts().0),
            _ => None,
        }
    }))
    .ok()
    .flatten()
}

fn address(svg: &str) -> String {
    let mut out = String::from("data:image/svg+xml,");
    for b in svg.bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'/' | b':' | b'=' | b';' | b'(' | b')' => out.push(b as char),
            _ => out += &format!("%{b:02X}"),
        }
    }
    out
}
