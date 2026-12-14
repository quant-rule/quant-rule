//! Markdown assembly and deterministic HTML rendering for assessment dossiers.
//!
//! The dossier Markdown is the authoritative document. The renderer converts
//! that same Markdown to HTML so the PDF can be generated from it; both forms
//! therefore carry the same briefing, evidence, and full file contents.

use sha2::{Digest, Sha256};

use super::manifest::{Excluded, Manifest, Part};

/// One included file with its resolved snapshot bytes and digest.
pub(crate) struct Included {
    pub(crate) path: String,
    pub(crate) bytes: usize,
    pub(crate) sha256: String,
    pub(crate) text: String,
}

/// One part with its resolved files.
pub(crate) struct ResolvedPart<'a> {
    pub(crate) part: &'a Part,
    pub(crate) files: Vec<Included>,
}

/// Compose the complete Markdown dossier.
pub(crate) fn compose(
    manifest: &Manifest,
    briefing: &str,
    briefing_sha256: &str,
    parts: &[ResolvedPart<'_>],
) -> String {
    let mut out = String::new();
    out.push_str(&format!("# {}\n\n", manifest.title));
    out.push_str(&format!("- Assessment ID: `{}`\n", manifest.id));
    out.push_str(&format!("- Date: {}\n", manifest.date));
    out.push_str(&format!("- Audience: `{}`\n", manifest.audience));
    out.push_str(&format!("- Subject: `{}`\n", manifest.subject));
    out.push_str(&format!("- Status: `{}`\n", manifest.status));
    if let Some(release) = &manifest.release {
        out.push_str(&format!("- Release: `{release}`\n"));
    }
    if let Some(model) = &manifest.model {
        out.push_str(&format!("- Model: `{model}`\n"));
    }
    if let Some(registry) = &manifest.registry {
        out.push_str(&format!("- Registry: `{registry}`\n"));
    }
    out.push_str(&format!(
        "- Snapshot commit: `{}`\n",
        manifest.snapshot_commit
    ));
    out.push_str(&format!("- Briefing SHA-256: `{}`\n\n", briefing_sha256));
    out.push_str("This dossier is a frozen snapshot. Every file listed in the manifest is reproduced in full below; paths are not references. The Markdown and PDF carry the same content. Evidence reports, negative results, and exclusions are included.\n\n");
    out.push_str("## Contents\n\n");
    out.push_str("- Part 0 — Expert Briefing\n");
    for part in parts {
        out.push_str(&format!("- {}\n", part.part.title));
    }
    out.push_str("- Appendix — Manifest and Exclusions\n\n");
    out.push_str("---\n\n");
    out.push_str("# Part 0 — Expert Briefing\n\n");
    out.push_str(&format!("## FILE: {}\n\n", manifest.briefing));
    out.push_str(&format!(
        "_SHA-256: `{briefing_sha256}` · {} bytes_\n\n",
        briefing.len()
    ));
    let briefing = neutralize_links(briefing.trim_end());
    out.push_str(&briefing);
    out.push_str("\n\n");
    for part in parts {
        out.push_str(&format!("# {}\n\n", part.part.title));
        for file in &part.files {
            out.push_str(&format!("## FILE: {}\n\n", file.path));
            out.push_str(&format!(
                "_SHA-256: `{}` · {} bytes_\n\n",
                file.sha256, file.bytes
            ));
            if is_markdown(&file.path) {
                let text = neutralize_links(&file.text);
                out.push_str(&text);
                if !text.ends_with('\n') {
                    out.push('\n');
                }
            } else {
                let fence = fence_for(&file.text);
                out.push_str(&format!("{fence}{}\n", language(&file.path)));
                out.push_str(&file.text);
                if !file.text.ends_with('\n') {
                    out.push('\n');
                }
                out.push_str(&fence);
                out.push_str("\n\n");
            }
        }
    }
    out.push_str("# Appendix — Manifest and Exclusions\n\n");
    out.push_str("## Included files\n\n");
    out.push_str("| Part | File | Bytes | SHA-256 |\n|---|---|---:|---|\n");
    for part in parts {
        for file in &part.files {
            out.push_str(&format!(
                "| {} | `{}` | {} | `{}` |\n",
                escape_table(&part.part.title),
                escape_table(&file.path),
                file.bytes,
                file.sha256
            ));
        }
    }
    out.push_str("\n## Excluded paths\n\n");
    if manifest.excluded.is_empty() {
        out.push_str("No additional paths are listed.\n");
    } else {
        out.push_str("| Path | Reason |\n|---|---|\n");
        for Excluded { path, reason } in &manifest.excluded {
            out.push_str(&format!(
                "| `{}` | {} |\n",
                escape_table(path),
                escape_table(reason)
            ));
        }
    }
    out.push_str("\n## Snapshot\n\n");
    out.push_str(&format!("- Commit: `{}`\n", manifest.snapshot_commit));
    if let Some(release) = &manifest.release {
        out.push_str(&format!("- Release: `{release}`\n"));
    }
    if let Some(model) = &manifest.model {
        out.push_str(&format!("- Model: `{model}`\n"));
    }
    if let Some(registry) = &manifest.registry {
        out.push_str(&format!("- Registry: `{registry}`\n"));
    }
    out
}

/// SHA-256 of UTF-8 bytes as lowercase hex.
pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn is_markdown(path: &str) -> bool {
    path.ends_with(".md")
}

fn language(path: &str) -> &'static str {
    if path.ends_with(".json") {
        "json"
    } else if path.ends_with(".rs") || path.ends_with(".inc") {
        "rust"
    } else if path.ends_with(".toml") {
        "toml"
    } else if path.ends_with(".yaml") || path.ends_with(".yml") {
        "yaml"
    } else {
        "text"
    }
}

