//! Check the cross-interface design-conformance fields.
//!
//! The contract validator proves one command is internally consistent. This
//! checker proves the fields that tie a command to both clients: an effect and
//! a preview classification, a browser control on a real panel, an example and
//! a documentation link, and a rendered preview surface for a form or a
//! confirmation. It does not judge visual quality or research presentation.

use std::collections::{BTreeSet, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::report::Diagnostic;

const CONTRACT: &str = "contracts/client-surface.json";
const EFFECTS: [&str; 4] = ["read", "create", "modify", "delete"];
const PREVIEWS: [&str; 3] = ["none", "form", "confirmation"];

/// Check the contract fields that must agree across the shell and the browser.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let path = root.join(CONTRACT);
    let Ok(text) = fs::read_to_string(&path) else {
        return vec![Diagnostic::path(
            "design-conformance",
            &path,
            root,
            "the client contract is missing",
        )];
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return vec![Diagnostic::path(
            "design-conformance",
            &path,
            root,
            "the client contract is not JSON",
        )];
    };
    let Some(commands) = value.get("commands").and_then(Value::as_array) else {
        return vec![Diagnostic::path(
            "design-conformance",
            &path,
            root,
            "the contract has no commands array",
        )];
    };
    let panels = panel_ids(&value);
    let mut diagnostics = Vec::new();
    for command in commands {
        check_command(root, &path, command, &panels, &mut diagnostics);
    }
    diagnostics
}

fn check_command(
    root: &Path,
    path: &Path,
    command: &Value,
    panels: &BTreeSet<String>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let name = command.get("name").and_then(Value::as_str).unwrap_or("");
    if name.is_empty() {
        diagnostics.push(Diagnostic::path(
            "design-conformance",
            path,
            root,
            "a command has no name",
        ));
        return;
    }
    let effect = command.get("effect").and_then(Value::as_str).unwrap_or("");
    if !EFFECTS.contains(&effect) {
        diagnostics.push(Diagnostic::path(
            "design-conformance",
            path,
            root,
            format!("the command {name:?} has no valid effect"),
        ));
    }
    let preview = command.get("preview").and_then(Value::as_str).unwrap_or("");
    if !PREVIEWS.contains(&preview) {
        diagnostics.push(Diagnostic::path(
            "design-conformance",
            path,
            root,
            format!("the command {name:?} has no valid preview classification"),
        ));
    }
    if effect == "read" && preview != "none" {
        diagnostics.push(Diagnostic::path(
            "design-conformance",
            path,
            root,
            format!("the read command {name:?} must use preview none"),
        ));
    }
    for field in ["example", "docs"] {
        if command
            .get(field)
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
        {
            diagnostics.push(Diagnostic::path(
                "design-conformance",
                path,
                root,
                format!("the command {name:?} has no {field}"),
            ));
        }
    }
    if let Some(docs) = command.get("docs").and_then(Value::as_str)
        && !root.join(docs).is_file()
    {
        diagnostics.push(Diagnostic::path(
            "design-conformance",
            path,
            root,
            format!("the command {name:?} names missing docs {docs:?}"),
        ));
    }
    let Some(browser) = command.get("browser").and_then(Value::as_object) else {
        diagnostics.push(Diagnostic::path(
            "design-conformance",
            path,
            root,
            format!("the command {name:?} has no browser binding"),
        ));
        return;
    };
    let mut section = "";
    for field in ["section", "component", "control", "test_id"] {
        match browser.get(field).and_then(Value::as_str) {
            Some(value) if !value.is_empty() => {
                if field == "section" {
                    section = value;
                }
            }
            _ => diagnostics.push(Diagnostic::path(
                "design-conformance",
                path,
                root,
                format!("the browser binding of command {name:?} has no {field}"),
            )),
        }
    }
    if !section.is_empty() && !panels.contains(section) {
        diagnostics.push(Diagnostic::path(
            "design-conformance",
            path,
            root,
            format!("the command {name:?} names missing panel guide {section:?}"),
        ));
    }
    let Some(component) = browser.get("component").and_then(Value::as_str) else {
        return;
    };
    if !root.join("apps/web/src/lib").join(component).is_file() {
        diagnostics.push(Diagnostic::path(
            "design-conformance",
            path,
            root,
            format!("the command {name:?} names missing component {component:?}"),
        ));
        return;
    }
    if !matches!(preview, "form" | "confirmation") {
        return;
    }
    if !has_preview_surface(root, component, preview) {
        diagnostics.push(Diagnostic::path(
            "design-conformance",
            path,
            root,
            format!("the command {name:?} declares preview {preview:?} but its component tree has no preview surface"),
        ));
    }
}

