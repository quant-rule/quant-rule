//! The research-ledger conformance suite.
//!
//! The shared conformance bodies run against the memory store; the Postgres
//! case is opt-in because it needs a live server. This target covers the
//! two-step pipeline link, the accepted-only digest rule, the append-only
//! registries, and the seeded committed rows.

mod research_ledger_support;

use quantrule_api::{BaselineRecord, Digest, ImprovementDecision, ImprovementTier, RunId};
use quantrule_evidence_service::migrations;
use quantrule_evidence_service::research::{
    DecisionWrite, ImprovementStore, MemoryImprovementStore, PgImprovementStore,
};

use research_ledger_support::{
    baseline, baseline_order_conformance, digest, invalidation, ledger_conformance, manifest,
    profile, registry_conformance,
};

#[tokio::test]
async fn the_memory_ledger_conforms() {
    let store = MemoryImprovementStore::default();
    ledger_conformance(&store, &profile("memory-ledger")).await;
}

#[tokio::test]
async fn the_memory_registries_conform() {
    let store = MemoryImprovementStore::default();
    registry_conformance(&store, &profile("memory-registry")).await;
}

#[tokio::test]
async fn the_memory_baselines_are_newest_first() {
    let store = MemoryImprovementStore::default();
    baseline_order_conformance(&store, &profile("memory-baseline-order")).await;
}

#[tokio::test]
async fn concurrent_allocations_are_distinct() {
    let store = MemoryImprovementStore::default();
    let owner = profile("sequence-concurrent");
    let first = {
        let store = store.clone();
        let owner = owner.clone();
        tokio::spawn(async move {
            store
                .allocate_improvement_sequence(
                    owner,
                    ImprovementTier::Model,
                    "2026-11-17".to_owned(),
                )
                .await
        })
    };
    let second = {
        let store = store.clone();
        let owner = owner.clone();
        tokio::spawn(async move {
            store
                .allocate_improvement_sequence(
                    owner,
                    ImprovementTier::Model,
                    "2026-11-17".to_owned(),
                )
                .await
        })
    };
    let (first, second) = tokio::join!(first, second);
    let mut values = vec![
        first.expect("the first task").expect("the first sequence"),
        second
            .expect("the second task")
            .expect("the second sequence"),
    ];
    values.sort_unstable();
    assert_eq!(values, vec![1, 2]);
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn concurrent_postgres_accepts_leave_one_current_head() {
    let url = std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name a disposable Postgres database; \
         this test is ignored in the fast gate",
    );
    let database = quantrule_runtime::adapters::postgres::PgDatabase::connect(&url)
        .await
        .expect("the Postgres pool");
    quantrule_runtime::adapters::postgres::apply_migrations_in(
        database.pool(),
        "runs",
        &migrations::available(),
    )
    .await
    .expect("the evidence migrations");
    let store = PgImprovementStore::new(database.pool().clone());
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the clock")
        .as_nanos();
    let owner = profile(&format!("pg-head-{}-{stamp}", std::process::id()));
    let mut writes = Vec::new();
    for (id, seed) in [
        ("MODEL-2026-11-17-91", "first concurrent baseline"),
        ("MODEL-2026-11-17-92", "second concurrent baseline"),
    ] {
        store
            .create(
                owner.clone(),
                manifest(id),
                "2026-11-17T00:00:00Z".to_owned(),
            )
            .await
            .expect("the pre-registration");
        store
            .link_run(
                owner.clone(),
                id.to_owned(),
                RunId(digest(seed)),
                "2026-11-17T00:01:00Z".to_owned(),
            )
            .await
            .expect("the run link");
        store
            .link_digest(
                owner.clone(),
                id.to_owned(),
                Digest::sha256(seed.as_bytes()),
            )
            .await
            .expect("the digest");
        writes.push(DecisionWrite {
            decision: ImprovementDecision::Accepted,
            note: "the concurrent criterion passed".to_owned(),
            decided_at: "2026-11-17T00:10:00Z".to_owned(),
            baseline: Some(BaselineRecord {
                model_version: None,
                baseline_id: id.to_owned(),
                tier: ImprovementTier::Model,
                run_id: Some(RunId(digest(seed)).to_string()),
                improvement_id: Some(id.to_owned()),
                accepted_by: "Human".to_owned(),
                accepted_on: "2026-11-17".to_owned(),
                scope: "the concurrent baseline scope".to_owned(),
                supersedes: None,
                created_at: "2026-11-17T00:10:00Z".to_owned(),
            }),
            invalidation: None,
        });
    }
    let (first, second) = tokio::join!(
        store.decide_with_registry(
            owner.clone(),
            "MODEL-2026-11-17-91".to_owned(),
            writes.remove(0),
        ),
        store.decide_with_registry(
            owner.clone(),
            "MODEL-2026-11-17-92".to_owned(),
            writes.remove(0),
        ),
    );
    first.expect("the first accept");
    second.expect("the second accept");
    let rows = store.baselines(owner).await.expect("the baseline rows");
    let heads: Vec<&BaselineRecord> = rows.iter().filter(|row| row.supersedes.is_none()).collect();
    assert_eq!(heads.len(), 1, "a tier has exactly one current head");
    assert_eq!(
        rows.iter().filter(|row| row.supersedes.is_some()).count(),
        1,
        "the second accept supersedes the first"
    );
}

