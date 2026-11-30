//! The version and operations command handlers.

use std::io::Write;

use crate::client::Client;
use crate::command::types::GlobalOptions;
use crate::error::RunError;
use crate::output;

pub(super) fn version(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
) -> Result<(), crate::error::RunError> {
    let path = "/version";
    let response = client.get(path)?;
    let value: quantrule_api::VersionInfo =
        decode_json!(quantrule_api::VersionInfo, response, path);
    output::emit(globals.json, json_view!(&value), stdout, |writer| {
        output::version(writer, &value)
    })
}

pub(super) fn operations(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
) -> Result<(), crate::error::RunError> {
    let path = "/operations";
    let response = client.get(path)?;
    let value: quantrule_api::OperationsReport =
        decode_json!(quantrule_api::OperationsReport, response, path);
    output::emit(globals.json, json_view!(&value), stdout, |writer| {
        output::operations(writer, &value)
    })
}

#[cfg(test)]
mod tests {
    use quantrule_api::{CleanupReport, OperationsReport, VersionInfo};

    #[test]
    fn a_version_report_names_every_contract() {
        let version = VersionInfo::current("1.6.3", None);
        let mut output = Vec::new();
        crate::output::version(&mut output, &version).expect("render");
        let text = String::from_utf8(output).expect("utf8");
        assert!(text.contains("product: 1.6.3"));
        assert!(text.contains("api: quantrule.api/v1"));
        assert!(text.contains("contract api: quantrule.api/v1"));
    }

    #[test]
    fn an_operations_report_distinguishes_no_cleanup_from_zero() {
        let report = OperationsReport {
            stage_retention_days: 30,
            stage_store: true,
            last_cleanup: None,
        };
        let mut output = Vec::new();
        crate::output::operations(&mut output, &report).expect("render");
        let text = String::from_utf8(output).expect("utf8");
        assert!(text.contains("last_cleanup: none"));
    }

    #[test]
    fn a_cleanup_report_keeps_its_error() {
        let report = OperationsReport {
            stage_retention_days: 30,
            stage_store: true,
            last_cleanup: Some(CleanupReport {
                completed_utc: "2026-11-30T00:00:00Z".to_owned(),
                stages_removed: 2,
                objects_removed: 3,
                error: Some("store refused".to_owned()),
            }),
        };
        let mut output = Vec::new();
        crate::output::operations(&mut output, &report).expect("render");
        let text = String::from_utf8(output).expect("utf8");
        assert!(text.contains("last_cleanup_error: store refused"));
    }
}
