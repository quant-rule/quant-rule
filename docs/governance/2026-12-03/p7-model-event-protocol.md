# P7 Model Event Protocol

- Date: 2026-12-03 (UTC)
- Status: **Approved** (human, 2026-12-03)
- Plan: [`full-application-audit-remediation.md`](../../execution-plans/2026-12-03/full-application-audit-remediation.md)
- Findings: `AUD-2026-12-03-12` through `-16`
- Claim type: Behaviour Claim; no edge or profitability claim

## 1. Registry and event predicates

| Event | Predicate |
|---|---|
| `signal.compression_range` | The previous N bars carry `context_code=2` (coiling: `ATR14 < SMA20(ATR14)` and `RVOL20 < 1`); the event publishes at the last coiling bar |
| `level.vwap_break` | `sign(C - VWAP) == sign(C[t-1] - VWAP[t-1]) != 0` and both closes clear the break distance |
| `signal.gap_continuation` | Gap with the body: `(gap >= 0.5*ATR and C > O) or (gap <= -0.5*ATR and C < O)` |
| `signal.gap_fade` | Gap against the body: `(gap >= 0.5*ATR and C < O) or (gap <= -0.5*ATR and C > O)` |
| `signal.profile_concentration` | A strict crossing of 0.5; equality at 0.5 is not a direction |

The registry formula is the exact predicate. A value fixture covers each row.

## 2. Session boundary

`session_age == 0` is the boundary. A contiguous new session emits the prior
session close (occurred on the last prior bar, available on the new bar) and the
new session open on the same bar. The new session never compares its range with
the prior session's last range.

## 3. Structure and panel

- `level.structure_break`, `level.bos`, and `level.choch` compare the previous
  close with the **current** pivot level, as the registry formula says.
- A panel pivot whose timestamp is absent from the common panel, or whose
  reading is missing, breaks the consecutive comparison. The next pivot starts a
  new comparison; the outer pivots are never compared.

## 4. Effective configuration

`effective_json` is a valid `quantrule.model/v4` document: it writes `defaults`,
`structure.scale`, and the MACD predicate list the parser accepts. Parsing the
effective document reproduces the readings, events, progression, and MACD state
for every supported timeframe. The internal override flag is not part of the
published contract.

## 5. Verification

- Four value fixtures for the registry rows; the compression, VWAP, gap, and
  concentration cases.
- A two-day contiguous UTC fixture: boundary close/open, no cross-session range
  event.
- A pivot-confirmation fixture: break/BOS on the current level.
- A three-pivot fixture with the middle timestamp removed: no divergence.
- `parse_v4(effective_json(config))` succeeds and reproduces the effective
  settings.
- Causality, determinism, golden fixtures, and the full gate pass. The Quant
  Validator pass is recorded; existing baselines are re-run where the corrected
  predicates change results.

## 6. Out of scope

No new event family, fitted field, or profitability claim. The change aligns the
published contract with the predicate and fixes a provenance-only serializer.
