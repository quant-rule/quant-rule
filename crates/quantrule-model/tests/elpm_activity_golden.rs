//! ELPM anchored activity and pressure golden, causality, determinism, and
//! conservation tests.

use quantrule_model::activity::{
    ActivityConfig, ActivityInput, ActivityOutput, ActivityUnavailableReason,
};
use quantrule_model::elpm::{
    BAND_COUNT, DistributionCoverage, ElpmBarOutput, ElpmConfig, ElpmError, ElpmSeriesConfig,
    ElpmUnavailableReason, OUT_OF_RANGE_COUNT, READING_COUNT, SCENARIO_COUNT, Side,
};
use quantrule_model::grid::PriceGrid;
use quantrule_model::mass::{MassScale, convert_optional_volume};
use quantrule_model::price::PriceQuantizer;
use std::fmt::Write as _;

fn grid() -> PriceGrid {
    let quantizer = PriceQuantizer::new(10_000).expect("price scale");
    PriceGrid::build_anchored(-10, 10, 100.0, 1.0025, quantizer).expect("grid")
}

fn series_config() -> ElpmSeriesConfig {
    let grid = grid();
    let activity = ActivityConfig::new(3, grid.clone(), MassScale::new(100).expect("mass scale"))
        .expect("activity");
    let pressure = ElpmConfig::build(grid, Ok).expect("pressure");
    ElpmSeriesConfig::new(activity, pressure).expect("series")
}

fn bars() -> Vec<ActivityInput> {
    vec![
        ActivityInput {
            high: 101.0,
            low: 99.0,
            close: 100.0,
            volume: Some(1.25),
            complete: true,
        },
        ActivityInput {
            high: 100.5,
            low: 98.5,
            close: 99.5,
            volume: Some(2.5),
            complete: true,
        },
        ActivityInput {
            high: 101.25,
            low: 99.75,
            close: 100.5,
            volume: Some(3.75),
            complete: true,
        },
        ActivityInput {
            high: 100.75,
            low: 99.25,
            close: 100.0,
            volume: Some(0.0),
            complete: true,
        },
        ActivityInput {
            high: 101.5,
            low: 100.0,
            close: 101.0,
            volume: Some(5.0),
            complete: true,
        },
    ]
}

fn activity_line(bar: usize, output: &ActivityOutput) -> String {
    match output {
        ActivityOutput::Unavailable(reason) => {
            format!("activity bar={bar} availability=unavailable reason={reason:?}")
        }
        ActivityOutput::Available(distribution) => {
            let records = distribution
                .records
                .iter()
                .map(|record| format!("{}:{}", record.price_bin_index, record.mass_units))
                .collect::<Vec<_>>()
                .join(",");
            format!(
                "activity bar={bar} availability=available window={}..{} total={} records={records}",
                distribution.window_start_bar_index,
                distribution.window_end_bar_index,
                distribution.total_mass_units
            )
        }
    }
}

fn pressure_line(bar: usize, output: &ElpmBarOutput) -> String {
    match output {
        ElpmBarOutput::Unavailable(reason) => {
            format!("pressure bar={bar} availability=unavailable reason={reason:?}")
        }
        ElpmBarOutput::Available(result) => {
            let readings = result
                .pressure
                .readings
                .iter()
                .map(u128::to_string)
                .collect::<Vec<_>>()
                .join(",");
            let out_of_range = result
                .pressure
                .out_of_range
                .iter()
                .map(u128::to_string)
                .collect::<Vec<_>>()
                .join(",");
            let distribution = result
                .pressure
                .distribution
                .iter()
                .map(|record| {
                    let side = match record.side {
                        Side::Long => "long",
                        Side::Short => "short",
                    };
                    format!(
                        "{side}:{}:{}:{}",
                        record.scenario_index, record.price_bin_index, record.mass_units
                    )
                })
                .collect::<Vec<_>>()
                .join(",");
            let coverage = match result.pressure.coverage {
                DistributionCoverage::Complete => "complete",
                DistributionCoverage::Partial => "partial",
            };
            format!(
                "pressure bar={bar} availability=available window={}..{} close={} coverage={coverage} readings={readings} out_of_range={out_of_range} distribution={distribution}",
                result.window_start_bar_index, result.window_end_bar_index, result.reference_close
            )
        }
    }
}

fn golden_text() -> String {
    let config = series_config();
    let bars = bars();
    let activity = config.activity().compute_series(&bars);
    let pressure = config.compute_series(&bars);
    let mut out = String::from("schema=quantrule.elpm-golden/v1\n");
    for (bar, output) in activity.iter().enumerate() {
        writeln!(out, "{}", activity_line(bar, output)).expect("write");
    }
    for (bar, output) in pressure.iter().enumerate() {
        writeln!(out, "{}", pressure_line(bar, output)).expect("write");
    }
    out
}

