//! Production-source line filtering for the structural scorecard.
//!
//! The scorecard counts panic sites and size only for hand-maintained
//! production code. Inline `#[cfg(test)]` items, separate test files, directory
//! test modules, and whole-line comments are excluded so the baseline measures
//! the code it claims to measure.

/// Count panic sites (`.unwrap()`, `.expect(`, `panic!(`, and friends) in production source.
#[must_use]
pub(super) fn panic_lines(text: &str) -> usize {
    panic_line_numbers(text).len()
}

/// The one-based line numbers of panic sites in production source.
#[must_use]
pub(super) fn panic_line_numbers(text: &str) -> Vec<usize> {
    let lines: Vec<&str> = text.lines().collect();
    let mut production = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        let trimmed = line.trim_start();
        if let Some(rest) = test_item_rest(trimmed) {
            index = skip_test_item(&lines, index, rest);
            continue;
        }
        if !trimmed.starts_with("//") && is_panic_line(line) {
            production.push(index + 1);
        }
        index += 1;
    }
    production
}

fn is_panic_line(line: &str) -> bool {
    let code = code_without_literals(line);
    [
        ".unwrap()",
        ".expect(",
        "panic!(",
        "unreachable!(",
        "unimplemented!(",
        "todo!(",
    ]
    .iter()
    .any(|needle| code.contains(needle))
}

/// Remove string literals, char literals, and a trailing line comment so a
/// panic token inside a diagnostic message is not counted as a panic site.
fn code_without_literals(line: &str) -> String {
    let bytes = line.as_bytes();
    let mut code = String::with_capacity(line.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index..].starts_with(b"//") {
            break;
        }
        if bytes[index] == b'"' {
            index += 1;
            while index < bytes.len() {
                if bytes[index] == b'\\' {
                    index += 2;
                } else if bytes[index] == b'"' {
                    index += 1;
                    break;
                } else {
                    index += 1;
                }
            }
            continue;
        }
        if bytes[index] == b'\''
            && let Some(consumed) = char_literal_len(bytes, index)
        {
            index += consumed;
            continue;
        }
        code.push(bytes[index] as char);
        index += 1;
    }
    code
}

#[cfg(test)]
fn production_lines(text: &str) -> Vec<&str> {
    let lines: Vec<&str> = text.lines().collect();
    let mut production = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let line = lines[index];
        let trimmed = line.trim_start();
        if let Some(rest) = test_item_rest(trimmed) {
            index = skip_test_item(&lines, index, rest);
            continue;
        }
        if !trimmed.starts_with("//") {
            production.push(line);
        }
        index += 1;
    }
    production
}

/// The remainder of a test-item attribute line, when the line starts one.
fn test_item_rest(trimmed: &str) -> Option<&str> {
    if let Some(rest) = trimmed.strip_prefix("#[cfg(test)]") {
        return Some(rest);
    }
    let body = trimmed.strip_prefix("#[")?;
    let close = body.find(']')?;
    let attribute = body[..close].split('(').next().unwrap_or("").trim();
    (attribute == "test" || attribute.ends_with("::test")).then_some(&body[close + 1..])
}

/// Return the first line index after the test item starting at `start`.
fn skip_test_item(lines: &[&str], start: usize, rest: &str) -> usize {
    let mut scanner = SourceScanner::default();
    let mut started = false;
    let mut depth = 0_usize;
    let mut current = rest;
    let mut index = start;
    loop {
        let scan = scanner.scan_line(current);
        if !started {
            if scan.opens > 0 {
                started = true;
                depth = scan.opens.saturating_sub(scan.closes);
                if depth == 0 {
                    return index + 1;
                }
            } else if scan.semicolon {
                return index + 1;
            }
        } else {
            depth = depth.saturating_add(scan.opens);
            depth = depth.saturating_sub(scan.closes);
            if depth == 0 {
                return index + 1;
            }
        }
        index += 1;
        if index >= lines.len() {
            return index;
        }
        current = lines[index];
    }
}

#[derive(Default)]
struct SourceScanner {
    block_comment: usize,
    string: bool,
    raw_hashes: Option<usize>,
}

struct LineScan {
    opens: usize,
    closes: usize,
    semicolon: bool,
}

impl SourceScanner {
    fn scan_line(&mut self, line: &str) -> LineScan {
        let bytes = line.as_bytes();
        let mut index = 0;
        let mut scan = LineScan {
            opens: 0,
            closes: 0,
            semicolon: false,
        };
        while index < bytes.len() {
            if let Some(hashes) = self.raw_hashes {
                if bytes[index] == b'"' {
                    let mut end = index + 1;
                    let mut matched = 0;
                    while matched < hashes && end < bytes.len() && bytes[end] == b'#' {
                        matched += 1;
                        end += 1;
                    }
                    if matched == hashes {
                        self.raw_hashes = None;
                        index = end;
                        continue;
                    }
                }
                index += 1;
                continue;
            }
            if self.block_comment > 0 {
                if bytes[index..].starts_with(b"/*") {
                    self.block_comment += 1;
                    index += 2;
                } else if bytes[index..].starts_with(b"*/") {
                    self.block_comment -= 1;
                    index += 2;
                } else {
                    index += 1;
                }
                continue;
            }
            if self.string {
                if bytes[index] == b'\\' {
                    index += 2;
                } else if bytes[index] == b'"' {
                    self.string = false;
                    index += 1;
                } else {
                    index += 1;
                }
                continue;
            }
            if bytes[index..].starts_with(b"//") {
                break;
            }
            if bytes[index..].starts_with(b"/*") {
                self.block_comment = 1;
                index += 2;
                continue;
            }
            if let Some((hashes, consumed)) = raw_string_opener(bytes, index) {
                self.raw_hashes = Some(hashes);
                index += consumed;
                continue;
            }
            match bytes[index] {
                b'"' => {
                    self.string = true;
                    index += 1;
                }
                b'\'' => {
                    if let Some(consumed) = char_literal_len(bytes, index) {
                        index += consumed;
                    } else {
                        index += 1;
                    }
                }
                b'{' => {
                    scan.opens += 1;
                    index += 1;
                }
                b'}' => {
                    scan.closes += 1;
                    index += 1;
                }
                b';' => {
                    scan.semicolon = true;
                    index += 1;
                }
                _ => index += 1,
            }
        }
        scan
    }
}

