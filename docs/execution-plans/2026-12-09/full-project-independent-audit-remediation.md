# Full Project Independent Audit — Remediation Plan

- Date: 2026-12-09 (UTC)
- Approved: 2026-12-09
- Status: Verified
- Workflow: Audit Workflow -> Remediation Plan
- Audit: [`docs/audits/2026-12-09/full-project-independent-audit.md`](../../audits/2026-12-09/full-project-independent-audit.md)
- AI log: [`docs/ai-transparency-log/2026-12-09/full-project-independent-audit.md`](../../ai-transparency-log/2026-12-09/full-project-independent-audit.md)
- Issue: none yet; this plan is the container for the fix issues the Planner
  creates only after human approval
- Claim type: Behaviour Claim
- Baseline: `eebfdece485d324899bc12b8a50f3e8556467c6b`
- Owner: Planner (verification and plan), Engineering and Quant roles (execution),
  Human (approval and acceptance)
- Finding references: the plan uses the audit's short form, so `91` means
  `AUD-2026-12-09-91`; the audit table is the full index.

## 1. Intent

Turn the 30 confirmed findings in the independent audit into reviewable,
verifiable remediation work without changing the product's behaviour outside
the defects themselves. The plan covers 12 Major, 13 Minor, and 5 Info findings.
It does not test a trading hypothesis, tune a model, or claim an edge.

The immediate outcome is a single approved plan with finding-to-issue-to-PR-to-
verification traceability. The commits, branches, fix issues, and PRs are created
only after this plan is approved.

## 2. Current state

The audit was run on clean `main` at the baseline. The workspace gate and the
browser suite pass, but the audit confirms:

- strategy event identities can be dropped or confused (`AUD-118`, `AUD-119`);
- evidence and stage paths still buffer large artifacts (`AUD-93`, `AUD-94`);
- the RabbitMQ client trusts the platform store in addition to the private CA
  (`AUD-97`);
- browser bundle downloads can overwrite same-named artifacts and the printed
  report uses the live image digest (`AUD-101`, `AUD-102`);
- release, current-tag, and CI-gate records can drift or be bypassed (`AUD-91`,
  `AUD-92`, `AUD-110`, `AUD-112`);
- `improvement run-current` targets retired commands and the historical v2 store
  (`AUD-111`);
- the remaining Minor and Info findings are contract, logging, browser-state,
  documentation, and local-hardening defects.

The audit document is the status record. The findings are `Triaged` after this
Planner pass; no fix has been implemented.

## 3. Scope

Included:

- every Critical/Major finding: `AUD-91`, `92`, `93`, `94`, `97`, `101`, `102`,
  `110`, `111`, `112`, `118`, `119`;
- every Minor finding: `AUD-95`, `98`, `99`, `103`–`108`, `113`–`115`, `120`;
- Info findings where the fix is a one-line documentation correction:
  `AUD-96`, `100`, `109`, `116`, `117`;
- the regression guard, tests, docs, changelog entry, and AI transparency update
  for each accepted finding.

Explicit non-goals:

- no model, strategy, execution, portfolio, or analytics tuning;
- no new signal, event, indicator, command, dependency, schema, or deployment
  unless a finding explicitly requires it and the human approves;
- no release, tag, deploy, rollback, or production change;
- no rewriting of a published release note; corrections are dated addenda;
- no fix for a finding that the Planner finds stale without recording why.

## 4. Assumptions and uncertainty

- `AUD-92` can be closed by a dated evidence addendum if the human accepts the
  v1.9.6 rerun as pre-release functional evidence; otherwise a new v1.9.7 full run
  is required.
- `AUD-97` assumes the resolved `tcp-stream`/`rustls-connector` semantics remain
  additive. The fix must be proven with a TLS test, not only a code read.
- `AUD-118` and `AUD-119` change the strategy event surface. They are Quant
  changes even though an audit found them; the Quant Researcher, Quant Developer,
  and Quant Validator are required, and a strategy result change is not a
  refactor.
