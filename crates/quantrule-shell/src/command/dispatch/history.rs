//! Runtime-history list, archive, and erase handlers.

use std::io::Write;

use quantrule_api::{
    DatasetRecord, DatasetSummary, EraseDatasetResponse, EraseReceipt, ImprovementRunSummary,
    RunSummary, SimulationEraseResponse, SimulationSummary, StageRunSummary,
};
use serde_json::{Value, json};

use super::path::with_query;
use crate::client::{Client, encode};
use crate::command::types::{GlobalOptions, HistoryKind};
use crate::error::RunError;
use crate::output;

pub(super) fn history_list(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    kind: HistoryKind,
    include_archived: bool,
    limit: Option<usize>,
) -> Result<(), RunError> {
    match kind {
        HistoryKind::Run => {
            let mut query = Vec::new();
            if include_archived {
                query.push(String::from("include_archived=true"));
            }
            if let Some(limit) = limit {
                query.push(format!("limit={limit}"));
            }
            let path = with_query("/runs", &query);
            let response = client.get(&path)?;
            let rows: Vec<RunSummary> = decode_json!(Vec<RunSummary>, response, &path);
            let view = Value::Array(rows.iter().map(run_row).collect());
            output::emit(globals.json, view, stdout, |writer| {
                output::history(writer, kind.as_str(), &rows, &[], &[], &[], &[])
            })
        }
        HistoryKind::Stage => {
            let mut query = Vec::new();
            if let Some(limit) = limit {
                query.push(format!("limit={limit}"));
            }
            let path = with_query("/stages/runs", &query);
            let response = client.get(&path)?;
            let rows: Vec<StageRunSummary> = decode_json!(Vec<StageRunSummary>, response, &path);
            let view = Value::Array(rows.iter().map(stage_row).collect());
            output::emit(globals.json, view, stdout, |writer| {
                output::history(writer, kind.as_str(), &[], &rows, &[], &[], &[])
            })
        }
        HistoryKind::Research => {
            let mut query = Vec::new();
            if include_archived {
                query.push(String::from("include_archived=true"));
            }
            if let Some(limit) = limit {
                query.push(format!("limit={limit}"));
            }
            let path = with_query("/research/runs", &query);
            let response = client.get(&path)?;
            let rows: Vec<ImprovementRunSummary> =
                decode_json!(Vec<ImprovementRunSummary>, response, &path);
            let view = Value::Array(rows.iter().map(research_row).collect());
            output::emit(globals.json, view, stdout, |writer| {
                output::history(writer, kind.as_str(), &[], &[], &rows, &[], &[])
            })
        }
        HistoryKind::Simulation => {
            let mut query = Vec::new();
            if include_archived {
                query.push(String::from("include_archived=true"));
            }
            if let Some(limit) = limit {
                query.push(format!("limit={limit}"));
            }
            let path = with_query("/simulation/runs", &query);
            let response = client.get(&path)?;
            let rows: Vec<SimulationSummary> =
                decode_json!(Vec<SimulationSummary>, response, &path);
            let view = Value::Array(rows.iter().map(simulation_row).collect());
            output::emit(globals.json, view, stdout, |writer| {
                output::history(writer, kind.as_str(), &[], &[], &[], &rows, &[])
            })
        }
        HistoryKind::Dataset => {
            let path = if include_archived {
                "/catalog/datasets?include_archived=true"
            } else {
                "/catalog/datasets"
            };
            let response = client.get(path)?;
            let mut rows: Vec<DatasetSummary> = decode_json!(Vec<DatasetSummary>, response, path);
            let effective_limit = limit.unwrap_or_else(history_default_limit);
            rows.truncate(effective_limit);
            let view = Value::Array(rows.iter().map(dataset_row).collect());
            output::emit(globals.json, view, stdout, |writer| {
                output::history(writer, kind.as_str(), &[], &[], &[], &[], &rows)
            })
        }
    }
}

/// The generated `history list --limit` default, so the shell dataset branch
/// caps at the same page size as the browser and the server-backed kinds.
fn history_default_limit() -> usize {
    crate::command::generated::command("history list")
        .and_then(|command| {
            command
                .options
                .iter()
                .find(|option| option.name == "limit")
                .and_then(|option| option.default)
        })
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(50)
}

pub(super) fn history_archive(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    kind: HistoryKind,
    id: &str,
    dry_run: bool,
) -> Result<(), RunError> {
    if dry_run {
        return output::emit(
            globals.json,
            history_action(kind.as_str(), id.to_owned(), true, None),
            stdout,
            |writer| output::dry_run(writer, "archive", kind.as_str(), id),
        );
    }
    let encoded = encode(id);
    match kind {
        HistoryKind::Run => {
            let path = format!("/runs/{encoded}/archive");
            let response = client.post_empty(&path)?;
            let row: RunSummary = decode_json!(RunSummary, response, &path);
            let view = history_action(kind.as_str(), row.run_id.to_string(), false, None);
            output::emit(globals.json, view, stdout, |writer| {
                output::archived(writer, kind.as_str(), id)
            })
        }
        HistoryKind::Research => {
            let path = format!("/research/runs/{encoded}/archive");
            let response = client.post_empty(&path)?;
            let row: ImprovementRunSummary = decode_json!(ImprovementRunSummary, response, &path);
            let view = history_action(kind.as_str(), row.improvement_id, false, None);
            output::emit(globals.json, view, stdout, |writer| {
                output::archived(writer, kind.as_str(), id)
            })
        }
        HistoryKind::Simulation => {
            let path = format!("/simulation/runs/{encoded}/archive");
            let response = client.post_empty(&path)?;
            let row: SimulationSummary = decode_json!(SimulationSummary, response, &path);
            let view = history_action(kind.as_str(), row.sim_id.to_string(), false, None);
            output::emit(globals.json, view, stdout, |writer| {
                output::archived(writer, kind.as_str(), id)
            })
        }
        HistoryKind::Dataset => {
            let path = format!("/catalog/datasets/{encoded}/archive");
            let response = client.post_empty(&path)?;
            let row: DatasetRecord = decode_json!(DatasetRecord, response, &path);
            let view = history_action(
                kind.as_str(),
                row.summary.data_version.to_string(),
                false,
                Some(row.summary.bytes),
            );
            output::emit(globals.json, view, stdout, |writer| {
                output::archived(writer, kind.as_str(), id)
            })
        }
        HistoryKind::Stage => Err(RunError::Usage(String::from(
            "a stage has no archive; use history erase",
        ))),
    }
}

