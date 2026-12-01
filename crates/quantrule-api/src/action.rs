//! Conditional record actions shared by both clients.
//!
//! A record publishes the actions its current state allows. The browser disables
//! a control from this list; the shell may check it before sending. The server
//! remains authoritative, and no predicate is duplicated in a client.

use serde::{Deserialize, Serialize};

/// One action a record may allow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ActionId {
    /// Cancel an active run or stage.
    Cancel,
    /// Archive a record.
    Archive,
    /// Erase an archived record.
    Erase,
    /// Download or fetch an artifact.
    Fetch,
    /// Delete a diagnostic stage.
    Delete,
    /// Submit a pre-registration as a pipeline run.
    Submit,
    /// Record a human decision.
    Decide,
    /// Validate a draft pack.
    Validate,
    /// Freeze a validated pack.
    Freeze,
    /// Retire a frozen pack.
    Retire,
    /// Record a simulation mark.
    Mark,
    /// Remove a simulation mark.
    Unmark,
    /// Run the simulation oracle.
    Oracle,
    /// Run the simulation check or read the stored check.
    Check,
    /// Compare an improvement run with a baseline.
    Compare,
}

impl ActionId {
    /// The wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Cancel => "cancel",
            Self::Archive => "archive",
            Self::Erase => "erase",
            Self::Fetch => "fetch",
            Self::Delete => "delete",
            Self::Submit => "submit",
            Self::Decide => "decide",
            Self::Validate => "validate",
            Self::Freeze => "freeze",
            Self::Retire => "retire",
            Self::Mark => "mark",
            Self::Unmark => "unmark",
            Self::Oracle => "oracle",
            Self::Check => "check",
            Self::Compare => "compare",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn actions_serialize_as_snake_case_tokens() {
        assert_eq!(
            serde_json::to_string(&ActionId::Unmark).expect("encode"),
            "\"unmark\""
        );
        assert_eq!(ActionId::Check.as_str(), "check");
    }
}
