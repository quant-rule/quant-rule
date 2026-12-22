use super::PanelEventSeries;
use crate::events::EventType;
use crate::panel::{PanelConfig, PanelInstrument, PanelReadings};
use quantrule_data::Candle;

fn candle(index: usize, close: f64) -> Candle {
    Candle::new(
        index as u64,
        1_700_000_000 + index as i64 * 3_600,
        close,
        close + 0.5,
        close - 0.5,
        close,
        Some(10.0),
    )
    .expect("valid candle")
}

#[test]
fn panel_events_are_grouped_and_ordered() {
    let btc: Vec<Candle> = (0..80)
        .map(|index| candle(index, 100.0 + (index as f64 * 0.2).sin() * 5.0))
        .collect();
    let eth: Vec<Candle> = (0..80)
        .map(|index| candle(index, 100.0 + (index as f64 * 0.25).sin() * 6.0))
        .collect();
    let xau: Vec<Candle> = (0..80)
        .map(|index| candle(index, 100.0 + (index as f64 * 0.15).sin() * 3.0))
        .collect();
    let panel = [
        PanelInstrument {
            name: "BTC",
            candles: &btc,
        },
        PanelInstrument {
            name: "ETH",
            candles: &eth,
        },
        PanelInstrument {
            name: "XAU",
            candles: &xau,
        },
    ];
    let readings = PanelReadings::compute(&panel, &PanelConfig::DEFAULT);
    let events = PanelEventSeries::compute(&panel, &readings, 3_600);
    assert!(events.instruments().count() == 3);
    for instrument in events.instruments() {
        assert!(
            events
                .events(instrument)
                .windows(2)
                .all(|pair| pair[0].available_bar_index <= pair[1].available_bar_index)
        );
    }
}

#[test]
fn panel_signals_cross_their_thresholds() {
    let btc: Vec<Candle> = (0..100)
        .map(|index| {
            let close = if index < 30 {
                100.0 + index as f64
            } else {
                130.0 - (index - 30) as f64 * 0.5
            };
            candle(index, close)
        })
        .collect();
    let eth: Vec<Candle> = (0..100)
        .map(|index| {
            let close = if index < 30 {
                100.0 + index as f64
            } else {
                130.0 + (index - 30) as f64
            };
            candle(index, close)
        })
        .collect();
    let xau: Vec<Candle> = (0..100)
        .map(|index| {
            let close = if index < 30 {
                100.0 + index as f64
            } else {
                130.0 + (index - 30) as f64 * 0.2
            };
            candle(index, close)
        })
        .collect();
    let panel = [
        PanelInstrument {
            name: "BTC",
            candles: &btc,
        },
        PanelInstrument {
            name: "ETH",
            candles: &eth,
        },
        PanelInstrument {
            name: "XAU",
            candles: &xau,
        },
    ];
    let readings = PanelReadings::compute(&panel, &PanelConfig::DEFAULT);
    let events = PanelEventSeries::compute(&panel, &readings, 3_600);
    let btc_events = events.events("BTC");
    assert!(
        btc_events
            .iter()
            .any(|event| event.source_code == 45 && event.event_type == EventType::Signal)
    );
    assert!(btc_events.iter().any(|event| event.source_code == 45
        && event.event_type == EventType::Signal
        && event.direction_code == -1));
    assert!(
        btc_events
            .iter()
            .any(|event| event.source_code == 48 && event.event_type == EventType::Signal)
    );
    assert!(
        btc_events
            .iter()
            .any(|event| event.source_code == 49 && event.event_type == EventType::Signal)
    );
    assert!(
        btc_events
            .iter()
            .all(|event| event.available_bar_index >= event.occurred_bar_index)
    );
}