fn fence_for(text: &str) -> String {
    let mut longest = 0;
    let mut current = 0;
    for line in text.lines() {
        let trimmed = line.trim_start();
        let count = trimmed.chars().take_while(|ch| *ch == '`').count();
        if count > current {
            current = count;
        }
        if count == 0 {
            longest = longest.max(current);
            current = 0;
        }
    }
    longest = longest.max(current);
    "`".repeat(longest.max(2) + 1)
}

/// Convert embedded Markdown links to plain text.
///
/// The dossier is self-contained and moves every referenced file into the
/// document. Keeping repository-relative link syntax would create broken links
/// from the dossier's new location, so embedded links are flattened to their
/// visible text (external URLs remain visible in parentheses).
fn neutralize_links(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut fence: Option<(char, usize)> = None;
    for line in text.split_inclusive('\n') {
        let body = line.strip_suffix('\n').unwrap_or(line);
        let trimmed = body.trim_start();
        let fence_char = trimmed.chars().next().filter(|ch| *ch == '`' || *ch == '~');
        if let Some((open_char, open_len)) = fence {
            out.push_str(line);
            if let Some(ch) = fence_char {
                let count = trimmed
                    .chars()
                    .take_while(|candidate| *candidate == ch)
                    .count();
                if ch == open_char && count >= open_len {
                    fence = None;
                }
            }
            continue;
        }
        if let Some(ch) = fence_char {
            let count = trimmed
                .chars()
                .take_while(|candidate| *candidate == ch)
                .count();
            if count >= 3 {
                fence = Some((ch, count));
                out.push_str(line);
                continue;
            }
        }
        neutralize_line_links(body, &mut out);
        out.push_str(&line[body.len()..]);
    }
    out
}

fn neutralize_line_links(line: &str, out: &mut String) {
    let chars: Vec<char> = line.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        if chars[index] == '`' {
            let count = chars[index..].iter().take_while(|ch| **ch == '`').count();
            let mut cursor = index + count;
            let mut closed = None;
            while cursor < chars.len() {
                if chars[cursor] == '`' {
                    let run = chars[cursor..].iter().take_while(|ch| **ch == '`').count();
                    if run == count {
                        closed = Some(cursor + run);
                        break;
                    }
                    cursor += run;
                } else {
                    cursor += 1;
                }
            }
            if let Some(end) = closed {
                for ch in &chars[index..end] {
                    out.push(*ch);
                }
                index = end;
                continue;
            }
        }
        if chars[index] == '['
            && let Some(close) = chars[index + 1..].iter().position(|ch| *ch == ']')
        {
            let close = index + 1 + close;
            if chars.get(close + 1) == Some(&'(')
                && let Some(paren) = chars[close + 2..].iter().position(|ch| *ch == ')')
            {
                let paren = close + 2 + paren;
                let label: String = chars[index + 1..close].iter().collect();
                let url: String = chars[close + 2..paren].iter().collect();
                out.push_str(&label);
                if url.starts_with("http://") || url.starts_with("https://") {
                    out.push_str(" (");
                    out.push_str(&url);
                    out.push(')');
                }
                index = paren + 1;
                continue;
            }
        }
        out.push(chars[index]);
        index += 1;
    }
}

