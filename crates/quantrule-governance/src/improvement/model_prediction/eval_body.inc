// Evaluator helpers included by the model-prediction module.

// Included by `model_prediction.rs`; the evaluator helpers.

fn parse_split(value: Option<&str>, end: bool) -> Option<i64> {
    let value = value?;
    let days = crate::improvement::feasibility::parse_date_text(value)?;
    Some(days * 86_400 + if end { 86_399 } else { 0 })
}

pub(super) fn load_state_gate(path: &str) -> Result<StateGate, String> {
    let document = store::read_json(Path::new(path))?;
    if document.get("schema").and_then(Value::as_str) != Some(STATE_SCHEMA) {
        return Err(format!("state gate schema must be {STATE_SCHEMA}"));
    }
    let Some(raw_clauses) = document.get("all").and_then(Value::as_array).filter(|values| !values.is_empty()) else {
        return Err("state gate all must be a non-empty list".to_owned());
    };
    let mut clauses = Vec::new();
    let mut seen = BTreeSet::new();
    for (index, raw) in raw_clauses.iter().enumerate() {
        let Some(raw) = raw.as_object() else {
            return Err(format!("state gate all[{index}] must be an object"));
        };
        for key in raw.keys() {
            if ![
                "column",
                "values",
                "min",
                "max",
                "min_exclusive",
                "max_exclusive",
                "match_prediction",
                "oppose_prediction",
                "match_column",
                "oppose_column",
            ]
            .contains(&key.as_str())
            {
                return Err(format!(
                    "state gate all[{index}] has unknown field {key}"
                ));
            }
        }
        let Some(column) = raw
            .get("column")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|column| !column.is_empty())
        else {
            return Err(format!(
                "state gate all[{index}].column must be a non-empty reading name"
            ));
        };
        if !seen.insert(column.to_owned()) {
            return Err(format!("state gate column {column:?} is repeated"));
        }
        let boolean = |key: &str| -> Result<bool, String> {
            match raw.get(key) {
                None => Ok(false),
                Some(Value::Bool(value)) => Ok(*value),
                Some(_) => Err(format!("state gate all[{index}].{key} must be a boolean")),
            }
        };
        let match_prediction = boolean("match_prediction")?;
        let oppose_prediction = boolean("oppose_prediction")?;
        let string_column = |key: &str| -> Result<Option<String>, String> {
            match raw.get(key) {
                None => Ok(None),
                Some(value) => value
                    .as_str()
                    .map(str::trim)
                    .filter(|text| !text.is_empty())
                    .map(str::to_owned)
                    .map(Some)
                    .ok_or_else(|| {
                        format!("state gate all[{index}].{key} must be a non-empty reading name")
                    }),
            }
        };
        let match_column = string_column("match_column")?;
        let oppose_column = string_column("oppose_column")?;
        let min_present = raw.contains_key("min");
        let max_present = raw.contains_key("max");
        let minimum = match raw.get("min") {
            None => None,
            Some(value) => Some(value.as_f64().ok_or_else(|| {
                format!("state gate all[{index}].min must be a number")
            })?),
        };
        let maximum = match raw.get("max") {
            None => None,
            Some(value) => Some(value.as_f64().ok_or_else(|| {
                format!("state gate all[{index}].max must be a number")
            })?),
        };
        let values: Option<Vec<f64>> = match raw.get("values") {
            Some(values) => {
                let entries = values.as_array().ok_or_else(|| {
                    format!("state gate all[{index}].values must be a non-empty numeric list")
                })?;
                if entries.is_empty() {
                    return Err(format!(
                        "state gate all[{index}].values must be a non-empty numeric list"
                    ));
                }
                let mut parsed = Vec::with_capacity(entries.len());
                for value in entries {
                    let number = value
                        .as_f64()
                        .filter(|number| number.is_finite())
                        .ok_or_else(|| {
                            format!(
                                "state gate all[{index}].values must be a non-empty numeric list"
                            )
                        })?;
                    parsed.push(number);
                }
                Some(parsed)
            }
            None => None,
        };
        if values.is_some() && (min_present || max_present) {
            return Err(format!(
                "state gate all[{index}] must not mix values with min/max"
            ));
        }
        let has_value_condition = values.is_some() || min_present || max_present;
        let modes = usize::from(match_prediction)
            + usize::from(oppose_prediction)
            + usize::from(match_column.is_some())
            + usize::from(oppose_column.is_some())
            + usize::from(has_value_condition);
        if modes != 1 {
            return Err(format!(
                "state gate all[{index}] must choose exactly one of match_prediction, oppose_prediction, match_column, oppose_column, values, or bounds"
            ));
        }
        let min_exclusive = match raw.get("min_exclusive") {
            None => false,
            Some(Value::Bool(value)) => {
                if !min_present {
                    return Err(format!(
                        "state gate all[{index}].min_exclusive requires min"
                    ));
                }
                *value
            }
            Some(_) => {
                return Err(format!(
                    "state gate all[{index}].min_exclusive must be a boolean"
                ));
            }
        };
        let max_exclusive = match raw.get("max_exclusive") {
            None => false,
            Some(Value::Bool(value)) => {
                if !max_present {
                    return Err(format!(
                        "state gate all[{index}].max_exclusive requires max"
                    ));
                }
                *value
            }
            Some(_) => {
                return Err(format!(
                    "state gate all[{index}].max_exclusive must be a boolean"
                ));
            }
        };
        if let (Some(minimum), Some(maximum)) = (minimum, maximum)
            && minimum > maximum
        {
            return Err(format!(
                "state gate all[{index}].min must not exceed max"
            ));
        }
        clauses.push(StateClause {
            column: column.to_owned(),
            values,
            min_value: minimum,
            max_value: maximum,
            min_exclusive,
            max_exclusive,
            match_prediction,
            oppose_prediction,
            match_column,
            oppose_column,
        });
    }
    Ok(StateGate { clauses, raw: document })
}