#[test]
fn panel_divergences_and_crosses_are_exercised() {
    use crate::events::codes;
    use crate::panel::PanelInstrumentReadings;
    use std::collections::BTreeMap;

    fn pivot_btc(kind: crate::readings::PivotKind, first: f64, second: f64) -> Vec<Candle> {
        (0..30)
            .map(|index| {
                let index = index as u64;
                match kind {
                    crate::readings::PivotKind::Low => {
                        let low = if index == 5 {
                            first
                        } else if index == 15 {
                            second
                        } else {
                            101.0
                        };
                        Candle::new(
                            index,
                            1_700_000_000 + index as i64 * 3_600,
                            101.0,
                            101.5,
                            low,
                            101.0,
                            Some(10.0),
                        )
                        .expect("valid candle")
                    }
                    crate::readings::PivotKind::High => {
                        let high = if index == 5 {
                            first
                        } else if index == 15 {
                            second
                        } else {
                            100.0
                        };
                        Candle::new(
                            index,
                            1_700_000_000 + index as i64 * 3_600,
                            100.0,
                            high,
                            99.5,
                            100.0,
                            Some(10.0),
                        )
                        .expect("valid candle")
                    }
                }
            })
            .collect()
    }

    fn panel(
        btc: &[Candle],
        rs: Vec<Option<f64>>,
        lead: Vec<Option<f64>>,
        breadth: Vec<Option<f64>>,
        leader_return: Vec<Option<f64>>,
        co_movement: Vec<Option<f64>>,
        dispersion: Vec<Option<f64>>,
    ) -> crate::panel::PanelReadings {
        let timestamps: Vec<i64> = btc.iter().map(Candle::timestamp).collect();
        let mut instruments = BTreeMap::new();
        instruments.insert(
            "BTC".to_string(),
            PanelInstrumentReadings {
                relative_strength: rs,
                leader_return,
                lead_lag: lead,
                breadth,
                co_movement,
                dispersion,
                relative_strength_slope: vec![None; btc.len()],
                leadership_rotation: vec![None; btc.len()],
                cross_asset_spread: vec![None; btc.len()],
            },
        );
        crate::panel::PanelReadings {
            timestamps,
            instruments,
            staleness_secs: Default::default(),
        }
    }

    fn empty(len: usize) -> Vec<Option<f64>> {
        vec![None; len]
    }

    let len = 30;
    let mut rs = empty(len);
    let mut lead = empty(len);
    let mut breadth = empty(len);
    rs[5] = Some(0.5);
    rs[15] = Some(1.5);
    lead[5] = Some(0.5);
    lead[15] = Some(1.5);
    breadth[5] = Some(0.5);
    breadth[15] = Some(1.5);
    let bullish = pivot_btc(crate::readings::PivotKind::Low, 99.0, 98.0);
    let p = panel(
        &bullish,
        rs,
        lead,
        breadth,
        empty(len),
        empty(len),
        empty(len),
    );
    let series = PanelEventSeries::compute(
        &[PanelInstrument {
            name: "BTC",
            candles: &bullish,
        }],
        &p,
        3_600,
    );
    for code in [
        codes::DIVERGENCE_RS_REGULAR_BULLISH,
        codes::DIVERGENCE_LEAD_LAG_BULLISH,
        codes::DIVERGENCE_BREADTH_REGULAR_BULLISH,
    ] {
        assert!(
            series
                .events("BTC")
                .iter()
                .any(|event| event.event_code == code),
            "divergence {code} did not emit"
        );
    }

    let mut rs = empty(len);
    let mut lead = empty(len);
    let mut breadth = empty(len);
    rs[5] = Some(1.5);
    rs[15] = Some(0.5);
    lead[5] = Some(1.5);
    lead[15] = Some(0.5);
    breadth[5] = Some(1.5);
    breadth[15] = Some(0.5);
    let bearish = pivot_btc(crate::readings::PivotKind::High, 101.0, 102.0);
    let p = panel(
        &bearish,
        rs,
        lead,
        breadth,
        empty(len),
        empty(len),
        empty(len),
    );
    let series = PanelEventSeries::compute(
        &[PanelInstrument {
            name: "BTC",
            candles: &bearish,
        }],
        &p,
        3_600,
    );
    for code in [
        codes::DIVERGENCE_RS_REGULAR_BEARISH,
        codes::DIVERGENCE_LEAD_LAG_BEARISH,
        codes::DIVERGENCE_BREADTH_REGULAR_BEARISH,
    ] {
        assert!(
            series
                .events("BTC")
                .iter()
                .any(|event| event.event_code == code),
            "divergence {code} did not emit"
        );
    }

    let base = (0..len)
        .map(|index| candle(index, 100.0))
        .collect::<Vec<_>>();
    let mut rs = empty(len);
    let mut leader = empty(len);
    let mut breadth = empty(len);
    let mut co = empty(len);
    let mut dispersion = empty(len);
    rs[28] = Some(0.0);
    rs[29] = Some(0.1);
    leader[28] = Some(1.0);
    leader[29] = Some(2.0);
    breadth[28] = Some(0.5);
    breadth[29] = Some(0.7);
    co[28] = Some(0.5);
    co[29] = Some(0.8);
    dispersion[28] = Some(0.5);
    dispersion[29] = Some(1.5);
    let p = panel(&base, rs, empty(len), breadth, leader, co, dispersion);
    let series = PanelEventSeries::compute(
        &[PanelInstrument {
            name: "BTC",
            candles: &base,
        }],
        &p,
        3_600,
    );
    for code in [
        codes::SIGNAL_RELATIVE_STRENGTH_CROSS,
        codes::SIGNAL_LEAD_LAG_CROSS,
        codes::SIGNAL_BREADTH_CROSS,
        codes::SIGNAL_CO_MOVEMENT_CROSS,
        codes::SIGNAL_DISPERSION_CROSS,
    ] {
        assert!(
            series
                .events("BTC")
                .iter()
                .any(|event| event.event_code == code),
            "cross {code} did not emit"
        );
    }
}

