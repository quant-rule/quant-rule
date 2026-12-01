//! The client contract and its deterministic generator.
//!
//! One JSON document names every command, option, positional, route binding,
//! response field, error, action, help topic, and browser control. The generator
//! renders both clients' tables, the legacy parity fixture, the contract hash,
//! and the generated command tables in the documentation. `contract check`
//! regenerates in memory and fails on any byte difference.

mod render;
mod validate;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::report::Diagnostic;

/// The contract path, relative to the repository root.
pub const CONTRACT_PATH: &str = "contracts/client-surface.json";
/// The generated Rust table.
pub const RUST_PATH: &str = "crates/quantrule-shell/src/command/generated.rs";
/// The generated TypeScript table.
pub const TS_PATH: &str = "apps/web/src/lib/generated/contract.ts";
/// The generated legacy parity fixture.
pub const SURFACE_PATH: &str = "tests/fixtures/client-parity/surface.json";
/// The generated API contract-hash constant.
pub const HASH_PATH: &str = "crates/quantrule-api/src/client_contract_hash.rs";
/// The README command table.
pub const README_PATH: &str = "README.md";
/// The architecture command registry.
pub const REGISTRY_PATH: &str = "docs/architecture/command-surface.md";
/// The manual command reference.
pub const MANUAL_PATH: &str = "docs/manual/09-command-reference.md";

const DOCS: [(&str, Table); 3] = [
    (README_PATH, Table::Readme),
    (REGISTRY_PATH, Table::Registry),
    (MANUAL_PATH, Table::Manual),
];

#[derive(Clone, Copy)]
enum Table {
    Readme,
    Registry,
    Manual,
}

/// One rendered artifact.
struct Artifact {
    path: &'static str,
    contents: String,
}

/// Run `qr-governance contract`.
///
/// Usage:
///
/// ```text
/// qr-governance contract generate [--write] [--root <path>]
/// qr-governance contract check [--root <path>]
/// ```
#[must_use]
pub fn run(args: &[String]) -> ExitCode {
    match execute(args) {
        Ok(code) => ExitCode::from(code),
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn execute(args: &[String]) -> Result<u8, String> {
    let Some(command) = args.first().map(String::as_str) else {
        return Err(String::from("contract needs generate or check"));
    };
    let mut write = false;
    let mut root = PathBuf::from(".");
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--write" => write = true,
            "--root" => {
                index += 1;
                root = PathBuf::from(
                    args.get(index)
                        .ok_or_else(|| String::from("--root needs a path"))?,
                );
            }
            other => return Err(format!("unknown argument {other}")),
        }
        index += 1;
    }
    match command {
        "check" => check_command(&root),
        "generate" => generate_command(&root, write),
        other => Err(format!("unknown contract command {other}")),
    }
}

fn check_command(root: &Path) -> Result<u8, String> {
    let diagnostics = check(root);
    if diagnostics.is_empty() {
        let value = load_contract(root)?;
        println!(
            "contract ok: {} commands, {} views, {} errors",
            value
                .get("commands")
                .and_then(Value::as_array)
                .map_or(0, Vec::len),
            value
                .get("views")
                .and_then(Value::as_object)
                .map_or(0, serde_json::Map::len),
            value
                .get("errors")
                .and_then(Value::as_array)
                .map_or(0, Vec::len),
        );
        Ok(0)
    } else {
        let mut report = crate::report::Report::default();
        report.diagnostics = diagnostics;
        report.sort();
        eprint!("{}", report.render());
        eprintln!("contract check failed: {} finding(s)", report.diagnostics.len());
        Ok(1)
    }
}

