//! The service projection of the indicator-at-marks meta evaluation.
//!
//! The evaluation is descriptive and hindsight-labeled. It reads the run's
//! recorded marks and the continuous bundle, and never recomputes a model
//! reading. A mark at the first or last marking bar still reads the later bars
//! for its forward path because the bundle is continuous; the window is only a
//! viewport.
//!
//! The projection maps the domain result into the shared API types so both
//! clients print the same rows.

use quantrule_api::{
    MarkQuality, Side, SimulationMeta, SimulationMetaCell, SimulationMetaCheck,
    SimulationMetaHalfYear, SimulationMetaRow, SimulationMetaStats, SimulationMetaWindow,
};
use quantrule_simulation::check::Stats;
use quantrule_simulation::meta::{Cell, Check, Verdict};
use quantrule_simulation::{MetaConfig, build_meta, utc_from_seconds};

use crate::bundle::LoadedBundle;
use crate::records::{MarkRecord, RunRecord};
use crate::research::mark_to_domain;

/// Why a meta view cannot be produced.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MetaViewError {
    /// The origin is not `human` or `all`.
    Origin(String),
    /// The domain evaluation refused a non-finite input.
    Domain(String),
}

impl std::fmt::Display for MetaViewError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Origin(value) => write!(formatter, "the origin {value:?} is not human or all"),
            Self::Domain(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for MetaViewError {}

/// The origin filter the caller requested.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetaOrigin {
    /// Human marks only.
    Human,
    /// Human and oracle marks.
    All,
}

impl MetaOrigin {
    /// Parse the query word; absent means human.
    pub fn parse(value: Option<&str>) -> Result<Self, MetaViewError> {
        match value.unwrap_or("human") {
            "human" => Ok(Self::Human),
            "all" => Ok(Self::All),
            other => Err(MetaViewError::Origin(other.to_owned())),
        }
    }

    /// The published word.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Human => "human",
            Self::All => "all",
        }
    }
}

/// Build the meta view over one run, bundle, and mark set.
///
/// # Errors
///
/// Returns [`MetaViewError::Domain`] when a bundle bar carries a non-finite
/// value.
pub fn view(
    run: &RunRecord,
    bundle: &LoadedBundle,
    marks: &[MarkRecord],
    origin: MetaOrigin,
) -> Result<SimulationMeta, MetaViewError> {
    let first = bundle.first_timestamp();
    let last = bundle.last_timestamp();
    let label_from = run.window_spec.from_ts.unwrap_or(first);
    let label_to = run.window_spec.to_ts.unwrap_or(last);
    let config = MetaConfig::new(
        label_from,
        label_to,
        run.check_config.from,
        run.check_config.to,
        run.check_config.horizon_bars,
    );
    let domain_marks: Vec<quantrule_simulation::Mark> = marks
        .iter()
        .filter(|mark| origin == MetaOrigin::All || mark.origin == quantrule_api::MarkOrigin::Human)
        .map(mark_to_domain)
        .collect();
    let result = build_meta(&bundle.bundle, &domain_marks, &config)
        .map_err(|error| MetaViewError::Domain(error.to_string()))?;
    Ok(SimulationMeta {
        sim_id: quantrule_api::SimulationId(run.sim_id.clone()),
        timeframe_secs: bundle.bundle.timeframe_secs,
        horizon_bars: u64::try_from(config.horizon).unwrap_or(u64::MAX),
        min_cell: u64::try_from(config.min_cell).unwrap_or(u64::MAX),
        origin: origin.as_str().to_owned(),
        label_window: SimulationMetaWindow {
            from: utc_from_seconds(config.label_from),
            to: utc_from_seconds(config.label_to),
        },
        check_window: SimulationMetaWindow {
            from: utc_from_seconds(config.check_from),
            to: utc_from_seconds(config.check_to),
        },
        rows: result
            .rows
            .iter()
            .map(|row| row_view(run, bundle, row))
            .collect(),
        unmatched: u64::try_from(result.unmatched).unwrap_or(u64::MAX),
        cells: result.cells.iter().map(cell_view).collect(),
        candidate: result.candidate.as_ref().map(cell_view),
        check: result.check.as_ref().map(check_view),
        claim: String::from(
            "descriptive context screen; no edge claim; the evaluation never feeds the signal path",
        ),
    })
}