fn state_clause_matches(
    clause: &StateClause,
    fields: &BTreeMap<String, String>,
    direction: i64,
) -> bool {
    let Some(value) = fields.get(&clause.column).and_then(|value| optional_float(value)) else {
        return false;
    };
    if clause.match_prediction {
        return direction != 0
            && value != 0.0
            && value.signum() == direction as f64;
    }
    if clause.oppose_prediction {
        return direction != 0
            && value != 0.0
            && value.signum() == -(direction as f64);
    }
    if let Some(other) = clause.match_column.as_deref().or(clause.oppose_column.as_deref()) {
        let Some(other) = fields.get(other).and_then(|value| optional_float(value)) else {
            return false;
        };
        let opposed = clause.oppose_column.is_some();
        return value != 0.0
            && other != 0.0
            && if opposed {
                value.signum() == -other.signum()
            } else {
                value.signum() == other.signum()
            };
    }
    let has_condition =
        clause.values.is_some() || clause.min_value.is_some() || clause.max_value.is_some();
    let values_ok = clause.values.as_ref().is_none_or(|values| {
        values
            .iter()
            .any(|candidate| (value - *candidate).abs() < 1e-12)
    });
    let min_ok = clause.min_value.is_none_or(|minimum| {
        if clause.min_exclusive {
            value > minimum
        } else {
            value >= minimum
        }
    });
    let max_ok = clause.max_value.is_none_or(|maximum| {
        if clause.max_exclusive {
            value < maximum
        } else {
            value <= maximum
        }
    });
    has_condition && values_ok && min_ok && max_ok
}

fn state_matches_for(row: &Row, gate: &StateGate, direction: i64) -> bool {
    gate.clauses
        .iter()
        .all(|clause| state_clause_matches(clause, &row.states, direction))
}

