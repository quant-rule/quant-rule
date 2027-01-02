//! Evaluation-only probability and statistical diagnostics.
//!
//! This module is deliberately outside the model and strategy path. Its
//! outputs describe, evaluate, or validate a research sample; they are never
//! published as model readings or read by a strategy. Every resampling or
//! ordering decision accepts an explicit seed or is deterministic.

use serde::{Deserialize, Serialize};

use crate::rng::Pcg32;

/// A distribution summary for evaluation reports.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DistributionSummary {
    /// Number of finite observations.
    pub count: usize,
    /// Arithmetic mean.
    pub mean: f64,
    /// Population variance (denominator `n`).
    pub variance: f64,
    /// Minimum observation.
    pub min: f64,
    /// Five-percent quantile (linear interpolation).
    pub p05: f64,
    /// Median.
    pub p50: f64,
    /// Ninety-five-percent quantile (linear interpolation).
    pub p95: f64,
    /// Maximum observation.
    pub max: f64,
    /// Fraction of observations equal to zero.
    pub zero_fraction: f64,
    /// Interquartile range (p75 minus p25).
    pub iqr: f64,
    /// Median absolute deviation from the median.
    pub mad: f64,
    /// Mean after trimming ten percent from each tail.
    pub trimmed_mean_10: f64,
    /// Fraction outside the Tukey `1.5 * IQR` fences.
    pub outlier_fraction: f64,
}

/// Zero-inflation diagnostics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ZeroInflationSummary {
    /// Observations in the sample.
    pub count: usize,
    /// Fraction exactly zero.
    pub zero_fraction: f64,
    /// Observations strictly above zero.
    pub positive_count: usize,
    /// Mean of positive observations, when any exist.
    pub positive_mean: Option<f64>,
}

/// Sign-mixture diagnostics for a sample that may mix negative, zero and positive values.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MixtureSummary {
    /// Observations in the sample.
    pub count: usize,
    /// Number of negative observations.
    pub negative_count: usize,
    /// Number of zero observations.
    pub zero_count: usize,
    /// Number of positive observations.
    pub positive_count: usize,
    /// Mean of negative observations, when any exist.
    pub negative_mean: Option<f64>,
    /// Mean of positive observations, when any exist.
    pub positive_mean: Option<f64>,
}

/// Allowed confidence levels for the fixed normal critical-value table.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfidenceLevel {
    /// Ninety percent.
    Ninety,
    /// Ninety-five percent.
    NinetyFive,
    /// Ninety-nine percent.
    NinetyNine,
}

impl ConfidenceLevel {
    fn z(self) -> f64 {
        match self {
            Self::Ninety => 1.644_853_626_951,
            Self::NinetyFive => 1.959_963_984_540,
            Self::NinetyNine => 2.575_829_303_549,
        }
    }
}

/// Summary of a set of non-negative intervals.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IntervalSummary {
    /// Number of intervals.
    pub count: usize,
    /// Mean interval length.
    pub mean: f64,
    /// Median interval length.
    pub median: f64,
    /// Ninety-fifth percentile.
    pub p95: f64,
    /// Fraction strictly above twice the mean.
    pub above_twice_mean_fraction: f64,
}

/// Summary of counts in fixed intervals.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CompoundCountSummary {
    /// Number of intervals.
    pub count: usize,
    /// Mean count.
    pub mean: f64,
    /// Population variance of counts.
    pub variance: f64,
    /// Minimum count.
    pub min: u64,
    /// Maximum count.
    pub max: u64,
}

/// Poisson dispersion result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DispersionCheck {
    /// Variance divided by mean.
    pub index: f64,
    /// Whether the index exceeds one.
    pub overdispersed: bool,
}

/// Empirical Markov sample diagnostics.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MarkovDiagnostics {
    /// Empirical transition matrix and occupancy.
    pub transition: TransitionDiagnostics,
    /// Mean run length spent in each state.
    pub holding_times: Vec<Option<f64>>,
    /// Conditional probability of jumping to another state, diagonal zero.
    pub jump_probabilities: Vec<Vec<f64>>,
    /// Stationary distribution of the empirical chain.
    pub stationary: Vec<f64>,
}

