//! The evidence migration ledger.
//!
//! Evidence owns three schemas: `runs`, `research`, and the diagnostic `stage`
//! schema. The plan gives the first two one ledger, so this list is the only
//! place a run, hypothesis, or stage migration is applied. A SQL file is inert
//! until it is listed here; the retry-budget migration (`0013_run_attempts.sql`)
//! was parked with #646 and is registered here because the run store reads the
//! column it adds. Versions are local to the ledger and keep their historical
//! numbers.
//!

use quantrule_runtime::migrations::Migration;

/// The migrations this service carries, in version order.
#[must_use]
pub fn available() -> Vec<Migration> {
    let mut migrations = vec![
        Migration {
            version: 2,
            name: "runs",
            sql: include_str!("../migrations/0002_runs.sql"),
        },
        Migration {
            version: 4,
            name: "research",
            sql: include_str!("../migrations/0004_research.sql"),
        },
        Migration {
            version: 5,
            name: "hypothesis-body",
            sql: include_str!("../migrations/0005_hypothesis_body.sql"),
        },
        Migration {
            version: 8,
            name: "hypothesis-profile",
            sql: include_str!("../migrations/0008_hypothesis_profile.sql"),
        },
        Migration {
            version: 9,
            name: "run-submissions",
            sql: include_str!("../migrations/0009_run_submissions.sql"),
        },
        Migration {
            version: 13,
            name: "run-attempts",
            sql: include_str!("../migrations/0013_run_attempts.sql"),
        },
        Migration {
            version: 14,
            name: "stage",
            sql: include_str!("../migrations/0014_stage.sql"),
        },
        Migration {
            version: 15,
            name: "run-model-artifact",
            sql: include_str!("../migrations/0015_run_model_artifact.sql"),
        },
        Migration {
            version: 16,
            name: "research-ledger",
            sql: include_str!("../migrations/0016_research_ledger.sql"),
        },
        Migration {
            version: 17,
            name: "retention",
            sql: include_str!("../migrations/0017_retention.sql"),
        },
        Migration {
            version: 18,
            name: "outbox-and-releases",
            sql: include_str!("../migrations/0018_outbox_and_releases.sql"),
        },
        Migration {
            version: 19,
            name: "run-lease",
            sql: include_str!("../migrations/0019_run_lease.sql"),
        },
        Migration {
            version: 20,
            name: "run-lineage",
            sql: include_str!("../migrations/0020_run_lineage.sql"),
        },
        Migration {
            version: 21,
            name: "leader-lease",
            sql: include_str!("../migrations/0021_leader_lease.sql"),
        },
        Migration {
            version: 22,
            name: "stage-lease-outbox",
            sql: include_str!("../migrations/0022_stage_lease_outbox.sql"),
        },
        Migration {
            version: 23,
            name: "research-id-sequences",
            sql: include_str!("../migrations/0023_research_id_sequences.sql"),
        },
        Migration {
            version: 24,
            name: "research-baseline-supersession",
            sql: include_str!("../migrations/0024_research_baseline_supersession.sql"),
        },
        Migration {
            version: 25,
            name: "stage-artifact-references",
            sql: include_str!("../migrations/0025_stage_artifact_references.sql"),
        },
        Migration {
            version: 26,
            name: "object-deletions",
            sql: include_str!("../migrations/0026_object_deletions.sql"),
        },
        Migration {
            version: 27,
            name: "research-partition-access",
            sql: include_str!("../migrations/0027_research_partition_access.sql"),
        },
        Migration {
            version: 28,
            name: "run_annotations",
            sql: include_str!("../migrations/0028_run_annotations.sql"),
        },
        Migration {
            version: 29,
            name: "artifact_reference_releases",
            sql: include_str!("../migrations/0029_artifact_reference_releases.sql"),
        },
        Migration {
            version: 30,
            name: "run_finalized",
            sql: include_str!("../migrations/0030_run_finalized.sql"),
        },
        Migration {
            version: 31,
            name: "outbox_routing_key",
            sql: include_str!("../migrations/0031_outbox_routing_key.sql"),
        },
        Migration {
            version: 32,
            name: "research_outbox",
            sql: include_str!("../migrations/0032_research_outbox.sql"),
        },
        Migration {
            version: 33,
            name: "run-lease-epochs",
            sql: include_str!("../migrations/0033_run_lease_epochs.sql"),
        },
        Migration {
            version: 34,
            name: "reconcile-marks-and-baseline-heads",
            sql: include_str!("../migrations/0034_reconcile_marks_and_baseline_heads.sql"),
        },
        Migration {
            version: 35,
            name: "reset-baseline-tombstone",
            sql: include_str!("../migrations/0035_reset_baseline_tombstone.sql"),
        },
        Migration {
            version: 36,
            name: "model-governance",
            sql: include_str!("../migrations/0036_model_governance.sql"),
        },
        Migration {
            version: 37,
            name: "model-selection-stage",
            sql: include_str!("../migrations/0037_model_selection.sql"),
        },
        Migration {
            version: 38,
            name: "baseline-model-version",
            sql: include_str!("../migrations/0038_baseline_model_version.sql"),
        },
        Migration {
            version: 39,
            name: "run-model-selection",
            sql: include_str!("../migrations/0039_run_model_selection.sql"),
        },
        Migration {
            version: 40,
            name: "programme-search-space",
            sql: include_str!("../migrations/0040_programme_search_space.sql"),
        },
        Migration {
            version: 41,
            name: "programme-search-space-v3",
            sql: include_str!("../migrations/0041_programme_search_space_v3.sql"),
        },
        Migration {
            version: 42,
            name: "programme-search-space-v4",
            sql: include_str!("../migrations/0042_programme_search_space_v4.sql"),
        },
        Migration {
            version: 43,
            name: "profile-scoped-reconcile-marks",
            sql: include_str!("../migrations/0043_profile_scoped_reconcile_marks.sql"),
        },
        Migration {
            version: 44,
            name: "seed-current-model-baseline",
            sql: include_str!("../migrations/0044_seed_current_model_baseline.sql"),
        },
        Migration {
            version: 45,
            name: "stage-lease-epochs",
            sql: include_str!("../migrations/0045_stage_lease_epochs.sql"),
        },
        Migration {
            version: 46,
            name: "seed-revalidated-model-baseline",
            sql: include_str!("../migrations/0046_seed_revalidated_model_baseline.sql"),
        },
        Migration {
            version: 47,
            name: "seed-model-baseline-2026-12-25",
            sql: include_str!("../migrations/0047_seed_model_baseline_2026_12_25.sql"),
        },
    ];
    migrations.sort_by_key(|migration| migration.version);
    migrations
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantrule_runtime::migrations::{Applied, checksum, plan};

    fn applied(migration: &Migration) -> Applied {
        Applied {
            version: migration.version,
            name: migration.name.to_owned(),
            checksum: checksum(migration.sql),
        }
    }

    #[test]

    fn an_empty_database_gets_every_migration() {
        let available = available();
        let pending = plan(&[], &available).expect("plan");
        assert_eq!(pending.len(), available.len());
    }

    #[test]

    fn a_fully_migrated_database_gets_none() {
        let available = available();
        let applied: Vec<Applied> = available.iter().map(applied).collect();
        assert!(plan(&applied, &available).expect("plan").is_empty());
    }

    #[test]

    fn a_partial_database_gets_only_the_rest() {
        let available = available();
        let applied = vec![applied(&available[0])];
        let pending = plan(&applied, &available).expect("plan");
        assert_eq!(
            pending.iter().map(|m| m.version).collect::<Vec<_>>(),
            vec![
                4, 5, 8, 9, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30,
                31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47
            ]
        );
    }

    #[test]
    fn the_stage_lease_epochs_migration_is_registered() {
        let available = available();
        let migration = available
            .iter()
            .find(|migration| migration.version == 45)
            .expect("migration 45");
        assert_eq!(migration.name, "stage-lease-epochs");
        assert!(migration.sql.contains("stage.lease_epochs"));
        assert!(migration.sql.contains("last_term"));
        assert!(
            migration
                .sql
                .contains("SELECT stage_run_id, lease_term FROM stage.runs")
        );
    }

    #[test]
    fn the_seed_revalidated_model_baseline_migration_is_registered() {
        let available = available();
        let migration = available
            .iter()
            .find(|migration| migration.version == 46)
            .expect("migration 46");
        assert_eq!(migration.name, "seed-revalidated-model-baseline");
        assert!(migration.sql.contains("MODEL-2026-12-24-01"));
        assert!(migration.sql.contains("model:price-core@2026-12-24"));
        assert!(migration.sql.contains("MODEL-2026-12-15-01"));
    }

    #[test]
    fn the_seed_model_baseline_2026_12_25_migration_is_registered() {
        let available = available();
        let migration = available
            .iter()
            .find(|migration| migration.version == 47)
            .expect("migration 47");
        assert_eq!(migration.name, "seed-model-baseline-2026-12-25");
        assert!(migration.sql.contains("MODEL-2026-12-25-01"));
        assert!(migration.sql.contains("model:price-core@2026-12-25"));
        assert!(migration.sql.contains("MODEL-2026-12-24-01"));
    }

    #[test]
    fn the_seed_current_model_baseline_migration_is_registered() {
        let available = available();
        let migration = available
            .iter()
            .find(|migration| migration.version == 44)
            .expect("migration 44");
        assert_eq!(migration.name, "seed-current-model-baseline");
        assert!(migration.sql.contains("MODEL-2026-12-15-01"));
        assert!(migration.sql.contains("model:price-core@2026-12-13"));
    }

    #[test]

    fn a_changed_body_is_refused() {
        let available = available();
        let mut applied = vec![applied(&available[0])];
        applied[0].checksum = "0000000000000000".to_owned();
        assert!(plan(&applied, &available).is_err());
    }

    #[test]

    fn versions_are_unique_and_ordered() {
        let available = available();
        let versions: Vec<i64> = available
            .iter()
            .map(|migration| migration.version)
            .collect();
        assert_eq!(
            versions,
            vec![
                2, 4, 5, 8, 9, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29,
                30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47
            ]
        );
    }

    #[test]

    fn the_model_governance_migration_is_registered() {
        let available = available();
        let migration = available
            .iter()
            .find(|migration| migration.version == 36)
            .expect("migration 36");
        assert_eq!(migration.name, "model-governance");
        for table in [
            "research.programme_versions",
            "research.experiment_ledger",
            "research.evidence_records",
            "research.validator_decisions",
            "research.acceptance_decisions",
            "research.research_probes",
        ] {
            assert!(
                migration.sql.contains(table),
                "migration 36 must create {table}"
            );
        }
        assert!(migration.sql.contains("append-only"));
        assert!(migration.sql.contains("PROGRAM-2026-12-17-01"));
    }

    #[test]
    fn the_programme_v3_migration_is_registered() {
        let available = available();
        let migration = available
            .iter()
            .find(|migration| migration.version == 41)
            .expect("migration 41");
        assert_eq!(migration.name, "programme-search-space-v3");
        assert!(migration.sql.contains("PROGRAM-2026-12-17-01"));
        assert!(migration.sql.contains("884"));
        assert!(migration.sql.contains("0.00005656108597285068"));
    }

    #[test]
    fn the_programme_v4_migration_is_registered() {
        let available = available();
        let migration = available
            .iter()
            .find(|migration| migration.version == 42)
            .expect("migration 42");
        assert_eq!(migration.name, "programme-search-space-v4");
        assert!(migration.sql.contains("PROGRAM-2026-12-17-01"));
        assert!(migration.sql.contains("887"));
        assert!(migration.sql.contains("129"));
        assert!(migration.sql.contains("0.000056369785794813985"));
        assert!(migration.sql.contains("version\":4"));
    }

    #[test]
    fn the_model_selection_stage_migration_is_registered() {
        let available = available();
        let migration = available
            .iter()
            .find(|migration| migration.version == 37)
            .expect("migration 37");
        assert_eq!(migration.name, "model-selection-stage");
        assert!(migration.sql.contains("stage.selection_artifacts"));
        assert!(migration.sql.contains("model_artifacts"));
    }

    #[test]
    fn the_run_model_selection_migration_is_registered() {
        let migration = available()
            .into_iter()
            .find(|migration| migration.version == 39)
            .expect("migration 39");
        assert_eq!(migration.name, "run-model-selection");
        assert!(
            migration
                .sql
                .contains("ALTER TABLE runs.runs ADD COLUMN IF NOT EXISTS model_selection")
        );
    }

    #[test]

    fn the_run_attempts_migration_is_registered() {
        let available = available();
        let migration = available
            .iter()
            .find(|migration| migration.version == 13)
            .expect("migration 13");
        assert_eq!(migration.name, "run-attempts");
        assert!(
            migration.sql.contains("ADD COLUMN attempts"),
            "migration 13 must add the attempts column the run store reads"
        );
    }

    #[test]

    fn the_stage_migration_is_registered() {
        let available = available();
        let migration = available
            .iter()
            .find(|migration| migration.version == 14)
            .expect("migration 14");
        assert_eq!(migration.name, "stage");
        for table in ["stage.runs", "stage.submissions", "stage.artifacts"] {
            assert!(
                migration.sql.contains(table),
                "migration 14 must create {table}"
            );
        }
        assert!(
            migration.sql.contains("CREATE SCHEMA IF NOT EXISTS stage"),
            "migration 14 must create the stage schema"
        );
    }

    #[test]

    fn the_research_baseline_supersession_migration_is_registered() {
        let available = available();
        let migration = available
            .iter()
            .find(|migration| migration.version == 24)
            .expect("migration 24");
        assert_eq!(migration.name, "research-baseline-supersession");
        for index in ["baselines_one_root_per_tier", "baselines_superseded_once"] {
            assert!(
                migration.sql.contains(index),
                "migration 24 must create {index}"
            );
        }
        assert!(
            migration.sql.contains("baselines_append_only"),
            "migration 24 must restore the append-only trigger"
        );
    }

    #[test]

    fn the_research_id_sequences_migration_is_registered() {
        let available = available();
        let migration = available
            .iter()
            .find(|migration| migration.version == 23)
            .expect("migration 23");
        assert_eq!(migration.name, "research-id-sequences");
        for table in [
            "research.improvement_id_sequences",
            "research.improvement_id_tombstones",
        ] {
            assert!(
                migration.sql.contains(table),
                "migration 23 must create {table}"
            );
        }
        assert!(
            migration.sql.contains("research.retention_events"),
            "migration 23 must seed from erased ids"
        );
    }

    #[test]
    fn the_profile_scoped_reconcile_marks_migration_is_registered() {
        let available = available();
        let migration = available
            .iter()
            .find(|migration| migration.version == 43)
            .expect("migration 43");
        assert_eq!(migration.name, "profile-scoped-reconcile-marks");
        for fragment in [
            "CREATE TABLE IF NOT EXISTS runs.profile_reconcile_marks",
            "PRIMARY KEY (profile_id, kind, record_key)",
            "profile_reconcile_marks_profile_kind_idx",
        ] {
            assert!(
                migration.sql.contains(fragment),
                "migration 43 must name {fragment}"
            );
        }
        for destructive in ["DROP ", "DELETE ", "ALTER "] {
            assert!(
                !migration.sql.contains(destructive),
                "migration 43 must stay additive for rollback compatibility"
            );
        }
    }

    #[test]
    fn the_reconcile_marks_migration_is_registered() {
        let available = available();
        let migration = available
            .iter()
            .find(|migration| migration.version == 34)
            .expect("migration 34");
        assert_eq!(migration.name, "reconcile-marks-and-baseline-heads");
        for fragment in [
            "runs.reconcile_registered",
            "baselines_one_root_per_tier",
            "baselines_append_only",
        ] {
            assert!(
                migration.sql.contains(fragment),
                "migration 34 must name {fragment}"
            );
        }
    }

    #[test]
    fn the_reset_baseline_tombstone_migration_is_registered() {
        let available = available();
        let migration = available
            .iter()
            .find(|migration| migration.version == 35)
            .expect("migration 35");
        assert_eq!(migration.name, "reset-baseline-tombstone");
        assert!(
            migration.sql.contains("'RESET-2026-12-12'"),
            "migration 35 must record the reset tombstone id"
        );
        assert!(
            migration
                .sql
                .contains("ON CONFLICT (profile_id, invalidation_id) DO NOTHING"),
            "migration 35 must stay idempotent"
        );
    }

    #[test]
    fn the_research_outbox_migration_is_registered() {
        let available = available();
        let migration = available
            .iter()
            .find(|migration| migration.version == 32)
            .expect("migration 32");
        assert_eq!(migration.name, "research_outbox");
        for table in ["research.outbox", "published_at"] {
            assert!(
                migration.sql.contains(table),
                "migration 32 must name {table}"
            );
        }
    }

    #[test]

    fn the_outbox_migration_is_registered() {
        let available = available();
        let migration = available
            .iter()
            .find(|migration| migration.version == 18)
            .expect("migration 18");
        assert_eq!(migration.name, "outbox-and-releases");
        for table in ["runs.outbox", "runs.dataset_reference_releases"] {
            assert!(
                migration.sql.contains(table),
                "migration 18 must create {table}"
            );
        }
        assert!(
            migration.sql.contains("ON DELETE CASCADE"),
            "migration 18 must remove a notification with its run"
        );
    }

    #[test]

    fn the_run_lease_migration_is_registered() {
        let available = available();
        let migration = available
            .iter()
            .find(|migration| migration.version == 19)
            .expect("migration 19");
        assert_eq!(migration.name, "run-lease");
        for column in ["lease_holder", "lease_term", "lease_expires_at"] {
            assert!(
                migration.sql.contains(column),
                "migration 19 must add {column}"
            );
        }
        assert!(
            migration.sql.contains("runs_lease_expiry_idx"),
            "migration 19 must index the lease expiry"
        );
    }

    #[test]

    fn the_run_lineage_migration_is_registered() {
        let available = available();
        let migration = available
            .iter()
            .find(|migration| migration.version == 20)
            .expect("migration 20");
        assert_eq!(migration.name, "run-lineage");
        for table in ["runs.run_lineage", "runs.run_lineage_references"] {
            assert!(
                migration.sql.contains(table),
                "migration 20 must create {table}"
            );
        }
        assert!(
            migration.sql.contains("ON DELETE CASCADE"),
            "migration 20 must remove lineage with its run"
        );
    }

    #[test]

    fn the_leader_lease_migration_is_registered() {
        let available = available();
        let migration = available
            .iter()
            .find(|migration| migration.version == 21)
            .expect("migration 21");
        assert_eq!(migration.name, "leader-lease");
        for column in ["holder", "term", "expires_at", "updated_at"] {
            assert!(
                migration.sql.contains(column),
                "migration 21 must add {column}"
            );
        }
        assert!(
            migration.sql.contains("runs.leader_lease"),
            "migration 21 must create the leader lease"
        );
        assert!(
            migration.sql.contains("ON CONFLICT (singleton) DO NOTHING"),
            "migration 21 must seed the singleton idempotently"
        );
    }

    #[test]

    fn the_list_owns_only_the_evidence_schemas() {
        for migration in available() {
            for forbidden in ["catalog.", "simulation.", "gateway."] {
                assert!(
                    !migration.sql.contains(forbidden),
                    "{} names {forbidden}",
                    migration.name
                );
            }
        }
    }
}
