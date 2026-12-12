//! The pre-registered criteria a run records before the first mark.
//!
//! The create request carries the researcher's criteria as text. When that
//! text is a JSON object in this module's shape, the service reads the window
//! selection, the oracle criterion, the check thresholds, and the indicator
//! panel from it. Any other text is recorded verbatim and the documented
//! defaults apply, because a human writes the premise and the criterion in
//! prose before a run exists.
//!
//! Every resolved value is recorded on the run and covered by the inputs
//! digest, so the same bundle, seed, and criteria select the same windows.

use std::collections::BTreeMap;

use quantrule_simulation::{
    CheckConfig, Control, OracleSpec, SideFilter, WindowSpec, parse_utc, utc_from_seconds,
};
use serde::{Deserialize, Serialize};

use crate::bundle::LoadedBundle;

/// The default indicator-panel code: RSI.
pub const DEFAULT_PANEL_CODE: u32 = 2;
/// The default window length, in bars.
pub const DEFAULT_WINDOW_BARS: usize = 500;
/// The default candidate zone inside a window.
pub const DEFAULT_CANDIDATE_ZONE: (usize, usize) = (80, 120);
/// The default maximum window count.
pub const DEFAULT_MAX_WINDOWS: usize = 48;
/// The default minimum window count.
pub const DEFAULT_MIN_WINDOWS: usize = 30;
/// The default overlap allowance.
pub const DEFAULT_OVERLAP_BARS: usize = 40;
/// The default check horizon, in bars.
pub const DEFAULT_CHECK_HORIZON: usize = 20;
/// The default confirmation delay, in bars.
pub const DEFAULT_CONFIRMATION_BARS: usize = 1;
/// The default round-trip cost proxy, in basis points.
pub const DEFAULT_COST_BPS: f64 = 6.0;

/// The declared simulation partition.
pub const SIMULATION_PARTITION: &str = "strategy_dev";
/// The first label date.
pub const LABEL_FROM: &str = "2018-01-01";
/// The last label date.
pub const LABEL_TO: &str = "2019-12-31";
/// The first check date.
pub const CHECK_FROM: &str = "2020-01-01";
/// The last check date.
pub const CHECK_TO: &str = "2022-12-31";
/// The model identity the simulation workflow accepts.
pub const ENTRY_MODEL_VERSION: &str = "model:price-core@2026-12-12";
/// The registry identity the simulation workflow accepts.
pub const ENTRY_REGISTRY_VERSION: &str = "2026-12-12.2";

/// Why a criteria document or a resolved parameter is unusable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CriteriaError {
    /// The JSON is malformed or names an unknown field.
    Json(String),
    /// A window parameter cannot produce a selection.
    Window(String),
    /// The oracle criterion is impossible.
    Oracle(String),
    /// A check threshold is unusable.
    Check(String),
    /// A date is not an ISO UTC date.
    Date(String),
    /// The bundle identity is not the simulation entry condition.
    Identity(String),
    /// The bundle publishes no event code to select on.
    NoEvents,
    /// The named indicator panel is unknown.
    Panel(String),
}

impl std::fmt::Display for CriteriaError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Json(message) => formatter.write_str(message),
            Self::Window(message) => formatter.write_str(message),
            Self::Oracle(message) => formatter.write_str(message),
            Self::Check(message) => formatter.write_str(message),
            Self::Date(message) => formatter.write_str(message),
            Self::Identity(message) => formatter.write_str(message),
            Self::NoEvents => formatter.write_str("the bundle publishes no event code"),
            Self::Panel(value) => write!(formatter, "the panel {value:?} is not rsi, rvol, or adx"),
        }
    }
}

impl std::error::Error for CriteriaError {}

/// The window-selection parameters a criteria document may override.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct WindowCriteria {
    /// The event codes a candidate bar must publish.
    pub event_codes: Option<Vec<u32>>,
    /// Bars in one window.
    pub window_bars: Option<usize>,
    /// The inclusive lower and exclusive upper candidate position.
    pub candidate_zone: Option<(usize, usize)>,
    /// The most windows to select.
    pub max_windows: Option<usize>,
    /// The fewest windows a run needs.
    pub min_windows: Option<usize>,
    /// The overlap allowance.
    pub overlap_bars: Option<usize>,
    /// The first candidate date, ISO UTC.
    pub from: Option<String>,
    /// The last candidate date, ISO UTC.
    pub to: Option<String>,
}

