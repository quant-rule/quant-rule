//! Scan the Rust workspace for test functions.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

/// Former integration-test module names referenced by immutable historical
/// manifests; the panel row tests moved to their own integration file.
const LEGACY_TEST_MODULE_ALIASES: &[(&str, &str)] =
    &[("per_row_extended_indicators", "per_row_panel_indicators")];

/// One real Rust test function discovered in the workspace.
#[derive(Debug, Clone)]
pub struct TestFunction {
    /// Module-qualified Rust path, for example
    /// `events::extended::row_tests::signal_atr_compression_row_contract`.
    pub qualified_name: String,
    /// Short function name.
    pub name: String,
    body: String,
    expanded_body: String,
    event_test: bool,
    event_codes: BTreeSet<u64>,
}

impl TestFunction {
    /// Whether this test body constructs or reads an event batch.
    #[must_use]
    pub fn is_event_test(&self) -> bool {
        self.event_test
    }

    /// Event codes observed by this test.
    #[must_use]
    pub fn event_codes(&self) -> &BTreeSet<u64> {
        &self.event_codes
    }

    /// The test body plus the local helper bodies it reaches, used by the
    /// verification checker to prove a family citation reaches its target.
    #[must_use]
    pub fn expanded_body(&self) -> &str {
        &self.expanded_body
    }
}

/// Index of every real test function in the workspace.
#[derive(Debug, Default)]
pub struct TestIndex {
    tests: Vec<TestFunction>,
}

impl TestIndex {
    /// Scan every crate source file under `root`.
    #[must_use]
    pub fn load(root: &Path) -> Self {
        let codes = event_codes(root);
        let raw = scan_functions(root);
        let by_name = function_name_index(&raw);
        let observers = observer_names(&raw);
        let mut tests = Vec::new();
        for (index, function) in raw.iter().enumerate() {
            if !function.is_test {
                continue;
            }
            let expanded = expanded_function_bodies(index, &raw, &by_name);
            let event_test = expanded
                .iter()
                .any(|body| contains_identifier(body, "EventRecord") || body.contains(".events()"));
            let event_codes = observed_event_codes(&expanded, &codes, &observers);
            tests.push(TestFunction {
                qualified_name: function.qualified_name.clone(),
                name: function.name.clone(),
                body: function.body.clone(),
                expanded_body: expanded.join("\n"),
                event_test,
                event_codes,
            });
        }
        tests.sort_by(|left, right| left.qualified_name.cmp(&right.qualified_name));
        Self { tests }
    }

    /// Resolve a manifest citation.
    ///
    /// A qualified citation first matches the test's module-qualified path
    /// exactly. Older manifests with a missing leading module path resolve by
    /// a unique qualified suffix, and a citation to a parent module resolves
    /// only when the short name is unique inside that module subtree.
    #[must_use]
    pub fn resolve<'a>(&'a self, citation: &str) -> Vec<&'a TestFunction> {
        if !citation.contains("::") {
            return self
                .tests
                .iter()
                .filter(|test| test.name == citation)
                .collect();
        }
        let mut candidates = vec![citation.to_owned()];
        for (legacy, current) in LEGACY_TEST_MODULE_ALIASES {
            if let Some(rest) = citation.strip_prefix(legacy)
                && rest.starts_with("::")
            {
                candidates.push(format!("{current}{rest}"));
            }
        }
        for candidate in &candidates {
            let exact: Vec<&TestFunction> = self
                .tests
                .iter()
                .filter(|test| test.qualified_name == *candidate)
                .collect();
            if !exact.is_empty() {
                return exact;
            }
            let suffix = format!("::{candidate}");
            let suffix_matches: Vec<&TestFunction> = self
                .tests
                .iter()
                .filter(|test| test.qualified_name.ends_with(&suffix))
                .collect();
            if suffix_matches.len() == 1 {
                return suffix_matches;
            }
            if suffix_matches.len() > 1 {
                continue;
            }
            let Some((module, short)) = candidate.rsplit_once("::") else {
                continue;
            };
            let prefix = format!("{module}::");
            let subtree_matches: Vec<&TestFunction> = self
                .tests
                .iter()
                .filter(|test| {
                    test.name == short
                        && test.qualified_name.starts_with(&prefix)
                        && test.qualified_name.ends_with(&format!("::{short}"))
                })
                .collect();
            if subtree_matches.len() == 1 {
                return subtree_matches;
            }
        }
        Vec::new()
    }

    /// Whether the citation resolves to at least one real test function.
    #[must_use]
    pub fn contains(&self, citation: &str) -> bool {
        !self.resolve(citation).is_empty()
    }

    /// Whether every resolved function is an event test (and at least one
    /// resolves).
    #[must_use]
    pub fn is_event_test(&self, citation: &str) -> bool {
        let resolved = self.resolve(citation);
        !resolved.is_empty() && resolved.iter().all(|test| test.event_test)
    }

    /// Event codes observed by the resolved test or tests.
    #[must_use]
    pub fn event_codes(&self, citation: &str) -> BTreeSet<u64> {
        self.resolve(citation)
            .into_iter()
            .flat_map(|test| test.event_codes.iter().copied())
            .collect()
    }

    /// Test body of one resolved function, used by checker tests.
    #[must_use]
    pub fn body(&self, citation: &str) -> Option<&str> {
        self.resolve(citation)
            .first()
            .map(|test| test.body.as_str())
    }
}