fn panel_ids(value: &Value) -> BTreeSet<String> {
    value
        .get("help_topics")
        .and_then(|topics| topics.get("panels"))
        .and_then(|panels| panels.get("entries"))
        .and_then(Value::as_array)
        .map(|entries| {
            entries
                .iter()
                .filter_map(|entry| entry.get("id").and_then(Value::as_str))
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn has_preview_surface(root: &Path, component: &str, preview: &str) -> bool {
    let library = root.join("apps/web/src/lib");
    let mut queue = VecDeque::from([component.to_owned()]);
    let mut seen = BTreeSet::new();
    let mut texts = Vec::new();
    while let Some(name) = queue.pop_front() {
        if !seen.insert(name.clone()) {
            continue;
        }
        let Ok(text) = fs::read_to_string(library.join(&name)) else {
            continue;
        };
        for import in svelte_imports(&text) {
            if !seen.contains(&import) {
                queue.push_back(import);
            }
        }
        texts.push(text);
    }
    match preview {
        "form" => texts
            .iter()
            .any(|text| text.contains("CommandPreview") || text.contains("<OptionForm")),
        "confirmation" => {
            let command_preview = texts.iter().any(|text| text.contains("CommandPreview"));
            let confirmation = texts.iter().any(|text| {
                text.contains("<ConfirmDialog")
                    && (text.contains("command=") || text.contains("command ="))
            });
            command_preview && confirmation
        }
        _ => true,
    }
}

fn svelte_imports(text: &str) -> Vec<String> {
    let mut imports = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with("import ") {
            continue;
        }
        let Some(start) = line.find("./") else {
            continue;
        };
        let rest = &line[start + 2..];
        let Some(end) = rest.find(".svelte") else {
            continue;
        };
        let name = format!("{}.svelte", &rest[..end]);
        if PathBuf::from(&name).file_name().is_some() {
            imports.push(name);
        }
    }
    imports
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use serde_json::json;

    use super::*;

    static FIXTURE: AtomicU64 = AtomicU64::new(0);

    fn fixture() -> PathBuf {
        let id = FIXTURE.fetch_add(1, Ordering::Relaxed);
        let root =
            std::env::temp_dir().join(format!("qr-design-conformance-{}-{id}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("contracts")).expect("contracts");
        fs::create_dir_all(root.join("apps/web/src/lib")).expect("web");
        fs::create_dir_all(root.join("docs/manual")).expect("docs");
        fs::write(
            root.join("docs/manual/09-command-reference.md"),
            "# Commands\n",
        )
        .expect("docs");
        let contract = json!({
            "schema": "quantrule.client-contract/v2",
            "commands": [
                {
                    "name": "sample",
                    "effect": "create",
                    "preview": "form",
                    "example": "quantrule sample",
                    "docs": "docs/manual/09-command-reference.md",
                    "browser": {
                        "section": "home",
                        "component": "Sample.svelte",
                        "control": "Sample form",
                        "test_id": "sample"
                    }
                }
            ],
            "help_topics": {
                "panels": { "entries": [{ "id": "home" }] }
            }
        });
        fs::write(
            root.join("contracts/client-surface.json"),
            serde_json::to_string_pretty(&contract).expect("json"),
        )
        .expect("contract");
        fs::write(
            root.join("apps/web/src/lib/Sample.svelte"),
            "<CommandPreview command={sampleSpec} values={{}} />\n",
        )
        .expect("component");
        root
    }

    #[test]
    fn the_complete_fixture_passes() {
        let root = fixture();
        assert!(check(&root).is_empty());
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_missing_effect_is_reported() {
        let root = fixture();
        let path = root.join("contracts/client-surface.json");
        let mut value: Value =
            serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("json");
        value["commands"][0]
            .as_object_mut()
            .expect("command")
            .remove("effect");
        fs::write(&path, serde_json::to_string_pretty(&value).expect("json")).expect("write");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("no valid effect"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_missing_browser_binding_is_reported() {
        let root = fixture();
        let path = root.join("contracts/client-surface.json");
        let mut value: Value =
            serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("json");
        value["commands"][0]
            .as_object_mut()
            .expect("command")
            .remove("browser");
        fs::write(&path, serde_json::to_string_pretty(&value).expect("json")).expect("write");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("no browser binding"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_missing_docs_file_is_reported() {
        let root = fixture();
        fs::remove_file(root.join("docs/manual/09-command-reference.md")).expect("docs");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("missing docs"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_missing_preview_is_reported() {
        let root = fixture();
        let path = root.join("contracts/client-surface.json");
        let mut value: Value =
            serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("json");
        value["commands"][0]
            .as_object_mut()
            .expect("command")
            .remove("preview");
        fs::write(&path, serde_json::to_string_pretty(&value).expect("json")).expect("write");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("preview classification"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_missing_panel_guide_is_reported() {
        let root = fixture();
        let path = root.join("contracts/client-surface.json");
        let mut value: Value =
            serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("json");
        value["help_topics"]["panels"]["entries"] = json!([]);
        fs::write(&path, serde_json::to_string_pretty(&value).expect("json")).expect("write");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("panel guide"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_form_without_a_preview_surface_is_reported() {
        let root = fixture();
        fs::write(
            root.join("apps/web/src/lib/Sample.svelte"),
            "<form></form>\n",
        )
        .expect("component");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("no preview surface"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_confirmation_without_a_command_preview_is_reported() {
        let root = fixture();
        let path = root.join("contracts/client-surface.json");
        let mut value: Value =
            serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("json");
        value["commands"][0]["preview"] = json!("confirmation");
        fs::write(&path, serde_json::to_string_pretty(&value).expect("json")).expect("write");
        // A standalone dialog component satisfies `<ConfirmDialog` but never
        // renders a CommandPreview or passes a command to it.
        fs::write(
            root.join("apps/web/src/lib/Sample.svelte"),
            "<ConfirmDialog open={true} title=\"x\" message=\"y\" onConfirm={() => {}} onCancel={() => {}} />\n",
        )
        .expect("component");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("no preview surface"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_confirmation_with_a_command_is_accepted() {
        let root = fixture();
        let path = root.join("contracts/client-surface.json");
        let mut value: Value =
            serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("json");
        value["commands"][0]["preview"] = json!("confirmation");
        fs::write(&path, serde_json::to_string_pretty(&value).expect("json")).expect("write");
        fs::write(
            root.join("apps/web/src/lib/Sample.svelte"),
            "<script>\n  import ConfirmDialog from \"./ConfirmDialog.svelte\";\n</script>\n<ConfirmDialog open={true} title=\"x\" message=\"y\" command={sampleSpec} previewValues={{}} onConfirm={() => {}} onCancel={() => {}} />\n",
        )
        .expect("component");
        fs::write(
            root.join("apps/web/src/lib/ConfirmDialog.svelte"),
            "<CommandPreview command={command} values={previewValues} />\n",
        )
        .expect("dialog");
        assert!(check(&root).is_empty());
        fs::remove_dir_all(&root).expect("cleanup");
    }

    #[test]
    fn a_read_with_a_form_preview_is_reported() {
        let root = fixture();
        let path = root.join("contracts/client-surface.json");
        let mut value: Value =
            serde_json::from_str(&fs::read_to_string(&path).expect("read")).expect("json");
        value["commands"][0]["effect"] = json!("read");
        fs::write(&path, serde_json::to_string_pretty(&value).expect("json")).expect("write");
        let diagnostics = check(&root);
        assert!(
            diagnostics
                .iter()
                .any(|diagnostic| diagnostic.message.contains("must use preview none"))
        );
        fs::remove_dir_all(&root).expect("cleanup");
    }
}
