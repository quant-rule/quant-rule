# AUD-2026-12-29-03 — Model Identity Date Decision

- Status: In Review
- Date: 2026-12-29 (UTC)
- Baseline: `b718e746906a19c2cf419c84f97ae1ba147a88da` (`main`)
- Worktree / branch: `../quant-rule--audit-model-identity-2026-12-29` / `fix/audit-model-identity-2026-12-29`
- Claim type: Behaviour Claim
- Audit: [`whole-project-audit.md`](../../audits/2026-12-29/whole-project-audit.md) finding `AUD-2026-12-29-03`
- Prior remediation: [`whole-project-audit-remediation.md`](whole-project-audit-remediation.md)
- AI log: [`audit-model-identity-date-decision.md`](../../ai-transparency-log/2026-12-29/audit-model-identity-date-decision.md)
- Approval: human instruction `APROVE PROCEED` on 2026-12-29, following the decision request on `AUD-2026-12-29-03`.

## 1. Intent

Close `AUD-2026-12-29-03` by making the model-edition, registry-version, and
claim-date policy explicit and enforceable. The change records the human-owned
approval for the existing future-dated model editions and registry versions,
amends the identity contract, and adds a governance checker that rejects
undeclared future-dated editions, registry versions, or claim dates and
duplicate same-line same-day freezes.

## 2. Current state

- `model:price-core@2027-01-02` and registry `2027-01-01.1` are current while
  the UTC date is 2026-12-29.
- Dated model contracts exist for 2026-12-29, 2026-12-30, 2026-12-31,
  2027-01-01, and 2027-01-02; only 2026-12-29 records an explicit human
  one-freeze-per-day exception.
- Validation claims `CLM-0451`..`CLM-0464` name future-dated model editions and
  registry versions; claim history dates are no later than 2026-12-29.
- Existing governance checkers validate the model golden lock and registry
  consistency but do not reject future-dated editions, registry versions, or
  claim dates, and do not check duplicate same-line same-day freezes.

## 3. Scope

Included:
- `docs/registry/model-freeze-exceptions.json`: declared human-approved
  exceptions for the existing future-dated model editions and registry
  versions.
- `docs/governance/2026-12-29/future-dated-model-freeze-approval.md`: dated
  human approval record.
- `docs/architecture/identity-and-naming.md` and `docs/registry/README.md`:
  policy and enforcement updates.
- `crates/quantrule-governance/src/checks/model_dates.rs` plus checker registry
  and unit tests.
- Changelog, audit finding status (`Open` -> `Fixed`), and AI transparency log.

Excluded:
- No model formula, indicator, event, claim, baseline, or engine behavior
  changes.
- No new model edition, registry version, migration, or historical record
  rewrite.
- No release, tag, deployment, or new workflow.

## 4. Assumptions and uncertainty

- Re-freezing a new edition on 2026-12-29 is barred by the immutable existing
  `model:price-core@2026-12-29` edition and the one-freeze-per-line-per-UTC-day
  rule; all intermediate dates through 2027-01-02 are already occupied by
  immutable editions. The approved path is therefore the audit's Option B:
  record the dated human approval for the declared future-dated exceptions and
  make any further future-dated freeze fail until explicitly recorded.
- The checker uses the UTC calendar date at run time; unit tests call the
  internal checker with an explicit date so they do not depend on the clock.
- Exception entries are the only allowlist; an unlisted future-dated model
  edition, registry version, or future claim date fails closed.

## 5. Decisions

| ID | Decision | Alternatives | Approval |
|---|---|---|---|
| D1 | Use Option B: declared, dated future-dated freeze exceptions plus fail-closed checker | Option A re-freeze on 2026-12-29 or policy-only waiver | Human instruction `APROVE PROCEED` 2026-12-29 |
| D2 | Add a dedicated `model-dates` checker; do not change model behavior | Extend model-identity checker only | Approved execution scope |
| D3 | Keep existing model/registry/claim bytes unchanged; list them in exception file | Rewrite identities/claims or advance dates | Human-approved preservation of historical records |

## 6. Acceptance criteria

- `docs/registry/model-freeze-exceptions.json` lists every existing future-dated
  model edition and registry version with a valid `approved_on` date and the
  dated governance decision link.
- `model-dates` fails on an undeclared future-dated model edition, undeclared
  future registry version, future-dated claim history, future-dated claim
  model/source reference not covered by an exception, duplicate same-line
  same-day freeze declaration, or future approval date; it passes on the current
  tree.
- `identity-and-naming.md` states the exception policy and checker; registry
  README lists the exception file.
