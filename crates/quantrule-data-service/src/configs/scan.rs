//! Scan the read-only repository mount for run configs.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use quantrule_api::{ConfigOrigin, Digest};
use quantrule_app::config::{RUN_SCHEMA_V5, RunConfig};
use serde_json::Value;

use crate::configs::ConfigRecord;

/// Why the repository mount could not be scanned.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanError(pub String);

impl std::fmt::Display for ScanError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ScanError {}

/// Read every readable `run.json` under the root and validate it.
///
/// The order is sorted by path, so the same mount always produces the same
/// records. A valid config is hashed over its five files; an invalid one is
/// hashed over its run file so it can still be listed and fixed. A file that
/// cannot be read is skipped with a warning, so one broken config does not hide
/// every config that is still readable.
///
/// # Errors
///
/// Returns [`ScanError`] only when the root directory itself cannot be read.
pub fn scan(root: &Path, now: &str) -> Result<Vec<ConfigRecord>, ScanError> {
    let mut paths = find_runs(root)?;
    paths.sort();
    let mut records = Vec::with_capacity(paths.len());
    for path in &paths {
        match record(root, path, now, ConfigOrigin::Repository) {
            Ok(record) => records.push(record),
            Err(error) => {
                tracing::warn!(
                    path = %path.display(),
                    %error,
                    "skipping an unreadable run config"
                );
            }
        }
    }
    Ok(records)
}

fn find_runs(root: &Path) -> Result<Vec<PathBuf>, ScanError> {
    let root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let mut found = Vec::new();
    let mut stack = vec![root.clone()];
    while let Some(directory) = stack.pop() {
        let entries = match std::fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(error) if directory == root => {
                return Err(ScanError(format!("read {}: {error}", directory.display())));
            }
            Err(error) => {
                tracing::warn!(
                    path = %directory.display(),
                    %error,
                    "skipping an unreadable config directory"
                );
                continue;
            }
        };
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(error) if directory == root => return Err(ScanError(error.to_string())),
                Err(error) => {
                    tracing::warn!(
                        path = %directory.display(),
                        %error,
                        "skipping an unreadable config directory entry"
                    );
                    continue;
                }
            };
            let path = entry.path();
            let metadata = match std::fs::symlink_metadata(&path) {
                Ok(metadata) => metadata,
                Err(error) => {
                    tracing::warn!(
                        path = %path.display(),
                        %error,
                        "skipping an unreadable config entry"
                    );
                    continue;
                }
            };
            if metadata.file_type().is_symlink() {
                tracing::warn!(
                    path = %path.display(),
                    "skipping a symlinked config entry"
                );
                continue;
            }
            if metadata.is_dir() {
                stack.push(path);
            } else if path.file_name().is_some_and(|name| name == "run.json") {
                found.push(path);
            }
        }
    }
    Ok(found)
}

pub(crate) fn record(
    root: &Path,
    path: &Path,
    now: &str,
    origin: ConfigOrigin,
) -> Result<ConfigRecord, ScanError> {
    let body = std::fs::read_to_string(path).map_err(|error| ScanError(error.to_string()))?;
    let name = path
        .strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/");

    match RunConfig::load(path) {
        Ok(config) => {
            let digest = hash_files(&config)?;
            let files = bundle_files(&body, &config);
            Ok(ConfigRecord {
                config_id: id(&digest),
                name,
                origin,
                valid: true,
                message: None,
                config_hash: Some(digest),
                body,
                files,
                created_at: now.to_owned(),
            })
        }
        Err(error) => {
            if is_v5(&body) {
                return match RunConfig::load_v5_references(path) {
                    Ok((hash, _references)) => {
                        if let Err(cross) = quantrule_app::config::validate_v5_data_model(path) {
                            return Ok(invalid(name, origin, body, now, cross.to_string()));
                        }
                        let digest =
                            Digest::parse(&hash).map_err(|error| ScanError(error.to_string()))?;
                        Ok(ConfigRecord {
                            config_id: id(&digest),
                            name,
                            origin,
                            valid: true,
                            message: None,
                            config_hash: Some(digest),
                            body: body.clone(),
                            files: bundle_files_v5(&body, path),
                            created_at: now.to_owned(),
                        })
                    }
                    Err(v5_error) => Ok(invalid(name, origin, body, now, v5_error.to_string())),
                };
            }
            Ok(invalid(name, origin, body, now, error.to_string()))
        }
    }
}

