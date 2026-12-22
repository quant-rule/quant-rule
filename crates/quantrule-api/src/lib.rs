//! The `quantrule.api/v1` contract types.
//!
//! This crate is the single definition of what crosses a process boundary: the
//! run lifecycle, the catalog records, the profile header, the simulation
//! surface, the health report, and the error envelope. The gateway and the
//! clients depend on it; it depends on no engine crate.
//!
//! Types here are transport-free. HTTP status mapping is a method that returns a
//! number, not an adapter, so the crate stays usable from a test, a CLI, or a
//! server without pulling a runtime in.

#![forbid(unsafe_code)]

pub mod action;
pub mod analysis;
pub mod annotation;
mod artifact;
pub mod auth;
pub mod catalog;
pub mod client_contract_hash;
pub mod criteria;
pub mod digest;
pub mod document;
pub mod elpm;
pub mod error;
pub mod health;
pub mod history;
pub mod identity;
pub mod improvement;
pub mod model;
pub mod model_contract;
pub mod model_portfolio;
pub mod operations;
mod overview;
pub mod pack;
mod preflight;
pub mod profile;
mod programme;
pub mod report;
pub mod research;
pub mod run;
pub mod sha256;
pub mod signal;
pub mod simulation;
pub mod stage;
pub mod version;

