//! Check that every direct browser route literal is named by the client contract.
//!
//! The browser is the second client; a route it calls outside the contract can
//! break without a CLI change or a contract review. The scanner reads the
//! literal first argument of `call`, `callVoid`, and `fetchBytes` and compares
//! its path with the contract's operations. A path built from a variable is not
//! inspected, because the variable already comes from a contract-backed read.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::report::Diagnostic;

/// Check the direct browser route literals against `contracts/client-surface.json`.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let contract_path = root.join("contracts/client-surface.json");
    let Ok(text) = fs::read_to_string(&contract_path) else {
        return vec![Diagnostic::path(
            "browser-routes",
            &contract_path,
            root,
            "the client contract is missing",
        )];
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return vec![Diagnostic::path(
            "browser-routes",
            &contract_path,
            root,
            "the client contract is not JSON",
        )];
    };
    let mut allowed = BTreeSet::new();
    for command in value
        .get("commands")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        for op in command
            .get("ops")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
        {
            let method = op.get("method").and_then(Value::as_str).unwrap_or("");
            let path = op.get("path").and_then(Value::as_str).unwrap_or("");
            if method != "LOCAL" && !path.is_empty() {
                allowed.insert((method.to_owned(), normalize(path, "{", "}")));
            }
        }
    }
    let library = root.join("apps/web/src/lib");
    let mut files = Vec::new();
    collect(&library, &mut files);
    files.sort();
    let mut diagnostics = Vec::new();
    for file in files {
        let Ok(source) = fs::read_to_string(&file) else {
            continue;
        };
        for literal in route_literals(&source) {
            let path = path_only(&literal.text);
            if !path.starts_with('/') {
                continue;
            }
            let normalized = normalize(path, "${", "}");
            if !allowed.contains(&(literal.method.clone(), normalized)) {
                diagnostics.push(Diagnostic::line(
                    "browser-routes",
                    &file,
                    root,
                    literal.line,
                    format!(
                        "the browser calls {} {path:?}, which the client contract does not name",
                        literal.method
                    ),
                ));
            }
        }
    }
    diagnostics
}

fn collect(directory: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|name| name == "generated") {
                continue;
            }
            collect(&path, found);
        } else if path
            .extension()
            .is_some_and(|extension| extension == "ts" || extension == "svelte")
            && !path
                .file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.ends_with(".test.ts"))
        {
            found.push(path);
        }
    }
}

/// One direct route literal and the line it starts on.
struct Literal {
    text: String,
    method: String,
    line: usize,
}

/// The first argument of every `call`, `callVoid`, and `fetchBytes` literal.
fn route_literals(source: &str) -> Vec<Literal> {
    let mut found = Vec::new();
    for needle in ["call(", "call<", "callVoid(", "fetchBytes(", "fetch("] {
        let mut rest = source;
        let mut offset = 0;
        while let Some(index) = rest.find(needle) {
            let start = offset + index + needle.len();
            let after = &source[start..];
            let after = if needle == "call<" {
                let Some(end) = matching_angle(after) else {
                    rest = &source[start..];
                    offset = start;
                    continue;
                };
                &after[end + 1..]
            } else {
                after
            };
            let argument = after.trim_start();
            // A generic call is `call<Value>(...)`: the generic ends before the
            // argument list, so skip the opening parenthesis as well.
            let argument = argument.strip_prefix('(').map_or(argument, str::trim_start);
            if let Some((text, consumed)) = literal(argument) {
                let literal_start = source.len() - argument.len();
                found.push(Literal {
                    text,
                    method: method_after(&argument[consumed..]),
                    line: source[..literal_start].lines().count(),
                });
            }
            rest = &source[start..];
            offset = start;
        }
    }
    found
}

fn matching_angle(text: &str) -> Option<usize> {
    // The caller consumed the opening `<` as part of the `call<` needle.
    let mut depth = 1_u32;
    for (index, character) in text.char_indices() {
        match character {
            '<' => depth += 1,
            '>' => {
                if depth == 0 {
                    return None;
                }
                depth -= 1;
                if depth == 0 {
                    return Some(index);
                }
            }
            '(' => return None,
            _ => {}
        }
    }
    None
}

/// The inner text and consumed length of the literal that starts `text`.
fn literal(text: &str) -> Option<(String, usize)> {
    let first = text.chars().next()?;
    match first {
        '`' => template(text),
        '"' | '\'' => quoted(text, first),
        _ => None,
    }
}

/// The inner text and consumed length of a template literal that starts `text`.
fn template(text: &str) -> Option<(String, usize)> {
    let mut characters = text.char_indices();
    let (_, first) = characters.next()?;
    if first != '`' {
        return None;
    }
    let mut value = String::new();
    let mut depth = 0_u32;
    let mut escaped = false;
    let mut characters = characters.peekable();
    while let Some((index, character)) = characters.next() {
        if escaped {
            value.push(character);
            escaped = false;
            continue;
        }
        match character {
            '\\' => {
                escaped = true;
                value.push(character);
            }
            '`' if depth == 0 => return Some((value, index + 1)),
            '$' => {
                value.push(character);
                if matches!(characters.peek(), Some((_, '{'))) {
                    depth += 1;
                }
            }
            '}' if depth > 0 => {
                value.push(character);
                depth -= 1;
            }
            other => value.push(other),
        }
    }
    None
}