pub(crate) fn is_v5(body: &str) -> bool {
    serde_json::from_str::<Value>(body)
        .ok()
        .and_then(|value| {
            value
                .get("schema")
                .and_then(Value::as_str)
                .map(str::to_owned)
        })
        .is_some_and(|schema| schema == RUN_SCHEMA_V5)
}

fn bundle_files_v5(body: &str, path: &Path) -> BTreeMap<String, String> {
    let value: Value = serde_json::from_str(body).unwrap_or(Value::Null);
    let base = path.parent().unwrap_or_else(|| Path::new("."));
    let mut files = BTreeMap::from([("run.json".to_owned(), body.to_owned())]);
    for key in ["data", "model"] {
        let Some(relative) = value.get(key).and_then(Value::as_str) else {
            continue;
        };
        if let Ok(content) = std::fs::read_to_string(base.join(relative)) {
            files.insert(relative.to_owned(), content);
        }
    }
    files
}

fn invalid(
    name: String,
    origin: ConfigOrigin,
    body: String,
    now: &str,
    message: String,
) -> ConfigRecord {
    let digest = Digest::sha256(body.as_bytes());
    ConfigRecord {
        config_id: id(&digest),
        name,
        origin,
        valid: false,
        message: Some(message),
        config_hash: None,
        body: body.clone(),
        files: BTreeMap::from([("run.json".to_owned(), body)]),
        created_at: now.to_owned(),
    }
}

fn bundle_files(body: &str, config: &RunConfig) -> BTreeMap<String, String> {
    let value: serde_json::Value = serde_json::from_str(body).unwrap_or(serde_json::Value::Null);
    let mut files = BTreeMap::from([("run.json".to_owned(), body.to_owned())]);
    let mut pairs: Vec<(&str, Option<&PathBuf>)> = vec![
        ("data", Some(&config.paths.data)),
        ("model", Some(&config.paths.model)),
        ("execution", config.paths.execution.as_ref()),
        ("portfolio", config.paths.portfolio.as_ref()),
    ];
    if let Some(strategy) = &config.paths.strategy {
        pairs.push(("strategy", Some(strategy)));
    }
    for (key, path) in pairs {
        let Some(path) = path else {
            continue;
        };
        let Some(relative) = value.get(key).and_then(|value| value.as_str()) else {
            continue;
        };
        if let Ok(content) = std::fs::read_to_string(path) {
            files.insert(relative.to_owned(), content);
        }
    }
    files
}

/// The catalog's `config_hash` is the app loader's identity.
///
/// Recomputing the files here would be a second definition; a v5 identity also
/// covers the pack and signal hashes, which this scanner does not hold. The
/// loader has already read and validated every referenced file.
fn hash_files(config: &RunConfig) -> Result<Digest, ScanError> {
    Digest::parse(&config.config_hash).map_err(|error| ScanError(error.to_string()))
}

