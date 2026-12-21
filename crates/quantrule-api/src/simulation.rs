//! The simulation surface: chart-first, hindsight-labeled research.
//!
//! A simulation run is not a run. It has no `run_id`, no canonical digest, and
//! no control-plane message. It records an inputs digest, because the window
//! selection and the oracle are deterministic while the human marks are not.

use serde::{Deserialize, Serialize};

use crate::action::ActionId;
use crate::digest::Digest;

/// The simulation bundle schema token.
pub const BUNDLE_SCHEMA: &str = "quantrule.simulation-bundle/v2";

/// The content-addressed key of one recorded simulation bundle.
#[must_use]
pub fn bundle_key(digest: &Digest) -> String {
    format!("simulation/bundles/{}.json", digest.as_hex())
}

/// The identity of one simulation run.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SimulationId(pub String);

impl std::fmt::Display for SimulationId {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// Where a simulation run is in the research loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimulationStatus {
    /// Premise recorded; windows not selected.
    Draft,
    /// Windows selected; marking in progress.
    Marking,
    /// Oracle run and review written.
    Reviewed,
    /// The check has run on the unmarked window.
    Checked,
    /// A decision is recorded; marking is closed.
    Decided,
}

/// What a mark refers to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarkAction {
    /// An entry.
    Entry,
    /// An exit.
    Exit,
}

/// How good the mark is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarkQuality {
    /// A good example.
    Good,
    /// A bad example.
    Bad,
    /// Neither; kept for context.
    Neutral,
}

/// The direction of a mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    /// Long.
    Long,
    /// Short.
    Short,
}

/// Who produced a mark.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MarkOrigin {
    /// A person clicking the chart.
    Human,
    /// The deterministic hindsight labeler.
    Oracle,
}

/// One mark on a chart window.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mark {
    /// Server-assigned id.
    pub mark_id: String,
    /// The window this mark belongs to.
    pub chart: String,
    /// The bar index inside the window.
    pub bar: u64,
    /// Server-assigned time; the client clock is untrusted.
    pub marked_time_utc: String,
    /// Entry or exit.
    pub action: MarkAction,
    /// Good, bad, or neutral.
    pub quality: MarkQuality,
    /// Long or short.
    pub side: Side,
    /// Who made it.
    pub origin: MarkOrigin,
    /// The reason, at most 500 characters.
    pub note: String,
}

/// One human mark paired with an oracle mark on the same anchor.
///
/// The anchor is the window, bar, action, and side. `agree` compares the two
/// recorded qualities; the pair is a presentation of two published records, not
/// a model measurement.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimulationReviewPair {
    /// The zero-based window.
    pub chart: u64,
    /// The bar position inside the window.
    pub bar: u64,
    /// Entry or exit.
    pub action: MarkAction,
    /// Long or short.
    pub side: Side,
    /// The human mark.
    pub human: Mark,
    /// The oracle mark.
    pub oracle: Mark,
    /// Whether the two qualities agree.
    pub agree: bool,
}

/// One cell of the human-versus-oracle quality matrix.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimulationReviewCell {
    /// The human quality.
    pub human: MarkQuality,
    /// The oracle quality.
    pub oracle: MarkQuality,
    /// Pairs in this cell, in anchor order.
    pub pairs: Vec<SimulationReviewPair>,
}

/// Per-window agreement counts for the review breakdown.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimulationReviewWindow {
    /// The zero-based window.
    pub chart: u64,
    /// Human marks in the window.
    pub human: u64,
    /// Oracle marks in the window.
    pub oracle: u64,
    /// Pairs matched in the window.
    pub matched: u64,
    /// Pairs that agree.
    pub agreed: u64,
    /// Pairs that disagree.
    pub disagreed: u64,
    /// Human marks with no oracle counterpart.
    pub human_only: u64,
    /// Oracle marks with no human counterpart.
    pub oracle_only: u64,
}

/// The deterministic comparison of one run's human and oracle marks.
///
/// The matrix is a research-plane presentation: it has no model reading, no
/// canonical digest, and no route into the signal path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimulationReview {
    /// The simulation run.
    pub sim_id: SimulationId,
    /// The nine quality cells, in quality order.
    pub cells: Vec<SimulationReviewCell>,
    /// Every matched pair, in anchor order.
    pub matched: Vec<SimulationReviewPair>,
    /// The matched pairs that agree.
    pub agreed: Vec<SimulationReviewPair>,
    /// The matched pairs that disagree.
    pub disagreed: Vec<SimulationReviewPair>,
    /// Human marks with no oracle counterpart.
    pub human_only: Vec<Mark>,
    /// Oracle marks with no human counterpart.
    pub oracle_only: Vec<Mark>,
    /// The per-window breakdown.
    pub windows: Vec<SimulationReviewWindow>,
}

