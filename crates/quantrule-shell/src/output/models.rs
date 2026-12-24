//! Text renderers for the model roster and selection read models.

use std::io::{self, Write};

use quantrule_api::{ElpmReportView, ModelPortfolioView, ModelSelectionView};

use super::labels_generated::unknown_code_label;

pub(crate) fn models(writer: &mut dyn Write, view: &ModelPortfolioView) -> io::Result<()> {
    writeln!(writer, "schema: {}", view.schema)?;
    writeln!(writer, "registry_version: {}", view.registry_version)?;
    writeln!(writer, "models: {}", view.models.len())?;
    for model in &view.models {
        writeln!(
            writer,
            "{} area={} executable={} indicators={} owned_events={} computation_inputs={} claims={} eligible_claims={}",
            model.line,
            model.area,
            model.executable,
            model.indicators.join(","),
            model.owned_events.join(","),
            model.computation_inputs.join(","),
            model.total_claims,
            model.eligible_claims
        )?;
        for claim in &model.claims {
            writeln!(
                writer,
                "  claim {} subject={} type={} grade={} acceptance={} predictive={} eligible={}",
                claim.claim_id,
                claim.subject,
                claim.claim_type,
                claim.trust_grade.as_deref().unwrap_or("none"),
                claim.acceptance_status,
                claim.predictive_status,
                claim.eligible
            )?;
        }
    }
    writeln!(writer, "baselines: {}", view.baselines.len())?;
    for baseline in &view.baselines {
        writeln!(
            writer,
            "{} tier={} accepted_on={} scope={}",
            baseline.baseline_id,
            baseline.tier.as_str(),
            baseline.accepted_on,
            baseline.scope
        )?;
    }
    Ok(())
}

pub(crate) fn model_selection(writer: &mut dyn Write, view: &ModelSelectionView) -> io::Result<()> {
    writeln!(writer, "schema: {}", view.schema)?;
    writeln!(writer, "config_id: {}", view.config_id)?;
    writeln!(
        writer,
        "strategy_id: {}",
        view.strategy_id.as_deref().unwrap_or("none")
    )?;
    writeln!(writer, "selection_digest: {}", view.selection_digest)?;
    writeln!(writer, "selected_models: {}", view.selected_models.len())?;
    for model in &view.selected_models {
        writeln!(
            writer,
            "{} owner={} executable={} baseline={} claims={} eligible_claims={} referenced={}",
            model.model_id,
            model.owner_model.as_deref().unwrap_or("unknown"),
            model.executable,
            model.baseline_ref,
            model.total_claims,
            model.eligible_claims,
            model.claim_ids.join(",")
        )?;
    }
    Ok(())
}

/// Print the shared ELPM report response deterministically.
pub(crate) fn elpm_report(writer: &mut dyn Write, view: &ElpmReportView) -> io::Result<()> {
    writeln!(writer, "schema: {}", view.schema)?;
    writeln!(writer, "model_version: {}", view.model_version)?;
    writeln!(writer, "data_version: {}", view.data_version)?;
    writeln!(
        writer,
        "timeframe: {} ({}s)",
        view.timeframe, view.timeframe_secs
    )?;
    writeln!(
        writer,
        "as_of: bar={} timestamp={}",
        view.as_of_bar_index, view.as_of_timestamp
    )?;
    writeln!(
        writer,
        "availability: {} unavailable_reason={} coverage={} reference_close={} window={}..{} lookback={}",
        if view.available {
            "available"
        } else {
            "unavailable"
        },
        view.unavailable_reason_code.map_or_else(
            || "none".to_owned(),
            |code| {
                unknown_code_label(
                    super::labels_generated::elpm_unavailable_reason_label(code),
                    code,
                )
            }
        ),
        view.distribution_coverage_code.map_or_else(
            || "none".to_owned(),
            |code| {
                unknown_code_label(
                    super::labels_generated::elpm_distribution_coverage_label(code),
                    code,
                )
            }
        ),
        view.reference_close
            .map_or_else(|| "none".to_owned(), |value| value.to_string()),
        view.window_start_bar_index
            .map_or_else(|| "none".to_owned(), |value| value.to_string()),
        view.window_end_bar_index
            .map_or_else(|| "none".to_owned(), |value| value.to_string()),
        view.lookback
    )?;
    writeln!(
        writer,
        "grid: k_min={} k_max={} anchor={} multiplier={} price_scale={} mass_scale={} boundaries={} bins={} hash={}",
        view.grid.k_min,
        view.grid.k_max,
        view.grid.anchor,
        view.grid.multiplier,
        view.grid.price_scale,
        view.grid.mass_scale,
        view.grid.boundary_count,
        view.grid.bin_count,
        view.grid.grid_hash
    )?;
    writeln!(writer, "readings: {}", view.readings.len())?;
    for field in &view.readings {
        writeln!(
            writer,
            "  {}={}",
            field.name,
            field.mass_units.as_deref().unwrap_or("none")
        )?;
    }
    writeln!(writer, "out_of_range: {}", view.out_of_range.len())?;
    for field in &view.out_of_range {
        writeln!(
            writer,
            "  {}={}",
            field.name,
            field.mass_units.as_deref().unwrap_or("none")
        )?;
    }
    writeln!(writer, "distribution: {}", view.distribution.len())?;
    for row in &view.distribution {
        writeln!(
            writer,
            "  side={} leverage={} price_bin_index={} pressure_mass_units={}",
            unknown_code_label(
                super::labels_generated::elpm_side_label(row.side_code),
                row.side_code,
            ),
            row.leverage_scenario_id,
            row.price_bin_index,
            row.pressure_mass_units
        )?;
    }
    writeln!(writer, "distribution_schema: {}", view.distribution_schema)?;
    Ok(())
}
