//! The evaluation-only diagnostics neither enter the signal path nor the
//! decision/command contracts.

use std::fs;
use std::path::{Path, PathBuf};

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace root")
        .to_path_buf()
}

fn rust_files(directory: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(directory) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, found);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            found.push(path);
        }
    }
}

#[test]
fn evaluation_diagnostics_are_absent_from_signal_and_client_contract_paths() {
    let root = workspace_root();
    let forbidden = [
        "evaluation::",
        "DistributionSummary",
        "StatisticalProtocol",
        "transition_diagnostics",
        "overdispersion_index",
        "markov_diagnostics",
        "bootstrap_mean_interval",
        "zero_inflation_summary",
        "mixture_summary",
        "empirical_cdf",
        "adjust_p_values",
    ];
    let paths = [
        "crates/quantrule-model/src",
        "crates/quantrule-backtest/src",
        "crates/quantrule-strategy-service/src",
        "crates/quantrule-app/src",
        "crates/quantrule-api/src",
        "crates/quantrule-gateway/src",
    ];
    let mut violations = Vec::new();
    for relative in paths {
        let mut files = Vec::new();
        rust_files(&root.join(relative), &mut files);
        for file in files {
            let Ok(text) = fs::read_to_string(&file) else {
                continue;
            };
            for token in forbidden {
                if text.contains(token) {
                    violations.push(format!("{}: {token}", file.display()));
                }
            }
        }
    }
    assert!(violations.is_empty(), "evaluation leakage: {violations:?}");
}

#[test]
fn evaluation_crate_is_not_a_dependency_of_signal_or_strategy_crates() {
    let root = workspace_root();
    for relative in [
        "crates/quantrule-model/Cargo.toml",
        "crates/quantrule-backtest/Cargo.toml",
        "crates/quantrule-strategy-service/Cargo.toml",
        "crates/quantrule-gateway/Cargo.toml",
        "crates/quantrule-api/Cargo.toml",
    ] {
        let text = fs::read_to_string(root.join(relative)).expect("manifest");
        assert!(
            !text.contains("quantrule-research"),
            "{relative} links quantrule-research"
        );
    }
}