fn id(digest: &Digest) -> String {
    format!("cfg_{}", &digest.as_hex()[..12])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/config")
    }

    #[test]
    fn the_scan_is_ordered_and_finds_both_runs() {
        let records = scan(&root(), "2026-11-13T00:00:00Z").expect("scan");
        let names: Vec<&str> = records.iter().map(|record| record.name.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "invalid/run.json",
                "valid/run.json",
                "valid-v4/run.json",
                "valid-v5/run.json"
            ]
        );
    }

    #[test]
    fn a_valid_run_carries_a_hash() {
        let records = scan(&root(), "2026-11-13T00:00:00Z").expect("scan");
        let valid = records
            .iter()
            .find(|record| record.name == "valid/run.json")
            .expect("valid");
        assert!(valid.valid);
        assert!(valid.message.is_none());
        assert!(valid.config_hash.is_some());
        assert!(valid.config_id.starts_with("cfg_"));
        assert_eq!(valid.files.len(), 5);
        assert!(valid.files.contains_key("run.json"));
        assert!(valid.files.contains_key("data.json"));

        // The app's `RunConfig` and the catalog must name the same identity.
        let config = RunConfig::load(&root().join("valid/run.json")).expect("the valid config");
        assert_eq!(
            config.config_hash,
            valid
                .config_hash
                .as_ref()
                .expect("the catalog hash")
                .to_string()
        );

        let v4 = records
            .iter()
            .find(|record| record.name == "valid-v4/run.json")
            .expect("v4");
        assert!(v4.valid);
        assert_eq!(v4.files.len(), 6);
        assert!(v4.files.contains_key("strategy.json"));

        let v5 = records
            .iter()
            .find(|record| record.name == "valid-v5/run.json")
            .expect("v5");
        assert!(v5.valid);
        assert!(v5.config_hash.is_some());
        assert_eq!(v5.files.len(), 3);
        assert!(v5.files.contains_key("run.json"));
        assert!(v5.files.contains_key("data.json"));
        assert!(v5.files.contains_key("model.json"));
        assert!(!v5.files.contains_key("strategy.json"));
    }

    #[test]
    #[cfg(unix)]
    fn a_symlinked_config_is_not_scanned() {
        let target = std::env::temp_dir().join(format!(
            "quantrule-scan-symlink-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("the clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&target).expect("the temporary root");
        std::os::unix::fs::symlink(root().join("valid-v4"), target.join("linked"))
            .expect("the symlink");
        let records = scan(&target, "2026-11-13T00:00:00Z").expect("scan");
        assert!(records.is_empty(), "a symlinked config was catalogued");
        let _ = std::fs::remove_dir_all(&target);
    }

    fn copy_tree(source: &Path, target: &Path) {
        std::fs::create_dir_all(target).expect("create the copy");
        for entry in std::fs::read_dir(source).expect("read the source") {
            let entry = entry.expect("the source entry");
            let path = entry.path();
            let destination = target.join(entry.file_name());
            if path.is_dir() {
                copy_tree(&path, &destination);
            } else {
                std::fs::copy(&path, &destination).expect("copy the file");
            }
        }
    }

    #[test]
    fn the_config_hash_covers_a_strategy_change() {
        let source = root().join("valid-v4");
        let target = std::env::temp_dir().join(format!(
            "quantrule-scan-strategy-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("the clock")
                .as_nanos()
        ));
        copy_tree(&source, &target);
        let before = scan(&target, "2026-11-13T00:00:00Z").expect("scan")[0]
            .config_hash
            .clone()
            .expect("the original hash");
        let original = RunConfig::load(&target.join("run.json")).expect("the original config");
        let strategy = target.join("strategy.json");
        let mut text = std::fs::read_to_string(&strategy).expect("the strategy");
        text.push('\n');
        std::fs::write(&strategy, text).expect("write the changed strategy");
        let after = scan(&target, "2026-11-13T00:00:00Z").expect("scan")[0]
            .config_hash
            .clone()
            .expect("the changed hash");
        assert_ne!(before, after);

        // The model-input identity survives a strategy-only change.
        let changed = RunConfig::load(&target.join("run.json")).expect("the changed config");
        assert_eq!(original.model_input_hash, changed.model_input_hash);

        // A model-config change moves it.
        let model = target.join("model.json");
        let mut model_text = std::fs::read_to_string(&model).expect("the model config");
        model_text.push('\n');
        std::fs::write(&model, model_text).expect("write the changed model");
        let model_changed = RunConfig::load(&target.join("run.json")).expect("the model change");
        assert_ne!(original.model_input_hash, model_changed.model_input_hash);
        std::fs::remove_dir_all(&target).expect("remove the copy");
    }

    #[test]
    fn an_invalid_run_names_its_missing_file() {
        let records = scan(&root(), "2026-11-13T00:00:00Z").expect("scan");
        let invalid = records
            .iter()
            .find(|record| record.name == "invalid/run.json")
            .expect("invalid");
        assert!(!invalid.valid);
        assert!(invalid.config_hash.is_none());
        let message = invalid.message.as_deref().expect("message");
        assert!(message.contains("missing-data.json"), "{message}");
    }

    #[test]
    fn the_same_mount_gives_the_same_records() {
        assert_eq!(
            scan(&root(), "2026-11-13T00:00:00Z").expect("first"),
            scan(&root(), "2026-11-13T00:00:00Z").expect("second")
        );
    }

    fn temp_target(label: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "quantrule-scan-{label}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("the clock")
                .as_nanos()
        ))
    }

    #[test]
    fn an_unreadable_config_does_not_hide_the_readable_ones() {
        let target = temp_target("unreadable");
        copy_tree(&root(), &target);
        std::fs::create_dir_all(target.join("unreadable")).expect("the broken directory");
        // Invalid UTF-8 makes `read_to_string` fail without depending on file
        // permissions, which a root-owned test process would bypass.
        std::fs::write(target.join("unreadable/run.json"), [0xff, 0xfe])
            .expect("the broken run file");

        let records = scan(&target, "2026-11-13T00:00:00Z").expect("scan");
        let names: Vec<&str> = records.iter().map(|record| record.name.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "invalid/run.json",
                "valid/run.json",
                "valid-v4/run.json",
                "valid-v5/run.json"
            ]
        );
        std::fs::remove_dir_all(&target).expect("remove the copy");
    }

    #[test]
    fn a_v5_fallback_checks_the_data_model_ladder() {
        let target = temp_target("v5-cross");
        copy_tree(&root(), &target);
        let data_path = target.join("valid-v5/data.json");
        let mut data: Value =
            serde_json::from_str(&std::fs::read_to_string(&data_path).expect("data"))
                .expect("data json");
        data["available_timeframes"] = serde_json::json!(["1m", "5m", "15m", "1h", "4h"]);
        std::fs::write(&data_path, serde_json::to_string(&data).expect("data text"))
            .expect("write the cross-invalid data");

        let records = scan(&target, "2026-11-13T00:00:00Z").expect("scan");
        let v5 = records
            .iter()
            .find(|record| record.name == "valid-v5/run.json")
            .expect("the v5 record");
        assert!(
            !v5.valid,
            "a v5 fallback must not accept a timeframe over the model ceiling"
        );
        assert!(
            v5.message
                .as_deref()
                .is_some_and(|message| message.contains("model ceiling")),
            "{:?}",
            v5.message
        );
        std::fs::remove_dir_all(&target).expect("remove the copy");
    }

    #[test]
    fn a_v5_fallback_rejects_a_missing_model_id() {
        let target = temp_target("v5-model-id");
        copy_tree(&root(), &target);
        let run_path = target.join("valid-v5/run.json");
        let mut run: Value =
            serde_json::from_str(&std::fs::read_to_string(&run_path).expect("run"))
                .expect("run json");
        run.as_object_mut().expect("run object").remove("model_id");
        std::fs::write(&run_path, serde_json::to_string(&run).expect("run text"))
            .expect("write the run without model_id");

        let records = scan(&target, "2026-11-13T00:00:00Z").expect("scan");
        let v5 = records
            .iter()
            .find(|record| record.name == "valid-v5/run.json")
            .expect("the v5 record");
        assert!(!v5.valid, "a missing model_id must not be catalogued valid");
        let loader = RunConfig::load_v5_references(&run_path)
            .expect_err("the structural loader rejects a missing model_id");
        assert_eq!(v5.message.as_deref(), Some(loader.to_string().as_str()));
        std::fs::remove_dir_all(&target).expect("remove the copy");
    }

    #[test]
    fn a_v5_fallback_rejects_a_model_timeframe_outside_the_data_ladder() {
        let target = temp_target("v5-model-timeframes");
        copy_tree(&root(), &target);
        let run_path = target.join("valid-v5/run.json");
        let mut run: Value =
            serde_json::from_str(&std::fs::read_to_string(&run_path).expect("run"))
                .expect("run json");
        run["model_timeframes"] = serde_json::json!(["1m", "5m", "15m", "4h"]);
        std::fs::write(&run_path, serde_json::to_string(&run).expect("run text"))
            .expect("write the run with an invalid model ladder");

        let records = scan(&target, "2026-11-13T00:00:00Z").expect("scan");
        let v5 = records
            .iter()
            .find(|record| record.name == "valid-v5/run.json")
            .expect("the v5 record");
        assert!(
            !v5.valid,
            "a model_timeframes entry outside the data ladder must not be catalogued valid"
        );
        let loader = RunConfig::load_v5_references(&run_path)
            .expect_err("the structural loader rejects the model ladder");
        assert_eq!(v5.message.as_deref(), Some(loader.to_string().as_str()));
        std::fs::remove_dir_all(&target).expect("remove the copy");
    }
}
