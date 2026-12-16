//! Read the immutable validation-claim registry.
//!
//! The registry is provenance, not evidence: this module exposes a claim's
//! identity, immutable definition, append-only history, latest state, and
//! consumption eligibility. It is the read-side contract shared by research
//! tooling; it never promotes a claim or changes a definition.

use std::fs;
use std::path::Path;

use serde_json::Value;
use sha2::{Digest, Sha256};

/// The registry schema this reader accepts.
pub const SCHEMA: &str = "quantrule.validation/v3";

const RECORD_KEYS: [&str; 6] = [
    "claim_id",
    "subject",
    "kind",
    "definition",
    "definition_sha256",
    "history",
];
const EVENT_KEYS: [&str; 10] = [
    "seq",
    "date",
    "event",
    "actor",
    "definition_sha256",
    "predictive_status",
    "trust_grade",
    "acceptance_status",
    "note",
    "validation_result",
];
const EVENT_REQUIRED: [&str; 8] = [
    "seq",
    "date",
    "event",
    "actor",
    "definition_sha256",
    "predictive_status",
    "trust_grade",
    "acceptance_status",
];
const EVENTS: [&str; 7] = [
    "registered",
    "migrated",
    "validation_recorded",
    "accepted",
    "retired",
    "superseded",
    "decision_recorded",
];
const KINDS: [&str; 2] = ["indicator", "event"];
const STATUSES: [&str; 6] = [
    "pending",
    "pass",
    "no_edge",
    "defect",
    "inconclusive",
    "not_applicable",
];

/// The trust grade recorded on a claim event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrustGrade {
    /// Independently reviewed evidence with no material limitation.
    A,
    /// Accepted evidence with disclosed limitations.
    B,
    /// Diagnostic-only evidence; never eligible for an ordinary decision.
    C,
    /// Blocks promotion.
    D,
}

impl TrustGrade {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "A" => Some(Self::A),
            "B" => Some(Self::B),
            "C" => Some(Self::C),
            "D" => Some(Self::D),
            _ => None,
        }
    }

    /// The single-letter grade as recorded in the registry.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::A => "A",
            Self::B => "B",
            Self::C => "C",
            Self::D => "D",
        }
    }
}

/// The acceptance state carried by the latest claim event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcceptanceStatus {
    /// Registered or validated but not accepted.
    NotAccepted,
    /// Human-accepted evidence.
    Accepted,
    /// Retired after a failed or superseded result.
    Retired,
    /// Replaced by a newer immutable claim.
    Superseded,
}

impl AcceptanceStatus {
    fn parse(value: &str) -> Option<Self> {
        match value {
            "not_accepted" => Some(Self::NotAccepted),
            "accepted" => Some(Self::Accepted),
            "retired" => Some(Self::Retired),
            "superseded" => Some(Self::Superseded),
            _ => None,
        }
    }

    /// The registry spelling of the status.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NotAccepted => "not_accepted",
            Self::Accepted => "accepted",
            Self::Retired => "retired",
            Self::Superseded => "superseded",
        }
    }
}

/// What a consumer may do with a claim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Eligibility {
    /// Accepted A/B evidence, eligible for an ordinary strategy decision.
    Eligible {
        /// The recorded trust grade.
        grade: TrustGrade,
    },
    /// Grade C evidence, readable only as diagnostics.
    DiagnosticOnly,
    /// The claim may not enter a decision.
    Ineligible(&'static str),
}

/// One append-only claim-history event.
#[derive(Debug, Clone)]
pub struct ClaimEvent {
    /// One-based position in the claim history.
    pub seq: u64,
    /// UTC date recorded as `YYYY-MM-DD`.
    pub date: String,
    /// Event name such as `validation_recorded` or `accepted`.
    pub event: String,
    /// Role or person that recorded the event.
    pub actor: String,
    /// Hash of the immutable definition bound by this event.
    pub definition_sha256: String,
    /// Predictive status at this event.
    pub predictive_status: String,
    /// Trust grade at this event.
    pub trust_grade: Option<TrustGrade>,
    /// Acceptance state at this event.
    pub acceptance_status: AcceptanceStatus,
    /// Optional explanation.
    pub note: Option<String>,
    /// Optional evidence reference.
    pub validation_result: Option<Value>,
}

