# AI Transparency — HA Matrix and Research-Readiness Update

- Date: 2026-11-28 (UTC)
- Work item: `REM-HA-006` ([#1216](https://github.com/quant-rule/quant-rule/issues/1216))
- Tool: OpenCode coding agent; model identifier reported by the harness is
  `DeepSeek V4.1 Flash 1017`.
- Claim type: Behaviour Claim evidence record; no model, strategy, or edge claim.

## 1. Intent and boundary

Propagate the passing 48-hour soak and the accepted-risk boundaries into the HA
matrix and the research-readiness matrix, and correct the human-readable matrix
table where it had drifted from the machine-readable JSON. No model, strategy,
execution, or portfolio behavior changed.

## 2. Performed

- Added `AR-REAL-HA-22-23` and `AR-V3-ROLLING-UPDATE` to the chaos matrix; HA-22
  and HA-23 remain `Unverified`.
- Aligned `chaos-matrix.md` with the JSON: HA-08, HA-10, HA-12, HA-14, HA-15, and
  HA-18..HA-21 are `Simulated HA` with the 2026-11-25 lab evidence.
- Updated RR-07 (local loopback client, second-machine accepted risk) and RR-08
  (48-hour soak result) in the research-readiness JSON and Markdown.
- Updated `AR-RESEARCH-SIMULATED-LAB` to cover the single-host Compose soak.
- Added `docs/reports/2026-11-28/ha-006-matrix.md` and marked V-HA-06 `Pass`.

## 3. Verification

- `qr-governance check --checker ha-matrix` → pass.
- `qr-governance check --checker research-readiness` → pass.
- `qr-governance check --all` → `governance check ok`.
- `tools/gate.sh --changed main` → recorded in the pull request.

## 4. Learning

- The Markdown matrix had drifted from the JSON: the five `Simulated HA` F rows
  and HA-18..HA-21 still read `Current`/`Unverified` long after the lab evidence
  was recorded. The JSON is the checker source; the Markdown is now aligned.
- An accepted-risk record can coexist with an `Unverified` row. Recording
  `AR-REAL-HA-22-23` does not make HA-22/HA-23 verified or support a Real HA
  claim.
- The 48-hour soak is single-host evidence for RR-08; it does not justify a
  production-capacity or multi-host claim.