- `AUD-111` may be retired instead of rewritten; the human decides whether the
  v2 runner is still wanted.
- `AUD-95` and `AUD-100` may be accepted as documented limitations; they are
  Info/Minor and do not block the Major remediation.
- The audit did not run a live RabbitMQ TLS handshake, composed, HA, backup, or
  multi-host tier. Those remain verification gaps for the relevant fixes.

## 5. Decisions for human approval

| ID | Decision | Recommendation |
|---|---|---|
| D1 | `AUD-92`: dated addendum or a new v1.9.7 full run? | Dated addendum that labels the v1.9.6 rerun as pre-release evidence and links the v1.9.7 report |
| D2 | `AUD-111`: retire `run-current` or rewrite it against the v3 research surface? | Retire it and point to the v3 `research` commands |
| D3 | `AUD-119`: add `event_code` to the strategy condition schema, or make the registry triple unique? | Add `event_code`; it preserves the registry's identity rule and avoids renaming events |
| D4 | `AUD-97`: replace the platform verifier with a private-CA-only verifier, or accept the wider trust with compensating controls? | Replace it; the current docs claim private-CA-only |
| D5 | `AUD-95`: pin the target in the image build, or document the platform pin as the target identity? | Pin the server image target and assert the image architecture |
| D6 | `AUD-100`: harden temp-file creation or accept the trusted-host limitation? | Harden with `O_EXCL` and a private per-request directory |
| D7 | `AUD-101`: preserve the relative path in the browser filename or serve a server-side archive? | Preserve the path; it matches the shell and keeps one verified file per artifact |
| D8 | `AUD-112`: base-revision classifier or protected-path force to `full`? | Do both: force `full` now, then move the classifier to the base revision |
| D9 | `AUD-96` and `AUD-117`: correct the docs, or mark the statements historical? | Correct the current docs; keep the historical sign/verify commands documented as historical |

Approval of this plan authorizes the recommended option in each row. A different
choice is a plan change and returns to the human.

## 6. Work breakdown

| Phase | Work | Findings | Roles | Affected paths | Depends on |
|---|---|---|---|---|---|
| 0 | Publish the triage and create the fix-issue tree | All | Planner | audit document, project board | Plan approval |
| 1 | Release and gate integrity | 91, 92, 96, 110, 112, 113, 115, 116, 117 | Architect, Implementation, Test, Release | release index, release note addendum, `current_release.rs`, `releases/tags.rs`, `.github/workflows/ci.yml`, docs | D1, D8 |
| 2 | Strategy event identity | 118, 119 | Quant Researcher, Quant Developer, Quant Validator, Implementation | `quantrule-backtest/build.rs`, strategy schema/parser, registry tests | D3 |
| 3 | Analytics absent volume | 120 | Quant Developer, Test | analytics parser and fixture | None |
| 4 | Large-artifact streaming | 93, 94 | Architect, Implementation, Test | evidence artifacts/routes, stage strategy/portfolio executors, object-store tests | None |
| 5 | Security hardening | 97, 98, 99, 100 | Security Reviewer, Implementation, Test | RabbitMQ adapter, evidence submission, logging, data/backtest temp files | D4, D6 |
| 6 | Browser data integrity and state | 101–109 | Implementation, Test, Code Reviewer | Svelte run/stage/report/watch/operations components, browser tests | D7 |
| 7 | Remaining tooling and docs | 95, 111, 114 | Implementation, Release, Test | improvement runner/docs, backup/restore tools, target-pin build | D2, D5 |
| 8 | Verification and closure | All | Test, Code Reviewer, Quant Validator, Improvement Verifier | gate, browser suite, targeted tests, audit status | All above |

### Phase 0 — Triage and issue tree

- Re-check each finding against the current tree and mark stale or duplicate
  findings in the audit document; none were found stale in this Planner pass.
- Create one container issue and child issues for the phases above after human
  approval. Each child carries its finding IDs, acceptance criteria, and
  verification command.
- Keep the audit document `Published` with findings `Triaged` until the fix PR
  merges; execution moves each finding to `Fixed`, and the Improvement Verifier
  alone moves it to `Verified`.

