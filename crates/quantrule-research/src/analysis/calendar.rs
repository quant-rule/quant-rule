//! Calendar and return-period helpers for the derived analysis.

use std::collections::BTreeMap;

use super::{EquityPoint, MonthlyReturn, YearReturn};

pub(super) fn monthly_returns(equity: &[EquityPoint], initial_cash: f64) -> Vec<MonthlyReturn> {
    // The calendar walk below advances monotonically, so evaluate a
    // chronological copy even when a caller supplies unsorted points.
    let mut points: Vec<&EquityPoint> = equity.iter().collect();
    points.sort_by_key(|point| point.date);
    let Some(first) = points.first() else {
        return Vec::new();
    };
    let Some(last) = points.last() else {
        return Vec::new();
    };
    let (mut year, mut month) = month_of(first.date);
    let (last_year, last_month) = month_of(last.date);
    if (year, month) > (last_year, last_month) {
        return Vec::new();
    }
    let mut previous = Some(initial_cash);
    let mut index = 0;
    let mut returns = Vec::new();
    loop {
        let mut month_last = None;
        while let Some(point) = points.get(index) {
            if month_of(point.date) != (year, month) {
                break;
            }
            month_last = Some(*point);
            index += 1;
        }
        let return_fraction = match (month_last, previous) {
            (Some(point), Some(prior)) if prior > 0.0 => Some(point.equity / prior - 1.0),
            _ => None,
        };
        returns.push(MonthlyReturn {
            year,
            month,
            return_fraction,
        });
        if let Some(point) = month_last {
            previous = Some(point.equity);
        }
        if (year, month) == (last_year, last_month) {
            break;
        }
        (year, month) = next_month(year, month);
    }
    returns
}

pub(super) fn yearly_returns(equity: &[EquityPoint], initial_cash: f64) -> Vec<YearReturn> {
    let mut points: Vec<&EquityPoint> = equity.iter().collect();
    points.sort_by_key(|point| point.date);
    let Some(first) = points.first() else {
        return Vec::new();
    };
    let Some(last) = points.last() else {
        return Vec::new();
    };
    let (first_year, _) = month_of(first.date);
    let (last_year, _) = month_of(last.date);
    let mut previous = Some(initial_cash);
    let mut index = 0;
    let mut returns = Vec::new();
    for year in first_year..=last_year {
        let mut year_last = None;
        while let Some(point) = points.get(index) {
            if month_of(point.date).0 != year {
                break;
            }
            year_last = Some(*point);
            index += 1;
        }
        let return_fraction = match (year_last, previous) {
            (Some(point), Some(prior)) if prior > 0.0 => Some(point.equity / prior - 1.0),
            _ => None,
        };
        returns.push(YearReturn {
            year,
            return_fraction,
        });
        if let Some(point) = year_last {
            previous = Some(point.equity);
        }
    }
    returns
}

pub(super) fn daily_returns(equity: &[EquityPoint]) -> Vec<f64> {
    equity
        .windows(2)
        .filter_map(|window| {
            let prior = window[0].equity;
            (prior > 0.0).then_some(window[1].equity / prior - 1.0)
        })
        .collect()
}

pub(super) fn month_of(timestamp: i64) -> (i32, u8) {
    let (year, month, _) = civil_from_days(timestamp.div_euclid(86_400));
    (year, month as u8)
}

pub(super) fn next_month(year: i32, month: u8) -> (i32, u8) {
    if month == 12 {
        (year + 1, 1)
    } else {
        (year, month + 1)
    }
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    (year as i32, m as u32, d as u32)
}

/// Weekly returns from the last published equity point of each UTC week.
///
/// Weeks start Monday 00:00 UTC. Only consecutive UTC weeks produce a return;
/// a missing week is a gap, not a return spanning the gap.
pub(super) fn weekly_returns(equity: &[EquityPoint]) -> Vec<f64> {
    let mut weeks: BTreeMap<i64, f64> = BTreeMap::new();
    for point in equity {
        let days = point.date.div_euclid(86_400);
        let monday_week = (days + 3).div_euclid(7);
        weeks.insert(monday_week, point.equity);
    }
    let mut returns = Vec::new();
    let mut previous: Option<(i64, f64)> = None;
    for (&week, &equity) in &weeks {
        if let Some((prior_week, prior_equity)) = previous
            && week == prior_week + 1
            && prior_equity > 0.0
        {
            returns.push(equity / prior_equity - 1.0);
        }
        previous = Some((week, equity));
    }
    returns
}
