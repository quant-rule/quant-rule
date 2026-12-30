//! Read a model bundle into the published strategy snapshot.
//!
//! The reader consumes only `readings.csv`, `events.csv`, and
//! `provenance.json`. It never reads `result.json`, a candle, a fill, an order,
//! cash, equity, or P&L. The model bundle is the handoff, and the strategy stage
//! does not recompute an upstream value. The signal artifact computation reuses
//! this reader, so the strategy decision and the signal row see one published
//! model snapshot.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::artifact::provenance::{ProvenanceError, StageProvenance};
use quantrule_backtest::strategy::{
    EventStrategyInput, EventTimeframeView, EventView, StateField, context_window_bars,
};
use quantrule_data::{Candle, TimestampConvention};
use quantrule_model::timeframe::ModelStates;

/// The model bundle could not be read.
#[derive(Debug)]
pub enum StrategyBundleError {
    /// A required artifact could not be read.
    Read {
        /// The artifact path.
        path: PathBuf,
        /// The underlying I/O error.
        source: io::Error,
    },
    /// A required artifact is not shaped like a model bundle.
    Invalid {
        /// The artifact path.
        path: PathBuf,
        /// What is wrong, with the artifact's own field names.
        message: String,
    },
}

impl fmt::Display for StrategyBundleError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, source } => {
                write!(formatter, "cannot read {}: {source}", path.display())
            }
            Self::Invalid { path, message } => {
                write!(
                    formatter,
                    "invalid model bundle {}: {message}",
                    path.display()
                )
            }
        }
    }
}

impl std::error::Error for StrategyBundleError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read { source, .. } => Some(source),
            Self::Invalid { .. } => None,
        }
    }
}

/// One published model bar, reduced to the values a strategy may read.
#[derive(Debug, Clone, PartialEq)]
pub struct BarRow {
    /// The timeframe in seconds.
    pub timeframe_secs: u64,
    /// The zero-based bar position.
    pub bar: usize,
    /// The bar's published UTC timestamp in the bundle's timestamp convention.
    pub timestamp: i64,
    /// The published OHLCV candle the model measured.
    ///
    /// The backtest-from-model runner uses the same candle the model consumed,
    /// so execution sizes and fills against the published bar instead of a
    /// second read of the source file.
    pub candle: Candle,
    /// The published discrete states.
    pub states: ModelStates,
    /// The published progression stage, or `None`.
    pub progression_stage: Option<i8>,
    /// The published progression leg direction, or `None`.
    pub progression_leg_direction: Option<i8>,
    /// The published ATR(14), or `None`.
    pub atr: Option<f64>,
    /// Projected measurement columns named by the claim registry, in registry order.
    pub projected: Vec<Option<f64>>,
}

/// A completed model bundle ready for the strategy stage.
#[derive(Debug, Clone)]
pub struct ModelBundle {
    /// The input candle identity.
    pub data_version: String,
    /// The model configuration identity.
    pub config_id: String,
    /// The requested period start, as written.
    pub period_from: Option<String>,
    /// The requested period end, as written.
    pub period_to: Option<String>,
    pub(super) bars: BTreeMap<u64, Vec<BarRow>>,
    pub(super) events: BTreeMap<u64, Vec<EventView>>,
    pub(super) active_event_codes: Option<BTreeSet<u16>>,
    pub(super) published_state_fields: BTreeSet<StateField>,
    pub(super) measurement_columns: Vec<&'static str>,
    pub(super) timestamp_convention: TimestampConvention,
}

impl ModelBundle {
    /// Loads a model bundle from its directory.
    ///
    /// # Errors
    ///
    /// Returns [`StrategyBundleError`] when a required artifact is missing,
    /// unreadable, or not shaped like a model bundle.
    pub fn load(path: &Path) -> Result<Self, StrategyBundleError> {
        let provenance_path = path.join("provenance.json");
        let readings_path = path.join("readings.csv");
        let events_path = path.join("events.csv");
        let provenance = read_bytes(&provenance_path)?;
        let readings = read_bytes(&readings_path)?;
        let events = read_bytes(&events_path)?;
        Self::from_files_at(
            &provenance,
            &readings,
            &events,
            &provenance_path,
            &readings_path,
            &events_path,
        )
    }