/// Why an evaluation diagnostic could not be computed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DiagnosticError {
    /// The input sample was empty.
    Empty,
    /// A value was NaN or infinite.
    NotFinite,
    /// A count sample was empty or had zero mean for a dispersion ratio.
    ZeroMean,
    /// A probability was outside `[0, 1]`.
    InvalidProbability,
    /// A state label was outside the declared state count.
    InvalidState,
    /// A statistical protocol field was empty or invalid.
    InvalidProtocol(&'static str),
    /// The sequence was too short to form a transition.
    SequenceTooShort,
    /// A confidence value was outside the allowed set.
    InvalidConfidence,
    /// A resample count was zero or otherwise invalid.
    InvalidResamples,
    /// A threshold or interval value was not finite or was negative.
    InvalidValue,
    /// Too few observations to form the requested interval.
    SampleTooShort,
    /// The empirical transition chain has no unique stationary distribution.
    SingularChain,
}

impl std::fmt::Display for DiagnosticError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => formatter.write_str("the sample is empty"),
            Self::NotFinite => formatter.write_str("the sample contains a non-finite value"),
            Self::ZeroMean => {
                formatter.write_str("the sample mean is zero; dispersion is undefined")
            }
            Self::InvalidProbability => formatter.write_str("a p-value must lie in [0, 1]"),
            Self::InvalidState => {
                formatter.write_str("a state is outside the declared state count")
            }
            Self::InvalidProtocol(field) => {
                write!(formatter, "the statistical protocol has invalid {field}")
            }
            Self::SequenceTooShort => {
                formatter.write_str("two observations are needed for a transition")
            }
            Self::InvalidConfidence => formatter.write_str("confidence is not in the allowed set"),
            Self::InvalidResamples => formatter.write_str("resample count must be positive"),
            Self::InvalidValue => formatter.write_str("a diagnostic value is invalid"),
            Self::SampleTooShort => {
                formatter.write_str("at least two finite observations are required")
            }
            Self::SingularChain => {
                formatter.write_str("the empirical chain has no unique stationary distribution")
            }
        }
    }
}

impl std::error::Error for DiagnosticError {}

/// Multiple-testing correction families for evaluation protocols.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CorrectionMethod {
    /// No correction (only valid for a single pre-registered primary test).
    None,
    /// Bonferroni: multiply each p-value by the number of tests, clamp to one.
    Bonferroni,
    /// Holm-Bonferroni step-down correction.
    HolmBonferroni,
}

/// Pre-registration statistical fields required before a campaign is judged.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatisticalProtocol {
    /// Evaluation family name.
    pub test_family: String,
    /// Primary evaluation metric name.
    pub primary_metric: String,
    /// All metrics declared before the run; must include the primary metric.
    pub metrics: Vec<String>,
    /// Multiple-testing correction declared before the run.
    pub correction: CorrectionMethod,
    /// Number of tests in the declared family.
    pub declared_family_size: usize,
    /// Explicit deterministic seed for resampling/evaluation.
    pub seed: Option<u64>,
    /// Minimum observations/trades required by the protocol.
    pub minimum_sample: usize,
    /// Power/precision rationale, required when no minimum sample is stated.
    pub power_rationale: Option<String>,
    /// Pre-declared stopping or decision rule.
    pub stopping_rule: String,
}

impl StatisticalProtocol {
    /// Validate that the protocol declares every field needed for evaluation.
    ///
    /// # Errors
    ///
    /// Returns [`DiagnosticError::InvalidProtocol`] when a required field is
    /// missing, empty, inconsistent, or ambiguous.
    pub fn validate(&self) -> Result<(), DiagnosticError> {
        if self.test_family.trim().is_empty() {
            return Err(DiagnosticError::InvalidProtocol("test_family"));
        }
        if self.primary_metric.trim().is_empty() {
            return Err(DiagnosticError::InvalidProtocol("primary_metric"));
        }
        if self.metrics.is_empty()
            || self.metrics.iter().any(|metric| metric.trim().is_empty())
            || !self.metrics.contains(&self.primary_metric)
        {
            return Err(DiagnosticError::InvalidProtocol("metrics"));
        }
        let unique: std::collections::BTreeSet<&str> =
            self.metrics.iter().map(String::as_str).collect();
        if unique.len() != self.metrics.len() {
            return Err(DiagnosticError::InvalidProtocol("metrics"));
        }
        if self.declared_family_size == 0 {
            return Err(DiagnosticError::InvalidProtocol("declared_family_size"));
        }
        if self.declared_family_size > 1 && self.correction == CorrectionMethod::None {
            return Err(DiagnosticError::InvalidProtocol("correction"));
        }
        if self.seed.is_none() {
            return Err(DiagnosticError::InvalidProtocol("seed"));
        }
        let rationale_ok = self
            .power_rationale
            .as_deref()
            .is_some_and(|value| !value.trim().is_empty());
        if self.minimum_sample == 0 && !rationale_ok {
            return Err(DiagnosticError::InvalidProtocol("minimum_sample"));
        }
        if self.stopping_rule.trim().is_empty() {
            return Err(DiagnosticError::InvalidProtocol("stopping_rule"));
        }
        Ok(())
    }
}

