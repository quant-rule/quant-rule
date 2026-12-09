# AI Transparency Log — v1.9.7 Full Run

- Date: 2026-12-09 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: full-run verification of the v1.9.7 release
- Branch: `docs/full-run-v1.9.7`
- Related report: [`docs/reports/2026-12-09/all-runs-verification-v1.9.7.md`](../../reports/2026-12-09/all-runs-verification-v1.9.7.md)
- Related workflow: [`docs/workflows/full-run.md`](../../workflows/full-run.md)

## Intent and boundary

The human asked the AI to execute the full-run workflow. The AI ran phases 0–14
over the v1.9.7 release: it verified the release identity, built the local image
from the CI `release-binaries-a3b1465c…` artifact when the registry refused the
published pull, ran the static, service, data, model, strategy, portfolio, pack,
simulation, coupled, research, end-to-end, HA-preview, and accounts phases, and
wrote the report and the evidence manifest.

It did not change model, strategy, execution, portfolio, or browser behavior; it
did not accept a baseline, claim an edge, create a tag, or release anything. The
report commit was authorized after the run; push, PR, and merge remain gated on
human authorization. The roles were sequential AI passes, not independent agents
or independent model judgments.

## Verification and evidence

| Check | Result |
|---|---|
| Full gate on the release commit | `gate passed: full`; exit 0 |
| Port parity and governance | Both pass |
| Services | Ten healthy; one-shot jobs exit 0; queue/PostgreSQL/quorum pass |
| Data identities | `verify-mini` `83640c89…`; 7-day `d3a74822…`; full-year `21679181…`; 2018 `f507bf96…` |
| Model stages | v4/v5/v3 12 artifacts each; full-year 12 artifacts; no restart |
| Coupled runs | v4 `7b52e4c9…`, v5 `f018e7df…`, 30-day `25b4c2b8…`; 29 artifacts; promoted equal to v4 |
| Simulation | 48 deterministic windows; chart 831,331 bytes; `check` unverified (0 events) |
| Research | Active profile 0 baselines, `default` 3; `MODEL-2026-12-09-01` created |
| End to end | v4/v5 verify and composed pass; 301 unit, 167 E2E, 1 skipped; multi-host unverified |
| Accounts and email | 17 isolation checks; admin sign-in; `sent:true`; 9,055,362-byte `.eml`; Mailpit survived restart |
| Report and manifest | Report 183 lines; manifest 390 files verifies at `sha256:77316779…` |

## Learning

- The published image pull is still blocked by the operator token's missing
  `read:packages`; the local image is release-artifact evidence, not the
  published digest.
- The full-year coupled cell is a host-capacity limit at 5.6 GiB; the standalone
  model stage succeeds and no restart was observed.
- The simulation `check` needs a 2018–2022 bundle; the 2018 slice proves the
  other simulation surfaces only.
- The multi-host harness still probes with in-container `curl`, which the
  product image does not carry.
- The HA DIND lab preflight lacks its `patroni:lab` and `minio:lab` images.
- The workflow's expected-product row names 1.9.6 for the 2026-12-09 run; the
  current release is 1.9.7. The report records this as finding F6 rather than
  changing the workflow without approval.