fn validate_state_columns(rows: &[Row], gate: &StateGate) -> Result<(), String> {
    let Some(first) = rows.first() else { return Ok(()) };
    let mut missing: Vec<&str> = Vec::new();
    for clause in &gate.clauses {
        if !first.states.contains_key(&clause.column) {
            missing.push(clause.column.as_str());
        }
        for other in [clause.match_column.as_deref(), clause.oppose_column.as_deref()]
            .into_iter()
            .flatten()
        {
            if !first.states.contains_key(other) {
                missing.push(other);
            }
        }
    }
    if missing.is_empty() {
        Ok(())
    } else {
        Err(format!("readings are missing state columns: {missing:?}"))
    }
}

fn read_predictions(path: &Path) -> Result<Vec<Prediction>, String> {
    let (header, rows) = read_csv(path)?;
    let index = |name: &str| header.iter().position(|field| field == name);
    let (Some(tf), Some(bar), Some(prediction)) = (index("timeframe_secs"), index("bar"), index("prediction")) else {
        return Ok(Vec::new());
    };
    let timestamp = index("timestamp");
    let mut values = Vec::new();
    for row in rows {
        let (Some(timeframe), Some(bar), Some(prediction)) = (
            row.get(tf).and_then(|value| value.parse().ok()),
            row.get(bar).and_then(|value| value.parse().ok()),
            row.get(prediction).and_then(|value| value.parse().ok()),
        ) else { continue };
        if ![-1_i64, 0, 1].contains(&prediction) {
            return Err(format!("{}: prediction {prediction} is not -1, 0, or 1", path.display()));
        }
        values.push(Prediction {
            timeframe,
            bar,
            timestamp: timestamp.and_then(|index| row.get(index)).and_then(|value| optional_int(value)),
            prediction,
        });
    }
    values.sort_by_key(|value| value.bar);
    for pair in values.windows(2) {
        if pair[0].bar == pair[1].bar {
            return Err(format!("{}: duplicate prediction bar {}", path.display(), pair[1].bar));
        }
    }
    Ok(values)
}

fn read_readings(path: &Path) -> Result<Vec<Row>, String> {
    let (header, rows) = read_csv(path)?;
    let index = |name: &str| header.iter().position(|field| field == name);
    let (Some(tf), Some(bar), Some(close), Some(high), Some(low)) = (index("timeframe_secs"), index("bar"), index("close"), index("high"), index("low")) else {
        return Ok(Vec::new());
    };
    let Some(timestamp) = index("timestamp") else {
        return Err(format!("{}: readings header is missing required timestamp column", path.display()));
    };
    let atr = index("atr");
    let mut values = Vec::new();
    for row in rows {
        let (Ok(timeframe), Ok(bar), Ok(close), Ok(high), Ok(low)) = (
            row.get(tf).map_or("", String::as_str).parse(),
            row.get(bar).map_or("", String::as_str).parse(),
            row.get(close).map_or("", String::as_str).parse(),
            row.get(high).map_or("", String::as_str).parse(),
            row.get(low).map_or("", String::as_str).parse(),
        ) else { continue };
        let mut states = BTreeMap::new();
        for (index, column) in header.iter().enumerate() {
            if let Some(value) = row.get(index) {
                states.insert(column.clone(), value.clone());
            }
        }
        values.push(Row {
            timeframe, bar,
            timestamp: row.get(timestamp).and_then(|value| optional_int(value)),
            close, high, low,
            atr: atr.and_then(|index| row.get(index)).and_then(|value| optional_float(value)),
            states,
        });
    }
    Ok(values)
}

fn optional_float(value: &str) -> Option<f64> {
    if value.is_empty() { None } else { value.parse().ok().filter(|value: &f64| value.is_finite()) }
}

fn optional_int(value: &str) -> Option<i64> {
    value.parse().ok().or_else(|| value.parse::<f64>().ok().filter(|value| value.is_finite() && value.fract() == 0.0).map(|value| value as i64))
}

