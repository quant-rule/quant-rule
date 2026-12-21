//! The deterministic numbered simulation-chart SVG.
//!
//! The renderer takes the already-projected series and marks; it reads no
//! clock, filesystem, random source, or unordered collection. The marking
//! window and its context are one continuous slice of the bundle, so an
//! indicator line never restarts at a window edge. Every candle carries the
//! window bar the mark command accepts (`data-bar`), the bundle identity
//! (`data-absolute-bar`), its UTC time (`data-time`), and whether it is context
//! (`data-context`). A context candle has no mark position, so its `data-bar`
//! is the absolute identity instead.
//!
//! The SVG is presentation, not a measurement: it draws only the values the
//! service projects from the recorded bundle. It is the canonical download for
//! both clients.

use std::fmt::Write as _;

/// The chart's fixed viewBox width.
const WIDTH: f64 = 1200.0;
/// The chart's fixed viewBox height.
const HEIGHT: f64 = 800.0;
/// The left axis margin.
const LEFT: f64 = 72.0;
/// The right margin.
const RIGHT: f64 = 20.0;
/// The price plot top.
const PRICE_TOP: f64 = 72.0;
/// The price plot height.
const PRICE_HEIGHT: f64 = 410.0;
/// The volume plot top.
const VOLUME_TOP: f64 = 510.0;
/// The volume plot height.
const VOLUME_HEIGHT: f64 = 80.0;
/// The indicator panel top.
const PANEL_TOP: f64 = 612.0;
/// The indicator panel height.
const PANEL_HEIGHT: f64 = 104.0;
/// The bottom axis baseline.
const AXIS_BOTTOM: f64 = 752.0;

/// Embedded dark chart palette. A downloaded simulation SVG must read as the
/// same instrument without the application stylesheet, and matches app.css.
const STYLE: &str = "\
.background{fill:#0f0f0f}\
.title{fill:#f2f2f0;font-family:monospace;font-size:16px;font-weight:700}\
.legend{fill:#a3a3a0;font-family:monospace;font-size:11px}\
.grid{stroke:#2a2a2a;stroke-width:1}\
.plot-frame,.separator{stroke:#2a2a2a;stroke-width:1}\
.context-band{fill:#191919}\
.axis{fill:#a3a3a0;font-family:monospace;font-size:10px}\
.tick{stroke:#8a8a84;stroke-width:1}\
.panel{fill:#0f0f0f;stroke:#2a2a2a;stroke-width:1}\
.panel-title{fill:#a3a3a0;font-family:monospace;font-size:10px}\
.panel-line{fill:none;stroke:#6ea8ff;stroke-width:1.4}\
.wick{stroke:#8a8a84;stroke-width:1}\
.candle.marking.up .body{fill:#3fb950}\
.candle.marking.down .body{fill:#ff6b6b}\
.candle.context .body{fill:#2a2a2a}\
.candle.context .wick{stroke:#2a2a2a}\
.ema{fill:none;stroke-width:1.4}\
.ema.fast{stroke:#e3b341}\
.ema.mid{stroke:#6ea8ff}\
.ema.slow{stroke:#c58af9}\
.volume.marking{fill:#6ea8ff;opacity:0.35}\
.volume.context{fill:#3d3d3d;opacity:0.25}\
.level line{stroke:#8a8a84;stroke-width:1;stroke-dasharray:4 4}\
.level.scale-2 line{stroke-width:1.4;stroke-dasharray:none}\
.event circle{fill:#6ea8ff}\
.mark path{fill:#a3a3a0}\
.mark.good path{fill:#3fb950}\
.mark.bad path{fill:#ff6b6b}\
.mark.exit path{fill:#0f0f0f;stroke:#a3a3a0;stroke-width:1.5}\
.mark.exit.good path{stroke:#3fb950}\
.mark.exit.bad path{stroke:#ff6b6b}\
.axis.context{fill:#8a8a84}\
.empty{fill:#a3a3a0;font-family:monospace;font-size:14px}";

