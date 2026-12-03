//! Dataset inspection, ladder construction, and canonical CSV reads.
//!
//! Inspection resolves the stored dataset object, verifies its digest, and
//! derives the per-timeframe coverage. The ladder and the canonical candle read
//! share the same CSV response and ETag helpers as the rest of the surface.

use std::sync::Arc;

use axum::extract::rejection::QueryRejection;
use axum::extract::{Json, Path, Query, State};
use axum::http::HeaderMap;
use axum::response::IntoResponse;
use quantrule_api::{
    CoverageReport, DatasetRecord, DatasetSummary, ErrorCode, ImprovementPartition,
    PartitionCoverage, TimeframeBars, TimeframeCoverage, TimeframeInspection,
};
use quantrule_data::Timeframe;
use quantrule_runtime::clock;
use serde::Deserialize;

use super::{ApiFailure, csv_response, failure, load_dataset_object};
use crate::inspect::{Inspection, inspect, ladder};
use crate::ladder_cache;
use crate::state::DataState;

/// The dataset an inspection names.
#[derive(Debug, Deserialize)]
pub(super) struct InspectQuery {
    data_version: String,
}

/// Build or reuse one timeframe's canonical CSV.
pub(super) async fn get_ladder(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    Path((version, code)): Path<(String, String)>,
) -> Result<impl IntoResponse, ApiFailure> {
    let timeframe = Timeframe::from_code(&code).ok_or_else(|| {
        failure(
            ErrorCode::DatasetInvalid,
            format!("unknown timeframe {code}"),
        )
    })?;
    let (record, source) = load_dataset_object(&state, &headers, &version).await?;
    if timeframe == Timeframe::M1 {
        return Ok(csv_response(&headers, source));
    }
    let objects = state
        .objects
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no object store is configured"))?;
    let data_version = record.summary.data_version.clone();
    if let Some(cached) = ladder_cache::load(objects.as_ref(), &data_version, timeframe).await {
        return Ok(csv_response(&headers, cached));
    }
    let object = ladder(&source, timeframe)
        .map_err(|error| failure(ErrorCode::DatasetInvalid, error.to_string()))?;

    // The cache write and the dataset erase share the ladder guard. Under the
    // guard the source object is rechecked, so a read that loaded the dataset
    // before an erase cannot recreate a ladder after the row is gone.
    let catalog = state
        .catalog
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no dataset catalog is configured"))?;
    match catalog
        .object_guard(ladder_cache::guard_key(&data_version))
        .await
    {
        Ok(guard) => {
            match catalog.object_referenced(record.object_key.clone()).await {
                Ok(true) => {
                    if let Err(error) =
                        ladder_cache::store(objects.as_ref(), &data_version, timeframe, &object)
                            .await
                    {
                        tracing::warn!(%error, "the derived ladder was not cached");
                    }
                }
                Ok(false) => {}
                Err(error) => {
                    tracing::warn!(%error, "the derived ladder ownership check failed");
                }
            }
            if let Err(error) = guard.release().await {
                tracing::warn!(%error, "the ladder cache guard did not release");
            }
        }
        Err(error) => {
            tracing::warn!(%error, "the derived ladder was not cached without its guard");
        }
    }
    Ok(csv_response(&headers, object))
}

/// Resolve a dataset and re-read its bytes into a ladder inspection.
async fn load_inspection(
    state: &DataState,
    headers: &HeaderMap,
    query: Result<Query<InspectQuery>, QueryRejection>,
) -> Result<(DatasetRecord, Inspection), ApiFailure> {
    let Query(query) =
        query.map_err(|_| failure(ErrorCode::DatasetInvalid, "the query names no data_version"))?;
    let (record, bytes) = load_dataset_object(state, headers, &query.data_version).await?;
    let inspection =
        inspect(&bytes).map_err(|error| failure(ErrorCode::DatasetInvalid, error.to_string()))?;
    Ok((record, inspection))
}