fn cost_r(entry: f64, atr: f64, cost_bps: f64) -> f64 {
    cost_bps / 10_000.0 * entry / atr
}

fn outcome_for(rows: &[Row], index: usize, direction: i64, args: &Args) -> Option<Outcome> {
    if args.outcome == "forward" {
        return forward_outcome(rows, index, direction, args.horizon, args.cost_bps);
    }
    barrier_outcome(rows, index, direction, args.horizon, args.target_atr, args.stop_atr, args.cost_bps)
}

fn window_continuous(rows: &[Row], index: usize, end: usize) -> bool {
    let Some(start) = rows.get(index) else { return false; };
    let Some(mut previous) = start.timestamp else { return false; };
    for row in rows.get(index + 1..=end).into_iter().flatten() {
        let Some(timestamp) = row.timestamp else { return false; };
        if timestamp - previous != start.timeframe { return false; }
        previous = timestamp;
    }
    rows.get(end).is_some()
}

fn forward_outcome(rows: &[Row], index: usize, direction: i64, horizon: i64, cost_bps: f64) -> Option<Outcome> {
    if horizon <= 0 { return None; }
    let horizon = usize::try_from(horizon).ok()?;
    let end = index.checked_add(horizon)?;
    if end >= rows.len() || !window_continuous(rows, index, end) { return None; }
    let atr = rows[index].atr?;
    if atr <= 0.0 { return None; }
    let entry = rows[index].close;
    let gross = direction as f64 * (rows[end].close - entry) / atr;
    let net = gross - cost_r(entry, atr, cost_bps);
    Some(Outcome { hit: net > 0.0, exit_index: end })
}

fn barrier_outcome(rows: &[Row], index: usize, direction: i64, horizon: i64, target_atr: f64, stop_atr: f64, cost_bps: f64) -> Option<Outcome> {
    if horizon <= 0 { return None; }
    let horizon = usize::try_from(horizon).ok()?;
    let end = index.checked_add(horizon)?;
    if end >= rows.len() || !window_continuous(rows, index, end) { return None; }
    let atr = rows[index].atr?;
    if atr <= 0.0 { return None; }
    let entry = rows[index].close;
    let target = entry + direction as f64 * target_atr * atr;
    let stop = entry - direction as f64 * stop_atr * atr;
    let cost = cost_r(entry, atr, cost_bps);
    for offset in 1..=horizon {
        let row = &rows[index + offset];
        let hit_stop = if direction > 0 { row.low <= stop } else { row.high >= stop };
        if hit_stop {
            return Some(Outcome { hit: -stop_atr - cost > 0.0, exit_index: index + offset });
        }
        let hit_target = if direction > 0 { row.high >= target } else { row.low <= target };
        if hit_target {
            return Some(Outcome { hit: target_atr - cost > 0.0, exit_index: index + offset });
        }
    }
    let gross = direction as f64 * (rows[index + horizon].close - entry) / atr;
    let net = gross - cost;
    Some(Outcome { hit: net > 0.0, exit_index: index + horizon })
}

fn base_statistics(rows: &[Row], direction: i64, args: &Args, split_start: Option<i64>, split_end: Option<i64>, gate: Option<&StateGate>) -> BaseStats {
    let mut hits = 0;
    let mut valid = 0;
    let mut valid_indices = Vec::new();
    let mut by_year: BTreeMap<i64, (usize, usize)> = BTreeMap::new();
    for (index, row) in rows.iter().enumerate() {
        if gate.is_some_and(|gate| !state_matches_for(row, gate, direction)) { continue; }
        let Some(outcome) = outcome_for(rows, index, direction, args) else { continue; };
        if split_start.is_some() || split_end.is_some() {
            let Some(timestamp) = row.timestamp else { continue; };
            if split_start.is_some_and(|start| timestamp < start)
                || split_end.is_some_and(|end| timestamp > end)
            {
                continue;
            }
            let Some(exit_timestamp) = rows[outcome.exit_index].timestamp else { continue; };
            if split_end.is_some_and(|end| exit_timestamp > end) { continue; }
        }
        valid += 1;
        valid_indices.push(index);
        hits += usize::from(outcome.hit);
        if let Some(year) = row.timestamp.and_then(year_of) {
            let entry = by_year.entry(year).or_insert((0, 0));
            entry.0 += usize::from(outcome.hit);
            entry.1 += 1;
        }
    }
    BaseStats { rate: (valid > 0).then(|| hits as f64 / valid as f64), valid_indices, by_year }
}