fn generate_command(root: &Path, write: bool) -> Result<u8, String> {
    let value = load_contract(root)?;
    let expected = validate::shell_registry(root)?;
    let errors = validate::validate(&value, expected.as_deref(), root);
    if !errors.is_empty() {
        for error in errors {
            eprintln!("error: contract: {error}");
        }
        return Ok(1);
    }
    let artifacts = artifacts(root, &value)?;
    if write {
        for artifact in &artifacts {
            let path = root.join(artifact.path);
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)
                    .map_err(|error| format!("cannot create {}: {error}", parent.display()))?;
            }
            fs::write(&path, &artifact.contents)
                .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
            println!("wrote {}", artifact.path);
        }
        return Ok(0);
    }
    let mut stale = false;
    for artifact in &artifacts {
        match fs::read_to_string(root.join(artifact.path)) {
            Ok(existing) if existing == artifact.contents => {}
            Ok(existing) => {
                stale = true;
                let line = first_difference(&existing, &artifact.contents);
                eprintln!(
                    "error: {} is stale; run `qr-governance contract generate --write` (first difference at line {line})",
                    artifact.path
                );
            }
            Err(_) => {
                stale = true;
                eprintln!(
                    "error: {} is missing; run `qr-governance contract generate --write`",
                    artifact.path
                );
            }
        }
    }
    Ok(u8::from(stale))
}

/// Check the contract and every generated artifact.
#[must_use]
pub fn check(root: &Path) -> Vec<Diagnostic> {
    let path = root.join(CONTRACT_PATH);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(_) => {
            return vec![Diagnostic::path(
                "contract",
                &path,
                root,
                "the client contract is missing",
            )];
        }
    };
    let value: Value = match serde_json::from_str(&text) {
        Ok(value) => value,
        Err(error) => {
            return vec![Diagnostic::path(
                "contract",
                &path,
                root,
                format!("the client contract is not JSON: {error}"),
            )];
        }
    };
    let expected = match validate::shell_registry(root) {
        Ok(expected) => expected,
        Err(error) => {
            return vec![Diagnostic::path("contract", &path, root, error)];
        }
    };
    let errors = validate::validate(&value, expected.as_deref(), root);
    if !errors.is_empty() {
        return errors
            .into_iter()
            .map(|error| Diagnostic::path("contract", &path, root, error))
            .collect();
    }
    let artifacts = match artifacts(root, &value) {
        Ok(artifacts) => artifacts,
        Err(error) => {
            return vec![Diagnostic::path("contract", &path, root, error)];
        }
    };
    let mut diagnostics = Vec::new();
    for artifact in artifacts {
        let artifact_path = root.join(artifact.path);
        match fs::read_to_string(&artifact_path) {
            Ok(existing) if existing == artifact.contents => {}
            Ok(existing) => {
                let line = first_difference(&existing, &artifact.contents);
                diagnostics.push(Diagnostic::line(
                    "contract",
                    &artifact_path,
                    root,
                    line,
                    format!(
                        "the generated artifact is stale; run `qr-governance contract generate --write`"
                    ),
                ));
            }
            Err(_) => diagnostics.push(Diagnostic::path(
                "contract",
                &artifact_path,
                root,
                "the generated artifact is missing; run `qr-governance contract generate --write`",
            )),
        }
    }
    diagnostics
}

fn load_contract(root: &Path) -> Result<Value, String> {
    let path = root.join(CONTRACT_PATH);
    let text = fs::read_to_string(&path)
        .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    serde_json::from_str(&text).map_err(|error| format!("cannot parse {}: {error}", path.display()))
}

fn artifacts(root: &Path, value: &Value) -> Result<Vec<Artifact>, String> {
    let hash = contract_hash(value)?;
    let mut artifacts = vec![
        Artifact {
            path: RUST_PATH,
            contents: render::generated_rust(value, &hash)?,
        },
        Artifact {
            path: TS_PATH,
            contents: render::generated_ts(value, &hash)?,
        },
        Artifact {
            path: SURFACE_PATH,
            contents: render::legacy_surface(value)?,
        },
        Artifact {
            path: HASH_PATH,
            contents: render::client_contract_hash(&hash),
        },
    ];
    for (path, table) in DOCS {
        let document = fs::read_to_string(root.join(path))
            .map_err(|error| format!("cannot read {path}: {error}"))?;
        let table = match table {
            Table::Readme => render::readme_table(value)?,
            Table::Registry => render::registry_table(value)?,
            Table::Manual => render::manual_table(value)?,
        };
        artifacts.push(Artifact {
            path,
            contents: render::replace_table(&document, &table),
        });
    }
    Ok(artifacts)
}

