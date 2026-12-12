//! Check that both renderers use the shared semantic token vocabulary.
//!
//! The values remain renderer-specific; the role vocabulary is the contract.
//! A token missing from `app.css`, or a semantic role missing from the shell
//! palette, is drift even if the other renderer still works.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::report::Diagnostic;

const SCHEMA: &str = "quantrule.design-tokens/v1";
const GROUPS: [&str; 11] = [
    "surfaces", "text", "borders", "focus", "status", "metric", "charts", "spacing", "type",
    "shape", "motion",
];
const CLI_ROLES: [&str; 7] = [
    "neutral",
    "positive",
    "negative",
    "caution",
    "info",
    "cost",
    "evaluation",
];

/// Check the shared token file against both renderers.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let path = root.join("contracts/design-tokens.json");
    let Ok(text) = fs::read_to_string(&path) else {
        return vec![Diagnostic::path(
            "design-tokens",
            &path,
            root,
            "the design token file is missing",
        )];
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return vec![Diagnostic::path(
            "design-tokens",
            &path,
            root,
            "the design token file is not JSON",
        )];
    };
    let mut diagnostics = Vec::new();
    if value.get("schema").and_then(Value::as_str) != Some(SCHEMA) {
        diagnostics.push(Diagnostic::path(
            "design-tokens",
            &path,
            root,
            format!("the token schema is not {SCHEMA}"),
        ));
    }
    let Some(gui) = value.get("gui").and_then(Value::as_object) else {
        diagnostics.push(Diagnostic::path(
            "design-tokens",
            &path,
            root,
            "the token file has no gui object",
        ));
        return diagnostics;
    };
    let mut seen = BTreeSet::new();
    for group in GROUPS {
        let Some(tokens) = gui.get(group).and_then(Value::as_array) else {
            diagnostics.push(Diagnostic::path(
                "design-tokens",
                &path,
                root,
                format!("the token group {group:?} is missing"),
            ));
            continue;
        };
        if tokens.is_empty() {
            diagnostics.push(Diagnostic::path(
                "design-tokens",
                &path,
                root,
                format!("the token group {group:?} is empty"),
            ));
        }
        for token in tokens {
            let Some(token) = token.as_str() else {
                diagnostics.push(Diagnostic::path(
                    "design-tokens",
                    &path,
                    root,
                    format!("the token group {group:?} has a non-string member"),
                ));
                continue;
            };
            if !token.starts_with("--") {
                diagnostics.push(Diagnostic::path(
                    "design-tokens",
                    &path,
                    root,
                    format!("the token {token:?} is not a CSS custom property"),
                ));
            }
            if !seen.insert(token.to_owned()) {
                diagnostics.push(Diagnostic::path(
                    "design-tokens",
                    &path,
                    root,
                    format!("the token {token:?} is listed twice"),
                ));
            }
        }
    }
    let Some(roles) = value
        .get("cli")
        .and_then(|cli| cli.get("roles"))
        .and_then(Value::as_array)
    else {
        diagnostics.push(Diagnostic::path(
            "design-tokens",
            &path,
            root,
            "the token file has no cli.roles array",
        ));
        return diagnostics;
    };
    let mut cli_roles = BTreeSet::new();
    for role in roles {
        let Some(role) = role.as_str() else {
            diagnostics.push(Diagnostic::path(
                "design-tokens",
                &path,
                root,
                "the cli.roles array has a non-string member",
            ));
            continue;
        };
        if !cli_roles.insert(role.to_owned()) {
            diagnostics.push(Diagnostic::path(
                "design-tokens",
                &path,
                root,
                format!("the CLI role {role:?} is listed twice"),
            ));
        }
    }
    let expected_roles: BTreeSet<String> =
        CLI_ROLES.iter().map(|role| (*role).to_owned()).collect();
    if cli_roles != expected_roles {
        diagnostics.push(Diagnostic::path(
            "design-tokens",
            &path,
            root,
            "the CLI roles do not match the seven semantic roles",
        ));
    }
    let css_path = root.join("apps/web/src/app.css");
    match fs::read_to_string(&css_path) {
        Ok(css) => {
            for token in &seen {
                if !css.contains(&format!("{token}:")) {
                    diagnostics.push(Diagnostic::path(
                        "design-tokens",
                        &css_path,
                        root,
                        format!("the GUI token {token:?} is not declared"),
                    ));
                }
            }
        }
        Err(_) => diagnostics.push(Diagnostic::path(
            "design-tokens",
            &css_path,
            root,
            "the GUI token sheet is missing",
        )),
    }
    let layout_path = root.join("crates/quantrule-shell/src/output/layout.rs");
    match fs::read_to_string(&layout_path) {
        Ok(layout) => {
            for role in CLI_ROLES {
                let variant = format!("Role::{}", capitalize(role));
                if !layout.contains(&variant) {
                    diagnostics.push(Diagnostic::path(
                        "design-tokens",
                        &layout_path,
                        root,
                        format!("the CLI role {role:?} is not mapped"),
                    ));
                }
            }
        }
        Err(_) => diagnostics.push(Diagnostic::path(
            "design-tokens",
            &layout_path,
            root,
            "the CLI layout is missing",
        )),
    }
    diagnostics
}

