# Whole-Project Audit Remediation — 2026-12-30

- Date: 2026-12-30 (UTC)
- Status: In Review
- Audit: [`docs/audits/2026-12-30/whole-project-audit.md`](../../audits/2026-12-30/whole-project-audit.md)
- Approval: Human instruction `APROVE PROCEED` on 2026-12-30
- Worktree/branch: `quant-rule--fresh-audit-2026-12-30` / `docs/fresh-audit-2026-12-30`
- Claim type: Behaviour Claim
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md), [Execution Plan](../../workflows/execution-plan.md)

## Intent

Remediate the verified program, documentation, client, deployment, and governance
defects recorded in the 2026-12-30 whole-project audit, without mixing in model
behavior changes that require a separate Quant change and model edition.

## Current state

The audit recorded 35 findings: 1 Critical, 12 Major, 22 Minor, on `main` at
`0202aa99`. The audit document is the evidence/status record; this plan is the
ordered remediation and reviewer checklist. No commit, push, PR, merge, or board
transition is authorized by this plan.

## Scope

Included: all documentation, governance-checker, deployment-render, client,
shell, and contract fixes in the audit findings listed below.

Excluded and routed to a separate Quant change (not mixed into this program
plan because they alter model event output and require a new model edition and
Quant roles): `AUD-2026-12-30-09` (`profile_va_reentry` gap-through),
`AUD-2026-12-30-10` (`vwap_cross` equality/direction), and
`AUD-2026-12-30-12` (Ichimoku/Bollinger primary/reference swap).

The contract-only clarifications `AUD-2026-12-30-11` (registry role context is
authoritative) and `AUD-2026-12-30-35` (document the existing profile-family
cross-code suppression rule) are included because they do not change model
behavior.

## Assumptions and uncertainty

- `main` and the audit baseline `0202aa99` remain unchanged during this work.
- A human decision on the three excluded model event defects is still required
  before a new model edition or golden-gate update; this plan does not invent
  an edition date or registry revision.
- Full workspace/Bun/composed/HA tiers are not available in this pass; scoped
  tests and governance checks are the verification boundary.

## Decisions

- `AUD-2026-12-30-01`: render `QR_ALLOWED_HOSTS` from the descriptor ingress DNS
  in the v3 gateway environment (option A) and update golden fixtures plus a
  render test.
- `AUD-2026-12-30-11`: registry `context` is authoritative for profile skew and
  concentration; update the current model contract table (no behavior change).
- `AUD-2026-12-30-13`: skip only the repository-root `pki/` tree in the
  private-key checker, scan nested `pki` directories, and add a regression test.
- `AUD-2026-12-30-26`: route shell chart/pack/signal writes through the existing
  atomic writer and remove the pre-delete on Unix artifact replacement.
- `AUD-2026-12-30-27`: add `model_artifacts` and its fields to the client
  contract, regenerate artifacts, and update the browser type/labels/fixture.
- `AUD-2026-12-30-30`: replace hand-written parser family usage strings with
  `help::family_usage`.
- `AUD-2026-12-30-32`: use the shared three-attempt retry policy for artifact
  downloads and document the 300 s per-attempt deadline.
- `AUD-2026-12-30-34`: keep `Reviewed` erasable (matches code and protected
  list) and correct the retention table/API wording.
- All other included findings use the recommendation recorded in the audit.

## Acceptance criteria

- `AUD-2026-12-30-01` is fixed with rendered `QR_ALLOWED_HOSTS: "quantrule.dev"`
  and a regression test; golden render fixtures match.
- All included docs/contracts assertions are corrected and governance checks pass.
- `AUD-2026-12-30-13` regression test proves nested `deploy/v3/pki` is scanned
  while root `pki` remains ignored.
- Client contract/generated files are regenerated and hash-consistent.
- Shell/parser/deploy/private-key targeted tests and governance checks pass.
- Audit document reflects Published status and planned/in-progress traceability.

## Work breakdown

| Phase | Work | Paths | Roles |
|---|---|---|---|
| P1 | v3 ingress Host allowlist + fixtures + render test (`AUD-01`) | `crates/quantrule-deploy/src/render/swarm.rs`, `crates/quantrule-deploy/tests/fixtures/render-v3*/expected/stack.yaml` | Implementation, Test |
| P2 | Private-key checker root-only pki skip + test (`AUD-13`) | `crates/quantrule-governance/src/checks/private_keys.rs` | Implementation, Security/Test |
| P3 | Docs/workflow/contract corrections (`AUD-02..08,11,14..24,28,31,34,35`) | `config/README.md`, `docs/**`, `CHANGELOG.md` | Implementation |
| P4 | Shell fixes: analysis availability/note, atomic writes, retry policy, parser family usage (`AUD-25,26,30,32`) | `crates/quantrule-shell/src/**` | Implementation, Test |
| P5 | Client contract/browser fixes (`AUD-27,29,33`) | `contracts/client-surface.json`, generated files, `apps/web/src/lib/**` | Implementation, Test |
| P6 | Regenerate contract artifacts and run scoped verification | workspace target/gate, `qr-governance` | Implementation, Reviewer |
| P7 | Update audit traceability/status and record limitations | `docs/audits/2026-12-30/whole-project-audit.md`, this plan | Implementer, Reviewer |

