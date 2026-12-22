//! Generic chart model helpers.

use crate::document::{Chart, ChartMark, ChartPanel, ChartSeries, ChartTone, Unit};

/// Build a single-series line panel.
#[must_use]
pub fn line_panel(
    title: &str,
    unit: Unit,
    label: &str,
    values: Vec<Option<f64>>,
    tone: ChartTone,
) -> ChartPanel {
    ChartPanel {
        title: title.to_owned(),
        unit,
        series: vec![ChartSeries {
            label: label.to_owned(),
            values,
            tone,
            dashed: false,
        }],
        levels: Vec::new(),
        marks: Vec::new(),
    }
}

/// Build a single-panel chart.
#[must_use]
pub fn single(panel: ChartPanel) -> Chart {
    Chart {
        panels: vec![panel],
    }
}

/// Add marks to one panel.
#[must_use]
pub fn with_marks(mut panel: ChartPanel, marks: Vec<ChartMark>) -> ChartPanel {
    panel.marks = marks;
    panel
}