pub(super) fn history_erase(
    client: &Client,
    globals: &GlobalOptions,
    stdout: &mut impl Write,
    kind: HistoryKind,
    id: &str,
    confirm: &str,
    dry_run: bool,
) -> Result<(), RunError> {
    if dry_run {
        return output::emit(
            globals.json,
            history_action(kind.as_str(), id.to_owned(), true, None),
            stdout,
            |writer| output::dry_run(writer, "erase", kind.as_str(), id),
        );
    }
    let encoded = encode(id);
    match kind {
        HistoryKind::Run => {
            let path = format!("/runs/{encoded}?confirm={}", encode(confirm));
            let response = client.delete_empty(&path)?;
            let receipt: EraseReceipt = decode_json!(EraseReceipt, response, &path);
            let view = history_action(
                kind.as_str(),
                receipt.record_id.clone(),
                false,
                Some(receipt.bytes),
            );
            output::emit(globals.json, view, stdout, |writer| {
                output::erased(writer, kind.as_str(), id, receipt.bytes)
            })
        }
        HistoryKind::Research => {
            let path = format!("/research/runs/{encoded}?confirm={}", encode(confirm));
            let response = client.delete_empty(&path)?;
            let receipt: EraseReceipt = decode_json!(EraseReceipt, response, &path);
            let view = history_action(
                kind.as_str(),
                receipt.record_id.clone(),
                false,
                Some(receipt.bytes),
            );
            output::emit(globals.json, view, stdout, |writer| {
                output::erased(writer, kind.as_str(), id, receipt.bytes)
            })
        }
        HistoryKind::Simulation => {
            let path = format!("/simulation/runs/{encoded}?confirm={}", encode(confirm));
            let response = client.delete_empty(&path)?;
            let receipt: SimulationEraseResponse =
                decode_json!(SimulationEraseResponse, response, &path);
            let view = history_action(kind.as_str(), receipt.sim_id.to_string(), false, None);
            output::emit(globals.json, view, stdout, |writer| {
                output::erased_unknown(writer, kind.as_str(), &receipt.sim_id.0)
            })
        }
        HistoryKind::Dataset => {
            let path = format!("/catalog/datasets/{encoded}?confirm={}", encode(confirm));
            let response = client.delete_empty(&path)?;
            let receipt: EraseDatasetResponse = decode_json!(EraseDatasetResponse, response, &path);
            let view = history_action(
                kind.as_str(),
                receipt.data_version.to_string(),
                false,
                Some(receipt.bytes),
            );
            output::emit(globals.json, view, stdout, |writer| {
                output::erased(
                    writer,
                    kind.as_str(),
                    &receipt.data_version.to_string(),
                    receipt.bytes,
                )
            })
        }
        HistoryKind::Stage => {
            let path = format!("/stages/runs/{encoded}");
            // The stage delete route answers 204 with no body. Decoding it as a
            // StageRunSummary reports failure after a successful delete.
            let _ = client.delete_empty(&path)?;
            let view = history_action(kind.as_str(), id.to_owned(), false, None);
            output::emit(globals.json, view, stdout, |writer| {
                output::erased_unknown(writer, kind.as_str(), id)
            })
        }
    }
}

fn run_row(row: &RunSummary) -> Value {
    history_row(
        "run",
        row.run_id.to_string(),
        row.status.as_str().to_owned(),
        Some(row.submitted_at.clone()),
        row.archived_at.clone(),
        None,
    )
}

fn stage_row(row: &StageRunSummary) -> Value {
    history_row(
        "stage",
        row.stage_run_id.to_string(),
        row.state.as_str().to_owned(),
        Some(row.submitted_at.clone()),
        None,
        None,
    )
}

fn research_row(row: &ImprovementRunSummary) -> Value {
    history_row(
        "research",
        row.improvement_id.clone(),
        row.state.as_str().to_owned(),
        Some(row.created_at.clone()),
        row.archived_at.clone(),
        None,
    )
}

fn simulation_row(row: &SimulationSummary) -> Value {
    history_row(
        "simulation",
        row.sim_id.to_string(),
        super::simulation::simulation_status(row.status).to_owned(),
        None,
        row.archived_at.clone(),
        None,
    )
}

fn dataset_row(row: &DatasetSummary) -> Value {
    history_row(
        "dataset",
        row.data_version.to_string(),
        row.name.clone(),
        None,
        row.archived_at.clone(),
        Some(row.bytes),
    )
}

fn history_row(
    kind: &str,
    id: String,
    state: String,
    timestamp: Option<String>,
    archived_at: Option<String>,
    bytes: Option<u64>,
) -> Value {
    json!({
        "kind": kind,
        "id": id,
        "state": state,
        "timestamp": timestamp,
        "archived_at": archived_at,
        "bytes": bytes,
    })
}

fn history_action(kind: &str, id: String, dry_run: bool, bytes: Option<u64>) -> Value {
    json!({
        "kind": kind,
        "id": id,
        "dry_run": dry_run,
        "bytes": bytes,
    })
}
