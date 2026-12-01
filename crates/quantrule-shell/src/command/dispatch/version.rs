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
    check_client_contract(&value)?;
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

/// Refuse a gateway whose generated client contract is not this build's.
///
/// The browser blocks the whole screen on a mismatch; the shell's `version`
/// command is the operator's check. The stable code and the two hashes are
/// printed so the mismatch is actionable.
fn check_client_contract(value: &quantrule_api::VersionInfo) -> Result<(), RunError> {
    let embedded = quantrule_api::client_contract_hash::CLIENT_CONTRACT_HASH;
    if value.client_contract != embedded {
        return Err(RunError::api(
            "client.contract_mismatch",
            &format!(
                "the client contract {embedded} does not match the gateway contract {}",
                value.client_contract
            ),
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use quantrule_api::{CleanupReport, OperationsReport, VersionInfo};

    #[test]
    fn a_version_report_names_every_contract() {
        let version = VersionInfo::current("1.7.0", None);
        let mut output = Vec::new();
        crate::output::version(&mut output, &version).expect("render");
        let text = String::from_utf8(output).expect("utf8");
        assert!(text.contains("product: 1.7.0"));
        assert!(text.contains("api: quantrule.api/v1"));
        assert!(text.contains("contract api: quantrule.api/v1"));
    }

    #[test]
    fn a_version_report_refuses_a_contract_mismatch() {
        let matching = VersionInfo::current("1.7.0", None);
        assert!(super::check_client_contract(&matching).is_ok());
        let stale = matching.with_client_contract("sha256:stale");
        let error = super::check_client_contract(&stale).expect_err("mismatch");
        assert!(error.to_string().starts_with("client.contract_mismatch:"));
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
