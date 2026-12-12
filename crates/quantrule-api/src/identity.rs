//! The `kind:line@UTC-date` identity contract.
//!
//! A model, strategy, execution, portfolio, or policy identity is written
//! `<kind>:<line>@<YYYY-MM-DD>`. The line names the premise and the date is the
//! UTC day the edition was frozen. The identity is immutable: a changed premise
//! starts a new line, and a changed rule within the same premise gets a new
//! edition date. The parser is pure and reads no clock; the date is a recorded
//! human decision, not an ambient value.
//!
//! The type/line split keeps a model and a strategy from sharing an identifier.
//! The run configuration is the only place the two identities meet.

use std::fmt;

/// The five identity namespaces.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IdentityKind {
    /// A model edition.
    Model,
    /// A strategy edition.
    Strategy,
    /// An execution contract edition.
    Execution,
    /// A portfolio contract edition.
    Portfolio,
    /// A policy edition.
    Policy,
}

impl IdentityKind {
    /// The exact lowercase kind token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Model => "model",
            Self::Strategy => "strategy",
            Self::Execution => "execution",
            Self::Portfolio => "portfolio",
            Self::Policy => "policy",
        }
    }

    /// Every kind, in contract order.
    pub const ALL: [Self; 5] = [
        Self::Model,
        Self::Strategy,
        Self::Execution,
        Self::Portfolio,
        Self::Policy,
    ];

    /// Parses an exact lowercase kind token.
    #[must_use]
    pub fn parse(token: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == token)
    }
}

impl fmt::Display for IdentityKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// A validated UTC freeze date.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EditionDate {
    year: u16,
    month: u8,
    day: u8,
}

impl EditionDate {
    /// Builds a date after checking the Gregorian calendar.
    ///
    /// The year range is 1000–9999 so the textual form is always four digits.
    ///
    /// # Errors
    ///
    /// Returns [`IdentityError::InvalidDate`] when a component is out of range
    /// or the day does not exist in that month.
    pub fn new(year: u16, month: u8, day: u8) -> Result<Self, IdentityError> {
        if !(1000..=9999).contains(&year)
            || month == 0
            || month > 12
            || day == 0
            || day > days_in_month(year, month)
        {
            return Err(IdentityError::InvalidDate);
        }
        Ok(Self { year, month, day })
    }

    /// The four-digit year.
    #[must_use]
    pub const fn year(self) -> u16 {
        self.year
    }

    /// The month, 1–12.
    #[must_use]
    pub const fn month(self) -> u8 {
        self.month
    }

    /// The day, 1–31.
    #[must_use]
    pub const fn day(self) -> u8 {
        self.day
    }
}

impl fmt::Display for EditionDate {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{:04}-{:02}-{:02}",
            self.year, self.month, self.day
        )
    }
}

/// A validated identity.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Identity {
    kind: IdentityKind,
    line: String,
    edition: EditionDate,
}

impl Identity {
    /// Parses the canonical textual form.
    ///
    /// The accepted grammar is:
    ///
    /// ```text
    /// <kind>:<line>@<YYYY-MM-DD>
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`IdentityError`] for an unknown kind, a malformed line, or an
    /// invalid date. The parser never guesses at an extension.
    pub fn parse(value: &str) -> Result<Self, IdentityError> {
        let (kind, rest) = value.split_once(':').ok_or(IdentityError::MissingKind)?;
        let kind = IdentityKind::parse(kind).ok_or(IdentityError::UnknownKind)?;
        let (line, edition) = rest.split_once('@').ok_or(IdentityError::MissingEdition)?;
        if line.is_empty() {
            return Err(IdentityError::EmptyLine);
        }
        validate_line(line)?;
        let edition = parse_date(edition)?;
        Ok(Self {
            kind,
            line: line.to_owned(),
            edition,
        })
    }

    /// Builds an identity from validated parts.
    ///
    /// # Errors
    ///
    /// Returns [`IdentityError::InvalidLine`] when the line is malformed.
    pub fn new(
        kind: IdentityKind,
        line: &str,
        edition: EditionDate,
    ) -> Result<Self, IdentityError> {
        validate_line(line)?;
        Ok(Self {
            kind,
            line: line.to_owned(),
            edition,
        })
    }

    /// The identity namespace.
    #[must_use]
    pub const fn kind(&self) -> IdentityKind {
        self.kind
    }

    /// The line name.
    #[must_use]
    pub fn line(&self) -> &str {
        &self.line
    }

    /// The UTC freeze date.
    #[must_use]
    pub const fn edition(&self) -> EditionDate {
        self.edition
    }
}