/// One candle in the rendered slice.
#[derive(Debug, Clone, PartialEq)]
pub struct Candle {
    /// The bundle bar identity.
    pub absolute_bar: u64,
    /// The mark-window position, absent for a context candle.
    pub window_bar: Option<u64>,
    /// The UTC bar open time.
    pub time: String,
    /// Open.
    pub open: f64,
    /// High.
    pub high: f64,
    /// Low.
    pub low: f64,
    /// Close.
    pub close: f64,
    /// Volume.
    pub volume: f64,
    /// The fast EMA.
    pub ema_fast: Option<f64>,
    /// The mid EMA.
    pub ema_mid: Option<f64>,
    /// The slow EMA.
    pub ema_slow: Option<f64>,
    /// The one indicator-panel value.
    pub panel: Option<f64>,
    /// Whether the candle is read-only context.
    pub context: bool,
    /// Whether the candle is inside the marking viewport.
    pub markable: bool,
}

/// One event marker, positioned by its index in the rendered candle slice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventMarker {
    /// The rendered candle index.
    pub candle_index: u64,
    /// The event code.
    pub event_code: u32,
    /// The event type code.
    pub event_type: u32,
    /// The direction code.
    pub direction_code: i32,
}

/// One confirmed level line, positioned by its rendered candle index.
#[derive(Debug, Clone, PartialEq)]
pub struct LevelLine {
    /// The rendered candle index.
    pub candle_index: u64,
    /// The price.
    pub price: f64,
    /// The kind code: -1 low, 0 mid, 1 high.
    pub kind_code: i32,
    /// The scale code.
    pub scale_code: i32,
    /// The reference code.
    pub reference_code: u64,
}

/// One mark, positioned by its mark-window bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkMarker {
    /// The mark-window bar.
    pub window_bar: u64,
    /// Entry or exit.
    pub action: String,
    /// Good, bad, or neutral.
    pub quality: String,
    /// Long or short.
    pub side: String,
    /// Human or oracle.
    pub origin: String,
}

/// The chart identity and ranges printed in the title and legend.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChartSpec {
    /// The simulation id.
    pub sim_id: String,
    /// The zero-based chart number.
    pub chart: u64,
    /// The bundle timeframe, in seconds.
    pub timeframe_secs: u64,
    /// The full selected window length, in bars.
    pub window_bars: u64,
    /// The displayed marking candles.
    pub candles: u64,
    /// The requested context margin, in bars.
    pub context_bars: u64,
    /// `human`, `oracle`, or `all`.
    pub origin: String,
    /// The first marking candle's bundle identity.
    pub marking_start_bar: u64,
    /// The last marking candle's bundle identity.
    pub marking_end_bar: u64,
    /// The first context candle's bundle identity, when one is drawn.
    pub context_start_bar: Option<u64>,
    /// The last context candle's bundle identity, when one is drawn.
    pub context_end_bar: Option<u64>,
    /// The index in `ChartData::candles` where the marking slice starts.
    pub marking_offset: usize,
    /// The mark-window position of the first displayed marking candle.
    pub window_bar_offset: u64,
}

/// The projected data the renderer draws.
#[derive(Debug, Clone, PartialEq)]
pub struct ChartData {
    /// The continuous candle slice, context first.
    pub candles: Vec<Candle>,
    /// The indicator-panel code.
    pub panel_code: u32,
    /// The event markers.
    pub events: Vec<EventMarker>,
    /// The level lines.
    pub levels: Vec<LevelLine>,
    /// The marks.
    pub marks: Vec<MarkMarker>,
}