fn evaluate_metrics(bundles: &[BundleData], entries: &[Entry], args: &Args, z: f64, state_only: bool) -> Metrics {
    let scoped: Vec<&Entry> = if state_only { entries.iter().filter(|entry| entry.state_ok).collect() } else { entries.iter().collect() };
    let stats = eval::cluster_stats(&scoped.iter().map(|entry| (entry.bundle, entry.bar, entry.outcome.hit)).collect::<Vec<_>>(), args.horizon);
    let hits = scoped.iter().filter(|entry| entry.outcome.hit).count();
    let base = weighted_base(&scoped, state_only);
    let hit_rate = stats.hit_rate;
    let lift = hit_rate.zip(base).map(|(hit, base)| hit - base);
    let (lift_lcb, lcb_method) = if let Some(se) = stats.se {
        (eval::lower(lift, Some(se), z), "cluster")
    } else if stats.n > 0 && base.is_some() {
        let wilson = wilson_lower(hits, stats.n, z);
        (wilson.zip(base).map(|(wilson, base)| wilson - base), "wilson")
    } else {
        (None, "cluster")
    };
    let back_lag = args.back_lag.unwrap_or(args.horizon);
    let mut back_hits = 0;
    let mut back_total = 0;
    for entry in &scoped {
        let bundle = &bundles[entry.bundle];
        let Some(index) = bundle.index_by_bar.get(&(entry.bar - back_lag)).copied() else { continue; };
        if state_only
            && bundle
                .state_gate
                .as_ref()
                .is_some_and(|gate| !state_matches_for(&bundle.rows[index], gate, entry.direction))
        {
            continue;
        }
        if let Some(outcome) = outcome_for(&bundle.rows, index, entry.direction, args) {
            back_total += 1;
            back_hits += usize::from(outcome.hit);
        }
    }
    let back_rate = (back_total > 0).then(|| back_hits as f64 / back_total as f64);
    let random_draws = random_control(bundles, args, state_only);
    let shuffle_draws = shuffle_control(&scoped, args);
    let raw_predictions = bundles.iter().map(|bundle| bundle.raw_predictions).sum();
    Metrics {
        scope: if state_only { "state" } else { "unconditional" },
        n: stats.n,
        predictions: raw_predictions,
        coverage: if raw_predictions > 0 { stats.n as f64 / raw_predictions as f64 } else { 0.0 },
        purged: bundles.iter().map(|bundle| bundle.purged).sum(),
        gaps: bundles.iter().map(|bundle| bundle.gaps).sum(),
        clusters: stats.clusters,
        hits,
        hit_rate,
        base_rate: base,
        lift,
        lift_lcb,
        lcb_method,
        cluster_se: stats.se,
        random_mean: mean_optional(&random_draws),
        random_p95: eval::percentile(&random_draws, 0.95),
        random_p: hit_rate.and_then(|hit| eval::control_p(hit, &random_draws)),
        shuffle_mean: mean_optional(&shuffle_draws),
        shuffle_p95: eval::percentile(&shuffle_draws, 0.95),
        shuffle_p: hit_rate.and_then(|hit| eval::control_p(hit, &shuffle_draws)),
        back_lag_rate: back_rate,
        back_lag_n: back_total,
        back_lag_lift: back_rate.zip(base).map(|(rate, base)| rate - base),
        replication: positive_instruments(bundles, args, state_only),
        instruments: instrument_metrics(bundles, args, state_only),
        folds: fold_metrics(&scoped, args, state_only),
        regime_folds: regime_folds(bundles, &scoped, args, state_only),
    }
}