/// One immutable claim record.
#[derive(Debug, Clone)]
pub struct Claim {
    /// Stable `CLM-<digits>` identity.
    pub claim_id: String,
    /// Indicator or event id the claim is about.
    pub subject: String,
    /// `indicator` or `event`.
    pub kind: String,
    /// Immutable typed claim definition.
    pub definition: Value,
    /// SHA-256 over the canonical definition JSON.
    pub definition_sha256: String,
    /// Append-only history in `seq` order.
    pub history: Vec<ClaimEvent>,
}

impl Claim {
    /// The latest state event.
    #[must_use]
    pub fn latest(&self) -> &ClaimEvent {
        &self.history[self.history.len() - 1]
    }

    /// The typed claim type from the immutable definition.
    #[must_use]
    pub fn claim_type(&self) -> &str {
        self.definition
            .get("claim_type")
            .and_then(Value::as_str)
            .unwrap_or("")
    }

    /// Whether a consumer may use this claim for an ordinary decision.
    ///
    /// Grade C is diagnostic-only even if a malformed record marked it
    /// accepted. Grade D, legacy, diagnostic, pending, retired, superseded,
    /// unaccepted, and non-passing claims are ineligible. An evaluator never
    /// changes this value; it derives only from recorded history.
    #[must_use]
    pub fn eligibility(&self) -> Eligibility {
        let latest = self.latest();
        match latest.trust_grade {
            Some(TrustGrade::C) => return Eligibility::DiagnosticOnly,
            Some(TrustGrade::D) => {
                return Eligibility::Ineligible("trust grade D blocks promotion");
            }
            _ => {}
        }
        if self.claim_type() == "legacy" {
            return Eligibility::Ineligible("legacy claim");
        }
        if self.claim_type() == "diagnostic" {
            return Eligibility::Ineligible("diagnostic claim");
        }
        if latest.acceptance_status != AcceptanceStatus::Accepted {
            return Eligibility::Ineligible(latest.acceptance_status.as_str());
        }
        if latest.predictive_status != "pass" {
            return Eligibility::Ineligible("predictive status is not pass");
        }
        match latest.trust_grade {
            Some(grade @ (TrustGrade::A | TrustGrade::B)) => Eligibility::Eligible { grade },
            Some(grade) => Eligibility::Ineligible(match grade {
                TrustGrade::C => "diagnostic-only grade",
                TrustGrade::D => "trust grade D blocks promotion",
                TrustGrade::A | TrustGrade::B => "eligible",
            }),
            None => Eligibility::Ineligible("accepted claim has no trust grade"),
        }
    }

    /// Whether ordinary strategy consumption is allowed.
    #[must_use]
    pub fn is_eligible(&self) -> bool {
        matches!(self.eligibility(), Eligibility::Eligible { .. })
    }
}

/// One parsed registry document.
#[derive(Debug, Clone)]
pub struct ClaimRegistry {
    /// Registry version, for example `2026-12-16.1`.
    pub version: String,
    /// Claim records in document order.
    pub claims: Vec<Claim>,
}

impl ClaimRegistry {
    /// Load and validate a registry file.
    pub fn load(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        let document: Value = serde_json::from_str(&text)
            .map_err(|error| format!("cannot parse {}: {error}", path.display()))?;
        Self::parse(&document).map_err(|errors| errors.join("; "))
    }

