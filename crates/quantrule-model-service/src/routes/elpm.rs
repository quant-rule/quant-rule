//! The shared ELPM diagnostic report route.

use std::sync::Arc;

use axum::extract::Json;
use axum::extract::Query;
use axum::extract::State;
use axum::extract::rejection::QueryRejection;
use axum::http::HeaderMap;
use quantrule_api::{
    Digest, ELPM_REPORT_VIEW_SCHEMA, ElpmDistributionRecord, ElpmGridMetadata, ElpmMassField,
    ElpmReportView, ErrorCode,
};
use quantrule_data::Timeframe;
use quantrule_model::elpm::ElpmBarOutput;
use quantrule_model::elpm_artifact::{out_of_range_field_names, pressure_field_names};
use quantrule_model::scope::ComputeScope;
use quantrule_runtime::http::{ApiFailure, failure, request_profile};
use serde::Deserialize;

use super::inputs::{ModelInputs, load_inputs};
use crate::model::series::series_with_convention;
use crate::state::ModelState;

/// The query on the shared ELPM diagnostic report route.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ElpmReportQuery {
    data_version: Digest,
    config_id: String,
    timeframe: String,
    #[serde(default)]
    bar: Option<usize>,
}

/// Read one ELPM reporting view for one dataset, config, timeframe, and bar.
pub(super) async fn elpm_report(
    State(state): State<Arc<ModelState>>,
    headers: HeaderMap,
    query: Result<Query<ElpmReportQuery>, QueryRejection>,
) -> Result<Json<ElpmReportView>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Query(query) = query.map_err(|_| {
        failure(
            ErrorCode::ConfigInvalid,
            "the query needs data_version, config_id, and timeframe",
        )
    })?;
    let timeframe = Timeframe::from_code(&query.timeframe).ok_or_else(|| {
        failure(
            ErrorCode::ConfigInvalid,
            format!("unknown timeframe {}", query.timeframe),
        )
    })?;
    let _permit = super::admit_compute(&state)?;
    let inputs = load_inputs(&state, profile, query.data_version.clone(), query.config_id).await?;
    let ModelInputs {
        data_version,
        config,
        model,
        bytes,
        ..
    } = inputs;
    let model_version = config
        .model_id
        .clone()
        .ok_or_else(|| failure(ErrorCode::ConfigInvalid, "the config has no model_id"))?;
    let identity = quantrule_api::Identity::parse(&model_version)
        .map_err(|error| failure(ErrorCode::ConfigInvalid, error.reason().to_owned()))?;
    if identity.kind() != quantrule_api::IdentityKind::Model
        || identity.line() != "liquidation-pressure"
    {
        return Err(failure(
            ErrorCode::ConfigInvalid,
            "the ELPM report requires model:liquidation-pressure",
        ));
    }
    if !model.ladder.contains(&timeframe) {
        return Err(failure(
            ErrorCode::ConfigInvalid,
            format!(
                "the timeframe {} is not in the model ladder",
                timeframe.code()
            ),
        ));
    }
    let settings = model
        .model
        .elpm()
        .ok_or_else(|| failure(ErrorCode::ConfigInvalid, "the ELPM configuration is absent"))?;
    let lookback = settings
        .lookback(u64::from(timeframe.seconds()))
        .ok_or_else(|| {
            failure(
                ErrorCode::ConfigInvalid,
                format!("no ELPM lookback for timeframe {}", timeframe.code()),
            )
        })?;
    let grid = quantrule_app::artifact::elpm::grid_identity(settings)
        .map_err(|message| failure(ErrorCode::Internal, message))?;
    let grid_hash = grid.metadata["grid"]["hash"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    let boundary_count = grid.metadata["grid"]["boundary_count"]
        .as_u64()
        .and_then(|value| usize::try_from(value).ok())
        .unwrap_or_default();
    let bin_count = grid.metadata["grid"]["bin_count"]
        .as_u64()
        .and_then(|value| usize::try_from(value).ok())
        .unwrap_or_default();
    let limit = model.data.max_candles;
    let convention = model
        .data
        .canonical_metadata()
        .map_err(|error| failure(ErrorCode::ConfigInvalid, error.to_string()))?
        .timestamp_convention;
    let set =
        tokio::task::spawn_blocking(move || series_with_convention(&bytes, limit, convention))
            .await
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?
            .map_err(|error| failure(ErrorCode::DatasetInvalid, error.to_string()))?;
    let scope = ComputeScope::for_model("liquidation-pressure").ok_or_else(|| {
        failure(
            ErrorCode::Internal,
            "the liquidation-pressure model scope is missing",
        )
    })?;
    let timeframe_secs = u64::from(timeframe.seconds());
    let run = tokio::task::spawn_blocking(move || {
        quantrule_app::pipeline::model_run_from_set_with_ladder_scoped(
            &set,
            &[timeframe],
            &model.model,
            &scope,
        )
    })
    .await
    .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let timeframe_model = run.timeframe(timeframe_secs).ok_or_else(|| {
        failure(
            ErrorCode::DatasetInvalid,
            format!("the {} timeframe has no complete bar", timeframe.code()),
        )
    })?;
    let outputs = timeframe_model.elpm_outputs().ok_or_else(|| {
        failure(
            ErrorCode::Internal,
            "the liquidation-pressure run produced no ELPM output",
        )
    })?;
    let as_of = query.bar.unwrap_or_else(|| outputs.len().saturating_sub(1));
    let output = outputs.get(as_of).ok_or_else(|| {
        failure(
            ErrorCode::ConfigInvalid,
            format!("bar {as_of} is outside the {} timeframe", timeframe.code()),
        )
    })?;
    let candle = timeframe_model.candle(as_of).ok_or_else(|| {
        failure(
            ErrorCode::Internal,
            format!("the {} bar {as_of} has no candle", timeframe.code()),
        )
    })?;
    let reading_names = pressure_field_names();
    let accounting_names = out_of_range_field_names();
    let (
        available,
        unavailable_reason_code,
        distribution_coverage_code,
        reference_close,
        window_start_bar_index,
        window_end_bar_index,
        readings,
        out_of_range,
        distribution,
    ) = match output {
        ElpmBarOutput::Unavailable(reason) => (
            false,
            Some(reason.code()),
            None,
            None,
            None,
            None,
            reading_names
                .iter()
                .map(|name| ElpmMassField {
                    name: name.clone(),
                    mass_units: None,
                })
                .collect::<Vec<_>>(),
            accounting_names
                .iter()
                .map(|name| ElpmMassField {
                    name: name.clone(),
                    mass_units: None,
                })
                .collect::<Vec<_>>(),
            Vec::new(),
        ),
        ElpmBarOutput::Available(result) => {
            let readings = reading_names
                .iter()
                .enumerate()
                .map(|(index, name)| ElpmMassField {
                    name: name.clone(),
                    mass_units: Some(result.pressure.readings[index].to_string()),
                })
                .collect::<Vec<_>>();
            let out_of_range = accounting_names
                .iter()
                .enumerate()
                .map(|(index, name)| ElpmMassField {
                    name: name.clone(),
                    mass_units: Some(result.pressure.out_of_range[index].to_string()),
                })
                .collect::<Vec<_>>();
            let distribution = quantrule_model::elpm_artifact::distribution_rows(as_of, output)
                .into_iter()
                .map(|row| ElpmDistributionRecord {
                    side_code: match row.side {
                        quantrule_model::elpm::Side::Long => 1,
                        quantrule_model::elpm::Side::Short => 2,
                    },
                    leverage_scenario_id: leverage_label(row.scenario_index).to_owned(),
                    price_bin_index: row.price_bin_index,
                    pressure_mass_units: row.pressure_mass_units.to_string(),
                })
                .collect::<Vec<_>>();
            (
                true,
                None,
                Some(result.pressure.coverage.code()),
                Some(result.reference_close),
                Some(result.window_start_bar_index),
                Some(result.window_end_bar_index),
                readings,
                out_of_range,
                distribution,
            )
        }
    };
    Ok(Json(ElpmReportView {
        schema: ELPM_REPORT_VIEW_SCHEMA.to_owned(),
        model_version,
        data_version,
        timeframe: timeframe.code().to_owned(),
        timeframe_secs,
        as_of_bar_index: as_of,
        as_of_timestamp: candle.timestamp(),
        available,
        unavailable_reason_code,
        distribution_coverage_code,
        reference_close,
        window_start_bar_index,
        window_end_bar_index,
        lookback,
        grid: ElpmGridMetadata {
            k_min: settings.k_min(),
            k_max: settings.k_max(),
            anchor: settings.anchor(),
            multiplier: settings.multiplier(),
            price_scale: settings.price_scale(),
            mass_scale: settings.mass_scale(),
            boundary_count,
            bin_count,
            grid_hash,
        },
        readings,
        out_of_range,
        distribution,
        distribution_schema: quantrule_app::artifact::elpm::ELPM_DISTRIBUTION_SCHEMA.to_owned(),
    }))
}

fn leverage_label(index: usize) -> &'static str {
    match index {
        0 => "5x",
        1 => "10x",
        2 => "20x",
        3 => "50x",
        4 => "100x",
        _ => "unknown",
    }
}