fn raw_string_opener(bytes: &[u8], index: usize) -> Option<(usize, usize)> {
    if index > 0 && (bytes[index - 1].is_ascii_alphanumeric() || bytes[index - 1] == b'_') {
        return None;
    }
    let mut cursor = index;
    if bytes.get(cursor) == Some(&b'b') {
        cursor += 1;
    }
    if bytes.get(cursor) != Some(&b'r') {
        return None;
    }
    cursor += 1;
    let mut hashes = 0;
    while bytes.get(cursor) == Some(&b'#') {
        hashes += 1;
        cursor += 1;
    }
    (bytes.get(cursor) == Some(&b'"')).then_some((hashes, cursor + 1 - index))
}

fn char_literal_len(bytes: &[u8], index: usize) -> Option<usize> {
    let next = *bytes.get(index + 1)?;
    if next == b'\\' {
        let mut cursor = index + 2;
        while cursor < bytes.len() && cursor <= index + 12 {
            if bytes[cursor] == b'\'' {
                return Some(cursor + 1 - index);
            }
            cursor += 1;
        }
        return None;
    }
    if bytes.get(index + 2) == Some(&b'\'') {
        return Some(3);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn production_lines_exclude_inline_tests_and_comments() {
        let sample = concat!(
            "//! let broken = value.unwrap();\n",
            "fn production() {\n",
            "    let ok = 1;\n",
            "}\n",
            "#[cfg(test)]\n",
            "mod tests {\n",
            "    fn nested() {\n",
            "        helper().expect(\"test\");\n",
            "    }\n",
            "}\n",
            "fn after_tests() { let value = 2; }\n",
        );
        assert_eq!(panic_lines(sample), 0);
        let lines = production_lines(sample);
        assert_eq!(
            lines,
            vec![
                "fn production() {",
                "    let ok = 1;",
                "}",
                "fn after_tests() { let value = 2; }",
            ]
        );
    }

    #[test]
    fn a_cfg_test_item_does_not_hide_later_production_code() {
        let sample = concat!(
            "#[cfg(test)]\n",
            "pub fn test_only() {\n",
            "    helper().unwrap();\n",
            "}\n",
            "pub fn production() {\n",
            "    helper().expect(\"real\");\n",
            "}\n",
        );
        assert_eq!(panic_lines(sample), 1);
        let lines = production_lines(sample);
        assert_eq!(
            lines,
            vec![
                "pub fn production() {",
                "    helper().expect(\"real\");",
                "}",
            ]
        );
    }

    #[test]
    fn raw_strings_and_char_literals_do_not_end_an_inline_test_early() {
        let sample = concat!(
            "#[cfg(test)]\n",
            "mod tests {\n",
            "    const CLOSE: &str = r#\"{\n",
            "}\"#;\n",
            "    const BRACE: char = '{';\n",
            "    fn uses_expect() { helper().expect(\"test\"); }\n",
            "}\n",
            "pub fn production() -> char { '{' }\n",
        );
        assert_eq!(panic_lines(sample), 0);
    }

    #[test]
    fn panic_macros_are_counted_outside_tests() {
        let sample = concat!(
            "pub fn production() {\n",
            "    if false { panic!(\"unreachable\"); }\n",
            "}\n",
            "#[cfg(test)]\n",
            "mod tests {\n",
            "    #[test]\n",
            "    fn a_test() { panic!(\"test\"); }\n",
            "}\n",
        );
        assert_eq!(panic_line_numbers(sample), vec![2]);
    }

    #[test]
    fn panic_tokens_inside_string_literals_are_not_sites() {
        let sample = concat!(
            "pub const NEEDLES: [&str; 2] = [\".unwrap()\", \".expect(\"];\n",
            "pub fn production() { let _ = \"panic!(\"; }\n",
            "pub fn real(value: Option<u8>) -> u8 { value.unwrap() }\n",
        );
        assert_eq!(panic_line_numbers(sample), vec![3]);
    }

    #[test]
    fn a_top_level_test_attribute_item_is_not_production_code() {
        let sample = concat!(
            "#[tokio::test]\n",
            "async fn later_test() {\n",
            "    helper().expect(\"test\");\n",
            "}\n",
            "pub fn production() {}\n",
        );
        assert_eq!(panic_lines(sample), 0);
        assert_eq!(production_lines(sample), vec!["pub fn production() {}"]);
    }
}
