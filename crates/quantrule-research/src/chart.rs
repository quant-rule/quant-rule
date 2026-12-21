//! Deterministic SVG primitives for run chart export.
//!
//! The renderer is presentation only. It draws the numbers it is given, with a
//! fixed viewBox, fixed formatting, and no font metrics or terminal state. The
//! same values produce the same bytes on every call.

use std::fmt::Write as _;

// Chart exports are dark in both workstation themes, matching app.css chart
// roles so an exported SVG and the on-screen chart are the same instrument.
const SURFACE: &str = "#0f0f0f";
const INK: &str = "#f2f2f0";
const MUTED: &str = "#a3a3a0";
const FAINT: &str = "#8a8a84";
const GRID: &str = "#2a2a2a";
const BLUE: &str = "#6ea8ff";
const YELLOW: &str = "#e3b341";
const GREEN: &str = "#3fb950";
const RED: &str = "#ff6b6b";
const ORANGE: &str = "#ff9e64";
const PURPLE: &str = "#c58af9";

/// One rendered chart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Svg {
    /// The complete SVG text.
    pub text: String,
}

fn header(title: &str, description: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 960 540\" role=\"img\" aria-labelledby=\"title desc\">\n\
         <title id=\"title\">{}</title>\n\
         <desc id=\"desc\">{}</desc>\n\
         <rect width=\"960\" height=\"540\" fill=\"{SURFACE}\"/>\n\
         <text x=\"32\" y=\"40\" font-family=\"monospace\" font-size=\"20\" font-weight=\"700\" fill=\"{INK}\">{}</text>\n\
         <text x=\"32\" y=\"62\" font-family=\"monospace\" font-size=\"12\" fill=\"{MUTED}\">{}</text>\n",
        escape(title),
        escape(description),
        escape(title),
        escape(description)
    )
}

fn footer(source: &str) -> String {
    format!(
        "<text x=\"32\" y=\"518\" font-family=\"monospace\" font-size=\"11\" fill=\"{FAINT}\">{}</text>\n</svg>\n",
        escape(source)
    )
}