impl fmt::Display for Identity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{}@{}", self.kind, self.line, self.edition)
    }
}

impl Identity {
    /// The filesystem- and branch-safe slug, `<kind>-<line>-<date>`.
    #[must_use]
    pub fn slug(&self) -> String {
        format!("{}-{}-{}", self.kind, self.line, self.edition)
    }
}

/// Why an identity string was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IdentityError {
    /// The `:` kind separator is absent.
    MissingKind,
    /// The kind is not one of the five namespaces.
    UnknownKind,
    /// The `@` edition separator is absent.
    MissingEdition,
    /// The line is empty.
    EmptyLine,
    /// The line has an illegal character or shape.
    InvalidLine,
    /// The edition is not a valid UTC Gregorian date.
    InvalidDate,
}

impl IdentityError {
    /// A stable message suitable for a config error's expected value.
    #[must_use]
    pub const fn reason(self) -> &'static str {
        match self {
            Self::MissingKind => "a kind before ':'",
            Self::UnknownKind => "model, strategy, execution, portfolio, or policy",
            Self::MissingEdition => "an '@' before the UTC date",
            Self::EmptyLine => "a non-empty line",
            Self::InvalidLine => "lowercase kebab-case line, 2-40 characters",
            Self::InvalidDate => "a valid YYYY-MM-DD UTC date",
        }
    }
}

impl fmt::Display for IdentityError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.reason())
    }
}

fn validate_line(line: &str) -> Result<(), IdentityError> {
    let bytes = line.as_bytes();
    if !(2..=40).contains(&bytes.len()) {
        return Err(IdentityError::InvalidLine);
    }
    if !bytes[0].is_ascii_lowercase() {
        return Err(IdentityError::InvalidLine);
    }
    let mut previous_hyphen = false;
    for byte in bytes {
        match byte {
            b'a'..=b'z' | b'0'..=b'9' => previous_hyphen = false,
            b'-' => {
                if previous_hyphen {
                    return Err(IdentityError::InvalidLine);
                }
                previous_hyphen = true;
            }
            _ => return Err(IdentityError::InvalidLine),
        }
    }
    if previous_hyphen {
        return Err(IdentityError::InvalidLine);
    }
    Ok(())
}

fn parse_date(value: &str) -> Result<EditionDate, IdentityError> {
    let bytes = value.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return Err(IdentityError::InvalidDate);
    }
    if !bytes[..4].iter().all(u8::is_ascii_digit)
        || !bytes[5..7].iter().all(u8::is_ascii_digit)
        || !bytes[8..].iter().all(u8::is_ascii_digit)
    {
        return Err(IdentityError::InvalidDate);
    }
    let year = parse_component(&bytes[..4])?;
    let month = parse_component(&bytes[5..7])?;
    let day = parse_component(&bytes[8..])?;
    let month = u8::try_from(month).map_err(|_| IdentityError::InvalidDate)?;
    let day = u8::try_from(day).map_err(|_| IdentityError::InvalidDate)?;
    EditionDate::new(year, month, day)
}

fn parse_component(digits: &[u8]) -> Result<u16, IdentityError> {
    let mut value: u16 = 0;
    for byte in digits {
        value = value
            .checked_mul(10)
            .and_then(|value| value.checked_add(u16::from(byte - b'0')))
            .ok_or(IdentityError::InvalidDate)?;
    }
    Ok(value)
}

const fn is_leap_year(year: u16) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

