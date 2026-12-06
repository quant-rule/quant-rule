//! The canonical numbered chart SVG route.
//!
//! The route projects the same continuous series the series endpoint returns,
//! overlays the marks for the requested origin, and hands the pure renderer a
//! fully resolved specification. A client path is never accepted; the chart
//! number selects the recorded window.

use std::sync::Arc;

use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use quantrule_api::{ErrorCode, MarkOrigin};
use quantrule_simulation::svg::{
    Candle as SvgCandle, ChartData, ChartSpec, EventMarker, LevelLine, MarkMarker,
};
use serde::Deserialize;

use crate::records::MarkRecord;
use crate::research::{self, SeriesOptions};
use crate::routes::runs::{load_bundle, recorded_criteria};
use crate::routes::{
    ApiFailure, failure, load_run, objects, request_profile, research_failure, store, store_failure,
};
use crate::state::SimulationState;

/// The chart display options.
#[derive(Debug, Deserialize)]
pub(crate) struct ChartQuery {
    candles: Option<usize>,
    context_bars: Option<usize>,
    origin: Option<String>,
}

/// One mark-origin filter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Origin {
    Human,
    Oracle,
    All,
}

impl Origin {
    fn parse(value: Option<&str>) -> Result<Self, ApiFailure> {
        match value.unwrap_or("all") {
            "human" => Ok(Self::Human),
            "oracle" => Ok(Self::Oracle),
            "all" => Ok(Self::All),
            other => Err(failure(
                ErrorCode::SimulationMarkInvalid,
                format!("the origin {other:?} is not human, oracle, or all"),
            )),
        }
    }

    fn accepts(self, origin: MarkOrigin) -> bool {
        match self {
            Self::Human => origin == MarkOrigin::Human,
            Self::Oracle => origin == MarkOrigin::Oracle,
            Self::All => true,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Human => "human",
            Self::Oracle => "oracle",
            Self::All => "all",
        }
    }
}

pub(crate) async fn get_chart(
    State(state): State<Arc<SimulationState>>,
    headers: HeaderMap,
    Path((sim_id, chart)): Path<(String, String)>,
    query: Result<Query<ChartQuery>, QueryRejection>,
) -> Result<Response, ApiFailure> {
    let chart = chart.parse::<u64>().map_err(|_| {
        failure(
            ErrorCode::SimulationNotFound,
            "the chart index is not a number",
        )
    })?;
    let Query(query) = query.map_err(|_| {
        failure(
            ErrorCode::SimulationMarkInvalid,
            "the chart query is malformed",
        )
    })?;
    let origin = Origin::parse(query.origin.as_deref())?;
    let profile = request_profile(&headers)?;
    let run = load_run(&state, &profile, &sim_id).await?;
    let criteria = recorded_criteria(&run)?;
    let objects = objects(&state)?;
    let loaded = load_bundle(objects, &run).await?;
    let series = research::series(
        &run,
        &loaded,
        &criteria,
        chart,
        SeriesOptions {
            candles: query.candles,
            context_bars: query.context_bars.unwrap_or(250),
        },
    )
    .map_err(research_failure)?;
    let marks = store(&state)?
        .list_marks(profile, run.sim_id.clone(), None)
        .await
        .map_err(store_failure)?;
    let marks: Vec<MarkRecord> = marks
        .into_iter()
        .filter(|mark| origin.accepts(mark.origin))
        .collect();
    let data = chart_data(&series, &marks);
    let spec = ChartSpec {
        sim_id: run.sim_id.clone(),
        chart,
        timeframe_secs: series.timeframe_secs,
        window_bars: series.window_bars,
        candles: u64::try_from(series.candles.iter().filter(|row| row.markable).count())
            .unwrap_or(u64::MAX),
        context_bars: series.context_bars,
        origin: origin.as_str().to_owned(),
        marking_start_bar: series.marking_start,
        marking_end_bar: series.marking_end,
        context_start_bar: series.context_start,
        context_end_bar: series.context_end,
        marking_offset: usize::try_from(series.marking_offset).unwrap_or(usize::MAX),
        window_bar_offset: series.window_bar_offset,
    };
    let text = quantrule_simulation::svg::render(&spec, &data);
    let mut response = (StatusCode::OK, text).into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("image/svg+xml; charset=utf-8"),
    );
    Ok(response)
}

fn chart_data(series: &research::SeriesView, marks: &[MarkRecord]) -> ChartData {
    let mut candles = Vec::with_capacity(series.candles.len());
    for (index, candle) in series.candles.iter().enumerate() {
        candles.push(SvgCandle {
            absolute_bar: candle.absolute_bar,
            window_bar: candle.window_bar,
            time: candle.time.clone(),
            open: candle.open,
            high: candle.high,
            low: candle.low,
            close: candle.close,
            volume: candle.volume,
            ema_fast: series.ema_fast.get(index).copied().flatten(),
            ema_mid: series.ema_mid.get(index).copied().flatten(),
            ema_slow: series.ema_slow.get(index).copied().flatten(),
            panel: series.panel.values.get(index).copied().flatten(),
            context: candle.context,
            markable: candle.markable,
        });
    }
    let events = series
        .events
        .iter()
        .map(|event| EventMarker {
            candle_index: event.available_bar_index,
            event_code: event.event_code,
            event_type: event.event_type,
            direction_code: event.direction_code,
        })
        .collect();
    let levels = series
        .levels
        .iter()
        .map(|level| LevelLine {
            candle_index: level.available_bar_index,
            price: level.price,
            kind_code: level.kind_code,
            scale_code: level.scale_code,
            reference_code: level.reference_code,
        })
        .collect();
    let marks = marks
        .iter()
        .map(|mark| MarkMarker {
            window_bar: mark.bar,
            action: match mark.action {
                quantrule_api::MarkAction::Entry => "entry",
                quantrule_api::MarkAction::Exit => "exit",
            }
            .to_owned(),
            quality: match mark.quality {
                quantrule_api::MarkQuality::Good => "good",
                quantrule_api::MarkQuality::Bad => "bad",
                quantrule_api::MarkQuality::Neutral => "neutral",
            }
            .to_owned(),
            side: match mark.side {
                quantrule_api::Side::Long => "long",
                quantrule_api::Side::Short => "short",
            }
            .to_owned(),
            origin: match mark.origin {
                MarkOrigin::Human => "human",
                MarkOrigin::Oracle => "oracle",
            }
            .to_owned(),
        })
        .collect();
    ChartData {
        candles,
        panel_code: series.panel.indicator_code,
        events,
        levels,
        marks,
    }
}
