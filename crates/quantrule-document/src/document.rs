//! The domain-neutral document contract.

/// One labelled value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Field {
    /// Human label.
    pub label: String,
    /// Published value or explicit unavailable text.
    pub value: String,
}

/// One notice tone. Colour is always paired with an explicit label in the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeTone {
    /// Neutral information.
    Info,
    /// Warning or limitation.
    Warning,
    /// Error or refusal.
    Error,
    /// Positive state.
    Ok,
}

/// One table block.
#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    /// Optional title.
    pub title: Option<String>,
    /// Column headers.
    pub columns: Vec<String>,
    /// Row cells, each row matching `columns`.
    pub rows: Vec<Vec<String>>,
    /// Right-align flags per column.
    pub align_right: Vec<bool>,
    /// Relative column width weights; empty means equal widths.
    pub widths: Vec<f32>,
}

/// One chart series.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartSeries {
    /// Legend label.
    pub label: String,
    /// Published values; `None` is an explicit gap.
    pub values: Vec<Option<f64>>,
    /// Line tone.
    pub tone: ChartTone,
    /// Whether the line is dashed. Tone is never the only differentiator.
    pub dashed: bool,
}

/// Grayscale-friendly chart tones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChartTone {
    /// Primary dark ink.
    Ink,
    /// Secondary muted line.
    Muted,
    /// Positive series.
    Positive,
    /// Negative series.
    Negative,
    /// Caution series.
    Caution,
    /// Evaluation series.
    Evaluation,
}

/// One mark on a chart.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChartMark {
    /// Series index where the mark is drawn.
    pub index: usize,
    /// Short label such as `entry good long`.
    pub label: String,
}

/// One value unit for axis labels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unit {
    /// Plain number.
    Number,
    /// Fraction rendered as a percentage.
    Percent,
    /// Currency amount.
    Currency,
}

/// One chart panel with its own scale.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartPanel {
    /// Panel title.
    pub title: String,
    /// Unit for axis labels.
    pub unit: Unit,
    /// Series in draw and legend order.
    pub series: Vec<ChartSeries>,
    /// Horizontal reference levels.
    pub levels: Vec<f64>,
    /// Markers positioned by series index.
    pub marks: Vec<ChartMark>,
}

/// One chart figure with one or more panels.
#[derive(Debug, Clone, PartialEq)]
pub struct Chart {
    /// Panels stacked in order.
    pub panels: Vec<ChartPanel>,
}

/// One chart block, or an explicit unavailable statement.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartBlock {
    /// Figure title.
    pub title: String,
    /// Optional explanatory note.
    pub note: Option<String>,
    /// Chart when available.
    pub chart: Option<Chart>,
    /// Explicit unavailable reason when `chart` is `None`.
    pub unavailable: Option<String>,
}

/// One document block.
#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    /// Section heading.
    Section(String),
    /// Wrapped paragraph.
    Paragraph(String),
    /// Bordered notice with explicit tone.
    Notice {
        /// Notice tone.
        tone: NoticeTone,
        /// Notice text.
        text: String,
    },
    /// Labelled key/value rows.
    KeyValues {
        /// Optional heading.
        title: Option<String>,
        /// Rows in order.
        rows: Vec<Field>,
    },
    /// Table block.
    Table(Table),
    /// Chart block.
    Chart(ChartBlock),
    /// Force a page break before the next block.
    PageBreak,
}

/// One document ready for rendering.
#[derive(Debug, Clone, PartialEq)]
pub struct Document {
    /// Document schema token.
    pub schema: String,
    /// Main title.
    pub title: String,
    /// Optional subtitle.
    pub subtitle: Option<String>,
    /// Header fields on the first page.
    pub fields: Vec<Field>,
    /// Body blocks.
    pub blocks: Vec<Block>,
    /// Fixed footer note included on every page.
    pub footer: String,
}
