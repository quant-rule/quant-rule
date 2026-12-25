//! The `improvement` command: feasibility preflight and cleanup scan.

use std::path::Path;
use std::process::ExitCode;

mod claim_decision;
mod cleanup;
mod evaluation_bundle;
mod evidence;
mod feasibility;
mod index;
mod manifest;
mod model_cell;
pub mod model_characterization;
mod model_claim;
mod model_condition;
mod model_eval;
mod model_path;
mod model_prediction;
mod path_validation;
mod report;
pub(crate) mod store;
mod validation;

/// Run `qr-governance improvement`.
///
/// Usage:
///
/// ```text
/// qr-governance improvement feasibility --strategy <path> --data <path> --cost-bps <bps>
/// qr-governance improvement cleanup --check [--paths ...] [--exclude ...] [--terms-only]
/// qr-governance improvement model-claim --bundle NAME=DIR --claim-id <id> --out <dir>
/// qr-governance improvement evaluation-bundle --source NAME=DIR --out <dir>
/// qr-governance improvement claim-decision --claim-id <id> --event <event> --date <date> --actor <actor> --predictive-status <status> --write
/// qr-governance improvement model-characterization --protocol <json> --observations <json> --out <dir>
/// qr-governance improvement model-characterization-v2 --protocol <json> --manifest <json> --bundle INSTRUMENT=YEAR:DIR --out <dir>
/// ```
#[must_use]
pub fn run(args: &[String]) -> ExitCode {
    let Some(command) = args.first().map(String::as_str) else {
        eprintln!("usage: qr-governance improvement <feasibility|cleanup> ...");
        return ExitCode::from(2);
    };
    match command {
        "feasibility" => feasibility_command(&args[1..]),
        "evidence" => evidence_command(&args[1..]),
        "index" => index_command(&args[1..]),
        "validate" => validate_command(&args[1..]),
        "model-condition" => match model_condition::run(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::FAILURE
            }
        },
        "model-cell" => match model_cell::run(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::FAILURE
            }
        },
        "evaluation-bundle" => match evaluation_bundle::run(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::FAILURE
            }
        },
        "model-prediction" => match model_prediction::run(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::FAILURE
            }
        },
        "claim-decision" => match claim_decision::run(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::FAILURE
            }
        },
        "model-claim" => match model_claim::run(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::FAILURE
            }
        },
        "path-validation" => match path_validation::run(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::FAILURE
            }
        },
        "model-characterization" => match model_characterization::run_cli(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::FAILURE
            }
        },
        "model-characterization-v2" => match model_characterization::v2::run_cli(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::FAILURE
            }
        },
        "model-path" => match model_path::run(&args[1..]) {
            Ok(()) => ExitCode::SUCCESS,
            Err(error) => {
                eprintln!("error: {error}");
                ExitCode::FAILURE
            }
        },
        "cleanup" => cleanup_command(&args[1..]),
        other => {
            eprintln!("error: unknown improvement command {other}");
            ExitCode::from(2)
        }
    }
}