/// The check thresholds a criteria document may override.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct CheckCriteria {
    /// The event code the rule reads.
    pub event_code: Option<u32>,
    /// The first event-bar date, ISO UTC.
    pub from: Option<String>,
    /// The last event-bar date, ISO UTC.
    pub to: Option<String>,
    /// Bars held after entry.
    pub horizon_bars: Option<usize>,
    /// Bars between the event and the entry.
    pub confirmation_bars: Option<usize>,
    /// The round-trip cost proxy, in basis points.
    pub cost_bps: Option<f64>,
    /// `event` or `bars`.
    pub control: Option<String>,
    /// The filters per side, keyed by side name.
    pub sides: Option<BTreeMap<String, SideFilter>>,
}

/// The criteria document a run may record.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Criteria {
    /// The window-selection overrides.
    pub window: Option<WindowCriteria>,
    /// The oracle criterion.
    pub oracle: Option<OracleSpec>,
    /// The check overrides.
    pub check: Option<CheckCriteria>,
    /// `rsi`, `rvol`, or `adx`.
    pub panel: Option<String>,
}

impl Criteria {
    /// Parse the criteria text.
    ///
    /// A blank value or prose that does not begin with `{` records no override
    /// and uses the defaults. A document that begins with `{` must parse
    /// strictly; a typo is refused rather than silently defaulted.
    ///
    /// # Errors
    ///
    /// Returns [`CriteriaError::Json`] when the text begins with `{` and does
    /// not decode.
    pub fn parse(text: &str) -> Result<Self, CriteriaError> {
        let trimmed = text.trim();
        if trimmed.is_empty() || !trimmed.starts_with('{') {
            return Ok(Self::default());
        }
        serde_json::from_str(trimmed).map_err(|error| CriteriaError::Json(error.to_string()))
    }

    /// Resolve the window-selection parameters for one bundle and seed.
    ///
    /// # Errors
    ///
    /// Returns [`CriteriaError::Window`] when the parameters cannot produce a
    /// selection, [`CriteriaError::Date`] when a date is malformed, and
    /// [`CriteriaError::NoEvents`] when neither the document nor the bundle
    /// names an event code.
    pub fn window_spec(
        &self,
        bundle: &LoadedBundle,
        seed: u64,
    ) -> Result<WindowSpec, CriteriaError> {
        let window = self.window.clone().unwrap_or_default();
        let mut codes: Vec<u32> = match window.event_codes {
            Some(codes) => codes,
            None => {
                let mut codes: Vec<u32> = bundle
                    .bundle
                    .events
                    .iter()
                    .map(|event| event.code)
                    .collect();
                codes.sort_unstable();
                codes.dedup();
                codes
            }
        };
        codes.sort_unstable();
        codes.dedup();
        if codes.is_empty() {
            return Err(CriteriaError::NoEvents);
        }
        let from_ts = match window.from.as_deref() {
            Some(value) => parse_date(value)?,
            None => partition_start(LABEL_FROM)?,
        };
        let to_ts = match window.to.as_deref() {
            Some(value) => parse_date(value)?,
            None => partition_end(LABEL_TO)?,
        };
        ensure_within(
            "label",
            from_ts,
            to_ts,
            LABEL_FROM,
            LABEL_TO,
            CriteriaError::Window,
        )?;
        let spec = WindowSpec {
            event_codes: codes,
            window_bars: window.window_bars.unwrap_or(DEFAULT_WINDOW_BARS),
            candidate_zone: window.candidate_zone.unwrap_or(DEFAULT_CANDIDATE_ZONE),
            max_windows: window.max_windows.unwrap_or(DEFAULT_MAX_WINDOWS),
            min_windows: window.min_windows.unwrap_or(DEFAULT_MIN_WINDOWS),
            seed,
            overlap_bars: window.overlap_bars.unwrap_or(DEFAULT_OVERLAP_BARS),
            from_ts: Some(from_ts),
            to_ts: Some(to_ts),
        };
        spec.validate()
            .map_err(|error| CriteriaError::Window(error.to_string()))?;
        Ok(spec)
    }

