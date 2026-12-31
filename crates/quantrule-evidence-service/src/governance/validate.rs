//! Shared validation for immutable governance records.
//!
//! Validation is identical for the in-memory and Postgres stores so a route
//! cannot accept a record in one backend that the other refuses.

use quantrule_api::{
    AcceptanceDecision, EVIDENCE_CONTRACT_SCHEMA, EvidenceContract, ExperimentLedgerEntry,
    ResearchProbeManifest, ResearchProgrammeVersion, ValidatorDecision,
};
use quantrule_research::ResearchProbe;

use super::store::GovernanceError;

/// Validate a programme version's own fields before sequencing checks.
pub fn validate_programme_version(
    version: &ResearchProgrammeVersion,
) -> Result<(), GovernanceError> {
    if !version.is_valid() {
        return Err(GovernanceError(
            "the programme version is not internally consistent".to_owned(),
        ));
    }
    validate_date(&version.frozen_date, "frozen_date")?;
    Ok(())
}

/// Validate one experiment-ledger entry's immutable fields.
pub fn validate_experiment(entry: &ExperimentLedgerEntry) -> Result<(), GovernanceError> {
    if !entry.is_valid() {
        return Err(GovernanceError(
            "the experiment entry is missing its schema, identity, hashes, partition, or object payload"
                .to_owned(),
        ));
    }
    parse_rfc3339_utc(&entry.preregistered_at, "preregistered_at")?;
    Ok(())
}

/// Validate one evidence record.
pub fn validate_evidence(record: &EvidenceContract) -> Result<(), GovernanceError> {
    if record.envelope.schema_version != EVIDENCE_CONTRACT_SCHEMA
        || record.envelope.record_id != record.evidence_id
    {
        return Err(GovernanceError(
            "the evidence envelope schema or record identity is invalid".to_owned(),
        ));
    }
    for (field, value) in [
        ("evidence_id", record.evidence_id.as_str()),
        ("claim_id", record.claim_id.as_str()),
        ("owner", record.envelope.owner.as_str()),
        ("source_version", record.envelope.source_version.as_str()),
        ("cohort", record.cohort.as_str()),
        ("correction_family", record.correction_family.as_str()),
        ("correction_method", record.correction_method.as_str()),
        ("validator_record", record.validator_record.as_str()),
    ] {
        if value.trim().is_empty() {
            return Err(GovernanceError(format!("the evidence {field} is empty")));
        }
    }
    validate_date(&record.envelope.created_date, "created_date")?;
    if !matches!(record.grade.as_str(), "A" | "B" | "C" | "D") {
        return Err(GovernanceError(
            "the evidence grade must be A, B, C, or D".to_owned(),
        ));
    }
    if !record.claim_id.strip_prefix("CLM-").is_some_and(|digits| {
        !digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit())
    }) {
        return Err(GovernanceError(
            "the evidence claim_id must match CLM-<digits>".to_owned(),
        ));
    }
    if record.partition_keys.is_empty() || record.data_keys.is_empty() {
        return Err(GovernanceError(
            "the evidence record needs partition and data keys".to_owned(),
        ));
    }
    for (field, value) in [
        ("measured_results", &record.measured_results),
        ("uncertainty", &record.uncertainty),
        ("controls", &record.controls),
        ("corrected_thresholds", &record.corrected_thresholds),
    ] {
        if !value.is_object() {
            return Err(GovernanceError(format!(
                "the evidence {field} must be a JSON object"
            )));
        }
    }
    Ok(())
}

/// Validate one validator decision's own fields.
pub fn validate_validator_decision(decision: &ValidatorDecision) -> Result<(), GovernanceError> {
    for (field, value) in [
        ("decision_id", decision.decision_id.as_str()),
        ("evidence_id", decision.evidence_id.as_str()),
        ("validator", decision.validator.as_str()),
    ] {
        if value.trim().is_empty() {
            return Err(GovernanceError(format!(
                "the validator decision {field} is empty"
            )));
        }
    }
    validate_date(&decision.date, "date")?;
    if !matches!(
        decision.verdict.as_str(),
        "pass" | "fail" | "insufficient_evidence"
    ) {
        return Err(GovernanceError(
            "the validator verdict must be pass, fail, or insufficient_evidence".to_owned(),
        ));
    }
    Ok(())
}

