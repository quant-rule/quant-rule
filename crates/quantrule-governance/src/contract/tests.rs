//! Tests for the client contract and generator.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};

use super::render;
use super::{artifacts, check, command_count, contract_hash, validate};

static TEMP: AtomicU64 = AtomicU64::new(0);

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn contract() -> Value {
    let text = fs::read_to_string(root().join(super::CONTRACT_PATH)).expect("contract");
    serde_json::from_str(&text).expect("contract JSON")
}

fn expected() -> Vec<(String, String)> {
    validate::shell_registry(&root())
        .expect("registry")
        .expect("the shell registry is present")
}

fn errors(value: &Value) -> Vec<String> {
    validate::validate(value, Some(&expected()), &root())
}

fn assert_rejected(value: &Value, needle: &str) {
    let found = errors(value);
    assert!(
        found.iter().any(|message| message.contains(needle)),
        "expected {needle:?} in {found:#?}"
    );
}

fn temp_root(name: &str) -> PathBuf {
    let id = TEMP.fetch_add(1, Ordering::Relaxed);
    let path =
        std::env::temp_dir().join(format!("qr-contract-{}-{}-{name}", std::process::id(), id));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(&path).expect("temp root");
    path
}

#[test]
fn two_generations_are_byte_identical() {
    let value = contract();
    let first = artifacts(&root(), &value).expect("first generation");
    let second = artifacts(&root(), &value).expect("second generation");
    assert_eq!(first.len(), second.len());
    for (left, right) in first.iter().zip(second.iter()) {
        assert_eq!(left.path, right.path);
        assert_eq!(left.contents, right.contents, "{} differs", left.path);
    }
}

#[test]
fn an_unknown_lookup_source_is_refused() {
    let mut value = contract();
    let command = value["commands"]
        .as_array_mut()
        .expect("commands")
        .iter_mut()
        .find(|command| command["id"] == json!("run.submit"))
        .expect("run.submit");
    let option = command["options"]
        .as_array_mut()
        .expect("options")
        .iter_mut()
        .find(|option| option["name"] == json!("model-artifact"))
        .expect("model-artifact");
    option["lookup"] = json!("not-a-source");
    assert_rejected(&value, "lookup");
}

#[test]
fn every_command_has_one_effect() {
    let value = contract();
    for command in value["commands"].as_array().expect("commands") {
        let effect = command["effect"].as_str().expect("effect");
        assert!(
            ["read", "create", "modify", "delete"].contains(&effect),
            "{} has unknown effect {effect}",
            command["name"]
        );
    }
}

#[test]
fn a_missing_effect_is_rejected() {
    let mut value = contract();
    value["commands"][0]
        .as_object_mut()
        .expect("command")
        .remove("effect");
    assert_rejected(&value, "unknown effect");
}

#[test]
fn every_command_has_one_preview_surface() {
    let value = contract();
    for command in value["commands"].as_array().expect("commands") {
        let preview = command["preview"].as_str().expect("preview");
        assert!(
            ["none", "form", "confirmation"].contains(&preview),
            "{} has unknown preview {preview}",
            command["name"]
        );
    }
}

#[test]
fn a_missing_preview_is_rejected() {
    let mut value = contract();
    value["commands"][0]
        .as_object_mut()
        .expect("command")
        .remove("preview");
    assert_rejected(&value, "unknown preview");
}

#[test]
fn a_read_with_a_form_preview_is_rejected() {
    let mut value = contract();
    value["commands"][0]["preview"] = json!("form");
    assert_rejected(&value, "is read but its preview is");
}

#[test]
fn a_create_without_a_non_get_operation_is_rejected() {
    let mut value = contract();
    value["commands"][0]["effect"] = json!("create");
    assert_rejected(&value, "has no non-GET operation");
}

#[test]
fn a_delete_without_a_delete_operation_is_rejected() {
    let mut value = contract();
    value["commands"][5]["effect"] = json!("delete");
    assert_rejected(&value, "has no DELETE operation");
}

#[test]
fn a_read_with_a_delete_operation_is_rejected() {
    let mut value = contract();
    let command = value["commands"]
        .as_array_mut()
        .expect("commands")
        .iter_mut()
        .find(|command| command["id"] == json!("stage.delete"))
        .expect("stage.delete");
    command["effect"] = json!("read");
    assert_rejected(&value, "reaches a DELETE operation");
}

#[test]
fn an_unknown_field_direction_is_refused() {
    let mut value = contract();
    let field = value["views"]["RunMetrics"]["fields"]
        .as_array_mut()
        .expect("fields")
        .iter_mut()
        .find(|field| field["name"] == json!("total_return"))
        .expect("total_return");
    field["direction"] = json!("sideways");
    assert_rejected(&value, "direction");
}

