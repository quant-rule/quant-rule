//! Version report rendering.

use std::io::{self, Write};

use quantrule_api::VersionInfo;

/// Render what the gateway is and which contracts it speaks.
pub(crate) fn version(writer: &mut dyn Write, version: &VersionInfo) -> io::Result<()> {
    writeln!(writer, "product: {}", version.product)?;
    writeln!(writer, "api: {}", version.api)?;
    writeln!(
        writer,
        "image_digest: {}",
        version
            .image_digest
            .as_ref()
            .map_or_else(|| String::from("none"), ToString::to_string)
    )?;
    for (name, value) in &version.contracts {
        writeln!(writer, "contract {name}: {value}")?;
    }
    Ok(())
}
