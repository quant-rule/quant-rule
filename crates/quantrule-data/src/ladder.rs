//! Streaming a timeframe ladder.
//!
//! Inspection needs counts, and a run needs the bars themselves. Both fold the
//! same buckets [`crate::TimeframeSet`] publishes, so a count, an emitted candle,
//! and a published series cannot disagree.

use crate::bucket::Bucket;
use crate::metadata::TimestampConvention;
use crate::time::{TimestampError, is_supported_timestamp};
use crate::timeframe_set::{check_m1_alignment, series_position};
use crate::{Candle, CandleError, CandleValues, Timeframe, TimeframeError, WindowError};

/// One event from a ladder fold.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LadderEmission {
    /// A complete bar.
    Bar(Timeframe, CandleValues),
    /// A bucket that ended before every expected M1 candle arrived. The stamp
    /// is the bucket's UTC start.
    Partial(Timeframe, i64),
}

/// Streams a ladder without retaining it.
///
/// Feed closed M1 candles in strictly increasing order, then call
/// [`LadderWriter::finish`] so a complete trailing bucket is emitted.
#[derive(Debug, Clone, PartialEq)]
pub struct LadderWriter {
    buckets: [Option<Bucket>; 4],
    last_timestamp: Option<i64>,
    finished: bool,
    timestamp_convention: TimestampConvention,
}

impl LadderWriter {
    /// Creates an empty writer with the legacy open timestamp convention.
    #[must_use]
    pub fn new() -> Self {
        Self {
            buckets: [None; 4],
            last_timestamp: None,
            finished: false,
            timestamp_convention: TimestampConvention::Open,
        }
    }

    /// Creates an empty writer for source rows with an explicit timestamp
    /// convention.
    #[must_use]
    pub fn with_convention(convention: TimestampConvention) -> Self {
        Self {
            timestamp_convention: convention,
            ..Self::new()
        }
    }

    /// Accepts one M1 candle and emits every bar or partial it closes.
    ///
    /// # Errors
    ///
    /// Returns [`TimeframeError::Window`] for an unsupported, duplicate, or
    /// out-of-order timestamp, [`TimeframeError::MisalignedM1Timestamp`] when
    /// the row is not on a whole-minute boundary, and
    /// [`TimeframeError::VolumeOverflow`] when a bucket sum is no longer finite.
    pub fn push<F>(&mut self, values: CandleValues, emit: &mut F) -> Result<(), TimeframeError>
    where
        F: FnMut(LadderEmission),
    {
        self.validate(values)?;
        self.push_validated(values, emit)
    }

    /// Applies one candle that [`LadderWriter::validate`] has accepted.
    ///
    /// The validation checks every bucket sum that this call can add, so every
    /// fallible operation has already been decided before the first mutation.
    fn push_validated<F>(
        &mut self,
        values: CandleValues,
        emit: &mut F,
    ) -> Result<(), TimeframeError>
    where
        F: FnMut(LadderEmission),
    {
        self.last_timestamp = Some(values.timestamp);
        emit(LadderEmission::Bar(Timeframe::M1, values));

        for (index, timeframe) in Timeframe::DERIVED.iter().enumerate() {
            let source_bar_start = self.timestamp_convention.bar_start(values.timestamp, 60);
            let bucket_start = timeframe.bucket_start(source_bar_start);
            let transition =
                self.buckets[index].is_some_and(|bucket| bucket.start() != bucket_start);
            if transition && let Some(bucket) = self.buckets[index].take() {
                Self::record(*timeframe, bucket, emit);
            }
            match &mut self.buckets[index] {
                Some(bucket) => bucket.push(values).map_err(|error| match error {
                    crate::bucket::BucketError::VolumeOverflow { bucket_start } => {
                        TimeframeError::VolumeOverflow { bucket_start }
                    }
                })?,
                None => {
                    self.buckets[index] =
                        Some(Bucket::new(*timeframe, values, self.timestamp_convention));
                }
            }
        }
        Ok(())
    }

