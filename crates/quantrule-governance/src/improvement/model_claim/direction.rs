//! Direction and context claim evaluation.
//!
//! Predictions come from the claim's published source rather than a caller
//! supplied prediction stream: a signal event contributes its `direction_code`
//! at `available_bar_index`; an indicator-state direction claim contributes the
//! sign of its registered `source_column` at the prediction bar. Context claims
//! resolve their registered `target_claim` and condition its prediction stream
//! with the declared state gate.

use serde_json::{Map, Value, json};

use super::{Args, Claim, SCHEMA, claim_loader, event_code, model_prediction, store};

pub(super) fn evaluate(claim: &Claim, args: &Args) -> Result<Value, String> {
    let direction_out = args.out.join("direction");
    let mut prediction_args = Vec::new();
    for (label, path) in &args.bundles {
        prediction_args.push("--bundle".to_owned());
        prediction_args.push(format!("{label}={}", path.display()));
    }
    let prediction_source = prediction_source(claim, args, &mut prediction_args)?;
    prediction_args.extend([
        "--spec-id".to_owned(),
        claim.id.clone(),
        "--family".to_owned(),
        claim.claim_type.clone(),
        "--partition".to_owned(),
        args.partition.clone(),
        "--horizon".to_owned(),
        claim.horizon.to_string(),
        "--outcome".to_owned(),
        "barrier".to_owned(),
        "--target-atr".to_owned(),
        claim.target_atr.unwrap_or(1.0).to_string(),
        "--stop-atr".to_owned(),
        claim.stop_atr.unwrap_or(1.0).to_string(),
        "--cost-bps".to_owned(),
        args.cost_bps.to_string(),
        "--primary-cells".to_owned(),
        args.primary_cells.to_string(),
        "--seed".to_owned(),
        args.seed.to_string(),
        "--random-draws".to_owned(),
        args.random_draws.to_string(),
        "--shuffle-draws".to_owned(),
        args.shuffle_draws.to_string(),
        "--min-instruments".to_owned(),
        args.min_instruments.to_string(),
        "--out".to_owned(),
        direction_out.display().to_string(),
    ]);
    if let Some(start) = &args.split_start {
        prediction_args.push("--split-start".to_owned());
        prediction_args.push(start.clone());
    }
    if let Some(end) = &args.split_end {
        prediction_args.push("--split-end".to_owned());
        prediction_args.push(end.clone());
    }
    if let Some(timeframe) = args.timeframe {
        prediction_args.push("--timeframe".to_owned());
        prediction_args.push(timeframe.to_string());
    }
    if claim.claim_type == "context" {
        let state = state_gate(claim)?;
        let state_path = args.out.join("state.json");
        store::write_json(&state_path, &state)?;
        prediction_args.push("--state-file".to_owned());
        prediction_args.push(state_path.display().to_string());
    }
    model_prediction::run(&prediction_args)?;
    let result = store::read_json(&direction_out.join("model_prediction.json"))?;
    let metrics = &result["metrics"];
    let (effect, effect_lcb) = if claim.claim_type == "context" {
        (result["state_increment"].clone(), Value::Null)
    } else {
        (metrics["lift"].clone(), metrics["lift_lcb"].clone())
    };
    Ok(json!({
        "schema": SCHEMA,
        "claim_id": claim.id,
        "claim_type": claim.claim_type,
        "metric": claim.metric,
        "baseline": claim.baseline,
        "target_claim": claim.target_claim,
        "prediction_source": prediction_source,
        "partition": args.partition,
        "horizon_bars": claim.horizon,
        "target_atr": claim.target_atr,
        "stop_atr": claim.stop_atr,
        "cost_bps": args.cost_bps,
        "seed": args.seed,
        "alpha": 0.05,
        "primary_cells": args.primary_cells,
        "corrected_alpha": 0.05 / args.primary_cells as f64,
        "n": metrics["n"],
        "clusters": metrics["clusters"],
        "effect": effect,
        "effect_lcb": effect_lcb,
        "state_lift": metrics["lift"],
        "state_lift_lcb": metrics["lift_lcb"],
        "unconditional_lift": result["unconditional_metrics"]["lift"],
        "state_increment": result["state_increment"],
        "controls": {
            "random_p": metrics["random_p"],
            "shuffle_p": metrics["shuffle_p"],
            "random_valid_draws": metrics["random_valid_draws"],
            "random_exceedances": metrics["random_exceedances"],
            "random_min_attainable_p": metrics["random_min_attainable_p"],
            "random_at_resolution_boundary": metrics["random_at_resolution_boundary"],
            "shuffle_valid_draws": metrics["shuffle_valid_draws"],
            "shuffle_exceedances": metrics["shuffle_exceedances"],
            "shuffle_min_attainable_p": metrics["shuffle_min_attainable_p"],
            "shuffle_at_resolution_boundary": metrics["shuffle_at_resolution_boundary"],
            "back_lag_lift": metrics["back_lag_lift"],
            "random_draws": result["random_draws"],
            "random_draws_requested": result["random_draws_requested"],
            "shuffle_draws": result["shuffle_draws"],
            "shuffle_draws_requested": result["shuffle_draws_requested"]
        },
        "instruments": metrics["instruments"],
        "folds": metrics["folds"],
        "verdict": result["verdict"],
        "campaign_verdict": result["verdict"],
        "result": result,
        "limitations": [
            "Direction/context evaluation reuses the registered model-prediction barrier evaluator.",
            "Event predictions use direction_code at available_bar_index; indicator predictions use the sign of the registered reading.",
            "Context claims resolve target_claim to its registered event or indicator prediction source.",
            "No execution, position sizing, or P&L is evaluated."
        ]
    }))
}

