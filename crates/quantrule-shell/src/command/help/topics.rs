//! Reference topics for the shell help.
//!
//! The glossary and workflow selection guide are generated from the client
//! contract, so the shell help and the browser Help screen use one source.

use std::io::{self, Write};

use crate::command::generated;

/// Renders the precise-term glossary.
pub(super) fn render_glossary(writer: &mut impl Write) -> io::Result<()> {
    writeln!(writer, "{}", generated::GLOSSARY_TITLE)?;
    writeln!(writer)?;
    for (term, definition) in generated::GLOSSARY {
        writeln!(writer, "{term:<13} {definition}")?;
    }
    Ok(())
}

/// Writes one row of the workflow selection table.
///
/// The column widths are fixed so the rendered text does not depend on the
/// terminal, which keeps the help output deterministic.
fn workflow_row(
    writer: &mut impl Write,
    intention: &str,
    workflow: &str,
    start: &str,
) -> io::Result<()> {
    writeln!(writer, "  {intention:<42} {workflow:<26} {start}")
}

/// Renders the workflow selection guide.
pub(super) fn render_workflows(writer: &mut impl Write) -> io::Result<()> {
    writeln!(writer, "{}", generated::WORKFLOW_TITLE)?;
    writeln!(writer)?;
    writeln!(writer, "{}", generated::WORKFLOW_INTRO)?;
    writeln!(writer)?;
    workflow_row(writer, "If you want to...", "Workflow", "Start with")?;
    for (intention, workflow, start) in generated::WORKFLOWS {
        workflow_row(writer, intention, workflow, start)?;
    }
    Ok(())
}