fn require_finite(values: &[f64]) -> Result<(), DiagnosticError> {
    if values.is_empty() {
        return Err(DiagnosticError::Empty);
    }
    if values.iter().any(|value| !value.is_finite()) {
        return Err(DiagnosticError::NotFinite);
    }
    Ok(())
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// Summarize a finite sample with deterministic quantiles and dispersion.
///
/// # Errors
///
/// Returns [`DiagnosticError::Empty`] for an empty sample and
/// [`DiagnosticError::NotFinite`] when any value is NaN or infinite.
pub fn summarize(values: &[f64]) -> Result<DistributionSummary, DiagnosticError> {
    require_finite(values)?;
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let count = sorted.len();
    let average = mean(&sorted);
    let variance = sorted
        .iter()
        .map(|value| (value - average).powi(2))
        .sum::<f64>()
        / count as f64;
    let zero_fraction = sorted.iter().filter(|value| **value == 0.0).count() as f64 / count as f64;
    let q1 = quantile(&sorted, 0.25);
    let median = quantile(&sorted, 0.50);
    let q3 = quantile(&sorted, 0.75);
    let iqr = q3 - q1;
    let mut deviations: Vec<f64> = sorted.iter().map(|value| (value - median).abs()).collect();
    deviations.sort_by(f64::total_cmp);
    let mad = quantile(&deviations, 0.50);
    let trim = ((count as f64) * 0.10).floor() as usize;
    let trimmed_mean_10 = if count.saturating_sub(2 * trim) == 0 {
        average
    } else {
        mean(&sorted[trim..count - trim])
    };
    let lower_fence = q1 - 1.5 * iqr;
    let upper_fence = q3 + 1.5 * iqr;
    let outlier_fraction = sorted
        .iter()
        .filter(|value| **value < lower_fence || **value > upper_fence)
        .count() as f64
        / count as f64;
    Ok(DistributionSummary {
        count,
        mean: average,
        variance,
        min: sorted[0],
        p05: quantile(&sorted, 0.05),
        p50: median,
        p95: quantile(&sorted, 0.95),
        max: sorted[count - 1],
        zero_fraction,
        iqr,
        mad,
        trimmed_mean_10,
        outlier_fraction,
    })
}

fn quantile(sorted: &[f64], probability: f64) -> f64 {
    if sorted.len() == 1 {
        return sorted[0];
    }
    let position = probability * (sorted.len() - 1) as f64;
    let lower = position.floor() as usize;
    let upper = position.ceil() as usize;
    if lower == upper {
        sorted[lower]
    } else {
        let weight = position - lower as f64;
        sorted[lower] + (sorted[upper] - sorted[lower]) * weight
    }
}

/// Empirical CDF value `P(X <= threshold)` for a finite sample.
///
/// # Errors
///
/// Returns the sample and threshold validation errors.
pub fn empirical_cdf(values: &[f64], threshold: f64) -> Result<f64, DiagnosticError> {
    require_finite(values)?;
    if !threshold.is_finite() {
        return Err(DiagnosticError::NotFinite);
    }
    let below = values.iter().filter(|value| **value <= threshold).count();
    Ok(below as f64 / values.len() as f64)
}

/// Empirical survival `P(X > threshold)` for a finite sample.
///
/// # Errors
///
/// Returns the sample and threshold validation errors.
pub fn empirical_survival(values: &[f64], threshold: f64) -> Result<f64, DiagnosticError> {
    let cdf = empirical_cdf(values, threshold)?;
    Ok(1.0 - cdf)
}

/// Zero-inflation and positive-mean diagnostics.
///
/// # Errors
///
/// Returns the sample validation errors.
pub fn zero_inflation_summary(values: &[f64]) -> Result<ZeroInflationSummary, DiagnosticError> {
    require_finite(values)?;
    let count = values.len();
    let zero_count = values.iter().filter(|value| **value == 0.0).count();
    let positives: Vec<f64> = values
        .iter()
        .copied()
        .filter(|value| *value > 0.0)
        .collect();
    Ok(ZeroInflationSummary {
        count,
        zero_fraction: zero_count as f64 / count as f64,
        positive_count: positives.len(),
        positive_mean: if positives.is_empty() {
            None
        } else {
            Some(mean(&positives))
        },
    })
}

/// Negative/zero/positive mixture diagnostics.
///
/// # Errors
///
/// Returns the sample validation errors.
pub fn mixture_summary(values: &[f64]) -> Result<MixtureSummary, DiagnosticError> {
    require_finite(values)?;
    let negatives: Vec<f64> = values
        .iter()
        .copied()
        .filter(|value| *value < 0.0)
        .collect();
    let zeros = values.iter().filter(|value| **value == 0.0).count();
    let positives: Vec<f64> = values
        .iter()
        .copied()
        .filter(|value| *value > 0.0)
        .collect();
    Ok(MixtureSummary {
        count: values.len(),
        negative_count: negatives.len(),
        zero_count: zeros,
        positive_count: positives.len(),
        negative_mean: if negatives.is_empty() {
            None
        } else {
            Some(mean(&negatives))
        },
        positive_mean: if positives.is_empty() {
            None
        } else {
            Some(mean(&positives))
        },
    })
}

/// Deterministic bootstrap confidence interval for a mean with an explicit seed.
///
/// # Errors
///
/// Returns validation errors for empty/non-finite samples, invalid confidence,
/// or zero resamples.
pub fn bootstrap_mean_interval(
    values: &[f64],
    seed: u64,
    confidence: f64,
    resamples: usize,
) -> Result<(f64, f64), DiagnosticError> {
    require_finite(values)?;
    if !confidence.is_finite() || !(0.0..1.0).contains(&confidence) {
        return Err(DiagnosticError::InvalidConfidence);
    }
    if resamples == 0 {
        return Err(DiagnosticError::InvalidResamples);
    }
    // Canonicalize the input order so the same sample and seed produce the
    // same interval regardless of how the caller collected or sorted it.
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let mut generator = Pcg32::new(seed);
    let mut means = Vec::with_capacity(resamples);
    for _ in 0..resamples {
        let mut sum = 0.0_f64;
        for _ in 0..sorted.len() {
            sum += sorted[generator.below(sorted.len())];
        }
        means.push(sum / sorted.len() as f64);
    }
    means.sort_by(f64::total_cmp);
    if means.len() == 1 {
        return Ok((means[0], means[0]));
    }
    let tail = ((1.0 - confidence) / 2.0 * resamples as f64) as usize;
    let lower = quantile(&means, tail as f64 / (resamples - 1) as f64);
    let upper = quantile(
        &means,
        ((resamples - 1 - tail) as f64) / (resamples - 1) as f64,
    );
    Ok((lower, upper))
}

fn sample_interval(values: &[f64], critical: f64) -> Result<(f64, f64), DiagnosticError> {
    require_finite(values)?;
    if values.len() < 2 {
        return Err(DiagnosticError::SampleTooShort);
    }
    let sample_mean = mean(values);
    let variance = values
        .iter()
        .map(|value| (value - sample_mean).powi(2))
        .sum::<f64>()
        / (values.len() - 1) as f64;
    let standard_error = (variance / values.len() as f64).sqrt();
    Ok((
        sample_mean - critical * standard_error,
        sample_mean + critical * standard_error,
    ))
}

/// Normal/CLT confidence interval for the mean using fixed critical values.
///
/// # Errors
///
/// Returns validation errors for empty/non-finite samples or fewer than two
/// observations.
pub fn clt_mean_interval(
    values: &[f64],
    confidence: ConfidenceLevel,
) -> Result<(f64, f64), DiagnosticError> {
    sample_interval(values, confidence.z())
}

/// Student-t 95% confidence interval for the mean using a fixed table.
///
/// The table is exact through `df = 30`. For `df > 30` it deliberately uses
/// the `df = 30` critical value `2.042` as a conservative bound (wider than
/// the exact critical value, never narrower), so the interval does not
/// under-cover relative to the 95% Student-t interval. For very large samples
/// callers who want the narrower normal approximation can use
/// [`clt_mean_interval`] and record that choice.
///
/// # Errors
///
/// Returns validation errors for empty/non-finite samples or fewer than two
/// observations.
pub fn student_t_interval_95(values: &[f64]) -> Result<(f64, f64), DiagnosticError> {
    require_finite(values)?;
    if values.len() < 2 {
        return Err(DiagnosticError::SampleTooShort);
    }
    let df = values.len() - 1;
    let critical = match df {
        1 => 12.706,
        2 => 4.303,
        3 => 3.182,
        4 => 2.776,
        5 => 2.571,
        6 => 2.447,
        7 => 2.365,
        8 => 2.306,
        9 => 2.262,
        10 => 2.228,
        11 => 2.201,
        12 => 2.179,
        13 => 2.160,
        14 => 2.145,
        15 => 2.131,
        16 => 2.120,
        17 => 2.110,
        18 => 2.101,
        19 => 2.093,
        20 => 2.086,
        21 => 2.080,
        22 => 2.074,
        23 => 2.069,
        24 => 2.064,
        25 => 2.060,
        26 => 2.056,
        27 => 2.052,
        28 => 2.048,
        29 => 2.045,
        30 => 2.042,
        _ => 2.042,
    };
    sample_interval(values, critical)
}

/// Adjust a family of p-values with the declared multiple-testing correction.
///
/// # Errors
///
/// Returns [`DiagnosticError::Empty`] for no p-values and
/// [`DiagnosticError::InvalidProbability`] when a value is outside `[0, 1]`.
pub fn adjust_p_values(
    p_values: &[f64],
    method: CorrectionMethod,
) -> Result<Vec<f64>, DiagnosticError> {
    if p_values.is_empty() {
        return Err(DiagnosticError::Empty);
    }
    if p_values
        .iter()
        .any(|value| !value.is_finite() || !(0.0..=1.0).contains(value))
    {
        return Err(DiagnosticError::InvalidProbability);
    }
    match method {
        CorrectionMethod::None => Ok(p_values.to_vec()),
        CorrectionMethod::Bonferroni => {
            let count = p_values.len() as f64;
            Ok(p_values
                .iter()
                .map(|value| (value * count).min(1.0))
                .collect())
        }
        CorrectionMethod::HolmBonferroni => {
            let mut order: Vec<usize> = (0..p_values.len()).collect();
            order.sort_by(|left, right| {
                p_values[*left]
                    .total_cmp(&p_values[*right])
                    .then_with(|| left.cmp(right))
            });
            let mut adjusted = vec![1.0_f64; p_values.len()];
            let count = p_values.len() as f64;
            let mut running = 0.0_f64;
            for (rank, index) in order.into_iter().enumerate() {
                let candidate = (p_values[index] * (count - rank as f64)).min(1.0);
                running = running.max(candidate).min(1.0);
                adjusted[index] = running;
            }
            Ok(adjusted)
        }
    }
}

/// Empirical transition probabilities and state counts for a discrete process.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TransitionDiagnostics {
    /// Number of states declared by the caller.
    pub state_count: usize,
    /// Number of observed transitions out of each state.
    pub occupancy: Vec<usize>,
    /// Row-stochastic transition probabilities; an unvisited state row is zero.
    pub probabilities: Vec<Vec<f64>>,
}