pub(super) async fn inspect_candles(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    query: Result<Query<InspectQuery>, QueryRejection>,
) -> Result<Json<DatasetSummary>, ApiFailure> {
    let (record, inspection) = load_inspection(&state, &headers, query).await?;
    let summary = &record.summary;
    if summary.candles != inspection.candles
        || summary.first_bar != inspection.first_bar
        || summary.last_bar != inspection.last_bar
    {
        return Err(failure(
            ErrorCode::DatasetInvalid,
            format!(
                "the catalog counts (candles {}, first {}, last {}) disagree with the stored bytes (candles {}, first {}, last {})",
                summary.candles,
                summary.first_bar,
                summary.last_bar,
                inspection.candles,
                inspection.first_bar,
                inspection.last_bar
            ),
        ));
    }
    Ok(Json(DatasetSummary {
        data_version: summary.data_version.clone(),
        name: summary.name.clone(),
        candles: inspection.candles,
        first_bar: inspection.first_bar,
        last_bar: inspection.last_bar,
        bytes: summary.bytes,
        archived_at: summary.archived_at.clone(),
    }))
}

pub(super) async fn inspect_timeframes(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    query: Result<Query<InspectQuery>, QueryRejection>,
) -> Result<Json<TimeframeInspection>, ApiFailure> {
    let (record, inspection) = load_inspection(&state, &headers, query).await?;
    let timeframes = inspection
        .timeframes
        .into_iter()
        .map(|coverage| TimeframeBars {
            timeframe: coverage.timeframe.code().to_owned(),
            bars: coverage.bars,
            partial_buckets: coverage.partial_buckets,
            gaps: coverage.gaps,
            missing: coverage.missing,
            first_bar: coverage
                .first_bar
                .and_then(|value| u64::try_from(value).ok()),
            last_bar: coverage
                .last_bar
                .and_then(|value| u64::try_from(value).ok()),
        })
        .collect();
    Ok(Json(TimeframeInspection {
        data_version: record.summary.data_version,
        timeframes,
    }))
}

pub(super) async fn inspect_coverage(
    State(state): State<Arc<DataState>>,
    headers: HeaderMap,
    query: Result<Query<InspectQuery>, QueryRejection>,
) -> Result<Json<CoverageReport>, ApiFailure> {
    let (record, inspection) = load_inspection(&state, &headers, query).await?;
    let timeframes = inspection
        .timeframes
        .iter()
        .map(|coverage| {
            let total = coverage.bars + coverage.missing + coverage.partial_buckets;
            TimeframeCoverage {
                timeframe: coverage.timeframe.code().to_owned(),
                bars: coverage.bars,
                partial_buckets: coverage.partial_buckets,
                gaps: coverage.gaps,
                missing: coverage.missing,
                coverage_share: (total > 0).then(|| coverage.bars as f64 / total as f64),
                first_bar: coverage
                    .first_bar
                    .and_then(|value| u64::try_from(value).ok()),
                last_bar: coverage
                    .last_bar
                    .and_then(|value| u64::try_from(value).ok()),
            }
        })
        .collect();
    let first = inspection.first_bar;
    let last = inspection.last_bar;
    let partitions: Vec<PartitionCoverage> = [
        ImprovementPartition::ModelDev,
        ImprovementPartition::ModelValidation,
        ImprovementPartition::StrategyDev,
        ImprovementPartition::StrategyValidation,
        ImprovementPartition::PortfolioDev,
        ImprovementPartition::PortfolioHoldout,
    ]
    .into_iter()
    .map(|partition| partition_coverage(partition, first, last))
    .collect();
    let holdout_covered = partitions
        .iter()
        .any(|row| row.partition == ImprovementPartition::PortfolioHoldout && row.covered);
    let excluded_start = quantrule_api::date_to_epoch("2023-01-01");
    let excluded_end = quantrule_api::date_to_epoch("2024-01-01");
    let excluded_2023 = first < excluded_end && last >= excluded_start;
    Ok(Json(CoverageReport {
        data_version: record.summary.data_version,
        first_bar: first,
        last_bar: last,
        timeframes,
        partitions,
        holdout_covered,
        excluded_2023,
    }))
}

fn partition_coverage(partition: ImprovementPartition, first: u64, last: u64) -> PartitionCoverage {
    let (from, to) = partition.window();
    let (start, end) = partition.unix_window();
    let overlap_start = first.max(start);
    let overlap_end = (last + 1).min(end);
    let covered = overlap_start < overlap_end;
    let overlap_days = if covered {
        (overlap_end - overlap_start).div_ceil(86_400)
    } else {
        0
    };
    PartitionCoverage {
        partition,
        from: from.to_owned(),
        to: to.to_owned(),
        overlap_from: covered.then(|| clock::rfc3339(overlap_start)),
        overlap_to: covered.then(|| clock::rfc3339(overlap_end)),
        overlap_days,
        covered,
    }
}