    /// Resolve the oracle criterion, or its documented default.
    ///
    /// # Errors
    ///
    /// Returns [`CriteriaError::Oracle`] when the criterion is impossible.
    pub fn oracle_spec(&self) -> Result<OracleSpec, CriteriaError> {
        let spec = self.oracle.unwrap_or(OracleSpec {
            horizon_bars: 60,
            target_atr: 2.0,
            stop_atr: 1.0,
            bad_stop_atr: 1.5,
            bad_target_atr: 1.0,
            entry_offset_max: 2,
        });
        spec.validate()
            .map_err(|error| CriteriaError::Oracle(error.to_string()))?;
        Ok(spec)
    }

    /// Resolve the check thresholds for one run.
    ///
    /// # Errors
    ///
    /// Returns [`CriteriaError::Check`] when a threshold is unusable and
    /// [`CriteriaError::Date`] when a date is malformed.
    pub fn check_config(
        &self,
        run_id: &str,
        window_spec: &WindowSpec,
    ) -> Result<CheckConfig, CriteriaError> {
        let check = self.check.clone().unwrap_or_default();
        let event_code = check
            .event_code
            .or_else(|| window_spec.event_codes.first().copied())
            .ok_or(CriteriaError::NoEvents)?;
        let from = match check.from.as_deref() {
            Some(value) => parse_date(value)?,
            None => partition_start(CHECK_FROM)?,
        };
        let to = match check.to.as_deref() {
            Some(value) => parse_date(value)?,
            None => partition_end(CHECK_TO)?,
        };
        ensure_within(
            "check",
            from,
            to,
            CHECK_FROM,
            CHECK_TO,
            CriteriaError::Check,
        )?;
        let control = match check.control.as_deref().unwrap_or("event") {
            "event" => Control::Event,
            "bars" => Control::Bars,
            other => {
                return Err(CriteriaError::Check(format!(
                    "the control {other:?} is not event or bars"
                )));
            }
        };
        let sides = check.sides.unwrap_or_else(|| {
            BTreeMap::from([
                ("long".to_owned(), SideFilter::default()),
                ("short".to_owned(), SideFilter::default()),
            ])
        });
        validate_sides(&sides)?;
        let cost_bps = check.cost_bps.unwrap_or(DEFAULT_COST_BPS);
        if !cost_bps.is_finite() || cost_bps < 0.0 {
            return Err(CriteriaError::Check(
                "the cost proxy must be a finite, non-negative number".to_owned(),
            ));
        }
        let config = CheckConfig {
            run_id: run_id.to_owned(),
            event_code,
            from,
            to,
            from_text: utc_from_seconds(from),
            to_text: utc_from_seconds(to),
            horizon_bars: check.horizon_bars.unwrap_or(DEFAULT_CHECK_HORIZON),
            confirmation_bars: check.confirmation_bars.unwrap_or(DEFAULT_CONFIRMATION_BARS),
            cost_bps,
            control,
            sides,
        };
        config
            .validate()
            .map_err(|error| CriteriaError::Check(error.to_string()))?;
        Ok(config)
    }
}

/// Refuse a side key or filter value the check cannot interpret.
fn validate_sides(sides: &BTreeMap<String, SideFilter>) -> Result<(), CriteriaError> {
    if sides.is_empty() {
        return Err(CriteriaError::Check(
            "the check must name long or short".to_owned(),
        ));
    }
    for (side, filter) in sides {
        if side != "long" && side != "short" {
            return Err(CriteriaError::Check(format!(
                "the side {side:?} is not long or short"
            )));
        }
        if let Some(bucket) = &filter.atr_bucket
            && bucket != "ge1"
            && bucket != "lt1"
        {
            return Err(CriteriaError::Check(format!(
                "the ATR bucket {bucket:?} is not ge1 or lt1"
            )));
        }
        if let Some(column) = &filter.wick_column
            && !matches!(
                column.as_str(),
                "close_position"
                    | "upper_wick_ratio"
                    | "lower_wick_ratio"
                    | "body_ratio"
                    | "last_pivot_low"
                    | "last_pivot_high"
                    | "rsi"
                    | "rvol"
                    | "adx"
                    | "atr_ratio"
            )
        {
            return Err(CriteriaError::Check(format!(
                "the wick column {column:?} is not a published reading"
            )));
        }
        for value in [
            filter.rvol_min,
            filter.wick_min,
            filter.close_min,
            filter.close_max,
        ]
        .into_iter()
        .flatten()
        {
            if !value.is_finite() {
                return Err(CriteriaError::Check(
                    "a side filter must be a finite number".to_owned(),
                ));
            }
        }
        if filter
            .close_min
            .zip(filter.close_max)
            .is_some_and(|(min, max)| min > max)
        {
            return Err(CriteriaError::Check(
                "the close-position minimum is above its maximum".to_owned(),
            ));
        }
        if filter.direction_only == Some(true) && filter.opposite_direction == Some(true) {
            return Err(CriteriaError::Check(
                "a side cannot require both agreeing and opposite direction".to_owned(),
            ));
        }
    }
    Ok(())
}