fn capitalize(value: &str) -> String {
    let mut chars = value.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;

    static FIXTURE: AtomicU64 = AtomicU64::new(0);

    fn fixture() -> std::path::PathBuf {
        let id = FIXTURE.fetch_add(1, Ordering::Relaxed);
        let root = std::env::temp_dir().join(format!(
            "qr-governance-design-tokens-{}-{id}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("contracts")).expect("contracts");
        fs::create_dir_all(root.join("apps/web/src")).expect("web");
        fs::create_dir_all(root.join("crates/quantrule-shell/src/output")).expect("shell");
        fs::write(
            root.join("contracts/design-tokens.json"),
            r#"{
  "schema": "quantrule.design-tokens/v1",
  "gui": {
    "surfaces": ["--bg"],
    "text": ["--text"],
    "borders": ["--line"],
    "focus": ["--focus"],
    "status": ["--ok"],
    "metric": ["--positive"],
    "charts": ["--chart-equity"],
    "spacing": ["--space-1"],
    "type": ["--mono"],
    "shape": ["--radius-1"],
    "motion": ["--motion-fast"]
  },
  "cli": {
    "roles": ["neutral", "positive", "negative", "caution", "info", "cost", "evaluation"]
  }
}"#,
        )
        .expect("tokens");
        fs::write(
            root.join("apps/web/src/app.css"),
            "--bg: #000;\n--text: #fff;\n--line: #333;\n--focus: #00f;\n--ok: #0f0;\n--positive: #0f0;\n--chart-equity: #00f;\n--space-1: 1px;\n--mono: monospace;\n--radius-1: 0;\n--motion-fast: 1ms;\n",
        )
        .expect("css");
        fs::write(
            root.join("crates/quantrule-shell/src/output/layout.rs"),
            "Role::Neutral\nRole::Positive\nRole::Negative\nRole::Caution\nRole::Info\nRole::Cost\nRole::Evaluation\n",
        )
        .expect("layout");
        root
    }

    #[test]
    fn a_missing_gui_token_is_reported() {
        let root = fixture();
        fs::write(root.join("apps/web/src/app.css"), "--bg: #000;\n").expect("css");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("GUI token"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_missing_cli_role_is_reported() {
        let root = fixture();
        fs::write(
            root.join("crates/quantrule-shell/src/output/layout.rs"),
            "Role::Neutral\n",
        )
        .expect("layout");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("CLI role"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn the_complete_fixture_passes() {
        let root = fixture();
        assert!(check(&root).is_empty());
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
