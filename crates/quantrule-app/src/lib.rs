//! The QuantRule application service.
//!
//! The application service is the shared use-case boundary for every service
//! adapter. The data, model, backtest, and strategy services call the same
//! workspace, dataset, run configuration, model-run, export, and pipeline-stage
//! operations here. The browser and command shell reach them through the
//! gateway; neither client computes a use case itself.
//!
//! The engine crates remain pure. This crate owns file access, path resolution,
//! and orchestration, and returns explicit errors that name the failing input.
//! Research memory is not part of this crate; the evidence service owns it.
//!
//! # Examples
//!
//! ```
//! use std::path::Path;
//! use quantrule_app::service::AppService;
//!
//! let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
//! let service = AppService::open(&root).expect("the repository workspace opens");
//! let summary = service
//!     .check_run(&root.join("config/examples/btcusd-2024/run.json"))
//!     .expect("the example run is valid");
//! assert_eq!(summary.name, "btcusd-2024");
//! ```

#![forbid(unsafe_code)]
#![recursion_limit = "512"]

pub mod artifact;
pub mod config;
pub mod csv;
pub mod dataset;
pub mod date;
pub mod error;
pub mod export;
pub mod fingerprint;
pub mod model_orchestration;
pub mod pack;
pub mod pipeline;
pub mod service;
pub mod signal;
pub mod stages;
pub mod workspace;
