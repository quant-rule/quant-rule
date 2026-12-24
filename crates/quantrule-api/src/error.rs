//! The one error envelope.
//!
//! Every service returns the same shape so a client has one parser. A code is a
//! stable token, not a sentence; the message is for a human and may change.

use serde::{Deserialize, Serialize};

use crate::version::API_VERSION;

/// A stable, machine-readable failure reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ErrorCode {
    /// The profile header named a profile that does not exist.
    #[serde(rename = "profile.not_found")]
    ProfileNotFound,
    /// A profile name failed validation.
    #[serde(rename = "profile.invalid")]
    ProfileInvalid,
    /// The dataset version is unknown.
    #[serde(rename = "dataset.not_found")]
    DatasetNotFound,
    /// A dataset upload failed validation.
    #[serde(rename = "dataset.invalid")]
    DatasetInvalid,
    /// A configuration failed schema or cross-config validation.
    #[serde(rename = "config.invalid")]
    ConfigInvalid,
    /// The pack is unknown in this profile.
    #[serde(rename = "pack.not_found")]
    PackNotFound,
    /// A pack upload or lifecycle request is invalid.
    #[serde(rename = "pack.invalid")]
    PackInvalid,
    /// A pack label already names different bytes, or the lifecycle refuses
    /// the requested transition.
    #[serde(rename = "pack.conflict")]
    PackConflict,
    /// The computed artifact is unknown in this profile.
    #[serde(rename = "artifact.not_found")]
    ArtifactNotFound,
    /// An artifact registration or reference request is invalid.
    #[serde(rename = "artifact.invalid")]
    ArtifactInvalid,
    /// An artifact reference or retention request conflicts with the record.
    #[serde(rename = "artifact.conflict")]
    ArtifactConflict,
    /// A signal request names a pack, model or source the service cannot use.
    #[serde(rename = "signal.invalid")]
    SignalInvalid,
    /// The hypothesis fingerprint is unknown.
    #[serde(rename = "hypothesis.not_found")]
    HypothesisNotFound,
    /// A hypothesis failed validation.
    #[serde(rename = "hypothesis.invalid")]
    HypothesisInvalid,
    /// The run id is unknown.
    #[serde(rename = "run.not_found")]
    RunNotFound,
    /// The chart id is unknown.
    #[serde(rename = "chart.not_found")]
    ChartNotFound,
    /// The run exists but has no recorded research artifact lineage.
    #[serde(rename = "run.lineage_not_found")]
    LineageNotFound,
    /// A run submission or query is invalid.
    #[serde(rename = "run.invalid")]
    RunInvalid,
    /// The frozen model artifact named by a promoted run is invalid.
    #[serde(rename = "run.model_artifact_invalid")]
    RunModelArtifactInvalid,
    /// The requested transition is not allowed in the current state.
    #[serde(rename = "run.conflict")]
    RunConflict,
    /// The diagnostic stage run is unknown.
    #[serde(rename = "stage.not_found")]
    StageNotFound,
    /// A stage submission or query is invalid.
    #[serde(rename = "stage.invalid")]
    StageInvalid,
    /// The requested stage transition is not allowed in its current state.
    #[serde(rename = "stage.conflict")]
    StageConflict,
    /// The improvement run is unknown.
    #[serde(rename = "research.not_found")]
    ResearchNotFound,
    /// An improvement-run request is invalid.
    #[serde(rename = "research.invalid")]
    ResearchInvalid,
    /// The requested improvement-run transition is not allowed.
    #[serde(rename = "research.conflict")]
    ResearchConflict,
    /// The upload exceeded the configured limit.
    #[serde(rename = "upload.too_large")]
    UploadTooLarge,
    /// No queue is configured.
    #[serde(rename = "queue.unavailable")]
    QueueUnavailable,
    /// A downstream service is unreachable or refused the proxied call.
    #[serde(rename = "service.unavailable")]
    ServiceUnavailable,
    /// The simulation run is unknown.
    #[serde(rename = "simulation.not_found")]
    SimulationNotFound,
    /// A mark was outside its window or violated the schema.
    #[serde(rename = "simulation.mark_invalid")]
    SimulationMarkInvalid,
    /// The check window is too small or not fully marked.
    #[serde(rename = "simulation.check_incomplete")]
    SimulationCheckIncomplete,
    /// No stored check exists for the run.
    #[serde(rename = "simulation.check_absent")]
    SimulationCheckAbsent,
    /// Marking is closed after a decision is recorded.
    #[serde(rename = "simulation.locked")]
    SimulationLocked,
    /// A runtime record is protected by its state or by a live reference.
    #[serde(rename = "history.protected")]
    HistoryProtected,
    /// The requested history transition is not allowed in the current state.
    #[serde(rename = "history.state")]
    HistoryState,
    /// The bearer token is absent or does not match the configured one.
    #[serde(rename = "auth.unauthorized")]
    Unauthorized,
    /// A sign-in is required and no valid session was presented.
    #[serde(rename = "auth.required")]
    AuthRequired,
    /// A link, code, session, or token is invalid, expired, or already used.
    #[serde(rename = "auth.invalid")]
    AuthInvalid,
    /// Too many sign-in requests or code attempts were made.
    #[serde(rename = "auth.rate_limited")]
    AuthRateLimited,
    /// The email address is not syntactically valid.
    #[serde(rename = "auth.email_invalid")]
    AuthEmailInvalid,
    /// The gateway is not in accounts mode.
    #[serde(rename = "auth.mode_disabled")]
    AuthModeDisabled,
    /// The profile id or email is already owned by another principal.
    #[serde(rename = "auth.conflict")]
    AuthConflict,
    /// An account update body or field is invalid.
    #[serde(rename = "account.invalid")]
    AccountInvalid,
    /// The mail transport is not configured or refused the message.
    #[serde(rename = "mail.unavailable")]
    MailUnavailable,
    /// The account reached the on-demand report-email rate limit.
    #[serde(rename = "report.rate_limited")]
    ReportRateLimited,
    /// The session id is unknown to the signed-in user.
    #[serde(rename = "session.not_found")]
    SessionNotFound,
    /// The agent token id is unknown to the signed-in user.
    #[serde(rename = "token.not_found")]
    TokenNotFound,
    /// The path is not a route this surface serves.
    #[serde(rename = "route.not_found")]
    RouteNotFound,
    /// The client was built against another generated client contract.
    #[serde(rename = "client.contract_mismatch")]
    ClientContractMismatch,
    /// Anything not classified above.
    #[serde(rename = "internal")]
    Internal,
}

