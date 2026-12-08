# AI Transparency Log — Pipeline Capacity Fixes

- Date: 2026-12-08 (UTC)
- Work item: `pipeline-capacity-fixes`
- Plan: [`pipeline-capacity-fixes.md`](../../execution-plans/2026-12-08/pipeline-capacity-fixes.md)
- Audit: [`pipeline-capacity-audit.md`](../../audits/2026-12-08/pipeline-capacity-audit.md)
- Tool: OpenCode (DeepSeek V4.1 Flash), one implementation session
- Claim type: Behaviour Claim

## Intent and boundary

The human asked to run the product end to end, then to fix every finding from
that run in the proper development workflow. The boundary is the three audit
findings: full-year model capacity, shell artifact retrieval, and the example
strategy event mismatch. No indicator, event, strategy, execution, or portfolio
semantics change; no new dependency, schema, or command.

The AI authored the audit and the plan; implementation, tests, gates, and the
pull request follow this entry. The human approved the scope and the full GitHub
Flow delivery in the conversation. The human remains the acceptance authority.

## What was done

- Reproduced the full-year model failure on `706e365b`: a 521,623-bar input
  failed at the 30 s internal deadline; a direct model-service call ran 352.457 s
  and was OOM-killed (`docker events: oom`, restart count 1).
- Measured the 10,080-bar model at 6.82 s (0.677 ms/bar); the 30 s bound covers
  about 44,300 bars.
- Reproduced the shell fetch failure at the 18 MB `model/readings.csv`; found the
  `ureq` 3.5 default 10 MB `read_to_vec()` limit in the dependency source. The
  gateway served the same artifact in 0.19 s, and the browser uses
  `arrayBuffer`, so the defect is shell-specific.
- Confirmed the example model disables the strategy's `compression_breakout`
  entry; a local config copy with the event enabled produced 44 entries/exits
  over 7 days.
- Implementation is in progress; no post-fix result is claimed yet. This entry
  is updated with the actual commands and observed results before the pull
  request.

## Verification and evidence

Observed during the investigation (before the fix):

| Check | Result |
|---|---|
| `stage run model` 10,080 bars | succeeded; model service `duration_ms: 6820` |
| `stage run model` 521,623 bars | failed `model did not answer in time` |
| direct full-year model call | 352.457 s; OOM; no bundle |
| `run fetch` 18 MB artifact | failed after 10 files |
| curl 18 MB artifact | 200; 0.19 s |
| fresh mini run | reproduced canonical digest `d15bc64f…` |
| `tools/gate.sh` | `gate passed: full`; 3,993 passed, 53 ignored |
| `tools/test_tiers.sh composed` | queue, Postgres, quorum, v4/v5 parity passed |

Post-fix verification is recorded in the execution plan verification table and
the pull request. No result is claimed before it is run.

## Learning and corrections

- The first fetch hypothesis was the 15 s GET retry budget; the gateway/curl
  measurement (0.19 s) disproved it. Reading the `ureq` source found the 10 MB
  `read_to_vec()` limit, which matches the 10-file failure point.
- The first full-year hypothesis was only the 30 s deadline. The direct call
  showed a second independent blocker: the model service holds the whole bundle
  and OOM-kills on the 5.6 GiB host. The plan fixes both; a longer deadline alone
  would still fail.
- The example mismatch is a fixture defect, not an engine defect. Enabling the
  event in `btcusd-2024-strategy` is safe for the recorded `verify-mini` digest,
  which is left untouched.
- The plan deliberately does not claim independent Quant validation: the model
  output values are unchanged, and the cancellation test asserts equality.
  Independent verification of the merged work remains a separate role.