/// Build empirical transition probabilities from a state sequence.
///
/// # Errors
///
/// Returns [`DiagnosticError::SequenceTooShort`] for fewer than two states and
/// [`DiagnosticError::InvalidState`] when a label is outside `0..state_count`.
pub fn transition_diagnostics(
    sequence: &[usize],
    state_count: usize,
) -> Result<TransitionDiagnostics, DiagnosticError> {
    if sequence.len() < 2 {
        return Err(DiagnosticError::SequenceTooShort);
    }
    if state_count == 0 || sequence.iter().any(|state| *state >= state_count) {
        return Err(DiagnosticError::InvalidState);
    }
    let mut occupancy = vec![0_usize; state_count];
    let mut counts = vec![vec![0_usize; state_count]; state_count];
    for window in sequence.windows(2) {
        let from = window[0];
        let to = window[1];
        occupancy[from] += 1;
        counts[from][to] += 1;
    }
    let mut probabilities = vec![vec![0.0_f64; state_count]; state_count];
    for from in 0..state_count {
        if occupancy[from] == 0 {
            continue;
        }
        for to in 0..state_count {
            probabilities[from][to] = counts[from][to] as f64 / occupancy[from] as f64;
        }
    }
    Ok(TransitionDiagnostics {
        state_count,
        occupancy,
        probabilities,
    })
}