fn escape_table(value: &str) -> String {
    value.replace('|', "\\|")
}

/// Render Markdown to HTML with a deterministic, dependency-free parser.
pub(crate) fn to_html(markdown: &str) -> String {
    let lines: Vec<&str> = markdown.lines().collect();
    let mut out = String::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        if let Some((fence_len, fence_char)) = fence_open(line) {
            index += 1;
            let mut code = String::new();
            while index < lines.len() {
                if let Some(close_len) = fence_close(lines[index], fence_char)
                    && close_len >= fence_len
                {
                    index += 1;
                    break;
                }
                code.push_str(lines[index]);
                code.push('\n');
                index += 1;
            }
            out.push_str("<pre class=\"code\">");
            out.push_str(&escape(&code));
            out.push_str("</pre>\n");
            continue;
        }
        if line.trim().is_empty() {
            index += 1;
            continue;
        }
        if is_rule(line) {
            out.push_str("<hr/>\n");
            index += 1;
            continue;
        }
        if let Some((level, text)) = heading(line) {
            out.push_str(&format!("<h{level}>{}</h{level}>\n", inline(text)));
            index += 1;
            continue;
        }
        if line.trim_start().starts_with('|')
            && index + 1 < lines.len()
            && is_table_sep(lines[index + 1])
        {
            let header = split_row(line);
            index += 2;
            let mut rows: Vec<Vec<String>> = Vec::new();
            while index < lines.len() && lines[index].trim_start().starts_with('|') {
                rows.push(split_row(lines[index]));
                index += 1;
            }
            out.push_str("<table><thead><tr>");
            for cell in &header {
                out.push_str(&format!("<th>{}</th>", inline(cell)));
            }
            out.push_str("</tr></thead><tbody>");
            for row in rows {
                out.push_str("<tr>");
                for index in 0..header.len() {
                    let cell = row.get(index).map(String::as_str).unwrap_or("");
                    out.push_str(&format!("<td>{}</td>", inline(cell)));
                }
                out.push_str("</tr>");
            }
            out.push_str("</tbody></table>\n");
            continue;
        }
        if let Some(marker) = list_marker(line) {
            let ordered = marker.1;
            out.push_str(if ordered { "<ol>" } else { "<ul>" });
            while index < lines.len() {
                let Some(next) = list_marker(lines[index]) else {
                    break;
                };
                if next.1 != ordered {
                    break;
                }
                let mut item = next.0.to_owned();
                index += 1;
                while index < lines.len()
                    && !lines[index].trim().is_empty()
                    && list_marker(lines[index]).is_none()
                    && heading(lines[index]).is_none()
                    && !lines[index].trim_start().starts_with('|')
                    && fence_open(lines[index]).is_none()
                {
                    item.push(' ');
                    item.push_str(lines[index].trim());
                    index += 1;
                }
                out.push_str(&format!("<li>{}</li>", inline(&item)));
            }
            out.push_str(if ordered { "</ol>\n" } else { "</ul>\n" });
            continue;
        }
        let mut paragraph = vec![line.trim().to_owned()];
        index += 1;
        while index < lines.len()
            && !lines[index].trim().is_empty()
            && heading(lines[index]).is_none()
            && list_marker(lines[index]).is_none()
            && !lines[index].trim_start().starts_with('|')
            && fence_open(lines[index]).is_none()
            && !is_rule(lines[index])
        {
            paragraph.push(lines[index].trim().to_owned());
            index += 1;
        }
        let text = paragraph.join(" ");
        if let Some(quote) = text.strip_prefix("> ") {
            out.push_str(&format!("<blockquote>{}</blockquote>\n", inline(quote)));
        } else {
            out.push_str(&format!("<p>{}</p>\n", inline(&text)));
        }
    }
    out
}

