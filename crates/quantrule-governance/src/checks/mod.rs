//! The Rust checker registry.
//!
//! Each checker is a pure read-only function of `--root`. The registry is the
//! one name-to-function map; `check --all` is the gate once every active checker
//! has a port.

pub mod adr_index;
pub mod architecture;
pub mod assessments;
pub mod audit_backlog;
pub mod board_permanence;
pub mod browser_routes;
pub mod build_context;
pub mod changelog;
pub mod claims;
pub mod client_docs;
pub mod client_parity;
pub mod command_count;
pub mod command_surface;
pub mod contract;
pub mod current_release;
pub mod design_conformance;
pub mod design_tokens;
pub mod doc_length;
pub mod event_emitters;
pub mod execution_plans;
pub mod file_size;
pub mod ha_matrix;
pub mod help_surface;
pub mod labels;
pub mod legacy;
pub mod links;
pub mod living_docs;
pub mod manual;
pub mod markdown;
pub mod model_contract_alignment;
pub mod model_contracts;
pub mod model_dates;
pub mod model_identity;
pub mod partitions;
pub mod port_parity;
pub mod private_keys;
pub mod programme_boundary;
pub mod py_guard;
pub mod reference_digests;
pub mod registry;
pub mod release_audit;
pub mod releases;
pub mod research_contracts;
pub mod research_protocol;
pub mod research_readiness;
pub mod rust_tests;
pub mod secret_scan;
pub mod status_records;
pub mod structure;
pub mod terms;
pub mod validation;
pub mod validation_v3;
pub mod verification;
pub mod verification_matrix;
pub mod version;
pub mod workflows;

use std::path::Path;

use crate::report::Report;

/// One registered checker.
pub struct Checker {
    /// Stable CLI name.
    pub name: &'static str,
    /// Checker function.
    pub run: fn(&Path) -> Vec<crate::report::Diagnostic>,
}

/// Every checker implemented in Rust so far.
pub const CHECKERS: &[Checker] = &[
    Checker {
        name: "adr-index",
        run: adr_index::check,
    },
    Checker {
        name: "architecture",
        run: architecture::check,
    },
    Checker {
        name: "assessments",
        run: assessments::check,
    },
    Checker {
        name: "audit-backlog",
        run: audit_backlog::check,
    },
    Checker {
        name: "board-permanence",
        run: board_permanence::check,
    },
    Checker {
        name: "browser-routes",
        run: browser_routes::check,
    },
    Checker {
        name: "build-context",
        run: build_context::check,
    },
    Checker {
        name: "changelog",
        run: changelog::check,
    },
    Checker {
        name: "claims",
        run: claims::check,
    },
    Checker {
        name: "client-docs",
        run: client_docs::check,
    },
    Checker {
        name: "client-parity",
        run: client_parity::check,
    },
    Checker {
        name: "command-count",
        run: command_count::check,
    },
    Checker {
        name: "command-surface",
        run: command_surface::check,
    },
    Checker {
        name: "contract",
        run: contract::check,
    },
    Checker {
        name: "version",
        run: version::check,
    },
    Checker {
        name: "current-release",
        run: current_release::check,
    },
    Checker {
        name: "design-conformance",
        run: design_conformance::check,
    },
    Checker {
        name: "design-tokens",
        run: design_tokens::check,
    },
    Checker {
        name: "doc-length",
        run: doc_length::check,
    },
    Checker {
        name: "file-size",
        run: file_size::check,
    },
    Checker {
        name: "event-emitters",
        run: event_emitters::check,
    },
    Checker {
        name: "execution-plans",
        run: execution_plans::check,
    },
    Checker {
        name: "ha-matrix",
        run: ha_matrix::check,
    },
    Checker {
        name: "help-surface",
        run: help_surface::check,
    },
    Checker {
        name: "labels",
        run: labels::check,
    },
    Checker {
        name: "legacy",
        run: legacy::check,
    },
    Checker {
        name: "links",
        run: links::check,
    },
    Checker {
        name: "living-docs",
        run: living_docs::check,
    },
    Checker {
        name: "manual",
        run: manual::check,
    },
    Checker {
        name: "model-contracts",
        run: model_contracts::check,
    },
    Checker {
        name: "model-dates",
        run: model_dates::check,
    },
    Checker {
        name: "model-identity",
        run: model_identity::check,
    },
    Checker {
        name: "partitions",
        run: partitions::check,
    },
    Checker {
        name: "port-parity",
        run: port_parity::check,
    },
    Checker {
        name: "private-keys",
        run: private_keys::check,
    },
    Checker {
        name: "programme-boundary",
        run: programme_boundary::check,
    },
    Checker {
        name: "py-guard",
        run: py_guard::check,
    },
    Checker {
        name: "reference-digests",
        run: reference_digests::check,
    },
    Checker {
        name: "status-records",
        run: status_records::check,
    },
    Checker {
        name: "structure",
        run: structure::check,
    },
    Checker {
        name: "terms",
        run: terms::check,
    },
    Checker {
        name: "registry",
        run: registry::check,
    },
    Checker {
        name: "release-audit",
        run: release_audit::check,
    },
    Checker {
        name: "releases",
        run: releases::check,
    },
    Checker {
        name: "research-protocol",
        run: research_protocol::check,
    },
    Checker {
        name: "research-readiness",
        run: research_readiness::check,
    },
    Checker {
        name: "secret-scan",
        run: secret_scan::check,
    },
    Checker {
        name: "validation",
        run: validation::check,
    },
    Checker {
        name: "verification",
        run: verification::check,
    },
    Checker {
        name: "verification-matrix",
        run: verification_matrix::check,
    },
    Checker {
        name: "workflows",
        run: workflows::check,
    },
];

/// Run one checker, or every checker.
///
/// # Errors
///
/// Returns the unknown checker name.
pub fn run(root: &Path, only: Option<&str>) -> Result<Report, String> {
    let mut report = Report::default();
    match only {
        Some(name) => {
            let checker = CHECKERS
                .iter()
                .find(|checker| checker.name == name)
                .ok_or_else(|| format!("unknown checker {name}"))?;
            report.diagnostics.extend((checker.run)(root));
        }
        None => {
            for checker in CHECKERS {
                report.diagnostics.extend((checker.run)(root));
            }
        }
    }
    report.sort();
    Ok(report)
}

/// The registered names, one per line.
#[must_use]
pub fn names() -> String {
    let mut text = String::new();
    for checker in CHECKERS {
        text.push_str(checker.name);
        text.push('\n');
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn the_registry_has_one_unique_name_per_checker() {
        assert_eq!(CHECKERS.len(), 51);
        let names: BTreeSet<_> = CHECKERS.iter().map(|checker| checker.name).collect();
        assert_eq!(names.len(), CHECKERS.len());
    }

    #[test]
    fn every_checker_runs_on_an_empty_root() {
        let root = std::env::temp_dir().join(format!("qr-checks-empty-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("tree");
        for checker in CHECKERS {
            let _ = (checker.run)(&root);
        }
        std::fs::remove_dir_all(&root).expect("cleanup");
    }
}
