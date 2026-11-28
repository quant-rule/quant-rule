# HA-006 — HA Matrix and Research-Readiness Update

- Date: 2026-11-28 (UTC)
- Status: **Current; matrix and readiness updated for v1.6.1.**
- Work item: [#1216](https://github.com/quant-rule/quant-rule/issues/1216)
  (`REM-HA-006`, V-HA-06)
- Plan: [`rem-000-v1.6.1-remediation.md`](../../execution-plans/2026-11-26/rem-000-v1.6.1-remediation.md)
- Claim type: Behaviour Claim evidence record; no model, strategy, or edge claim.
- Boundary: one laptop; no `Real HA`, no v3 rolling update, no second-machine
  client, no 72-hour or production-capacity claim.

## 1. What changed

| Record | Change |
|---|---|
| [`chaos-matrix.json`](../../config/2026-11-24/chaos-matrix.json) | Added `AR-REAL-HA-22-23` and `AR-V3-ROLLING-UPDATE`; HA-22/HA-23 stay `Unverified` |
| [`chaos-matrix.md`](../../config/2026-11-24/chaos-matrix.md) | Aligned the table with the JSON: HA-08, HA-10, HA-12, HA-14, HA-15, and HA-18..HA-21 are `Simulated HA` with the 2026-11-25 lab evidence; HA-22/HA-23 remain `Unverified` with the accepted-risk reference |
| [`research-readiness.json`](../../config/2026-11-25/research-readiness.json) | RR-07 adds the local-client evidence and second-machine boundary; RR-08 adds the 48-hour soak result; `AR-RESEARCH-SIMULATED-LAB` now covers the single-host Compose soak |
| [`research-readiness.md`](../../config/2026-11-25/research-readiness.md) | Table, accepted risk, and what-it-proves/does-not-prove sections updated |

## 2. Evidence

- **48-hour soak**: 96/96 cycles, 0 failures, digest `a0372f02…` every cycle,
  queue 0, DB 12–15, memory 0.97–2.55 GiB available, disk 165.8–273.0 GiB;
  see [`ha-002`](../2026-11-26/ha-002-soak-harness.md).
- **Real HA**: HA-22/HA-23 remain `Unverified`; `AR-REAL-HA-22-23` records the
  single-laptop boundary and the real-host gate that remains open; see
  [`ha-004`](../2026-11-26/ha-004-real-ha-accepted-risk.md).
- **Upgrade**: `AR-V3-ROLLING-UPDATE` records that the Compose swap was measured
  but the v3 rolling update and `tools/swarm.sh rollback` were not run; see
  [`ha-003`](../2026-11-26/ha-003-upgrade-risk.md).
- **Client**: RR-07 records the loopback shell/SPA verification and the
  second-machine accepted risk; see [`ha-005`](../2026-11-26/ha-005-local-client.md).

## 3. Verification

```text
qr-governance check --checker ha-matrix
qr-governance check --checker research-readiness
qr-governance check --all
tools/gate.sh --changed main
```

The matrix checker validates 23 rows, the status vocabulary, the required
test/evidence fields, and every accepted-risk field. The readiness checker
validates the eight rows, the research-only system fields, and the required
`AR-RESEARCH-SIMULATED-LAB` risk. Both pass, and the full governance check passes.

## 4. Limitations

- The `Simulated HA` rows remain single-host lab evidence; no Real HA claim is
  made.
- The 48-hour soak is a single-host Compose run, not a multi-host or production
  capacity test.
- The v3 rolling update and the second-machine client remain accepted risks.
- The matrix `Simulated HA` evidence paths are the 2026-11-25 lab records; the
  HA-22/HA-23 paths remain planned locations.

## 5. Verdict

**Pass.** Every matrix row has a status, tier, evidence, and notes; the accepted
risks are recorded without changing HA-22/HA-23 from `Unverified`; the readiness
matrix carries the 48-hour soak and the local-client boundary; both checkers
pass. V-HA-06 is `Pass`.