### Phase 1 — Release and gate integrity

- Correct the living release markers and extend the `current-release` checker to
  `AGENTS.md`, workflows, tutorials, and linked config contracts; add the
  `current release is v...` marker form and negative fixtures.
- Add the v1.9 rows to the renumbering table and make the release checker fail
  when the heading or table is absent.
- Add a dated v1.9.7 evidence addendum, or record the human's chosen alternative.
- Force `full` for changes to the classifier, CI workflow, gate script, or any
  checker source; then compute the plan from the base revision.
- Correct the port-parity, data, tools, manual, and backup-test documentation
  findings.
- No product behavior change.

### Phase 2 — Strategy event identity (Quant)

- Expand every registry `sources` array in `build.rs`, merge roles, and add a
  completeness test that every model-emitted identity has a strategy role.
- Add the unique `event_code` to `Condition::Event`, the strategy schema, parser,
  pack validation, evidence, and browser/shell contract as required; keep a
  compatibility path only if the human approves a migration.
- This changes strategy behavior. The Quant Researcher defines the expected
  identity and migration, the Quant Developer implements it, and the Quant
  Validator reproduces the affected strategy fixtures. Do not call it a refactor.
- Add a collision fixture for codes 43/44/45 and 106–109.

### Phase 3 — Analytics absent volume

- Parse an empty volume as `None`; keep `Some(0.0)` as a measured zero.
- Add a model-bundle fixture with an empty volume and a measured-zero fixture.
- No model output or strategy behavior change.

### Phase 4 — Large-artifact streaming

- Evidence: verify with `ObjectStore::hash`, serve with `get_file` plus a
  verified temporary file or streamed body, and preserve the legacy key fallback.
- Stage: stream upstream model and decision artifacts to private staging files,
  reuse the model staging cleanup guard, and pass paths into the workspace.
- Add a fake store that rejects whole-file `get` and a bounded-memory/large-file
  test for run finalisation, run fetch, stage fetch, stage strategy, and stage
  portfolio.
- No result change.

### Phase 5 — Security hardening

- RabbitMQ: build a private-CA-only verifier or the approved alternative, add a
  TLS rejection test, and update the security/TLS contracts.
- Queue: make the queue-less submission behavior match the documented outbox
  contract, or correct the docs to fail-fast; add a test for the chosen behavior.
- Logging: apply redaction to text mode or document the exception and restrict
  it; add a sentinel test.
- Temp files: use `O_EXCL` and a private per-request directory, or record the
  trusted-host acceptance.

### Phase 6 — Browser data integrity and state

- Preserve the relative path in browser downloads and add the two-provenance
  fixture test.
- Pass the run's recorded `provenance.image_digest` to the report.
- Apply the signal default in the shell; fix the watch timeout, report-cache,
  rerun, completion, and operations-scope state defects.
- Remove the client-clock timestamp or align the client determinism rule with the
  UI.

### Phase 7 — Remaining tooling and docs

- Retire or rewrite `improvement run-current` per D2; remove the historical
  store default from current guidance.
- Harden backup/restore cleanup and forced object replacement.
- Pin the target in the server image build and assert the image architecture.
- Update the tools index to describe signing as historical.

### Phase 8 — Verification and closure

- Run the full Rust gate, the browser suite, the governance checker set, and the
  targeted tests named in the verification table.
- Run the Quant Validator's reproduction for the strategy identity change and
  record the result.
- Run the Improvement Verifier's independent closure check on every finding.
- Do not create a release tag or deploy.

## 7. Acceptance criteria

- Every Critical and Major finding is `Verified`, or the human records a dated
  `Won't fix` with residual-risk acceptance.
- Every fix has a regression test that fails before the fix and passes after it,
  or a written reason why a fail-before test is impossible.
