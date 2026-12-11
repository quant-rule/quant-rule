//! The derived run analysis contract.
//!
//! The analysis is a read model over an immutable run artifact set. It never
//! changes the run digest and never enters the signal path. Every metric row
//! carries a stable id, a section code, a numeric value, a unit code, a source
//! code, a status, an optional reason, and the number of observations behind it.
//! A missing value is `null`; it is never zero.

use serde::{Deserialize, Serialize};

use crate::{Digest, RunId, RunState};

/// The analysis schema.
pub const ANALYSIS_SCHEMA: &str = "quantrule.run-analysis/v1";

/// One metric row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnalysisMetric {
    /// The stable metric id.
    pub id: String,
    /// The section code.
    pub section: String,
    /// The numeric value, or `None` when the metric is unavailable.
    pub value: Option<f64>,
    /// The unit code: fraction, currency, ratio, count, days, bars, bps, or r.
    pub unit: String,
    /// `higher`, `lower`, or `neutral`.
    pub direction: String,
    /// `published`, `derived`, or `linked`.
    pub source: String,
    /// `available`, `unavailable`, or `not_applicable`.
    pub status: String,
    /// The stable reason code when the value is absent.
    pub reason: Option<String>,
    /// The observation count, when the metric has one.
    pub observations: Option<u64>,
}

/// One robustness or process check.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnalysisCheck {
    /// The stable check id.
    pub id: String,
    /// `pass`, `fail`, `recorded`, `not_recorded`, `not_applicable`, or
    /// `covered_by_test_suite`.
    pub status: String,
    /// The stable reason or detail code.
    pub reason: Option<String>,
}

/// The evaluation constants used by one analysis.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnalysisAssumptions {
    /// The risk-free rate used by the risk-adjusted measures.
    pub risk_free_rate: f64,
    /// The confidence level of the bootstrap interval.
    pub confidence: f64,
    /// The number of bootstrap resamples.
    pub bootstrap_resamples: u64,
    /// The number of Monte Carlo trade-order paths.
    pub monte_carlo_paths: u64,
    /// The explicit seed behind every resample.
    pub seed: u64,
    /// The observed return observations per year used for annualization.
    pub periods_per_year: Option<f64>,
    /// The benchmark basis code.
    pub benchmark_basis: String,
    /// The regime rule code.
    pub regime_rule: String,
}

/// The actual analysis period.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalysisPeriod {
    /// The first equity date, RFC 3339 UTC.
    pub from: Option<String>,
    /// The last equity date, RFC 3339 UTC.
    pub to: Option<String>,
    /// The inclusive calendar-day span.
    pub days: u64,
    /// The number of equity points.
    pub observations: u64,
}

/// One yearly return.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnalysisYearReturn {
    /// The UTC year.
    pub year: i32,
    /// The year's return, or `None` when undefined.
    pub return_fraction: Option<f64>,
}

/// One regime row.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AnalysisRegime {
    /// The regime code: bull, bear, sideways, high_volatility, low_volatility.
    pub regime: String,
    /// The number of observed days in the regime.
    pub days: u64,
    /// The strategy return over those days, or `None` when undefined.
    pub return_fraction: Option<f64>,
    /// The number of trades entered on those days.
    pub trades: u64,
    /// The win rate on those trades, or `None`.
    pub win_rate: Option<f64>,
}

/// One source artifact behind the analysis.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AnalysisSource {
    /// The artifact name relative to the run bundle.
    pub name: String,
    /// The artifact SHA-256.
    pub sha256: Digest,
}

/// The complete derived analysis of one run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunAnalysis {
    /// The analysis schema.
    pub schema: String,
    /// The run id.
    pub run_id: RunId,
    /// The run state at read time.
    pub status: RunState,
    /// Whether the analysis carries metrics.
    pub available: bool,
    /// Why the analysis is unavailable, or `None`.
    pub note: Option<String>,
    /// The run's canonical digest, when recorded.
    pub source_digest: Option<Digest>,
    /// The artifacts the analysis read.
    pub sources: Vec<AnalysisSource>,
    /// The actual period.
    pub period: AnalysisPeriod,
    /// The evaluation constants.
    pub assumptions: AnalysisAssumptions,
    /// The metric rows.
    pub metrics: Vec<AnalysisMetric>,
    /// The robustness and process checks.
    pub checks: Vec<AnalysisCheck>,
    /// The monthly returns.
    pub monthly_returns: Vec<crate::MonthlyReturn>,
    /// The yearly returns.
    pub yearly_returns: Vec<AnalysisYearReturn>,
    /// The regime rows.
    pub regimes: Vec<AnalysisRegime>,
}

/// One chart manifest entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RunChartRef {
    /// The stable chart id.
    pub id: String,
    /// The section code.
    pub section: String,
    /// Whether the chart can be drawn.
    pub available: bool,
    /// Why the chart is unavailable.
    pub reason: Option<String>,
}

/// The chart manifest of one run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RunChartManifest {
    /// The run id.
    pub run_id: RunId,
    /// Whether the analysis is available.
    pub available: bool,
    /// Why the analysis is unavailable.
    pub note: Option<String>,
    /// One entry per chart, in contract order.
    pub charts: Vec<RunChartRef>,
}
