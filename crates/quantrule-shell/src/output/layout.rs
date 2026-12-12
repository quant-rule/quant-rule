//! Structured terminal layout and semantic colour.
//!
//! The shell never queries the terminal width and never reads the clock. The
//! layout uses a fixed content width and a fixed palette, so the same command
//! with the same flags prints the same bytes. ANSI is emitted only when the
//! caller asks for it with `--color`.

use std::io::{self, Write};

/// The semantic colour role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Role {
    Positive,
    Negative,
    Caution,
    Info,
    Cost,
    Evaluation,
    Neutral,
}

/// The width of the content rule.
pub(crate) const WIDTH: usize = 78;

/// One styled writer.
pub(crate) struct Painter {
    color: bool,
}

impl Painter {
    /// Build a painter for the requested colour mode.
    pub(crate) fn new(color: bool) -> Self {
        Self { color }
    }

    fn code(role: Role) -> &'static str {
        match role {
            Role::Positive => "\x1b[38;5;34m",
            Role::Negative => "\x1b[38;5;160m",
            Role::Caution => "\x1b[38;5;220m",
            Role::Info => "\x1b[38;5;33m",
            Role::Cost => "\x1b[38;5;208m",
            Role::Evaluation => "\x1b[38;5;141m",
            Role::Neutral => "\x1b[38;5;244m",
        }
    }

    /// Paint one text fragment.
    pub(crate) fn paint(&self, role: Role, text: &str) -> String {
        if self.color {
            format!("{}{}\x1b[0m", Self::code(role), text)
        } else {
            text.to_owned()
        }
    }

    /// Print a breadcrumb header.
    pub(crate) fn breadcrumb(&self, writer: &mut dyn Write, parts: &[&str]) -> io::Result<()> {
        writeln!(writer, "{}", self.paint(Role::Neutral, &parts.join(" / ")))?;
        writeln!(writer, "{}", "─".repeat(WIDTH))?;
        Ok(())
    }

    /// Print one section heading.
    pub(crate) fn heading(&self, writer: &mut dyn Write, heading: &str) -> io::Result<()> {
        writeln!(writer)?;
        writeln!(writer, "{}", self.paint(Role::Info, heading))?;
        Ok(())
    }

    /// Print one status line with a semantic role.
    pub(crate) fn status(
        &self,
        writer: &mut dyn Write,
        label: &str,
        value: &str,
        role: Role,
    ) -> io::Result<()> {
        writeln!(writer, "  {:<20} {}", label, self.paint(role, value))
    }

    /// Print one key/value line.
    pub(crate) fn field(&self, writer: &mut dyn Write, label: &str, value: &str) -> io::Result<()> {
        writeln!(writer, "  {:<20} {}", label, value)
    }

    /// Print one footer navigation line.
    pub(crate) fn footer(
        &self,
        writer: &mut dyn Write,
        label: &str,
        value: &str,
    ) -> io::Result<()> {
        writeln!(
            writer,
            "{} {}",
            self.paint(Role::Neutral, &format!("{label:<7}")),
            value
        )
    }
}

/// Print the compact group strip for a screen-like view.
///
/// The active group carries `*`; the strip is plain ASCII so `--plain` and a
/// colourless terminal see the same orientation. It is not printed on every
/// command; the breadcrumb is the per-command location.
pub(crate) fn navigation_strip(writer: &mut dyn Write, active: &str) -> io::Result<()> {
    let mut parts = Vec::new();
    for group in crate::command::generated::NAVIGATION_GROUPS {
        let label = group.to_uppercase();
        if *group == active {
            parts.push(format!("[{label}*]"));
        } else {
            parts.push(format!("[{label}]"));
        }
    }
    writeln!(writer, "{}", parts.join(" "))
}

/// Print the shared rich header for one command.
pub(crate) fn header(
    writer: &mut dyn Write,
    family: &str,
    name: &str,
    profile: &str,
    color: bool,
) -> io::Result<()> {
    let paint = Painter::new(color);
    paint.breadcrumb(writer, &["QUANTRULE", family, name])?;
    paint.field(writer, "PROFILE", profile)
}

/// Print the shared rich footer for one command.
pub(crate) fn footer(writer: &mut dyn Write, name: &str, color: bool) -> io::Result<()> {
    let paint = Painter::new(color);
    let next = crate::command::generated::command(name)
        .and_then(|command| command.related.first())
        .map_or_else(|| String::from("none"), |next| format!("quantrule {next}"));
    paint.footer(writer, "NEXT", &next)?;
    paint.footer(writer, "HELP", &format!("help {name}"))
}

/// A deterministic Unicode sparkline for a numeric series.
pub(crate) fn sparkline(values: &[f64]) -> String {
    const BLOCKS: [char; 7] = ['▁', '▂', '▃', '▄', '▅', '▆', '▇'];
    let values: Vec<f64> = values
        .iter()
        .copied()
        .filter(|value| value.is_finite())
        .collect();
    if values.len() < 2 {
        return String::new();
    }
    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let span = max - min;
    values
        .iter()
        .map(|value| {
            let fraction = if span > 0.0 {
                (value - min) / span
            } else {
                0.5
            };
            BLOCKS[((fraction * 6.0).round() as usize).min(6)]
        })
        .collect()
}

/// A status glyph for a run state.
pub(crate) fn state_glyph(state: &str) -> &'static str {
    match state {
        "succeeded" => "✓",
        "failed" => "✗",
        "running" => "●",
        "queued" => "·",
        "cancelled" => "×",
        _ => "?",
    }
}

/// A semantic role for a run state.
pub(crate) fn state_role(state: &str) -> Role {
    match state {
        "succeeded" => Role::Positive,
        "failed" => Role::Negative,
        "running" | "queued" => Role::Caution,
        _ => Role::Neutral,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_navigation_strip_is_ascii_and_bounded() {
        let mut buffer = Vec::new();
        navigation_strip(&mut buffer, "Home").expect("strip");
        let text = String::from_utf8(buffer).expect("ASCII");
        assert!(text.is_ascii(), "{text}");
        assert!(text.trim_end().len() <= WIDTH, "{text}");
        for group in crate::command::generated::NAVIGATION_GROUPS {
            assert!(text.contains(&group.to_uppercase()), "{group}: {text}");
        }
        assert!(text.contains("[HOME*]"), "{text}");
    }
}