- The strategy identity change has a Quant Validator record and a before/after
  strategy fixture; it is not described as a refactor.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D
  warnings`, `cargo test --workspace --no-fail-fast`, and `cargo doc --workspace
  --no-deps` pass.
- The browser type check, unit tests, build, Chromium E2E, and Firefox E2E pass.
- `qr-governance check --all` passes, including `current-release`, `releases`,
  `command-surface`, `links`, and `audit-backlog`.
- No public command, API route, response schema, or model output changes except
  the approved strategy event-identity schema and the release-evidence addendum.
- The release note and audit document links resolve; the changelog has one
  grouped entry under `[Unreleased]` for the remediation, or a written reason no
  entry is needed.
- No unrelated change is in any fix PR.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V01 | Phase 0 | Audit is Published and every finding is Triaged/Planned with links | `qr-governance check --checker audit-backlog`; audit table | pass; no Open Critical/Major | audit Published; 30 findings Triaged | Pass | Planner | 2026-12-09 | This plan |
| V02 | Phase 1 / 91 | No stale living release marker; checker catches a stale fixture | `qr-governance check --checker current-release`; negative fixture | pass; stale fixture fails | check passed; AGENTS/nested-config negative tests pass | Pass | Test | 2026-12-09 | AGENTS/workflows/tutorials/config scope added |
| V03 | Phase 1 / 92 | Release note evidence matches the release under test or is explicitly labeled | link check; release-audit checker | one same-tag report or dated addendum | dated addendum links the v1.9.7 report and names five UNVERIFIED rows | Pass | Release | 2026-12-09 | D1 |
| V04 | Phase 1 / 110 | Renumbering table and current-tag map agree; missing table fails | `qr-governance check --checker releases`; fixture | pass; missing table fails | check passed; missing-table, missing-tag, and extra-tag fixtures fail as expected | Pass | Test | 2026-12-10 | Closure pass added both drift directions |
| V05 | Phase 1 / 112 | A PR changing the classifier and engine is forced to full | CI test / plan fixture | `full`; Rust job required | PR #1595 `plan_and_check` printed `gate scope: full`; the Rust and web jobs ran | Pass | Release | 2026-12-10 | D8; verified on GitHub CI |
| V06 | Phase 1 / 96,113,115,116,117 | Current docs name current commands and paths | `rg`; checker; `make -n` | no stale marker | `rg` found no stale current markers; link and governance checks passed | Pass | Test | 2026-12-09 | Docs-only |
| V07 | Phase 2 / 118 | Every model-emitted event identity has a strategy role | registry/build test | 150 events complete; source 7 resolves | 150 active events and 166 source keys generated; FAMILIES parity test passes; source 7 resolves | Pass | Quant Validator (AI pass) | 2026-12-09 | Sequential AI pass, not independent human review |
| V08 | Phase 2 / 119 | A condition matches exactly one event code | collision fixture | only the named code matches | codes 43/44/45 and 106–109 collision tests pass; ambiguous triple, code mismatch, and duplicate spelling rejected | Pass | Quant Validator (AI pass) | 2026-12-09 | D3; SR6 configs pin code 28; signal golden digest regenerated |
| V09 | Phase 3 / 120 | Empty volume parses as None; zero stays zero | analytics fixture | evaluation completes; null reason if needed | parser returns None for empty and Some(0.0) for zero; two minimal bundles load and `analytics evaluate` completes | Pass | Test | 2026-12-09 | No model change |
| V10 | Phase 4 / 93 | Run finalisation/download do not hold whole artifacts | fake store rejects `get`; large-file test | bounded memory; hash verified | run and stage downloads pass with a `get`-rejecting store; `hash`/`get_file` verify; streamed body | Pass | Test | 2026-12-10 | Closure pass added the stage download test |
| V11 | Phase 4 / 94 | Stage strategy/portfolio stream upstream artifacts | fake store + large fixture | no whole-file `get`; bounded memory | strategy and portfolio stages pass with a `get`-rejecting store; upstream files stream to private staging | Pass | Test | 2026-12-09 | Stage |
| V12 | Phase 5 / 97 | Broker trusts only the private CA | TLS rejection/acceptance test | unrelated root rejected; private CA accepted | private CA handshake accepted; unrelated CA rejected as a certificate error; platform verifier absent from `cargo tree` | Pass | Security (AI pass) | 2026-12-09 | D4; no live broker |
| V13 | Phase 5 / 98 | Queue-less submission matches one documented behavior | unit test + docs | row/outbox or fail-fast, consistently | queue-less submission returns `202`, commits the run row and one pending outbox intent; the contract and manuals no longer list `queue.unavailable` for `run submit`, and the stage path documents its post-commit 503 | Pass | Test | 2026-12-10 | Closure pass reconciled the docs/contract after the verifier rejection |
| V14 | Phase 5 / 99 | Text and JSON logs redact the sentinel | logging test | `<redacted>` in both, or documented exception | text and JSON both redact URL userinfo, bearer, and password sentinels | Pass | Security (AI pass) | 2026-12-09 | Defense in depth |
| V15 | Phase 5 / 100 | Temp files cannot be redirected by a pre-created symlink | symlink fixture | `O_EXCL`/private dir refuses; or accepted risk recorded | upload and workspace paths use a 0700 `O_EXCL` directory; a pre-created symlink is refused | Pass | Security (AI pass) | 2026-12-09 | D6 |
| V16 | Phase 6 / 101 | Bundle download saves every nested artifact distinctly | browser E2E | two `provenance.json` files saved; manifest matches | E2E clicks Download all over two same-basename nested artifacts; `execution__provenance.json` and `portfolio__provenance.json` are saved distinctly; the manifest `saved_as` set matches | Pass | Test | 2026-12-10 | D7; closure pass now reads the manifest |
| V17 | Phase 6 / 102 | Printed report uses the run's recorded image digest | browser E2E | run digest, not live health | run-detail E2E shows the provenance `IMAGE`, not the live `DIGEST` | Pass | Test | 2026-12-09 |  |
| V18 | Phase 6 / 103 | Shell and browser signal lists agree at the default limit | parity test | same list at 50 | shell reads the generated contract default and sends `limit=50` without the option; the browser sends 50; both tests pass | Pass | Test | 2026-12-10 | Closure pass removed the shell literal |
| V19 | Phase 6 / 104–108 | Watch, report cache, rerun, completion, and operations scope behave as specified | browser/shell E2E | each regression test passes | watch timeout/Refresh/Resume, report retry, old-run rerun, completion, and operations-scope E2E pass | Pass | Test | 2026-12-09 | Five minor findings |
| V20 | Phase 6 / 109 | Client DOM is deterministic or the rule is corrected | browser test | fixed clock; no client timestamp | client timestamp and its visual mask removed; the runs narrow baseline regenerated; visual E2E passes | Pass | Test | 2026-12-09 | Info |
| V21 | Phase 7 / 111 | `run-current` executes the current surface or is retired | command test | no retired command; no historical store default | `run-current` dispatch and module removed; with a manifest argument the command is unknown and exits 2; docs point to v3 `research create`/`research submit` | Pass | Test | 2026-12-10 | D2; closure pass made the guard fail on the pre-retirement tree |
| V22 | Phase 7 / 114 | Backup/restore cleanup failures are visible | shell fixture | nonzero on restart/delete failure | restart failure now sets a nonzero exit; a forced restore clears and verifies the bucket before dropping tables and dies if it cannot | Pass | Test | 2026-12-09 | Shell syntax checked; composed backup test not run |
| V23 | Phase 7 / 95 | Server image target is pinned and asserted | build/image check | `x86_64-unknown-linux-gnu` or documented platform pin | release-binaries builds with `--target x86_64-unknown-linux-gnu`, asserts `readelf` X86-64, and the release workflow re-asserts every binary | Pass | Release | 2026-12-09 | CI change; not executed locally |
| V24 | Phase 8 | Full workspace gate passes | `tools/gate.sh` | exit 0 | All seven phases stacked: gate passed: full; 4,046 passed, 0 failed, 53 ignored; governance check ok | Pass | Test | 2026-12-09 | Stacked Phase 1–7 tree |
| V25 | Phase 8 | Browser suite passes | `cd apps/web && bun run check && bun test && bun run build && bun run e2e` | pass | check 0/0; 303 unit pass; build pass; Chromium 171 passed, 1 skipped; Firefox 155 passed, 17 visual skipped | Pass | Test | 2026-12-09 | Stacked tree; Firefox visual baselines are Chromium-only by design |
| V26 | Phase 8 | Findings are independently closed | Improvement Verifier record | every Major Verified or human accepted | Independent verifier confirmed all 30 findings on `b4de3c9a` (29 on `fb60db75` plus AUD-98 after the closure) | Pass | Improvement Verifier | 2026-12-10 | Independent AI pass, not human acceptance; residual risks recorded |

The first independent verifier pass confirmed 29 findings and rejected
`AUD-2026-12-09-98` because the contract and manuals still named a fail-fast run
submission. A closure pass reconciled that cluster and strengthened the
`AUD-2026-12-09-101`, `-103`, `-110`, and `-111` guards. The closure merged as
PR #1602 at `b4de3c9a`. A second independent verifier pass confirmed all 30
findings on that commit; V26 is `Pass`. No finding was moved to `Verified` by
the implementing agent.

The Phase 0 and V01 rows record the plan-time baseline, when the findings were
`Triaged`. The live status is the `Verified` line above and the audit's
`Verified` table.

## 9. Risks and recovery

- **Strategy behavior change:** `AUD-118` and `AUD-119` alter which events a
  strategy can name and how a condition matches. A before/after fixture and the
  Quant Validator are mandatory. If the change invalidates a baseline, record it
  in `docs/improvement/INVALIDATIONS.md` and do not silently re-baseline.
- **TLS trust change:** a private-CA-only verifier can break the broker if the
  CA bundle or SAN is wrong. Test both the private CA and a rejected unrelated
  root before deploying.
- **Streaming refactor:** a partial file or missing hash check must not become a
  published artifact. Use a private staging file and verify before publish.
- **Release-record change:** do not rewrite a released note. Use a dated addendum
  or a new run record.
- **CI classifier change:** a protected-path force to `full` can slow PRs; it is
  safer than a skipped required job.
- **Scope:** 30 findings across several PRs can drift. One phase per branch and
  one finding-to-PR map; stop if a fix needs an unapproved dependency, schema,
  or behavior change.
- **Rollback:** code fixes are ordinary image rollbacks; no migration is planned.
  A release note/audit addendum is append-only.

## 10. Stop conditions

Stop and request human direction when:

- a fix requires a new dependency, schema, command, or model/strategy contract
  not listed here;
- the `AUD-92`, `AUD-111`, `AUD-119`, `AUD-97`, `AUD-95`, or `AUD-100` decision
  differs from the recommendation;
- a fix changes a strategy result without a Quant Validator record;
- a regression test cannot be made to fail before the fix;
- a live Composable/HA/TLS check cannot be performed and the finding is being
  claimed verified;
- a branch, commit, push, PR, merge, release, or deploy is requested without the
  separate Git authorization required by `AGENTS.md` section 9.

## 11. Traceability

The audit document maps each finding to this plan. After approval, the Planner
creates one container issue and child issues for the phases; each child names its
finding IDs and this plan. The PR that fixes a finding links the finding, the
child issue, and the verification row. `Fixed` follows merge; only the
Improvement Verifier moves a finding to `Verified`.

## 12. Related documents

- [Audit document](../../audits/2026-12-09/full-project-independent-audit.md)
- [Audit Workflow](../../workflows/audit-workflow.md)
- [Execution Plan Workflow](../../workflows/execution-plan.md)
- [Change Scope](../../workflows/change-scope.md)
- [Release & Operations](../../workflows/release-operations.md)
- [Model Change](../../workflows/model-change.md)
- [Run Contract](../../workflows/run-contract.md)
- [`AGENTS.md`](../../../AGENTS.md) sections 4, 9, 11, and 13