    /// Finalizes the trailing buckets. Calling it again is a no-op.
    pub fn finish<F>(&mut self, emit: &mut F)
    where
        F: FnMut(LadderEmission),
    {
        if self.finished {
            return;
        }
        for (index, timeframe) in Timeframe::DERIVED.iter().enumerate() {
            if let Some(bucket) = self.buckets[index].take() {
                Self::record(*timeframe, bucket, emit);
            }
        }
        self.finished = true;
    }

    /// Whether [`LadderWriter::finish`] has been called.
    #[must_use]
    pub const fn is_finished(&self) -> bool {
        self.finished
    }

    fn validate(&self, values: CandleValues) -> Result<(), TimeframeError> {
        if self.finished {
            return Err(TimeframeError::Finished);
        }
        if !is_supported_timestamp(values.timestamp) {
            return Err(TimeframeError::Window(WindowError::Candle(
                CandleError::Timestamp(TimestampError::UnsupportedYear),
            )));
        }
        check_m1_alignment(values.timestamp)?;
        if let Some(previous) = self.last_timestamp {
            if values.timestamp == previous {
                return Err(WindowError::DuplicateTimestamp {
                    timestamp: previous,
                }
                .into());
            }
            if values.timestamp < previous {
                return Err(WindowError::OutOfOrderTimestamp {
                    previous,
                    current: values.timestamp,
                }
                .into());
            }
        }
        // The streaming ladder must enforce the same OHLC invariants as the
        // retained timeframe set; a raw source value can otherwise bypass them.
        Candle::new(
            0,
            values.timestamp,
            values.open,
            values.high,
            values.low,
            values.close,
            values.volume,
        )
        .map_err(|error| TimeframeError::from(WindowError::Candle(error)))?;
        // Check every bucket sum this candle can change before the writer
        // mutates a bucket or emits a bar. A rejected row then leaves both the
        // writer and the LadderSummary exactly as they were.
        for (index, timeframe) in Timeframe::DERIVED.iter().enumerate() {
            let source_bar_start = self.timestamp_convention.bar_start(values.timestamp, 60);
            if let Some(bucket) = self.buckets[index]
                && bucket.start() == timeframe.bucket_start(source_bar_start)
            {
                let mut candidate = bucket;
                candidate.push(values).map_err(|error| match error {
                    crate::bucket::BucketError::VolumeOverflow { bucket_start } => {
                        TimeframeError::VolumeOverflow { bucket_start }
                    }
                })?;
            }
        }
        Ok(())
    }

    fn record<F>(timeframe: Timeframe, bucket: Bucket, emit: &mut F)
    where
        F: FnMut(LadderEmission),
    {
        if bucket.is_complete() {
            emit(LadderEmission::Bar(timeframe, bucket.into_values()));
        } else {
            emit(LadderEmission::Partial(timeframe, bucket.start()));
        }
    }
}

impl Default for LadderWriter {
    fn default() -> Self {
        Self::new()
    }
}

/// Counts and coverage for one timeframe.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeframeCoverage {
    /// Which timeframe this covers.
    pub timeframe: Timeframe,
    /// Complete bars.
    pub bars: u64,
    /// Incomplete buckets at the end of the input.
    pub partial_buckets: u64,
    /// Incomplete buckets before the end of the input: each is a gap and one
    /// missing bucket in the coverage denominator.
    pub mid_series_partial_buckets: u64,
    /// Gaps in the input: a missing whole bucket or an incomplete bucket
    /// before the end.
    pub gaps: u64,
    /// Buckets that are entirely absent from the input.
    pub missing: u64,
    /// First complete bar, Unix seconds UTC.
    pub first_bar: Option<i64>,
    /// Last complete bar, Unix seconds UTC.
    pub last_bar: Option<i64>,
}

impl TimeframeCoverage {
    fn new(timeframe: Timeframe) -> Self {
        Self {
            timeframe,
            bars: 0,
            partial_buckets: 0,
            mid_series_partial_buckets: 0,
            gaps: 0,
            missing: 0,
            first_bar: None,
            last_bar: None,
        }
    }

    /// The number of buckets the observed span should contain.
    ///
    /// Every complete bar counts once, every wholly missing bucket counts
    /// once, every incomplete bucket before the end counts once, and the
    /// trailing incomplete bucket counts once. This is the same basis as the
    /// model report's `bars / expected_bars`, so a mid-series partial bucket
    /// lowers the share instead of disappearing from the denominator.
    #[must_use]
    pub const fn expected_buckets(&self) -> u64 {
        self.bars
            .saturating_add(self.missing)
            .saturating_add(self.mid_series_partial_buckets)
            .saturating_add(self.partial_buckets)
    }

