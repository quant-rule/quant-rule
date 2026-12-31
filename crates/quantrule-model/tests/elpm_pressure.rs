//! Liquidity/ELPM derived-pressure readings and signal golden tests.

use quantrule_model::elpm::{
    BAND_COUNT, DistributionCoverage, ElpmBar, ElpmBarOutput, ElpmBarResult, ElpmUnavailableReason,
    READING_COUNT, Side,
};
use quantrule_model::elpm_pressure::LiquidationPressureReadings;
use quantrule_model::events::codes;
use quantrule_model::events::elpm::liquidation_pressure_events;

fn available(long_bands: [u128; BAND_COUNT], short_bands: [u128; BAND_COUNT]) -> ElpmBarOutput {
    let mut readings = [0_u128; READING_COUNT];
    for band in 0..BAND_COUNT {
        readings[ElpmBar::reading_index(Side::Long, 1, band)] = long_bands[band];
        readings[ElpmBar::reading_index(Side::Short, 1, band)] = short_bands[band];
    }
    ElpmBarOutput::Available(Box::new(ElpmBarResult {
        window_start_bar_index: 0,
        window_end_bar_index: 1,
        reference_close: 100.0,
        pressure: ElpmBar {
            readings,
            out_of_range: [0; 10],
            distribution: Vec::new(),
            coverage: DistributionCoverage::Complete,
        },
    }))
}

fn outputs() -> Vec<ElpmBarOutput> {
    vec![
        available([0, 0, 100, 0, 0, 0, 0], [0, 0, 100, 0, 0, 0, 0]),
        available([0, 0, 100, 0, 0, 0, 0], [40, 60, 0, 0, 0, 0, 0]),
        available([40, 60, 0, 0, 0, 0, 0], [0, 0, 100, 0, 0, 0, 0]),
        available([30, 20, 50, 0, 0, 0, 0], [20, 30, 50, 0, 0, 0, 0]),
        ElpmBarOutput::Unavailable(ElpmUnavailableReason::WindowIncomplete),
    ]
}

fn golden_text() -> String {
    let outputs = outputs();
    let readings: Vec<LiquidationPressureReadings> = outputs
        .iter()
        .map(|output| LiquidationPressureReadings::from_output(Some(output)))
        .collect();
    let events = liquidation_pressure_events(&readings, 3_600);
    let mut out = String::from("schema=quantrule.elpm-pressure-golden/v1\n");
    for (bar, reading) in readings.iter().enumerate() {
        let availability = if matches!(outputs[bar], ElpmBarOutput::Available(_)) {
            "available"
        } else {
            "unavailable"
        };
        let event = events
            .iter()
            .find(|event| event.occurred_bar_index == bar)
            .map_or_else(
                || "none".to_owned(),
                |event| {
                    format!(
                        "{}:{}:{}:{}",
                        event.event_code,
                        event.direction_code,
                        event.primary_value.unwrap_or(f64::NAN),
                        event.reference_value.unwrap_or(f64::NAN)
                    )
                },
            );
        let format_value = |value: Option<f64>| {
            value.map_or_else(|| "null".to_owned(), |value| format!("{value:.6}"))
        };
        out.push_str(&format!(
            "bar={bar} availability={availability} long={} short={} imbalance={} abs={} event={event}\n",
            format_value(reading.long_share),
            format_value(reading.short_share),
            format_value(reading.imbalance),
            format_value(reading.abs_imbalance),
        ));
    }
    out
}