/// Every real test function's short name.
#[must_use]
pub fn function_names(root: &Path) -> BTreeSet<String> {
    TestIndex::load(root)
        .tests
        .into_iter()
        .map(|test| test.name)
        .collect()
}

/// Short names of tests whose body constructs or reads an event batch.
#[must_use]
pub fn event_test_names(root: &Path) -> BTreeSet<String> {
    TestIndex::load(root)
        .tests
        .into_iter()
        .filter(|test| test.event_test)
        .map(|test| test.name)
        .collect()
}

/// Event codes observed by each test, keyed by module-qualified test name.
#[must_use]
pub fn event_code_references(root: &Path) -> BTreeMap<String, BTreeSet<u64>> {
    TestIndex::load(root)
        .tests
        .into_iter()
        .filter(|test| !test.event_codes.is_empty())
        .map(|test| (test.qualified_name, test.event_codes))
        .collect()
}

#[derive(Debug, Clone)]
struct RawFunction {
    name: String,
    module_path: String,
    qualified_name: String,
    file: PathBuf,
    body: String,
    is_test: bool,
}

#[derive(Debug, Clone)]
struct ActiveFunction {
    name: String,
    module_path: String,
    qualified_name: String,
    file: PathBuf,
    body: String,
    is_test: bool,
    base_depth: usize,
    seen_open: bool,
}

#[derive(Debug, Default)]
struct LexState {
    block_comment_depth: usize,
    raw_string_hashes: Option<usize>,
    in_string: bool,
}

fn scan_functions(root: &Path) -> Vec<RawFunction> {
    let mut functions = Vec::new();
    for path in rust_files(root) {
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        scan_file(root, &path, &text, &mut functions);
    }
    functions
}