/// The SHA-256 of the canonical contract plus its schema line.
///
/// The canonical form sorts every object key and omits a `contract_hash` field,
/// so the hash cannot include itself. The schema line is the first line of the
/// hash input; a second reader can reproduce the value without the generator.
///
/// # Errors
///
/// Returns a message when the contract has no schema string.
pub fn contract_hash(value: &Value) -> Result<String, String> {
    let schema = value
        .get("schema")
        .and_then(Value::as_str)
        .ok_or_else(|| String::from("the contract has no schema"))?;
    let mut canonical = String::new();
    canonical_json(value, &mut canonical);
    let input = format!("{schema}\n{canonical}\n");
    let digest = Sha256::digest(input.as_bytes());
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    Ok(format!("sha256:{hex}"))
}

fn canonical_json(value: &Value, out: &mut String) {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(value) => out.push_str(if *value { "true" } else { "false" }),
        Value::Number(value) => out.push_str(&value.to_string()),
        Value::String(value) => {
            out.push_str(&serde_json::to_string(value).unwrap_or_default());
        }
        Value::Array(values) => {
            out.push('[');
            for (index, value) in values.iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                canonical_json(value, out);
            }
            out.push(']');
        }
        Value::Object(values) => {
            let mut keys: Vec<&String> = values.keys().collect();
            keys.sort();
            out.push('{');
            for (index, key) in keys.into_iter().enumerate() {
                if index > 0 {
                    out.push(',');
                }
                out.push_str(&serde_json::to_string(key).unwrap_or_default());
                out.push(':');
                canonical_json(&values[key], out);
            }
            out.push('}');
        }
    }
}

fn first_difference(left: &str, right: &str) -> usize {
    left.lines()
        .zip(right.lines())
        .position(|(left, right)| left != right)
        .map_or(1, |index| index + 1)
}

/// The number of commands in a contract, for callers that report coverage.
///
/// # Errors
///
/// Returns a message when the contract has no command array.
pub fn command_count(value: &Value) -> Result<usize, String> {
    value
        .get("commands")
        .and_then(Value::as_array)
        .map(Vec::len)
        .ok_or_else(|| String::from("the contract has no commands"))
}

/// The command names in contract order.
///
/// # Errors
///
/// Returns a message when the contract has no command array or a name is not a
/// string.
pub fn command_names(value: &Value) -> Result<Vec<String>, String> {
    value
        .get("commands")
        .and_then(Value::as_array)
        .ok_or_else(|| String::from("the contract has no commands"))?
        .iter()
        .map(|command| {
            command
                .get("name")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| String::from("a command has no name"))
        })
        .collect()
}

/// The unique routes the contract claims, as `METHOD /path`.
///
/// # Errors
///
/// Returns a message when an operation is malformed.
pub fn routes(value: &Value) -> Result<Vec<String>, String> {
    let mut routes = BTreeSet::new();
    for command in value
        .get("commands")
        .and_then(Value::as_array)
        .ok_or_else(|| String::from("the contract has no commands"))?
    {
        for operation in command
            .get("ops")
            .and_then(Value::as_array)
            .ok_or_else(|| String::from("a command has no ops"))?
        {
            let method = operation
                .get("method")
                .and_then(Value::as_str)
                .ok_or_else(|| String::from("an operation has no method"))?;
            if method == "LOCAL" {
                continue;
            }
            let path = operation
                .get("path")
                .and_then(Value::as_str)
                .ok_or_else(|| String::from("an operation has no path"))?;
            routes.insert(format!("{method} {path}"));
        }
    }
    Ok(routes.into_iter().collect())
}

#[cfg(test)]
mod tests;