fn weighted_base(entries: &[&Entry], state_only: bool) -> Option<f64> {
    let values: Vec<f64> = entries.iter().filter_map(|entry| if state_only { entry.state_base_rate } else { entry.base_rate }).collect();
    (!values.is_empty()).then(|| values.iter().sum::<f64>() / values.len() as f64)
}

fn random_control(bundles: &[BundleData], args: &Args, state_only: bool) -> Vec<Option<f64>> {
    if args.random_draws == 0 { return Vec::new(); }
    let mut rng = Random::new(args.seed);
    let mut draws = Vec::new();
    for _ in 0..args.random_draws {
        let mut hits = 0;
        let mut total = 0;
        for bundle in bundles {
            let mut counts = BTreeMap::new();
            for entry in bundle.entries.iter().filter(|entry| !state_only || entry.state_ok) {
                *counts.entry(entry.direction).or_insert(0_usize) += 1;
            }
            let base = if state_only { bundle.state_base.as_ref() } else { Some(&bundle.base) };
            let Some(base) = base else { continue; };
            for (direction, count) in counts {
                let Some(stats) = base.get(&direction) else { continue; };
                if count == 0 || stats.valid_indices.is_empty() { continue; }
                for index in rng.sample(&stats.valid_indices, count.min(stats.valid_indices.len())) {
                    if let Some(outcome) = outcome_for(&bundle.rows, index, direction, args) {
                        hits += usize::from(outcome.hit);
                        total += 1;
                    }
                }
            }
        }
        draws.push((total > 0).then(|| hits as f64 / total as f64));
    }
    draws
}

fn shuffle_control(entries: &[&Entry], args: &Args) -> Vec<Option<f64>> {
    if args.shuffle_draws == 0 { return Vec::new(); }
    let mut rng = Random::new(args.seed + 1);
    let mut by_bundle: BTreeMap<usize, Vec<&Entry>> = BTreeMap::new();
    for entry in entries { by_bundle.entry(entry.bundle).or_default().push(entry); }
    let mut draws = Vec::new();
    for _ in 0..args.shuffle_draws {
        let mut hits = 0;
        let mut total = 0;
        for values in by_bundle.values() {
            let mut directions: Vec<i64> = values.iter().map(|entry| entry.direction).collect();
            rng.shuffle(&mut directions);
            for (entry, direction) in values.iter().zip(directions) {
                if let Some(hit) = entry.hit_by_direction.get(&direction) {
                    hits += usize::from(*hit);
                    total += 1;
                }
            }
        }
        draws.push((total > 0).then(|| hits as f64 / total as f64));
    }
    draws
}

fn wilson_lower(hits: usize, n: usize, z: f64) -> Option<f64> {
    if n == 0 { return None; }
    let p = hits as f64 / n as f64;
    let denominator = 1.0 + z * z / n as f64;
    let center = p + z * z / (2.0 * n as f64);
    let margin = z * (p * (1.0 - p) / n as f64 + z * z / (4.0 * n as f64 * n as f64)).sqrt();
    Some(((center - margin) / denominator).max(0.0))
}

fn mean_optional(values: &[Option<f64>]) -> Option<f64> {
    let valid: Vec<f64> = values.iter().filter_map(|value| *value).collect();
    (!valid.is_empty()).then(|| valid.iter().sum::<f64>() / valid.len() as f64)
}