fn prediction_source(
    claim: &Claim,
    args: &Args,
    prediction_args: &mut Vec<String>,
) -> Result<String, String> {
    if claim.claim_type == "context" {
        let target_id = claim
            .target_claim
            .as_deref()
            .ok_or_else(|| format!("context claim {} has no target_claim", claim.id))?;
        let document = store::read_json(&args.claims)?;
        let target = claim_loader::load_claim_value(&document, target_id)?;
        let target_type = target
            .get("claim_type")
            .and_then(Value::as_str)
            .unwrap_or("");
        if target_type != "direction" {
            return Err(format!(
                "context claim {} target {target_id} must be a direction claim",
                claim.id
            ));
        }
        let kind = target.get("kind").and_then(Value::as_str).unwrap_or("");
        let subject = target.get("subject").and_then(Value::as_str).unwrap_or("");
        let source = configure_prediction_source(
            kind,
            subject,
            target.get("source_column").and_then(Value::as_str),
            args,
            prediction_args,
        )?;
        return Ok(format!("target_claim:{target_id}:{source}"));
    }
    configure_prediction_source(
        &claim.kind,
        &claim.subject,
        claim.source_column.as_deref(),
        args,
        prediction_args,
    )
}

fn configure_prediction_source(
    kind: &str,
    subject: &str,
    source_column: Option<&str>,
    args: &Args,
    prediction_args: &mut Vec<String>,
) -> Result<String, String> {
    match kind {
        "event" => {
            let code = event_code(&args.registry, subject)?;
            prediction_args.push("--prediction-event-code".to_owned());
            prediction_args.push(code.to_string());
            Ok(format!("event:{subject}"))
        }
        "indicator" => {
            let column = source_column
                .filter(|column| !column.trim().is_empty())
                .ok_or_else(|| {
                    format!("indicator direction source {subject} has no source_column")
                })?;
            prediction_args.push("--prediction-column".to_owned());
            prediction_args.push(column.to_owned());
            Ok(format!("reading:{column}"))
        }
        other => Err(format!("unsupported prediction source kind {other}")),
    }
}

fn state_gate(claim: &Claim) -> Result<Value, String> {
    if let Some(state_all) = &claim.state_all {
        let clauses = state_all
            .as_array()
            .filter(|clauses| !clauses.is_empty())
            .ok_or_else(|| format!("context claim {} has invalid state_all", claim.id))?;
        let mut all = Vec::new();
        for clause in clauses {
            let object = clause.as_object().ok_or_else(|| {
                format!(
                    "context claim {} state_all clause is not an object",
                    claim.id
                )
            })?;
            let column = object
                .get("column")
                .and_then(Value::as_str)
                .filter(|column| !column.trim().is_empty())
                .ok_or_else(|| {
                    format!("context claim {} state_all clause has no column", claim.id)
                })?;
            let mut out = Map::new();
            out.insert("column".to_owned(), json!(column));
            for key in [
                "values",
                "min",
                "max",
                "min_exclusive",
                "max_exclusive",
                "match_prediction",
                "oppose_prediction",
                "match_column",
                "oppose_column",
            ] {
                if let Some(value) = object.get(key) {
                    out.insert(key.to_owned(), value.clone());
                }
            }
            all.push(Value::Object(out));
        }
        return Ok(json!({"schema": "quantrule.model-state-gate/v1", "all": all}));
    }
    let column = claim
        .state_column
        .clone()
        .ok_or_else(|| format!("context claim {} has no state_column", claim.id))?;
    let mut clause = Map::new();
    clause.insert("column".to_owned(), json!(column));
    if let Some(values) = &claim.state_values {
        clause.insert("values".to_owned(), json!(values));
    } else {
        if let Some(minimum) = claim.state_min {
            clause.insert("min".to_owned(), json!(minimum));
        }
        if let Some(maximum) = claim.state_max {
            clause.insert("max".to_owned(), json!(maximum));
        }
    }
    Ok(json!({"schema": "quantrule.model-state-gate/v1", "all": [clause]}))
}