- Audit finding `AUD-2026-12-29-03` moves to `Fixed`; changelog and AI log
  updated.
- `cargo fmt --all -- --check`, clippy `-D warnings`, targeted governance tests,
  governance `check --all`, and the full `tools/gate.sh` pass.

## 7. Work breakdown

| Phase | Work | Role | Paths |
|---|---|---|---|
| WP-01 | Approval record and exception registry | Planner/Implementer | `docs/governance/2026-12-29/future-dated-model-freeze-approval.md`, `docs/registry/model-freeze-exceptions.json` |
| WP-02 | Identity contract and registry docs | Implementer | `docs/architecture/identity-and-naming.md`, `docs/registry/README.md` |
| WP-03 | `model-dates` checker and unit tests | Implementer + Test Engineer | `crates/quantrule-governance/src/checks/model_dates.rs`, `checks/mod.rs` |
| WP-04 | Records and verification | Implementer + Reviewer (sequential AI) | `CHANGELOG.md`, audit finding status, AI log, plan table |

## 8. Verification

Commands:
- `cargo test -p quantrule-governance --lib checks::model_dates`
- `cargo run --quiet -p quantrule-governance -- check --checker model-dates`
- `cargo run --quiet -p quantrule-governance -- check --all`
- `cargo clippy -p quantrule-governance --all-targets -- -D warnings`
- `cargo fmt --all -- --check`
- `tools/gate.sh` with a worktree-local target directory

Limitations: no live-stack or runtime tiers are involved; the checker proves
the declared-date policy and current tree, not human intent beyond the recorded
instruction.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | WP-01 exception registry and approval | All existing future-dated editions/registry versions declared; approval date valid | Inspect JSON/governance doc; checker clean | Declarations match current tree | Five model editions (2026-12-29..2027-01-02) and four registry versions (2026-12-29.2..2027-01-01.1) declared; decision path exists; checker clean | Pass | OpenCode sequential (AI) | 2026-12-29 | Historical 2026-12-29 edition records its earlier exception |
| V02 | WP-02 identity contract and docs | Policy and checker documented; registry README lists file | `rg`/doc review; governance check | Docs agree | `identity-and-naming.md` rules/enforcement and `docs/registry/README.md` updated; `governance check ok` | Pass | OpenCode sequential (AI) | 2026-12-29 | No model behavior or claim change |
| V03 | WP-03 checker negative cases | Undeclared future edition/registry/claim, duplicate freeze, future approval all fail; current tree passes | `cargo test -p quantrule-governance --lib checks::model_dates` | All unit tests pass | 5 model_dates tests passed (clean, future edition, future registry, future claims, duplicate/future approval) | Pass | OpenCode sequential (AI) | 2026-12-29 | Also full governance lib 522 tests after checker-count update |
| V04 | WP-03 checker integration | New checker registered and current tree accepted | `check --checker model-dates`; `check --all`; clippy; fmt | All pass | `check --checker model-dates` and `check --all` returned `governance check ok`; clippy `-D warnings` and `fmt --check` passed; checker registry test updated to 48 | Pass | OpenCode sequential (AI) | 2026-12-29 | New checker registered as `model-dates` |
| V05 | WP-04 records | Audit finding Fixed; changelog and AI log updated | Diff review; `git diff --check` | Records complete | Audit result now 40 Fixed/0 Open; AUD-03 detail Fixed with remediation note; changelog and AI log updated | Pass | OpenCode sequential (AI) | 2026-12-29 | Historical audit evidence lines preserved |
| V06 | Integration gate | Full gate green on worktree | `tools/gate.sh` | `gate passed: full` | `gate passed: full with CARGO_TARGET_DIR=/home/zantgo/Proyectos/quant-rule--audit-model-identity-2026-12-29/target/gate`; exit 0; governance lib 522 passed, Svelte 0/0, Bun 387 pass, Vite build, tooling checks ok | Pass | OpenCode sequential (AI) | 2026-12-29 | First run failed only checker registry count (47 -> 48), corrected |

## 10. Risks and recovery

- A wrong exemption can let undeclared future dates through; mitigation:
  strict schema/type validation, duplicate detection, explicit approval date
  check, and negative tests.
- Time-dependent checker could surprise future maintainers after exceptions
  age out; listed exceptions remain valid and no new future date passes.
- Recovery: change is limited to governance/docs; revert is safe and no model
  data or engine output changes.

## 11. Stop conditions

- A model behavior, claim, baseline, or identity change becomes necessary.
- A new dependency is required.
- The human approval or exception scope is unclear beyond the recorded
  instruction.
- The full gate fails on an unrelated path and cannot be attributed safely.