    /// Builds a bundle from already-read model-bundle artifacts.
    ///
    /// The strategy service reads the three artifacts from the object store
    /// after verifying the frozen manifest, so it does not need a temporary
    /// directory. This constructor applies the same provenance, column,
    /// identity and ordering checks as [`ModelBundle::load`].
    ///
    /// # Errors
    ///
    /// Returns [`StrategyBundleError`] when an artifact is not UTF-8, is not
    /// JSON or CSV, is not shaped like a model bundle, or has no readings.
    pub fn from_files(
        provenance: &[u8],
        readings: &[u8],
        events: &[u8],
    ) -> Result<Self, StrategyBundleError> {
        Self::from_files_at(
            provenance,
            readings,
            events,
            Path::new("provenance.json"),
            Path::new("readings.csv"),
            Path::new("events.csv"),
        )
    }

    fn from_files_at(
        provenance: &[u8],
        readings: &[u8],
        events: &[u8],
        provenance_path: &Path,
        readings_path: &Path,
        events_path: &Path,
    ) -> Result<Self, StrategyBundleError> {
        let provenance = parse_provenance(provenance, provenance_path)?;
        let active_event_codes = provenance.active_events.as_ref().map(|ids| {
            ids.iter()
                .filter_map(|id| {
                    quantrule_backtest::strategy::registry::lookup_id(id)
                        .map(|identity| identity.event_code)
                })
                .collect::<BTreeSet<u16>>()
        });
        let (bars, measurement_columns, published_state_fields) =
            parse_readings(readings, readings_path)?;
        let events = parse_events(events, events_path)?;
        if bars.is_empty() {
            return Err(StrategyBundleError::Invalid {
                path: readings_path.to_path_buf(),
                message: "the bundle has no readings".to_owned(),
            });
        }
        for timeframe in events.keys() {
            if !bars.contains_key(timeframe) {
                return Err(StrategyBundleError::Invalid {
                    path: events_path.to_path_buf(),
                    message: format!("events name timeframe {timeframe}s, but readings do not"),
                });
            }
        }
        Ok(Self {
            data_version: provenance.data_version,
            config_id: provenance.config_id,
            period_from: provenance.period_from,
            period_to: provenance.period_to,
            bars,
            events,
            active_event_codes,
            published_state_fields,
            measurement_columns,
            timestamp_convention: provenance.timestamp_convention,
        })
    }

    /// Loads and merges one or more model bundles into one strategy snapshot.
    ///
    /// A single path loads the unchanged bundle. Several domain artifacts must
    /// share identical base bar identity; their measurement columns, states,
    /// events, and active event sets are unioned with a fail-closed conflict
    /// check on any value the artifacts both publish.
    ///
    /// # Errors
    ///
    /// Returns [`StrategyBundleError`] when any artifact is invalid or two
    /// artifacts disagree on a shared bar or value.
    pub fn load_many(paths: &[&Path]) -> Result<Self, StrategyBundleError> {
        super::bundle_merge::load_many(paths)
    }

    /// Merges several loaded model bundles with strict bar/value agreement.
    ///
    /// # Errors
    ///
    /// Returns [`StrategyBundleError`] when bundles disagree on bar identity,
    /// candle values, states, or a shared measurement column.
    pub fn merge(bundles: Vec<Self>) -> Result<Self, StrategyBundleError> {
        super::bundle_merge::merge(bundles)
    }

    /// Whether the bundle publishes one timeframe.
    #[must_use]
    pub fn contains_timeframe(&self, timeframe_secs: u64) -> bool {
        self.bars.contains_key(&timeframe_secs)
    }

