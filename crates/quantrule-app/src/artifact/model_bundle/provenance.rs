//! Provenance assembly for the model bundle.
//!
//! The module turns the run configuration and the selected spec into the
//! provenance record. It hashes panel sources but does not write the bundle.

use std::ffi::OsString;
use std::fs;
use std::path::{Component, Path, PathBuf};

use quantrule_model::spec::v2::{ModelSpecV2, PredictionKind, SpecRun};
use quantrule_model::spec::{ModelSpec, SpecEvaluation};
use serde_json::{Value, json};

use crate::config::RunConfig;

pub(super) fn spec_provenance(
    spec: &ModelSpec,
    evaluation: &SpecEvaluation,
    file: &str,
    hash: &str,
) -> Value {
    json!({
        "schema": spec.schema,
        "id": spec.id,
        "file": file,
        "file_hash": hash,
        "registry_version": quantrule_model::REGISTRY_VERSION,
        "ladder": spec.ladder,
        "evaluation_timeframe": spec.evaluation_timeframe_secs,
        "conditions": evaluation
            .conditions
            .iter()
            .map(|condition| json!({
                "id": condition.id,
                "bars": evaluation.bars,
                "true_count": condition.true_count,
            }))
            .collect::<Vec<Value>>(),
    })
}

pub(super) fn spec_v2_provenance(
    spec: &ModelSpecV2,
    run: &SpecRun,
    file: &str,
    hash: &str,
    panel_sources: &[Value],
) -> Value {
    let extended = spec.readings.extended();
    let prediction = run.prediction();
    let long = prediction
        .long_votes
        .iter()
        .filter(|votes| **votes > 0)
        .count();
    let short = prediction
        .short_votes
        .iter()
        .filter(|votes| **votes > 0)
        .count();
    let (kind, long_events, short_events, direction_events) = match spec.prediction.kind {
        PredictionKind::Vote => (
            "vote",
            spec.prediction
                .long
                .iter()
                .map(|event| event.id.clone())
                .collect::<Vec<_>>(),
            spec.prediction
                .short
                .iter()
                .map(|event| event.id.clone())
                .collect::<Vec<_>>(),
            Vec::new(),
        ),
        PredictionKind::Direction => (
            "direction",
            Vec::new(),
            Vec::new(),
            spec.prediction
                .events
                .iter()
                .map(|event| event.id.clone())
                .collect::<Vec<_>>(),
        ),
    };
    json!({
        "schema": spec.schema,
        "id": spec.id,
        "family": spec.family,
        "instrument": spec.instrument,
        "file": file,
        "file_hash": hash,
        "registry_version": quantrule_model::REGISTRY_VERSION,
        "timeframes": spec.timeframes,
        "evaluation_timeframe": spec.evaluation_timeframe_secs,
        "readings": crate::config::effective_json(&spec.readings),
        "extended": {
            "vwap_window": extended.vwap_window,
            "vwap_band_mad": extended.vwap_band_mad,
            "profile_window": extended.profile_window,
            "profile_bins": extended.profile_bins,
            "profile_value_area": extended.profile_value_area,
            "profile_composite_sessions": extended.profile_composite_sessions,
            "profile_naked_poc_retention": extended.profile_naked_poc_retention,
            "profile_naked_poc_tolerance_atr": extended.profile_naked_poc_tolerance_atr,
            "profile_test_atr": extended.profile_test_atr,
            "profile_hvn_ratio": extended.profile_hvn_ratio,
            "profile_lvn_ratio": extended.profile_lvn_ratio,
            "profile_acceptance_bars": extended.profile_acceptance_bars,
            "balance_price_migration_bars": extended.balance_price_migration_bars,
            "balance_price_test_atr": extended.balance_price_test_atr,
            "rvol_fast": extended.rvol_fast,
            "rvol_slow": extended.rvol_slow,
            "volume_oscillator": extended.volume_oscillator,
            "climax_volume": extended.climax_volume,
            "climax_range_atr": extended.climax_range_atr,
            "absorption_volume": extended.absorption_volume,
            "absorption_range_atr": extended.absorption_range_atr,
            "absorption_level_atr": extended.absorption_level_atr,
            "flow_window": extended.flow_window,
            "mfi_window": extended.mfi_window,
            "cmf_threshold": extended.cmf_threshold,
            "atr_slow_window": extended.atr_slow_window,
            "atr_slope_window": extended.atr_slope_window,
            "range_window": extended.range_window,
            "mar_fast": extended.mar_fast,
            "mar_slow": extended.mar_slow,
            "keltner_window": extended.keltner_window,
            "keltner_atr": extended.keltner_atr,
            "donchian_window": extended.donchian_window,
            "level_lookback": extended.level_lookback,
            "level_atr": extended.level_atr,
            "aroon_window": extended.aroon_window,
            "path_window": extended.path_window,
            "fib_test_atr": extended.fib_test_atr,
            "fib_confluence_atr": extended.fib_confluence_atr,
            "fib_reaction_bars": extended.fib_reaction_bars,
            "fib_reaction_atr": extended.fib_reaction_atr,
            "fib_break_atr": extended.fib_break_atr,
            "band_atr": extended.band_atr,
            "candle_body": extended.candle_body,
            "candle_wick": extended.candle_wick,
            "candle_close": extended.candle_close,
            "gap_atr": extended.gap_atr,
        },
        "active_events": spec.active_events.iter().map(|event| event.id.clone()).collect::<Vec<_>>(),
        "prediction": {
            "kind": kind,
            "long": long_events,
            "short": short_events,
            "events": direction_events,
            "min_votes": spec.prediction.min_votes,
            "bars": prediction.len(),
            "long_bars": long,
            "short_bars": short,
            "flat_bars": prediction.values.iter().filter(|value| **value == 0).count(),
        },
        "panel": spec.panel_instruments,
        "panel_max_staleness_secs": spec.panel_max_staleness_secs,
        "panel_sources": panel_sources,
        "session": spec.session.map(|session| json!({
            "zone": session_zone_label(session.zone),
            "start_hour": session.start_hour,
            "end_hour": session.end_hour,
            "opening_range_bars": session.opening_range_bars,
            "sweep_atr": session.sweep_atr,
        })),
        "session_events": run.session_events().len(),
        "panel_events": run.panel_events().len(),
        "conditions": run.conditions().map(|evaluation| evaluation
            .conditions
            .iter()
            .map(|condition| json!({
                "id": condition.id,
                "bars": evaluation.bars,
                "true_count": condition.true_count,
            }))
            .collect::<Vec<Value>>()),
    })
}