/// Evaluate count overdispersion as variance divided by mean.
///
/// # Errors
///
/// Returns [`DiagnosticError::Empty`] for no counts and
/// [`DiagnosticError::ZeroMean`] when the mean is zero.
pub fn overdispersion_index(counts: &[u64]) -> Result<f64, DiagnosticError> {
    if counts.is_empty() {
        return Err(DiagnosticError::Empty);
    }
    let count = counts.len() as f64;
    let mean = counts.iter().map(|value| *value as f64).sum::<f64>() / count;
    if mean == 0.0 {
        return Err(DiagnosticError::ZeroMean);
    }
    let variance = counts
        .iter()
        .map(|value| {
            let delta = *value as f64 - mean;
            delta * delta
        })
        .sum::<f64>()
        / count;
    Ok(variance / mean)
}

/// Poisson dispersion check with an explicit overdispersion flag.
///
/// # Errors
///
/// Returns the same errors as [`overdispersion_index`].
pub fn poisson_dispersion_check(counts: &[u64]) -> Result<DispersionCheck, DiagnosticError> {
    let index = overdispersion_index(counts)?;
    Ok(DispersionCheck {
        index,
        overdispersed: index > 1.0,
    })
}

/// Summarize non-negative intervals (for example inter-arrival gaps).
///
/// # Errors
///
/// Returns validation errors for empty/non-finite/negative values.
pub fn interval_summary(intervals: &[f64]) -> Result<IntervalSummary, DiagnosticError> {
    require_finite(intervals)?;
    if intervals.iter().any(|value| *value < 0.0) {
        return Err(DiagnosticError::InvalidValue);
    }
    let mut sorted = intervals.to_vec();
    sorted.sort_by(f64::total_cmp);
    let average = mean(&sorted);
    let above = sorted
        .iter()
        .filter(|value| **value > 2.0 * average)
        .count() as f64
        / sorted.len() as f64;
    Ok(IntervalSummary {
        count: sorted.len(),
        mean: average,
        median: quantile(&sorted, 0.50),
        p95: quantile(&sorted, 0.95),
        above_twice_mean_fraction: above,
    })
}