impl ErrorCode {
    /// The wire token for this code.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ProfileNotFound => "profile.not_found",
            Self::ProfileInvalid => "profile.invalid",
            Self::DatasetNotFound => "dataset.not_found",
            Self::DatasetInvalid => "dataset.invalid",
            Self::ConfigInvalid => "config.invalid",
            Self::PackNotFound => "pack.not_found",
            Self::PackInvalid => "pack.invalid",
            Self::PackConflict => "pack.conflict",
            Self::ArtifactNotFound => "artifact.not_found",
            Self::ArtifactInvalid => "artifact.invalid",
            Self::ArtifactConflict => "artifact.conflict",
            Self::SignalInvalid => "signal.invalid",
            Self::HypothesisNotFound => "hypothesis.not_found",
            Self::HypothesisInvalid => "hypothesis.invalid",
            Self::RunNotFound => "run.not_found",
            Self::ChartNotFound => "chart.not_found",
            Self::LineageNotFound => "run.lineage_not_found",
            Self::RunInvalid => "run.invalid",
            Self::RunModelArtifactInvalid => "run.model_artifact_invalid",
            Self::RunConflict => "run.conflict",
            Self::StageNotFound => "stage.not_found",
            Self::StageInvalid => "stage.invalid",
            Self::StageConflict => "stage.conflict",
            Self::ResearchNotFound => "research.not_found",
            Self::ResearchInvalid => "research.invalid",
            Self::ResearchConflict => "research.conflict",
            Self::UploadTooLarge => "upload.too_large",
            Self::QueueUnavailable => "queue.unavailable",
            Self::ServiceUnavailable => "service.unavailable",
            Self::SimulationNotFound => "simulation.not_found",
            Self::SimulationMarkInvalid => "simulation.mark_invalid",
            Self::SimulationCheckIncomplete => "simulation.check_incomplete",
            Self::SimulationCheckAbsent => "simulation.check_absent",
            Self::SimulationLocked => "simulation.locked",
            Self::HistoryProtected => "history.protected",
            Self::HistoryState => "history.state",
            Self::Unauthorized => "auth.unauthorized",
            Self::AuthRequired => "auth.required",
            Self::AuthInvalid => "auth.invalid",
            Self::AuthRateLimited => "auth.rate_limited",
            Self::AuthEmailInvalid => "auth.email_invalid",
            Self::AuthModeDisabled => "auth.mode_disabled",
            Self::AuthConflict => "auth.conflict",
            Self::AccountInvalid => "account.invalid",
            Self::MailUnavailable => "mail.unavailable",
            Self::ReportRateLimited => "report.rate_limited",
            Self::SessionNotFound => "session.not_found",
            Self::TokenNotFound => "token.not_found",
            Self::RouteNotFound => "route.not_found",
            Self::ClientContractMismatch => "client.contract_mismatch",
            Self::Internal => "internal",
        }
    }

    /// The HTTP status a transport should use.
    ///
    /// This crate is transport-free; a server maps this number and nothing else.
    #[must_use]
    pub fn status(self) -> u16 {
        match self {
            Self::ProfileInvalid
            | Self::DatasetInvalid
            | Self::ConfigInvalid
            | Self::PackInvalid
            | Self::ArtifactInvalid
            | Self::SignalInvalid
            | Self::HypothesisInvalid
            | Self::RunInvalid
            | Self::RunModelArtifactInvalid
            | Self::StageInvalid
            | Self::ResearchInvalid
            | Self::SimulationMarkInvalid
            | Self::AuthEmailInvalid
            | Self::AccountInvalid => 400,
            Self::ProfileNotFound
            | Self::DatasetNotFound
            | Self::PackNotFound
            | Self::ArtifactNotFound
            | Self::HypothesisNotFound
            | Self::RunNotFound
            | Self::ChartNotFound
            | Self::LineageNotFound
            | Self::StageNotFound
            | Self::ResearchNotFound
            | Self::SimulationNotFound
            | Self::SimulationCheckAbsent
            | Self::SessionNotFound
            | Self::TokenNotFound
            | Self::RouteNotFound => 404,
            Self::RunConflict
            | Self::StageConflict
            | Self::ResearchConflict
            | Self::PackConflict
            | Self::ArtifactConflict
            | Self::SimulationCheckIncomplete
            | Self::SimulationLocked
            | Self::HistoryProtected
            | Self::HistoryState
            | Self::AuthModeDisabled
            | Self::AuthConflict
            | Self::ClientContractMismatch => 409,
            Self::Unauthorized | Self::AuthRequired | Self::AuthInvalid => 401,
            Self::AuthRateLimited | Self::ReportRateLimited => 429,
            Self::UploadTooLarge => 413,
            Self::QueueUnavailable | Self::ServiceUnavailable | Self::MailUnavailable => 503,
            Self::Internal => 500,
        }
    }
}

