//! Deterministic A4 pagination and drawing plan.

use crate::DocumentError;
use crate::document::{
    Block, ChartBlock, ChartPanel, ChartSeries, ChartTone, Document, Field, NoticeTone, Table, Unit,
};
use crate::format;
use crate::text::FontMetrics;

pub(crate) const PAGE_WIDTH: f32 = 595.28;
pub(crate) const PAGE_HEIGHT: f32 = 841.89;
const MARGIN_X: f32 = 40.0;
const CONTENT_WIDTH: f32 = PAGE_WIDTH - MARGIN_X * 2.0;
const MARGIN_TOP: f32 = 42.0;
const MARGIN_BOTTOM: f32 = 48.0;
const CONTENT_BOTTOM: f32 = PAGE_HEIGHT - MARGIN_BOTTOM;

#[derive(Debug, Clone)]
pub(crate) enum DrawOp {
    Text {
        x: f32,
        y: f32,
        text: String,
        size: f32,
        bold: bool,
        gray: u8,
    },
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        fill: Option<u8>,
        stroke: Option<(u8, f32)>,
    },
    Line {
        points: Vec<(f32, f32)>,
        gray: u8,
        width: f32,
        dash: Option<Vec<f32>>,
    },
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Page {
    pub(crate) ops: Vec<DrawOp>,
}

pub(crate) fn layout(document: &Document) -> Result<Vec<Page>, DocumentError> {
    let metrics = FontMetrics::new()?;
    let mut layout = Layout {
        document,
        metrics,
        pages: Vec::new(),
        current: Page::default(),
        y: MARGIN_TOP,
        page_index: 0,
    };
    layout.page_header();
    for block in &document.blocks {
        layout.block(block)?;
    }
    if !layout.current.ops.is_empty() || layout.pages.is_empty() {
        layout.pages.push(layout.current);
    }
    let page_count = layout.pages.len();
    for (index, page) in layout.pages.iter_mut().enumerate() {
        let footer_y = PAGE_HEIGHT - 22.0;
        let label = format!("Page {} of {page_count}", index + 1);
        page.ops.push(DrawOp::Text {
            x: MARGIN_X,
            y: footer_y,
            text: document.footer.clone(),
            size: 7.0,
            bold: false,
            gray: 115,
        });
        let label_width = layout.metrics.width(&label, 7.0, false);
        page.ops.push(DrawOp::Text {
            x: PAGE_WIDTH - MARGIN_X - label_width,
            y: footer_y,
            text: label,
            size: 7.0,
            bold: false,
            gray: 115,
        });
    }
    Ok(layout.pages)
}

struct Layout<'a> {
    document: &'a Document,
    metrics: FontMetrics,
    pages: Vec<Page>,
    current: Page,
    y: f32,
    page_index: usize,
}