/// Validate one human acceptance decision's own fields.
pub fn validate_acceptance(decision: &AcceptanceDecision) -> Result<(), GovernanceError> {
    for (field, value) in [
        ("acceptance_id", decision.acceptance_id.as_str()),
        ("evidence_id", decision.evidence_id.as_str()),
        ("decision_id", decision.decision_id.as_str()),
        ("baseline_id", decision.baseline_id.as_str()),
        ("accepted_by", decision.accepted_by.as_str()),
        ("scope", decision.scope.as_str()),
    ] {
        if value.trim().is_empty() {
            return Err(GovernanceError(format!(
                "the acceptance decision {field} is empty"
            )));
        }
    }
    validate_date(&decision.accepted_on, "accepted_on")?;
    Ok(())
}

/// Validate that an acceptance decision names a passing validator decision and
/// an eligible A/B evidence record for the same evidence identity.
pub fn validate_acceptance_chain(
    evidence: &EvidenceContract,
    validator: &ValidatorDecision,
    acceptance: &AcceptanceDecision,
) -> Result<(), GovernanceError> {
    if validator.evidence_id != evidence.evidence_id {
        return Err(GovernanceError(
            "the validator decision reviews another evidence record".to_owned(),
        ));
    }
    if acceptance.evidence_id != evidence.evidence_id
        || acceptance.decision_id != validator.decision_id
    {
        return Err(GovernanceError(
            "the acceptance decision does not name its evidence and validator records".to_owned(),
        ));
    }
    if validator.verdict != "pass" {
        return Err(GovernanceError(
            "an acceptance decision needs a passing validator verdict".to_owned(),
        ));
    }
    if !matches!(evidence.grade.as_str(), "A" | "B") {
        return Err(GovernanceError(
            "an acceptance decision needs grade A or B evidence".to_owned(),
        ));
    }
    Ok(())
}

/// Validate a research probe manifest and its content hash.
pub fn validate_probe(probe: &ResearchProbeManifest) -> Result<(), GovernanceError> {
    if !probe.is_valid() {
        return Err(GovernanceError(
            "the research probe manifest is not valid".to_owned(),
        ));
    }
    let value = serde_json::to_value(probe)
        .map_err(|error| GovernanceError(format!("the probe did not serialize: {error}")))?;
    let research: ResearchProbe = serde_json::from_value(value)
        .map_err(|error| GovernanceError(format!("the probe did not decode: {error}")))?;
    let matches = research
        .verify_hash()
        .map_err(|error| GovernanceError(error.to_string()))?;
    if !matches {
        return Err(GovernanceError(
            "the research probe manifest hash does not match its content".to_owned(),
        ));
    }
    Ok(())
}

/// Parse a strict `YYYY-MM-DD` UTC date.
pub(super) fn validate_date(value: &str, field: &str) -> Result<(), GovernanceError> {
    let bytes = value.as_bytes();
    if bytes.len() != 10
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || !bytes[..4].iter().all(|byte| byte.is_ascii_digit())
        || !bytes[5..7].iter().all(|byte| byte.is_ascii_digit())
        || !bytes[8..10].iter().all(|byte| byte.is_ascii_digit())
    {
        return Err(GovernanceError(format!(
            "the {field} must be a YYYY-MM-DD UTC date"
        )));
    }
    let year = value[0..4]
        .parse::<i32>()
        .map_err(|_| GovernanceError(format!("the {field} year is invalid")))?;
    let month = value[5..7]
        .parse::<u32>()
        .map_err(|_| GovernanceError(format!("the {field} month is invalid")))?;
    let day = value[8..10]
        .parse::<u32>()
        .map_err(|_| GovernanceError(format!("the {field} day is invalid")))?;
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if leap => 29,
        2 => 28,
        _ => 0,
    };
    if year < 1 || day == 0 || day > days {
        return Err(GovernanceError(format!(
            "the {field} is not a valid calendar date"
        )));
    }
    Ok(())
}

