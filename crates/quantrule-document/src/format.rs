//! Deterministic display formatters for published values.

/// Format a currency amount with grouping and two decimals.
#[must_use]
pub fn currency(value: f64) -> String {
    let fixed = format!("{:.2}", value.abs());
    let (whole, fraction) = fixed.split_once('.').unwrap_or((&fixed, "00"));
    let mut grouped = String::with_capacity(whole.len() + whole.len() / 3 + 3);
    for (index, digit) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    let sign = if value < 0.0 { "-" } else { "" };
    format!("{sign}{grouped}.{fraction}")
}

/// Format a fraction as a percentage with two decimals.
#[must_use]
pub fn percent(value: f64) -> String {
    format!("{:.2}%", value * 100.0)
}

/// Format a plain number without trailing zero noise.
#[must_use]
pub fn number(value: f64) -> String {
    if value == 0.0 {
        return "0".to_owned();
    }
    if value.fract() == 0.0 {
        return format!("{value:.0}");
    }
    let text = format!("{value:.6}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// Format a value with an explicit dash when absent.
#[must_use]
pub fn optional_percent(value: Option<f64>) -> String {
    value.map_or_else(|| "—".to_owned(), percent)
}

/// Format an optional number with a dash when absent.
#[must_use]
pub fn optional_number(value: Option<f64>) -> String {
    value.map_or_else(|| "—".to_owned(), number)
}

/// Format an optional currency value with a dash when absent.
#[must_use]
pub fn optional_currency(value: Option<f64>) -> String {
    value.map_or_else(|| "—".to_owned(), currency)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_match_the_shared_report_fixture() {
        assert_eq!(currency(10_000.0), "10,000.00");
        assert_eq!(currency(-12.345), "-12.35");
        assert_eq!(percent(0.02), "2.00%");
        assert_eq!(percent(0.0), "0.00%");
        assert_eq!(number(2.0), "2");
        assert_eq!(number(4.25), "4.25");
        assert_eq!(optional_percent(None), "—");
    }
}