fn session_zone_label(zone: quantrule_model::sessions::SessionZone) -> &'static str {
    match zone {
        quantrule_model::sessions::SessionZone::Utc => "utc",
        quantrule_model::sessions::SessionZone::London => "london",
        quantrule_model::sessions::SessionZone::NewYork => "new_york",
    }
}

/// Builds the panel-source provenance for a v2 spec run.
///
/// # Errors
///
/// Returns a message when a declared panel source path escapes the spec
/// directory, cannot be inspected, is not a regular file, or cannot be read.
pub fn panel_provenance(
    spec_path: &Path,
    parsed: &crate::config::spec::v2::ParsedModelSpecV2,
    config: &RunConfig,
) -> Result<Vec<Value>, String> {
    let data_version = &config.data.data_version;
    parsed
        .spec
        .panel_instruments
        .iter()
        .map(|name| {
            let declared = parsed.panel_metadata.get(name);
            let canonical = json!({
                "price_denomination": declared
                    .and_then(|metadata| metadata.price_denomination.clone())
                    .unwrap_or_else(|| config.data.price_denomination.clone()),
                "volume_denomination": declared
                    .and_then(|metadata| metadata.volume_denomination.clone())
                    .unwrap_or_else(|| config.data.volume_denomination.clone()),
                "timestamp_convention": declared
                    .and_then(|metadata| metadata.timestamp_convention.clone())
                    .unwrap_or_else(|| config.data.timestamp_convention.clone()),
                "adjustment_policy": declared
                    .and_then(|metadata| metadata.adjustment_policy.clone())
                    .unwrap_or_else(|| config.data.adjustment_policy.clone()),
                "universe_version": declared
                    .and_then(|metadata| metadata.universe_version.clone())
                    .unwrap_or_else(|| config.data.universe_version.clone()),
                "session_calendar": declared
                    .and_then(|metadata| metadata.session_calendar.clone())
                    .unwrap_or_else(|| config.data.session.canonical_token()),
                "metadata_source": if declared.is_some() {
                    "panel.metadata"
                } else {
                    "run-config"
                },
                "max_staleness_secs": parsed.spec.panel_max_staleness_secs,
                "forward_fill": false,
            });
            if name == &parsed.spec.instrument {
                Ok(json!({
                    "instrument": name,
                    "role": "evaluated_instrument",
                    "source": "run-config",
                    "data_version": data_version,
                    "content_hash": null,
                    "canonical": canonical,
                }))
            } else {
                let source = parsed.panel_sources.get(name).map_or("", String::as_str);
                let path = resolve_spec_path(spec_path, source)?;
                let metadata = fs::metadata(&path).map_err(|error| {
                    format!("the panel source {source} cannot be inspected: {error}")
                })?;
                if !metadata.is_file() {
                    return Err(format!("the panel source {source} is not a regular file"));
                }
                let bytes = fs::read(&path).map_err(|error| {
                    format!("the panel source {source} cannot be read: {error}")
                })?;
                let hash = quantrule_api::Digest::sha256(&bytes).to_string();
                Ok(json!({
                    "instrument": name,
                    "role": "panel",
                    "path": source,
                    "data_version": format!("content:{hash}"),
                    "content_hash": hash,
                    "canonical": canonical,
                }))
            }
        })
        .collect()
}

