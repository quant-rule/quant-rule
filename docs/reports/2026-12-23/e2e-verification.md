# End-to-End Verification Report — 2026-12-23

- Date: 2026-12-23 (UTC)
- Status: Draft — awaiting human review
- Baseline: `25b751b82b565869b2e8ee6c5c6c185f7989545d`
- Branch: `docs/whole-project-audit-2026-12-23`
- Product: `2.5.0`
- Local image digest: `sha256:3333f168af87b5e6ae6fd07fd30467b5b30093e9ac4e6b5a21c03d54c6b45830`
- Published release digest: not verified (no release at this diverged baseline)
- Evidence root: `/home/zantgo/quant-rule-data/evidence/2026-12-23/whole-project-audit/03-e2e/`
- Related audit: [`docs/audits/2026-12-23/whole-project-audit.md`](../../audits/2026-12-23/whole-project-audit.md)
- Evidence manifest: `/home/zantgo/quant-rule-data/evidence/2026-12-23/whole-project-audit/manifest.sha256` — SHA-256 `4bcc80e1b647b5ce97024c3eb970af5793d677db6123ec7589d22dfbc69bc4d6` (175 files, verified)

This is local end-to-end operational verification of the frozen tree, not a release Full-Run, not research evidence, and not a baseline or profitability claim.

## 1. Isolation and environment

- Local `main` is 4 commits ahead of and 6 commits behind `origin/main`; v2.5.1/v2.5.2 origin commits are excluded.
- Two isolated Compose projects were used instead of existing volumes or the default project name:
  - `quantrule-audit-2026-12-23` on `127.0.0.1:8080`
  - `quantrule-accounts-audit-2026-12-23` on `127.0.0.1:8181` with Mailpit on `127.0.0.1:8025`
- No pre-existing containers were running. Existing QuantRule volumes were neither reused nor deleted.
- Containers were stopped after each track; extra test volumes were preserved.
- Generated test session/token files under the evidence root were deleted before sealing the manifest.

## 2. Phase results

