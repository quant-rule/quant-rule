//! The read-only research programme and charter context.
//!
//! The record is embedded from `contracts/programme.json`. The route adds
//! profile-scoped links to research rows; nothing here is a model reading or a
//! strategy decision.

use serde::{Deserialize, Serialize};

use crate::improvement::{BaselineRecord, ImprovementRunSummary, ImprovementTier};

/// One declared programme partition.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgrammePartition {
    /// The partition name, such as `model_dev`.
    pub name: String,
    /// The inclusive start date.
    pub from: String,
    /// The inclusive end date.
    pub to: String,
    /// What the partition is used for.
    #[serde(rename = "use")]
    pub use_case: String,
}

/// One pre-registered hypothesis cell.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgrammeCell {
    /// The stable cell id.
    pub cell_id: String,
    /// One falsifiable sentence.
    pub hypothesis: String,
    /// The family and state the cell tests.
    pub family: String,
    /// Whether the cell is primary.
    pub primary: bool,
}

/// The programme budget and holdout state.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgrammeBudget {
    /// Maximum parallel cells.
    pub max_parallel_cells: u32,
    /// The pre-registered iteration cap.
    pub iteration_cap: u32,
    /// `closed` or `final`.
    pub holdout: String,
}

/// Profile-scoped links from the programme to research rows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProgrammeLinks {
    /// Improvement runs for the programme tier, newest first.
    pub runs: Vec<ImprovementRunSummary>,
    /// Accepted baselines for the programme tier.
    pub baselines: Vec<BaselineRecord>,
    /// Every improvement run for the programme tier, including those outside
    /// the display window. A client uses this field for the budget count and
    /// never infers the count from the capped `runs` list.
    #[serde(default)]
    pub iterations_used: u64,
}

/// The read-only programme record.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Programme {
    /// `quantrule.programme/v1`.
    pub schema: String,
    /// The stable programme id.
    pub programme_id: String,
    /// The human title.
    pub title: String,
    /// The programme status.
    pub status: String,
    /// The premise.
    pub premise: String,
    /// The economic rationale.
    pub economic_rationale: String,
    /// The changed tier.
    pub tier: ImprovementTier,
    /// The frozen inputs.
    pub frozen: Vec<String>,
    /// The declared partitions.
    pub partitions: Vec<ProgrammePartition>,
    /// The budget and holdout.
    pub budget: ProgrammeBudget,
    /// The pre-registered cells.
    pub cells: Vec<ProgrammeCell>,
    /// The human-owned charter path.
    pub charter: String,
    /// The architecture decision path.
    pub adr: String,
    /// Profile-scoped links, filled by the route.
    #[serde(default)]
    pub links: ProgrammeLinks,
}

impl Programme {
    /// Validate the embedded record.
    ///
    /// # Errors
    ///
    /// Returns a message when the schema, identity, premise, partitions, cells,
    /// or holdout state is missing or unknown.
    pub fn validate(&self) -> Result<(), String> {
        if self.schema != "quantrule.programme/v1" {
            return Err(format!("the programme schema is {}", self.schema));
        }
        if self.programme_id.trim().is_empty() {
            return Err(String::from("the programme has no id"));
        }
        if self.title.trim().is_empty() || self.premise.trim().is_empty() {
            return Err(String::from("the programme has no title or premise"));
        }
        if self.partitions.is_empty() {
            return Err(String::from("the programme has no partitions"));
        }
        if self.cells.is_empty() {
            return Err(String::from("the programme has no cells"));
        }
        if !matches!(self.budget.holdout.as_str(), "closed" | "final") {
            return Err(format!(
                "the programme holdout is {}, not closed or final",
                self.budget.holdout
            ));
        }
        for cell in &self.cells {
            if cell.cell_id.trim().is_empty() || cell.hypothesis.trim().is_empty() {
                return Err(String::from("a programme cell has no id or hypothesis"));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record() -> Programme {
        serde_json::from_str(include_str!("../../../contracts/programme.json"))
            .expect("the programme record")
    }

    #[test]
    fn the_embedded_record_validates() {
        record().validate().expect("valid");
        assert_eq!(record().tier, ImprovementTier::Model);
        assert_eq!(record().budget.holdout, "closed");
        assert_eq!(record().cells.len(), 10);
    }

    #[test]
    fn a_missing_cell_or_bad_holdout_is_refused() {
        let mut value = record();
        value.cells.clear();
        assert!(value.validate().is_err());
        let mut value = record();
        value.budget.holdout = String::from("open");
        assert!(value.validate().is_err());
    }
}