fn scan_file(root: &Path, path: &Path, text: &str, functions: &mut Vec<RawFunction>) {
    let base_module = file_module_path(root, path).unwrap_or_default();
    let mut module_stack: Vec<(usize, String)> = Vec::new();
    let mut pending_attributes: Vec<String> = Vec::new();
    let mut attribute_buffer = String::new();
    let mut attribute_depth: i32 = 0;
    let mut attribute_is_inner = false;
    let mut active: Option<ActiveFunction> = None;
    let mut brace_depth: usize = 0;
    let mut lex = LexState::default();

    for line in text.lines() {
        let code = sanitize_line(line, &mut lex);
        let trimmed = code.trim();

        if let Some(function) = active.as_mut() {
            function.body.push_str(&code);
            function.body.push('\n');
            if !function.seen_open && code.contains('{') {
                function.seen_open = true;
            }
            brace_depth = update_brace_depth(brace_depth, &code);
            if function.seen_open && brace_depth <= function.base_depth {
                let finished = active.take().expect("active function exists");
                functions.push(RawFunction {
                    name: finished.name,
                    module_path: finished.module_path,
                    qualified_name: finished.qualified_name,
                    file: finished.file,
                    body: finished.body,
                    is_test: finished.is_test,
                });
            }
            continue;
        }

        if attribute_depth > 0 {
            attribute_buffer.push('\n');
            attribute_buffer.push_str(trimmed);
            attribute_depth += bracket_delta(trimmed);
            if attribute_depth <= 0 {
                if !attribute_is_inner {
                    pending_attributes.push(std::mem::take(&mut attribute_buffer));
                } else {
                    attribute_buffer.clear();
                }
                attribute_depth = 0;
                attribute_is_inner = false;
            }
            continue;
        }

        if trimmed.starts_with("#![") {
            attribute_is_inner = true;
            attribute_buffer.clear();
            attribute_buffer.push_str(trimmed);
            attribute_depth = bracket_delta(trimmed);
            if attribute_depth <= 0 {
                attribute_buffer.clear();
                attribute_depth = 0;
                attribute_is_inner = false;
            }
            continue;
        }
        if trimmed.starts_with("#[") {
            attribute_buffer.clear();
            attribute_buffer.push_str(trimmed);
            attribute_depth = bracket_delta(trimmed);
            if attribute_depth <= 0 {
                pending_attributes.push(std::mem::take(&mut attribute_buffer));
                attribute_depth = 0;
            }
            continue;
        }
        if trimmed.is_empty() {
            continue;
        }

        let attributes = std::mem::take(&mut pending_attributes);
        let test_attribute = attributes
            .iter()
            .any(|attribute| is_test_attribute(attribute));
        if let Some((name, inline)) = parse_mod_name(trimmed) {
            if inline {
                module_stack.push((brace_depth, name));
            }
        } else if let Some(name) = parse_fn_signature(trimmed) {
            let mut module_path = base_module.clone();
            for (_, module) in &module_stack {
                if !module_path.is_empty() {
                    module_path.push_str("::");
                }
                module_path.push_str(module);
            }
            let qualified_name = if module_path.is_empty() {
                name.to_owned()
            } else {
                format!("{module_path}::{name}")
            };
            active = Some(ActiveFunction {
                name: name.to_owned(),
                module_path,
                qualified_name,
                file: path.to_path_buf(),
                body: format!("{code}\n"),
                is_test: test_attribute,
                base_depth: brace_depth,
                seen_open: code.contains('{'),
            });
        }

        brace_depth = update_brace_depth(brace_depth, &code);
        while module_stack
            .last()
            .is_some_and(|(open_depth, _)| brace_depth <= *open_depth)
        {
            module_stack.pop();
        }
        if let Some(function) = active.as_ref()
            && function.seen_open
            && brace_depth <= function.base_depth
        {
            let finished = active.take().expect("active function exists");
            functions.push(RawFunction {
                name: finished.name,
                module_path: finished.module_path,
                qualified_name: finished.qualified_name,
                file: finished.file,
                body: finished.body,
                is_test: finished.is_test,
            });
        }
    }
    if let Some(function) = active {
        functions.push(RawFunction {
            name: function.name,
            module_path: function.module_path,
            qualified_name: function.qualified_name,
            file: function.file,
            body: function.body,
            is_test: function.is_test,
        });
    }
}

fn file_module_path(root: &Path, path: &Path) -> Option<String> {
    let relative = path.strip_prefix(root).ok()?;
    let components: Vec<String> = relative
        .components()
        .map(|component| component.as_os_str().to_string_lossy().into_owned())
        .collect();
    if components.first().map(String::as_str) != Some("crates") || components.len() < 4 {
        return None;
    }
    let section = &components[2];
    if section != "src" && section != "tests" {
        return None;
    }
    let mut parts: Vec<String> = components[3..].to_vec();
    if let Some(last) = parts.last_mut()
        && let Some(stem) = last.strip_suffix(".rs")
    {
        *last = stem.to_owned();
    }
    if section == "src" {
        if matches!(
            parts.last().map(String::as_str),
            Some("lib" | "main" | "mod")
        ) {
            parts.pop();
        }
    } else if parts.last().map(String::as_str) == Some("mod") {
        parts.pop();
    }
    if parts.is_empty() {
        Some(String::new())
    } else {
        Some(parts.join("::"))
    }
}