/// Summarize counts observed in fixed intervals (compound-count behavior).
///
/// # Errors
///
/// Returns [`DiagnosticError::Empty`] for an empty count sample.
pub fn compound_count_summary(counts: &[u64]) -> Result<CompoundCountSummary, DiagnosticError> {
    if counts.is_empty() {
        return Err(DiagnosticError::Empty);
    }
    let count = counts.len();
    let average = counts.iter().map(|value| *value as f64).sum::<f64>() / count as f64;
    let variance = counts
        .iter()
        .map(|value| {
            let delta = *value as f64 - average;
            delta * delta
        })
        .sum::<f64>()
        / count as f64;
    Ok(CompoundCountSummary {
        count,
        mean: average,
        variance,
        min: *counts.iter().min().unwrap_or(&0),
        max: *counts.iter().max().unwrap_or(&0),
    })
}

fn solve_linear(mut matrix: Vec<Vec<f64>>, mut rhs: Vec<f64>) -> Option<Vec<f64>> {
    let n = rhs.len();
    for column in 0..n {
        let mut pivot = column;
        for row in column + 1..n {
            if matrix[row][column].abs() > matrix[pivot][column].abs() {
                pivot = row;
            }
        }
        if matrix[pivot][column].abs() < 1e-12 {
            return None;
        }
        matrix.swap(column, pivot);
        rhs.swap(column, pivot);
        let divisor = matrix[column][column];
        for value in &mut matrix[column][column..] {
            *value /= divisor;
        }
        rhs[column] /= divisor;
        for row in 0..n {
            if row == column {
                continue;
            }
            let factor = matrix[row][column];
            if factor == 0.0 {
                continue;
            }
            let pivot_row = matrix[column].clone();
            for (index, value) in matrix[row].iter_mut().enumerate().skip(column) {
                *value -= factor * pivot_row[index];
            }
            rhs[row] -= factor * rhs[column];
        }
    }
    Some(rhs)
}