/// Render the canonical SVG.
///
/// The result is a function of `spec` and `data` only. Events, levels, and
/// marks are sorted before drawing so a caller's order cannot change a byte.
#[must_use]
pub fn render(spec: &ChartSpec, data: &ChartData) -> String {
    let mut events = data.events.clone();
    events.sort_by_key(|event| {
        (
            event.candle_index,
            event.event_type,
            event.event_code,
            event.direction_code,
        )
    });
    let mut levels = data.levels.clone();
    levels.sort_by_key(|level| {
        (
            level.candle_index,
            level.kind_code,
            level.scale_code,
            level.reference_code,
            level.price.to_bits(),
        )
    });
    let mut marks = data.marks.clone();
    marks.sort_by_key(|mark| {
        (
            mark.window_bar,
            mark.action.clone(),
            mark.quality.clone(),
            mark.side.clone(),
            mark.origin.clone(),
        )
    });

    let count = data.candles.len();
    let plot_width = WIDTH - LEFT - RIGHT;
    let slot = if count == 0 {
        0.0
    } else {
        plot_width / count as f64
    };
    let (price_low, price_high) = price_domain(&data.candles, &levels);
    let price_y = |value: f64| {
        let span = price_high - price_low;
        if span <= 0.0 || !span.is_finite() {
            PRICE_TOP + PRICE_HEIGHT / 2.0
        } else {
            PRICE_TOP + ((price_high - value) / span) * PRICE_HEIGHT
        }
    };
    let volume_high = data
        .candles
        .iter()
        .map(|candle| candle.volume)
        .filter(|value| value.is_finite() && *value > 0.0)
        .fold(0.0_f64, f64::max);
    let volume_y = |value: f64| {
        if volume_high <= 0.0 || !value.is_finite() || value <= 0.0 {
            VOLUME_TOP + VOLUME_HEIGHT
        } else {
            VOLUME_TOP + VOLUME_HEIGHT - (value / volume_high) * VOLUME_HEIGHT
        }
    };
    let (panel_low, panel_high) = panel_domain(&data.candles);
    let panel_y = |value: f64| {
        let span = panel_high - panel_low;
        if span <= 0.0 || !span.is_finite() {
            PANEL_TOP + PANEL_HEIGHT / 2.0
        } else {
            PANEL_TOP + ((panel_high - value) / span) * PANEL_HEIGHT
        }
    };

    let mut out = String::with_capacity(16_384);
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    let _ = writeln!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {WIDTH:.0} {HEIGHT:.0}\" width=\"{WIDTH:.0}\" height=\"{HEIGHT:.0}\" role=\"img\" data-sim-id=\"{}\" data-chart=\"{}\" data-timeframe-secs=\"{}\" data-marking-start=\"{}\" data-marking-end=\"{}\" data-context-start=\"{}\" data-context-end=\"{}\">",
        escape(&spec.sim_id),
        spec.chart,
        spec.timeframe_secs,
        spec.marking_start_bar,
        spec.marking_end_bar,
        spec.context_start_bar
            .map_or_else(String::new, |bar| bar.to_string()),
        spec.context_end_bar
            .map_or_else(String::new, |bar| bar.to_string()),
    );
    let _ = writeln!(out, "<title>{}</title>", escape(&title(spec)));
    let _ = writeln!(out, "<desc>{}</desc>", escape(&legend_text(spec, data)));
    let _ = writeln!(out, "<style>{STYLE}</style>");
    let _ = writeln!(
        out,
        "<rect x=\"0\" y=\"0\" width=\"{WIDTH:.0}\" height=\"{HEIGHT:.0}\" class=\"background\"/>"
    );

    draw_titles(&mut out, spec, data);
    if count == 0 {
        let _ = writeln!(
            out,
            "<text x=\"{:.0}\" y=\"{:.0}\" class=\"empty\">no candles in this window</text>",
            LEFT,
            PRICE_TOP + PRICE_HEIGHT / 2.0
        );
        out.push_str("</svg>\n");
        return out;
    }

    draw_marking_bands(&mut out, spec, data, slot);
    draw_price_grid(&mut out, price_low, price_high, &price_y);
    draw_volume(&mut out, data, slot, &volume_y);
    draw_panel(&mut out, data, &panel_y);
    draw_levels(&mut out, &levels, slot, &price_y);
    draw_candles(&mut out, data, &price_y, slot);
    draw_ema(&mut out, data, "fast", slot, &price_y);
    draw_ema(&mut out, data, "mid", slot, &price_y);
    draw_ema(&mut out, data, "slow", slot, &price_y);
    draw_events(&mut out, &events, slot);
    draw_marks(&mut out, spec, data, &marks, slot, &price_y);
    draw_axis(&mut out, spec, data, slot);
    out.push_str("</svg>\n");
    out
}

fn title(spec: &ChartSpec) -> String {
    format!(
        "Simulation {} · window {} · {} · marking {}..{} · {} candles · context {}..{}",
        spec.sim_id,
        spec.chart,
        timeframe(spec.timeframe_secs),
        spec.marking_start_bar,
        spec.marking_end_bar,
        spec.candles,
        spec.context_start_bar
            .map_or_else(|| "none".to_owned(), |bar| bar.to_string()),
        spec.context_end_bar
            .map_or_else(|| "none".to_owned(), |bar| bar.to_string()),
    )
}

fn legend_text(spec: &ChartSpec, data: &ChartData) -> String {
    format!(
        "timeframe_secs={} window_bars={} candles={} context_bars={} origin={} marks={} events={} levels={} panel={}",
        spec.timeframe_secs,
        spec.window_bars,
        spec.candles,
        spec.context_bars,
        spec.origin,
        data.marks.len(),
        data.events.len(),
        data.levels.len(),
        data.panel_code,
    )
}