#[test]
fn a_missing_middle_panel_reading_does_not_compare_non_consecutive_pivots() {
    use crate::panel::PanelInstrumentReadings;
    use std::collections::BTreeMap;

    // Three confirmed major lows: 99, then 98.5, then 98. The relative
    // strength exists only at the first and third pivot, so a detector that
    // forgot the middle pivot would compare them directly and emit a bullish
    // divergence. The middle pivot must break the comparison instead.
    let btc: Vec<Candle> = (0..40)
        .map(|index| {
            let low = match index {
                5 => 99.0,
                15 => 98.5,
                25 => 98.0,
                _ => 101.0,
            };
            Candle::new(
                index as u64,
                1_700_000_000 + index as i64 * 3_600,
                101.0,
                101.5,
                low,
                101.0,
                Some(10.0),
            )
            .expect("valid candle")
        })
        .collect();
    let timestamps: Vec<i64> = btc.iter().map(Candle::timestamp).collect();
    let mut instruments = BTreeMap::new();
    let mut relative_strength = vec![None; btc.len()];
    relative_strength[5] = Some(0.5);
    relative_strength[25] = Some(1.5);
    instruments.insert(
        "BTC".to_string(),
        PanelInstrumentReadings {
            relative_strength,
            leader_return: vec![None; btc.len()],
            lead_lag: vec![None; btc.len()],
            breadth: vec![None; btc.len()],
            co_movement: vec![None; btc.len()],
            dispersion: vec![None; btc.len()],
            relative_strength_slope: vec![None; btc.len()],
            leadership_rotation: vec![None; btc.len()],
            cross_asset_spread: vec![None; btc.len()],
        },
    );
    let readings = crate::panel::PanelReadings {
        timestamps,
        instruments,
        staleness_secs: Default::default(),
    };
    let series = PanelEventSeries::compute(
        &[PanelInstrument {
            name: "BTC",
            candles: &btc,
        }],
        &readings,
        3_600,
    );
    assert!(
        series
            .events("BTC")
            .iter()
            .all(|event| event.event_type != EventType::Divergence),
        "the missing middle pivot produced a divergence: {:?}",
        series.events("BTC")
    );
}

#[test]
fn a_missing_middle_panel_timestamp_does_not_compare_non_consecutive_pivots() {
    use crate::panel::PanelInstrumentReadings;
    use std::collections::BTreeMap;

    let btc: Vec<Candle> = (0..40)
        .map(|index| {
            let low = match index {
                5 => 99.0,
                15 => 98.5,
                25 => 98.0,
                _ => 101.0,
            };
            Candle::new(
                index as u64,
                1_700_000_000 + index as i64 * 3_600,
                101.0,
                101.5,
                low,
                101.0,
                Some(10.0),
            )
            .expect("valid candle")
        })
        .collect();
    // The common panel omits the middle pivot's timestamp. Its reading is
    // present, but the pivot cannot be compared with the next one.
    let timestamps: Vec<i64> = btc
        .iter()
        .enumerate()
        .filter(|(index, _)| *index != 15)
        .map(|(_, candle)| candle.timestamp())
        .collect();
    let mut instruments = BTreeMap::new();
    let mut relative_strength = vec![None; btc.len()];
    relative_strength[5] = Some(0.5);
    relative_strength[15] = Some(0.5);
    relative_strength[25] = Some(1.5);
    instruments.insert(
        "BTC".to_string(),
        PanelInstrumentReadings {
            relative_strength,
            leader_return: vec![None; btc.len()],
            lead_lag: vec![None; btc.len()],
            breadth: vec![None; btc.len()],
            co_movement: vec![None; btc.len()],
            dispersion: vec![None; btc.len()],
            relative_strength_slope: vec![None; btc.len()],
            leadership_rotation: vec![None; btc.len()],
            cross_asset_spread: vec![None; btc.len()],
        },
    );
    let readings = crate::panel::PanelReadings {
        timestamps,
        instruments,
        staleness_secs: Default::default(),
    };
    let series = PanelEventSeries::compute(
        &[PanelInstrument {
            name: "BTC",
            candles: &btc,
        }],
        &readings,
        3_600,
    );
    assert!(
        series
            .events("BTC")
            .iter()
            .all(|event| event.event_type != EventType::Divergence),
        "the missing middle timestamp produced a divergence: {:?}",
        series.events("BTC")
    );
}

#[test]
fn repeated_panel_event_computation_is_identical() {
    let btc: Vec<Candle> = (0..60)
        .map(|index| candle(index, 100.0 + index as f64 * 0.1))
        .collect();
    let eth: Vec<Candle> = (0..60)
        .map(|index| candle(index, 100.0 + index as f64 * 0.2))
        .collect();
    let panel = [
        PanelInstrument {
            name: "BTC",
            candles: &btc,
        },
        PanelInstrument {
            name: "ETH",
            candles: &eth,
        },
    ];
    let readings = PanelReadings::compute(&panel, &PanelConfig::DEFAULT);
    let first = PanelEventSeries::compute(&panel, &readings, 3_600);
    let second = PanelEventSeries::compute(&panel, &readings, 3_600);
    assert_eq!(first, second);
}