/// A simulation run in a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimulationSummary {
    /// The id.
    pub sim_id: SimulationId,
    /// The premise, one sentence.
    pub premise: String,
    /// The research-loop stage.
    pub status: SimulationStatus,
    /// Windows selected.
    pub windows: u32,
    /// Human marks recorded.
    pub marks: u64,
    /// The recorded model bundle the run reads.
    pub bundle: Digest,
    /// Windows carrying at least one human mark.
    pub marked_windows: u64,
    /// When the run was archived, RFC 3339 UTC. Absent while active.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived_at: Option<String>,
}

/// The result of erasing one simulation run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimulationEraseResponse {
    /// The erased run id.
    pub sim_id: SimulationId,
}

/// A request to create a simulation run.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateSimulationRequest {
    /// The premise, one sentence.
    pub premise: String,
    /// The recorded model bundle to read.
    pub bundle: Digest,
    /// The context inputs the run reads; absent means unspecified. An empty
    /// value is omitted so the shell's older body keeps its wire shape.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub inputs: String,
    /// The seed for window selection.
    pub seed: u64,
    /// The mark criterion and check thresholds, recorded before the first mark.
    pub criteria: String,
}

/// A simulation summary with the actions its state allows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimulationSummaryView {
    /// The summary fields at the top level.
    #[serde(flatten)]
    pub simulation: SimulationSummary,
    /// Actions this record currently allows.
    #[serde(default)]
    pub allowed_actions: Vec<ActionId>,
}

/// The counts a simulation record carries.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimulationCounts {
    /// Windows selected.
    pub windows: u32,
    /// Windows carrying at least one human mark.
    pub marked_windows: u64,
    /// Human marks.
    pub human_marks: u64,
    /// Oracle marks.
    pub oracle_marks: u64,
}

/// The human outcome recorded for a simulation run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimulationDecisionKind {
    /// Promote the pattern to a test.
    Test,
    /// Refine the premise and mark again.
    Refine,
    /// Stop the hypothesis.
    Stop,
}

/// One recorded simulation decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimulationDecisionView {
    /// The outcome.
    pub decision: SimulationDecisionKind,
    /// The human note.
    pub note: String,
    /// The server-assigned decision time, RFC 3339 UTC.
    pub decided_at_utc: String,
}

/// One simulation run in detail, with the actions its state allows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimulationDetailView {
    /// The id.
    pub sim_id: SimulationId,
    /// The premise.
    pub premise: String,
    /// The research-loop stage.
    pub status: SimulationStatus,
    /// The bundle reference.
    pub bundle: Digest,
    /// The context inputs.
    pub inputs: String,
    /// The inputs digest.
    pub inputs_digest: Digest,
    /// The seed.
    pub seed: u64,
    /// The criteria text.
    pub criteria: String,
    /// The recorded bundle data version.
    pub data_version: String,
    /// The recorded bundle model version.
    pub model_version: String,
    /// The recorded bundle registry version.
    pub registry_version: String,
    /// The declared partition.
    pub partition: String,
    /// The bundle timeframe, in seconds. Absent only when the bundle cannot
    /// be read and no window selection has recorded it yet.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeframe_secs: Option<u64>,
    /// The counts.
    pub counts: SimulationCounts,
    /// The decision, when recorded.
    pub decision: Option<SimulationDecisionView>,
    /// Server-assigned creation time, RFC 3339 UTC.
    pub created_at: String,
    /// Actions this record currently allows.
    #[serde(default)]
    pub allowed_actions: Vec<ActionId>,
}

/// One aggregate row of an exit-rule comparison.
///
/// The set, side, and rule are published words; the numbers are the lab's
/// descriptive statistics over the fixed entries. A row is a comparison, never
/// a claim of edge.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExitLabRow {
    /// The set: `label` or `check`.
    pub set: String,
    /// The side.
    pub side: String,
    /// The exit rule.
    pub rule: String,
    /// Entries in the group.
    pub n: u64,
    /// Mean net return after the cost proxy.
    pub mean_return: f64,
    /// Share of positive returns.
    pub hit_rate: f64,
    /// Mean captured share, absent when no entry had a favourable move.
    pub mean_captured: Option<f64>,
}

/// One recorded window of the exit lab, as text.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExitLabWindow {
    /// The window start.
    #[serde(rename = "from")]
    pub from: String,
    /// The window end.
    #[serde(rename = "to")]
    pub to: String,
}