impl Layout<'_> {
    fn new_page(&mut self) {
        let finished = std::mem::take(&mut self.current);
        self.pages.push(finished);
        self.page_index += 1;
        self.y = MARGIN_TOP + 14.0;
        if self.page_index > 0 {
            let title = self.document.title.clone();
            let y = MARGIN_TOP - 8.0;
            self.text(MARGIN_X, y, &title, 8.0, true, 130);
            self.line(
                vec![
                    (MARGIN_X, MARGIN_TOP + 2.0),
                    (MARGIN_X + CONTENT_WIDTH, MARGIN_TOP + 2.0),
                ],
                205.0,
                0.5,
                None,
            );
        }
    }

    fn ensure(&mut self, height: f32) {
        if self.y + height > CONTENT_BOTTOM {
            self.new_page();
        }
    }

    fn text(&mut self, x: f32, y: f32, text: &str, size: f32, bold: bool, gray: u8) {
        self.current.ops.push(DrawOp::Text {
            x,
            y,
            text: text.to_owned(),
            size,
            bold,
            gray,
        });
    }

    fn rect(
        &mut self,
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        fill: Option<u8>,
        stroke: Option<(u8, f32)>,
    ) {
        self.current.ops.push(DrawOp::Rect {
            x,
            y,
            w,
            h,
            fill,
            stroke,
        });
    }

    fn line(&mut self, points: Vec<(f32, f32)>, gray: f32, width: f32, dash: Option<Vec<f32>>) {
        self.current.ops.push(DrawOp::Line {
            points,
            gray: gray.round() as u8,
            width,
            dash,
        });
    }

    fn page_header(&mut self) {
        self.y = MARGIN_TOP;
        let title = self.document.title.clone();
        self.text(MARGIN_X, self.y + 14.0, &title, 19.0, true, 20);
        self.y += 24.0;
        if let Some(subtitle) = &self.document.subtitle {
            let lines = self.metrics.wrap(subtitle, 9.5, false, CONTENT_WIDTH);
            for line in lines {
                self.text(MARGIN_X, self.y + 8.0, &line, 9.5, false, 90);
                self.y += 12.5;
            }
        }
        self.y += 4.0;
        if !self.document.fields.is_empty() {
            self.key_values_inner(&self.document.fields.clone());
        }
        self.line(
            vec![
                (MARGIN_X, self.y + 4.0),
                (MARGIN_X + CONTENT_WIDTH, self.y + 4.0),
            ],
            190.0,
            0.7,
            None,
        );
        self.y += 14.0;
    }

    fn block(&mut self, block: &Block) -> Result<(), DocumentError> {
        match block {
            Block::Section(title) => self.section(title),
            Block::Paragraph(text) => self.paragraph(text),
            Block::Notice { tone, text } => self.notice(*tone, text),
            Block::KeyValues { title, rows } => {
                if let Some(title) = title {
                    self.subheading(title);
                }
                self.key_values_inner(rows);
            }
            Block::Table(table) => self.table(table),
            Block::Chart(chart) => self.chart(chart),
            Block::PageBreak => {
                if !self.current.ops.is_empty() {
                    self.new_page();
                }
            }
        }
        Ok(())
    }

    fn section(&mut self, title: &str) {
        self.ensure(32.0);
        self.y += 10.0;
        self.text(MARGIN_X, self.y + 10.0, title, 13.0, true, 20);
        self.y += 17.0;
        self.line(
            vec![(MARGIN_X, self.y), (MARGIN_X + CONTENT_WIDTH, self.y)],
            205.0,
            0.5,
            None,
        );
        self.y += 6.0;
    }

    fn subheading(&mut self, title: &str) {
        self.ensure(22.0);
        self.y += 4.0;
        self.text(MARGIN_X, self.y + 8.0, title, 10.5, true, 35);
        self.y += 14.0;
    }

    fn paragraph(&mut self, text: &str) {
        let lines = self.metrics.wrap(text, 9.2, false, CONTENT_WIDTH);
        for line in lines {
            self.ensure(12.5);
            self.text(MARGIN_X, self.y + 8.5, &line, 9.2, false, 35);
            self.y += 12.5;
        }
        self.y += 4.0;
    }

    fn notice(&mut self, tone: NoticeTone, text: &str) {
        let lines = self.metrics.wrap(text, 9.0, false, CONTENT_WIDTH - 14.0);
        let height = lines.len() as f32 * 12.0 + 10.0;
        self.ensure(height + 6.0);
        let border = match tone {
            NoticeTone::Info => 110,
            NoticeTone::Warning => 85,
            NoticeTone::Error => 45,
            NoticeTone::Ok => 95,
        };
        let fill = match tone {
            NoticeTone::Info => 249,
            NoticeTone::Warning => 246,
            NoticeTone::Error => 248,
            NoticeTone::Ok => 248,
        };
        let top = self.y;
        self.rect(
            MARGIN_X,
            top,
            CONTENT_WIDTH,
            height,
            Some(fill),
            Some((border, 0.6)),
        );
        let mut line_y = top + 13.0;
        for line in lines {
            self.text(MARGIN_X + 7.0, line_y, &line, 9.0, false, 25);
            line_y += 12.0;
        }
        self.y = top + height + 7.0;
    }

    fn key_values_inner(&mut self, rows: &[Field]) {
        let label_width = 150.0_f32.min(CONTENT_WIDTH * 0.36);
        let value_width = CONTENT_WIDTH - label_width - 6.0;
        for row in rows {
            let labels = self.metrics.wrap(&row.label, 8.2, true, label_width);
            let values = self.metrics.wrap(&row.value, 8.8, false, value_width);
            let count = labels.len().max(values.len());
            let height = count as f32 * 11.6 + 3.0;
            self.ensure(height);
            let top = self.y;
            for (index, line) in labels.iter().enumerate() {
                self.text(
                    MARGIN_X,
                    top + 8.5 + index as f32 * 11.6,
                    line,
                    8.2,
                    true,
                    95,
                );
            }
            for (index, line) in values.iter().enumerate() {
                self.text(
                    MARGIN_X + label_width + 6.0,
                    top + 8.5 + index as f32 * 11.6,
                    line,
                    8.8,
                    false,
                    30,
                );
            }
            self.y = top + height;
            self.line(
                vec![(MARGIN_X, self.y), (MARGIN_X + CONTENT_WIDTH, self.y)],
                232.0,
                0.4,
                None,
            );
        }
        self.y += 4.0;
    }

    fn column_widths(&self, table: &Table) -> Vec<f32> {
        let count = table.columns.len().max(1);
        if table.widths.len() == count && table.widths.iter().all(|weight| *weight > 0.0) {
            let total: f32 = table.widths.iter().sum();
            return table
                .widths
                .iter()
                .map(|weight| CONTENT_WIDTH * weight / total)
                .collect();
        }
        vec![CONTENT_WIDTH / count as f32; count]
    }

    fn table(&mut self, table: &Table) {
        if let Some(title) = &table.title {
            self.subheading(title);
        }
        if table.columns.is_empty() {
            return;
        }
        let widths = self.column_widths(table);
        let font_size = 8.0;
        let line_height = 10.6;
        let pad = 3.2;
        let draw_header = |layout: &mut Self| {
            let mut header_lines: Vec<Vec<String>> = Vec::new();
            let mut max_lines = 1usize;
            for (index, column) in table.columns.iter().enumerate() {
                let lines = layout
                    .metrics
                    .wrap(column, font_size, true, widths[index] - pad * 2.0);
                max_lines = max_lines.max(lines.len());
                header_lines.push(lines);
            }
            let height = max_lines as f32 * line_height + pad * 2.0;
            layout.ensure(height);
            let top = layout.y;
            layout.rect(
                MARGIN_X,
                top,
                CONTENT_WIDTH,
                height,
                Some(232),
                Some((150, 0.5)),
            );
            let mut x = MARGIN_X;
            for (index, lines) in header_lines.iter().enumerate() {
                let right = table.align_right.get(index).copied().unwrap_or(false);
                for (line_index, line) in lines.iter().enumerate() {
                    let y = top + pad + 8.0 + line_index as f32 * line_height;
                    let text_x = if right {
                        x + widths[index] - pad - layout.metrics.width(line, font_size, true)
                    } else {
                        x + pad
                    };
                    layout.text(text_x, y, line, font_size, true, 25);
                }
                if index > 0 {
                    layout.line(vec![(x, top), (x, top + height)], 165.0, 0.4, None);
                }
                x += widths[index];
            }
            layout.y = top + height;
        };
        draw_header(self);
        for row in &table.rows {
            let mut cell_lines = Vec::new();
            let mut max_lines = 1usize;
            for (index, width) in widths.iter().enumerate().take(table.columns.len()) {
                let value = row.get(index).map_or("", String::as_str);
                let lines = self
                    .metrics
                    .wrap(value, font_size, false, width - pad * 2.0);
                max_lines = max_lines.max(lines.len());
                cell_lines.push(lines);
            }
            let height = max_lines as f32 * line_height + pad * 2.0;
            if self.y + height > CONTENT_BOTTOM {
                self.new_page();
                draw_header(self);
            }
            let top = self.y;
            let mut x = MARGIN_X;
            for (index, lines) in cell_lines.iter().enumerate() {
                let right = table.align_right.get(index).copied().unwrap_or(false);
                for (line_index, line) in lines.iter().enumerate() {
                    let y = top + pad + 8.0 + line_index as f32 * line_height;
                    let text_x = if right {
                        x + widths[index] - pad - self.metrics.width(line, font_size, false)
                    } else {
                        x + pad
                    };
                    self.text(text_x, y, line, font_size, false, 28);
                }
                x += widths[index];
            }
            self.y = top + height;
            self.line(
                vec![(MARGIN_X, self.y), (MARGIN_X + CONTENT_WIDTH, self.y)],
                205.0,
                0.4,
                None,
            );
        }
        self.y += 7.0;
    }

    fn chart(&mut self, block: &ChartBlock) {
        if let Some(note) = &block.note {
            self.subheading(&block.title);
            self.paragraph(note);
        } else {
            self.subheading(&block.title);
        }
        let Some(chart) = &block.chart else {
            let reason = block
                .unavailable
                .clone()
                .unwrap_or_else(|| "Chart unavailable".to_owned());
            self.notice(NoticeTone::Warning, &format!("Chart unavailable: {reason}"));
            return;
        };
        for panel in &chart.panels {
            let height = 150.0;
            self.ensure(height + 10.0);
            self.chart_panel(panel, height);
            self.y += 8.0;
        }
    }

    fn chart_panel(&mut self, panel: &ChartPanel, height: f32) {
        let top = self.y;
        self.rect(
            MARGIN_X,
            top,
            CONTENT_WIDTH,
            height,
            Some(252),
            Some((150, 0.5)),
        );
        self.text(MARGIN_X + 7.0, top + 12.0, &panel.title, 8.8, true, 25);
        let plot_left = MARGIN_X + 46.0;
        let plot_right = MARGIN_X + CONTENT_WIDTH - 8.0;
        let plot_top = top + 20.0;
        let plot_bottom = top + height - 18.0;
        let plot_width = (plot_right - plot_left).max(1.0);
        let plot_height = (plot_bottom - plot_top).max(1.0);
        let mut min = f64::INFINITY;
        let mut max = f64::NEG_INFINITY;
        for series in &panel.series {
            for value in series.values.iter().flatten() {
                if value.is_finite() {
                    min = min.min(*value);
                    max = max.max(*value);
                }
            }
        }
        for level in &panel.levels {
            if level.is_finite() {
                min = min.min(*level);
                max = max.max(*level);
            }
        }
        if !min.is_finite() || !max.is_finite() {
            min = 0.0;
            max = 1.0;
        }
        if (max - min).abs() < f64::EPSILON {
            min -= 1.0;
            max += 1.0;
        }
        let pad = (max - min) * 0.08;
        let min = min - pad;
        let max = max + pad;
        let span = max - min;
        let y_of = |value: f64| -> f32 {
            let ratio = ((max - value) / span).clamp(0.0, 1.0) as f32;
            plot_top + ratio * plot_height
        };
        for step in 0..=4 {
            let value = min + span * f64::from(step) / 4.0;
            let y = y_of(value);
            self.line(
                vec![(plot_left, y), (plot_right, y)],
                if step == 4 { 170.0 } else { 224.0 },
                0.4,
                None,
            );
            let label = format_axis(value, panel.unit);
            self.text(MARGIN_X + 4.0, y + 3.0, &label, 6.8, false, 95);
        }
        let max_points = panel
            .series
            .iter()
            .map(|series| series.values.len())
            .max()
            .unwrap_or(0)
            .max(1);
        let x_of = |index: usize| -> f32 {
            if max_points <= 1 {
                (plot_left + plot_right) / 2.0
            } else {
                plot_left + index as f32 * plot_width / (max_points - 1) as f32
            }
        };
        for level in &panel.levels {
            if level.is_finite() {
                let y = y_of(*level);
                self.line(
                    vec![(plot_left, y), (plot_right, y)],
                    110.0,
                    0.6,
                    Some(vec![3.0, 3.0]),
                );
            }
        }
        for (series_index, series) in panel.series.iter().enumerate() {
            let gray = tone_gray(series.tone);
            let mut points = Vec::new();
            for (index, value) in series.values.iter().enumerate() {
                if let Some(value) = value.filter(|value| value.is_finite()) {
                    points.push((x_of(index), y_of(value)));
                } else {
                    if points.len() >= 2 {
                        self.line(
                            std::mem::take(&mut points),
                            gray,
                            1.15,
                            line_dash(series_index, series),
                        );
                    } else {
                        points.clear();
                    }
                }
            }
            if points.len() >= 2 {
                self.line(points, gray, 1.15, line_dash(series_index, series));
            }
        }
        for mark in &panel.marks {
            if mark.index < max_points {
                let x = x_of(mark.index);
                self.line(
                    vec![(x, plot_top), (x, plot_bottom)],
                    120.0,
                    0.5,
                    Some(vec![1.5, 2.5]),
                );
            }
        }
        let legend_y = top + height - 5.0;
        let mut legend_x = plot_left + 4.0;
        for (series_index, series) in panel.series.iter().enumerate() {
            let gray = tone_gray(series.tone);
            let entry = format!(
                "{}: {}",
                (b'A' + (series_index as u8 % 26)) as char,
                series.label
            );
            let width = self.metrics.width(&entry, 6.8, false) + 18.0;
            if legend_x + width > MARGIN_X + CONTENT_WIDTH - 4.0 {
                break;
            }
            self.line(
                vec![
                    (legend_x, legend_y - 2.0),
                    (legend_x + 12.0, legend_y - 2.0),
                ],
                gray,
                1.1,
                line_dash(series_index, series),
            );
            self.text(legend_x + 15.0, legend_y, &entry, 6.8, false, 55);
            legend_x += width;
        }
        if !panel.marks.is_empty() && legend_x + 30.0 < MARGIN_X + CONTENT_WIDTH - 4.0 {
            let labels: Vec<String> = panel
                .marks
                .iter()
                .take(4)
                .map(|mark| mark.label.clone())
                .collect();
            let text = format!("marks: {}", labels.join(", "));
            self.text(legend_x + 4.0, legend_y, &text, 6.8, false, 85);
        }
    }
}

fn tone_gray(tone: ChartTone) -> f32 {
    match tone {
        ChartTone::Ink => 35.0,
        ChartTone::Muted => 120.0,
        ChartTone::Positive => 70.0,
        ChartTone::Negative => 130.0,
        ChartTone::Caution => 95.0,
        ChartTone::Evaluation => 105.0,
    }
}

fn line_dash(index: usize, series: &ChartSeries) -> Option<Vec<f32>> {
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

fn format_axis(value: f64, unit: Unit) -> String {
    match unit {
        Unit::Percent => format::percent(value),
        Unit::Currency => format::currency(value),
        Unit::Number => format::number(value),
    }
}