#[tokio::test]
#[ignore = "needs QR_TEST_DATABASE_URL pointing at a disposable Postgres"]
async fn the_postgres_ledger_conforms() {
    let url = std::env::var("QR_TEST_DATABASE_URL").expect(
        "QR_TEST_DATABASE_URL must name a disposable Postgres database; \
         this test is ignored in the fast gate",
    );
    let database = quantrule_runtime::adapters::postgres::PgDatabase::connect(&url)
        .await
        .expect("the Postgres pool");
    quantrule_runtime::adapters::postgres::apply_migrations_in(
        database.pool(),
        "runs",
        &migrations::available(),
    )
    .await
    .expect("the evidence migrations");
    let store = PgImprovementStore::new(database.pool().clone());
    let owner = profile(&format!("pg-ledger-{}", std::process::id()));
    ledger_conformance(&store, &owner).await;
    registry_conformance(
        &store,
        &profile(&format!("pg-registry-{}", std::process::id())),
    )
    .await;
    baseline_order_conformance(
        &store,
        &profile(&format!("pg-baseline-order-{}", std::process::id())),
    )
    .await;

    let baseline_owner = profile(&format!("pg-baseline-{}", std::process::id()));
    for (id, seed) in [
        ("MODEL-2026-11-17-11", "first baseline"),
        ("MODEL-2026-11-17-12", "second baseline"),
    ] {
        store
            .create(
                baseline_owner.clone(),
                manifest(id),
                "2026-11-17T00:00:00Z".to_owned(),
            )
            .await
            .expect("the baseline pre-registration");
        store
            .link_run(
                baseline_owner.clone(),
                id.to_owned(),
                RunId(digest(seed)),
                "2026-11-17T00:01:00Z".to_owned(),
            )
            .await
            .expect("the baseline run link");
        store
            .link_digest(
                baseline_owner.clone(),
                id.to_owned(),
                Digest::sha256(seed.as_bytes()),
            )
            .await
            .expect("the baseline digest");
        store
            .decide_with_registry(
                baseline_owner.clone(),
                id.to_owned(),
                DecisionWrite {
                    decision: ImprovementDecision::Accepted,
                    note: "the baseline criteria passed".to_owned(),
                    decided_at: "2026-11-17T00:10:00Z".to_owned(),
                    baseline: Some(BaselineRecord {
                        model_version: None,
                        baseline_id: id.to_owned(),
                        tier: ImprovementTier::Model,
                        run_id: Some(RunId(digest(seed)).to_string()),
                        improvement_id: Some(id.to_owned()),
                        accepted_by: "Human".to_owned(),
                        accepted_on: "2026-11-17".to_owned(),
                        scope: "the test baseline scope".to_owned(),
                        supersedes: None,
                        created_at: "2026-11-17T00:10:00Z".to_owned(),
                    }),
                    invalidation: None,
                },
            )
            .await
            .expect("the baseline decision");
    }
    let baseline_rows = store
        .baselines(baseline_owner.clone())
        .await
        .expect("the baseline rows");
    assert_eq!(baseline_rows.len(), 2);
    let second_baseline = baseline_rows
        .iter()
        .find(|row| row.baseline_id == "MODEL-2026-11-17-12")
        .expect("the second baseline");
    assert_eq!(
        second_baseline.supersedes.as_deref(),
        Some("MODEL-2026-11-17-11")
    );

    let baselines = store
        .baselines(profile("default"))
        .await
        .expect("baselines");
    assert_eq!(baselines.len(), 6);
    let seeded: Vec<(String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT baseline_id, supersedes, model_version FROM research.baselines
          WHERE profile_id = 'default' AND tier = 'model'
          ORDER BY accepted_on, created_at, baseline_id",
    )
    .fetch_all(database.pool())
    .await
    .expect("the seeded baseline chain");
    assert_eq!(seeded.len(), 6);
    assert_eq!(seeded[0].1, None);
    assert_eq!(seeded[1].1.as_deref(), Some("MODEL-2026-11-04-04..05"));
    assert_eq!(seeded[2].1.as_deref(), Some("MODEL-2026-11-04-06..07"));
    assert_eq!(seeded[3].0, "MODEL-2026-12-15-01");
    assert_eq!(seeded[3].1.as_deref(), Some("MODEL-2026-11-04-10..11"));
    assert_eq!(seeded[3].2.as_deref(), Some("model:price-core@2026-12-13"));
    assert_eq!(seeded[4].0, "MODEL-2026-12-24-01");
    assert_eq!(seeded[4].1.as_deref(), Some("MODEL-2026-12-15-01"));
    assert_eq!(seeded[4].2.as_deref(), Some("model:price-core@2026-12-24"));
    assert_eq!(seeded[5].0, "MODEL-2026-12-25-01");
    assert_eq!(seeded[5].1.as_deref(), Some("MODEL-2026-12-24-01"));
    assert_eq!(seeded[5].2.as_deref(), Some("model:price-core@2026-12-25"));
    let invalidations = store
        .invalidations(profile("default"))
        .await
        .expect("invalidations");
    assert_eq!(invalidations.len(), 9);
    assert_eq!(invalidations[0].invalidation_id, "RESET-2026-12-12");
    assert_eq!(invalidations[0].date, "2026-12-12");

    let manifest_update = sqlx::query(
        "UPDATE research.improvement_runs SET manifest = '{}'::jsonb
          WHERE profile_id = $1 AND improvement_id = 'MODEL-2026-11-17-01'",
    )
    .bind(owner.as_str())
    .execute(database.pool())
    .await;
    assert!(manifest_update.is_err(), "a manifest is immutable");

    let relink = sqlx::query(
        "UPDATE research.improvement_runs SET pipeline_run_id = $2
          WHERE profile_id = $1 AND improvement_id = 'MODEL-2026-11-17-01'",
    )
    .bind(owner.as_str())
    .bind(RunId(digest("another run")).to_string())
    .execute(database.pool())
    .await;
    assert!(relink.is_err(), "a pipeline link is recorded once");

    let change_digest = sqlx::query(
        "UPDATE research.improvement_runs SET canonical_digest = $2
          WHERE profile_id = $1 AND improvement_id = 'MODEL-2026-11-17-01'",
    )
    .bind(owner.as_str())
    .bind(digest("another result").to_string())
    .execute(database.pool())
    .await;
    assert!(change_digest.is_err(), "a canonical digest is immutable");

    let registry_owner = profile(&format!("pg-append-{}", std::process::id()));
    let baseline = baseline(registry_owner.as_str());
    let invalidation = invalidation(registry_owner.as_str());
    store
        .add_baseline(registry_owner.clone(), baseline.clone())
        .await
        .expect("the baseline append");
    store
        .add_invalidation(registry_owner.clone(), invalidation.clone())
        .await
        .expect("the invalidation append");

    let baseline_update = sqlx::query(
        "UPDATE research.baselines SET scope = 'changed'
          WHERE profile_id = $1 AND baseline_id = $2",
    )
    .bind(registry_owner.as_str())
    .bind(&baseline.baseline_id)
    .execute(database.pool())
    .await;
    assert!(baseline_update.is_err(), "a baseline is append-only");

    let invalidation_delete = sqlx::query(
        "DELETE FROM research.invalidations
          WHERE profile_id = $1 AND invalidation_id = $2",
    )
    .bind(registry_owner.as_str())
    .bind(&invalidation.invalidation_id)
    .execute(database.pool())
    .await;
    assert!(
        invalidation_delete.is_err(),
        "an invalidation cannot be deleted"
    );

    let erasure_owner = profile(&format!("pg-erasure-{}", std::process::id()));
    let erasure_id = "MODEL-2026-11-17-09";
    store
        .create(
            erasure_owner.clone(),
            manifest(erasure_id),
            "2026-11-17T00:00:00Z".to_owned(),
        )
        .await
        .expect("the erasure pre-registration");
    store
        .archive(
            erasure_owner.clone(),
            erasure_id.to_owned(),
            "2026-11-17T00:00:01Z".to_owned(),
        )
        .await
        .expect("the erasure archive");
    store
        .erase(erasure_owner.clone(), erasure_id.to_owned())
        .await
        .expect("the erasure");
    let tombstone: Option<(String,)> = sqlx::query_as(
        "SELECT improvement_id FROM research.improvement_id_tombstones
          WHERE profile_id = $1 AND improvement_id = $2",
    )
    .bind(erasure_owner.as_str())
    .bind(erasure_id)
    .fetch_optional(database.pool())
    .await
    .expect("the tombstone read");
    assert_eq!(tombstone, Some((erasure_id.to_owned(),)));
    let tombstone_delete =
        sqlx::query("DELETE FROM research.improvement_id_tombstones WHERE profile_id = $1")
            .bind(erasure_owner.as_str())
            .execute(database.pool())
            .await;
    assert!(
        tombstone_delete.is_err(),
        "a research id tombstone is append-only"
    );

    let skip_submit_owner = profile(&format!("pg-skip-{}", std::process::id()));
    store
        .create(
            skip_submit_owner.clone(),
            manifest("MODEL-2026-11-17-01"),
            "2026-11-17T00:00:00Z".to_owned(),
        )
        .await
        .expect("the skip-submit pre-registration");
    let skip_submit = sqlx::query(
        "UPDATE research.improvement_runs
            SET pipeline_run_id = $2, canonical_digest = $3,
                submitted_at = $4::timestamptz, state = 'decided',
                decision = 'accepted', decision_note = 'skipped submit',
                decided_at = $5::timestamptz
          WHERE profile_id = $1 AND improvement_id = 'MODEL-2026-11-17-01'",
    )
    .bind(skip_submit_owner.as_str())
    .bind(RunId(digest("the run")).to_string())
    .bind(digest("the digest").to_string())
    .bind("2026-11-17T00:05:00Z")
    .bind("2026-11-17T00:10:00Z")
    .execute(database.pool())
    .await;
    assert!(skip_submit.is_err(), "created must move to submitted first");
}