| Phase | Result | Evidence |
|---|---|---|
| Full workspace gate | Pass — `gate passed: full` | `01-gate/gate.log` |
| Governance after records | Pass — `governance check ok` | final check output |
| Static checks | Pass — compose config ok; parity governance ok | `03-e2e/final-static.log` |
| Single-host stack | Pass — ten long-running services healthy; `/version` product 2.5.0 | `03-e2e/core/health.txt`, `03-e2e/make-up.log` |
| v4 replica verification | Pass — 13 canonical artifacts each, 3,857,085 bytes; digest `sha256:553498932b69f59812a329ab2116c8d5303aa00f005887098ec74b887c02abd5` | `03-e2e/core/core-e2e.log`, `03-e2e/core/verify-v4/` |
| v5 replica verification | Pass — 13 canonical artifacts each, 3,537,377 bytes; digest `sha256:6fa5c2853df13e9b3aa6618868bffecebec020f2835db9b14612ffa695a9645c` | `03-e2e/core/core-e2e.log`, `03-e2e/core/verify-v5/` |
| Composed tier | Pass — `composed: gateway healthy, product 2.5.0, queue isolation verified, quorum/DLQ verified, v4 and v5 run parity verified` | `03-e2e/core/core-e2e.log` |
| CLI single-user journey | Pass — profile create/use, dataset upload/list/show, inspect candles/timeframes/coverage, config upload/show, run submit/watch/status/fetch/verify/report/trades/equity/analysis | `03-e2e/core/cli/` |
| Analysis metric completeness | Fail — empty-trade run returned 130 metrics instead of 131; `observations_trades` missing (AUD-2026-12-23-29) | `03-e2e/core/cli/run-analysis.json` |
| Verified PDF export | Fail — `run export --format pdf --out` rejected the gateway response because document identity headers were stripped (AUD-2026-12-23-60) | `03-e2e/core/cli/cli-3.log`, `report-pdf.headers`, `report-pdf.body` |
| Diagnostic stages | Pass — model, strategy, and portfolio stages succeeded; artifact files verified; `stage explain` rendered | `03-e2e/core/stages/` |
| Portfolio ledger invariant | Pass — `final_equity = initial_cash + net_pnl` (10000 = 10000 + 0) | `03-e2e/core/stages/portfolio-artifact/portfolio/metrics.json` |
| Promoted coupled run | Pass — digest equals full run digest; model artifact reused | `03-e2e/core/stages/promoted-status.json`, `stages-2.log` |
| Packs, signals, lineage | Pass — pack fetch/show, signal-mode pack create/validate/freeze/signal create/list/show/fetch (verified bytes), run lineage; fold-mode signal create correctly refused | `03-e2e/core/signals/` |
| Simulation surface | Unverified — no admitted 2018–2022 bundle exists in this fixture; unit/conformance tests passed in the gate | gate log; limitation below |
| Accounts stack and isolation | Pass — accounts stack healthy; `accounts-smoke`: 17 passed, 0 failed | `03-e2e/accounts/accounts-up.log`, `seed-smoke.log` |
| Accounts seed with runs | Pass — identities, profiles, datasets, and verify-mini runs created; digest matches `553498…` | `03-e2e/accounts/seed-smoke.log` |
| Mocked browser E2E | Pass — 220 passed, 2 skipped (accounts-live skipped by design), exit 0 | `03-e2e/browser-e2e.log` |
| Auth mocked E2E | Pass — 7 passed | `03-e2e/accounts/browser-accounts-e2e.log` |
| Live accounts browser suite | Fail as written — stale-email race caused 401; first case failed and serial second case skipped (AUD-2026-12-23-62) | `03-e2e/accounts/browser-accounts-e2e.log`, `apps/web/test-results/.../error-context.md` |
| Live accounts isolation case | Pass when run alone after clearing the Mailpit test inbox — Alice and Bob keep separate profiles | run output in session; cleared-mailbox rerun |
| Live email preview/send/repeat case | Pass when run alone after clearing the Mailpit test inbox — preview does not send; one accepted send reaches Mailpit | run output in session; cleared-mailbox rerun |
| Full-run reference comparison | Fail — current workflow expected v4 `sha256:7b52e4c9…` / v5 `sha256:f018e7df…`; observed values differ while verify-mini data version matches `sha256:83640c89…` (AUD-2026-12-23-61) | `docs/workflows/full-run.md:141-142`; `03-e2e/core/verify-*/digest` |
| Cleanup | Pass — both audit stacks stopped; no audit containers remain; volumes preserved | `03-e2e/default-down.log`, `03-e2e/final-static.log` |

## 3. Observed differences from the recorded reference

| Item | Recorded expectation | Observed |
|---|---|---|
| verify-mini data version | `sha256:83640c89…` | `sha256:83640c89e8098bafb4ce2b291bf4b06edb6149aed3ef585376869ad4e3846e8a` (match) |
| v4 canonical digest | `sha256:7b52e4c9…` | `sha256:553498932b69f59812a329ab2116c8d5303aa00f005887098ec74b887c02abd5` (mismatch, AUD-61) |
| v5 canonical digest | `sha256:f018e7df…` | `sha256:6fa5c2853df13e9b3aa6618868bffecebec020f2835db9b14612ffa695a9645c` (mismatch, AUD-61) |

## 4. Findings

| ID | Severity | Summary | Status |
|---|---|---|---|
| AUD-2026-12-23-29 | Minor | Empty-trade analysis omits `observations_trades` (130/131) | Open |
| AUD-2026-12-23-60 | Major | Gateway strips PDF identity headers; verified export/download fails | Open |
| AUD-2026-12-23-61 | Major | Full-run expected canonical digests do not match current reference runs | Open |
| AUD-2026-12-23-62 | Major | Live accounts browser helper races a pre-existing email code | Open |

## 5. Limitations and unverified items

- No published GHCR image digest, release tag, release note, or clean release candidate was verified.
- No full-year/large-data capacity cell, multi-host, HA lab, stateful/observability lab, DR drill, Windows run, or macOS run was executed.
- The simulation research path was not live-tested because no admitted 2018–2022 bundle was available.
- The accounts email admin receipt/saved `.eml` full-run phase was not run; only seeded-user live email preview/send was exercised.
- The live accounts suite was verified case-by-case with a cleared Mailpit inbox; the documented combined suite failure is recorded as AUD-62.
- Raw evidence is local under the evidence root; the committed report is a summary, not a copy of the bytes.
