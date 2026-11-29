# AI transparency log — 1291 evidence edges

- Date: 2026-11-29 (UTC)
- Tool: OpenCode with DeepSeek V4.1 Flash.
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) stage 3
  (Execution) under the approved whole-project remediation plan
  (`AUDIT-2026-11-29-whole-project`; plan
  `docs/execution-plans/2026-11-29/whole-project-audit-remediation.md`). Claim
  type: Behaviour Claim.
- Intent: close `AUD-2026-11-29-18`, `-32`, and `-33`: a legacy run must expose
  unavailable identity rather than a synthetic digest, research compare must
  verify artifact bytes, and stratified window selection must respect
  `max_windows`.
- Boundary: the change is limited to the run-detail projection, the research
  compare read path, the simulation window selector, the shell/browser display,
  tests, contracts, changelog, and this log. No model computation or strategy
  decision changed.
- Issue: https://github.com/quant-rule/quant-rule/issues/1291

## What was read

- The audit findings and the approved plan P2.5/V08 row; the run detail contract,
  the research compare path, the run-artifact verified-read path, and the window
  selector.
- The `RunRecord`/`RunDetail` projections, the shell run-detail renderer, the
  browser run detail, and the existing research/simulation tests.

## Implemented

- `Provenance.config_hash` and `image_digest` are nullable with
  `config_hash_unavailable`/`image_digest_unavailable` reasons. `RunRecord` carries
  availability flags so a Postgres NULL row projects as unavailable; a real row
  keeps its digest. The shell and browser print `unavailable`.
- `research compare` now checks the object length and SHA-256 against the run's
  recorded `ArtifactRef` before parsing it, for both candidate and baseline.
- `stratified_sample` limits each year's take to the remaining `max_windows`
  budget and truncates the final selection, so a three-year bundle with a cap of
  two selects at most two.
- Added the legacy projection test, the changed-metrics compare test, and the
  multi-year cap test.

## Verification

- `cargo test -p quantrule-api -p quantrule-service-api`: 90 + 50 unit tests pass.
- `cargo test -p quantrule-shell`: all shell unit, output, and integration suites
  pass.
- `cargo test -p quantrule-evidence-service --test research_routes --test runs`:
  20 research-route and 21 run tests pass, including the changed-metrics compare.
- `cargo test -p quantrule-simulation`: 73 unit and 6 port-parity tests pass,
  including the three-year cap-2 test.
- `bun run check`: 0 errors, 0 warnings; `bun test`: 186 pass.
- `cargo clippy` on the affected crates with `-D warnings`: clean.
- `qr-governance check --all`: `governance check ok`.
- `tools/gate.sh`: `gate passed: full`; 3,506 passed, 0 failed, 38 ignored.

## Learning and corrections

- The internal `RunRecord` keeps a synthetic digest for compatibility with the
  worker lifecycle; only the public detail projection is authoritative for
  absence. A legacy row cannot be re-run because the write path already refuses
  a missing image digest.
- The compare repair reuses the same length-and-hash rule as the run-artifact
  route instead of a second definition.
- The window cap is enforced both per year and after the final sort, so a future
  stratification change cannot silently overrun the pre-registered maximum.