#[test]
fn the_contract_covers_every_command_and_every_command_has_a_browser_binding() {
    let value = contract();
    assert_eq!(command_count(&value).expect("commands"), 101);
    for command in value["commands"].as_array().expect("commands") {
        for field in ["section", "component", "control", "test_id"] {
            assert!(
                command["browser"][field]
                    .as_str()
                    .is_some_and(|value| !value.is_empty()),
                "{} has no browser {field}",
                command["name"]
            );
        }
        assert!(
            !command["notes"].as_array().expect("notes").is_empty(),
            "{} has no notes",
            command["name"]
        );
    }
}

#[test]
fn the_contract_hash_is_stable() {
    let value = contract();
    let first = contract_hash(&value).expect("hash");
    let second = contract_hash(&value).expect("hash");
    assert_eq!(first, second);
    assert!(first.starts_with("sha256:"));
    assert_eq!(first.len(), "sha256:".len() + 64);
}

#[test]
fn a_fake_command_is_rejected() {
    let mut value = contract();
    value["commands"][0]["name"] = json!("fake command");
    assert_rejected(&value, "the shell registry does not implement");
}

#[test]
fn a_duplicate_command_id_is_rejected() {
    let mut value = contract();
    value["commands"][1]["id"] = value["commands"][0]["id"].clone();
    assert_rejected(&value, "is listed twice");
}

#[test]
fn a_duplicate_command_name_is_rejected() {
    let mut value = contract();
    value["commands"][1]["name"] = value["commands"][0]["name"].clone();
    assert_rejected(&value, "is listed twice");
}

#[test]
fn a_duplicate_test_id_is_rejected() {
    let mut value = contract();
    value["commands"][1]["browser"]["test_id"] = value["commands"][0]["browser"]["test_id"].clone();
    assert_rejected(&value, "is listed twice");
}

#[test]
fn a_missing_option_binding_is_rejected() {
    let mut value = contract();
    let command = value["commands"]
        .as_array_mut()
        .expect("commands")
        .iter_mut()
        .find(|command| command["name"] == json!("run list"))
        .expect("run list");
    command["ops"][0]["query"] = json!([]);
    assert_rejected(&value, "is not bound to an operation");
}

#[test]
fn a_missing_body_binding_is_rejected() {
    let mut value = contract();
    let command = value["commands"]
        .as_array_mut()
        .expect("commands")
        .iter_mut()
        .find(|command| command["name"] == json!("run submit"))
        .expect("run submit");
    command["ops"][0]["body"] = json!([]);
    assert_rejected(&value, "is not bound to an operation");
}

#[test]
fn a_missing_field_is_rejected() {
    let mut value = contract();
    value["views"]["RunDetail"]["fields"] = json!([]);
    assert_rejected(&value, "has no fields");
}

#[test]
fn a_field_without_a_type_is_rejected() {
    let mut value = contract();
    value["views"]["RunDetail"]["fields"][0]
        .as_object_mut()
        .expect("field")
        .remove("type");
    assert_rejected(&value, "unknown type");
}

#[test]
fn a_missing_view_is_rejected() {
    let mut value = contract();
    value["commands"][0]["response"] = json!("MissingView");
    value["commands"][0]["view"] = json!("MissingView");
    assert_rejected(&value, "names missing");
}

#[test]
fn a_missing_route_is_rejected() {
    let mut value = contract();
    value["commands"][0]["ops"][0]["path"] = json!("");
    assert_rejected(&value, "malformed path");
}

#[test]
fn a_missing_error_is_rejected() {
    let mut value = contract();
    value["commands"][0]["errors"] = json!(["nope.error"]);
    assert_rejected(&value, "names missing error");
}

#[test]
fn a_missing_action_is_rejected() {
    let mut value = contract();
    value["commands"][0]["actions"] = json!(["jump"]);
    assert_rejected(&value, "names missing action");
}

#[test]
fn a_missing_browser_component_is_rejected() {
    let mut value = contract();
    value["commands"][0]["browser"]["component"] = json!("MissingPanel.svelte");
    assert_rejected(&value, "names missing component");
}

#[test]
fn an_exception_or_waiver_is_rejected() {
    for key in ["exceptions", "waivers"] {
        let mut value = contract();
        value[key] = json!([]);
        assert_rejected(&value, "unsupported top-level field");
    }
}

#[test]
fn an_unapproved_presentation_only_entry_is_rejected() {
    let mut value = contract();
    value["presentation_only"][0]["id"] = json!("simulation.chart.pixels");
    assert_rejected(&value, "is not approved");
}

#[test]
fn a_presentation_only_entry_without_approval_is_rejected() {
    let mut value = contract();
    value["presentation_only"][0]["approver"] = json!("the agent");
    assert_rejected(&value, "is not approved by the human");
}