impl Criteria {
    ///
    /// # Errors
    ///
    /// Returns [`CriteriaError::Panel`] when the panel is not one of the three
    /// implemented readings.
    pub fn panel(&self) -> Result<(u32, &'static str), CriteriaError> {
        match self.panel.as_deref().unwrap_or("rsi") {
            "rsi" => Ok((2, "rsi")),
            "rvol" => Ok((4, "rvol")),
            "adx" => Ok((9, "adx")),
            other => Err(CriteriaError::Panel(other.to_owned())),
        }
    }
}

/// Refuse a bundle that the simulation entry condition does not name.
///
/// # Errors
///
/// Returns [`CriteriaError::Identity`] when the model or registry version is
/// not the one the workflow accepts.
pub fn ensure_entry_identity(bundle: &LoadedBundle) -> Result<(), CriteriaError> {
    if bundle.model_version != ENTRY_MODEL_VERSION
        || bundle.registry_version != ENTRY_REGISTRY_VERSION
    {
        return Err(CriteriaError::Identity(format!(
            "the bundle identity is {}/{}; simulation requires {ENTRY_MODEL_VERSION}/{ENTRY_REGISTRY_VERSION}",
            bundle.model_version, bundle.registry_version
        )));
    }
    Ok(())
}

/// Refuse a bundle whose coverage leaves the declared `strategy_dev` partition.
///
/// # Errors
///
/// Returns [`CriteriaError::Date`] when the bundle starts before the label
/// partition or ends after the check partition.
pub fn ensure_partition_coverage(bundle: &LoadedBundle) -> Result<(), CriteriaError> {
    let start = partition_start(LABEL_FROM)?;
    let end = partition_end(CHECK_TO)?;
    let first = bundle.first_timestamp();
    let last = bundle.last_timestamp();
    if first < start || last > end {
        return Err(CriteriaError::Date(format!(
            "the bundle covers {} to {}; simulation may read only {SIMULATION_PARTITION} {LABEL_FROM}..{CHECK_TO}",
            utc_from_seconds(first),
            utc_from_seconds(last)
        )));
    }
    Ok(())
}

fn partition_start(value: &str) -> Result<i64, CriteriaError> {
    parse_date(value)
}

fn partition_end(value: &str) -> Result<i64, CriteriaError> {
    parse_date(value).map(|start| start + 86_399)
}

fn ensure_within(
    label: &str,
    from: i64,
    to: i64,
    first: &str,
    last: &str,
    error: fn(String) -> CriteriaError,
) -> Result<(), CriteriaError> {
    let start = partition_start(first)?;
    let end = partition_end(last)?;
    if from > to {
        return Err(error(format!("the {label} window ends before it starts")));
    }
    if from < start || to > end {
        return Err(error(format!(
            "the {label} window must stay within {first}..{last}"
        )));
    }
    Ok(())
}

