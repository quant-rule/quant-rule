# AI Transparency Log — Whole-Project Audit and Remediation — 2026-12-29

- Date: 2026-12-29 (UTC)
- Tool: OpenCode coding agent (DeepSeek V4.1 Flash 1214), with delegated read-only audit passes and four delegated implementation passes (core engines, services/security, clients/shell, docs/tooling)
- Work item: whole-project audit and remediation at baseline `759156ef94aba2761606e4eb543ffd5110b984de`
- Intent and boundary: run the Audit Workflow read-only for the baseline audit, then implement the human-approved `APROVE PROCEED` remediation in the dedicated audit worktree. Pre-existing `docs/audits/` records were not consulted. A second `APROVE PROCEED` instruction on 2026-12-29 approved proceeding through the commit, push, and pull-request review gate; no merge or deployment was requested.
- Audit plan: [`docs/execution-plans/2026-12-29/whole-project-audit-remediation.md`](../../execution-plans/2026-12-29/whole-project-audit-remediation.md)

## Audit phase

- Inspected the workspace crates, contracts/registry/config examples, services, clients, simulation/research/document code, deploy/tooling/CI, and living documentation.
- Ran `cargo fmt --all -- --check`, rebuilt `qr-governance check --all`, ran the full `tools/gate.sh` (which passed at baseline), ran `bash tools/test_verify.sh`, and reproduced the unescaped `tools/secrets.sh` `compose.env` failure in `/tmp/opencode`.
- Consolidated confirmed defects in `docs/audits/2026-12-29/whole-project-audit.md` (18 Major, 22 Minor, 0 Critical), with reproducible code/command evidence and remediation options; unconfirmed hypotheses were kept separate.

## Remediation phase

- Implemented AUD-2026-12-29-01, -02, -04 through -40 with regression tests and documentation updates in four non-overlapping write scopes.
- Left AUD-2026-12-29-03 (future-dated model editions/registry/claims) `Open` for a human identity decision; model measurement changes were made in the current `model:price-core@2027-01-02` tree and the identity/freeze decision remains part of that finding.
- Deliberately updated affected golden expectations for intentional model-output changes: `extended_readings_golden.csv` (39 changed rows), `docs/registry/model-golden-lock.json`, `crates/quantrule-app/tests/fixtures/run-v5/golden-digest.txt`, and the coupled-baseline digest in `crates/quantrule-backtest-service/tests/worker/path.rs`.
- Fixed integration issues found after the delegated passes: plan/AI-log format, model golden lock, simulation test file size (split into `tests/simulation_check_decision.rs`), stale `/programme` API/shell/browser fixtures, and the two golden-digest expectations.

## Verification and evidence

- Baseline: `tools/gate.sh` exited 0 with `gate passed: full`; `qr-governance check --all` returned `governance check ok`; `cargo fmt --all -- --check` exited 0; `bash tools/test_verify.sh` returned `verify self-test ok`.
- Delegated targeted evidence: model lib 723 tests plus listed integration suites passed; backtest lib 266 passed; simulation 106 + 6 port-parity passed; shell 118 + 145 passed; Bun 387 passed; svelte-check 0 errors/0 warnings; targeted Playwright suites 47 + 44 + 8 passed; governance/deploy/gateway/evidence/simulation-service targeted suites passed. Postgres-only and live-stack/browser tiers not run.
- Integration: first full gate exposed only the two intentionally changed golden digests; both were updated deliberately and their targeted tests passed. Final `tools/gate.sh` results are recorded in the plan verification table and validation report.
- `bash tools/tooling-checks.sh` passed project-sync, verify, secrets, release-contract, and Compose checks.
- Quant Validator sequential pass record: [`docs/reports/2026-12-29/whole-project-audit-remediation-validation.md`](../../reports/2026-12-29/whole-project-audit-remediation-validation.md). It is a same-agent sequential pass, not independent review.

## Learning and corrections

- A stale prebuilt `target/gate/debug/qr-governance` binary initially produced four false checker errors; the binary was discarded, the checker was rebuilt from current source, and those false findings were rejected.
- Delegated passes were static/read-only and not independent human review; overlapping audit items were deduplicated and verified against source. Unconfirmed collision/oracle-ordering hypotheses were not promoted to confirmed findings.
- Updating model measurements changes canonical artifact digests and the model golden lock; the changed fixtures were reviewed as intentional contract corrections, not casual regeneration. The residual identity/date issue (AUD-03) needs human direction before any release or baseline acceptance.
- PR CI exposed two client issues missed by the local targeted suites: the simulation-chart fixture host bypassed connection initialisation, so the new mutation gate disabled marking; and ConnectionPanel cleared the token only after profile-scope reload, racing the connected assertion in Firefox. The harness now initialises the connection with mocked shell endpoints, the token field clears on the usable transition, and targeted Chromium+Firefox suites pass (36 tests). Postgres-specific tests remain opt-in and ignored without a disposable database; live Docker/Swarm/HA tiers were not run.