#[test]
fn a_stale_generated_artifact_is_rejected() {
    let value = contract();
    let temp = temp_root("stale");
    fs::create_dir_all(temp.join("contracts")).expect("contracts");
    fs::write(
        temp.join(super::CONTRACT_PATH),
        serde_json::to_string_pretty(&value).expect("contract"),
    )
    .expect("contract");
    for document in [super::README_PATH, super::REGISTRY_PATH, super::MANUAL_PATH] {
        let path = temp.join(document);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("docs");
        }
        fs::write(
            &path,
            "# Document\n\n<!-- BEGIN GENERATED COMMAND TABLE -->\n<!-- END GENERATED COMMAND TABLE -->\n",
        )
        .expect("document");
    }
    for artifact in artifacts(&temp, &value).expect("generation") {
        let path = temp.join(artifact.path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("parent");
        }
        fs::write(path, artifact.contents).expect("artifact");
    }
    let generated = temp.join(super::RUST_PATH);
    let mut text = fs::read_to_string(&generated).expect("generated");
    text.push_str("\n// stale\n");
    fs::write(&generated, text).expect("stale artifact");
    let diagnostics = check(&temp);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("stale")),
        "{diagnostics:#?}"
    );
    let _ = fs::remove_dir_all(temp);
}

#[test]
fn the_generated_rust_file_compiles() {
    let value = contract();
    let hash = contract_hash(&value).expect("hash");
    let source = render::generated_rust(&value, &hash).expect("rust");
    let temp = temp_root("rust");
    let path = temp.join("generated.rs");
    fs::write(&path, source).expect("rust source");
    let output = temp.join("generated.rmeta");
    let status = Command::new("rustc")
        .arg("--edition")
        .arg("2021")
        .arg("--crate-type")
        .arg("lib")
        .arg("--emit")
        .arg("metadata")
        .arg("-o")
        .arg(&output)
        .arg(&path)
        .output()
        .expect("rustc is available");
    assert!(
        status.status.success(),
        "rustc failed: {}",
        String::from_utf8_lossy(&status.stderr)
    );
    let _ = fs::remove_dir_all(temp);
}

#[test]
fn the_generated_typescript_exports_the_contract() {
    let value = contract();
    let hash = contract_hash(&value).expect("hash");
    let source = render::generated_ts(&value, &hash).expect("typescript");
    for item in [
        "export type CommandId",
        "export const COMMANDS",
        "export const VIEWS",
        "export const ERRORS",
        "export const ACTIONS",
        "export const HELP_TOPICS",
        "export const CONTRACT_HASH",
        "export function commandById",
    ] {
        assert!(source.contains(item), "missing {item}");
    }
    assert!(!source.contains(": any"), "the generated types use any");
    assert!(
        !source.contains(" as any"),
        "the generated types cast to any"
    );
}

#[test]
fn the_generated_docs_name_every_command() {
    let value = contract();
    let readme = render::readme_table(&value).expect("readme");
    let registry = render::registry_table(&value).expect("registry");
    let manual = render::manual_table(&value).expect("manual");
    for command in value["commands"].as_array().expect("commands") {
        let name = command["name"].as_str().expect("name");
        assert!(readme.contains(&format!("| `{name}` |")), "README {name}");
        assert!(
            registry.contains(&format!("| `{name}` | Implemented |")),
            "registry {name}"
        );
        assert!(manual.contains(&format!("| `{name}` |")), "manual {name}");
    }
}

#[test]
fn the_legacy_surface_projects_every_command() {
    let value = contract();
    let text = render::legacy_surface(&value).expect("surface");
    let surface: Value = serde_json::from_str(&text).expect("surface JSON");
    assert_eq!(surface["schema"], json!("quantrule.client-surface/v1"));
    assert_eq!(
        surface["commands"].as_array().map(Vec::len),
        Some(101),
        "surface command count"
    );
    assert_eq!(surface["exceptions"], json!([]));
    assert_eq!(surface["waivers"], json!([]));
    for command in value["commands"].as_array().expect("commands") {
        let name = command["name"].as_str().expect("name");
        let row = surface["commands"]
            .as_array()
            .expect("surface commands")
            .iter()
            .find(|row| row["name"] == json!(name))
            .expect("surface row");
        let options: Vec<&str> = command["options"]
            .as_array()
            .expect("options")
            .iter()
            .filter_map(|option| option["name"].as_str())
            .collect();
        let projected: Vec<&str> = row["options"]
            .as_array()
            .expect("row options")
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert_eq!(options, projected, "{name}");
    }
}

#[test]
fn the_hash_file_and_generated_tables_embed_the_same_hash() {
    let value = contract();
    let hash = contract_hash(&value).expect("hash");
    let rust = render::generated_rust(&value, &hash).expect("rust");
    let ts = render::generated_ts(&value, &hash).expect("ts");
    let hash_file = render::client_contract_hash(&hash);
    assert!(rust.contains(&hash));
    assert!(ts.contains(&hash));
    assert!(hash_file.contains(&hash));
}

#[test]
fn the_contract_has_no_clock_or_random_metadata() {
    let value = contract();
    let object = value.as_object().expect("object");
    for key in object.keys() {
        assert_ne!(key, "generated_at");
        assert_ne!(key, "generated");
        assert_ne!(key, "timestamp");
        assert_ne!(key, "random");
        assert_ne!(key, "nonce");
    }
}
