//! Deterministic arithmetic checks for the control-plane performance model.
//!
//! These tests exercise the analytical model, not production execution, and
//! never feed a model reading or strategy decision.

use quantrule_api::Digest;

fn birth_death_stationary(lambda: f64, mu: f64, capacity: u8) -> Vec<f64> {
    let rho = lambda / mu;
    let mut weights = Vec::with_capacity(usize::from(capacity) + 1);
    let mut weight = 1.0_f64;
    for _ in 0..=capacity {
        weights.push(weight);
        weight *= rho;
    }
    let total: f64 = weights.iter().sum();
    weights.into_iter().map(|value| value / total).collect()
}

fn expected_attempts(p: f64, retries: u8) -> f64 {
    let mut visits = 0.0_f64;
    let mut weight = 1.0_f64;
    for _ in 0..=retries {
        visits += weight;
        weight *= p;
    }
    visits
}

fn solve_linear(matrix: &mut [Vec<f64>], rhs: &mut [f64]) -> Vec<f64> {
    let n = rhs.len();
    for column in 0..n {
        let mut pivot = column;
        for row in column + 1..n {
            if matrix[row][column].abs() > matrix[pivot][column].abs() {
                pivot = row;
            }
        }
        assert!(matrix[pivot][column].abs() > 1e-12, "singular matrix");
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
    rhs.to_vec()
}

fn open_cycle_stationary(lambda: f64, mu_exec: f64, retry: f64, mu_fin: f64) -> [f64; 4] {
    // States Q, W, F, D. Solve W balance, F balance, Q balance and
    // normalisation; the D balance is implied by the others.
    let mut balance = vec![
        vec![lambda, -mu_exec, 0.0, 0.0],
        vec![0.0, (1.0 - retry) * mu_exec, -mu_fin, 0.0],
        vec![lambda, -retry * mu_exec, 0.0, -lambda],
        vec![1.0, 1.0, 1.0, 1.0],
    ];
    let mut rhs = vec![0.0, 0.0, 0.0, 1.0];
    let solution = solve_linear(&mut balance, &mut rhs);
    [solution[0], solution[1], solution[2], solution[3]]
}

#[test]
fn finite_birth_death_balances_and_obeys_little_law() {
    let lambda = 1.0_f64;
    let mu = 2.0_f64;
    let capacity = 3_u8;
    let pi = birth_death_stationary(lambda, mu, capacity);
    assert!((pi.iter().sum::<f64>() - 1.0).abs() < 1e-12);

    for n in 1..pi.len() {
        let left = pi[n - 1] * lambda;
        let right = pi[n] * mu;
        assert!(
            (left - right).abs() < 1e-12,
            "balance at {n}: {left} != {right}"
        );
    }

    let throughput = lambda * (1.0 - pi[usize::from(capacity)]);
    let mean: f64 = pi
        .iter()
        .enumerate()
        .map(|(n, probability)| n as f64 * probability)
        .sum();
    let response = mean / throughput;
    assert!(throughput > 0.0 && throughput < lambda);
    assert!((mean - throughput * response).abs() < 1e-12);
    let utilisation = 1.0 - pi[0];
    assert!(utilisation > 0.0 && utilisation < 1.0);
}

#[test]
fn retry_amplification_and_dead_letter_rates_match_closed_forms() {
    let p = 0.25_f64;
    let retries = 3_u8;
    let visits = expected_attempts(p, retries);
    assert!((visits - 1.328_125).abs() < 1e-12);
    let geometric = (1.0 - p.powi(i32::from(retries) + 1)) / (1.0 - p);
    assert!((visits - geometric).abs() < 1e-12);
    let lambda = 2.0_f64;
    let dead_letter = lambda * p.powi(i32::from(retries) + 1);
    assert!((dead_letter - lambda * 0.003_906_25).abs() < 1e-12);
    assert!(visits > 1.0);
    assert!((expected_attempts(1.0, retries) - 4.0).abs() < 1e-12);
}

#[test]
fn open_cycle_ctmc_balance_matches_independent_reference() {
    let pi = open_cycle_stationary(1.0, 2.0, 0.25, 2.0);
    let expected = [8.0 / 21.0, 4.0 / 21.0, 3.0 / 21.0, 6.0 / 21.0];
    for (actual, reference) in pi.iter().zip(expected) {
        assert!(
            (actual - reference).abs() < 1e-12,
            "stationary {actual} != {reference}"
        );
    }
    assert!((pi.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    let throughput = pi[2] * 2.0;
    assert!((throughput - 6.0 / 21.0).abs() < 1e-12);
    let mean_in_flight = pi[1] + pi[2];
    let response = mean_in_flight / throughput;
    assert!((mean_in_flight - throughput * response).abs() < 1e-12);
    assert!((response - 7.0 / 6.0).abs() < 1e-12);
}

#[test]
fn scaling_workers_improves_throughput_and_response_until_finalization() {
    let baseline = open_cycle_stationary(1.5, 2.0, 0.25, 2.0);
    let scaled = open_cycle_stationary(1.5, 4.0, 0.25, 2.0);
    let quad = open_cycle_stationary(1.5, 8.0, 0.25, 2.0);
    let throughput = |pi: [f64; 4]| pi[2] * 2.0;
    let response = |pi: [f64; 4]| (pi[1] + pi[2]) / throughput(pi);
    assert!(throughput(scaled) > throughput(baseline));
    assert!(response(scaled) < response(baseline));
    assert!(throughput(quad) >= throughput(scaled));
    assert!(response(quad) <= response(scaled));
    assert!(throughput(quad) <= 1.5 + 1e-12);
}

#[test]
fn finite_birth_death_scaling_obeys_conservation_and_monotonicity() {
    let lambda = 1.0_f64;
    let capacity = 4_u8;
    let one = birth_death_stationary(lambda, 1.5, capacity);
    let four = birth_death_stationary(lambda, 6.0, capacity);
    let mean = |pi: &[f64]| {
        pi.iter()
            .enumerate()
            .map(|(n, probability)| n as f64 * probability)
            .sum::<f64>()
    };
    assert!(mean(&four) < mean(&one));
    assert!((one.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    assert!((four.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    let throughput = |pi: &[f64]| lambda * (1.0 - pi[usize::from(capacity)]);
    assert!(throughput(&four) > throughput(&one));
}

#[test]
fn two_state_ctmc_stationary_balance_holds() {
    let rate_01 = 2.0_f64;
    let rate_10 = 3.0_f64;
    let total = rate_01 + rate_10;
    let pi = [rate_10 / total, rate_01 / total];
    let q = [[-rate_01, rate_01], [rate_10, -rate_10]];
    for column in [0_usize, 1] {
        let balance: f64 = q
            .iter()
            .zip(pi.iter())
            .map(|(row, probability)| probability * row[column])
            .sum();
        assert!(balance.abs() < 1e-12, "column {column} balance {balance}");
    }
    assert!((pi.iter().sum::<f64>() - 1.0).abs() < 1e-12);
}

#[test]
fn strongly_lumpable_classes_have_equal_aggregate_outgoing_rates() {
    let rates = [
        [0.0, 1.0, 2.0, 0.0],
        [1.0, 0.0, 2.0, 0.0],
        [3.0, 0.0, 0.0, 1.0],
        [3.0, 0.0, 1.0, 0.0],
    ];
    let classes = [[0_usize, 1], [2, 3]];
    for class in &classes {
        let mut aggregate = Vec::new();
        for state in class {
            let other: f64 = classes[1 - classes
                .iter()
                .position(|c| c.contains(state))
                .expect("class")]
            .iter()
            .map(|target| rates[*state][*target])
            .sum();
            aggregate.push(other);
        }
        assert!(
            aggregate
                .windows(2)
                .all(|pair| (pair[0] - pair[1]).abs() < 1e-12),
            "not strongly lumpable for class {class:?}: {aggregate:?}"
        );
    }
}

#[test]
fn canonical_digest_is_order_and_shard_invariant() {
    let entries = vec![
        ("model/readings.csv".to_owned(), Digest::sha256(b"readings")),
        ("metrics.json".to_owned(), Digest::sha256(b"metrics")),
        ("model/events.ndjson".to_owned(), Digest::sha256(b"events")),
    ];
    let forward = Digest::canonical(&entries);
    let mut reversed = entries.clone();
    reversed.reverse();
    assert_eq!(forward, Digest::canonical(&reversed));
    let mut sharded = Vec::new();
    for entry in &entries {
        sharded.extend(vec![entry.clone()]);
    }
    assert_eq!(forward, Digest::canonical(&sharded));
    let first_shard = entries[..2].to_vec();
    let second_shard = entries[2..].to_vec();
    let mut merged = first_shard;
    merged.extend(second_shard);
    assert_eq!(forward, Digest::canonical(&merged));
}
