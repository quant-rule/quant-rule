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
    assert!((first.iqr - 2.0).abs() < 1e-12);
    assert!((first.mad - 1.0).abs() < 1e-12);
    assert!((first.trimmed_mean_10 - 2.0).abs() < 1e-12);
    // For five values the 10% trim removes no observations.
}

#[test]
fn empty_or_non_finite_distribution_is_rejected() {
    assert_eq!(summarize(&[]), Err(DiagnosticError::Empty));
    assert_eq!(summarize(&[f64::NAN]), Err(DiagnosticError::NotFinite));
    assert_eq!(summarize(&[f64::INFINITY]), Err(DiagnosticError::NotFinite));
    assert_eq!(
        empirical_cdf(&[1.0], f64::NAN),
        Err(DiagnosticError::NotFinite)
    );
    assert_eq!(empirical_cdf(&[], 1.0), Err(DiagnosticError::Empty));
}

#[test]
fn heavy_tail_mixture_and_zero_inflation_diagnostics_are_deterministic() {
    let values = [-4.0, -1.0, 0.0, 0.0, 1.0, 2.0, 100.0];
    let summary = summarize(&values).expect("summary");
    assert!(summary.outlier_fraction > 0.0);
    assert!(summary.trimmed_mean_10 <= summary.mean);
    assert!(summary.iqr > 0.0);
    let zeros = zero_inflation_summary(&[0.0, 0.0, 3.0, 5.0]).expect("zero");
    assert!((zeros.zero_fraction - 0.5).abs() < 1e-12);
    assert_eq!(zeros.positive_count, 2);
    assert!((zeros.positive_mean.expect("mean") - 4.0).abs() < 1e-12);
    let mixture = mixture_summary(&values).expect("mixture");
    assert_eq!(mixture.negative_count, 2);
    assert_eq!(mixture.zero_count, 2);
    assert_eq!(mixture.positive_count, 3);
    assert!((mixture.negative_mean.expect("negative") + 2.5).abs() < 1e-12);
    let no_positive = zero_inflation_summary(&[0.0, 0.0]).expect("zeros");
    assert_eq!(no_positive.positive_mean, None);
    let single = summarize(&[7.0]).expect("single");
    assert_eq!(single.count, 1);
    assert_eq!(single.iqr, 0.0);
}

#[test]
fn empirical_cdf_and_survival_cover_threshold_boundaries() {
    let values = [0.0, 1.0, 2.0, 3.0];
    assert!((empirical_cdf(&values, 1.0).expect("cdf") - 0.5).abs() < 1e-12);
    assert!((empirical_survival(&values, 1.0).expect("survival") - 0.5).abs() < 1e-12);
    assert!((empirical_cdf(&values, -1.0).expect("below") - 0.0).abs() < 1e-12);
    assert!((empirical_survival(&values, 3.0).expect("top") - 0.0).abs() < 1e-12);
}

#[test]
fn confidence_intervals_are_seeded_and_have_known_reference_values() {
    let values = [1.0, 2.0, 3.0, 4.0, 5.0];
    let first = bootstrap_mean_interval(&values, 7, 0.95, 200).expect("bootstrap");
    let second = bootstrap_mean_interval(&values, 7, 0.95, 200).expect("bootstrap");
    assert_eq!(first, second);
    let different = bootstrap_mean_interval(&values, 8, 0.95, 200).expect("bootstrap");
    assert_ne!(first, different);
    assert!(first.0 <= 3.0 && first.1 >= 3.0);
    let clt = clt_mean_interval(&values, ConfidenceLevel::NinetyFive).expect("clt");
    let expected = 1.959_963_984_540 * (2.5_f64 / 5.0_f64).sqrt();
    assert!((clt.0 - (3.0 - expected)).abs() < 1e-9);
    assert!((clt.1 - (3.0 + expected)).abs() < 1e-9);
    let t = student_t_interval_95(&values).expect("t");
    let t_expected = 2.776 * (2.5_f64 / 5.0_f64).sqrt();
    assert!((t.0 - (3.0 - t_expected)).abs() < 1e-9);
    assert!((t.1 - (3.0 + t_expected)).abs() < 1e-9);
    assert_eq!(
        clt_mean_interval(&[1.0], ConfidenceLevel::NinetyFive),
        Err(DiagnosticError::SampleTooShort)
    );
    assert_eq!(
        bootstrap_mean_interval(&values, 7, 0.95, 0),
        Err(DiagnosticError::InvalidResamples)
    );
    assert_eq!(
        clt_mean_interval(&values, ConfidenceLevel::NinetyFive)
            .expect("clt")
            .0,
        clt_mean_interval(&values, ConfidenceLevel::NinetyFive)
            .expect("clt")
            .0
    );
}

#[test]
fn bootstrap_interval_is_invariant_to_input_order() {
    let values = [1.0, 2.0, 3.0, 4.0, 5.0];
    let expected = bootstrap_mean_interval(&values, 7, 0.95, 200).expect("bootstrap");
    let mut reversed = values;
    reversed.reverse();
    assert_eq!(
        bootstrap_mean_interval(&reversed, 7, 0.95, 200).expect("reversed"),
        expected
    );
    let permuted = [3.0, 1.0, 5.0, 2.0, 4.0];
    assert_eq!(
        bootstrap_mean_interval(&permuted, 7, 0.95, 200).expect("permuted"),
        expected
    );
}