fn fence_open(line: &str) -> Option<(usize, char)> {
    let trimmed = line.trim_start();
    let ch = trimmed.chars().next()?;
    if ch != '`' && ch != '~' {
        return None;
    }
    let count = trimmed
        .chars()
        .take_while(|candidate| *candidate == ch)
        .count();
    (count >= 3).then_some((count, ch))
}

fn fence_close(line: &str, ch: char) -> Option<usize> {
    let trimmed = line.trim();
    if !trimmed.chars().all(|candidate| candidate == ch) {
        return None;
    }
    let count = trimmed.chars().count();
    (count >= 3).then_some(count)
}

fn heading(line: &str) -> Option<(usize, &str)> {
    let count = line.chars().take_while(|ch| *ch == '#').count();
    if (1..=6).contains(&count) && line.as_bytes().get(count) == Some(&b' ') {
        Some((count, line[count + 1..].trim()))
    } else {
        None
    }
}

fn is_rule(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.len() >= 3 && trimmed.chars().all(|ch| ch == '-')
}

fn is_table_sep(line: &str) -> bool {
    let cells = split_row(line);
    !cells.is_empty()
        && cells.iter().all(|cell| {
            let value = cell.trim().trim_matches(':');
            value.len() >= 2 && value.chars().all(|ch| ch == '-')
        })
}

fn split_row(line: &str) -> Vec<String> {
    let trimmed = line.trim().trim_matches('|');
    let mut cells = Vec::new();
    let mut current = String::new();
    let mut chars = trimmed.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\\' && chars.peek() == Some(&'|') {
            current.push('|');
            chars.next();
        } else if ch == '|' {
            cells.push(current.trim().to_owned());
            current.clear();
        } else {
            current.push(ch);
        }
    }
    cells.push(current.trim().to_owned());
    cells
}

fn list_marker(line: &str) -> Option<(&str, bool)> {
    let trimmed = line.trim_start();
    if let Some(rest) = trimmed
        .strip_prefix("- ")
        .or_else(|| trimmed.strip_prefix("* "))
    {
        return Some((rest.trim(), false));
    }
    let digits = trimmed.chars().take_while(|ch| ch.is_ascii_digit()).count();
    if digits > 0 {
        let rest = &trimmed[digits..];
        if let Some(item) = rest.strip_prefix(". ") {
            return Some((item.trim(), true));
        }
    }
    None
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn inline(value: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = value.chars().collect();
    let mut index = 0;
    while index < chars.len() {
        match chars[index] {
            '`' => {
                if let Some(end) = chars[index + 1..].iter().position(|ch| *ch == '`') {
                    let end = index + 1 + end;
                    let content: String = chars[index + 1..end].iter().collect();
                    out.push_str("<code>");
                    out.push_str(&escape(&content));
                    out.push_str("</code>");
                    index = end + 1;
                } else {
                    out.push('`');
                    index += 1;
                }
            }
            '*' if index + 1 < chars.len() && chars[index + 1] == '*' => {
                if let Some(offset) = chars[index + 2..]
                    .windows(2)
                    .position(|window| window == ['*', '*'])
                {
                    let end = index + 2 + offset;
                    let content: String = chars[index + 2..end].iter().collect();
                    out.push_str("<strong>");
                    out.push_str(&escape(&content));
                    out.push_str("</strong>");
                    index = end + 2;
                } else {
                    out.push_str("**");
                    index += 2;
                }
            }
            '[' => {
                if let Some(close) = chars[index + 1..].iter().position(|ch| *ch == ']') {
                    let close = index + 1 + close;
                    if chars.get(close + 1) == Some(&'(')
                        && let Some(paren) = chars[close + 2..].iter().position(|ch| *ch == ')')
                    {
                        let paren = close + 2 + paren;
                        let text: String = chars[index + 1..close].iter().collect();
                        let url: String = chars[close + 2..paren].iter().collect();
                        if url.starts_with("http://") || url.starts_with("https://") {
                            out.push_str(&format!(
                                "<a href=\"{}\">{}</a>",
                                escape(&url),
                                escape(&text)
                            ));
                        } else {
                            out.push_str(&escape(&text));
                        }
                        index = paren + 1;
                        continue;
                    }
                }
                out.push('[');
                index += 1;
            }
            ch => {
                let mut buffer = String::new();
                buffer.push(ch);
                out.push_str(&escape(&buffer));
                index += 1;
            }
        }
    }
    out
}
