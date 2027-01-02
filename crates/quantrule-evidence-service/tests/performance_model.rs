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

#[test]
fn finite_birth_death_balances_and_obeys_little_law() {
    let lambda = 1.0_f64;
    let mu = 2.0_f64;
    let capacity = 3_u8;
    let pi = birth_death_stationary(lambda, mu, capacity);
    assert!((pi.iter().sum::<f64>() - 1.0).abs() < 1e-12);

    // Global balance for neighbouring states.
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
    // Two classes: {0,1} and {2,3}. Rates within a class may differ; the
    // aggregate outgoing rates to the other class must match for strong
    // lumpability.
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
        // Each shard contributes its own local reference set; the canonical
        // merge sorts the same (path, digest) pairs.
        sharded.extend(vec![entry.clone()]);
    }
    assert_eq!(forward, Digest::canonical(&sharded));
    let first_shard = entries[..2].to_vec();
    let second_shard = entries[2..].to_vec();
    let mut merged = first_shard;
    merged.extend(second_shard);
    assert_eq!(forward, Digest::canonical(&merged));
}