/// One failure: a stable code and a human message.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiError {
    /// The stable code.
    pub code: ErrorCode,
    /// A message a human can act on.
    pub message: String,
}

impl ApiError {
    /// Build an error.
    #[must_use]
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
}

/// The envelope every failed request returns.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorEnvelope {
    /// The contract version that produced the failure.
    pub v: String,
    /// The failure.
    pub error: ApiError,
}

impl ErrorEnvelope {
    /// Wrap an error with the current contract version.
    #[must_use]
    pub fn new(error: ApiError) -> Self {
        Self {
            v: API_VERSION.to_owned(),
            error,
        }
    }

    /// Build an envelope from a code and a message.
    #[must_use]
    pub fn of(code: ErrorCode, message: impl Into<String>) -> Self {
        Self::new(ApiError::new(code, message))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The one list every completeness check is generated from.
    ///
    /// `code_fixture!` turns it into `ALL`; `code_names!` turns it into an
    /// exhaustive `match`, so a new enum variant that is not added here does
    /// not compile instead of passing the fixture check silently.
    macro_rules! every_error_code {
        ($action:ident) => {
            $action! {
                ProfileNotFound,
                ProfileInvalid,
                DatasetNotFound,
                DatasetInvalid,
                ConfigInvalid,
                PackNotFound,
                PackInvalid,
                PackConflict,
                ArtifactNotFound,
                ArtifactInvalid,
                ArtifactConflict,
                SignalInvalid,
                HypothesisNotFound,
                HypothesisInvalid,
                RunNotFound,
                ChartNotFound,
                LineageNotFound,
                RunInvalid,
                RunModelArtifactInvalid,
                RunConflict,
                StageNotFound,
                StageInvalid,
                StageConflict,
                ResearchNotFound,
                ResearchInvalid,
                ResearchConflict,
                UploadTooLarge,
                QueueUnavailable,
                ServiceUnavailable,
                SimulationNotFound,
                SimulationMarkInvalid,
                SimulationCheckIncomplete,
                SimulationCheckAbsent,
                SimulationLocked,
                HistoryProtected,
                HistoryState,
                Unauthorized,
                AuthRequired,
                AuthInvalid,
                AuthRateLimited,
                AuthEmailInvalid,
                AuthModeDisabled,
                AuthConflict,
                AccountInvalid,
                MailUnavailable,
                ReportRateLimited,
                SessionNotFound,
                TokenNotFound,
                RouteNotFound,
                ClientContractMismatch,
                Internal,
            }
        };
    }

    macro_rules! code_fixture {
        ($($variant:ident),+ $(,)?) => {
            const ALL: [ErrorCode; <[()]>::len(&[$(code_fixture!(@unit $variant)),+])] =
                [$(ErrorCode::$variant),+];
        };
        (@unit $variant:ident) => {
            ()
        };
    }

    macro_rules! code_names {
        ($($variant:ident),+ $(,)?) => {
            fn variant_name(code: ErrorCode) -> &'static str {
                match code {
                    $(ErrorCode::$variant => stringify!($variant)),+
                }
            }
        };
    }

