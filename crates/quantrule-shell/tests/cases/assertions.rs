//! Shared assertions for the printed-output tests.

use std::process::Output;

pub(crate) fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout is UTF-8")
}

/// Stdout without the shared rich header and footer.
///
/// The header/footer is a separate contract with its own test; the command
/// tests keep asserting the command body and the exact `--json` bytes.
pub(crate) fn body(output: &Output) -> String {
    let text = stdout(output);
    let mut lines: Vec<&str> = text.lines().collect();
    if lines
        .first()
        .is_some_and(|line| line.starts_with("QUANTRULE / "))
    {
        lines.drain(0..3);
    }
    while lines
        .last()
        .is_some_and(|line| line.starts_with("NEXT ") || line.starts_with("HELP "))
    {
        lines.pop();
    }
    if lines.is_empty() {
        return String::new();
    }
    let mut body = lines.join("\n");
    if text.ends_with('\n') {
        body.push('\n');
    }
    body
}

pub(crate) fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr is UTF-8")
}

pub(crate) fn assert_success(output: &Output) {
    assert!(
        output.status.success(),
        "expected success, got {:?}; stderr: {}",
        output.status.code(),
        stderr(output)
    );
}

pub(crate) fn assert_failure(output: &Output) {
    assert!(
        !output.status.success(),
        "expected failure; stdout: {}",
        stdout(output)
    );
}