/// The inner text and consumed length of a quoted string that starts `text`.
fn quoted(text: &str, quote: char) -> Option<(String, usize)> {
    let mut value = String::new();
    let mut escaped = false;
    for (index, character) in text.char_indices().skip(1) {
        if escaped {
            value.push(character);
            escaped = false;
            continue;
        }
        match character {
            '\\' => {
                escaped = true;
                value.push(character);
            }
            character if character == quote => return Some((value, index + 1)),
            other => value.push(other),
        }
    }
    None
}

/// The HTTP method in the call arguments after the path literal.
fn method_after(text: &str) -> String {
    let mut depth = 0_u32;
    let mut end = text.len();
    for (index, character) in text.char_indices() {
        match character {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => {
                if depth == 0 {
                    end = index;
                    break;
                }
                depth -= 1;
            }
            _ => {}
        }
    }
    let arguments = &text[..end];
    let Some(index) = arguments.find("method") else {
        return String::from("GET");
    };
    let rest = arguments[index + "method".len()..].trim_start();
    let Some(rest) = rest.strip_prefix(':') else {
        return String::from("GET");
    };
    let rest = rest.trim_start();
    let Some(quote) = rest
        .chars()
        .next()
        .filter(|character| *character == '"' || *character == '\'')
    else {
        return String::from("GET");
    };
    let after = &rest[quote.len_utf8()..];
    let Some(close) = after.find(quote) else {
        return String::from("GET");
    };
    after[..close].to_owned()
}

/// The path before a top-level query string.
///
/// A `?` inside a `${...}` interpolation is part of the expression, not a
/// query separator.
fn path_only(text: &str) -> &str {
    let mut depth = 0_u32;
    let mut interpolation_start = None;
    let mut characters = text.char_indices().peekable();
    while let Some((index, character)) = characters.next() {
        if depth == 0 && character == '?' {
            return &text[..index];
        }
        match character {
            '$' if depth == 0 && matches!(characters.peek(), Some((_, '{'))) => {
                depth = 1;
                interpolation_start = Some(index);
            }
            '$' if depth > 0 && matches!(characters.peek(), Some((_, '{'))) => {
                depth += 1;
            }
            '}' if depth > 0 => {
                depth -= 1;
                if depth == 0
                    && let Some(start) = interpolation_start.take()
                    && text[start + 2..index].contains('?')
                {
                    return &text[..start];
                }
            }
            _ => {}
        }
    }
    text
}

/// Replace every routed placeholder with one canonical token.
fn normalize(path: &str, open: &str, close: &str) -> String {
    let mut value = String::new();
    let mut rest = path;
    while let Some(index) = rest.find(open) {
        value.push_str(&rest[..index]);
        value.push_str("{*}");
        let after = &rest[index + open.len()..];
        let Some(end) = after.find(close) else {
            value.push_str(after);
            return value;
        };
        rest = &after[end + close.len()..];
    }
    value.push_str(rest);
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_route_template_and_a_contract_placeholder_are_the_same_shape() {
        assert_eq!(
            normalize(
                "/runs/${encodeURIComponent(id)}/charts/${chart.id}",
                "${",
                "}"
            ),
            "/runs/{*}/charts/{*}"
        );
        assert_eq!(
            normalize("/runs/{run_id}/charts/{chart}", "{", "}"),
            "/runs/{*}/charts/{*}"
        );
    }

    fn fixture(name: &str, source: &str) -> std::path::PathBuf {
        let root =
            std::env::temp_dir().join(format!("qr-browser-routes-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("contracts")).expect("tree");
        fs::create_dir_all(root.join("apps/web/src/lib")).expect("lib tree");
        fs::write(
            root.join("contracts/client-surface.json"),
            r#"{"commands":[{"ops":[{"method":"GET","path":"/runs/{run_id}"}]}]}"#,
        )
        .expect("contract");
        fs::write(root.join("apps/web/src/lib/Panel.svelte"), source).expect("browser fixture");
        root
    }

    #[test]
    fn an_uncontracted_browser_literal_is_reported() {
        let root = fixture(
            "template",
            "const value = await call<Value>(`/runs/${id}/unknown`);\n",
        );
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("does not name")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_double_quoted_route_is_still_checked() {
        let root = fixture(
            "double",
            "const value = await call<Value>(\"/runs/abc/unknown\");\n",
        );
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("does not name")),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_wrong_http_method_is_reported() {
        let root = fixture(
            "method",
            "const value = await call<Value>(\"/runs/abc\", { method: \"POST\" });\n",
        );
        let diagnostics = check(&root);
        assert!(
            diagnostics.iter().any(|diagnostic| {
                diagnostic.message.contains("POST") && diagnostic.message.contains("does not name")
            }),
            "{diagnostics:?}"
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
