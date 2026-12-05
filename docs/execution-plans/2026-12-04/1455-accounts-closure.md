# Execution Plan — Accounts Closure

- Date: 2026-12-04 (UTC)
- Status: Verified (2026-12-05)
- Owner: Human
- Claim type: `Behaviour Claim`
- Workflow: Audit Workflow → Execution Plan → Security Review → Release
- Issue: [#1455](https://github.com/quant-rule/quant-rule/issues/1455)
- AI transparency log: `docs/ai-transparency-log/2026-12-04/1455-accounts-closure.md`

## 1. Intent

Close the remaining gaps found when the #1438 master verification table was
checked against the merged tree: durable research-decision email, per-submitting
profile run email, the missing mutation and preservation coverage, stale
single-principal docs, and the v1.9.0 release record. The account model and the
canonical run digest are unchanged.

## 2. Scope

Included:

- a `research.outbox` written in the decision transaction, with a publisher;
- fan-out of `run.finalized` to every submitting profile;
- mutation, legacy-preservation, full route-matrix, HTTPS-cookie, duplicate-email,
  and redirect coverage;
- stale-doc reconciliation;
- v1.9.0 version, changelog, release note, and release checks.

Excluded: teams, sharing, tenancy, passwords, account deletion, and email change.
The tag and independent security acceptance remain human gates.

## 3. Decisions

- `research.decided` uses its own durable outbox; the direct publish is removed.
- A terminal run's event stays one row; the gateway resolves the submission
  profiles and dedupes per user in the email log.
- The mutation test uses a test-only store that bypasses `get_owned`; no
  production switch is added.
- The release note is prepared; the tag is created only after merge and human
  authorization.

## 4. Work breakdown

1. Research outbox, migration 32, publisher, and tests.
2. `RunStore::submitters`, internal route, gateway fan-out.
3. Mutation, legacy-preservation, route-matrix, HTTPS, and duplicate tests.
4. Stale-doc and release-record updates.
5. Full gate, composed tier, accounts smoke, browser e2e.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| C-01 | Research outbox | Decision writes one intent and publisher sends once | evidence unit test | one row, one message | memory atomic path; Postgres insert in the same transaction by inspection | Pass | Test | — | — |
| C-02 | Run fan-out | Every submitter is resolved | memory run test + live pair | two profiles | four live emails for two users and two runs | Pass | Test | — | — |
| C-03 | Mutation test | Bypass makes another user's profile pass | gateway unit test | normal refuses; bypass passes | ownership mutation test passed | Pass | Code Review | — | — |
| C-04 | Legacy preservation | Claim keeps id, name, and created_at | gateway test | identity unchanged | legacy identity test passed | Pass | Data Steward | — | — |
| C-05 | Route matrix | Every proxied family refuses another user | accounts test + mutation | representative paths 404 | 37 path families refused; central check mutation | Pass | Security | — | — |
| C-06 | HTTPS cookie | `Secure` on an HTTPS public URL | accounts test | Secure present | HTTPS cookie test passed | Pass | Security | — | — |
| C-07 | Durable dedupe | Failed send retried; sent row not re-claimed | gateway store test | one email | distinct ids; two failures; one sent row | Pass | Test | — | — |
| C-08 | Docs | No stale single-principal claim | `rg` review | none | contract regenerated; stale claims removed | Pass | Human | — | — |
| C-09 | Release | Version, changelog, release note | `cargo run -p quantrule-governance -- check --all` | prepared, tag pending | v1.9.0 note and changelog prepared; governance ok | Pass | Release | — | — |
| C-10 | Full gate | gate passes | `tools/gate.sh` | pass | full gate passed, exit 0 | Pass | Release | — | — |
| C-11 | Composed tier | tier passes | `tools/test_tiers.sh composed` | pass | queue isolation, 15 Postgres targets, v4/v5 parity | Pass | Release | — | — |
| C-13 | Independent security review | No Critical finding; findings fixed or accepted | read-only review | no Critical | D1-D5 fixed; D6 residual | Pass | Security | 2026-12-04 | independent subagent; residual acceptance human |
| C-12 | Accounts smoke | all checks pass | `make accounts-smoke` | 17/17 | 17/17 | Pass | Test | — | — |

## Risks and recovery

- The research outbox is additive; a rollback keeps the table and stops sending.
- A fan-out is at-least-once; the email log is the dedupe boundary.
- The release note is prepared; a missing tag does not publish an image.

## Stop conditions

Stop on a cross-user read, a duplicate email per user, a changed canonical
digest, a failed migration, a Critical security finding, or an unapproved tag.