    /// Whether the model artifact can publish one exact event code on a
    /// timeframe.
    ///
    /// An artifact with a declared active set answers from that set, so a valid
    /// event that simply did not occur in this period is still available. A
    /// legacy artifact declares no set; its feed exposed every registered
    /// non-diagnostic identity, and the exact-key filter has already removed a
    /// diagnostic, so availability is not guessed from occurrence rows.
    #[must_use]
    pub fn contains_event(&self, timeframe_secs: u64, event_code: u16) -> bool {
        if !self.bars.contains_key(&timeframe_secs) {
            return false;
        }
        self.active_event_codes
            .as_ref()
            .is_none_or(|codes| codes.contains(&event_code))
    }

    /// Whether the bundle publishes one state column on a timeframe.
    #[must_use]
    pub fn contains_state(&self, timeframe_secs: u64, field: StateField) -> bool {
        self.bars.contains_key(&timeframe_secs) && self.published_state_fields.contains(&field)
    }

    /// Whether the bundle publishes one registered measurement column.
    #[must_use]
    pub fn contains_measurement(&self, column: &str) -> bool {
        self.measurement_columns.contains(&column)
    }

    /// Builds a bundle directly from published rows.
    ///
    /// This exists for the signal module's unit tests: they exercise the
    /// reference position without writing a bundle to disk. The byte and file
    /// loaders remain the production constructors and keep their column checks.
    #[cfg(test)]
    pub(crate) fn from_parts(
        data_version: String,
        config_id: String,
        period_from: Option<String>,
        period_to: Option<String>,
        bars: BTreeMap<u64, Vec<BarRow>>,
        events: BTreeMap<u64, Vec<EventView>>,
    ) -> Self {
        // Mirror the loader's order so a unit test exercises the same
        // deterministic collection the production path publishes.
        let mut bars = bars;
        for rows in bars.values_mut() {
            rows.sort_by_key(|row| row.bar);
        }
        let mut events = events;
        for rows in events.values_mut() {
            rows.sort_by_key(|event| {
                (
                    event.available_bar_index,
                    event.event_code,
                    event.occurred_bar_index,
                    event.event_type,
                    event.subtype,
                    event.source,
                )
            });
        }
        Self {
            data_version,
            config_id,
            period_from,
            period_to,
            bars,
            events,
            active_event_codes: None,
            published_state_fields: StateField::ALL.into_iter().collect(),
            measurement_columns: Vec::new(),
            timestamp_convention: TimestampConvention::Open,
        }
    }

    /// One timeframe's published bars, or `None`.
    #[must_use]
    pub fn bars(&self, timeframe_secs: u64) -> Option<&[BarRow]> {
        self.bars.get(&timeframe_secs).map(Vec::as_slice)
    }

    /// The closed execution bar at `bar_index`, or `None`.
    #[must_use]
    pub fn execution_bar(&self, timeframe_secs: u64, bar_index: usize) -> Option<&BarRow> {
        let bars = self.bars.get(&timeframe_secs)?;
        bars.binary_search_by_key(&bar_index, |row| row.bar)
            .ok()
            .map(|index| &bars[index])
    }

    /// Builds the one-bar snapshot the strategy engine may read.
    ///
    /// The execution view is first. Each context view is the latest bar whose
    /// close is at or before the execution bar's close, so a higher timeframe
    /// that is still forming is never read.
    #[must_use]
    pub fn input(
        &self,
        execution_timeframe_secs: u64,
        execution_bar_index: usize,
        window_bars: usize,
        context_timeframes: &[u64],
    ) -> Option<EventStrategyInput> {
        self.input_with_claims(
            execution_timeframe_secs,
            execution_bar_index,
            window_bars,
            context_timeframes,
            &[],
        )
        .ok()
        .flatten()
    }

