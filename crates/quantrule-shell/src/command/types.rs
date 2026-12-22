//! The command vocabulary shared by the parser, the dispatcher, and help.
//!
//! A command names one gateway operation and carries only validated arguments.
//! The types here hold no transport and no rendering; they are what the parser
//! produces and what the dispatcher matches on.

use std::fmt;
use std::path::PathBuf;

use quantrule_api::{
    Digest, ImprovementDecision, ImprovementPartition, ImprovementRunState, ImprovementTier,
    MarkAction, MarkOrigin, MarkQuality, PackKind, PackState, RunState, Side, SimulationStatus,
};

use crate::token::BearerToken;

/// A flag that applies to every command.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(crate) struct GlobalOptions {
    /// The profile named on this invocation, if any.
    pub(crate) profile: Option<String>,
    /// The bearer token named on this invocation, if any.
    ///
    /// `BearerToken` renders redacted, so a debug print of an invocation cannot
    /// leak the shared secret.
    pub(crate) token: Option<BearerToken>,
    /// Print the gateway JSON instead of the human rendering.
    pub(crate) json: bool,
    /// Emit ANSI colour in the human rendering.
    pub(crate) color: bool,
    /// Force ASCII and no colour.
    pub(crate) plain: bool,
}

/// One parsed invocation.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Invocation {
    /// The global flags.
    pub(crate) globals: GlobalOptions,
    /// The registered command name.
    pub(crate) name: &'static str,
    /// The command.
    pub(crate) command: Command,
}

/// The runtime-history kinds the shell can list and erase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum HistoryKind {
    /// Coupled pipeline runs.
    Run,
    /// Diagnostic stage runs.
    Stage,
    /// Research records.
    Research,
    /// Simulation runs.
    Simulation,
    /// Catalog datasets.
    Dataset,
}

impl HistoryKind {
    /// The wire and usage token.
    #[must_use]
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Run => "run",
            Self::Stage => "stage",
            Self::Research => "research",
            Self::Simulation => "simulation",
            Self::Dataset => "dataset",
        }
    }

    /// Parse a usage token.
    #[must_use]
    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value {
            "run" => Some(Self::Run),
            "stage" => Some(Self::Stage),
            "research" => Some(Self::Research),
            "simulation" => Some(Self::Simulation),
            "dataset" => Some(Self::Dataset),
            _ => None,
        }
    }
}