fn timeframe(seconds: u64) -> String {
    if seconds == 0 {
        return "unknown".to_owned();
    }
    if seconds.is_multiple_of(3_600) {
        return format!("{}h", seconds / 3_600);
    }
    if seconds.is_multiple_of(60) {
        return format!("{}m", seconds / 60);
    }
    format!("{seconds}s")
}

fn draw_titles(out: &mut String, spec: &ChartSpec, data: &ChartData) {
    let _ = writeln!(
        out,
        "<text x=\"{LEFT:.0}\" y=\"24\" class=\"title\">{}</text>",
        escape(&title(spec))
    );
    let _ = writeln!(
        out,
        "<text x=\"{LEFT:.0}\" y=\"40\" class=\"legend\">{}</text>",
        escape(&legend_text(spec, data))
    );
    let _ = writeln!(
        out,
        "<text x=\"{:.0}\" y=\"64\" class=\"legend\">price · volume · ema20/ema50/ema200 · panel {} · events · levels · marks</text>",
        WIDTH - RIGHT,
        data.panel_code
    );
}

fn draw_marking_bands(out: &mut String, spec: &ChartSpec, data: &ChartData, slot: f64) {
    let marking_count = spec.candles as usize;
    let offset = spec.marking_offset.min(data.candles.len());
    let left_width = offset as f64 * slot;
    let right_width = data.candles.len().saturating_sub(offset + marking_count) as f64 * slot;
    if left_width > 0.0 {
        let _ = writeln!(
            out,
            "<rect x=\"{LEFT:.0}\" y=\"{PRICE_TOP:.0}\" width=\"{left_width:.2}\" height=\"{:.0}\" class=\"context-band\"/>",
            PRICE_HEIGHT
        );
    }
    if right_width > 0.0 {
        let x = LEFT + (offset + marking_count) as f64 * slot;
        let _ = writeln!(
            out,
            "<rect x=\"{x:.2}\" y=\"{PRICE_TOP:.0}\" width=\"{right_width:.2}\" height=\"{:.0}\" class=\"context-band\"/>",
            PRICE_HEIGHT
        );
    }
    let _ = writeln!(
        out,
        "<line x1=\"{LEFT:.0}\" x2=\"{:.0}\" y1=\"{:.0}\" y2=\"{:.0}\" class=\"plot-frame\"/>",
        WIDTH - RIGHT,
        PRICE_TOP,
        PRICE_TOP + PRICE_HEIGHT
    );
}

fn draw_price_grid(out: &mut String, low: f64, high: f64, y: &impl Fn(f64) -> f64) {
    for step in 0..=4 {
        let value = low + (high - low) * (step as f64 / 4.0);
        let py = y(value);
        let _ = writeln!(
            out,
            "<line x1=\"{LEFT:.0}\" x2=\"{:.0}\" y1=\"{py:.2}\" y2=\"{py:.2}\" class=\"grid\"/>",
            WIDTH - RIGHT
        );
        let _ = writeln!(
            out,
            "<text x=\"{:.0}\" y=\"{:.2}\" text-anchor=\"end\" dominant-baseline=\"middle\" class=\"axis\">{}</text>",
            LEFT - 8.0,
            py,
            fmt_price(value)
        );
    }
}