    /// Validate and read a registry value.
    ///
    /// This is the fail-closed read contract for research tooling. It checks
    /// identity, definition hashes, and history ordering; the repository
    /// checker additionally cross-validates subjects and claim-type fields.
    pub fn parse(document: &Value) -> Result<Self, Vec<String>> {
        let mut errors = Vec::new();
        if document.get("schema").and_then(Value::as_str) != Some(SCHEMA) {
            errors.push(format!("schema must be {SCHEMA}"));
        }
        let version = document
            .get("version")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        if version.trim().is_empty() {
            errors.push("version must be a non-empty string".to_owned());
        }
        let Some(records) = document.get("claims").and_then(Value::as_array) else {
            errors.push("claims must be an array".to_owned());
            return Err(errors);
        };
        let mut claims = Vec::with_capacity(records.len());
        let mut seen = std::collections::BTreeSet::new();
        for (index, record) in records.iter().enumerate() {
            let label = format!("claims[{index}]");
            let Some(record) = record.as_object() else {
                errors.push(format!("{label} must be an object"));
                continue;
            };
            for key in RECORD_KEYS {
                if !record.contains_key(key) {
                    errors.push(format!("{label}.{key} is required"));
                }
            }
            for key in record.keys() {
                if !RECORD_KEYS.contains(&key.as_str()) {
                    errors.push(format!("{label}.{key} is unknown"));
                }
            }
            let claim_id = record
                .get("claim_id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            if !is_claim_id(&claim_id) {
                errors.push(format!("{label}.claim_id must match CLM-<digits>"));
            } else if !seen.insert(claim_id.clone()) {
                errors.push(format!("{label}.claim_id duplicate: {claim_id}"));
            }
            let subject = record
                .get("subject")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            if subject.trim().is_empty() {
                errors.push(format!("{label}.subject must be a non-empty string"));
            }
            let kind = record
                .get("kind")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            if !KINDS.contains(&kind.as_str()) {
                errors.push(format!("{label}.kind is invalid"));
            }
            let Some(definition) = record.get("definition").and_then(Value::as_object) else {
                errors.push(format!("{label}.definition must be an object"));
                continue;
            };
            let definition = Value::Object(definition.clone());
            let computed = definition_sha256(&definition);
            let stored = record
                .get("definition_sha256")
                .and_then(Value::as_str)
                .unwrap_or("");
            if computed != stored {
                errors.push(format!(
                    "{label}.definition_sha256 does not match the immutable definition"
                ));
            }
            let Some(events) = record.get("history").and_then(Value::as_array) else {
                errors.push(format!("{label}.history must be an array"));
                continue;
            };
            let history = match parse_history(events, &label, &computed, &mut errors) {
                Some(history) => history,
                None => continue,
            };
            claims.push(Claim {
                claim_id,
                subject,
                kind,
                definition,
                definition_sha256: computed,
                history,
            });
        }
        if errors.is_empty() {
            Ok(Self { version, claims })
        } else {
            Err(errors)
        }
    }

    /// Find a claim by its immutable identity.
    #[must_use]
    pub fn get(&self, claim_id: &str) -> Option<&Claim> {
        self.claims.iter().find(|claim| claim.claim_id == claim_id)
    }

    /// All claims about a subject, including superseded history.
    pub fn by_subject(&self, subject: &str) -> impl Iterator<Item = &Claim> + '_ {
        let subject = subject.to_owned();
        self.claims
            .iter()
            .filter(move |claim| claim.subject == subject)
    }

    /// The single eligible claim for a subject, or a named error.
    ///
    /// A subject may legitimately carry several historical claims. Consumers
    /// must name the stable `claim_id` when more than one eligible record
    /// exists; an ambiguous lookup never picks one silently.
    pub fn eligible_claim_for_subject(&self, subject: &str) -> Result<&Claim, String> {
        let mut eligible = self
            .by_subject(subject)
            .filter(|claim| claim.is_eligible())
            .collect::<Vec<_>>();
        match eligible.len() {
            0 => Err(format!("subject {subject} has no eligible claim")),
            1 => Ok(eligible.remove(0)),
            _ => {
                let ids = eligible
                    .iter()
                    .map(|claim| claim.claim_id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ");
                Err(format!(
                    "subject {subject} has several eligible claims; name one of {ids}"
                ))
            }
        }
    }
}

/// SHA-256 over the canonical (serde_json `BTreeMap`) definition JSON.
#[must_use]
pub fn definition_sha256(definition: &Value) -> String {
    let canonical = serde_json::to_string(definition).unwrap_or_default();
    sha256_hex(canonical.as_bytes())
}