#[tokio::test]
async fn a_research_record_is_archived_and_erased() {
    use quantrule_evidence_service::research::{ResearchArchiveOutcome, ResearchEraseOutcome};

    let store = MemoryImprovementStore::default();
    let owner = profile("retention-research");
    let id = "MODEL-2026-11-17-01";
    let manifest = manifest(id);
    let data_version = manifest.data_version.clone();
    store
        .create(owner.clone(), manifest, "2026-11-17T00:00:00Z".to_owned())
        .await
        .expect("the pre-registration");
    assert_eq!(
        store
            .erase(owner.clone(), id.to_owned())
            .await
            .expect("erase"),
        ResearchEraseOutcome::NotArchived
    );
    let ResearchArchiveOutcome::Archived(summary) = store
        .archive(
            owner.clone(),
            id.to_owned(),
            "2026-11-17T00:00:01Z".to_owned(),
        )
        .await
        .expect("archive")
    else {
        panic!("the record was not archived");
    };
    assert_eq!(summary.archived_at.as_deref(), Some("2026-11-17T00:00:01Z"));
    assert!(
        store
            .list(owner.clone(), 10)
            .await
            .expect("active list")
            .is_empty()
    );
    assert_eq!(
        store
            .list_including_archived(owner.clone(), 10)
            .await
            .expect("history list")
            .len(),
        1
    );
    let ResearchEraseOutcome::Erased(receipt) = store
        .erase(owner.clone(), id.to_owned())
        .await
        .expect("erase")
    else {
        panic!("the archived record was not erased");
    };
    assert_eq!(receipt.improvement_id, id);
    assert_eq!(receipt.data_version, data_version);
    assert!(
        store
            .get(owner, id.to_owned())
            .await
            .expect("get")
            .is_none()
    );
}