#[test]
fn anchored_price_activity_row_contract() {
    let actual = golden_text();
    let fixture_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/elpm_activity_golden.txt");
    let expected = std::fs::read_to_string(&fixture_path).expect("ELPM golden fixture");
    assert_eq!(actual, expected);

    // Causality: appending or changing later bars never changes earlier output.
    let config = series_config();
    let base = bars();
    let prefix = config.activity().compute_series(&base[..3]);
    let mut extended = base.clone();
    extended.push(ActivityInput {
        high: 95.0,
        low: 90.0,
        close: 92.0,
        volume: Some(50.0),
        complete: true,
    });
    let long = config.activity().compute_series(&extended);
    assert_eq!(prefix, long[..3]);
    let short_pressure = config.compute_series(&base[..3]);
    let long_pressure = config.compute_series(&extended);
    assert_eq!(short_pressure, long_pressure[..3]);

    // Determinism.
    assert_eq!(
        config.activity().compute_series(&base),
        config.activity().compute_series(&base)
    );
    assert_eq!(config.compute_series(&base), config.compute_series(&base));

    // Empty, short-window, missing-volume, zero-volume, and out-of-grid cases.
    assert!(config.activity().compute_series(&[]).is_empty());
    assert_eq!(
        config.activity().compute_series(&base[..2])[1],
        ActivityOutput::Unavailable(ActivityUnavailableReason::WindowIncomplete)
    );
    let mut missing = base[..3].to_vec();
    missing[1].volume = None;
    assert_eq!(
        config.activity().compute_series(&missing)[2],
        ActivityOutput::Unavailable(ActivityUnavailableReason::VolumeUnavailable)
    );
    let mut zero = base[..3].to_vec();
    for bar in &mut zero {
        bar.volume = Some(0.0);
    }
    let zero_output = config.activity().compute_series(&zero);
    let ActivityOutput::Available(dist) = &zero_output[2] else {
        panic!("zero volume must be available");
    };
    assert_eq!(dist.total_mass_units, 0);
    assert!(dist.records.is_empty());
    let mut out_of_grid_series = base[..3].to_vec();
    out_of_grid_series[2] = ActivityInput {
        high: 130.0,
        low: 120.0,
        close: 125.0,
        volume: Some(1.0),
        complete: true,
    };
    assert_eq!(
        config.activity().compute_series(&out_of_grid_series)[2],
        ActivityOutput::Unavailable(ActivityUnavailableReason::SourcePriceOutOfRange)
    );
    assert_eq!(
        convert_optional_volume(Some(1.0e-9), MassScale::new(1).expect("scale")),
        Err(quantrule_model::mass::MassConversionError::BelowQuantum)
    );
    assert_eq!(
        convert_optional_volume(Some(1.0e40), MassScale::new(1).expect("scale")),
        Err(quantrule_model::mass::MassConversionError::Overflow)
    );
}

#[test]
fn elpm_conservation_coverage_and_bounds() {
    let config = series_config();
    let bars = bars();
    let activity = config.activity().compute_series(&bars);
    let pressure = config.compute_series(&bars);
    for (bar, output) in pressure.iter().enumerate() {
        let ActivityOutput::Available(distribution) = &activity[bar] else {
            assert!(matches!(output, ElpmBarOutput::Unavailable(_)));
            continue;
        };
        let total = distribution.total_mass_units;
        let ElpmBarOutput::Available(result) = output else {
            panic!("expected available output for bar {bar}");
        };
        let mut saw_partial = false;
        for side in [Side::Long, Side::Short] {
            for scenario in 0..SCENARIO_COUNT {
                let reading_start = (side.index() * SCENARIO_COUNT + scenario) * BAND_COUNT;
                let reading_sum: u128 = result.pressure.readings
                    [reading_start..reading_start + BAND_COUNT]
                    .iter()
                    .sum();
                assert_eq!(reading_sum, total, "reading conservation bar {bar}");
                let accounting =
                    result.pressure.out_of_range[side.index() * SCENARIO_COUNT + scenario];
                let in_grid: u128 = result
                    .pressure
                    .distribution
                    .iter()
                    .filter(|record| record.side == side && record.scenario_index == scenario)
                    .map(|record| record.mass_units)
                    .sum();
                assert_eq!(
                    in_grid + accounting,
                    total,
                    "distribution conservation bar {bar}"
                );
                if accounting > 0 {
                    saw_partial = true;
                }
            }
        }
        assert_eq!(
            result.pressure.coverage,
            if saw_partial {
                DistributionCoverage::Partial
            } else {
                DistributionCoverage::Complete
            }
        );
        let mut keys: Vec<(u8, usize, i32)> = result
            .pressure
            .distribution
            .iter()
            .map(|record| {
                (
                    record.side.index() as u8,
                    record.scenario_index,
                    record.price_bin_index,
                )
            })
            .collect();
        let original = keys.clone();
        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys, original);
        assert!(
            result
                .pressure
                .distribution
                .iter()
                .all(|record| record.mass_units > 0)
        );
        assert_eq!(READING_COUNT, 70);
        assert_eq!(OUT_OF_RANGE_COUNT, 10);
    }
    // Every unavailable reason is explicit rather than zero-filled.
    let mut missing = bars[..3].to_vec();
    missing[1].volume = None;
    let output = config.compute_series(&missing);
    assert_eq!(
        output[2],
        ElpmBarOutput::Unavailable(ElpmUnavailableReason::VolumeUnavailable)
    );
    // Build a pressure destination outside the finite grid for partial accounting.
    let narrow = PriceGrid::from_quantized(-1, 1, vec![99.0, 100.0, 101.0], vec![99.5, 100.5])
        .expect("narrow grid");
    let pressure_config = ElpmConfig::build(narrow, |price| {
        if price.is_finite() && price > 0.0 {
            Ok(price)
        } else {
            Err(ElpmError::InvalidDestinationPrice)
        }
    })
    .expect("pressure");
    let source = [quantrule_model::elpm::SourceMass {
        price_bin_index: -1,
        mass_units: 7,
    }];
    let bar = pressure_config.pressure_bar(100.0, &source).expect("bar");
    assert_eq!(bar.coverage, DistributionCoverage::Partial);
}