/// The exit-rule comparison over a simulation run's marks.
///
/// The label set is the human's entry marks; the check set is the run's
/// recorded check event.
/// The record is a research-plane read: it has no canonical digest and never
/// feeds the signal path.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ExitLab {
    /// The simulation run.
    pub sim_id: SimulationId,
    /// Bars held at most.
    pub horizon_bars: u64,
    /// The round-trip cost proxy, in basis points.
    pub cost_bps: f64,
    /// The label window.
    pub label_window: ExitLabWindow,
    /// The check window.
    pub check_window: ExitLabWindow,
    /// Entries compared in the label set.
    pub label_entries: u64,
    /// Entries compared in the check set.
    pub check_entries: u64,
    /// The label comparison.
    pub label_table: Vec<ExitLabRow>,
    /// The check comparison.
    pub check_table: Vec<ExitLabRow>,
    /// The boundary statement.
    pub claim: String,
}

/// One structured reason a check criterion failed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimulationCheckFailure {
    /// The stable failure code.
    pub code: SimulationCheckFailureCode,
    /// The side whose set failed, absent for a whole-check failure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub side: Option<String>,
}

/// The stable codes a check failure carries.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SimulationCheckFailureCode {
    /// The check produced no side result.
    NoSideResult,
    /// A side had fewer than the minimum non-overlapping events.
    TooFewEvents,
    /// A side's filtered mean net is not positive.
    MeanNetNotPositive,
    /// A side's filtered hit rate is not above 50%.
    HitRateNotAboveHalf,
    /// A side's filtered mean net does not beat its control.
    MeanNetNotAboveControl,
    /// A side's filtered hit rate does not beat its control.
    HitRateNotAboveControl,
    /// A side's direction does not hold in enough half-years.
    DirectionNotThreeHalfYears,
}

impl SimulationCheckFailureCode {
    /// The wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::NoSideResult => "no_side_result",
            Self::TooFewEvents => "too_few_events",
            Self::MeanNetNotPositive => "mean_net_not_positive",
            Self::HitRateNotAboveHalf => "hit_rate_not_above_half",
            Self::MeanNetNotAboveControl => "mean_net_not_above_control",
            Self::HitRateNotAboveControl => "hit_rate_not_above_control",
            Self::DirectionNotThreeHalfYears => "direction_not_three_half_years",
        }
    }
}

/// A half-year bucket in a meta evaluation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimulationMetaHalfYear {
    /// The bucket label, such as `2020H1`.
    pub bucket: String,
    /// Events in the bucket.
    pub n: u64,
    /// Mean net result in the bucket.
    pub mean_net: f64,
}

/// The statistics of one filtered or control set.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimulationMetaStats {
    /// Events in the set.
    pub n: u64,
    /// Mean net result, absent when the set is empty.
    pub mean_net: Option<f64>,
    /// Share of positive net results, absent when the set is empty.
    pub hit_rate: Option<f64>,
    /// The half-year buckets, ordered by label.
    pub half_years: Vec<SimulationMetaHalfYear>,
    /// Half-year buckets with enough events and a positive mean.
    pub positive_half_years: Option<u64>,
}

/// One labelled entry with its forward path and context.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimulationMetaRow {
    /// The chart the mark belonged to, as the mark names it.
    pub chart: String,
    /// The zero-based chart index, when the chart name parses.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chart_index: Option<u64>,
    /// The bar position inside the chart window, when it maps.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window_bar: Option<u64>,
    /// The recorded mark timestamp.
    pub marked_time_utc: String,
    /// The bundle bar the mark mapped to.
    pub bar: u64,
    /// The side.
    pub side: Side,
    /// The measured quality.
    pub quality: MarkQuality,
    /// The signed forward result.
    pub return_50: f64,
    /// The best excursion in favour, in ATR.
    pub mfe_50: f64,
    /// The worst excursion against, in ATR.
    pub mae_50: f64,
    /// The EMA stack code: `-1` bear, `0` mixed, `1` bull; absent when missing.
    pub ema_stack: Option<i32>,
    /// The RSI zone code: `-1` oversold, `0` middle, `1` overbought; absent when missing.
    pub rsi_zone: Option<i32>,
    /// The RSI reading.
    pub rsi: Option<f64>,
    /// The ATR ratio.
    pub atr_ratio: Option<f64>,
    /// The ADX reading.
    pub adx: Option<f64>,
    /// The close position.
    pub close_position: Option<f64>,
    /// The upper wick ratio.
    pub upper_wick: Option<f64>,
    /// The lower wick ratio.
    pub lower_wick: Option<f64>,
    /// The body ratio.
    pub body_ratio: Option<f64>,
    /// The ATR bucket code: `0` below 1.0, `1` at or above 1.0; absent when missing.
    pub atr_bucket: Option<i32>,
}