fn instrument_entries<'a>(bundles: &'a [BundleData], state_only: bool) -> BTreeMap<String, Vec<&'a Entry>> {
    let mut grouped: BTreeMap<String, Vec<&'a Entry>> = BTreeMap::new();
    for bundle in bundles {
        for entry in &bundle.entries {
            if !state_only || entry.state_ok {
                grouped.entry(bundle.instrument.clone()).or_default().push(entry);
            }
        }
    }
    grouped
}

fn positive_instruments(bundles: &[BundleData], args: &Args, state_only: bool) -> usize {
    instrument_entries(bundles, state_only)
        .values()
        .filter(|entries| instrument_metric(entries, args, state_only)["positive"].as_bool() == Some(true))
        .count()
}

fn instrument_metric(entries: &[&Entry], args: &Args, state_only: bool) -> Value {
    let stats = eval::cluster_stats(&entries.iter().map(|entry| (entry.bundle, entry.bar, entry.outcome.hit)).collect::<Vec<_>>(), args.horizon);
    let base = weighted_base(entries, state_only);
    let lift = stats.hit_rate.zip(base).map(|(hit, base)| hit - base);
    json!({
        "n": stats.n, "clusters": stats.clusters, "hit_rate": stats.hit_rate,
        "base_rate": base, "lift": lift,
        "positive": stats.n >= args.min_instrument_events && lift.is_some_and(|lift| lift > 0.0)
    })
}

fn instrument_metrics(bundles: &[BundleData], args: &Args, state_only: bool) -> BTreeMap<String, Value> {
    instrument_entries(bundles, state_only)
        .into_iter()
        .map(|(instrument, entries)| (instrument, instrument_metric(&entries, args, state_only)))
        .collect()
}

fn regime_folds(bundles: &[BundleData], entries: &[&Entry], args: &Args, state_only: bool) -> BTreeMap<String, Value> {
    let mut grouped: BTreeMap<String, Vec<&Entry>> = BTreeMap::new();
    for entry in entries {
        if let Some(regime) = &bundles[entry.bundle].regime {
            grouped.entry(regime.clone()).or_default().push(*entry);
        }
    }
    let mut result = BTreeMap::new();
    for (regime, values) in grouped {
        let stats = eval::cluster_stats(&values.iter().map(|entry| (entry.bundle, entry.bar, entry.outcome.hit)).collect::<Vec<_>>(), args.horizon);
        let base_values: Vec<f64> = values.iter().filter_map(|entry| if state_only { entry.state_fold_base_rate } else { entry.fold_base_rate }).collect();
        let base = (!base_values.is_empty()).then(|| base_values.iter().sum::<f64>() / base_values.len() as f64);
        result.insert(regime, json!({
            "n": stats.n, "clusters": stats.clusters, "hit_rate": stats.hit_rate,
            "base_rate": base, "lift": stats.hit_rate.zip(base).map(|(hit, base)| hit - base)
        }));
    }
    result
}

fn fold_metrics(entries: &[&Entry], args: &Args, state_only: bool) -> BTreeMap<String, Value> {
    let mut grouped: BTreeMap<i64, Vec<&Entry>> = BTreeMap::new();
    for entry in entries {
        if let Some(year) = entry.timestamp.and_then(year_of) {
            grouped.entry(year).or_default().push(entry);
        }
    }
    let mut result = BTreeMap::new();
    for (year, values) in grouped {
        let stats = eval::cluster_stats(&values.iter().map(|entry| (entry.bundle, entry.bar, entry.outcome.hit)).collect::<Vec<_>>(), args.horizon);
        let base_values: Vec<f64> = values.iter().filter_map(|entry| if state_only { entry.state_fold_base_rate } else { entry.fold_base_rate }).collect();
        let base = (!base_values.is_empty()).then(|| base_values.iter().sum::<f64>() / base_values.len() as f64);
        result.insert(year.to_string(), json!({
            "n": stats.n, "clusters": stats.clusters, "hit_rate": stats.hit_rate,
            "base_rate": base, "lift": stats.hit_rate.zip(base).map(|(hit, base)| hit - base)
        }));
    }
    result
}