/// A parsed shell command.
///
/// Total equality is not derived: the exit-lab options are floating-point
/// numbers, and a float has no total equality. Nothing keys a map or set by a
/// parsed command.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Command {
    /// Print a shell completion script.
    Completion {
        /// `bash`, `zsh`, `fish`, or `powershell`.
        shell: String,
    },
    /// Read the research programme context.
    Programme,
    /// Read the model portfolio roster, claim grades, and baselines.
    Models,
    /// Read one configuration's v12 model selection.
    ModelSelection {
        /// The configuration id.
        config_id: String,
    },
    /// Read one ELPM diagnostic pressure report.
    ModelElpm {
        /// The dataset identity.
        data_version: String,
        /// The configuration id.
        config_id: String,
        /// The timeframe code.
        timeframe: String,
        /// The optional zero-based as-of bar.
        bar: Option<usize>,
    },
    /// Read the trader overview.
    Overview,
    /// Read the gateway's health report.
    Health,
    /// Read what the gateway is and which contracts it speaks.
    Version,
    /// Read the gateway's account mode and registration policy.
    AuthStatus,
    /// Request a sign-in link and code.
    AuthLogin {
        /// The email to send the link and code to.
        email: String,
    },
    /// Complete a sign-in with the code from the email.
    AuthVerify {
        /// The one-time code.
        code: String,
    },
    /// Sign out the stored session.
    AuthLogout,
    /// Read the signed-in account.
    AuthWhoami,
    /// Create a named agent token.
    AuthTokenCreate {
        /// The label shown in the account session list.
        name: String,
        /// Optional lifetime in days.
        expires_in_days: Option<u32>,
    },
    /// List every session the signed-in user owns.
    AuthSessionList,
    /// Revoke one browser, CLI, or agent session.
    AuthSessionRevoke {
        /// The session id from `auth session list`.
        session_id: String,
    },
    /// List named agent tokens.
    AuthTokenList,
    /// Revoke one named agent token.
    AuthTokenRevoke {
        /// The session id from `auth token list`.
        session_id: String,
    },
    /// Read the account and notification preferences.
    AccountShow,
    /// Update notification preferences.
    AccountNotify {
        /// Run-succeeded email preference.
        run_succeeded: Option<bool>,
        /// Run-failed email preference.
        run_failed: Option<bool>,
        /// Research-decision email preference.
        research_decided: Option<bool>,
    },
    /// Read the evidence service's retention and cleanup snapshot.
    Operations,
    /// List datasets.
    DatasetList,
    /// Read one dataset record.
    DatasetShow {
        /// The content identity.
        data_version: String,
    },
    /// Upload one CSV as a dataset.
    DatasetUpload {
        /// The local CSV file.
        path: PathBuf,
        /// The catalog label; the gateway uses the file name when omitted.
        name: Option<String>,
        /// Use the tolerant ingest.
        tolerant: bool,
    },
    /// List run configurations.
    ConfigList,
    /// Read one configuration summary.
    ConfigShow {
        /// The stable config id.
        config_id: String,
    },
    /// Read one configuration detail.
    ConfigInspect {
        /// The stable config id.
        config_id: String,
    },
    /// Upload a configuration bundle from a directory.
    ConfigUpload {
        /// The local bundle directory.
        directory: PathBuf,
        /// The human label; the directory name when absent.
        name: Option<String>,
    },
    /// Submit a run.
    RunSubmit {
        /// The dataset to consume.
        data_version: String,
        /// The configuration to apply.
        config_id: String,
        /// The frozen model artifact to reuse, when this is a promoted run.
        model_artifact_id: Option<String>,
    },
    /// Read one run.
    RunStatus {
        /// The run id.
        run_id: String,
    },
    /// Watch one run until it is terminal.
    RunWatch {
        /// The run id.
        run_id: String,
        /// Seconds between polls.
        interval: u64,
        /// Seconds before the client gives up.
        timeout: u64,
    },
    /// Export one run's published report as Markdown, CSV, or PDF.
    RunExport {
        /// The run id.
        run_id: String,
        /// `markdown`, `csv`, or `pdf`.
        format: String,
        /// The local target file; absent prints text to stdout or a PDF receipt.
        out: Option<PathBuf>,
    },
    /// Append a note and tags to a run.
    RunAnnotate {
        /// The run id.
        run_id: String,
        /// The note text.
        note: Option<String>,
        /// The comma-separated tags, already split.
        tags: Vec<String>,
    },
    /// Read a run's annotation history.
    RunAnnotations {
        /// The run id.
        run_id: String,
    },
    /// Read one run's published portfolio report.
    RunReport {
        /// The run id.
        run_id: String,
    },
    /// Read one run's derived evaluation.
    RunAnalysis {
        /// The run id.
        run_id: String,
        /// The human section filter, or all sections.
        section: Option<String>,
    },
    /// Download one run's canonical chart export.
    RunCharts {
        /// The run id.
        run_id: String,
        /// The local target directory.
        directory: PathBuf,
    },
    /// Email one run's published report to the signed-in account.
    RunEmail {
        /// The run id.
        run_id: String,
    },
    /// Preview the run-report email without sending it.
    RunEmailPreview {
        /// The run id.
        run_id: String,
    },
    /// Read one run's published closed trades.
    RunTrades {
        /// The run id.
        run_id: String,
        /// At most this many rows.
        limit: Option<usize>,
    },
    /// Read one run's published equity series.
    RunEquity {
        /// The run id.
        run_id: String,
    },
    /// Compare two runs' published portfolio metrics.
    RunCompare {
        /// The candidate run id.
        candidate_run_id: String,
        /// The baseline run id.
        baseline_run_id: String,
    },
    /// List runs.
    RunList {
        /// Only this state.
        status: Option<RunState>,
        /// At most this many rows.
        limit: Option<usize>,
    },
    /// Download a run's artifacts into a directory.
    RunFetch {
        /// The run id.
        run_id: String,
        /// The local target directory.
        directory: PathBuf,
    },
    /// Cancel a run.
    RunCancel {
        /// The run id.
        run_id: String,
    },
    /// Read one run's recorded research artifact lineage.
    RunLineage {
        /// The run id.
        run_id: String,
    },
    /// Register one local pack document.
    PackCreate {
        /// The local pack JSON file.
        path: PathBuf,
    },
    /// List the pack registry.
    PackList {
        /// Only this pack kind.
        kind: Option<PackKind>,
        /// Only this lifecycle state.
        state: Option<PackState>,
    },
    /// Read one pack record.
    PackShow {
        /// The content id.
        pack_id: Digest,
    },
    /// Re-validate one draft pack.
    PackValidate {
        /// The content id.
        pack_id: Digest,
    },
    /// Freeze one validated pack.
    PackFreeze {
        /// The content id.
        pack_id: Digest,
    },
    /// Retire one frozen pack.
    PackRetire {
        /// The content id.
        pack_id: Digest,
    },
    /// Write one pack's canonical bytes to a local file.
    PackFetch {
        /// The content id.
        pack_id: Digest,
        /// The local target file.
        file: PathBuf,
    },
    /// Compute one signal artifact.
    SignalCreate {
        /// The frozen model artifact the signal reads.
        model_artifact_id: Digest,
        /// The dataset the model was computed from.
        data_version: Digest,
        /// The configuration the model was computed from.
        config_id: String,
        /// The frozen signal-mode strategy pack.
        strategy_pack_id: Digest,
    },
    /// List signal artifact metadata.
    SignalList {
        /// At most this many rows.
        limit: Option<usize>,
    },
    /// Read one signal artifact record.
    SignalShow {
        /// The content id.
        signal_id: Digest,
    },
    /// Write one signal's document to a local file.
    SignalFetch {
        /// The content id.
        signal_id: Digest,
        /// The local target file.
        file: PathBuf,
    },
    /// Submit a model stage run.
    StageRunModel {
        /// The dataset to consume.
        data_version: String,
        /// The configuration to apply.
        config_id: String,
    },
    /// Submit a strategy stage run.
    StageRunStrategy {
        /// The frozen model artifact the strategy reads.
        model_artifact_id: String,
        /// The configuration to apply.
        config_id: String,
    },
    /// Submit a portfolio stage run.
    StageRunPortfolio {
        /// The frozen decisions artifact the portfolio reads.
        decisions_artifact_id: String,
        /// The configuration to apply.
        config_id: String,
    },
    /// Explain one strategy decision bar.
    StageExplain {
        /// The stage run id.
        stage_run_id: String,
        /// The zero-based execution bar.
        bar: usize,
    },
    /// List diagnostic stage runs.
    StageList {
        /// Only this stage kind.
        kind: Option<quantrule_api::StageKind>,
        /// Only this state.
        status: Option<quantrule_api::StageState>,
        /// At most this many rows.
        limit: Option<usize>,
    },
    /// Read one stage run.
    StageShow {
        /// The stage run id.
        stage_run_id: String,
    },
    /// Read and render one model stage event batch.
    StageEvents {
        /// The stage run id.
        stage_run_id: String,
        /// The requested timeframe short code.
        timeframe: String,
    },
    /// Download a stage artifact set into a directory.
    StageFetch {
        /// The stage run id.
        stage_run_id: String,
        /// The local target directory.
        directory: PathBuf,
    },
    /// Cancel a stage run.
    StageCancel {
        /// The stage run id.
        stage_run_id: String,
    },
    /// Delete one diagnostic stage run.
    StageDelete {
        /// The stage run id.
        stage_run_id: String,
    },
    /// Inspect a dataset's candle coverage.
    InspectCandles {
        /// The content identity.
        data_version: String,
    },
    /// Inspect a dataset's timeframe ladder.
    InspectTimeframes {
        /// The content identity.
        data_version: String,
    },
    /// Read one dataset's coverage and partition context.
    InspectCoverage {
        /// The dataset version.
        data_version: String,
    },
    /// Read a dataset's event batch for one timeframe.
    InspectEvents {
        /// The content identity.
        data_version: String,
        /// The timeframe short code.
        timeframe: String,
    },
    /// Print the canonical digest the gateway recorded for a run.
    Verify {
        /// The run id.
        run_id: String,
    },
    /// List profiles.
    ProfileList,
    /// Create a profile.
    ProfileCreate {
        /// The display name.
        name: String,
        /// The explicit profile id; derived from the name when omitted.
        id: Option<String>,
    },
    /// Store a local default profile.
    ProfileUse {
        /// The profile to make the default.
        profile_id: String,
    },
    /// List simulation runs.
    SimulationList {
        /// Only this status.
        status: Option<SimulationStatus>,
        /// At most this many rows.
        limit: Option<usize>,
    },
    /// Create a simulation run.
    SimulationCreate {
        /// The premise, one sentence.
        premise: String,
        /// The recorded bundle to read.
        bundle: Digest,
        /// The context inputs the run reads.
        inputs: String,
        /// The window-selection seed.
        seed: u64,
        /// The mark criterion and check thresholds.
        criteria: String,
    },
    /// Show one simulation run with its recorded identity and decision.
    SimulationShow {
        /// The simulation id.
        sim_id: String,
    },
    /// Select the windows of a simulation run.
    SimulationWindows {
        /// The simulation id.
        sim_id: String,
    },
    /// Read one chart window series.
    SimulationSeries {
        /// The simulation id.
        sim_id: String,
        /// The zero-based window number.
        chart: u64,
        /// Marking candles to display; absent means the whole window.
        candles: Option<usize>,
        /// Context margin on each side, in bars.
        context_bars: Option<usize>,
    },
    /// Download the canonical numbered chart SVG.
    SimulationChart {
        /// The simulation id.
        sim_id: String,
        /// The zero-based window number.
        chart: u64,
        /// Marking candles to display; absent means the whole window.
        candles: Option<usize>,
        /// Context margin on each side, in bars.
        context_bars: Option<usize>,
        /// `human`, `oracle`, or `all`.
        origin: Option<String>,
        /// The local SVG target.
        out: Option<PathBuf>,
        /// Print the SVG text instead of writing a file.
        stdout: bool,
    },
    /// Read the indicator-at-marks meta evaluation.
    SimulationMeta {
        /// The simulation id.
        sim_id: String,
        /// `human` or `all`.
        origin: Option<String>,
    },
    /// Delete one human mark.
    SimulationUnmark {
        /// The simulation id.
        sim_id: String,
        /// The mark id.
        mark_id: String,
    },
    /// Add one mark to a simulation window.
    SimulationMark {
        /// The simulation id.
        sim_id: String,
        /// The window the mark belongs to.
        chart: String,
        /// The bar index inside the window.
        bar: u64,
        /// Entry or exit.
        action: MarkAction,
        /// Good, bad, or neutral.
        quality: MarkQuality,
        /// Long or short.
        side: Side,
        /// The optional reason.
        note: String,
    },
    /// List a simulation's marks.
    SimulationMarks {
        /// The simulation id.
        sim_id: String,
        /// Only this origin.
        origin: Option<MarkOrigin>,
    },
    /// Compare a simulation's human and oracle marks.
    SimulationReview {
        /// The simulation id.
        sim_id: String,
    },
    /// Export one simulation run's review as a PDF.
    SimulationExport {
        /// The simulation id.
        sim_id: String,
        /// The local PDF target.
        out: PathBuf,
    },
    /// Email the simulation review PDF to the signed-in account.
    SimulationEmail {
        /// The simulation id.
        sim_id: String,
    },
    /// Preview the simulation review email without sending it.
    SimulationEmailPreview {
        /// The simulation id.
        sim_id: String,
    },
    /// Ask the server for the deterministic oracle marks.
    SimulationOracle {
        /// The simulation id.
        sim_id: String,
    },
    /// Run the simulation check.
    SimulationCheck {
        /// The simulation id.
        sim_id: String,
    },
    /// Compare the fixed exit rules over the human marks and the check event.
    SimulationExitLab {
        /// The simulation id.
        sim_id: String,
        /// Bars held at most.
        horizon_bars: Option<usize>,
        /// The fixed target, in ATR.
        target_atr: Option<f64>,
        /// The fixed stop, in ATR.
        stop_atr: Option<f64>,
        /// The partial target, in ATR.
        partial_atr: Option<f64>,
        /// The round-trip cost proxy, in basis points.
        cost_bps: Option<f64>,
    },
    /// Read the stored simulation check.
    SimulationCheckShow {
        /// The simulation id.
        sim_id: String,
    },
    /// Record a simulation decision.
    SimulationDecide {
        /// The simulation id.
        sim_id: String,
        /// `test`, `refine`, or `stop`.
        decision: String,
        /// The reason.
        note: String,
    },
    /// Create a v3 improvement-run pre-registration.
    ResearchCreate {
        /// The tier that changes.
        tier: ImprovementTier,
        /// One falsifiable sentence.
        hypothesis: String,
        /// The declared partition.
        partition: ImprovementPartition,
        /// The gateway dataset reference.
        data_version: String,
        /// The gateway configuration reference.
        config_id: String,
        /// The qualification-criteria reference.
        criteria_id: Option<String>,
        /// The non-empty green-criteria object.
        green_criteria: serde_json::Value,
        /// The accepted baseline reference.
        baseline: Option<String>,
        /// The repository commit at pre-registration.
        code_commit: String,
        /// The deterministic seed.
        seed: u64,
        /// Whether analytics output is part of the run.
        analytics: Option<bool>,
        /// The deliberate one-shot holdout confirmation.
        confirm_holdout: bool,
    },
    /// Validate a pre-registration without creating it.
    ResearchValidate {
        /// The tier that changes.
        tier: ImprovementTier,
        /// One falsifiable sentence.
        hypothesis: String,
        /// The declared partition.
        partition: ImprovementPartition,
        /// The gateway dataset reference.
        data_version: String,
        /// The gateway configuration reference.
        config_id: String,
        /// The qualification-criteria reference.
        criteria_id: Option<String>,
        /// The non-empty green-criteria object.
        green_criteria: serde_json::Value,
        /// The accepted baseline reference.
        baseline: Option<String>,
        /// The repository commit at pre-registration.
        code_commit: String,
        /// The deterministic seed.
        seed: u64,
        /// Whether analytics output is part of the run.
        analytics: Option<bool>,
        /// The deliberate one-shot holdout confirmation.
        confirm_holdout: bool,
    },
    /// Submit the coupled pipeline run for a pre-registration.
    ResearchSubmit {
        /// The improvement id.
        improvement_id: String,
    },
    /// List improvement runs.
    ResearchList {
        /// Only this tier.
        tier: Option<ImprovementTier>,
        /// Only this state.
        state: Option<ImprovementRunState>,
        /// At most this many rows.
        limit: Option<usize>,
    },
    /// Read one improvement run.
    ResearchShow {
        /// The improvement id.
        improvement_id: String,
    },
    /// Compare one improvement run with a baseline.
    ResearchCompare {
        /// The improvement id.
        improvement_id: String,
        /// The baseline override.
        baseline: Option<String>,
    },
    /// Export one improvement run's published comparison as a PDF.
    ResearchExport {
        /// The improvement id.
        improvement_id: String,
        /// The optional baseline override.
        baseline: Option<String>,
        /// The local PDF target.
        out: PathBuf,
    },
    /// Email the research comparison PDF to the signed-in account.
    ResearchEmail {
        /// The improvement id.
        improvement_id: String,
        /// The optional baseline override.
        baseline: Option<String>,
    },
    /// Preview the research comparison email without sending it.
    ResearchEmailPreview {
        /// The improvement id.
        improvement_id: String,
        /// The optional baseline override.
        baseline: Option<String>,
    },
    /// Record one human decision.
    ResearchDecide {
        /// The improvement id.
        improvement_id: String,
        /// The decision.
        decision: ImprovementDecision,
        /// The note.
        note: String,
        /// The deliberate consequence confirmation for an accepted decision.
        confirm_consequence: bool,
    },
    /// List accepted baselines.
    BaselineList,
    /// Show the current baseline for one tier.
    BaselineShow {
        /// The tier.
        tier: ImprovementTier,
    },
    /// List invalidation tombstones.
    InvalidationList,
    /// List runtime history.
    HistoryList {
        /// The runtime kind.
        kind: HistoryKind,
        /// Include archived records.
        include_archived: bool,
        /// At most this many rows.
        limit: Option<usize>,
    },
    /// Archive one runtime record.
    HistoryArchive {
        /// The runtime kind.
        kind: HistoryKind,
        /// The record identity.
        id: String,
        /// Print the intended operation without calling the gateway.
        dry_run: bool,
    },
    /// Erase one runtime record.
    HistoryErase {
        /// The runtime kind.
        kind: HistoryKind,
        /// The record identity.
        id: String,
        /// The typed confirmation.
        confirm: String,
        /// Print the intended operation without calling the gateway.
        dry_run: bool,
    },
    /// Print the command reference.
    Help(HelpTopic),
    /// Exit the interactive shell.
    Quit,
}

/// A topic selected by `help`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum HelpTopic {
    /// The one-screen command map.
    Short,
    /// Every command contract.
    All,
    /// The precise-term glossary.
    Glossary,
    /// The workflow selection guide.
    Workflows,
    /// The trader-first navigation groups.
    Groups,
    /// The panel guide.
    Panels,
    /// The metric dictionary.
    Metrics,
    /// The chart dictionary.
    Charts,
    /// The semantic colour legend.
    Colors,
    /// The CLI layout guide.
    Layout,
    /// The user/profile guide.
    User,
    /// One command, named by one or two words.
    Command(String),
}

/// A command line could not be parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ParseError {
    /// The command is not known.
    Unknown(String),
    /// The usage line is invalid, an argument is missing, or an option is
    /// unknown.
    Usage(String),
    /// A help topic is unknown.
    Help(String),
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unknown(name) => write!(formatter, "unknown command '{name}'; type help"),
            Self::Usage(message) | Self::Help(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for ParseError {}