    every_error_code!(code_fixture);
    every_error_code!(code_names);

    #[test]
    fn the_fixture_lists_every_variant() {
        // `variant_name` is an exhaustive match over the same list as `ALL`, so
        // an enum variant missing from the list fails compilation. This test
        // then proves the fixture holds each named variant exactly once.
        let mut seen = std::collections::BTreeSet::new();
        for code in ALL {
            assert!(
                seen.insert(variant_name(code)),
                "{code:?} appears twice in ALL"
            );
        }
        assert_eq!(seen.len(), ALL.len(), "ALL holds a duplicate variant");
    }

    #[test]
    fn every_code_has_a_dotted_token_and_a_status() {
        for code in ALL {
            let token = code.as_str();
            assert!(
                token.contains('.') || token == "internal",
                "{code:?} is not namespaced"
            );
            assert!(
                (400..=599).contains(&code.status()),
                "{code:?} has no 4xx/5xx"
            );
        }
    }

    #[test]
    fn run_model_artifact_invalid_is_coded_and_mapped() {
        assert_eq!(
            ErrorCode::RunModelArtifactInvalid.as_str(),
            "run.model_artifact_invalid"
        );
        assert_eq!(ErrorCode::RunModelArtifactInvalid.status(), 400);
        assert!(ALL.contains(&ErrorCode::RunModelArtifactInvalid));
    }

    #[test]
    fn a_rejected_route_is_a_404_code() {
        assert_eq!(ErrorCode::RouteNotFound.as_str(), "route.not_found");
        assert_eq!(ErrorCode::RouteNotFound.status(), 404);
    }

    #[test]
    fn the_client_contract_lists_every_error_code() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../contracts/client-surface.json"
        );
        let text = std::fs::read_to_string(path).expect("the client contract file");
        let value: serde_json::Value = serde_json::from_str(&text).expect("the contract json");
        let listed: std::collections::BTreeSet<String> = value["errors"]
            .as_array()
            .expect("the contract errors array")
            .iter()
            .map(|entry| {
                entry["code"]
                    .as_str()
                    .expect("an error code string")
                    .to_owned()
            })
            .collect();
        let expected: std::collections::BTreeSet<String> =
            ALL.iter().map(|code| code.as_str().to_owned()).collect();
        assert_eq!(listed.len(), ALL.len(), "the contract error count differs");
        assert_eq!(
            listed, expected,
            "the client contract and ErrorCode enum disagree"
        );
    }

    #[test]
    fn tokens_are_unique() {
        let mut seen = std::collections::BTreeSet::new();
        for code in ALL {
            assert!(seen.insert(code.as_str()), "{code:?} repeats a token");
        }
    }

    #[test]
    fn serializes_the_dotted_token() {
        let text = serde_json::to_string(&ErrorCode::RunNotFound).expect("encode");
        assert_eq!(text, "\"run.not_found\"");
        let back: ErrorCode = serde_json::from_str(&text).expect("decode");
        assert_eq!(back, ErrorCode::RunNotFound);
    }

    #[test]
    fn the_envelope_carries_the_contract_version() {
        let envelope = ErrorEnvelope::of(ErrorCode::Internal, "boom");
        assert_eq!(envelope.v, API_VERSION);
        let text = serde_json::to_string(&envelope).expect("encode");
        assert!(text.contains("\"v\":\"quantrule.api/v1\""));
        assert!(text.contains("\"code\":\"internal\""));
    }
}
