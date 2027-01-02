//! Golden fixtures for the evaluation-only diagnostics.
//!
//! Every value is checked against the checked-in reference so a formula
//! regression fails loudly; no value enters model or strategy output.

use quantrule_research::evaluation::{
    bootstrap_mean_interval, compound_count_summary, empirical_cdf, empirical_survival,
    interval_summary, markov_diagnostics, mixture_summary, summarize, zero_inflation_summary,
};
use serde_json::Value;

fn fixture() -> Value {
    serde_json::from_str(include_str!("fixtures/evaluation-golden.json")).expect("golden json")
}

fn close(actual: f64, expected: f64, label: &str) {
    assert!(
        (actual - expected).abs() < 1e-12,
        "{label}: {actual} != {expected}"
    );
}

#[test]
fn distribution_golden_matches_checked_in_values() {
    let value = fixture();
    let sample: Vec<f64> = value["sample"]
        .as_array()
        .expect("sample")
        .iter()
        .map(|item| item.as_f64().expect("number"))
        .collect();
    let summary = summarize(&sample).expect("summary");
    let golden = &value["summary"];
    assert_eq!(
        summary.count,
        golden["count"].as_u64().expect("count") as usize
    );
    close(summary.mean, golden["mean"].as_f64().expect("mean"), "mean");
    close(
        summary.variance,
        golden["variance"].as_f64().expect("variance"),
        "variance",
    );
    close(summary.min, golden["min"].as_f64().expect("min"), "min");
    close(summary.p05, golden["p05"].as_f64().expect("p05"), "p05");
    close(summary.p50, golden["p50"].as_f64().expect("p50"), "p50");
    close(summary.p95, golden["p95"].as_f64().expect("p95"), "p95");
    close(summary.max, golden["max"].as_f64().expect("max"), "max");
    close(
        summary.zero_fraction,
        golden["zero_fraction"].as_f64().expect("zero_fraction"),
        "zero_fraction",
    );
    close(summary.iqr, golden["iqr"].as_f64().expect("iqr"), "iqr");
    close(summary.mad, golden["mad"].as_f64().expect("mad"), "mad");
    close(
        summary.trimmed_mean_10,
        golden["trimmed_mean_10"].as_f64().expect("trimmed"),
        "trimmed_mean_10",
    );
    close(
        summary.outlier_fraction,
        golden["outlier_fraction"].as_f64().expect("outlier"),
        "outlier_fraction",
    );
    close(
        empirical_cdf(&sample, 2.0).expect("cdf"),
        value["cdf_at_two"].as_f64().expect("cdf golden"),
        "cdf",
    );
    close(
        empirical_survival(&sample, 2.0).expect("survival"),
        value["survival_at_two"].as_f64().expect("survival golden"),
        "survival",
    );
    let zeros = zero_inflation_summary(&sample).expect("zero");
    close(
        zeros.positive_mean.expect("positive mean"),
        value["zero_inflation"]["positive_mean"]
            .as_f64()
            .expect("zero golden"),
        "zero inflation",
    );
    let mixture = mixture_summary(&sample).expect("mixture");
    close(
        mixture.negative_mean.expect("negative mean"),
        value["mixture"]["negative_mean"]
            .as_f64()
            .expect("mixture golden"),
        "negative mean",
    );
    let bootstrap = &value["bootstrap"];
    let seed = bootstrap["seed"].as_u64().expect("seed");
    let confidence = bootstrap["confidence"].as_f64().expect("confidence");
    let resamples = bootstrap["resamples"].as_u64().expect("resamples") as usize;
    let (lower, upper) =
        bootstrap_mean_interval(&sample, seed, confidence, resamples).expect("bootstrap");
    close(
        lower,
        bootstrap["lower"].as_f64().expect("lower"),
        "bootstrap lower",
    );
    close(
        upper,
        bootstrap["upper"].as_f64().expect("upper"),
        "bootstrap upper",
    );
    let mut reversed = sample;
    reversed.reverse();
    assert_eq!(
        bootstrap_mean_interval(&reversed, seed, confidence, resamples).expect("reversed"),
        (lower, upper),
        "bootstrap interval changed with input order"
    );
}

#[test]
fn process_golden_matches_checked_in_values() {
    let value = fixture();
    let sequence: Vec<usize> = value["markov_sequence"]
        .as_array()
        .expect("sequence")
        .iter()
        .map(|item| item.as_u64().expect("state") as usize)
        .collect();
    let markov = markov_diagnostics(&sequence, 2).expect("markov");
    for (actual, expected) in markov
        .stationary
        .iter()
        .zip(value["markov_stationary"].as_array().expect("stationary"))
    {
        close(*actual, expected.as_f64().expect("number"), "stationary");
    }
    let intervals = value["interval_sample"]
        .as_array()
        .expect("intervals")
        .iter()
        .map(|item| item.as_f64().expect("number"))
        .collect::<Vec<_>>();
    let summary = interval_summary(&intervals).expect("interval summary");
    close(summary.mean, 4.0, "interval mean");
    close(summary.median, 2.5, "interval median");
    let counts = value["compound_counts"]
        .as_array()
        .expect("counts")
        .iter()
        .map(|item| item.as_u64().expect("count"))
        .collect::<Vec<_>>();
    let compound = compound_count_summary(&counts).expect("compound");
    close(compound.mean, 2.0, "compound mean");
    close(compound.variance, 2.0 / 3.0, "compound variance");
}