fn row_view(
    run: &RunRecord,
    bundle: &LoadedBundle,
    row: &quantrule_simulation::MetaRow,
) -> SimulationMetaRow {
    let chart_index = chart_index(&row.chart);
    let window_bar = chart_index.and_then(|index| {
        let index = usize::try_from(index).ok()?;
        let window = run.selection.as_ref()?.windows.get(index)?;
        let position = bundle.position_of(row.bar)?;
        if position < window.start_index || position >= window.end_index {
            return None;
        }
        u64::try_from(position - window.start_index).ok()
    });
    SimulationMetaRow {
        chart: row.chart.clone(),
        chart_index,
        window_bar,
        marked_time_utc: row.marked_time_utc.clone(),
        bar: row.bar,
        side: side(row.side),
        quality: quality(row.quality),
        return_50: row.return_50,
        mfe_50: row.mfe_50,
        mae_50: row.mae_50,
        ema_stack: row.ema_stack.clone(),
        rsi_zone: row.rsi_zone.clone(),
        rsi: row.rsi,
        atr_ratio: row.atr_ratio,
        adx: row.adx,
        close_position: row.close_position,
        upper_wick: row.upper_wick,
        lower_wick: row.lower_wick,
        body_ratio: row.body_ratio,
        atr_bucket: row.atr_bucket.clone(),
    }
}

fn cell_view(cell: &Cell) -> SimulationMetaCell {
    SimulationMetaCell {
        side: side(cell.side),
        ema_stack: cell.ema_stack.clone(),
        atr_bucket: cell.atr_bucket.clone(),
        n: u64::try_from(cell.n).unwrap_or(u64::MAX),
        mean_return: cell.mean_return,
        hit_rate: cell.hit_rate,
        mean_mfe: cell.mean_mfe,
        mean_mae: cell.mean_mae,
    }
}

fn check_view(check: &Check) -> SimulationMetaCheck {
    SimulationMetaCheck {
        cell: cell_view(&check.cell),
        filtered: stats_view(&check.filtered),
        control: stats_view(&check.control),
        underpowered: check.underpowered,
        verdict: check.verdict.as_str().to_owned(),
    }
}

fn stats_view(stats: &Stats) -> SimulationMetaStats {
    SimulationMetaStats {
        n: u64::try_from(stats.n).unwrap_or(u64::MAX),
        mean_net: stats.mean_net,
        hit_rate: stats.hit_rate,
        half_years: stats
            .half_years
            .iter()
            .map(|bucket| SimulationMetaHalfYear {
                bucket: bucket.bucket.clone(),
                n: u64::try_from(bucket.n).unwrap_or(u64::MAX),
                mean_net: bucket.mean_net,
            })
            .collect(),
        positive_half_years: stats
            .positive_half_years
            .map(|value| u64::try_from(value).unwrap_or(u64::MAX)),
    }
}

fn side(value: quantrule_simulation::Side) -> Side {
    match value {
        quantrule_simulation::Side::Long => Side::Long,
        quantrule_simulation::Side::Short => Side::Short,
    }
}

fn quality(value: quantrule_simulation::MarkQuality) -> MarkQuality {
    match value {
        quantrule_simulation::MarkQuality::Good => MarkQuality::Good,
        quantrule_simulation::MarkQuality::Bad => MarkQuality::Bad,
        quantrule_simulation::MarkQuality::Neutral => MarkQuality::Neutral,
    }
}

fn chart_index(chart: &str) -> Option<u64> {
    let number = chart.strip_prefix('w')?.parse::<u64>().ok()?;
    number.checked_sub(1)
}

/// The published verdict word, used by tests and the shell.
#[must_use]
pub fn verdict_word(verdict: Verdict) -> &'static str {
    verdict.as_str()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_origin_words_are_stable() {
        assert_eq!(MetaOrigin::parse(None), Ok(MetaOrigin::Human));
        assert_eq!(MetaOrigin::parse(Some("all")), Ok(MetaOrigin::All));
        assert!(MetaOrigin::parse(Some("oracle")).is_err());
    }

    #[test]
    fn a_chart_name_maps_to_the_zero_based_index() {
        assert_eq!(chart_index("w001"), Some(0));
        assert_eq!(chart_index("w042"), Some(41));
        assert_eq!(chart_index("bad"), None);
    }

    #[test]
    fn the_underpowered_verdict_word_is_published() {
        assert_eq!(verdict_word(Verdict::Underpowered), "underpowered");
    }
}
