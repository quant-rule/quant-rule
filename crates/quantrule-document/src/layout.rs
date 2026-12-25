//! Deterministic A4 pagination and drawing plan.

use crate::DocumentError;
use crate::chart_legend::{chart_panel_height, legend_rows, line_dash, tone_gray};
use crate::document::{Block, ChartBlock, ChartPanel, Document, Field, NoticeTone, Table, Unit};
use crate::format;
use crate::text::FontMetrics;

pub(crate) const PAGE_WIDTH: f32 = 595.28;
pub(crate) const PAGE_HEIGHT: f32 = 841.89;
const MARGIN_X: f32 = 40.0;
const CONTENT_WIDTH: f32 = PAGE_WIDTH - MARGIN_X * 2.0;
const MARGIN_TOP: f32 = 42.0;
const MARGIN_BOTTOM: f32 = 48.0;
pub(crate) const CONTENT_TOP: f32 = MARGIN_TOP + 14.0;
pub(crate) const CONTENT_BOTTOM: f32 = PAGE_HEIGHT - MARGIN_BOTTOM;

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

#[derive(Debug, Clone, Copy)]
struct TableStyle {
    font_size: f32,
    line_height: f32,
    pad: f32,
}

const TABLE_STYLE: TableStyle = TableStyle {
    font_size: 8.0,
    line_height: 10.6,
    pad: 3.2,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct BlockSpan {
    pub(crate) kind: &'static str,
    pub(crate) top: f32,
    pub(crate) bottom: f32,
    pub(crate) op_start: usize,
    pub(crate) op_end: usize,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Page {
    pub(crate) ops: Vec<DrawOp>,
    pub(crate) spans: Vec<BlockSpan>,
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
        page_content: false,
        pending_page_break: false,
    };
    layout.page_header();
    for (index, block) in document.blocks.iter().enumerate() {
        layout.block(block, document.blocks.get(index + 1))?;
    }
    if layout.page_content || layout.pages.is_empty() {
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
    page_content: bool,
    pending_page_break: bool,
}

impl Layout<'_> {
    fn new_page(&mut self) {
        let finished = std::mem::take(&mut self.current);
        self.pages.push(finished);
        self.page_index += 1;
        self.y = MARGIN_TOP + 14.0;
        self.page_content = false;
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

    fn block(&mut self, block: &Block, next: Option<&Block>) -> Result<(), DocumentError> {
        let kind = match block {
            Block::Section(_) => "section",
            Block::Paragraph(_) => "paragraph",
            Block::Notice { .. } => "notice",
            Block::KeyValues { .. } => "key_values",
            Block::Table(_) => "table",
            Block::Chart(_) => "chart",
            Block::PageBreak => "page_break",
        };
        if kind == "page_break" {
            // Defer the break until a following content block exists so a
            // trailing or leading break cannot create a header-only page.
            if self.page_content {
                self.pending_page_break = true;
            }
            return Ok(());
        }
        if self.pending_page_break {
            self.pending_page_break = false;
            if self.page_content {
                self.new_page();
            }
        }
        let start_page = self.pages.len();
        let start_y = self.y;
        let start_ops = self.current.ops.len();
        match block {
            Block::Section(title) => self.section(title, next),
            Block::Paragraph(text) => self.paragraph(text),
            Block::Notice { tone, text } => self.notice(*tone, text),
            Block::KeyValues { title, rows } => {
                if let Some(title) = title {
                    let start = self.subheading_height()
                        + rows.first().map_or(0.0, |row| self.key_value_height(row))
                        + 4.0;
                    self.ensure(start);
                    self.subheading(title);
                }
                self.key_values_inner(rows);
            }
            Block::Table(table) => self.table(table),
            Block::Chart(chart) => self.chart(chart),
            Block::PageBreak => {}
        }
        if self.pages.len() != start_page || self.current.ops.len() > start_ops {
            self.page_content = true;
        }
        if self.pages.len() == start_page {
            if self.current.ops.len() > start_ops {
                self.current.spans.push(BlockSpan {
                    kind,
                    top: start_y,
                    bottom: self.y.min(CONTENT_BOTTOM),
                    op_start: start_ops,
                    op_end: self.current.ops.len(),
                });
            }
        } else {
            if let Some(page) = self.pages.get_mut(start_page)
                && page.ops.len() > start_ops
            {
                let end = page.ops.len();
                page.spans.push(BlockSpan {
                    kind,
                    top: start_y,
                    bottom: CONTENT_BOTTOM,
                    op_start: start_ops,
                    op_end: end,
                });
            }
            for page in self.pages.iter_mut().skip(start_page + 1) {
                let end = page.ops.len();
                page.spans.push(BlockSpan {
                    kind,
                    top: CONTENT_TOP,
                    bottom: CONTENT_BOTTOM,
                    op_start: 0,
                    op_end: end,
                });
            }
            if !self.current.ops.is_empty() {
                self.current.spans.push(BlockSpan {
                    kind,
                    top: CONTENT_TOP,
                    bottom: self.y.min(CONTENT_BOTTOM),
                    op_start: 0,
                    op_end: self.current.ops.len(),
                });
            }
        }
        Ok(())
    }

    fn section(&mut self, title: &str, next: Option<&Block>) {
        let keep = next.map_or(0.0, |block| self.next_min_height(block));
        self.ensure(self.section_height() + keep);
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

    fn section_height(&self) -> f32 {
        33.0
    }

    fn subheading_height(&self) -> f32 {
        18.0
    }

    fn next_min_height(&self, block: &Block) -> f32 {
        match block {
            Block::Section(_) => self.section_height(),
            Block::Paragraph(text) => {
                if self
                    .metrics
                    .wrap(text, 9.2, false, CONTENT_WIDTH)
                    .is_empty()
                {
                    0.0
                } else {
                    12.5
                }
            }
            Block::Notice { text, .. } => self.notice_height(text) + 7.0,
            Block::KeyValues { title, rows } => {
                let heading = if title.is_some() {
                    self.subheading_height()
                } else {
                    0.0
                };
                heading + rows.first().map_or(0.0, |row| self.key_value_height(row))
            }
            Block::Table(table) => self.table_start_height(table),
            Block::Chart(chart) => self.chart_reserve_height(chart),
            Block::PageBreak => 0.0,
        }
    }

    fn subheading(&mut self, title: &str) {
        self.ensure(self.subheading_height());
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
        self.y = (self.y + 4.0).min(CONTENT_BOTTOM);
    }

    fn paragraph_height(&self, text: &str) -> f32 {
        self.metrics.wrap(text, 9.2, false, CONTENT_WIDTH).len() as f32 * 12.5 + 4.0
    }

    fn notice_height(&self, text: &str) -> f32 {
        self.metrics
            .wrap(text, 9.0, false, CONTENT_WIDTH - 14.0)
            .len() as f32
            * 12.0
            + 10.0
    }

    fn notice(&mut self, tone: NoticeTone, text: &str) {
        let lines = self.metrics.wrap(text, 9.0, false, CONTENT_WIDTH - 14.0);
        let height = self.notice_height(text);
        self.ensure(height + 7.0);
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
        self.y = (top + height + 7.0).min(CONTENT_BOTTOM);
    }

    fn key_value_label_width(&self) -> f32 {
        150.0_f32.min(CONTENT_WIDTH * 0.36)
    }

    fn key_value_height(&self, row: &Field) -> f32 {
        let label_width = self.key_value_label_width();
        let value_width = CONTENT_WIDTH - label_width - 6.0;
        let labels = self.metrics.wrap(&row.label, 8.2, true, label_width);
        let values = self.metrics.wrap(&row.value, 8.8, false, value_width);
        labels.len().max(values.len()) as f32 * 11.6 + 3.0
    }

    fn key_values_inner(&mut self, rows: &[Field]) {
        let label_width = self.key_value_label_width();
        let value_width = CONTENT_WIDTH - label_width - 6.0;
        for row in rows {
            let labels = self.metrics.wrap(&row.label, 8.2, true, label_width);
            let values = self.metrics.wrap(&row.value, 8.8, false, value_width);
            let height = self.key_value_height(row);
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
        self.y = (self.y + 4.0).min(CONTENT_BOTTOM);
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

    fn header_layout(
        &self,
        table: &Table,
        widths: &[f32],
        style: TableStyle,
    ) -> (Vec<Vec<String>>, f32) {
        let mut header_lines = Vec::new();
        let mut max_lines = 1usize;
        for (index, column) in table.columns.iter().enumerate() {
            let lines = self.metrics.wrap(
                column,
                style.font_size,
                true,
                widths[index] - style.pad * 2.0,
            );
            max_lines = max_lines.max(lines.len());
            header_lines.push(lines);
        }
        (
            header_lines,
            max_lines as f32 * style.line_height + style.pad * 2.0,
        )
    }

    fn row_layout(
        &self,
        row: &[String],
        columns: usize,
        widths: &[f32],
        style: TableStyle,
    ) -> (Vec<Vec<String>>, f32) {
        let mut cell_lines = Vec::new();
        let mut max_lines = 1usize;
        for (index, width) in widths.iter().enumerate().take(columns) {
            let value = row.get(index).map_or("", String::as_str);
            let lines = self
                .metrics
                .wrap(value, style.font_size, false, width - style.pad * 2.0);
            max_lines = max_lines.max(lines.len());
            cell_lines.push(lines);
        }
        (
            cell_lines,
            max_lines as f32 * style.line_height + style.pad * 2.0,
        )
    }

    fn table_start_height(&self, table: &Table) -> f32 {
        if table.columns.is_empty() {
            return if table.title.is_some() {
                self.subheading_height()
            } else {
                0.0
            };
        }
        let widths = self.column_widths(table);
        let (_, header_height) = self.header_layout(table, &widths, TABLE_STYLE);
        let first_row = table.rows.first().map_or(0.0, |row| {
            self.row_layout(row, table.columns.len(), &widths, TABLE_STYLE)
                .1
        });
        let title = if table.title.is_some() {
            self.subheading_height()
        } else {
            0.0
        };
        title + header_height + first_row
    }

    fn draw_table_header(
        &mut self,
        table: &Table,
        widths: &[f32],
        header_lines: &[Vec<String>],
        height: f32,
        style: TableStyle,
    ) {
        let top = self.y;
        self.rect(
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
                let y = top + style.pad + 8.0 + line_index as f32 * style.line_height;
                let text_x = if right {
                    x + widths[index] - style.pad - self.metrics.width(line, style.font_size, true)
                } else {
                    x + style.pad
                };
                self.text(text_x, y, line, style.font_size, true, 25);
            }
            if index > 0 {
                self.line(vec![(x, top), (x, top + height)], 165.0, 0.4, None);
            }
            x += widths[index];
        }
        self.y = top + height;
    }

    fn draw_table_row(
        &mut self,
        table: &Table,
        widths: &[f32],
        cell_lines: &[Vec<String>],
        height: f32,
        style: TableStyle,
    ) {
        let top = self.y;
        let mut x = MARGIN_X;
        for (index, lines) in cell_lines.iter().enumerate() {
            let right = table.align_right.get(index).copied().unwrap_or(false);
            for (line_index, line) in lines.iter().enumerate() {
                let y = top + style.pad + 8.0 + line_index as f32 * style.line_height;
                let text_x = if right {
                    x + widths[index] - style.pad - self.metrics.width(line, style.font_size, false)
                } else {
                    x + style.pad
                };
                self.text(text_x, y, line, style.font_size, false, 28);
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

    fn table(&mut self, table: &Table) {
        if table.columns.is_empty() {
            if let Some(title) = &table.title {
                self.subheading(title);
            }
            return;
        }
        let widths = self.column_widths(table);
        let style = TABLE_STYLE;
        let (header_lines, header_height) = self.header_layout(table, &widths, style);
        let first_row = table.rows.first().map_or((Vec::new(), 0.0), |row| {
            self.row_layout(row, table.columns.len(), &widths, style)
        });
        let title_height = if table.title.is_some() {
            self.subheading_height()
        } else {
            0.0
        };
        self.ensure(title_height + header_height + first_row.1);
        if let Some(title) = &table.title {
            self.subheading(title);
        }
        if table.rows.is_empty() {
            self.draw_table_header(table, &widths, &header_lines, header_height, style);
            self.y = (self.y + 7.0).min(CONTENT_BOTTOM);
            return;
        }
        let mut first = true;
        for row in &table.rows {
            let (cell_lines, height) = self.row_layout(row, table.columns.len(), &widths, style);
            if first {
                self.draw_table_header(table, &widths, &header_lines, header_height, style);
                self.draw_table_row(table, &widths, &cell_lines, height, style);
                first = false;
                continue;
            }
            if self.y + height > CONTENT_BOTTOM {
                self.new_page();
                self.draw_table_header(table, &widths, &header_lines, header_height, style);
            }
            self.draw_table_row(table, &widths, &cell_lines, height, style);
        }
        self.y = (self.y + 7.0).min(CONTENT_BOTTOM);
    }

    fn chart_header_height(&self, block: &ChartBlock) -> f32 {
        self.subheading_height()
            + block
                .note
                .as_deref()
                .map_or(0.0, |note| self.paragraph_height(note))
    }

    fn chart_reserve_height(&self, block: &ChartBlock) -> f32 {
        let header = self.subheading_height();
        let Some(chart) = &block.chart else {
            let reason = block
                .unavailable
                .clone()
                .unwrap_or_else(|| "Chart unavailable".to_owned());
            return header + self.notice_height(&format!("Chart unavailable: {reason}")) + 7.0;
        };
        let header = self.chart_header_height(block);
        let heights: Vec<f32> = chart
            .panels
            .iter()
            .map(|panel| chart_panel_height(&self.metrics, panel))
            .collect();
        let total = header + heights.iter().map(|height| height + 8.0).sum::<f32>();
        let capacity = CONTENT_BOTTOM - CONTENT_TOP;
        if total <= capacity {
            total
        } else {
            header + heights.first().copied().unwrap_or(0.0) + 8.0
        }
    }

    fn chart(&mut self, block: &ChartBlock) {
        let subheading = self.subheading_height();
        let Some(chart) = &block.chart else {
            let reason = block
                .unavailable
                .clone()
                .unwrap_or_else(|| "Chart unavailable".to_owned());
            let text = format!("Chart unavailable: {reason}");
            self.ensure(subheading + self.notice_height(&text) + 7.0);
            self.subheading(&block.title);
            self.notice(NoticeTone::Warning, &text);
            return;
        };
        let header_height = self.chart_header_height(block);
        let panel_heights: Vec<f32> = chart
            .panels
            .iter()
            .map(|panel| chart_panel_height(&self.metrics, panel))
            .collect();
        let total = header_height + panel_heights.iter().map(|height| height + 8.0).sum::<f32>();
        let capacity = CONTENT_BOTTOM - CONTENT_TOP;
        let reserve = if total <= capacity {
            total
        } else {
            header_height + panel_heights.first().copied().unwrap_or(0.0) + 8.0
        };
        self.ensure(reserve);
        self.subheading(&block.title);
        if let Some(note) = &block.note {
            self.paragraph(note);
        }
        for (index, (panel, height)) in chart.panels.iter().zip(panel_heights).enumerate() {
            if index > 0 {
                self.ensure(height + 8.0);
            }
            self.chart_panel(panel, height);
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
        let plot_bottom = top + 132.0;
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
        let rows = legend_rows(&self.metrics, panel);
        for (row_index, row) in rows.iter().enumerate() {
            let legend_y = top + 145.0 + row_index as f32 * 10.0;
            let mut legend_x = plot_left + 4.0;
            for entry in row {
                if entry.mark {
                    self.text(legend_x + 4.0, legend_y, &entry.text, 6.8, false, 85);
                } else {
                    self.line(
                        vec![
                            (legend_x, legend_y - 2.0),
                            (legend_x + 12.0, legend_y - 2.0),
                        ],
                        entry.gray,
                        1.1,
                        entry.dash.clone(),
                    );
                    self.text(legend_x + 15.0, legend_y, &entry.text, 6.8, false, 55);
                }
                legend_x += entry.width;
            }
        }
        self.y = (top + height + 8.0).min(CONTENT_BOTTOM);
    }
}

fn format_axis(value: f64, unit: Unit) -> String {
    match unit {
        Unit::Percent => format::percent(value),
        Unit::Currency => format::currency(value),
        Unit::Number => format::number(value),
    }
}
