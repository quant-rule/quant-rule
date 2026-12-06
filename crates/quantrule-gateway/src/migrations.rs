//! The gateway's compiled-in migration lists.
//!
//! The runner lives in `quantrule-runtime`; a list belongs to the service that
//! owns the schema. P3 moved the `catalog` list to the data service and P5 moved
//! the run and research lists to `quantrule-evidence-service`. The gateway keeps
//! its own profile and account tables. The simulation schema and its `0014`
//! migration belong to `quantrule-simulation-service`; this list never applies
//! them.
//!
//! The Postgres list replays the released history (`0007`), adds email accounts
//! (`0008`), indexes the global sign-in window (`0009`), and adds the result-email
//! claim lease (`0010`), and indexes the report-email rate limit (`0011`).

use quantrule_runtime::migrations::Migration;

/// The gateway schema's Postgres migrations, in version order.
#[must_use]
pub fn gateway() -> Vec<Migration> {
    vec![
        Migration {
            version: 7,
            name: "profiles",
            sql: include_str!("../migrations/0007_profiles.sql"),
        },
        Migration {
            version: 8,
            name: "accounts",
            sql: include_str!("../migrations/0008_accounts.sql"),
        },
        Migration {
            version: 9,
            name: "login_request_window",
            sql: include_str!("../migrations/0009_login_request_window.sql"),
        },
        Migration {
            version: 10,
            name: "email_claim_lease",
            sql: include_str!("../migrations/0010_email_claim_lease.sql"),
        },
        Migration {
            version: 11,
            name: "report_email_index",
            sql: include_str!("../migrations/0011_report_email_index.sql"),
        },
    ]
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
    fn an_empty_database_gets_every_gateway_migration() {
        let available = gateway();
        let pending = plan(&[], &available).expect("plan");
        assert_eq!(pending.len(), available.len());
    }

    #[test]
    fn a_fully_migrated_database_gets_none() {
        let available = gateway();
        let applied: Vec<Applied> = available.iter().map(applied).collect();
        assert!(plan(&applied, &available).expect("plan").is_empty());
    }

    #[test]
    fn a_changed_body_is_refused() {
        let available = gateway();
        let mut applied = vec![applied(&available[0])];
        applied[0].checksum = "0000000000000000".to_owned();
        assert!(plan(&applied, &available).is_err());
    }

    #[test]
    fn versions_are_unique_and_ordered() {
        let available = gateway();
        let versions: Vec<i64> = available
            .iter()
            .map(|migration| migration.version)
            .collect();
        assert_eq!(versions, vec![7, 8, 9, 10, 11]);
    }

    #[test]
    fn the_gateway_list_never_names_another_service_schema() {
        for migration in gateway() {
            for forbidden in ["catalog.", "runs.", "research.", "simulation."] {
                assert!(
                    !migration.sql.contains(forbidden),
                    "{} names {forbidden}",
                    migration.name
                );
            }
        }
    }

    #[test]
    fn the_run_attempts_migration_is_not_registered_here() {
        // Evidence owns migration 13; the gateway must not apply a run schema.
        assert!(gateway().iter().all(|migration| migration.version != 13));
    }
}