/// Lower-case SHA-256 hex digest.
#[must_use]
pub fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn parse_history(
    events: &[Value],
    label: &str,
    definition_sha256: &str,
    errors: &mut Vec<String>,
) -> Option<Vec<ClaimEvent>> {
    if events.is_empty() {
        errors.push(format!("{label}.history must not be empty"));
        return None;
    }
    let mut history = Vec::with_capacity(events.len());
    let mut previous: Option<(String, AcceptanceStatus)> = None;
    for (index, event) in events.iter().enumerate() {
        let event_label = format!("{label}.history[{index}]");
        let Some(event) = event.as_object() else {
            errors.push(format!("{event_label} must be an object"));
            return None;
        };
        for key in EVENT_REQUIRED {
            if !event.contains_key(key) {
                errors.push(format!("{event_label}.{key} is required"));
            }
        }
        for key in event.keys() {
            if !EVENT_KEYS.contains(&key.as_str()) {
                errors.push(format!("{event_label}.{key} is unknown"));
            }
        }
        let seq = event.get("seq").and_then(Value::as_u64).unwrap_or(0);
        if seq != (index + 1) as u64 {
            errors.push(format!("{event_label}.seq must be {}", index + 1));
        }
        let date = event
            .get("date")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        if !is_date(&date) {
            errors.push(format!("{event_label}.date must be YYYY-MM-DD"));
        }
        let name = event
            .get("event")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        if !EVENTS.contains(&name.as_str()) {
            errors.push(format!("{event_label}.event is invalid"));
        }
        let actor = event
            .get("actor")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        if actor.trim().is_empty() {
            errors.push(format!("{event_label}.actor must be a non-empty string"));
        }
        let hash = event
            .get("definition_sha256")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        if hash != definition_sha256 {
            errors.push(format!(
                "{event_label}.definition_sha256 does not match the claim definition"
            ));
        }
        let predictive_status = event
            .get("predictive_status")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        if !STATUSES.contains(&predictive_status.as_str()) {
            errors.push(format!("{event_label}.predictive_status is invalid"));
        }
        let trust_grade = match event.get("trust_grade") {
            None | Some(Value::Null) => None,
            Some(Value::String(value)) => match TrustGrade::parse(value) {
                Some(grade) => Some(grade),
                None => {
                    errors.push(format!("{event_label}.trust_grade must be null or A/B/C/D"));
                    None
                }
            },
            Some(_) => {
                errors.push(format!("{event_label}.trust_grade must be null or A/B/C/D"));
                None
            }
        };
        let acceptance_status = event
            .get("acceptance_status")
            .and_then(Value::as_str)
            .and_then(AcceptanceStatus::parse)
            .unwrap_or_else(|| {
                errors.push(format!("{event_label}.acceptance_status is invalid"));
                AcceptanceStatus::NotAccepted
            });
        if let Some((previous_date, previous_acceptance)) = &previous {
            if date < *previous_date {
                errors.push(format!("{event_label}.date precedes the previous event"));
            }
            if matches!(
                previous_acceptance,
                AcceptanceStatus::Superseded | AcceptanceStatus::Retired
            ) {
                errors.push(format!(
                    "{event_label} cannot append to a retired or superseded claim"
                ));
            }
            if *previous_acceptance == AcceptanceStatus::Accepted
                && !matches!(name.as_str(), "retired" | "superseded")
            {
                errors.push(format!(
                    "{event_label} must retire or supersede an accepted claim"
                ));
            }
        } else if !matches!(name.as_str(), "registered" | "migrated") {
            errors.push(format!(
                "{event_label}.event must be registered or migrated"
            ));
        }
        match name.as_str() {
            "accepted" if acceptance_status != AcceptanceStatus::Accepted => {
                errors.push(format!(
                    "{event_label}.accepted requires acceptance_status accepted"
                ));
            }
            "retired" if acceptance_status != AcceptanceStatus::Retired => {
                errors.push(format!(
                    "{event_label}.retired requires acceptance_status retired"
                ));
            }
            "superseded" if acceptance_status != AcceptanceStatus::Superseded => {
                errors.push(format!(
                    "{event_label}.superseded requires acceptance_status superseded"
                ));
            }
            _ => {}
        }
        if acceptance_status == AcceptanceStatus::Accepted
            && (!matches!(trust_grade, Some(TrustGrade::A | TrustGrade::B))
                || predictive_status != "pass")
        {
            errors.push(format!(
                "{event_label} accepted claim requires trust_grade A/B and predictive_status pass"
            ));
        }
        let parsed = ClaimEvent {
            seq,
            date: date.clone(),
            event: name,
            actor,
            definition_sha256: hash,
            predictive_status,
            trust_grade,
            acceptance_status,
            note: event.get("note").and_then(Value::as_str).map(str::to_owned),
            validation_result: event.get("validation_result").cloned(),
        };
        previous = Some((date, acceptance_status));
        history.push(parsed);
    }
    Some(history)
}

fn is_claim_id(value: &str) -> bool {
    value.strip_prefix("CLM-").is_some_and(|suffix| {
        !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())
    })
}

fn is_date(value: &str) -> bool {
    value.len() == 10
        && value.as_bytes()[4] == b'-'
        && value.as_bytes()[7] == b'-'
        && value[..4].bytes().all(|byte| byte.is_ascii_digit())
        && value[5..7].bytes().all(|byte| byte.is_ascii_digit())
        && value[8..].bytes().all(|byte| byte.is_ascii_digit())
}

#[cfg(test)]
#[path = "claims_tests.rs"]
mod tests;