#[test]
fn anchored_price_activity_pressure_readings_contract() {
    let actual = golden_text();
    let fixture_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/elpm_pressure_golden.txt");
    let expected = std::fs::read_to_string(&fixture_path).expect("ELPM pressure golden fixture");
    assert_eq!(actual, expected);

    let outputs = outputs();
    let readings: Vec<_> = outputs
        .iter()
        .map(|output| LiquidationPressureReadings::from_output(Some(output)))
        .collect();
    assert_eq!(readings[0].imbalance, Some(0.0));
    assert_eq!(readings[1].imbalance, Some(1.0));
    assert_eq!(readings[2].imbalance, Some(-1.0));
    assert_eq!(readings[3].abs_imbalance, Some(0.0));
    assert_eq!(
        readings[4],
        LiquidationPressureReadings::unavailable(),
        "an unavailable ELPM bar is null, never zero"
    );

    // Causality: appending or changing later bars never changes earlier
    // derived readings or earlier events.
    let base = outputs[..3].to_vec();
    let mut extended = base.clone();
    extended.push(available([100, 0, 0, 0, 0, 0, 0], [0, 100, 0, 0, 0, 0, 0]));
    let base_readings: Vec<_> = base
        .iter()
        .map(|output| LiquidationPressureReadings::from_output(Some(output)))
        .collect();
    let extended_readings: Vec<_> = extended
        .iter()
        .map(|output| LiquidationPressureReadings::from_output(Some(output)))
        .collect();
    assert_eq!(base_readings, extended_readings[..3]);
    assert_eq!(
        liquidation_pressure_events(&base_readings, 3_600),
        liquidation_pressure_events(&extended_readings, 3_600)[..2]
    );

    // Determinism and edge cases: empty and single-bar series are safe.
    assert_eq!(golden_text(), golden_text());
    assert!(liquidation_pressure_events(&[], 3_600).is_empty());
    let single = liquidation_pressure_events(&readings[..1], 3_600);
    assert!(single.is_empty());

    // Property: every derived share is bounded and imbalance is antisymmetric
    // in the two side shares.
    for reading in &readings {
        if let (Some(long), Some(short), Some(imbalance), Some(abs)) = (
            reading.long_share,
            reading.short_share,
            reading.imbalance,
            reading.abs_imbalance,
        ) {
            assert!((0.0..=1.0).contains(&long));
            assert!((0.0..=1.0).contains(&short));
            assert!((imbalance - (short - long)).abs() < f64::EPSILON);
            assert!((abs - imbalance.abs()).abs() < f64::EPSILON);
        }
    }
}

#[test]
fn liquidation_pressure_imbalance_event_golden_contract() {
    let outputs = outputs();
    let readings: Vec<_> = outputs
        .iter()
        .map(|output| LiquidationPressureReadings::from_output(Some(output)))
        .collect();
    let events = liquidation_pressure_events(&readings, 3_600);
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].occurred_bar_index, 1);
    assert_eq!(
        events[0].event_code,
        codes::SIGNAL_LIQUIDATION_PRESSURE_IMBALANCE
    );
    assert_eq!(
        events[0].event_type,
        quantrule_model::events::EventType::Signal
    );
    assert_eq!(events[0].event_subtype_code, 1);
    assert_eq!(events[0].source_code, 95);
    assert_eq!(events[0].direction_code, 1);
    assert_eq!(events[0].primary_value, Some(1.0));
    assert_eq!(events[0].reference_value, Some(0.1));
    assert_eq!(events[1].occurred_bar_index, 2);
    assert_eq!(events[1].direction_code, -1);
    assert_eq!(events[1].primary_value, Some(-1.0));
    assert_eq!(events[1].reference_value, Some(-0.1));
    assert!(events.iter().all(|event| {
        event.available_bar_index == event.occurred_bar_index
            && event.available_bar_index >= event.occurred_bar_index
            && event.timeframe_secs == 3_600
    }));

    // No duplicate occurrence and no event without a previous value.
    assert_eq!(
        events
            .iter()
            .filter(|event| event.occurred_bar_index == 1)
            .count(),
        1
    );
    let unavailable = LiquidationPressureReadings::unavailable();
    let series = vec![
        unavailable,
        LiquidationPressureReadings {
            long_share: Some(0.0),
            short_share: Some(1.0),
            imbalance: Some(1.0),
            abs_imbalance: Some(1.0),
        },
    ];
    assert!(liquidation_pressure_events(&series, 3_600).is_empty());
}