    /// Builds the strategy snapshot with the typed measurements named by a
    /// `quantrule.strategy/v11` configuration.
    ///
    /// Fails closed when a requested claim's source column is absent from the
    /// bundle. A null reading is carried as `None`; the engine treats it as
    /// unavailable. The projection reads only the published bundle.
    ///
    /// # Errors
    ///
    /// Returns [`StrategyBundleError::Invalid`] when a requested reading column
    /// is not published by the bundle.
    pub fn input_with_claims(
        &self,
        execution_timeframe_secs: u64,
        execution_bar_index: usize,
        window_bars: usize,
        context_timeframes: &[u64],
        claims: &[quantrule_backtest::strategy::ClaimRequest],
    ) -> Result<Option<EventStrategyInput>, StrategyBundleError> {
        let Some(bars) = self.bars.get(&execution_timeframe_secs) else {
            return Ok(None);
        };
        let Ok(index) = bars.binary_search_by_key(&execution_bar_index, |row| row.bar) else {
            return Ok(None);
        };
        let row = &bars[index];
        let previous = index.checked_sub(1).and_then(|previous| bars.get(previous));
        let execution_contiguous = previous.is_some_and(|previous| {
            row.timestamp - previous.timestamp == execution_timeframe_secs as i64
        });
        let execution_interval = i64::try_from(execution_timeframe_secs).unwrap_or(i64::MAX);
        let execution_close = self
            .timestamp_convention
            .bar_end(row.timestamp, execution_interval);

        let execution_open_time = self
            .timestamp_convention
            .bar_start(row.timestamp, execution_interval);
        let mut timeframes = Vec::with_capacity(1 + context_timeframes.len());
        timeframes.push(view(
            row,
            execution_open_time,
            window_bars,
            self.events_for(execution_timeframe_secs, row.bar, window_bars),
            self.measurements_for(row, claims)?,
        ));
        for &context in context_timeframes {
            if context == execution_timeframe_secs {
                continue;
            }
            let Some(context_bars) = self.bars.get(&context) else {
                continue;
            };
            let context_interval = i64::try_from(context).unwrap_or(i64::MAX);
            let position = context_bars.partition_point(|candidate| {
                self.timestamp_convention
                    .bar_end(candidate.timestamp, context_interval)
                    <= execution_close
            });
            if position == 0 {
                continue;
            }
            let context_row = &context_bars[position - 1];
            let context_window =
                context_window_bars(window_bars, execution_timeframe_secs, context);
            let context_open_time = self
                .timestamp_convention
                .bar_start(context_row.timestamp, context_interval);
            timeframes.push(view(
                context_row,
                context_open_time,
                context_window,
                self.events_for(context, context_row.bar, context_window),
                self.measurements_for(context_row, claims)?,
            ));
        }

        Ok(Some(EventStrategyInput {
            execution_timeframe_secs,
            execution_bar_index,
            execution_open_time,
            execution_contiguous,
            timeframes,
        }))
    }

    fn measurements_for(
        &self,
        row: &BarRow,
        claims: &[quantrule_backtest::strategy::ClaimRequest],
    ) -> Result<Vec<quantrule_backtest::strategy::TypedMeasurement>, StrategyBundleError> {
        let mut measurements = Vec::new();
        for request in claims {
            if request.timeframe_secs != row.timeframe_secs {
                continue;
            }
            let claim = request.claim;
            let Some(column) = claim.source_column else {
                continue;
            };
            let Some(column_index) = self
                .measurement_columns
                .iter()
                .position(|name| *name == column)
            else {
                return Err(StrategyBundleError::Invalid {
                    path: PathBuf::from("readings.csv"),
                    message: format!(
                        "claim {} requires reading column '{column}', which the bundle does not publish",
                        claim.claim_id
                    ),
                });
            };
            let value = row.projected.get(column_index).copied().flatten();
            measurements.push(quantrule_backtest::strategy::TypedMeasurement {
                claim_id: claim.claim_id,
                subject: claim.subject,
                source_column: column,
                units: claim.units,
                timeframes: claim.timeframes,
                horizon_bars: claim.horizon_bars,
                model_version: claim.model_version,
                source_version: claim.source_version,
                definition_sha256: claim.definition_sha256,
                timeframe_secs: row.timeframe_secs,
                value,
                availability_bar_index: row.bar,
            });
        }
        Ok(measurements)
    }

    /// The declared canonical timestamp convention of the bundle.
    #[must_use]
    pub const fn timestamp_convention(&self) -> TimestampConvention {
        self.timestamp_convention
    }

