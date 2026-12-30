//! Merge several domain model bundles into one fail-closed strategy snapshot.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use quantrule_backtest::strategy::EventView;

use super::bundle::{BarRow, ModelBundle, StrategyBundleError};

pub(super) fn load_many(paths: &[&Path]) -> Result<ModelBundle, StrategyBundleError> {
    if paths.is_empty() {
        return Err(StrategyBundleError::Invalid {
            path: PathBuf::from("model selection"),
            message: "a strategy snapshot needs at least one model bundle".to_owned(),
        });
    }
    let mut bundles = Vec::with_capacity(paths.len());
    for path in paths {
        bundles.push(ModelBundle::load(path)?);
    }
    merge(bundles)
}

pub(super) fn merge(mut bundles: Vec<ModelBundle>) -> Result<ModelBundle, StrategyBundleError> {
    if bundles.is_empty() {
        return Err(StrategyBundleError::Invalid {
            path: PathBuf::from("model selection"),
            message: "a strategy snapshot needs at least one model bundle".to_owned(),
        });
    }
    if bundles.len() == 1 {
        return bundles.pop().ok_or_else(|| StrategyBundleError::Invalid {
            path: PathBuf::from("model selection"),
            message: "a strategy snapshot needs at least one model bundle".to_owned(),
        });
    }
    let timestamp_convention = bundles[0].timestamp_convention;
    if bundles
        .iter()
        .any(|bundle| bundle.timestamp_convention != timestamp_convention)
    {
        return Err(conflict(
            "the selected model bundles use different timestamp conventions",
        ));
    }
    let data_version = bundles[0].data_version.clone();
    let mut config_ids: Vec<String> = bundles
        .iter()
        .map(|bundle| bundle.config_id.clone())
        .collect();
    config_ids.sort();
    config_ids.dedup();
    let config_id = config_ids.join(",");
    let period_from = if bundles
        .iter()
        .all(|bundle| bundle.period_from == bundles[0].period_from)
    {
        bundles[0].period_from.clone()
    } else {
        None
    };
    let period_to = if bundles
        .iter()
        .all(|bundle| bundle.period_to == bundles[0].period_to)
    {
        bundles[0].period_to.clone()
    } else {
        None
    };
    let registry_columns = quantrule_backtest::strategy::registry::measurement_columns();
    let mut merged_bars: BTreeMap<u64, Vec<BarRow>> = BTreeMap::new();
    for (bundle_index, bundle) in bundles.iter().enumerate() {
        if bundle.data_version != data_version {
            return Err(conflict(
                "the selected model bundles belong to different datasets",
            ));
        }
        if bundle_index > 0
            && (bundle.bars.len() != bundles[0].bars.len()
                || bundles[0]
                    .bars
                    .keys()
                    .any(|timeframe| !bundle.bars.contains_key(timeframe)))
        {
            return Err(conflict(
                "the selected model bundles publish different timeframes",
            ));
        }
        for (timeframe, rows) in &bundle.bars {
            let merged = merged_bars.entry(*timeframe).or_default();
            if bundle_index == 0 {
                merged.extend(rows.iter().cloned());
                continue;
            }
            if merged.len() != rows.len() {
                return Err(conflict(&format!(
                    "timeframe {timeframe}s has different bar counts across model bundles"
                )));
            }
            for (target, source) in merged.iter_mut().zip(rows.iter()) {
                if target.bar != source.bar
                    || target.timestamp != source.timestamp
                    || target.candle != source.candle
                {
                    return Err(conflict(&format!(
                        "timeframe {timeframe}s bar {} disagrees across model bundles",
                        source.bar
                    )));
                }
                target.states = merge_states(target.states, source.states)?;
                target.progression_stage = merge_option(
                    target.progression_stage,
                    source.progression_stage,
                    "progression_stage",
                )?;
                target.progression_leg_direction = merge_option(
                    target.progression_leg_direction,
                    source.progression_leg_direction,
                    "progression_leg_direction",
                )?;
                target.atr = merge_option(target.atr, source.atr, "atr")?;
            }
        }
    }
    // Merge projected columns by column name in registry order. The first
    // bundle may not carry every column; each later bundle contributes its
    // own bound subset.
    let mut measurement_columns: Vec<&'static str> = Vec::new();
    for column in registry_columns {
        if bundles
            .iter()
            .any(|bundle| bundle.measurement_columns.contains(column))
        {
            measurement_columns.push(*column);
        }
    }
    for rows in merged_bars.values_mut() {
        for row in rows.iter_mut() {
            row.projected.clear();
        }
    }
    for column in &measurement_columns {
        for (timeframe, rows) in merged_bars.iter_mut() {
            for (index, row) in rows.iter_mut().enumerate() {
                let mut chosen: Option<f64> = None;
                for bundle in &bundles {
                    let Some(column_index) = bundle
                        .measurement_columns
                        .iter()
                        .position(|name| name == column)
                    else {
                        continue;
                    };
                    let Some(source_rows) = bundle.bars.get(timeframe) else {
                        continue;
                    };
                    let Some(value) = source_rows
                        .get(index)
                        .and_then(|source| source.projected.get(column_index).copied().flatten())
                    else {
                        continue;
                    };
                    if let Some(existing) = chosen
                        && existing != value
                    {
                        return Err(conflict(&format!(
                            "reading column {column} disagrees across model bundles at timeframe {timeframe}s bar {}",
                            row.bar
                        )));
                    }
                    chosen = Some(value);
                }
                row.projected.push(chosen);
            }
        }
    }
    let mut event_groups: BTreeMap<u64, BTreeMap<(u16, usize), Vec<EventView>>> = BTreeMap::new();
    for bundle in &bundles {
        for (timeframe, rows) in &bundle.events {
            let target = event_groups.entry(*timeframe).or_default();
            let mut local: BTreeMap<(u16, usize), Vec<EventView>> = BTreeMap::new();
            for event in rows {
                let group = local
                    .entry((event.event_code, event.occurred_bar_index))
                    .or_default();
                if !group.contains(event) {
                    group.push(*event);
                }
            }
            for (key, group) in local {
                match target.get_mut(&key) {
                    Some(existing) => {
                        if existing.len() != group.len()
                            || group.iter().any(|event| !existing.contains(event))
                        {
                            return Err(conflict(&format!(
                                "event {} at bar {} disagrees across model bundles",
                                key.0, key.1
                            )));
                        }
                    }
                    None => {
                        target.insert(key, group);
                    }
                }
            }
        }
    }
    let mut events: BTreeMap<u64, Vec<EventView>> = BTreeMap::new();
    for (timeframe, groups) in event_groups {
        let mut rows: Vec<EventView> = groups.into_values().flatten().collect();
        rows.sort_by_key(|event| {
            (
                event.available_bar_index,
                event.event_code,
                event.occurred_bar_index,
                event.event_type,
                event.subtype,
                event.source,
            )
        });
        events.insert(timeframe, rows);
    }
    let active_event_codes = if bundles
        .iter()
        .any(|bundle| bundle.active_event_codes.is_none())
    {
        None
    } else {
        let mut union = BTreeSet::new();
        for bundle in &bundles {
            if let Some(codes) = &bundle.active_event_codes {
                union.extend(codes.iter().copied());
            }
        }
        Some(union)
    };
    let published_state_fields = bundles
        .iter()
        .flat_map(|bundle| bundle.published_state_fields.iter().copied())
        .collect();
    Ok(ModelBundle {
        data_version,
        config_id,
        period_from,
        period_to,
        bars: merged_bars,
        events,
        active_event_codes,
        published_state_fields,
        measurement_columns,
        timestamp_convention,
    })
}

