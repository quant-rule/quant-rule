# Audit Follow-Up Remediation — 2026-12-30

- Date: 2026-12-30 (UTC)
- Status: In Review
- Audit: [`audit-follow-up.md`](../../audits/2026-12-30/audit-follow-up.md)
- AI transparency log: [`audit-follow-up-remediation.md`](../../ai-transparency-log/2026-12-30/audit-follow-up-remediation.md)
- Claim type: Behaviour Claim
- Baseline: `main` at `0202aa99`, reconciled with merged PR #1861 (`4fc7883d`)
- Worktree/branch: `quant-rule--fresh-audit-2026-12-30` / `docs/fresh-audit-2026-12-30`
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md), [Execution Plan](../../workflows/execution-plan.md)

## Intent

Close the net-new findings `AUD-2026-12-30-51`..`79` from the independent
2026-12-30 fresh audit after reconciling with the already-merged audit
remediation PR #1861. Preserve every merged fix and avoid duplicate finding
IDs; model-behavior findings `58`..`60` remain routed to a separate Quant
change and new model edition.

## Current state

The branch originally started from `0202aa99`; PR #1861 merged overlapping
audit fixes from another fresh pass at `4fc7883d`. The branch merged
`origin/main` without rewriting the pushed branch, kept all merged audit/plan
records, and retains only net-new fixes and records in the supplementary audit,
plan, and AI log.

## Scope

Included: `51`–`57`, `61`–`79` program, security, client, contract, deployment,
and documentation fixes with regression guards where testable.

Excluded: model output behavior changes `58` (`profile_va_reentry`),
`59` (`vwap_cross`), and `60` (Ichimoku/Bollinger primary/reference), which
require a separate Quant/model-edition change and golden/registry update.
Finding `78` documents the existing suppression rule without changing model
output.

## Assumptions and uncertainty

- PR #1861 already closed overlapping findings; this branch does not overwrite
  its published audit, plan, or AI log records.
- Optional composed, multi-host, HA/DR lab, and browser e2e tiers are not
  executed in this pass; the full workspace gate and web unit/type/build checks
  are the verification boundary.
- Human authorization covers push and PR creation; merge/cleanup remain gated.

## Decisions

- `AUD-51`: render `QR_ALLOWED_HOSTS` from descriptor ingress DNS and update
  render fixtures/test.
- `AUD-57`: keep `MODEL-2026-12-25-01` as historical superseded edition; no
  current-edition baseline is accepted.
- `AUD-58..60`: do not change model behavior in this program branch; retain as
  `Triaged` and route to Quant/model-edition change.
- `AUD-69`: delegate shell local writes to the shared atomic writer; keep
  previous Unix target until rename succeeds; replace symlinks rather than
  following them.
- `AUD-70`: add `model_artifacts` variant/fields to the client contract and
  regenerate both clients.
- `AUD-73`: derive all parser family usage from `help::family_usage`.
- `AUD-75`: use the shared three-attempt download retry schedule.
- `AUD-77`: align retention docs/API to existing erasable draft/marking/reviewed
  behavior (option A); human may choose to protect reviewed runs separately.
- `AUD-78`: document existing profile-family cross-code suppression rule
  (option B), naming code 30 precedence, with no behavior change.

## Acceptance criteria

- The reconciled tree contains the merged main changes plus only net-new
  follow-up remediation.
- `AUD-51` render test/fixtures expose `QR_ALLOWED_HOSTS: "quantrule.dev"`.
- Shell tests cover availability/note rendering, three-attempt download retry,
  generated family usage, and symlink-safe atomic replacement.
- Web tests cover config-upload default names and chart marker roles.
- Client contract/generated artifacts are consistent.
- `qr-governance check --all`, `contract check`, formatting, and the full gate
  pass.
- Model event defects `58`..`60` remain recorded and unmodified.

## Work breakdown

| Phase | Work | Paths | Roles |
|---|---|---|---|
| F1 | Merge main and preserve merged records | audit/plan/AI paths | Implementer |
| F2 | v3 ingress allowlist and fixtures (`AUD-51`) | deploy renderer/fixtures | Implementation, Test |
| F3 | Shell transport/analysis/atomic/parser fixes (`AUD-68,69,73,75`) | shell client/output/parser/artifact paths | Implementation, Test |
| F4 | Web config-upload, chart roles, client contract (`AUD-70,72,76`) | contracts, generated contract, web types/components/tests | Implementation, Test |
| F5 | Documentation/retention/model-contract clarifications (`AUD-52..57,61..67,71,74,77..79`) | `config/README.md`, `docs/**` | Implementation |
| F6 | Verification, audit/plan/AI updates | workspace gate, governance, audit/plan/log | Implementer, Reviewer |
| F7 | Push and PR | branch/PR | Implementer (human-authorized) |
| F8 | Merge and cleanup | PR/worktree/branches | Human acceptance, Implementer after merge |