fn draw_candles(out: &mut String, data: &ChartData, y: &impl Fn(f64) -> f64, slot: f64) {
    let body_width = (slot * 0.62).max(1.0);
    for (index, candle) in data.candles.iter().enumerate() {
        let cx = LEFT + (index as f64 + 0.5) * slot;
        let high = y(candle.high);
        let low = y(candle.low);
        let open = y(candle.open);
        let close = y(candle.close);
        let top = open.min(close);
        let height = (open - close).abs().max(1.0);
        let bar = candle
            .window_bar
            .map_or_else(|| candle.absolute_bar.to_string(), |bar| bar.to_string());
        let class = if candle.context {
            "candle context"
        } else if candle.close >= candle.open {
            "candle marking up"
        } else {
            "candle marking down"
        };
        let _ = writeln!(
            out,
            "<g class=\"{class}\" data-bar=\"{bar}\" data-absolute-bar=\"{}\" data-time=\"{}\" data-context=\"{}\" data-markable=\"{}\">",
            candle.absolute_bar,
            escape(&candle.time),
            candle.context,
            candle.markable
        );
        let _ = writeln!(
            out,
            "<title>bar {} · absolute {} · {} · O {} H {} L {} C {} V {}</title>",
            bar,
            candle.absolute_bar,
            escape(&candle.time),
            fmt_price(candle.open),
            fmt_price(candle.high),
            fmt_price(candle.low),
            fmt_price(candle.close),
            fmt_price(candle.volume)
        );
        let _ = writeln!(
            out,
            "<line x1=\"{cx:.2}\" x2=\"{cx:.2}\" y1=\"{high:.2}\" y2=\"{low:.2}\" class=\"wick\"/>"
        );
        let _ = writeln!(
            out,
            "<rect x=\"{:.2}\" y=\"{top:.2}\" width=\"{body_width:.2}\" height=\"{height:.2}\" class=\"body\"/>",
            cx - body_width / 2.0
        );
        out.push_str("</g>\n");
    }
}

fn draw_volume(out: &mut String, data: &ChartData, slot: f64, y: &impl Fn(f64) -> f64) {
    let width = (slot * 0.62).max(1.0);
    for (index, candle) in data.candles.iter().enumerate() {
        let cx = LEFT + (index as f64 + 0.5) * slot;
        let top = y(candle.volume);
        let height = (VOLUME_TOP + VOLUME_HEIGHT - top).max(0.0);
        let class = if candle.context {
            "volume context"
        } else {
            "volume marking"
        };
        let _ = writeln!(
            out,
            "<rect x=\"{:.2}\" y=\"{top:.2}\" width=\"{width:.2}\" height=\"{height:.2}\" class=\"{class}\"/>",
            cx - width / 2.0
        );
    }
    let _ = writeln!(
        out,
        "<line x1=\"{LEFT:.0}\" x2=\"{:.0}\" y1=\"{VOLUME_TOP:.0}\" y2=\"{VOLUME_TOP:.0}\" class=\"separator\"/>",
        WIDTH - RIGHT
    );
    let _ = writeln!(
        out,
        "<text x=\"{:.0}\" y=\"{:.0}\" text-anchor=\"end\" class=\"axis\">Vol</text>",
        LEFT - 8.0,
        VOLUME_TOP + 12.0
    );
}

fn draw_panel(out: &mut String, data: &ChartData, y: &impl Fn(f64) -> f64) {
    let _ = writeln!(
        out,
        "<rect x=\"{LEFT:.0}\" y=\"{PANEL_TOP:.0}\" width=\"{:.0}\" height=\"{PANEL_HEIGHT:.0}\" class=\"panel\"/>",
        WIDTH - LEFT - RIGHT
    );
    let _ = writeln!(
        out,
        "<text x=\"{LEFT:.0}\" y=\"{:.0}\" class=\"panel-title\">panel {}</text>",
        PANEL_TOP - 4.0,
        data.panel_code
    );
    let mut path = String::new();
    let mut open = false;
    for (index, candle) in data.candles.iter().enumerate() {
        let Some(value) = candle.panel.filter(|value| value.is_finite()) else {
            open = false;
            continue;
        };
        let x = LEFT + (index as f64 + 0.5) * ((WIDTH - LEFT - RIGHT) / data.candles.len() as f64);
        let _ = write!(
            path,
            "{} {:.2} {:.2}",
            if open { "L" } else { "M" },
            x,
            y(value)
        );
        open = true;
    }
    if !path.is_empty() {
        let _ = writeln!(out, "<path d=\"{path}\" class=\"panel-line\"/>");
    }
}

fn draw_ema(out: &mut String, data: &ChartData, which: &str, slot: f64, y: &impl Fn(f64) -> f64) {
    let mut path = String::new();
    let mut open = false;
    for (index, candle) in data.candles.iter().enumerate() {
        let value = match which {
            "fast" => candle.ema_fast,
            "mid" => candle.ema_mid,
            _ => candle.ema_slow,
        };
        let Some(value) = value.filter(|value| value.is_finite()) else {
            open = false;
            continue;
        };
        let x = LEFT + (index as f64 + 0.5) * slot;
        let _ = write!(
            path,
            "{} {:.2} {:.2}",
            if open { "L" } else { "M" },
            x,
            y(value)
        );
        open = true;
    }
    if !path.is_empty() {
        let _ = writeln!(out, "<path d=\"{path}\" class=\"ema {which}\"/>");
    }
}