#[tokio::test]
async fn a_decided_research_record_refuses_erase() {
    use quantrule_evidence_service::research::{ResearchArchiveOutcome, ResearchEraseOutcome};

    let store = MemoryImprovementStore::default();
    let owner = profile("retention-decided");
    let id = "MODEL-2026-11-17-02";
    store
        .create(
            owner.clone(),
            manifest(id),
            "2026-11-17T00:00:00Z".to_owned(),
        )
        .await
        .expect("the pre-registration");
    store
        .link_run(
            owner.clone(),
            id.to_owned(),
            RunId(Digest::sha256(b"retention-decided-run")),
            "2026-11-17T00:01:00Z".to_owned(),
        )
        .await
        .expect("the run link");
    store
        .decide(
            owner.clone(),
            id.to_owned(),
            ImprovementDecision::Rejected,
            "the premise did not hold".to_owned(),
            "2026-11-17T00:02:00Z".to_owned(),
        )
        .await
        .expect("the decision");
    assert!(matches!(
        store
            .archive(
                owner.clone(),
                id.to_owned(),
                "2026-11-17T00:03:00Z".to_owned()
            )
            .await
            .expect("archive"),
        ResearchArchiveOutcome::Archived(_)
    ));
    assert_eq!(
        store.erase(owner, id.to_owned()).await.expect("erase"),
        ResearchEraseOutcome::Protected
    );
}