    /// `bars / expected_buckets`, or `None` when no bucket is expected.
    #[must_use]
    pub fn coverage_share(&self) -> Option<f64> {
        let expected = self.expected_buckets();
        (expected > 0).then(|| self.bars as f64 / expected as f64)
    }
}

/// A fold over M1 candles that counts a ladder without retaining it.
#[derive(Debug, Clone, PartialEq)]
pub struct LadderSummary {
    writer: LadderWriter,
    series: [TimeframeCoverage; 5],
    last_timestamp: Option<i64>,
    timestamp_convention: TimestampConvention,
}

impl LadderSummary {
    /// Creates an empty summary with the legacy open timestamp convention.
    #[must_use]
    pub fn new() -> Self {
        Self {
            writer: LadderWriter::new(),
            series: Timeframe::ALL.map(TimeframeCoverage::new),
            last_timestamp: None,
            timestamp_convention: TimestampConvention::Open,
        }
    }

    /// Creates an empty summary for source rows with an explicit timestamp
    /// convention.
    #[must_use]
    pub fn with_convention(convention: TimestampConvention) -> Self {
        Self {
            writer: LadderWriter::with_convention(convention),
            series: Timeframe::ALL.map(TimeframeCoverage::new),
            last_timestamp: None,
            timestamp_convention: convention,
        }
    }

    /// Accepts one M1 candle.
    ///
    /// # Errors
    ///
    /// Returns the same errors as [`LadderWriter::push`].
    pub fn push(&mut self, values: CandleValues) -> Result<(), TimeframeError> {
        // Validation is the commit point: a rejected row must not advance the
        // summary, record a gap, or leave a partial bucket behind.
        self.writer.validate(values)?;
        if let Some(previous) = self.last_timestamp {
            let previous_start = self.timestamp_convention.bar_start(previous, 60);
            let current_start = self.timestamp_convention.bar_start(values.timestamp, 60);
            for timeframe in Timeframe::ALL {
                let previous_bucket = timeframe.bucket_start(previous_start);
                let current_bucket = timeframe.bucket_start(current_start);
                if current_bucket > previous_bucket {
                    let step = i64::from(timeframe.seconds());
                    let missing = u64::try_from((current_bucket - previous_bucket) / step - 1)
                        .unwrap_or(u64::MAX);
                    if missing > 0 {
                        let coverage = &mut self.series[series_position(timeframe)];
                        coverage.gaps += 1;
                        coverage.missing += missing;
                    }
                }
            }
        }
        self.last_timestamp = Some(values.timestamp);
        let writer = &mut self.writer;
        let series = &mut self.series;
        writer.push_validated(values, &mut |emission| record(series, emission, false))
    }

    /// Finalizes the trailing buckets. Calling it again is a no-op.
    pub fn finish(&mut self) {
        let Self { writer, series, .. } = self;
        writer.finish(&mut |emission| record(series, emission, true));
    }

    /// Whether [`LadderSummary::finish`] has been called.
    #[must_use]
    pub const fn is_finished(&self) -> bool {
        self.writer.is_finished()
    }

    /// Number of M1 candles accepted.
    #[must_use]
    pub fn candles(&self) -> u64 {
        self.series[series_position(Timeframe::M1)].bars
    }

    /// First M1 candle, Unix seconds UTC.
    #[must_use]
    pub fn first_candle(&self) -> Option<i64> {
        self.series[series_position(Timeframe::M1)].first_bar
    }

    /// Last M1 candle, Unix seconds UTC.
    #[must_use]
    pub fn last_candle(&self) -> Option<i64> {
        self.series[series_position(Timeframe::M1)].last_bar
    }

    /// Counts and coverage for one timeframe.
    #[must_use]
    pub fn coverage(&self, timeframe: Timeframe) -> TimeframeCoverage {
        self.series[series_position(timeframe)]
    }