/// One context cell in the meta evaluation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimulationMetaCell {
    /// The side.
    pub side: Side,
    /// The EMA stack code: `-1` bear, `0` mixed, `1` bull; absent when missing.
    pub ema_stack: Option<i32>,
    /// The ATR bucket code: `0` below 1.0, `1` at or above 1.0; absent when missing.
    pub atr_bucket: Option<i32>,
    /// Marks in the cell.
    pub n: u64,
    /// Mean signed forward result.
    pub mean_return: f64,
    /// Share of positive forward results.
    pub hit_rate: f64,
    /// Mean best excursion in favour.
    pub mean_mfe: f64,
    /// Mean worst excursion against.
    pub mean_mae: f64,
}

/// The candidate cell checked on the unmarked window.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimulationMetaCheck {
    /// The cell under test.
    pub cell: SimulationMetaCell,
    /// The filtered set.
    pub filtered: SimulationMetaStats,
    /// The unfiltered control.
    pub control: SimulationMetaStats,
    /// Whether a side had fewer than the minimum marks.
    pub underpowered: bool,
    /// The screen verdict.
    pub verdict: String,
}

/// The windows and thresholds of one meta evaluation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SimulationMetaWindow {
    /// The window start, RFC 3339 UTC.
    #[serde(rename = "from")]
    pub from: String,
    /// The window end, RFC 3339 UTC.
    #[serde(rename = "to")]
    pub to: String,
}