fn parse_date(value: &str) -> Result<i64, CriteriaError> {
    parse_utc(value).map_err(|_| CriteriaError::Date(value.to_owned()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_window_is_five_hundred_bars() {
        assert_eq!(DEFAULT_WINDOW_BARS, 500);
    }

    #[test]
    fn prose_is_recorded_and_defaults_apply() {
        let criteria = Criteria::parse("min_events=30; mean net > 0").expect("criteria");
        assert_eq!(criteria, Criteria::default());
    }

    #[test]
    fn a_json_document_overrides_the_window_and_panel() {
        let text = serde_json::json!({
            "window": {"event_codes": [149], "window_bars": 60, "candidate_zone": [10, 20]},
            "check": {"event_code": 149},
            "panel": "rvol"
        })
        .to_string();
        let criteria = Criteria::parse(&text).expect("criteria");
        assert_eq!(criteria.panel().expect("panel"), (4, "rvol"));
        assert_eq!(
            criteria.window.expect("window").event_codes,
            Some(vec![149])
        );
    }

    #[test]
    fn a_malformed_document_is_refused() {
        assert!(matches!(
            Criteria::parse("{\"window\": "),
            Err(CriteriaError::Json(_))
        ));
        assert!(matches!(
            Criteria::parse("{\"unknown\": 1}"),
            Err(CriteriaError::Json(_))
        ));
    }

    #[test]
    fn an_unknown_panel_is_refused() {
        let criteria = Criteria {
            panel: Some("macd".to_owned()),
            ..Criteria::default()
        };
        assert!(matches!(criteria.panel(), Err(CriteriaError::Panel(_))));
    }
}

#[cfg(test)]
mod validation_tests {
    use super::*;
    use quantrule_simulation::WindowSpec;

    fn spec() -> WindowSpec {
        WindowSpec {
            event_codes: vec![149],
            window_bars: 60,
            candidate_zone: (10, 20),
            max_windows: 10,
            min_windows: 1,
            seed: 0,
            overlap_bars: 0,
            from_ts: Some(0),
            to_ts: Some(1),
        }
    }

    fn criteria(sides: BTreeMap<String, SideFilter>) -> Criteria {
        Criteria {
            check: Some(CheckCriteria {
                sides: Some(sides),
                ..CheckCriteria::default()
            }),
            ..Criteria::default()
        }
    }

    #[test]
    fn a_misspelled_side_is_refused() {
        let sides = BTreeMap::from([("lng".to_owned(), SideFilter::default())]);
        assert!(criteria(sides).check_config("sim", &spec()).is_err());
    }

    #[test]
    fn an_unknown_atr_bucket_is_refused() {
        let filter = SideFilter {
            atr_bucket: Some("ge2".to_owned()),
            ..SideFilter::default()
        };
        let sides = BTreeMap::from([("long".to_owned(), filter)]);
        assert!(criteria(sides).check_config("sim", &spec()).is_err());
    }

    #[test]
    fn valid_sides_and_buckets_pass() {
        for bucket in [None, Some("ge1".to_owned()), Some("lt1".to_owned())] {
            let filter = SideFilter {
                atr_bucket: bucket,
                ..SideFilter::default()
            };
            let sides = BTreeMap::from([
                ("long".to_owned(), filter.clone()),
                ("short".to_owned(), filter),
            ]);
            assert!(criteria(sides).check_config("sim", &spec()).is_ok());
        }
    }

    #[test]
    fn an_unbounded_entry_offset_is_refused() {
        let criteria = Criteria {
            oracle: Some(OracleSpec {
                horizon_bars: 60,
                target_atr: 2.0,
                stop_atr: 1.0,
                bad_stop_atr: 1.5,
                bad_target_atr: 1.0,
                entry_offset_max: quantrule_simulation::oracle::MAX_ENTRY_OFFSET + 1,
            }),
            ..Criteria::default()
        };
        assert!(matches!(
            criteria.oracle_spec(),
            Err(CriteriaError::Oracle(_))
        ));
    }

    #[test]
    fn an_unbounded_check_horizon_is_refused() {
        let criteria = Criteria {
            check: Some(CheckCriteria {
                horizon_bars: Some(quantrule_simulation::check::MAX_CHECK_HORIZON_BARS + 1),
                ..CheckCriteria::default()
            }),
            ..Criteria::default()
        };
        assert!(criteria.check_config("sim", &spec()).is_err());
    }

    #[test]
    fn an_unbounded_confirmation_delay_is_refused() {
        let criteria = Criteria {
            check: Some(CheckCriteria {
                confirmation_bars: Some(quantrule_simulation::check::MAX_CONFIRMATION_BARS + 1),
                ..CheckCriteria::default()
            }),
            ..Criteria::default()
        };
        assert!(criteria.check_config("sim", &spec()).is_err());
    }
}