fn draw_events(out: &mut String, events: &[EventMarker], slot: f64) {
    for event in events {
        let index = usize::try_from(event.candle_index).unwrap_or(usize::MAX);
        let x = LEFT + (index as f64 + 0.5) * slot;
        let py = PRICE_TOP + 8.0 + f64::from(event.event_type) * 6.0;
        let _ = writeln!(
            out,
            "<g class=\"event type-{}\" data-event-code=\"{}\" data-event-type=\"{}\" data-direction=\"{}\"><circle cx=\"{x:.2}\" cy=\"{py:.2}\" r=\"3\"/><title>event {} type {} direction {}</title></g>",
            event.event_type,
            event.event_code,
            event.event_type,
            event.direction_code,
            event.event_code,
            event.event_type,
            event.direction_code
        );
    }
}

fn draw_levels(out: &mut String, levels: &[LevelLine], slot: f64, y: &impl Fn(f64) -> f64) {
    for level in levels {
        let index = usize::try_from(level.candle_index).unwrap_or(usize::MAX);
        let x1 = LEFT + index as f64 * slot;
        let py = y(level.price);
        let _ = writeln!(
            out,
            "<g class=\"level kind-{} scale-{}\" data-reference-code=\"{}\" data-price=\"{}\"><line x1=\"{x1:.2}\" x2=\"{:.0}\" y1=\"{py:.2}\" y2=\"{py:.2}\"/><title>level {} kind {} scale {}</title></g>",
            level.kind_code,
            level.scale_code,
            level.reference_code,
            fmt_price(level.price),
            WIDTH - RIGHT,
            level.reference_code,
            level.kind_code,
            level.scale_code
        );
    }
    let _ = writeln!(
        out,
        "<text x=\"{LEFT:.0}\" y=\"{:.0}\" class=\"axis\">levels: {}</text>",
        PRICE_TOP + PRICE_HEIGHT - 4.0,
        levels.len()
    );
}

fn draw_marks(
    out: &mut String,
    spec: &ChartSpec,
    data: &ChartData,
    marks: &[MarkMarker],
    slot: f64,
    y: &impl Fn(f64) -> f64,
) {
    for mark in marks {
        let offset = mark.window_bar.saturating_sub(spec.window_bar_offset);
        let index = spec.marking_offset + usize::try_from(offset).unwrap_or(usize::MAX);
        let x = LEFT + (index as f64 + 0.5) * slot;
        let up = (mark.action == "entry" && mark.side == "long")
            || (mark.action == "exit" && mark.side == "short");
        let py = data.candles.get(index).map_or(PRICE_TOP + 24.0, |candle| {
            if up {
                (y(candle.high) + 14.0).min(PRICE_TOP + PRICE_HEIGHT - 6.0)
            } else {
                (y(candle.low) - 14.0).max(PRICE_TOP + 6.0)
            }
        });
        let class = format!(
            "mark {} {} {} {}",
            escape(&mark.action),
            escape(&mark.quality),
            escape(&mark.side),
            escape(&mark.origin)
        );
        let _ = writeln!(
            out,
            "<g class=\"mark {class}\" data-window-bar=\"{}\" data-action=\"{}\" data-quality=\"{}\" data-side=\"{}\" data-origin=\"{}\"><path d=\"M {x:.2} {py:.2} l -6 12 l 12 0 z\"/><title>mark bar {} {} {} {} {}</title></g>",
            mark.window_bar,
            escape(&mark.action),
            escape(&mark.quality),
            escape(&mark.side),
            escape(&mark.origin),
            mark.window_bar,
            escape(&mark.action),
            escape(&mark.quality),
            escape(&mark.side),
            escape(&mark.origin)
        );
    }
    let _ = writeln!(
        out,
        "<text x=\"{LEFT:.0}\" y=\"{:.0}\" class=\"axis\">marks: {}</text>",
        PRICE_TOP + 12.0,
        marks.len()
    );
}