    /// Counts and coverage for every timeframe in ascending order.
    pub fn coverages(&self) -> impl Iterator<Item = TimeframeCoverage> + '_ {
        self.series.iter().copied()
    }
}

impl Default for LadderSummary {
    fn default() -> Self {
        Self::new()
    }
}

fn record(series: &mut [TimeframeCoverage; 5], emission: LadderEmission, trailing: bool) {
    match emission {
        LadderEmission::Bar(timeframe, candle) => {
            let coverage = &mut series[series_position(timeframe)];
            coverage.bars += 1;
            coverage.first_bar.get_or_insert(candle.timestamp);
            coverage.last_bar = Some(candle.timestamp);
        }
        LadderEmission::Partial(timeframe, _) => {
            let coverage = &mut series[series_position(timeframe)];
            if trailing {
                coverage.partial_buckets += 1;
            } else {
                coverage.gaps += 1;
                coverage.mid_series_partial_buckets += 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: i64 = 1_735_689_600;

    fn values(offset: i64) -> CandleValues {
        CandleValues {
            timestamp: BASE + offset * 60,
            open: 100.0 + offset as f64,
            high: 101.0 + offset as f64,
            low: 99.0 + offset as f64,
            close: 100.5 + offset as f64,
            volume: Some(10.0),
        }
    }

    fn push_minutes(summary: &mut LadderSummary, minutes: i64) {
        for offset in 0..minutes {
            summary.push(values(offset)).expect("candle");
        }
    }

    fn writer_emissions(minutes: i64) -> Vec<LadderEmission> {
        let mut writer = LadderWriter::new();
        let mut emissions = Vec::new();
        for offset in 0..minutes {
            writer
                .push(values(offset), &mut |emission| emissions.push(emission))
                .expect("candle");
        }
        writer.finish(&mut |emission| emissions.push(emission));
        emissions
    }

    #[test]
    fn a_high_below_the_low_is_refused() {
        let mut writer = LadderWriter::new();
        let mut bad = values(0);
        bad.high = 98.0;
        bad.low = 99.0;
        let error = writer
            .push(bad, &mut |_| {})
            .expect_err("the ladder must validate OHLC");
        assert!(matches!(
            error,
            TimeframeError::Window(WindowError::Candle(_))
        ));
    }

    #[test]
    fn a_five_minute_series_has_one_m5_bar() {
        let mut summary = LadderSummary::new();
        push_minutes(&mut summary, 5);
        summary.finish();

        assert_eq!(summary.candles(), 5);
        assert_eq!(summary.coverage(Timeframe::M1).bars, 5);
        assert_eq!(summary.coverage(Timeframe::M5).bars, 1);
        assert_eq!(summary.coverage(Timeframe::M15).bars, 0);
        assert_eq!(summary.coverage(Timeframe::H1).bars, 0);
        assert_eq!(summary.coverage(Timeframe::H4).bars, 0);
    }

    #[test]
    fn a_close_convention_ladder_emits_close_timestamps() {
        let mut writer = LadderWriter::with_convention(TimestampConvention::Close);
        let mut emissions = Vec::new();
        for offset in 1..=10_i64 {
            writer
                .push(values(offset), &mut |emission| emissions.push(emission))
                .expect("candle");
        }
        writer.finish(&mut |emission| emissions.push(emission));
        let m5: Vec<_> = emissions
            .iter()
            .filter_map(|emission| match emission {
                LadderEmission::Bar(Timeframe::M5, values) => Some(values.timestamp),
                _ => None,
            })
            .collect();
        assert_eq!(m5, vec![BASE + 5 * 60, BASE + 10 * 60]);
        let mut summary = LadderSummary::with_convention(TimestampConvention::Close);
        for offset in 1..=10_i64 {
            summary.push(values(offset)).expect("candle");
        }
        summary.finish();
        assert_eq!(summary.coverage(Timeframe::M5).bars, 2);
        assert_eq!(
            summary.coverage(Timeframe::M5).first_bar,
            Some(BASE + 5 * 60)
        );
        assert_eq!(
            summary.coverage(Timeframe::M5).last_bar,
            Some(BASE + 10 * 60)
        );
    }

    #[test]
    fn an_incomplete_trailing_bucket_is_partial() {
        let mut summary = LadderSummary::new();
        push_minutes(&mut summary, 2);
        summary.finish();

        let m5 = summary.coverage(Timeframe::M5);
        assert_eq!(m5.bars, 0);
        assert_eq!(m5.partial_buckets, 1);
        assert_eq!(m5.expected_buckets(), 1);
        assert_eq!(m5.coverage_share(), Some(0.0));
        assert_eq!(m5.first_bar, None);
    }

    #[test]
    fn a_complete_bucket_records_its_first_and_last_bar() {
        let mut summary = LadderSummary::new();
        push_minutes(&mut summary, 10);
        summary.finish();

        let m5 = summary.coverage(Timeframe::M5);
        assert_eq!(m5.bars, 2);
        assert_eq!(m5.first_bar, Some(BASE));
        assert_eq!(m5.last_bar, Some(BASE + 5 * 60));
    }

    #[test]
    fn a_whole_bucket_gap_is_counted() {
        let mut summary = LadderSummary::new();
        for offset in (0..5).chain(15..20) {
            summary.push(values(offset)).expect("candle");
        }
        summary.finish();

        let m5 = summary.coverage(Timeframe::M5);
        assert_eq!(m5.bars, 2);
        assert_eq!(m5.partial_buckets, 0);
        assert_eq!(m5.gaps, 1);
        assert_eq!(m5.missing, 2);
        assert_eq!(m5.first_bar, Some(BASE));
        assert_eq!(m5.last_bar, Some(BASE + 15 * 60));

        let m1 = summary.coverage(Timeframe::M1);
        assert_eq!(m1.bars, 10);
        assert_eq!(m1.gaps, 1);
        assert_eq!(m1.missing, 10);
    }

    #[test]
    fn a_mid_series_partial_is_a_gap_not_a_trailing_partial() {
        let mut summary = LadderSummary::new();
        for offset in (0..4).chain(5..10) {
            summary.push(values(offset)).expect("candle");
        }
        summary.finish();

        let m5 = summary.coverage(Timeframe::M5);
        assert_eq!(m5.bars, 1);
        assert_eq!(m5.gaps, 1);
        assert_eq!(m5.missing, 0);
        assert_eq!(m5.partial_buckets, 0);
        assert_eq!(m5.mid_series_partial_buckets, 1);
        assert_eq!(m5.expected_buckets(), 2);
        assert_eq!(m5.coverage_share(), Some(0.5));
    }

    #[test]
    fn a_rejected_row_does_not_advance_the_summary() {
        let mut summary = LadderSummary::new();
        summary.push(values(0)).expect("the first candle");
        let mut bad = values(10);
        bad.high = bad.low - 1.0;
        assert!(summary.push(bad).is_err(), "the invalid row was accepted");
        for offset in 1..5 {
            summary.push(values(offset)).expect("the next candle");
        }
        summary.finish();

        let mut expected = LadderSummary::new();
        push_minutes(&mut expected, 5);
        expected.finish();
        assert_eq!(summary, expected, "a rejected row changed the summary");
        assert_eq!(summary.coverage(Timeframe::M5).gaps, 0);
        assert_eq!(summary.coverage(Timeframe::M5).bars, 1);
    }

    #[test]
    fn a_volume_overflow_does_not_advance_the_summary() {
        let mut summary = LadderSummary::new();
        summary
            .push(CandleValues {
                volume: Some(1e308),
                ..values(0)
            })
            .expect("the first candle");
        let error = summary
            .push(CandleValues {
                volume: Some(1e308),
                ..values(1)
            })
            .expect_err("the overflow");
        assert_eq!(error, TimeframeError::VolumeOverflow { bucket_start: BASE });
        assert_eq!(summary.candles(), 1, "the overflow emitted a bar");
        assert_eq!(summary.last_candle(), Some(BASE));

        // The writer still accepts the row after the refused one.
        summary.push(values(1)).expect("the next candle");
        summary.finish();
        assert_eq!(summary.candles(), 2);
    }

    #[test]
    fn duplicate_and_out_of_order_rows_are_refused() {
        let mut summary = LadderSummary::new();
        summary.push(values(0)).expect("first");
        assert_eq!(
            summary.push(values(0)),
            Err(WindowError::DuplicateTimestamp { timestamp: BASE }.into())
        );
        summary.push(values(1)).expect("second");
        assert_eq!(
            summary.push(values(0)),
            Err(WindowError::OutOfOrderTimestamp {
                previous: BASE + 60,
                current: BASE
            }
            .into())
        );
    }

    #[test]
    fn a_misaligned_row_is_refused() {
        let mut summary = LadderSummary::new();
        let error = summary
            .push(CandleValues {
                timestamp: BASE + 30,
                ..values(0)
            })
            .expect_err("misaligned");
        assert_eq!(
            error,
            TimeframeError::MisalignedM1Timestamp {
                timestamp: BASE + 30
            }
        );
    }

    #[test]
    fn the_summary_matches_the_published_set() {
        let mut summary = LadderSummary::new();
        let mut set = crate::TimeframeSet::with_limit(100);
        for offset in 0..12 {
            summary.push(values(offset)).expect("summary");
            set.push_values(values(offset)).expect("set");
        }
        summary.finish();
        set.finish().expect("finish");

        for timeframe in Timeframe::ALL {
            let coverage = summary.coverage(timeframe);
            assert_eq!(
                coverage.bars,
                set.series(timeframe).len() as u64,
                "{} bars",
                timeframe.code()
            );
            assert_eq!(
                coverage.partial_buckets,
                set.series(timeframe).partial_buckets().len() as u64,
                "{} partials",
                timeframe.code()
            );
        }
    }

    #[test]
    fn the_same_rows_give_the_same_summary() {
        let mut first = LadderSummary::new();
        let mut second = LadderSummary::new();
        push_minutes(&mut first, 12);
        push_minutes(&mut second, 12);
        first.finish();
        second.finish();
        assert_eq!(first, second);
    }

    #[test]
    fn volume_overflow_is_reported() {
        let mut summary = LadderSummary::new();
        summary
            .push(CandleValues {
                volume: Some(1e308),
                ..values(0)
            })
            .expect("first");
        let error = summary
            .push(CandleValues {
                volume: Some(1e308),
                ..values(1)
            })
            .expect_err("overflow");
        assert_eq!(error, TimeframeError::VolumeOverflow { bucket_start: BASE });
    }

    #[test]
    fn the_writer_emits_m1_immediately_and_m5_at_finish() {
        let emissions = writer_emissions(5);
        let m1 = emissions
            .iter()
            .filter(|emission| matches!(emission, LadderEmission::Bar(Timeframe::M1, _)))
            .count();
        let m5 = emissions
            .iter()
            .filter(|emission| matches!(emission, LadderEmission::Bar(Timeframe::M5, _)))
            .count();
        assert_eq!(m1, 5);
        assert_eq!(m5, 1);
    }

    #[test]
    fn the_writer_emits_a_partial_for_an_incomplete_bucket() {
        let emissions = writer_emissions(2);
        assert!(emissions.iter().any(|emission| matches!(
            emission,
            LadderEmission::Partial(Timeframe::M5, start) if *start == BASE
        )));
    }

    #[test]
    fn the_writer_matches_the_published_set() {
        let mut set = crate::TimeframeSet::with_limit(100);
        for offset in 0..12 {
            set.push_values(values(offset)).expect("set");
        }
        set.finish().expect("finish");

        let emissions = writer_emissions(12);
        for timeframe in Timeframe::ALL {
            let emitted: Vec<CandleValues> = emissions
                .iter()
                .filter_map(|emission| match emission {
                    LadderEmission::Bar(emitted, candle) if emitted == &timeframe => Some(*candle),
                    _ => None,
                })
                .collect();
            let published: Vec<CandleValues> = set
                .series(timeframe)
                .iter()
                .map(|candle| CandleValues {
                    timestamp: candle.timestamp(),
                    open: candle.open(),
                    high: candle.high(),
                    low: candle.low(),
                    close: candle.close(),
                    volume: candle.volume(),
                })
                .collect();
            assert_eq!(emitted, published, "{}", timeframe.code());
        }
    }

    #[test]
    fn the_same_rows_give_the_same_emissions() {
        assert_eq!(writer_emissions(12), writer_emissions(12));
    }
}