/// Draw a line chart over an index x-axis.
#[must_use]
pub fn line(
    title: &str,
    description: &str,
    points: &[(f64, f64)],
    color: &str,
    source: &str,
) -> Svg {
    let mut text = header(title, description);
    let left = 72.0;
    let right = 928.0;
    let top = 100.0;
    let bottom = 456.0;
    let (min, max) = bounds(points.iter().map(|(_, y)| *y));
    let span = if max - min == 0.0 { 1.0 } else { max - min };
    let x = |index: usize| -> f64 {
        if points.len() <= 1 {
            (left + right) / 2.0
        } else {
            left + index as f64 * (right - left) / (points.len() - 1) as f64
        }
    };
    let y = |value: f64| top + (max - value) / span * (bottom - top);
    for step in 0..=4 {
        let value = min + span * step as f64 / 4.0;
        let y = y(value);
        let _ = writeln!(
            text,
            "<line x1=\"{left}\" y1=\"{y:.2}\" x2=\"{right}\" y2=\"{y:.2}\" stroke=\"{GRID}\"/>"
        );
        let _ = writeln!(
            text,
            "<text x=\"{:.2}\" y=\"{:.2}\" text-anchor=\"end\" font-family=\"monospace\" font-size=\"11\" fill=\"{MUTED}\">{}</text>",
            left - 8.0,
            y + 4.0,
            number(value)
        );
    }
    let path = points
        .iter()
        .enumerate()
        .map(|(index, (_, value))| {
            format!(
                "{}{:.2} {:.2}",
                if index == 0 { "M" } else { "L" },
                x(index),
                y(*value)
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    let _ = writeln!(
        text,
        "<path d=\"{path}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"2.5\"/>"
    );
    let _ = writeln!(
        text,
        "<line x1=\"{left}\" y1=\"{bottom}\" x2=\"{right}\" y2=\"{bottom}\" stroke=\"{INK}\"/>"
    );
    text.push_str(&footer(source));
    Svg { text }
}

/// One named line series: label, points, and colour.
pub type Series<'a> = (&'a str, &'a [(f64, f64)], &'a str);

/// Draw several line series over a shared y-axis.
///
/// Each series carries its own x-index mapping, so series of different lengths
/// remain comparable without resampling. The legend is drawn in the given
/// order, which keeps the output deterministic.
#[must_use]
pub fn multi_line(title: &str, description: &str, series: &[Series<'_>], source: &str) -> Svg {
    let mut text = header(title, description);
    let left = 72.0;
    let right = 928.0;
    let top = 112.0;
    let bottom = 456.0;
    let (min, max) = bounds(
        series
            .iter()
            .flat_map(|(_, points, _)| points.iter().map(|(_, y)| *y)),
    );
    let span = if max - min == 0.0 { 1.0 } else { max - min };
    let y = |value: f64| top + (max - value) / span * (bottom - top);
    for step in 0..=4 {
        let value = min + span * step as f64 / 4.0;
        let y = y(value);
        let _ = writeln!(
            text,
            "<line x1=\"{left}\" y1=\"{y:.2}\" x2=\"{right}\" y2=\"{y:.2}\" stroke=\"{GRID}\"/>"
        );
        let _ = writeln!(
            text,
            "<text x=\"{:.2}\" y=\"{:.2}\" text-anchor=\"end\" font-family=\"monospace\" font-size=\"11\" fill=\"{MUTED}\">{}</text>",
            left - 8.0,
            y + 4.0,
            number(value)
        );
    }
    for (index, (label, points, color)) in series.iter().enumerate() {
        let legend_x = 360.0 + index as f64 * 150.0;
        let _ = writeln!(
            text,
            "<line x1=\"{legend_x:.2}\" y1=\"86\" x2=\"{:.2}\" y2=\"86\" stroke=\"{color}\" stroke-width=\"2.5\"/>",
            legend_x + 22.0
        );
        let _ = writeln!(
            text,
            "<text x=\"{:.2}\" y=\"90\" font-family=\"monospace\" font-size=\"11\" fill=\"{INK}\">{}</text>",
            legend_x + 28.0,
            escape(label)
        );
        let path = points
            .iter()
            .enumerate()
            .map(|(point_index, (_, value))| {
                let x = if points.len() <= 1 {
                    (left + right) / 2.0
                } else {
                    left + point_index as f64 * (right - left) / (points.len() - 1) as f64
                };
                format!(
                    "{}{:.2} {:.2}",
                    if point_index == 0 { "M" } else { "L" },
                    x,
                    y(*value)
                )
            })
            .collect::<Vec<_>>()
            .join(" ");
        if !path.is_empty() {
            let _ = writeln!(
                text,
                "<path d=\"{path}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"2.5\"/>"
            );
        }
    }
    let _ = writeln!(
        text,
        "<line x1=\"{left}\" y1=\"{bottom}\" x2=\"{right}\" y2=\"{bottom}\" stroke=\"{INK}\"/>"
    );
    text.push_str(&footer(source));
    Svg { text }
}

/// Draw a horizontal bar chart.
#[must_use]
pub fn bars(
    title: &str,
    description: &str,
    labels: &[String],
    values: &[f64],
    color: &str,
    source: &str,
) -> Svg {
    let mut text = header(title, description);
    let left = 160.0;
    let right = 928.0;
    let top = 100.0;
    let bottom = 470.0;
    let max = values
        .iter()
        .map(|value| value.abs())
        .reduce(f64::max)
        .unwrap_or(1.0)
        .max(1e-9);
    let count = values.len().max(1);
    let row = (bottom - top) / count as f64;
    for (index, (label, value)) in labels.iter().zip(values).enumerate() {
        let y = top + index as f64 * row + row / 2.0;
        let bar = (value.abs() / max) * (right - left);
        let _ = writeln!(
            text,
            "<text x=\"{:.2}\" y=\"{:.2}\" text-anchor=\"end\" font-family=\"monospace\" font-size=\"11\" fill=\"{MUTED}\">{}</text>",
            left - 10.0,
            y + 4.0,
            escape(label)
        );
        let _ = writeln!(
            text,
            "<rect x=\"{left}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" fill=\"{color}\"/>",
            y - row * 0.28,
            bar,
            row * 0.56
        );
        let _ = writeln!(
            text,
            "<text x=\"{:.2}\" y=\"{:.2}\" font-family=\"monospace\" font-size=\"11\" fill=\"{INK}\">{}</text>",
            left + 6.0,
            y + 4.0,
            number(*value)
        );
    }
    text.push_str(&footer(source));
    Svg { text }
}

/// Draw a histogram of a finite sample.
#[must_use]
pub fn histogram(
    title: &str,
    description: &str,
    values: &[f64],
    bins: usize,
    color: &str,
    source: &str,
) -> Svg {
    if values.is_empty() || bins == 0 {
        return empty(title, "no observations", source);
    }
    let (min, max) = bounds(values.iter().copied());
    let span = if max - min == 0.0 { 1.0 } else { max - min };
    let mut counts = vec![0_u64; bins];
    for value in values {
        let index = (((value - min) / span) * bins as f64).floor() as usize;
        counts[index.min(bins - 1)] += 1;
    }
    let labels = (0..bins)
        .map(|index| {
            let value = min + span * (index as f64 + 0.5) / bins as f64;
            number(value)
        })
        .collect::<Vec<_>>();
    let values = counts.iter().map(|count| *count as f64).collect::<Vec<_>>();
    bars(title, description, &labels, &values, color, source)
}

/// Draw an empty chart with a reason.
#[must_use]
pub fn empty(title: &str, reason: &str, source: &str) -> Svg {
    let mut text = header(title, reason);
    let _ = writeln!(
        text,
        "<rect x=\"72\" y=\"180\" width=\"816\" height=\"200\" fill=\"none\" stroke=\"{GRID}\" stroke-dasharray=\"8 8\"/>"
    );
    let _ = writeln!(
        text,
        "<text x=\"480\" y=\"286\" text-anchor=\"middle\" font-family=\"monospace\" font-size=\"18\" fill=\"{MUTED}\">{}</text>",
        escape(reason)
    );
    text.push_str(&footer(source));
    Svg { text }
}

/// The standard chart colour for a role.
#[must_use]
pub fn color(role: &str) -> &'static str {
    match role {
        "positive" => GREEN,
        "negative" => RED,
        "cost" => ORANGE,
        "evaluation" => PURPLE,
        "caution" => YELLOW,
        "neutral" => MUTED,
        _ => BLUE,
    }
}

fn bounds(values: impl Iterator<Item = f64>) -> (f64, f64) {
    let mut min = f64::INFINITY;
    let mut max = f64::NEG_INFINITY;
    for value in values.filter(|value| value.is_finite()) {
        min = min.min(value);
        max = max.max(value);
    }
    if !min.is_finite() || !max.is_finite() {
        (0.0, 1.0)
    } else if min == max {
        (min - 0.5, max + 0.5)
    } else {
        (min, max)
    }
}

fn number(value: f64) -> String {
    if value.abs() >= 1_000.0 {
        format!("{value:.0}")
    } else if value.abs() >= 10.0 {
        format!("{value:.1}")
    } else {
        format!("{value:.3}")
    }
}

fn escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::{bars, empty, histogram, line, multi_line};

    #[test]
    fn a_line_is_deterministic_and_escaped() {
        let first = line(
            "Equity <run>",
            "source & notes",
            &[(0.0, 1.0), (1.0, 2.0)],
            super::BLUE,
            "run",
        );
        let second = line(
            "Equity <run>",
            "source & notes",
            &[(0.0, 1.0), (1.0, 2.0)],
            super::BLUE,
            "run",
        );
        assert_eq!(first, second);
        assert!(first.text.contains("Equity &lt;run&gt;"));
        assert!(first.text.contains("<path"));
    }

    #[test]
    fn multi_line_draws_each_series_and_its_legend() {
        let svg = multi_line(
            "Equity",
            "equity, peak, benchmark",
            &[
                ("Equity", &[(0.0, 100.0), (1.0, 101.0)], super::BLUE),
                ("Peak", &[(0.0, 100.0), (1.0, 101.0)], super::MUTED),
                ("Benchmark", &[(0.0, 99.0), (1.0, 100.0)], super::PURPLE),
            ],
            "run",
        );
        assert_eq!(svg.text.matches("<path").count(), 3);
        assert!(svg.text.contains(">Equity<"));
        assert!(svg.text.contains(">Peak<"));
        assert!(svg.text.contains(">Benchmark<"));
        assert!(svg.text.contains("<title id=\"title\">Equity</title>"));
    }

    #[test]
    fn an_empty_sample_has_a_reason() {
        let svg = histogram("Trades", "distribution", &[], 8, super::PURPLE, "run");
        assert!(svg.text.contains("no observations"));
        assert!(svg.text.contains("<svg"));
    }

    #[test]
    fn bars_and_empty_svg_are_valid_shapes() {
        let svg = bars(
            "Monthly",
            "returns",
            &["Jan".to_owned()],
            &[0.1],
            super::GREEN,
            "run",
        );
        assert!(svg.text.contains("<rect"));
        assert!(empty("Costs", "no data", "run").text.contains("no data"));
    }

    #[test]
    fn chart_exports_use_the_dark_palette() {
        let svg = line(
            "Equity",
            "dark export",
            &[(0.0, 1.0), (1.0, 2.0)],
            super::BLUE,
            "run",
        );
        assert!(svg.text.contains("fill=\"#0f0f0f\""));
        assert!(svg.text.contains("fill=\"#f2f2f0\""));
        assert!(svg.text.contains("stroke=\"#2a2a2a\""));
        assert!(svg.text.contains("stroke=\"#6ea8ff\""));
        assert!(!svg.text.contains("#f7f7f4"));
    }
}