pub use action::ActionId;
pub use analysis::{
    ANALYSIS_SCHEMA, AnalysisAssumptions, AnalysisCheck, AnalysisMetric, AnalysisPeriod,
    AnalysisRegime, AnalysisSource, AnalysisYearReturn, RunAnalysis, RunChartManifest, RunChartRef,
};
pub use annotation::{
    ANNOTATION_NOTE_MAX, ANNOTATION_TAG_MAX, ANNOTATION_TAGS_MAX, AnnotateRunRequest,
    RunAnnotation, RunAnnotations,
};
pub use artifact::{
    ArtifactKind, ArtifactRecord, ArtifactReference, ArtifactReferenceCount, ArtifactReferenceKind,
    ArtifactReferenceRequest, ArtifactSummary, CollectArtifactsResponse, CollectedArtifact,
    ReleaseArtifactReferenceRequest,
};
pub use auth::{
    AccountView, AuthMode, AuthProfile, AuthStatus, CreateTokenRequest, CreatedToken, LoginClient,
    LoginRequest, LoginResponse, NotificationPreferences, Registration, SessionKind, SessionList,
    SessionSummary, UpdateAccountRequest, UserSummary, VerifyLoginRequest, VerifyLoginResponse,
};
pub use catalog::{
    ConfigDetail, ConfigOrigin, ConfigSummary, CoverageReport, DatasetRecord, DatasetRecordView,
    DatasetReference, DatasetReferenceCount, DatasetReferenceKind, DatasetReferenceRequest,
    DatasetSummary, DatasetSummaryView, EraseDatasetResponse, PartitionCoverage, QualityReport,
    ReleaseDatasetReferenceRequest, SkippedRow, TimeframeBars, TimeframeCoverage,
    TimeframeInspection, UploadConfigRequest,
};
pub use criteria::CriteriaResult;
pub use digest::{Digest, DigestError, model_input_hash};
pub use document::{
    DocumentExport, DocumentKind, EMAIL_DELIVERY_MANIFEST_SCHEMA,
    RESEARCH_COMPARISON_DOCUMENT_SCHEMA, RUN_REPORT_DOCUMENT_SCHEMA, ReportEmailAttachment,
    ReportEmailAttachmentKind, SIMULATION_REVIEW_DOCUMENT_SCHEMA,
};
pub use elpm::{
    ELPM_REPORT_VIEW_SCHEMA, ElpmDistributionRecord, ElpmGridMetadata, ElpmMassField,
    ElpmReportView,
};
pub use error::{ApiError, ErrorCode, ErrorEnvelope};
pub use health::{HealthReport, ServiceHealth, ServiceState, VersionInfo};
pub use history::EraseReceipt;
pub use identity::{EditionDate, Identity, IdentityError, IdentityKind};
pub use improvement::{
    BaselineRecord, ComparisonRow, CreateImprovementRequest, DecideImprovementRequest,
    HoldoutAccess, IMPROVEMENT_RUN_SCHEMA, IMPROVEMENT_RUN_SCHEMA_V2, ImprovementComparison,
    ImprovementDecision, ImprovementManifest, ImprovementManifestError, ImprovementPartition,
    ImprovementRunDetail, ImprovementRunDetailView, ImprovementRunState, ImprovementRunSummary,
    ImprovementRunSummaryView, ImprovementTier, InvalidationRecord, date_to_epoch,
};
pub use model::{EventBatch, EventRecord, ModelComputeRequest, ModelObject};
pub use model_contract::{
    AcceptanceDecision, CLAIM_CONTRACT_SCHEMA, COMPUTATION_IDENTITY_SCHEMA, ClaimContract,
    ComputationIdentity, DependencyRelations, EVENT_CONTRACT_SCHEMA, EVIDENCE_CONTRACT_SCHEMA,
    EXPERIMENT_LEDGER_SCHEMA, EventContract, EvidenceContract, ExperimentLedgerEntry,
    INDICATOR_CONTRACT_SCHEMA, IndicatorContract, PROBE_EXECUTION_SCHEMA,
    PROVENANCE_ENVELOPE_SCHEMA, ProbeExecutionResult, ProvenanceEnvelope, RESEARCH_PROBE_SCHEMA,
    RESEARCH_PROGRAMME_SCHEMA, ResearchProbeManifest, ResearchProgrammeVersion, ValidatorDecision,
};
pub use model_portfolio::{
    MODEL_PORTFOLIO_VIEW_SCHEMA, MODEL_SELECTION_VIEW_SCHEMA, ModelClaimGrade, ModelPortfolioView,
    ModelRosterEntry, ModelSelectionView, SelectedModel,
};
pub use operations::{CleanupReport, OperationsReport};
pub use overview::{Overview, OverviewCounts, OverviewDataset, OverviewResearch, OverviewRun};
pub use pack::{
    PackKind, PackLifecycleEvent, PackRecord, PackRecordView, PackState, PackSummary,
    PackSummaryView, PackValidationRecord,
};
pub use preflight::{ResearchCheck, ResearchValidation};
pub use profile::{
    CLIENT_CONTRACT_HEADER, CreateProfileRequest, DEFAULT_PROFILE, PROFILE_HEADER, ProfileId,
    ProfileSummary,
};
pub use programme::{
    Programme, ProgrammeBudget, ProgrammeCell, ProgrammeLinks, ProgrammePartition,
};
pub use report::{
    MonthlyReturn, RunComparison, RunComparisonRow, RunEquity, RunEquityPoint, RunMetrics,
    RunReport, RunTrade, RunTrades,
};
pub use research::{
    ContentReference, PackProvenance, RecordRunLineageRequest, ReferenceKind, RunArtifactReference,
    RunLineage,
};
pub use run::{
    ArtifactRef, Provenance, ReportEmailPreview, ReportEmailReceipt, RunDetail, RunDetailView,
    RunDigest, RunId, RunState, RunSummary, RunSummaryView, StageName, StageProgress, StageStatus,
    SubmitRunRequest, SubmitRunResponse,
};
pub use sha256::{Sha256, sha256, sha256_hex};
pub use signal::{SIGNAL_REQUEST_SCHEMA, SIGNAL_RESPONSE_SCHEMA, SignalRequest, SignalResponse};
pub use simulation::{
    CreateSimulationRequest, ExitLab, ExitLabRow, ExitLabWindow, Mark, MarkAction, MarkOrigin,
    MarkQuality, Side, SimulationCheckFailure, SimulationCheckFailureCode, SimulationCounts,
    SimulationDecisionKind, SimulationDecisionView, SimulationDetailView, SimulationEraseResponse,
    SimulationId, SimulationMeta, SimulationMetaCell, SimulationMetaCheck, SimulationMetaHalfYear,
    SimulationMetaRow, SimulationMetaStats, SimulationMetaWindow, SimulationReview,
    SimulationReviewCell, SimulationReviewPair, SimulationReviewWindow, SimulationStatus,
    SimulationSummary, SimulationSummaryView,
};
pub use stage::{
    MODEL_SELECTION_MANIFEST_SCHEMA, ModelSelectionEntry, ModelSelectionManifest, StageArtifact,
    StageArtifactError, StageInput, StageKind, StageProvenance, StageRunDetail, StageRunDetailView,
    StageRunId, StageRunRequest, StageRunSummary, StageRunSummaryView, StageState,
    StageSubmitResponse,
};
pub use version::{
    API_VERSION, BUNDLE_CONTRACT, DATASET_CONTRACT, DEPLOY_CONTRACT, LABELS_CONTRACT,
    QUEUE_CONTRACT, RUN_CONTRACT,
};
