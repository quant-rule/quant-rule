//! The run trades read model over `portfolio/trades.csv`.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use quantrule_api::{ErrorCode, RunState, RunTrade, RunTrades};
use serde::Deserialize;

use crate::routes::{ApiFailure, failure, request_profile};
use crate::state::EvidenceState;

use super::artifact;
use super::parse_run_id;

const TRADES_ARTIFACT: &str = "portfolio/trades.csv";
const DEFAULT_LIMIT: usize = 100;
const MAX_LIMIT: usize = 1000;

#[derive(Debug, Deserialize)]
pub(crate) struct TradesQuery {
    limit: Option<usize>,
}

/// Read one run's published closed trades.
pub(crate) async fn get_run_trades(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    query: Result<Query<TradesQuery>, QueryRejection>,
) -> Result<Json<RunTrades>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Query(query) =
        query.map_err(|_| failure(ErrorCode::RunInvalid, "the query is not a trades filter"))?;
    let id = parse_run_id(&id)?;
    let limit = query.limit.unwrap_or(DEFAULT_LIMIT);
    if limit == 0 || limit > MAX_LIMIT {
        return Err(failure(
            ErrorCode::RunInvalid,
            format!("--limit must be between 1 and {MAX_LIMIT}"),
        ));
    }
    let runs = state
        .runs
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no run store is configured"))?;
    let record = match runs.get(profile, id.clone()).await {
        Ok(Some(record)) => record,
        Ok(None) => {
            return Err(failure(
                ErrorCode::RunNotFound,
                format!("run {id} is unknown"),
            ));
        }
        Err(error) => return Err(failure(ErrorCode::Internal, error.to_string())),
    };
    let base = RunTrades {
        run_id: record.run_id.clone(),
        status: record.status,
        available: false,
        note: None,
        total: 0,
        limit,
        trades: Vec::new(),
    };
    if record.status != RunState::Succeeded {
        return Ok(Json(RunTrades {
            note: Some(format!("the run is {}", record.status.as_str())),
            ..base
        }));
    }
    let Some(bytes) = artifact::read(&state, &record, TRADES_ARTIFACT).await? else {
        return Ok(Json(RunTrades {
            note: Some(String::from("the run publishes no trades")),
            ..base
        }));
    };
    let (mut trades, total) = parse_trades(&bytes).map_err(|message| {
        failure(
            ErrorCode::Internal,
            format!("the published trades are invalid: {message}"),
        )
    })?;
    trades.truncate(limit);
    Ok(Json(RunTrades {
        available: true,
        total,
        trades,
        ..base
    }))
}

pub(super) fn parse_trades(bytes: &[u8]) -> Result<(Vec<RunTrade>, usize), String> {
    let text = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    let mut lines = text.lines().filter(|line| !line.is_empty());
    let header = lines
        .next()
        .ok_or_else(|| String::from("the artifact has no header"))?;
    const EXPECTED: &str = "trade_id,side,quantity,entry_bar,entry_time,entry_price,exit_bar,exit_time,exit_price,gross_pnl,execution_fees,commission,funding,net_pnl,return_fraction,hold_bars,exit_reason";
    if header != EXPECTED {
        return Err(format!("unexpected header: {header}"));
    }
    let mut trades = Vec::new();
    for (index, line) in lines.enumerate() {
        let fields: Vec<&str> = line.split(',').collect();
        if fields.len() != 17 {
            return Err(format!("row {} has {} fields", index + 2, fields.len()));
        }
        let side = fields[1];
        if side != "long" && side != "short" {
            return Err(format!("row {} has side {side}", index + 2));
        }
        let exit_reason = fields[16];
        if !matches!(exit_reason, "strategy" | "stop" | "target") {
            return Err(format!("row {} has exit reason {exit_reason}", index + 2));
        }
        let entry_time = time(fields[4], index + 2)?;
        let exit_time = time(fields[7], index + 2)?;
        trades.push(RunTrade {
            trade_id: number(fields[0], index + 2)?,
            side: side.to_owned(),
            quantity: number(fields[2], index + 2)?,
            entry_bar: number(fields[3], index + 2)?,
            entry_time,
            entry_price: number(fields[5], index + 2)?,
            exit_bar: number(fields[6], index + 2)?,
            exit_time,
            exit_price: number(fields[8], index + 2)?,
            gross_pnl: number(fields[9], index + 2)?,
            execution_fees: number(fields[10], index + 2)?,
            commission: number(fields[11], index + 2)?,
            funding: number(fields[12], index + 2)?,
            net_pnl: number(fields[13], index + 2)?,
            return_fraction: optional_number(fields[14], index + 2)?,
            hold_bars: number(fields[15], index + 2)?,
            exit_reason: exit_reason.to_owned(),
        });
    }
    Ok((trades.clone(), trades.len()))
}

fn number<T: std::str::FromStr>(value: &str, row: usize) -> Result<T, String> {
    value
        .parse()
        .map_err(|_| format!("row {row} has invalid number {value}"))
}

fn optional_number(value: &str, row: usize) -> Result<Option<f64>, String> {
    if value.is_empty() {
        Ok(None)
    } else {
        number(value, row).map(Some)
    }
}

fn time(value: &str, row: usize) -> Result<String, String> {
    let seconds: i64 = number(value, row)?;
    let seconds = u64::try_from(seconds).map_err(|_| format!("row {row} has a negative time"))?;
    Ok(quantrule_runtime::clock::rfc3339(seconds))
}
