//! Text renderers for the model roster and selection read models.

use std::io::{self, Write};

use quantrule_api::{ModelPortfolioView, ModelSelectionView};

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