fn year_of(timestamp: i64) -> Option<i64> {
    let days = timestamp.div_euclid(86_400);
    Some(civil_from_days(days).0)
}

fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era = (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_prime = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_prime + 2) / 5 + 1;
    let month = if month_prime < 10 { month_prime + 3 } else { month_prime - 9 };
    (if month <= 2 { year + 1 } else { year }, month, day)
}

fn reading_predictions(rows: &[Row], column: &str) -> Result<Vec<Prediction>, String> {
    let Some(first) = rows.first() else {
        return Ok(Vec::new());
    };
    if !first.states.contains_key(column) {
        return Err(format!(
            "readings header is missing prediction column: {column}"
        ));
    }
    let mut predictions = Vec::new();
    for row in rows {
        let Some(value) = row
            .states
            .get(column)
            .and_then(|value| optional_float(value))
        else {
            continue;
        };
        let prediction = if value > 0.0 {
            1
        } else if value < 0.0 {
            -1
        } else {
            0
        };
        predictions.push(Prediction {
            timeframe: row.timeframe,
            bar: row.bar,
            timestamp: row.timestamp,
            prediction,
        });
    }
    Ok(predictions)
}

fn event_predictions(
    root: &Path,
    event_code: u64,
    timeframe: i64,
    rows: &[Row],
) -> Result<Vec<Prediction>, String> {
    let path = root.join("events.csv");
    let (header, values) = read_csv(&path)?;
    let index = |name: &str| header.iter().position(|field| field == name);
    let (Some(code), Some(available), Some(direction), Some(tf)) = (
        index("event_code"),
        index("available_bar_index"),
        index("direction_code"),
        index("timeframe_secs"),
    ) else {
        return Err(format!(
            "{}: events header is missing required columns",
            path.display()
        ));
    };
    let timestamps: BTreeMap<i64, Option<i64>> =
        rows.iter().map(|row| (row.bar, row.timestamp)).collect();
    let mut by_bar: BTreeMap<i64, i64> = BTreeMap::new();
    for row in values {
        let Ok(row_code) = row.get(code).map_or("", String::as_str).parse::<u64>() else {
            continue;
        };
        if row_code != event_code {
            continue;
        }
        let Ok(row_timeframe) = row.get(tf).map_or("", String::as_str).parse::<i64>() else {
            continue;
        };
        if row_timeframe != timeframe {
            continue;
        }
        let Ok(bar) = row.get(available).map_or("", String::as_str).parse::<i64>() else {
            continue;
        };
        let direction = row
            .get(direction)
            .and_then(|value| value.parse::<i64>().ok())
            .unwrap_or(0);
        *by_bar.entry(bar).or_insert(0) += direction.signum();
    }
    let mut predictions = Vec::new();
    for (bar, value) in by_bar {
        let prediction = value.signum();
        predictions.push(Prediction {
            timeframe,
            bar,
            timestamp: timestamps.get(&bar).copied().flatten(),
            prediction,
        });
    }
    Ok(predictions)
}

fn read_csv(path: &Path) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let text = fs::read_to_string(path).map_err(|error| format!("cannot read {}: {error}", path.display()))?;
    let mut lines = text.lines();
    let header = lines.next().unwrap_or("").split(',').map(|value| value.trim().trim_matches('"').to_owned()).collect();
    Ok((header, lines.map(|line| line.split(',').map(|value| value.trim().trim_matches('"').to_owned()).collect()).collect()))
}

/// Whether a CSV row matches every state clause.
pub(super) fn state_matches_csv(fields: &BTreeMap<String, String>, gate: &StateGate) -> bool {
    gate.clauses
        .iter()
        .all(|clause| state_clause_matches(clause, fields, 0))
}
