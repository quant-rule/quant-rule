//! Evaluation-only probability and statistical diagnostics.
//!
//! This module is deliberately outside the model and strategy path. Its
//! outputs describe, evaluate, or validate a research sample; they are never
//! published as model readings or read by a strategy. Every resampling or
//! ordering decision accepts an explicit seed or is deterministic.

use serde::{Deserialize, Serialize};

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
    /// Primary evaluation metric name.
    pub primary_metric: String,
    /// Multiple-testing correction declared before the run.
    pub correction: CorrectionMethod,
    /// Explicit deterministic seed for resampling/evaluation.
    pub seed: u64,
    /// Minimum observations/trades required by the protocol.
    pub minimum_sample: usize,
    /// Pre-declared stopping or decision rule.
    pub stopping_rule: String,
}

impl StatisticalProtocol {
    /// Validate that the protocol declares every field needed for evaluation.
    ///
    /// # Errors
    ///
    /// Returns [`DiagnosticError::InvalidProtocol`] when a required field is
    /// empty or the minimum sample is zero.
    pub fn validate(&self) -> Result<(), DiagnosticError> {
        if self.primary_metric.trim().is_empty() {
            return Err(DiagnosticError::InvalidProtocol("primary_metric"));
        }
        if self.minimum_sample == 0 {
            return Err(DiagnosticError::InvalidProtocol("minimum_sample"));
        }
        if self.stopping_rule.trim().is_empty() {
            return Err(DiagnosticError::InvalidProtocol("stopping_rule"));
        }
        let _ = self.seed;
        Ok(())
    }
}

/// Summarize a finite sample with deterministic quantiles and dispersion.
///
/// # Errors
///
/// Returns [`DiagnosticError::Empty`] for an empty sample and
/// [`DiagnosticError::NotFinite`] when any value is NaN or infinite.
pub fn summarize(values: &[f64]) -> Result<DistributionSummary, DiagnosticError> {
    if values.is_empty() {
        return Err(DiagnosticError::Empty);
    }
    if values.iter().any(|value| !value.is_finite()) {
        return Err(DiagnosticError::NotFinite);
    }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let count = sorted.len();
    let mean = sorted.iter().sum::<f64>() / count as f64;
    let variance = sorted
        .iter()
        .map(|value| (value - mean).powi(2))
        .sum::<f64>()
        / count as f64;
    let zero_fraction = sorted.iter().filter(|value| **value == 0.0).count() as f64 / count as f64;
    Ok(DistributionSummary {
        count,
        mean,
        variance,
        min: sorted[0],
        p05: quantile(&sorted, 0.05),
        p50: quantile(&sorted, 0.50),
        p95: quantile(&sorted, 0.95),
        max: sorted[count - 1],
        zero_fraction,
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
    /// Number of observed transitions into each state.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distribution_summary_is_deterministic_and_handles_zeros() {
        let values = [0.0, 1.0, 2.0, 3.0, 4.0];
        let first = summarize(&values).expect("summary");
        let mut reversed = values;
        reversed.reverse();
        let second = summarize(&reversed).expect("summary");
        assert_eq!(first, second);
        assert_eq!(first.count, 5);
        assert!((first.mean - 2.0).abs() < 1e-12);
        assert!((first.variance - 2.0).abs() < 1e-12);
        assert!((first.p50 - 2.0).abs() < 1e-12);
        assert!((first.zero_fraction - 0.2).abs() < 1e-12);
    }

    #[test]
    fn empty_or_non_finite_distribution_is_rejected() {
        assert_eq!(summarize(&[]), Err(DiagnosticError::Empty));
        assert_eq!(summarize(&[f64::NAN]), Err(DiagnosticError::NotFinite));
    }

    #[test]
    fn multiple_testing_corrections_are_deterministic() {
        let p = [0.01, 0.04, 0.03];
        assert_eq!(
            adjust_p_values(&p, CorrectionMethod::Bonferroni).expect("bonferroni"),
            vec![0.03, 0.12, 0.09]
        );
        assert_eq!(
            adjust_p_values(&p, CorrectionMethod::HolmBonferroni).expect("holm"),
            vec![0.03, 0.06, 0.06]
        );
        assert_eq!(
            adjust_p_values(&p, CorrectionMethod::None).expect("none"),
            vec![0.01, 0.04, 0.03]
        );
        assert_eq!(
            adjust_p_values(&[1.2], CorrectionMethod::None),
            Err(DiagnosticError::InvalidProbability)
        );
    }

    #[test]
    fn transition_diagnostics_produce_row_stochastic_matrix() {
        let diagnostics = transition_diagnostics(&[0, 1, 0, 1, 1], 2).expect("diagnostics");
        assert_eq!(diagnostics.occupancy[0], 2);
        assert_eq!(diagnostics.occupancy[1], 2);
        assert!((diagnostics.probabilities[0][1] - 1.0).abs() < 1e-12);
        assert!((diagnostics.probabilities[1][0] - 0.5).abs() < 1e-12);
        assert!((diagnostics.probabilities[1][1] - 0.5).abs() < 1e-12);
        assert_eq!(
            transition_diagnostics(&[0], 2),
            Err(DiagnosticError::SequenceTooShort)
        );
        assert_eq!(
            transition_diagnostics(&[0, 2], 2),
            Err(DiagnosticError::InvalidState)
        );
    }

    #[test]
    fn overdispersion_and_protocol_validation_work() {
        assert!((overdispersion_index(&[1, 1, 1]).expect("poisson") - 0.0).abs() < 1e-12);
        assert!(overdispersion_index(&[1, 3]).expect("overdispersed") > 0.0);
        assert_eq!(
            overdispersion_index(&[0, 0]),
            Err(DiagnosticError::ZeroMean)
        );

        let valid = StatisticalProtocol {
            primary_metric: "expectancy_r".to_owned(),
            correction: CorrectionMethod::HolmBonferroni,
            seed: 7,
            minimum_sample: 30,
            stopping_rule: "stop at the pre-registered trade count".to_owned(),
        };
        assert_eq!(valid.validate(), Ok(()));
        let invalid = StatisticalProtocol {
            primary_metric: String::new(),
            ..valid
        };
        assert_eq!(
            invalid.validate(),
            Err(DiagnosticError::InvalidProtocol("primary_metric"))
        );
    }
}
