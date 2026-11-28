# HA-002 — Soak Harness and 48-Hour Gate

- Date: 2026-11-26 (UTC)
- Status: **Pass; the approved 48-hour gate completed with 96 cycles and 0 failures.**
- Work item: [#1212](https://github.com/quant-rule/quant-rule/issues/1212)
  (`REM-HA-002`, V-HA-02)
- Plan: [`rem-000-v1.6.1-remediation.md`](../../execution-plans/2026-11-26/rem-000-v1.6.1-remediation.md)
- Claim type: Behaviour Claim evidence record; no model, strategy, or edge claim.
- Boundary: one host; the 48-hour gate passed on 2026-11-28; no multi-host or
  production-capacity claim.

## 1. Harness

`tools/soak.sh` is a repeatable soak over the live Compose stack:

- `--plan` is Docker-, network-, secret-, and host-free.
- Preflight requires `SOAK_MIN_MEM_MB` (default 512 MiB) available, `SOAK_MIN_DISK_GB`
  (default 5 GiB) free, `docker info`, and a healthy gateway. It prints
  `UNVERIFIED` and exits non-zero if a threshold fails.
- Each cycle alternates `make scale N=<workers>` over `--cycles` (default `1,2`),
  runs `tools/verify.sh --expected <digest>` on the fixed v4 fixtures, then
  samples `/health`, queue depth, PostgreSQL connections, disk, and memory.
- It fails on a digest mismatch, unhealthy gateway, non-zero queue after the run,
  DB connections above baseline + 20, available memory below 256 MiB, or free
  disk below 1 GiB.
- Evidence is a per-cycle JSON stream (`soak.ndjson`), per-cycle verification
  logs, and `summary.json` under `--evidence` or
  `deploy/v3/evidence/soak-<UTC>`. The evidence is value-free.

## 2. Verification

- `cargo test -p quantrule-governance --test soak_tool` → 3 passed:
  Docker-free plan, bad duration refused, zero worker count refused.
- `tools/soak.sh --plan` → the eight-line plan, no host read.
- A 30-second sample with `--interval 10s --cycles 1,2` on the v1.6.1 candidate
  stack → 3 cycles, 0 failures, result `pass`; the v4 digest was
  `sha256:a0372f02…` on every cycle, queue depth 0, DB connections 19,
  available memory about 2.1 GiB, free disk about 176 GiB.

The sample evidence is at `/home/zantgo/rel-001-evidence/soak-sample/` on the
operator host; it is not committed.

## 3. Gate and approved scope change

The human approved a **48-hour gate** on 2026-11-26, replacing the 72-hour
target. The reason is coverage, not convenience: 48 hours at 30-minute cycles is
96 cycles, two full daily cycles, and twice the trend span of a 24-hour run,
while the only recurring timer in the stack is the hourly stage-retention sweep.

| Run | Start (UTC) | Planned | Outcome |
|---|---|---|---|
| 72-hour run | 2026-11-26T19:28:43Z | 144 cycles | Stopped after 3 clean cycles when the 48-hour scope change was approved; evidence at `/home/zantgo/rel-001-evidence/soak-72h/`, superseded |
| **48-hour run** | 2026-11-26T20:47:29Z | 96 cycles | **Pass** — 96/96 cycles, 0 failures, finished 2026-11-28T20:30:33Z; evidence at `/home/zantgo/rel-001-evidence/soak-48h/` |

The 48-hour gate is `tools/soak.sh --duration 48h --cycles 1,2` with 96 cycles
and no leak or drift. The harness remains duration-configurable; the release note
must say 48 hours, not 72. V-HA-02 is `Pass`.

### 3.1 Result

| Metric | Observed |
|---|---|
| Run | 2026-11-26T20:47:29Z → 2026-11-28T20:30:33Z (47 h 43 min) |
| Cycles | 96/96 |
| Failures | 0 |
| Worker counts | 1 and 2, alternating |
| Queue depth | 0 on every sampled cycle |
| PostgreSQL connections | 12–15 |
| Digest | `sha256:a0372f02…` on every cycle |
| Available memory | 0.97 GiB min, 2.55 GiB max; 1.99 GiB first, 1.96 GiB last |
| Free disk | 165.8 GiB min, 273.0 GiB max; no downward trend |
| Summary | `summary.json` SHA-256 `3068f902…` |
| Per-cycle stream | `soak.ndjson` SHA-256 `8ff3a2b1…` |
| Run log | `run.log` SHA-256 `1e51797d…` |
| Result | `pass` |

The available-memory minimum occurred during a two-worker cycle and stayed well
above the 256 MiB failure floor; the free-disk increase is host cleanup, not the
stack. The canonical digest was identical on all 96 cycles. The harness derives
96 cycles from the 48-hour budget and does not sleep after the final cycle, so
the observed span is 47 h 43 min; the summary records the requested 48-hour
duration. The evidence is local at `/home/zantgo/rel-001-evidence/soak-48h/` and
is not committed.

## 4. Limitations

- The sample is 30 seconds and three cycles, not the 48-hour gate.
- The 72-hour partial run is not the 48-hour gate and is not claimed.
- The 48-hour run is 96 cycles over 47 h 43 min; the harness does not sleep after
  the final cycle, so the observed span is slightly under the 48-hour budget.
- It runs on the single-host Compose stack, not a multi-host or `Real HA` setup.
- It uses the v4 verification run; the v5 path is covered by the composed tier,
  not by every soak cycle.
- A 48-hour run is wall-clock-bound; a preempted run restarts from zero.

## 5. Verdict

**Pass.** The approved 48-hour gate completed with 96 cycles, 0 failures, a
stable canonical digest, queue depth 0, stable database connections, and no
memory or disk leak. V-HA-02 is `Pass` within the single-host boundary above; no
72-hour, multi-host, production-capacity, or `Real HA` claim is made.