    /// The published events for one timeframe.
    #[must_use]
    pub fn events(&self, timeframe_secs: u64) -> &[EventView] {
        self.events
            .get(&timeframe_secs)
            .map(Vec::as_slice)
            .unwrap_or(&[])
    }

    fn events_for(&self, timeframe_secs: u64, bar: usize, window_bars: usize) -> Vec<EventView> {
        let start = bar.saturating_sub(window_bars.saturating_sub(1));
        self.events(timeframe_secs)
            .iter()
            .filter(|event| event.available_bar_index <= bar && event.available_bar_index >= start)
            .copied()
            .collect()
    }
}

fn view(
    row: &BarRow,
    open_time: i64,
    _window_bars: usize,
    events: Vec<EventView>,
    measurements: Vec<quantrule_backtest::strategy::TypedMeasurement>,
) -> EventTimeframeView {
    EventTimeframeView {
        timeframe_secs: row.timeframe_secs,
        bar_index: row.bar,
        open_time,
        states: row.states,
        progression_stage: row.progression_stage,
        progression_leg_direction: row.progression_leg_direction,
        events,
        measurements,
    }
}

fn parse_provenance(bytes: &[u8], path: &Path) -> Result<StageProvenance, StrategyBundleError> {
    crate::artifact::provenance::load_model_bytes(bytes, path).map_err(strategy_bundle_error)
}

fn strategy_bundle_error(error: ProvenanceError) -> StrategyBundleError {
    match error {
        ProvenanceError::Read { path, source } => StrategyBundleError::Read { path, source },
        ProvenanceError::Invalid { path, message } => {
            StrategyBundleError::Invalid { path, message }
        }
    }
}

type ParsedReadings = (
    BTreeMap<u64, Vec<BarRow>>,
    Vec<&'static str>,
    BTreeSet<StateField>,
);