fn draw_axis(out: &mut String, spec: &ChartSpec, data: &ChartData, slot: f64) {
    let count = data.candles.len();
    let step = (count / 12).max(1);
    for (index, candle) in data.candles.iter().enumerate() {
        if index % step != 0 && index + 1 != count {
            continue;
        }
        let x = LEFT + (index as f64 + 0.5) * slot;
        let label = candle.window_bar.map_or_else(
            || format!("abs {}", candle.absolute_bar),
            |bar| format!("#{bar}"),
        );
        let class = if candle.context {
            "axis context"
        } else {
            "axis"
        };
        let _ = writeln!(
            out,
            "<text x=\"{x:.2}\" y=\"{AXIS_BOTTOM:.0}\" text-anchor=\"middle\" class=\"{class}\">{label}</text>"
        );
        let _ = writeln!(
            out,
            "<line x1=\"{x:.2}\" x2=\"{x:.2}\" y1=\"{:.0}\" y2=\"{:.0}\" class=\"tick\"/>",
            AXIS_BOTTOM - 4.0,
            AXIS_BOTTOM
        );
    }
    let _ = writeln!(
        out,
        "<text x=\"{LEFT:.0}\" y=\"{:.0}\" class=\"axis\">marking {}..{} · context {}..{} · {} bars · {}s</text>",
        AXIS_BOTTOM + 18.0,
        spec.marking_start_bar,
        spec.marking_end_bar,
        spec.context_start_bar
            .map_or_else(|| "none".to_owned(), |bar| bar.to_string()),
        spec.context_end_bar
            .map_or_else(|| "none".to_owned(), |bar| bar.to_string()),
        spec.window_bars,
        spec.timeframe_secs
    );
}

fn price_domain(candles: &[Candle], levels: &[LevelLine]) -> (f64, f64) {
    let mut low = f64::INFINITY;
    let mut high = f64::NEG_INFINITY;
    for candle in candles {
        for value in [candle.low, candle.high, candle.open, candle.close] {
            if value.is_finite() {
                low = low.min(value);
                high = high.max(value);
            }
        }
        for value in [candle.ema_fast, candle.ema_mid, candle.ema_slow]
            .into_iter()
            .flatten()
        {
            if value.is_finite() {
                low = low.min(value);
                high = high.max(value);
            }
        }
    }
    for level in levels {
        if level.price.is_finite() {
            low = low.min(level.price);
            high = high.max(level.price);
        }
    }
    if !low.is_finite() || !high.is_finite() {
        return (0.0, 1.0);
    }
    let pad = if high > low {
        (high - low) * 0.03
    } else {
        high.abs().max(1.0) * 0.005
    };
    (low - pad, high + pad)
}

fn panel_domain(candles: &[Candle]) -> (f64, f64) {
    let mut low = f64::INFINITY;
    let mut high = f64::NEG_INFINITY;
    for value in candles.iter().filter_map(|candle| candle.panel) {
        if value.is_finite() {
            low = low.min(value);
            high = high.max(value);
        }
    }
    if !low.is_finite() || !high.is_finite() {
        return (0.0, 1.0);
    }
    let pad = if high > low {
        (high - low) * 0.08
    } else {
        high.abs().max(1.0) * 0.05
    };
    (low - pad, high + pad)
}