fn conflict(message: &str) -> StrategyBundleError {
    StrategyBundleError::Invalid {
        path: PathBuf::from("readings.csv"),
        message: message.to_owned(),
    }
}

fn merge_option<T: PartialEq>(
    left: Option<T>,
    right: Option<T>,
    field: &str,
) -> Result<Option<T>, StrategyBundleError> {
    match (left, right) {
        (Some(left), Some(right)) if left != right => {
            Err(conflict(&format!("{field} disagrees across model bundles")))
        }
        (Some(value), _) | (_, Some(value)) => Ok(Some(value)),
        (None, None) => Ok(None),
    }
}

fn merge_states(
    left: quantrule_model::timeframe::ModelStates,
    right: quantrule_model::timeframe::ModelStates,
) -> Result<quantrule_model::timeframe::ModelStates, StrategyBundleError> {
    Ok(quantrule_model::timeframe::ModelStates {
        ema_stack: merge_option(left.ema_stack, right.ema_stack, "ema_stack")?,
        rsi_zone: merge_option(left.rsi_zone, right.rsi_zone, "rsi_zone")?,
        macd_state: merge_option(left.macd_state, right.macd_state, "macd_state")?,
        macd_histogram_state: merge_option(
            left.macd_histogram_state,
            right.macd_histogram_state,
            "macd_histogram_state",
        )?,
        adx_regime: merge_option(left.adx_regime, right.adx_regime, "adx_regime")?,
        adx_slope: merge_option(left.adx_slope, right.adx_slope, "adx_slope")?,
        di_state: merge_option(left.di_state, right.di_state, "di_state")?,
        rvol_regime: merge_option(left.rvol_regime, right.rvol_regime, "rvol_regime")?,
        vol_regime: merge_option(left.vol_regime, right.vol_regime, "vol_regime")?,
        structure_state: merge_option(
            left.structure_state,
            right.structure_state,
            "structure_state",
        )?,
    })
}
