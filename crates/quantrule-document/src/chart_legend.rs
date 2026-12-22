//! Chart legend wrapping and grayscale series styles.

use crate::document::{ChartPanel, ChartSeries, ChartTone};
use crate::text::FontMetrics;

#[derive(Debug, Clone)]
pub(crate) struct LegendEntry {
    pub(crate) text: String,
    pub(crate) gray: f32,
    pub(crate) dash: Option<Vec<f32>>,
    pub(crate) width: f32,
    pub(crate) mark: bool,
}

pub(crate) fn legend_rows(metrics: &FontMetrics, panel: &ChartPanel) -> Vec<Vec<LegendEntry>> {
    let mut entries = Vec::new();
    for (series_index, series) in panel.series.iter().enumerate() {
        let text = format!(
            "{}: {}",
            (b'A' + (series_index as u8 % 26)) as char,
            series.label
        );
        entries.push(LegendEntry {
            width: metrics.width(&text, 6.8, false) + 18.0,
            gray: tone_gray(series.tone),
            dash: line_dash(series_index, series),
            text,
            mark: false,
        });
    }
    if !panel.marks.is_empty() {
        let labels: Vec<String> = panel
            .marks
            .iter()
            .take(4)
            .map(|mark| mark.label.clone())
            .collect();
        let text = format!("marks: {}", labels.join(", "));
        entries.push(LegendEntry {
            width: metrics.width(&text, 6.8, false) + 10.0,
            gray: 85.0,
            dash: None,
            text,
            mark: true,
        });
    }
    let start_x = 46.0 + 4.0;
    let max_x = 595.28 - 40.0 * 2.0 - 4.0;
    let mut rows: Vec<Vec<LegendEntry>> = Vec::new();
    let mut current: Vec<LegendEntry> = Vec::new();
    let mut x = start_x;
    for entry in entries {
        if !current.is_empty() && x + entry.width > max_x {
            rows.push(std::mem::take(&mut current));
            x = start_x;
        }
        x += entry.width;
        current.push(entry);
    }
    if !current.is_empty() {
        rows.push(current);
    }
    rows
}

pub(crate) fn chart_panel_height(metrics: &FontMetrics, panel: &ChartPanel) -> f32 {
    let rows = legend_rows(metrics, panel).len();
    150.0 + rows.saturating_sub(1) as f32 * 10.0
}

pub(crate) fn tone_gray(tone: ChartTone) -> f32 {
    match tone {
        ChartTone::Ink => 35.0,
        ChartTone::Muted => 120.0,
        ChartTone::Positive => 70.0,
        ChartTone::Negative => 130.0,
        ChartTone::Caution => 95.0,
        ChartTone::Evaluation => 105.0,
    }
}

pub(crate) fn line_dash(index: usize, series: &ChartSeries) -> Option<Vec<f32>> {
    if series.dashed {
        Some(vec![3.5, 2.5])
    } else if index % 3 == 2 {
        Some(vec![5.0, 2.0])
    } else if index % 3 == 1 {
        Some(vec![2.0, 2.0])
    } else {
        None
    }
}
