//! Operations retention report rendering.

use std::io::{self, Write};

use quantrule_api::OperationsReport;

/// Render the evidence service's retention and startup cleanup snapshot.
pub(crate) fn operations(writer: &mut dyn Write, report: &OperationsReport) -> io::Result<()> {
    writeln!(
        writer,
        "stage_retention_days: {}",
        report.stage_retention_days
    )?;
    writeln!(writer, "stage_store: {}", report.stage_store)?;
    match &report.last_cleanup {
        None => writeln!(writer, "last_cleanup: none")?,
        Some(cleanup) => {
            writeln!(
                writer,
                "last_cleanup_completed_utc: {}",
                cleanup.completed_utc
            )?;
            writeln!(writer, "stages_removed: {}", cleanup.stages_removed)?;
            writeln!(writer, "objects_removed: {}", cleanup.objects_removed)?;
            writeln!(
                writer,
                "last_cleanup_error: {}",
                cleanup.error.as_deref().unwrap_or("none")
            )?;
        }
    }
    Ok(())
}