## Verification

Run from the audit worktree with its own `target`:

- `cargo fmt --all -- --check`
- `cargo run --quiet -p quantrule-governance -- check --all`
- `cargo test -p quantrule-governance --quiet`
- `cargo test -p quantrule-deploy --quiet` (or focused deploy tests)
- `cargo test -p quantrule-shell --quiet` (or focused shell tests)
- `cargo run --quiet -p quantrule-governance -- contract check`
- Bun check/test/build for `apps/web` if available; otherwise record unverified.

Limitations: full workspace test/clippy/rustdoc, composed, multi-host, HA/DR lab,
and Bun suites may be unverified in this environment; those rows remain Pending
rather than claimed as passes.

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| P1.1 | `AUD-01` v3 render | Gateway environment allows `quantrule.dev` | `cargo test -p quantrule-deploy` / `rg QR_ALLOWED_HOSTS` on render tests | Render test passes; golden fixtures updated | `cargo test -p quantrule-deploy --quiet`: 303+... tests passed (4 ignored); new `the_gateway_allows_the_ingress_dns_host` test passed | Pending | — | — | Reviewed status awaits reviewer |
| P2.1 | `AUD-13` private-key checker | Nested `pki` is scanned; root `pki` ignored | `cargo test -p quantrule-governance private_keys` | New regression test passes | `cargo test -p quantrule-governance --quiet`: 523 tests passed; new nested-pki test passed | Pending | — | — | — |
| P3.1 | `AUD-02..08,11,14..24,28,31,34,35` docs/contracts | Each cited doc states the corrected fact; no stale contradiction | `cargo run --quiet -p quantrule-governance -- check --all` and targeted `rg` | Governance check passes; grep evidence clean | `cargo run --quiet -p quantrule-governance -- check --all` → `governance check ok` | Pending | — | — | Doc-length caps rechecked |
| P4.1 | `AUD-25,26,30,32` shell | Analysis note shown; atomic writes; parser usage generated; 3 download attempts | `cargo test -p quantrule-shell` + focused tests | Scoped shell tests pass | `cargo test -p quantrule-shell --quiet`: 121 lib plus integration tests passed; new unavailable-analysis, three-attempt download, family-usage, and symlink-replacement tests passed | Pending | — | — | — |
| P5.1 | `AUD-27,29,33` client contract/web | `StageInput` has four variants; upload default matches CLI; SVG markers exposed | `bun test`/`bun run check` or code/contract check | Contract check passes; web tests pass if Bun available | `bun run check` 0 errors/0 warnings; `bun test` 391 pass/0 fail; `bun run build` succeeded; new config-upload-name and chart-role guards passed | Pending | — | — | E2E not run |
| P6.1 | Regenerated contract | Generated shell/web/API hash and docs match contract | `cargo run --quiet -p quantrule-governance -- contract check` | Contract check passes | `contract ok: 111 commands, 161 views, 51 errors`; contract hash regenerated | Pending | — | — | — |
| P7.1 | Audit traceability | Audit status Published and findings point to this plan; excluded model findings routed to Quant | Read audit and plan | `Status: Published`; no false `Verified` claims | Audit status updated to Published; findings linked to plan; 09/10/12 marked Triaged with Quant routing | Pending | — | — | — |
| P7.2 | Full workspace gate | Format, clippy, workspace tests, rustdoc, governance, web check/test/build, and tooling checks pass | `tools/gate.sh` | `gate passed: full` | `gate passed: full with CARGO_TARGET_DIR=/home/zantgo/Proyectos/quant-rule--fresh-audit-2026-12-30/target/gate`; workspace tests passed (database-lab tests reported ignored); web 391 tests passed | Pending | — | — | Composed/multi-host/HA lab and browser e2e not run |
| P7.3 | Merge and cleanup | Human accepts the work; PR merges; worktree and local/remote task branches removed | Human/PR gate; `qr-governance worktree check` then worktree/branch cleanup | Not run until human review, commit, push, and merge authorization | Not run; no commit, push, PR, or merge authorized | Pending | — | — | Explicitly not claimed complete |

## Risks and recovery

- Model event findings 09/10/12 are intentionally excluded; changing them
  requires a new frozen model edition, golden-lock update, and Quant Validator
  record. Reverting this plan's edits is safe: no schema migrations or seeded
  data change.
- `contracts/client-surface.json` changes the client contract hash; both clients
  must regenerate and match `/version`. If web tooling is unavailable, contract
  check remains the authority and Bun tests stay Pending.
- No git commit, merge, push, tag, or deployment is performed by this plan.

## Stop conditions

- A model behavior change is needed to fix an included finding.
- A new model edition, registry version, dependency, or schema migration is
  required.
- A test must be weakened or removed to pass.
- Human authorization is required for commit, push, merge, release, or cleanup.