#[tokio::test]
async fn filtered_list_finds_an_older_record_behind_more_than_a_thousand_newer_rows() {
    use quantrule_api::{ImprovementPartition, ImprovementRunState};

    let store = MemoryImprovementStore::default();
    let owner = profile("filtered-list");
    let mut old = manifest("STRATEGY-2026-11-01-01");
    old.tier = ImprovementTier::Strategy;
    old.changed = ImprovementTier::Strategy;
    old.frozen = vec![ImprovementTier::Model, ImprovementTier::Portfolio];
    old.partition = ImprovementPartition::StrategyDev;
    old.criteria_id = Some("criteria-1".to_owned());
    old.created_utc = "2026-11-01T00:00:00Z".to_owned();
    old.hypothesis = "the older strategy record".to_owned();
    store
        .create(owner.clone(), old, "2026-11-01T00:00:00Z".to_owned())
        .await
        .expect("the older strategy record");
    store
        .link_run(
            owner.clone(),
            "STRATEGY-2026-11-01-01".to_owned(),
            RunId(Digest::sha256(b"old-strategy-run")),
            "2026-11-01T00:01:00Z".to_owned(),
        )
        .await
        .expect("link old strategy");
    store
        .decide(
            owner.clone(),
            "STRATEGY-2026-11-01-01".to_owned(),
            ImprovementDecision::Rejected,
            "the older strategy was rejected".to_owned(),
            "2026-11-01T00:02:00Z".to_owned(),
        )
        .await
        .expect("decide old strategy");

    for index in 0..1_000_u32 {
        let day = 1 + index / 99;
        let sequence = 1 + index % 99;
        let id = format!("MODEL-2026-12-{day:02}-{sequence:02}");
        let created = format!("2026-12-{day:02}T00:00:00Z");
        let mut newer = manifest(&id);
        newer.created_utc = created.clone();
        newer.hypothesis = format!("newer model record {index}");
        store
            .create(owner.clone(), newer, created)
            .await
            .expect("a newer model record");
    }

    let unfiltered = store.list(owner.clone(), 1_000).await.expect("the list");
    assert_eq!(unfiltered.len(), 1_000);
    assert!(
        unfiltered
            .iter()
            .all(|row| row.tier == ImprovementTier::Model)
    );

    let filtered = store
        .list_filtered(
            owner.clone(),
            Some(ImprovementTier::Strategy),
            Some(ImprovementRunState::Decided),
            false,
            50,
        )
        .await
        .expect("the filtered list");
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].improvement_id, "STRATEGY-2026-11-01-01");
    assert_eq!(filtered[0].state, ImprovementRunState::Decided);

    let by_state = store
        .list_filtered(
            owner.clone(),
            None,
            Some(ImprovementRunState::Decided),
            false,
            50,
        )
        .await
        .expect("the state-filtered list");
    assert_eq!(by_state.len(), 1);
    assert_eq!(by_state[0].improvement_id, "STRATEGY-2026-11-01-01");
}