/// Parse a strict `YYYY-MM-DDTHH:MM:SSZ` timestamp into Unix seconds.
pub(super) fn parse_rfc3339_utc(value: &str, field: &str) -> Result<u64, GovernanceError> {
    let bytes = value.as_bytes();
    if bytes.len() != 20
        || !value.is_ascii()
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
        || bytes[19] != b'Z'
    {
        return Err(GovernanceError(format!(
            "the {field} must be an RFC 3339 UTC timestamp YYYY-MM-DDTHH:MM:SSZ"
        )));
    }
    let date = &value[..10];
    validate_date(date, field)?;
    let time_digits = [11..13, 14..16, 17..19]
        .into_iter()
        .all(|range| bytes[range].iter().all(|byte| byte.is_ascii_digit()));
    if !time_digits {
        return Err(GovernanceError(format!(
            "the {field} must be an RFC 3339 UTC timestamp YYYY-MM-DDTHH:MM:SSZ"
        )));
    }
    let hour = value[11..13]
        .parse::<u64>()
        .map_err(|_| GovernanceError(format!("the {field} hour is invalid")))?;
    let minute = value[14..16]
        .parse::<u64>()
        .map_err(|_| GovernanceError(format!("the {field} minute is invalid")))?;
    let second = value[17..19]
        .parse::<u64>()
        .map_err(|_| GovernanceError(format!("the {field} second is invalid")))?;
    if hour > 23 || minute > 59 || second > 59 {
        return Err(GovernanceError(format!(
            "the {field} time is not a valid UTC clock time"
        )));
    }
    Ok(quantrule_api::date_to_epoch(date) + hour * 3_600 + minute * 60 + second)
}

/// Build the deterministic midnight UTC timestamp for a validated date.
pub(super) fn midnight_timestamp(date: &str) -> String {
    format!("{date}T00:00:00Z")
}

#[cfg(test)]
mod timestamp_tests {
    use super::parse_rfc3339_utc;

    #[test]
    fn a_multibyte_twenty_byte_timestamp_is_refused_without_panicking() {
        let value = "2026-01-01T12é3456Z";
        assert_eq!(value.len(), 20);
        let error = parse_rfc3339_utc(value, "day").expect_err("multibyte is refused");
        assert!(error.0.contains("RFC 3339"), "{error}");
        let edge = "2026-01-01T1é23456Z";
        assert!(parse_rfc3339_utc(edge, "day").is_err());
        assert_eq!(
            parse_rfc3339_utc("2026-01-01T00:00:00Z", "day").expect("valid"),
            1_767_225_600
        );
    }

    #[test]
    fn malformed_separators_and_unpadded_fields_are_refused() {
        for value in [
            "2026-01-01T12x34y56Z",
            "2026-01-01T12:34x56Z",
            "2026-01-01T12x34:56Z",
            "2026-01-01T1:34:56Z",
            "2026-01-01T12:3:56Z",
            "2026-01-01T12:34:5Z",
            "2026-1-01T00:00:00Z",
            "2026-01-1T00:00:00Z",
            "2026-01-01T00:00:00+00:00",
            "2026-01-01T00:00:00z",
            "+026-01-01T00:00:00Z",
            "2026-01-01T24:00:00Z",
            "2026-01-01T00:60:00Z",
            "2026-01-01T00:00:60Z",
        ] {
            assert!(
                parse_rfc3339_utc(value, "day").is_err(),
                "{value} must be refused"
            );
        }
        assert_eq!(
            parse_rfc3339_utc("2026-01-01T23:59:59Z", "day").expect("valid"),
            1_767_225_600 + 86_399
        );
    }
}