/// Solve the stationary distribution of a row-stochastic empirical chain.
///
/// # Errors
///
/// Returns validation errors for an invalid chain or a singular linear system.
pub fn stationary_distribution(probabilities: &[Vec<f64>]) -> Result<Vec<f64>, DiagnosticError> {
    let n = probabilities.len();
    if n == 0 || probabilities.iter().any(|row| row.len() != n) {
        return Err(DiagnosticError::InvalidState);
    }
    for row in probabilities {
        if row.iter().any(|value| !value.is_finite() || *value < 0.0)
            || (row.iter().sum::<f64>() - 1.0).abs() > 1e-9
        {
            return Err(DiagnosticError::InvalidProbability);
        }
    }
    if n == 1 {
        return Ok(vec![1.0]);
    }
    let mut matrix = vec![vec![0.0_f64; n]; n];
    for target in 0..n {
        for source in 0..n {
            matrix[target][source] = probabilities[source][target];
            if target == source {
                matrix[target][source] -= 1.0;
            }
        }
    }
    matrix[n - 1] = vec![1.0; n];
    let mut rhs = vec![0.0_f64; n];
    rhs[n - 1] = 1.0;
    let solution = solve_linear(matrix, rhs).ok_or(DiagnosticError::SingularChain)?;
    if solution.iter().any(|value| *value < -1e-9) {
        return Err(DiagnosticError::SingularChain);
    }
    Ok(solution
        .into_iter()
        .map(|value| if value < 0.0 { 0.0 } else { value })
        .collect())
}

/// Empirical Markov chain diagnostics: transition matrix, holding times,
/// jump probabilities, and stationary distribution.
///
/// Every declared state must be visited by the sequence; an unvisited state
/// leaves a non-row-stochastic row and returns [`DiagnosticError::InvalidProbability`]
/// from the stationary solve.
///
/// # Errors
///
/// Returns validation errors for sequence/state/probability/chain inputs.
pub fn markov_diagnostics(
    sequence: &[usize],
    state_count: usize,
) -> Result<MarkovDiagnostics, DiagnosticError> {
    let transition = transition_diagnostics(sequence, state_count)?;
    let mut holding_sums = vec![0.0_f64; state_count];
    let mut holding_counts = vec![0_usize; state_count];
    let mut start = 0_usize;
    for index in 1..=sequence.len() {
        let ended = index == sequence.len() || sequence[index] != sequence[start];
        if ended {
            let state = sequence[start];
            let length = (index - start) as f64;
            holding_sums[state] += length;
            holding_counts[state] += 1;
            start = index;
        }
    }
    let holding_times = (0..state_count)
        .map(|state| {
            (holding_counts[state] > 0).then(|| holding_sums[state] / holding_counts[state] as f64)
        })
        .collect();
    let mut jump_probabilities = vec![vec![0.0_f64; state_count]; state_count];
    for (from, row) in jump_probabilities.iter_mut().enumerate() {
        let off_total: f64 = transition.probabilities[from]
            .iter()
            .enumerate()
            .filter(|(to, _)| *to != from)
            .map(|(_, value)| *value)
            .sum();
        if off_total <= 0.0 {
            continue;
        }
        for (to, value) in row.iter_mut().enumerate() {
            if to != from {
                *value = transition.probabilities[from][to] / off_total;
            }
        }
    }
    let stationary = stationary_distribution(&transition.probabilities)?;
    Ok(MarkovDiagnostics {
        transition,
        holding_times,
        jump_probabilities,
        stationary,
    })
}

#[cfg(test)]
mod tests;