fn fmt_price(value: f64) -> String {
    if !value.is_finite() {
        return "null".to_owned();
    }
    let text = format!("{value:.4}");
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    if trimmed.is_empty() || trimmed == "-" {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candle(absolute: u64, window: Option<u64>, close: f64) -> Candle {
        Candle {
            absolute_bar: absolute,
            window_bar: window,
            time: format!("2020-01-01T00:0{absolute}:00Z"),
            open: close,
            high: close + 1.0,
            low: close - 1.0,
            close,
            volume: 10.0,
            ema_fast: Some(close - 0.2),
            ema_mid: Some(close),
            ema_slow: Some(close + 0.2),
            panel: Some(50.0),
            context: window.is_none(),
            markable: window.is_some(),
        }
    }

    fn spec() -> ChartSpec {
        ChartSpec {
            sim_id: "sim_fixture".to_owned(),
            chart: 0,
            timeframe_secs: 300,
            window_bars: 2,
            candles: 2,
            context_bars: 1,
            origin: "all".to_owned(),
            marking_start_bar: 1,
            marking_end_bar: 2,
            context_start_bar: Some(0),
            context_end_bar: Some(0),
            marking_offset: 1,
            window_bar_offset: 0,
        }
    }

    fn data() -> ChartData {
        ChartData {
            candles: vec![
                candle(0, None, 99.0),
                candle(1, Some(0), 100.0),
                candle(2, Some(1), 101.0),
            ],
            panel_code: 2,
            events: vec![EventMarker {
                candle_index: 1,
                event_code: 149,
                event_type: 1,
                direction_code: 1,
            }],
            levels: vec![LevelLine {
                candle_index: 1,
                price: 99.0,
                kind_code: -1,
                scale_code: 1,
                reference_code: 7,
            }],
            marks: vec![MarkMarker {
                window_bar: 1,
                action: "entry".to_owned(),
                quality: "good".to_owned(),
                side: "long".to_owned(),
                origin: "human".to_owned(),
            }],
        }
    }

    #[test]
    fn the_same_spec_renders_the_same_bytes() {
        let first = render(&spec(), &data());
        let second = render(&spec(), &data());
        assert_eq!(first, second);
        assert!(first.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
        assert!(first.contains("data-bar=\"0\" data-absolute-bar=\"1\" data-time=\"2020-01-01T00:01:00Z\" data-context=\"false\" data-markable=\"true\""));
        assert!(first.contains("data-bar=\"0\" data-absolute-bar=\"0\" data-time=\"2020-01-01T00:00:00Z\" data-context=\"true\" data-markable=\"false\""));
        assert!(first.contains(">#1</text>"));
    }

    #[test]
    fn the_order_of_events_levels_and_marks_does_not_change_a_byte() {
        let mut reversed = data();
        reversed.events.reverse();
        reversed.levels.reverse();
        reversed.marks.reverse();
        assert_eq!(render(&spec(), &data()), render(&spec(), &reversed));
    }

    #[test]
    fn the_canonical_svg_embeds_the_dark_style() {
        let text = render(&spec(), &data());
        assert!(text.contains("<style>"));
        assert!(text.contains(".background{fill:#0f0f0f}"));
        assert!(text.contains(".title{fill:#f2f2f0"));
        assert!(text.contains(".axis{fill:#a3a3a0"));
        assert!(!text.contains("#f7f7f4"));
    }

    #[test]
    fn the_rendered_chart_matches_the_golden_fixture() {
        assert_eq!(
            render(&spec(), &data()),
            include_str!("../tests/fixtures/chart.golden.svg")
        );
    }

    #[test]
    fn an_empty_slice_still_renders_a_title() {
        let empty = ChartData {
            candles: Vec::new(),
            panel_code: 2,
            events: Vec::new(),
            levels: Vec::new(),
            marks: Vec::new(),
        };
        let text = render(&spec(), &empty);
        assert!(text.contains("no candles in this window"));
        assert!(text.ends_with("</svg>\n"));
    }

    #[test]
    fn a_single_candle_with_zero_volume_and_equal_high_low_renders() {
        let mut one = data();
        one.candles = vec![Candle {
            absolute_bar: 7,
            window_bar: Some(0),
            time: "2020-01-01T00:00:00Z".to_owned(),
            open: 100.0,
            high: 100.0,
            low: 100.0,
            close: 100.0,
            volume: 0.0,
            ema_fast: None,
            ema_mid: None,
            ema_slow: None,
            panel: None,
            context: false,
            markable: true,
        }];
        let mut one_spec = spec();
        one_spec.candles = 1;
        one_spec.window_bars = 1;
        one_spec.marking_offset = 0;
        one_spec.context_start_bar = None;
        one_spec.context_end_bar = None;
        let text = render(&one_spec, &one);
        assert!(text.contains("data-bar=\"0\" data-absolute-bar=\"7\""));
        assert!(text.contains("V 0"));
    }

    #[test]
    fn a_missing_value_is_never_printed_as_zero() {
        let mut one = data();
        one.candles = vec![Candle {
            absolute_bar: 7,
            window_bar: Some(0),
            time: "2020-01-01T00:00:00Z".to_owned(),
            open: 100.0,
            high: 101.0,
            low: 99.0,
            close: 100.0,
            volume: 1.0,
            ema_fast: None,
            ema_mid: None,
            ema_slow: None,
            panel: None,
            context: false,
            markable: true,
        }];
        let mut one_spec = spec();
        one_spec.candles = 1;
        one_spec.window_bars = 1;
        one_spec.marking_offset = 0;
        let text = render(&one_spec, &one);
        assert!(!text.contains("class=\"ema fast\""));
        assert!(!text.contains("class=\"panel-line\""));
        assert!(text.contains("panel 2"));
    }
}