/// Resolves a panel source path against the spec file's directory.
///
/// # Errors
///
/// Returns a message when the source is empty, absolute, or uses a parent,
/// current, or root component, or when the resolved target (including a
/// symlink) escapes the spec directory.
pub fn resolve_spec_path(spec_path: &Path, source: &str) -> Result<PathBuf, String> {
    if source.trim().is_empty() {
        return Err("a panel source path is empty".to_owned());
    }
    let path = Path::new(source);
    if path.is_absolute()
        || !path
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
    {
        return Err(format!(
            "a panel source path must stay inside the spec directory: {source}"
        ));
    }
    let base = spec_path.parent().unwrap_or_else(|| Path::new("."));
    let base_canonical =
        fs::canonicalize(base).map_err(|_| "a panel spec directory is not readable".to_owned())?;
    let joined = base.join(path);
    let resolved = canonicalize_with_missing_tail(&joined)
        .map_err(|_| "a panel source path cannot be resolved".to_owned())?;
    if !resolved.starts_with(&base_canonical) {
        return Err(format!(
            "a panel source path must stay inside the spec directory: {source}"
        ));
    }
    Ok(resolved)
}

fn canonicalize_with_missing_tail(path: &Path) -> std::io::Result<PathBuf> {
    let mut suffix: Vec<OsString> = Vec::new();
    let mut probe = path.to_path_buf();
    loop {
        match fs::canonicalize(&probe) {
            Ok(mut resolved) => {
                for part in suffix.iter().rev() {
                    resolved.push(part);
                }
                return Ok(resolved);
            }
            Err(error) => {
                let Some(name) = probe.file_name().map(ToOwned::to_owned) else {
                    return Err(error);
                };
                suffix.push(name);
                if !probe.pop() {
                    return Err(error);
                }
            }
        }
    }
}

pub(crate) fn config_files(config: &RunConfig) -> Vec<String> {
    // The model artifact is upstream of strategy. A strategy-only change must
    // reuse the same model bundle, so the strategy file is never listed here
    // even when the run names one. A v5 run has no execution or portfolio file
    // path, so it lists only the files the model actually consumed.
    let mut files: Vec<&PathBuf> = vec![&config.paths.run, &config.paths.data, &config.paths.model];
    if let Some(execution) = &config.paths.execution {
        files.push(execution);
    }
    if let Some(portfolio) = &config.paths.portfolio {
        files.push(portfolio);
    }
    files
        .into_iter()
        .map(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .unwrap_or("config.json")
                .to_owned()
        })
        .collect()
}

#[cfg(test)]
mod tests;