const fn days_in_month(year: u16, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::{EditionDate, Identity, IdentityError, IdentityKind};

    #[test]
    fn every_kind_round_trips_and_slugs() {
        let cases = [
            ("model:price-core@2026-12-12", "model-price-core-2026-12-12"),
            (
                "strategy:compression-fade@2026-12-12",
                "strategy-compression-fade-2026-12-12",
            ),
            (
                "execution:next-open@2026-12-12",
                "execution-next-open-2026-12-12",
            ),
            (
                "portfolio:fixed-risk@2026-12-12",
                "portfolio-fixed-risk-2026-12-12",
            ),
            ("policy:research@2026-12-12", "policy-research-2026-12-12"),
        ];
        for (text, slug) in cases {
            let identity = Identity::parse(text).expect("the identity is valid");
            assert_eq!(identity.to_string(), text);
            assert_eq!(identity.slug(), slug);
        }
    }

    #[test]
    fn the_kind_is_one_of_the_five_namespaces() {
        for kind in IdentityKind::ALL {
            assert_eq!(IdentityKind::parse(kind.as_str()), Some(kind));
        }
        assert_eq!(IdentityKind::parse("Model"), None);
        assert_eq!(IdentityKind::parse("tenant"), None);
    }

    #[test]
    fn the_line_accepts_lowercase_kebab_case() {
        let longest = "x".repeat(40);
        for line in ["ab", "price-core", "a1-b2-c3", longest.as_str()] {
            let text = format!("model:{line}@2026-12-12");
            assert!(Identity::parse(&text).is_ok(), "{line}");
        }
    }

    #[test]
    fn the_line_rejects_bad_shape() {
        for line in [
            "a",
            "Price-core",
            "price_core",
            "price.core",
            "-price",
            "price-",
            "price--core",
            "1price",
            "price core",
            "",
        ] {
            let text = format!("model:{line}@2026-12-12");
            assert!(Identity::parse(&text).is_err(), "{line}");
        }
        let long = "x".repeat(41);
        assert!(Identity::parse(&format!("model:{long}@2026-12-12")).is_err());
    }

    #[test]
    fn the_date_accepts_real_calendar_days() {
        for date in ["2026-12-12", "2024-02-29", "2000-02-29", "1999-12-31"] {
            assert!(Identity::parse(&format!("model:price-core@{date}")).is_ok());
        }
    }

    #[test]
    fn the_date_rejects_bad_calendar_days() {
        for date in [
            "2025-02-29",
            "2026-13-01",
            "2026-00-10",
            "2026-04-31",
            "2026-1-01",
            "2026-12-1",
            "26-12-12",
            "2026/12/12",
            "2026-12-12T00:00:00Z",
            "0000-01-01",
        ] {
            assert!(
                Identity::parse(&format!("model:price-core@{date}")).is_err(),
                "{date}"
            );
        }
    }

    #[test]
    fn the_separators_are_required() {
        for text in [
            "model-price-core-2026-12-12",
            "model:price-core",
            "price-core@2026-12-12",
            "model:price-core@",
            "model:@2026-12-12",
        ] {
            assert!(Identity::parse(text).is_err(), "{text}");
        }
    }

    #[test]
    fn legacy_identities_are_rejected() {
        for text in ["M1.3", "E1.0", "P1.0", "POL1.0", "S1.0", "SR13", "SBE-01"] {
            assert!(Identity::parse(text).is_err(), "{text}");
        }
    }

    #[test]
    fn the_error_reasons_are_stable() {
        assert_eq!(
            Identity::parse("M1.3").expect_err("legacy"),
            IdentityError::MissingKind
        );
        assert_eq!(
            Identity::parse("tenant:price-core@2026-12-12").expect_err("kind"),
            IdentityError::UnknownKind
        );
        assert_eq!(
            Identity::parse("model:price-core").expect_err("edition"),
            IdentityError::MissingEdition
        );
        assert_eq!(
            Identity::parse("model:Price@2026-12-12").expect_err("line"),
            IdentityError::InvalidLine
        );
        assert_eq!(
            Identity::parse("model:price@2025-02-29").expect_err("date"),
            IdentityError::InvalidDate
        );
    }

    #[test]
    fn a_date_can_be_built_from_parts() {
        let date = EditionDate::new(2026, 12, 12).expect("valid");
        assert_eq!(date.year(), 2026);
        assert_eq!(date.month(), 12);
        assert_eq!(date.day(), 12);
        assert_eq!(date.to_string(), "2026-12-12");
        assert!(EditionDate::new(2026, 2, 29).is_err());
    }
}
