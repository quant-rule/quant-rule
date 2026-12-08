//! Programme and charter rendering.

use std::io::{self, Write};

/// Render the read-only programme.
pub(crate) fn programme(
    writer: &mut dyn Write,
    programme: &quantrule_api::Programme,
) -> io::Result<()> {
    writeln!(writer, "programme_id: {}", programme.programme_id)?;
    writeln!(writer, "title: {}", programme.title)?;
    writeln!(writer, "status: {}", programme.status)?;
    writeln!(writer, "tier: {}", programme.tier.as_str())?;
    writeln!(writer, "premise: {}", programme.premise)?;
    writeln!(
        writer,
        "economic_rationale: {}",
        programme.economic_rationale
    )?;
    writeln!(writer, "frozen: {}", programme.frozen.join(","))?;
    writeln!(writer, "partitions: {}", programme.partitions.len())?;
    for partition in &programme.partitions {
        writeln!(
            writer,
            "partition {}: {}..{} use={}",
            partition.name, partition.from, partition.to, partition.use_case
        )?;
    }
    writeln!(
        writer,
        "budget: max_parallel_cells={} iteration_cap={} holdout={}",
        programme.budget.max_parallel_cells,
        programme.budget.iteration_cap,
        programme.budget.holdout
    )?;
    writeln!(writer, "cells: {}", programme.cells.len())?;
    for cell in &programme.cells {
        writeln!(
            writer,
            "cell {}: primary={} family={} hypothesis={}",
            cell.cell_id, cell.primary, cell.family, cell.hypothesis
        )?;
    }
    writeln!(writer, "charter: {}", programme.charter)?;
    writeln!(writer, "adr: {}", programme.adr)?;
    writeln!(
        writer,
        "iterations_used: {}",
        programme.links.iterations_used
    )?;
    writeln!(writer, "runs: {}", programme.links.runs.len())?;
    for run in &programme.links.runs {
        writeln!(
            writer,
            "{} state={} tier={} submitted={}",
            run.improvement_id,
            run.state.as_str(),
            run.tier.as_str(),
            run.submitted_at.as_deref().unwrap_or("none")
        )?;
    }
    writeln!(writer, "baselines: {}", programme.links.baselines.len())?;
    for baseline in &programme.links.baselines {
        writeln!(
            writer,
            "{} tier={} accepted_on={}",
            baseline.baseline_id,
            baseline.tier.as_str(),
            baseline.accepted_on
        )?;
    }
    Ok(())
}