fn update_brace_depth(mut depth: usize, code: &str) -> usize {
    for byte in code.bytes() {
        match byte {
            b'{' => depth += 1,
            b'}' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    depth
}

fn bracket_delta(text: &str) -> i32 {
    text.bytes().fold(0_i32, |delta, byte| match byte {
        b'[' => delta + 1,
        b']' => delta - 1,
        _ => delta,
    })
}

fn sanitize_line(line: &str, state: &mut LexState) -> String {
    let bytes = line.as_bytes();
    let mut out = String::with_capacity(line.len());
    let mut index = 0;
    while index < bytes.len() {
        if let Some(hashes) = state.raw_string_hashes {
            if bytes[index] == b'"' {
                let mut cursor = index + 1;
                let mut count = 0;
                while cursor < bytes.len() && count < hashes && bytes[cursor] == b'#' {
                    cursor += 1;
                    count += 1;
                }
                if count == hashes {
                    state.raw_string_hashes = None;
                    index = cursor;
                    continue;
                }
            }
            index += 1;
            continue;
        }
        if state.in_string {
            if bytes[index] == b'\\' {
                index += 2;
                continue;
            }
            if bytes[index] == b'"' {
                state.in_string = false;
            }
            index += 1;
            continue;
        }
        if state.block_comment_depth > 0 {
            if index + 1 < bytes.len() && bytes[index] == b'/' && bytes[index + 1] == b'*' {
                state.block_comment_depth += 1;
                index += 2;
                continue;
            }
            if index + 1 < bytes.len() && bytes[index] == b'*' && bytes[index + 1] == b'/' {
                state.block_comment_depth -= 1;
                index += 2;
                continue;
            }
            index += 1;
            continue;
        }
        if index + 1 < bytes.len() && bytes[index] == b'/' && bytes[index + 1] == b'/' {
            break;
        }
        if index + 1 < bytes.len() && bytes[index] == b'/' && bytes[index + 1] == b'*' {
            state.block_comment_depth = 1;
            index += 2;
            continue;
        }
        let previous_is_identifier =
            index > 0 && (bytes[index - 1].is_ascii_alphanumeric() || bytes[index - 1] == b'_');
        if (bytes[index] == b'r' || (bytes[index] == b'b' && bytes.get(index + 1) == Some(&b'r')))
            && !previous_is_identifier
        {
            let raw_start = if bytes[index] == b'r' {
                index + 1
            } else {
                index + 2
            };
            let mut cursor = raw_start;
            let mut hashes = 0;
            while cursor < bytes.len() && bytes[cursor] == b'#' {
                hashes += 1;
                cursor += 1;
            }
            if cursor < bytes.len() && bytes[cursor] == b'"' {
                state.raw_string_hashes = Some(hashes);
                index = cursor + 1;
                continue;
            }
        }
        if bytes[index] == b'"' {
            state.in_string = true;
            index += 1;
            continue;
        }
        if bytes[index] == b'\'' {
            if let Some(end) = char_literal_end(bytes, index) {
                index = end + 1;
                continue;
            }
            out.push('\'');
            index += 1;
            continue;
        }
        if bytes[index].is_ascii() {
            out.push(bytes[index] as char);
        } else {
            out.push(' ');
        }
        index += 1;
    }
    out
}

fn char_literal_end(bytes: &[u8], start: usize) -> Option<usize> {
    let next = *bytes.get(start + 1)?;
    if next == b'\\' {
        let mut cursor = start + 2;
        while cursor < bytes.len() && cursor <= start + 12 {
            if bytes[cursor] == b'\\' {
                cursor += 2;
                continue;
            }
            if bytes[cursor] == b'\'' {
                return Some(cursor);
            }
            cursor += 1;
        }
        return None;
    }
    let mut cursor = start + 1;
    while cursor < bytes.len() && cursor <= start + 5 {
        if bytes[cursor] == b'\'' {
            return Some(cursor);
        }
        cursor += 1;
    }
    None
}

fn parse_mod_name(code: &str) -> Option<(String, bool)> {
    let rest = strip_visibility(code);
    let rest = rest.strip_prefix("mod")?;
    if !rest
        .chars()
        .next()
        .is_some_and(|character| character.is_whitespace())
    {
        return None;
    }
    let rest = rest.trim_start();
    let end = rest
        .find(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
        .unwrap_or(rest.len());
    let name = &rest[..end];
    if name.is_empty() {
        return None;
    }
    let tail = rest[end..].trim_start();
    Some((name.to_owned(), tail.starts_with('{')))
}

fn parse_fn_signature(code: &str) -> Option<&str> {
    let mut rest = strip_visibility(code);
    loop {
        let before = rest;
        for keyword in ["async", "const", "unsafe", "default"] {
            if let Some(next) = strip_keyword(rest, keyword) {
                rest = next;
                break;
            }
        }
        if let Some(next) = strip_keyword(rest, "extern") {
            rest = next;
        }
        if rest == before {
            break;
        }
    }
    let rest = strip_keyword(rest, "fn")?;
    let end = rest
        .find(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
        .unwrap_or(rest.len());
    let name = &rest[..end];
    if name.is_empty() {
        return None;
    }
    let mut tail = rest[end..].trim_start();
    if tail.starts_with('<') {
        let mut depth = 0_i32;
        let mut cursor = 0;
        for (offset, character) in tail.char_indices() {
            match character {
                '<' => depth += 1,
                '>' => {
                    depth -= 1;
                    if depth == 0 {
                        cursor = offset + character.len_utf8();
                        break;
                    }
                }
                _ => {}
            }
        }
        if depth == 0 {
            tail = tail[cursor..].trim_start();
        }
    }
    tail.starts_with('(').then_some(name)
}

fn strip_visibility(mut code: &str) -> &str {
    code = code.trim_start();
    if let Some(rest) = code.strip_prefix("pub") {
        if rest.starts_with('(') {
            if let Some(end) = rest.find(')') {
                return rest[end + 1..].trim_start();
            }
        } else if rest
            .chars()
            .next()
            .is_some_and(|character| character.is_whitespace())
        {
            return rest.trim_start();
        }
    }
    code
}

fn strip_keyword<'a>(code: &'a str, keyword: &str) -> Option<&'a str> {
    let rest = code.strip_prefix(keyword)?;
    if rest
        .chars()
        .next()
        .is_some_and(|character| character.is_whitespace())
    {
        Some(rest.trim_start())
    } else {
        None
    }
}

fn is_test_attribute(attribute: &str) -> bool {
    let trimmed = attribute.trim();
    let content = trimmed
        .strip_prefix("#[")
        .and_then(|rest| rest.strip_suffix(']'))
        .unwrap_or(trimmed)
        .trim();
    let path = content.split('(').next().unwrap_or(content).trim();
    path.rsplit("::").next() == Some("test")
}

fn function_name_index(functions: &[RawFunction]) -> BTreeMap<String, Vec<usize>> {
    let mut index = BTreeMap::new();
    for (position, function) in functions.iter().enumerate() {
        index
            .entry(function.name.clone())
            .or_insert_with(Vec::new)
            .push(position);
    }
    index
}

fn body_content(body: &str) -> &str {
    body.split_once('{').map_or(body, |(_, content)| content)
}

fn statements(body: &str) -> Vec<String> {
    let content = body_content(body);
    let mut found = Vec::new();
    let mut current = String::new();
    for character in content.chars() {
        if character == ';' {
            if !current.trim().is_empty() {
                found.push(std::mem::take(&mut current));
            }
        } else {
            current.push(character);
        }
    }
    if !current.trim().is_empty() {
        found.push(current);
    }
    found
}

fn has_observation_marker(statement: &str) -> bool {
    statement
        .split(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
        .any(|token| {
            matches!(
                token,
                "EventRecord"
                    | "event_code"
                    | "event_codes"
                    | "events"
                    | "all_events"
                    | "occurred_bar_index"
                    | "available_bar_index"
            )
        })
}

fn observer_names(functions: &[RawFunction]) -> BTreeSet<String> {
    let mut observers = BTreeSet::new();
    let mut reverse: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut queue = Vec::new();
    for function in functions {
        let mut observed = false;
        for statement in statements(&function.body) {
            if has_observation_marker(&statement) {
                observed = true;
            }
            for called in called_functions(&statement) {
                reverse
                    .entry(called)
                    .or_default()
                    .insert(function.name.clone());
            }
        }
        if observed && observers.insert(function.name.clone()) {
            queue.push(function.name.clone());
        }
    }
    while let Some(name) = queue.pop() {
        if let Some(callers) = reverse.get(&name) {
            for caller in callers {
                if observers.insert(caller.clone()) {
                    queue.push(caller.clone());
                }
            }
        }
    }
    observers
}

fn helper_candidates(
    caller: usize,
    called: &str,
    functions: &[RawFunction],
    by_name: &BTreeMap<String, Vec<usize>>,
) -> Vec<usize> {
    let Some(candidates) = by_name.get(called) else {
        return Vec::new();
    };
    let caller = &functions[caller];
    let local: Vec<usize> = candidates
        .iter()
        .copied()
        .filter(|candidate| {
            let candidate = &functions[*candidate];
            candidate.file == caller.file && candidate.module_path == caller.module_path
        })
        .collect();
    if !local.is_empty() {
        return local;
    }
    let same_file: Vec<usize> = candidates
        .iter()
        .copied()
        .filter(|candidate| functions[*candidate].file == caller.file)
        .collect();
    if !same_file.is_empty() {
        return same_file;
    }
    // Resolve `super::*` helpers in the closest ancestor module.
    let mut caller_module = caller.module_path.as_str();
    while let Some((parent, _)) = caller_module.rsplit_once("::") {
        let matches: Vec<usize> = candidates
            .iter()
            .copied()
            .filter(|candidate| functions[*candidate].module_path == parent)
            .collect();
        if !matches.is_empty() {
            return matches;
        }
        caller_module = parent;
    }
    let root_matches: Vec<usize> = candidates
        .iter()
        .copied()
        .filter(|candidate| functions[*candidate].module_path.is_empty())
        .collect();
    if !root_matches.is_empty() {
        return root_matches;
    }
    if candidates.len() == 1 {
        candidates.clone()
    } else {
        Vec::new()
    }
}

fn expanded_function_bodies(
    root_index: usize,
    functions: &[RawFunction],
    by_name: &BTreeMap<String, Vec<usize>>,
) -> Vec<String> {
    let mut bodies = Vec::new();
    let mut visited = BTreeSet::new();
    let mut stack = vec![root_index];
    while let Some(index) = stack.pop() {
        if !visited.insert(index) {
            continue;
        }
        let body = functions[index].body.clone();
        let called_names = called_functions(&body);
        bodies.push(body);
        for called in called_names {
            if called == functions[root_index].name || called == functions[index].name {
                continue;
            }
            for candidate in helper_candidates(root_index, &called, functions, by_name) {
                if !visited.contains(&candidate) {
                    stack.push(candidate);
                }
            }
        }
    }
    bodies
}

fn observed_event_codes(
    expanded: &[String],
    codes: &BTreeMap<String, u64>,
    observers: &BTreeSet<String>,
) -> BTreeSet<u64> {
    let mut reached = BTreeSet::new();
    for body in expanded {
        for statement in statements(body) {
            let observed = has_observation_marker(&statement)
                || called_functions(&statement)
                    .iter()
                    .any(|called| observers.contains(called));
            if !observed {
                continue;
            }
            for token in statement
                .split(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
            {
                if let Some(code) = codes.get(token) {
                    reached.insert(*code);
                }
            }
        }
    }
    reached
}

fn event_codes(root: &Path) -> BTreeMap<String, u64> {
    let Ok(text) = fs::read_to_string(root.join("crates/quantrule-model/src/events/codes.rs"))
    else {
        return BTreeMap::new();
    };
    text.lines()
        .filter_map(|line| {
            let line = line.trim();
            let rest = line.strip_prefix("pub const ")?;
            let (name, rest) = rest.split_once(':')?;
            let value = rest.split('=').nth(1)?.trim().trim_end_matches(';');
            Some((name.trim().to_owned(), value.parse().ok()?))
        })
        .collect()
}

fn contains_identifier(text: &str, word: &str) -> bool {
    text.split(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
        .any(|token| token == word)
}

fn rust_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    collect(&root.join("crates"), &mut files);
    files.sort();
    files
}

fn collect(directory: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, found);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
}

fn called_functions(body: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut rest = body;
    while let Some(index) = rest.find('(') {
        let before = &rest[..index];
        let name: String = before
            .chars()
            .rev()
            .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        if !name.is_empty()
            && !name
                .chars()
                .next()
                .is_some_and(|character| character.is_ascii_digit())
        {
            let prefix = &before[..before.len() - name.len()];
            let direct = !prefix.ends_with('.') && !prefix.ends_with(':');
            if direct {
                found.insert(name);
            }
        }
        rest = &rest[index + 1..];
    }
    found
}

#[cfg(test)]
mod tests;