/// The indicator-at-marks meta evaluation.
///
/// The evaluation is descriptive and hindsight-labeled. It has no canonical
/// digest, is not a run artifact, and never feeds the signal path.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SimulationMeta {
    /// The simulation run.
    pub sim_id: SimulationId,
    /// The bundle timeframe, in seconds.
    pub timeframe_secs: u64,
    /// The forward horizon, in bars.
    pub horizon_bars: u64,
    /// The fewest marks a candidate cell needs.
    pub min_cell: u64,
    /// `human` or `all`.
    pub origin: String,
    /// The label window.
    pub label_window: SimulationMetaWindow,
    /// The check window.
    pub check_window: SimulationMetaWindow,
    /// The labelled entries, in the order the marks were supplied.
    pub rows: Vec<SimulationMetaRow>,
    /// Marks that could not be mapped to a bar or a path.
    pub unmatched: u64,
    /// The context cells, ordered by side, stack, and bucket.
    pub cells: Vec<SimulationMetaCell>,
    /// The best cell with at least the minimum sample.
    pub candidate: Option<SimulationMetaCell>,
    /// The check, present only when a candidate cell exists.
    pub check: Option<SimulationMetaCheck>,
    /// The boundary statement.
    pub claim: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_loop_stages_serialize_in_snake_case() {
        for (status, text) in [
            (SimulationStatus::Draft, "\"draft\""),
            (SimulationStatus::Marking, "\"marking\""),
            (SimulationStatus::Reviewed, "\"reviewed\""),
            (SimulationStatus::Checked, "\"checked\""),
            (SimulationStatus::Decided, "\"decided\""),
        ] {
            assert_eq!(serde_json::to_string(&status).expect("encode"), text);
        }
    }

    #[test]
    fn the_eight_mark_classes_are_reachable() {
        let mut seen = std::collections::BTreeSet::new();
        for action in [MarkAction::Entry, MarkAction::Exit] {
            for quality in [MarkQuality::Good, MarkQuality::Bad, MarkQuality::Neutral] {
                for side in [Side::Long, Side::Short] {
                    let key = format!("{action:?}/{quality:?}/{side:?}");
                    assert!(seen.insert(key));
                }
            }
        }
        assert_eq!(seen.len(), 12);
    }

    #[test]
    fn a_mark_round_trips() {
        let mark = Mark {
            mark_id: "m1".to_owned(),
            chart: "w1".to_owned(),
            bar: 120,
            marked_time_utc: "2026-11-12T10:00:00Z".to_owned(),
            action: MarkAction::Entry,
            quality: MarkQuality::Good,
            side: Side::Long,
            origin: MarkOrigin::Human,
            note: "higher low into the level".to_owned(),
        };
        let text = serde_json::to_string(&mark).expect("encode");
        let back: Mark = serde_json::from_str(&text).expect("decode");
        assert_eq!(back, mark);
    }

    #[test]
    fn a_create_request_rejects_an_unknown_field() {
        let text = format!(
            "{{\"premise\":\"p\",\"bundle\":\"sha256:{}\",\"seed\":1,\"criteria\":\"c\",\"horizon\":5}}",
            "c".repeat(64)
        );
        assert!(serde_json::from_str::<CreateSimulationRequest>(&text).is_err());
    }

    #[test]
    fn the_browser_create_body_decodes_through_the_api_type() {
        let text = include_str!("../../../tests/fixtures/client-parity/simulation-create.json");
        let request: CreateSimulationRequest =
            serde_json::from_str(text).expect("the browser body decodes");
        assert_eq!(request.premise, "higher lows into a confirmed level");
        assert_eq!(request.inputs, "EMA stack and RSI zone");
        assert_eq!(request.seed, 7);
    }

    #[test]
    fn an_absent_inputs_field_is_unspecified() {
        let text = format!(
            "{{\"premise\":\"p\",\"bundle\":\"sha256:{}\",\"seed\":1,\"criteria\":\"c\"}}",
            "c".repeat(64)
        );
        let request: CreateSimulationRequest =
            serde_json::from_str(&text).expect("the shell body decodes");
        assert_eq!(request.inputs, "");
    }

    #[test]
    fn an_empty_inputs_field_is_omitted_from_the_wire_body() {
        let request = CreateSimulationRequest {
            premise: "p".to_owned(),
            bundle: Digest::sha256(b"bundle"),
            inputs: String::new(),
            seed: 1,
            criteria: "c".to_owned(),
        };
        let text = serde_json::to_string(&request).expect("encode");
        assert!(!text.contains("\"inputs\""));
    }

    #[test]
    fn a_bundle_key_is_the_content_address() {
        let digest = Digest::sha256(b"bundle");
        assert_eq!(
            bundle_key(&digest),
            format!("simulation/bundles/{}.json", digest.as_hex())
        );
    }

    #[test]
    fn a_summary_carries_the_bundle_and_marked_windows() {
        let summary = SimulationSummary {
            sim_id: SimulationId("sim_1".to_owned()),
            premise: "p".to_owned(),
            status: SimulationStatus::Marking,
            windows: 4,
            marks: 3,
            bundle: Digest::sha256(b"bundle"),
            marked_windows: 2,
            archived_at: None,
        };
        let text = serde_json::to_string(&summary).expect("encode");
        let back: SimulationSummary = serde_json::from_str(&text).expect("decode");
        assert_eq!(back, summary);
        assert!(text.contains("\"marked_windows\":2"));
    }

    #[test]
    fn a_summary_without_a_bundle_is_refused() {
        let text = "{\"sim_id\":\"sim\",\"premise\":\"p\",\"status\":\"draft\",\"windows\":0,\"marks\":0,\"marked_windows\":0}";
        assert!(serde_json::from_str::<SimulationSummary>(text).is_err());
    }

    #[test]
    fn an_exit_lab_round_trips_with_a_null_captured_share() {
        let lab = ExitLab {
            sim_id: SimulationId("sim_1".to_owned()),
            horizon_bars: 60,
            cost_bps: 6.0,
            label_window: ExitLabWindow {
                from: "2024-01-01T00:00:00Z".to_owned(),
                to: "2024-01-02T00:00:00Z".to_owned(),
            },
            check_window: ExitLabWindow {
                from: "2024-01-03T00:00:00Z".to_owned(),
                to: "2024-01-04T00:00:00Z".to_owned(),
            },
            label_entries: 2,
            check_entries: 3,
            label_table: vec![ExitLabRow {
                set: "label".to_owned(),
                side: "long".to_owned(),
                rule: "fixed_2r".to_owned(),
                n: 2,
                mean_return: 0.0123,
                hit_rate: 0.5,
                mean_captured: Some(0.4),
            }],
            check_table: vec![ExitLabRow {
                set: "check".to_owned(),
                side: "short".to_owned(),
                rule: "time".to_owned(),
                n: 3,
                mean_return: -0.004,
                hit_rate: 1.0 / 3.0,
                mean_captured: None,
            }],
            claim: "descriptive exit comparison; no edge claim".to_owned(),
        };
        let text = serde_json::to_string(&lab).expect("encode");
        assert!(text.contains("\"mean_captured\":null"));
        let back: ExitLab = serde_json::from_str(&text).expect("decode");
        assert_eq!(back, lab);
    }
}
