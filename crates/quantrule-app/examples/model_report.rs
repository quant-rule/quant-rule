//! Research helper that runs the application model-report use case locally.
//!
//! The product shell no longer exposes a standalone `report model` command;
//! model bundles are normally published by the model service. This example
//! calls the same [`AppService::run_model_report`] use case directly so a
//! local `model_dev` research cell can generate deterministic, closed domain
//! model artifacts without a running stack. It computes no indicator itself
//! and writes exactly the artifact bytes the application service returns.

use std::env;
use std::path::PathBuf;

use quantrule_app::service::AppService;
use quantrule_app::stages::model::ModelReportRequest;

fn main() {
    let mut args = env::args().skip(1);
    let mut config: Option<PathBuf> = None;
    let mut spec: Option<PathBuf> = None;
    let mut out: Option<PathBuf> = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--config" => config = args.next().map(PathBuf::from),
            "--spec" => spec = args.next().map(PathBuf::from),
            "--out" => out = args.next().map(PathBuf::from),
            other => {
                eprintln!("unknown argument {other}");
                std::process::exit(2);
            }
        }
    }
    let Some(config) = config else {
        eprintln!("error: --config is required");
        std::process::exit(2);
    };
    let Some(out) = out else {
        eprintln!("error: --out is required");
        std::process::exit(2);
    };
    match AppService::run_model_report(&ModelReportRequest {
        config: &config,
        spec: spec.as_deref(),
        out: Some(&out),
    }) {
        Ok(bundle) => {
            println!("ok {} -> {}", bundle.path.display(), bundle.names.join(","));
        }
        Err(error) => {
            eprintln!("error: {error}");
            std::process::exit(1);
        }
    }
}