fn feasibility_command(args: &[String]) -> ExitCode {
    let mut strategy = None;
    let mut data = None;
    let mut cost_bps = None;
    let mut max_bars = feasibility::DEFAULT_MAX_BARS;
    let mut out = None;
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--strategy" => strategy = value(args, &mut index, "--strategy"),
            "--data" => data = value(args, &mut index, "--data"),
            "--cost-bps" => {
                let Some(raw) = value(args, &mut index, "--cost-bps") else {
                    return ExitCode::from(2);
                };
                match raw.parse::<f64>() {
                    Ok(raw) => cost_bps = Some(raw),
                    Err(_) => {
                        eprintln!("error: --cost-bps must be a number");
                        return ExitCode::from(2);
                    }
                }
            }
            "--max-bars" => {
                let Some(raw) = value(args, &mut index, "--max-bars") else {
                    return ExitCode::from(2);
                };
                match raw.parse::<usize>() {
                    Ok(raw) => max_bars = raw,
                    Err(_) => {
                        eprintln!("error: --max-bars must be an integer");
                        return ExitCode::from(2);
                    }
                }
            }
            "--out" => out = value(args, &mut index, "--out"),
            other => {
                eprintln!("error: unknown argument {other}");
                return ExitCode::from(2);
            }
        }
        index += 1;
    }
    let (Some(strategy), Some(data), Some(cost_bps)) = (strategy, data, cost_bps) else {
        eprintln!("error: --strategy, --data, and --cost-bps are required");
        return ExitCode::from(2);
    };
    let strategy = expand(&strategy);
    let data = expand(&data);
    let strategy = Path::new(&strategy);
    let data = Path::new(&data);
    let loaded_strategy = match feasibility::load_strategy(strategy) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(2);
        }
    };
    let loaded_data = match feasibility::load_data(data) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(2);
        }
    };
    let report = match feasibility::evaluate(&loaded_strategy, &loaded_data, cost_bps, max_bars) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::from(2);
        }
    };
    if let Some(out) = out {
        let out = expand(&out);
        match feasibility::write_report(&report, Path::new(&out)) {
            Ok(path) => println!("report: {}", path.display()),
            Err(error) => {
                eprintln!("error: {error}");
                return ExitCode::from(2);
            }
        }
    }
    println!("{}", feasibility::format_report(&report));
    if report.verdict == "pass" {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn evidence_command(args: &[String]) -> ExitCode {
    let Some(run_dir) = args.first() else {
        eprintln!("error: evidence needs a run directory");
        return ExitCode::FAILURE;
    };
    match evidence::run(Path::new(run_dir)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn index_command(args: &[String]) -> ExitCode {
    let mut root = None;
    let mut repo_root = Path::new(".").to_path_buf();
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--root" => {
                let Some(value) = value(args, &mut index, "--root") else {
                    return ExitCode::from(2);
                };
                root = Some(Path::new(&value).to_path_buf());
            }
            "--repo-root" => {
                let Some(value) = value(args, &mut index, "--repo-root") else {
                    return ExitCode::from(2);
                };
                repo_root = Path::new(&value).to_path_buf();
            }
            other => {
                eprintln!("error: unknown argument {other}");
                return ExitCode::from(2);
            }
        }
        index += 1;
    }
    let Some(root) = root else {
        eprintln!("error: index needs --root");
        return ExitCode::from(2);
    };
    match index::build(&root, &repo_root) {
        Ok(count) => {
            println!("indexed {count} run(s) from {}", root.display());
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn validate_command(args: &[String]) -> ExitCode {
    let Some(manifest_path) = args.first() else {
        eprintln!("error: validate needs a manifest path");
        return ExitCode::from(2);
    };
    let mut repo_root = Path::new(".").to_path_buf();
    let mut index = 1;
    while index < args.len() {
        match args[index].as_str() {
            "--repo-root" => {
                let Some(value) = value(args, &mut index, "--repo-root") else {
                    return ExitCode::from(2);
                };
                repo_root = Path::new(&value).to_path_buf();
            }
            other => {
                eprintln!("error: unknown argument {other}");
                return ExitCode::from(2);
            }
        }
        index += 1;
    }
    let path = Path::new(manifest_path);
    if !path.is_file() {
        eprintln!("error: manifest not found: {}", path.display());
        return ExitCode::FAILURE;
    }
    let manifest = match store::read_json(path) {
        Ok(value) => value,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::FAILURE;
        }
    };
    let errors = manifest::validate(&manifest, &repo_root);
    if !errors.is_empty() {
        for error in errors {
            eprintln!("error: {error}");
        }
        return ExitCode::FAILURE;
    }
    let run_id = manifest
        .get("run_id")
        .and_then(serde_json::Value::as_str)
        .unwrap_or("");
    println!("ok {run_id}");
    ExitCode::SUCCESS
}

fn cleanup_command(args: &[String]) -> ExitCode {
    let mut check = false;
    let mut paths = vec!["docs".to_owned(), "README.md".to_owned(), "data".to_owned()];
    let mut excludes = Vec::new();
    let mut terms_only = false;
    let mut root = ".".to_owned();
    let mut index = 0;
    while index < args.len() {
        match args[index].as_str() {
            "--check" => check = true,
            "--terms-only" => terms_only = true,
            "--paths" => {
                let values = values(args, &mut index, "--paths");
                if values.is_empty() {
                    return ExitCode::from(2);
                }
                paths = values;
            }
            "--exclude" => {
                let values = values(args, &mut index, "--exclude");
                if values.is_empty() {
                    return ExitCode::from(2);
                }
                excludes = values;
            }
            "--root" => {
                let Some(value) = value(args, &mut index, "--root") else {
                    return ExitCode::from(2);
                };
                root = value;
            }
            other => {
                eprintln!("error: unknown argument {other}");
                return ExitCode::from(2);
            }
        }
        index += 1;
    }
    if !check {
        eprintln!("error: --check is required; this command only reports, it never deletes");
        return ExitCode::from(2);
    }
    let options = cleanup::Options {
        root: Path::new(&root).to_path_buf(),
        paths,
        excludes,
        terms_only,
    };
    ExitCode::from(cleanup::run(&options))
}

fn value(args: &[String], index: &mut usize, name: &str) -> Option<String> {
    *index += 1;
    let value = args.get(*index).cloned();
    if value.is_none() {
        eprintln!("error: {name} needs a value");
    }
    value
}

fn values(args: &[String], index: &mut usize, name: &str) -> Vec<String> {
    let mut values = Vec::new();
    while *index + 1 < args.len() && !args[*index + 1].starts_with("--") {
        *index += 1;
        values.push(args[*index].clone());
    }
    if values.is_empty() {
        eprintln!("error: {name} needs at least one value");
    }
    values
}

fn expand(value: &str) -> String {
    if let Some(rest) = value.strip_prefix("~/")
        && let Ok(home) = std::env::var("HOME")
    {
        return format!("{home}/{rest}");
    }
    value.to_owned()
}

#[cfg(test)]
mod tests {
    use std::process::ExitCode;

    use super::run;

    #[test]
    fn the_retired_run_current_command_is_unknown() {
        // The retired command accepted a manifest path. Passing one makes this
        // guard fail on the pre-retirement tree, which tried to load the file
        // and exited 1, while the current dispatch rejects the name with 2.
        assert_eq!(
            run(&["run-current".to_owned(), "retired-run.json".to_owned()]),
            ExitCode::from(2)
        );
    }
}
