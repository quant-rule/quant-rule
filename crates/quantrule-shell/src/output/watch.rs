//! Run-watch transition rendering.

use quantrule_api::{RunDetail, StageProgress};

/// The lines for the first observation or a changed observation.
pub(crate) fn run_watch_lines(previous: Option<&RunDetail>, current: &RunDetail) -> Vec<String> {
    let mut lines = Vec::new();
    if previous.is_none() {
        lines.push(format!("run_id: {}", current.run_id));
    }
    if previous.is_none_or(|old| old.status != current.status) {
        lines.push(format!("status: {}", current.status.as_str()));
    }
    if previous.is_none_or(|old| old.error != current.error)
        && let Some(error) = &current.error
    {
        lines.push(format!("error: {error}"));
    }
    for stage in &current.stages {
        let changed = previous
            .and_then(|old| old.stages.iter().find(|item| item.name == stage.name))
            .is_none_or(|old| old.state != stage.state || old.elapsed_ms != stage.elapsed_ms);
        if changed {
            lines.push(stage_line(stage));
        }
    }
    lines
}

fn stage_line(stage: &StageProgress) -> String {
    format!(
        "stage {}: {} {}",
        stage.name.as_str(),
        stage.state.as_str(),
        stage
            .elapsed_ms
            .map_or_else(|| String::from("-"), |value| format!("{value}ms"))
    )
}