fn parse_readings(bytes: &[u8], path: &Path) -> Result<ParsedReadings, StrategyBundleError> {
    let table = Table::parse(bytes, path)?;
    let timeframe = table.column("timeframe_secs")?;
    let bar = table.column("bar")?;
    let timestamp = table.column("timestamp")?;
    let open = table.column("open")?;
    let high = table.column("high")?;
    let low = table.column("low")?;
    let close = table.column("close")?;
    let volume = table.optional_column("volume");
    let ema_stack = table.optional_column("ema_stack");
    let rsi_zone = table.optional_column("rsi_zone");
    let macd_state = table.optional_column("macd_state");
    let macd_histogram_state = table.optional_column("macd_histogram_state");
    let adx_regime = table.optional_column("adx_regime");
    let adx_slope = table.optional_column("adx_slope");
    let di_state = table.optional_column("di_state");
    let rvol_regime = table.optional_column("rvol_regime");
    let vol_regime = table.optional_column("vol_regime");
    let structure_state = table.optional_column("structure_state");
    let progression_stage = table.optional_column("progression_stage_code");
    let progression_direction = table.optional_column("progression_leg_direction");
    let atr = table.optional_column("atr");
    let projected_columns: Vec<(&'static str, usize)> =
        quantrule_backtest::strategy::registry::measurement_columns()
            .iter()
            .filter_map(|column| table.optional_column(column).map(|index| (*column, index)))
            .collect();
    let measurement_columns = projected_columns
        .iter()
        .map(|(column, _)| *column)
        .collect::<Vec<_>>();
    let mut published_state_fields = BTreeSet::new();
    for (present, field) in [
        (ema_stack, StateField::EmaStack),
        (rsi_zone, StateField::RsiZone),
        (macd_state, StateField::MacdState),
        (macd_histogram_state, StateField::MacdHistogramState),
        (adx_regime, StateField::AdxRegime),
        (adx_slope, StateField::AdxSlope),
        (di_state, StateField::DiState),
        (rvol_regime, StateField::RvolRegime),
        (vol_regime, StateField::VolRegime),
        (structure_state, StateField::StructureState),
        (progression_stage, StateField::ProgressionStage),
        (progression_direction, StateField::ProgressionLegDirection),
    ] {
        if present.is_some() {
            published_state_fields.insert(field);
        }
    }

    let mut bars: BTreeMap<u64, Vec<BarRow>> = BTreeMap::new();
    for (index, row) in table.rows.iter().enumerate() {
        let timeframe_secs = table.u64(row, timeframe, index)?;
        let bar_index = table.usize(row, bar, index)?;
        let row_timestamp = table.i64(row, timestamp, index)?;
        let series_index = u64::try_from(bar_index).map_err(|_| StrategyBundleError::Invalid {
            path: path.to_path_buf(),
            message: format!("row {} has a bar index that does not fit u64", index + 2),
        })?;
        let candle = Candle::new(
            series_index,
            row_timestamp,
            table.f64(row, open, index)?,
            table.f64(row, high, index)?,
            table.f64(row, low, index)?,
            table.f64(row, close, index)?,
            match volume {
                Some(column) => table.optional_f64(row, column, index)?,
                None => None,
            },
        )
        .map_err(|error| StrategyBundleError::Invalid {
            path: path.to_path_buf(),
            message: format!("row {} is not a valid candle: {error}", index + 2),
        })?;
        let states = ModelStates {
            ema_stack: optional_state(&table, row, ema_stack, index)?,
            rsi_zone: optional_state(&table, row, rsi_zone, index)?,
            macd_state: optional_state(&table, row, macd_state, index)?,
            macd_histogram_state: optional_state(&table, row, macd_histogram_state, index)?,
            adx_regime: optional_state(&table, row, adx_regime, index)?,
            adx_slope: optional_state(&table, row, adx_slope, index)?,
            di_state: optional_state(&table, row, di_state, index)?,
            rvol_regime: optional_state(&table, row, rvol_regime, index)?,
            vol_regime: optional_state(&table, row, vol_regime, index)?,
            structure_state: optional_state(&table, row, structure_state, index)?,
        };
        let mut projected = Vec::with_capacity(projected_columns.len());
        for (_, column) in &projected_columns {
            projected.push(table.optional_f64(row, *column, index)?);
        }
        bars.entry(timeframe_secs).or_default().push(BarRow {
            timeframe_secs,
            bar: bar_index,
            timestamp: row_timestamp,
            candle,
            states,
            progression_stage: optional_state(&table, row, progression_stage, index)?,
            progression_leg_direction: optional_state(&table, row, progression_direction, index)?,
            atr: optional_number(&table, row, atr, index)?,
            projected,
        });
    }

    for rows in bars.values_mut() {
        rows.sort_by_key(|row| row.bar);
        for pair in rows.windows(2) {
            if pair[0].bar == pair[1].bar {
                return Err(StrategyBundleError::Invalid {
                    path: path.to_path_buf(),
                    message: format!(
                        "timeframe {}s has two bars at index {}",
                        pair[0].timeframe_secs, pair[0].bar
                    ),
                });
            }
        }
    }
    Ok((bars, measurement_columns, published_state_fields))
}

fn optional_state(
    table: &Table,
    row: &[String],
    column: Option<usize>,
    index: usize,
) -> Result<Option<i8>, StrategyBundleError> {
    match column {
        Some(column) => table.optional_i8(row, column, index),
        None => Ok(None),
    }
}

fn optional_number(
    table: &Table,
    row: &[String],
    column: Option<usize>,
    index: usize,
) -> Result<Option<f64>, StrategyBundleError> {
    match column {
        Some(column) => table.optional_f64(row, column, index),
        None => Ok(None),
    }
}

fn parse_events(
    bytes: &[u8],
    path: &Path,
) -> Result<BTreeMap<u64, Vec<EventView>>, StrategyBundleError> {
    let table = Table::parse(bytes, path)?;
    let timeframe = table.column("timeframe_secs")?;
    let event_code = table.column("event_code")?;
    let event_type = table.column("event_type_code")?;
    let subtype = table.column("event_subtype_code")?;
    let source = table.column("source_code")?;
    let occurred = table.column("occurred_bar_index")?;
    let available = table.column("available_bar_index")?;
    let direction = table.column("direction_code")?;
    let reference_code = table.column("reference_code")?;
    let primary = table.column("primary_value")?;
    let reference = table.column("reference_value")?;

    let mut events: BTreeMap<u64, Vec<EventView>> = BTreeMap::new();
    for (index, row) in table.rows.iter().enumerate() {
        let timeframe_secs = table.u64(row, timeframe, index)?;
        let event_code = table.u16(row, event_code, index)?;
        let event_type = table.u8(row, event_type, index)?;
        let subtype = table.u8(row, subtype, index)?;
        let source = table.u16(row, source, index)?;
        // The registry is the authority: an unregistered identity and a
        // diagnostic identity are not part of the strategy snapshot.
        if !quantrule_backtest::strategy::registry::lookup_key(
            event_type, subtype, source, event_code,
        )
        .is_some_and(|identity| {
            identity.role != quantrule_backtest::strategy::EventRole::Diagnostic
        }) {
            continue;
        }
        let view = EventView {
            event_code,
            event_type,
            subtype,
            source,
            direction: table.i8(row, direction, index)?,
            occurred_bar_index: table.usize(row, occurred, index)?,
            available_bar_index: table.usize(row, available, index)?,
            reference_code: table.optional_u32(row, reference_code, index)?,
            primary_value: table.optional_f64(row, primary, index)?,
            reference_value: table.optional_f64(row, reference, index)?,
        };
        events.entry(timeframe_secs).or_default().push(view);
    }
    for rows in events.values_mut() {
        rows.sort_by_key(|event| {
            (
                event.available_bar_index,
                event.event_code,
                event.occurred_bar_index,
                event.event_type,
                event.subtype,
                event.source,
            )
        });
    }
    Ok(events)
}

fn read_bytes(path: &Path) -> Result<Vec<u8>, StrategyBundleError> {
    fs::read(path).map_err(|source| StrategyBundleError::Read {
        path: path.to_path_buf(),
        source,
    })
}

struct Table {
    header: Vec<String>,
    rows: Vec<Vec<String>>,
}

impl Table {
    fn parse(bytes: &[u8], path: &Path) -> Result<Self, StrategyBundleError> {
        let text = std::str::from_utf8(bytes).map_err(|error| StrategyBundleError::Invalid {
            path: path.to_path_buf(),
            message: format!("the artifact is not UTF-8: {error}"),
        })?;
        let mut lines = text.lines();
        let header = lines.next().ok_or_else(|| StrategyBundleError::Invalid {
            path: path.to_path_buf(),
            message: "the file is empty".to_owned(),
        })?;
        let header = split_row(path, header)?;
        let mut rows = Vec::new();
        for (number, line) in lines.enumerate() {
            if line.is_empty() {
                continue;
            }
            let row = split_row(path, line)?;
            if row.len() != header.len() {
                return Err(StrategyBundleError::Invalid {
                    path: path.to_path_buf(),
                    message: format!(
                        "row {} has {} fields; the header has {}",
                        number + 2,
                        row.len(),
                        header.len()
                    ),
                });
            }
            rows.push(row);
        }
        Ok(Self { header, rows })
    }

    fn column(&self, name: &str) -> Result<usize, StrategyBundleError> {
        self.header
            .iter()
            .position(|column| column == name)
            .ok_or_else(|| StrategyBundleError::Invalid {
                path: PathBuf::from("the model bundle"),
                message: format!("the required column '{name}' is missing"),
            })
    }

    /// A column that older bundles may not carry. A missing column reads as a
    /// null state, so a strategy that does not use it can still replay an old
    /// bundle.
    fn optional_column(&self, name: &str) -> Option<usize> {
        self.header.iter().position(|column| column == name)
    }

    fn field<'a>(&self, row: &'a [String], column: usize, _number: usize) -> &'a str {
        row.get(column)
            .map(String::as_str)
            .unwrap_or_default()
            .trim()
    }

    fn u64(
        &self,
        row: &[String],
        column: usize,
        number: usize,
    ) -> Result<u64, StrategyBundleError> {
        parse_value(
            self.field(row, column, number),
            number,
            "an unsigned integer",
        )
    }

    fn usize(
        &self,
        row: &[String],
        column: usize,
        number: usize,
    ) -> Result<usize, StrategyBundleError> {
        let value = self.u64(row, column, number)?;
        usize::try_from(value).map_err(|_| StrategyBundleError::Invalid {
            path: PathBuf::from("the model bundle"),
            message: format!("row {number} has a bar index that does not fit this platform"),
        })
    }

    fn i64(
        &self,
        row: &[String],
        column: usize,
        number: usize,
    ) -> Result<i64, StrategyBundleError> {
        parse_value(self.field(row, column, number), number, "a signed integer")
    }

    fn f64(
        &self,
        row: &[String],
        column: usize,
        number: usize,
    ) -> Result<f64, StrategyBundleError> {
        parse_value(self.field(row, column, number), number, "a finite number")
    }

    fn u8(&self, row: &[String], column: usize, number: usize) -> Result<u8, StrategyBundleError> {
        let value = self.u64(row, column, number)?;
        u8::try_from(value).map_err(|_| StrategyBundleError::Invalid {
            path: PathBuf::from("the model bundle"),
            message: format!("row {number} has a value outside u8"),
        })
    }

    fn u16(
        &self,
        row: &[String],
        column: usize,
        number: usize,
    ) -> Result<u16, StrategyBundleError> {
        let value = self.u64(row, column, number)?;
        u16::try_from(value).map_err(|_| StrategyBundleError::Invalid {
            path: PathBuf::from("the model bundle"),
            message: format!("row {number} has a value outside u16"),
        })
    }

    fn i8(&self, row: &[String], column: usize, number: usize) -> Result<i8, StrategyBundleError> {
        let value = self.i64(row, column, number)?;
        i8::try_from(value).map_err(|_| StrategyBundleError::Invalid {
            path: PathBuf::from("the model bundle"),
            message: format!("row {number} has a value outside i8"),
        })
    }

    fn optional_i8(
        &self,
        row: &[String],
        column: usize,
        number: usize,
    ) -> Result<Option<i8>, StrategyBundleError> {
        let value = self.field(row, column, number);
        if value.is_empty() {
            Ok(None)
        } else {
            Ok(Some(parse_value(value, number, "a signed integer")?))
        }
    }

    fn optional_u32(
        &self,
        row: &[String],
        column: usize,
        number: usize,
    ) -> Result<Option<u32>, StrategyBundleError> {
        let value = self.field(row, column, number);
        if value.is_empty() {
            Ok(None)
        } else {
            let parsed: u64 = parse_value(value, number, "an unsigned integer")?;
            u32::try_from(parsed)
                .map(Some)
                .map_err(|_| StrategyBundleError::Invalid {
                    path: PathBuf::from("the model bundle"),
                    message: format!("row {number} has a value outside u32"),
                })
        }
    }

    fn optional_f64(
        &self,
        row: &[String],
        column: usize,
        number: usize,
    ) -> Result<Option<f64>, StrategyBundleError> {
        let value = self.field(row, column, number);
        if value.is_empty() {
            Ok(None)
        } else {
            Ok(Some(parse_value(value, number, "a finite number")?))
        }
    }
}

fn split_row(path: &Path, line: &str) -> Result<Vec<String>, StrategyBundleError> {
    if line.contains('"') {
        return Err(StrategyBundleError::Invalid {
            path: path.to_path_buf(),
            message: "quoted fields are not supported in a model artifact".to_owned(),
        });
    }
    Ok(line.split(',').map(str::to_owned).collect())
}

fn parse_value<T: std::str::FromStr>(
    value: &str,
    number: usize,
    expected: &str,
) -> Result<T, StrategyBundleError> {
    value.parse().map_err(|_| StrategyBundleError::Invalid {
        path: PathBuf::from("the model bundle"),
        message: format!("row {number} has {value:?}; expected {expected}"),
    })
}

#[cfg(test)]
mod tests;