## Verification

- `cargo fmt --all -- --check`
- `cargo run --quiet -p quantrule-governance -- check --all`
- `cargo run --quiet -p quantrule-governance -- contract check --root .`
- `cargo test -p quantrule-deploy --quiet`
- `cargo test -p quantrule-shell --quiet`
- `cd apps/web && bun run check && bun test && bun run build`
- `tools/gate.sh`

Limitations: database/testcontainers tests reported ignored by default; no
composed/multi-host/HA/DR lab or browser e2e run.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| F1.1 | Merge reconciliation | Main and branch changes coexist; merged audit/plan/AI records preserved | `git merge origin/main`; `git diff origin/main --stat` | Only net-new follow-up changes differ | Merge commit `d12403e7`; merged main records preserved; diff vs main contains only follow-up fixes/records | Pending | — | — | — |
| F2.1 | `AUD-51` v3 host | Gateway env allows ingress DNS | `cargo test -p quantrule-deploy` | Render tests pass; fixture has `QR_ALLOWED_HOSTS` | Full gate passed; `the_gateway_allows_the_ingress_dns_host` and updated render fixtures present | Pending | — | — | — |
| F3.1 | `AUD-68,69,73,75` shell | Availability/note, atomic symlink-safe writes, generated family usage, three download attempts | `cargo test -p quantrule-shell` | All shell tests pass incl. new guards | Full gate shell suites passed; new unavailable-analysis, symlink-replacement, family-usage, and three-attempt tests present | Pending | — | — | — |
| F4.1 | `AUD-70,72,76` client/web | Four StageInput variants; upload default matches shell; markers grouped | `bun run check && bun test && bun run build` | 0 errors; tests pass; build succeeds | `svelte-check` 0 errors/0 warnings; `bun test` 394 pass/0 fail; `vite build` succeeded | Pending | — | — | E2E not run |
| F5.1 | `AUD-52..57,61..67,71,74,77..79` docs | Current docs/contract assertions match code; model defects `58..60` routed | `qr-governance check --all`; targeted review | Governance passes; no stale contradictions | `governance check ok`; docs updated; model defects `58..60` remain `Triaged` and unmodified | Pending | — | — | — |
| F6.1 | Contract/generated artifacts | Generated contract/hash/docs match client surface | `contract check`; `contract generate` idempotence | `contract ok` | `contract ok: 111 commands, 161 views, 51 errors`; generated artifacts regenerated after merge | Pending | — | — | — |
| F6.2 | Full gate | Format, clippy, tests, rustdoc, governance, web, tooling pass | `tools/gate.sh` | `gate passed: full` | `gate passed: full with CARGO_TARGET_DIR=/home/zantgo/Proyectos/quant-rule--fresh-audit-2026-12-30/target/gate`; web 394 pass; database-lab tests reported ignored | Pending | — | — | Composed/multi-host/HA lab and browser e2e not run |
| F7.1 | Push/PR | Branch pushed and PR opened | `git push`; `gh pr create` | PR URL recorded | Branch updated and pushed; PR created from `docs/fresh-audit-2026-12-30` | Pending | — | — | URL in PR record |
| F8.1 | Merge/cleanup | Human accepts; PR merges; worktree/branches cleaned | `qr-governance worktree check`; git/worktree cleanup | Clean after merge | Not run; requires human acceptance and merge authorization | Pending | — | — | Not claimed complete |

## Risks and recovery

- Model behavior findings `58..60` are not fixed; leaving them `Triaged` avoids
  changing outputs on a program branch. They need a new frozen model edition
  and Quant Validator record.
- Merging main into the published task branch avoids force-pushing; PR diff
  shows only net-new changes. No schema migration or release tag is included.
- `AUD-77` retains existing erasable `reviewed` behavior; if the human chooses
  to protect reviewed runs, that is a separate behavior change with tests.
- Reverting the follow-up commit is safe; no data or schema changes.

## Stop conditions

- A model behavior change is needed to satisfy an included finding.
- A new dependency, schema migration, or unsafe code is required.
- A test must be weakened to pass.
- Human authorization is required for merge, release, or cleanup.