#[test]
fn student_t_interval_is_conservative_beyond_the_small_df_table() {
    let sample_31: Vec<f64> = (1..=31).map(|value| value as f64).collect();
    let interval_31 = student_t_interval_95(&sample_31).expect("31 observations");
    let variance_31 = 2480.0_f64 / 30.0;
    let standard_error_31 = (variance_31 / 31.0_f64).sqrt();
    let expected_31 = 2.042 * standard_error_31;
    assert!((interval_31.0 - (16.0 - expected_31)).abs() < 1e-9);
    assert!((interval_31.1 - (16.0 + expected_31)).abs() < 1e-9);

    let sample_121: Vec<f64> = (1..=121).map(|value| value as f64).collect();
    let interval_121 = student_t_interval_95(&sample_121).expect("121 observations");
    let variance_121 = 147_620.0_f64 / 120.0;
    let standard_error_121 = (variance_121 / 121.0_f64).sqrt();
    let expected_121 = 2.042 * standard_error_121;
    assert!((interval_121.0 - (61.0 - expected_121)).abs() < 1e-9);
    assert!((interval_121.1 - (61.0 + expected_121)).abs() < 1e-9);
    // The conservative upper critical value is wider than the normal 1.96
    // interval and never narrower than the exact t critical at df=30.
    assert!(expected_121 > 1.96 * standard_error_121);
}

#[test]
fn markov_diagnostics_rejects_an_unvisited_declared_state() {
    assert_eq!(
        markov_diagnostics(&[0, 0, 0], 2),
        Err(DiagnosticError::InvalidProbability)
    );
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
    assert_eq!(
        adjust_p_values(&[], CorrectionMethod::HolmBonferroni),
        Err(DiagnosticError::Empty)
    );
    assert_eq!(
        adjust_p_values(&[f64::NAN], CorrectionMethod::HolmBonferroni),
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
fn process_diagnostics_match_known_synthetic_fixtures() {
    let markov = markov_diagnostics(&[0, 1, 1, 0, 0, 0, 1], 2).expect("markov");
    assert_eq!(markov.transition.occupancy, vec![4, 2]);
    assert!((markov.holding_times[0].expect("hold 0") - 2.0).abs() < 1e-12);
    assert!((markov.holding_times[1].expect("hold 1") - 1.5).abs() < 1e-12);
    assert!((markov.jump_probabilities[0][1] - 1.0).abs() < 1e-12);
    assert!((markov.stationary.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    let dispersion = poisson_dispersion_check(&[1, 1, 1, 1]).expect("poisson");
    assert!((dispersion.index - 0.0).abs() < 1e-12);
    assert!(!dispersion.overdispersed);
    let over = poisson_dispersion_check(&[0, 4]).expect("over");
    assert!(over.overdispersed);
    let intervals = interval_summary(&[1.0, 2.0, 3.0, 10.0]).expect("intervals");
    assert!((intervals.mean - 4.0).abs() < 1e-12);
    assert!(intervals.above_twice_mean_fraction > 0.0);
    let counts = compound_count_summary(&[1, 2, 3]).expect("counts");
    assert!((counts.mean - 2.0).abs() < 1e-12);
    assert!((counts.variance - 2.0 / 3.0).abs() < 1e-12);
    assert_eq!(counts.min, 1);
    assert_eq!(counts.max, 3);
    assert_eq!(
        interval_summary(&[-1.0]),
        Err(DiagnosticError::InvalidValue)
    );
    assert_eq!(compound_count_summary(&[]), Err(DiagnosticError::Empty));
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
        test_family: "model-pricing".to_owned(),
        primary_metric: "expectancy_r".to_owned(),
        metrics: vec!["expectancy_r".to_owned(), "profit_factor".to_owned()],
        correction: CorrectionMethod::HolmBonferroni,
        declared_family_size: 2,
        seed: Some(7),
        minimum_sample: 30,
        power_rationale: None,
        stopping_rule: "stop at the pre-registered trade count".to_owned(),
    };
    assert_eq!(valid.validate(), Ok(()));
    let no_seed = StatisticalProtocol {
        seed: None,
        ..valid.clone()
    };
    assert_eq!(
        no_seed.validate(),
        Err(DiagnosticError::InvalidProtocol("seed"))
    );
    let bad_metric = StatisticalProtocol {
        primary_metric: String::new(),
        ..valid.clone()
    };
    assert_eq!(
        bad_metric.validate(),
        Err(DiagnosticError::InvalidProtocol("primary_metric"))
    );
    let duplicate_metric = StatisticalProtocol {
        metrics: vec!["expectancy_r".to_owned(), "expectancy_r".to_owned()],
        ..valid.clone()
    };
    assert_eq!(
        duplicate_metric.validate(),
        Err(DiagnosticError::InvalidProtocol("metrics"))
    );
    let uncorrected = StatisticalProtocol {
        correction: CorrectionMethod::None,
        ..valid.clone()
    };
    assert_eq!(
        uncorrected.validate(),
        Err(DiagnosticError::InvalidProtocol("correction"))
    );
    let no_sample = StatisticalProtocol {
        minimum_sample: 0,
        power_rationale: None,
        ..valid.clone()
    };
    assert_eq!(
        no_sample.validate(),
        Err(DiagnosticError::InvalidProtocol("minimum_sample"))
    );
    let rationale = StatisticalProtocol {
        minimum_sample: 0,
        power_rationale: Some("power analysis recorded before run".to_owned()),
        ..valid
    };
    assert_eq!(rationale.validate(), Ok(()));
}
