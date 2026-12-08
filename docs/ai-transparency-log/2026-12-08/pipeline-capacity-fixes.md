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
- Implemented incremental SHA-256 in `quantrule-api`, streaming `put_file`/
  `get_file`/`hash` object-store methods with S3 overrides, a 900-second model
  bundle deadline, best-effort cancellation between model timeframes and
  between published artifacts, staging-directory bundle publication, streaming
  model-stage copying, streaming shell artifact download with a `.part` guard,
  the 256 MB text cap, and the example `compression_breakout` enablement.
- Added tests for chunked hashing, the long deadlines, cancellation equality,
  streaming publication, the model-stage file copy, the 18 MB shell download,
  the failed-download cleanup, and the example pairing.
- After the model service built the full-year bundle three times in 386–395 s,
  the stage failed at `evidence did not answer in time`: evidence read every
  stage blob into memory and the worker waited only 30 s. Added streaming
  evidence hashing and a 900 s stage-completion deadline.
- The full gate, composed tier, and full-year measurement are recorded below
  when they complete; no post-fix result is claimed before it runs.

## Verification and evidence

Observed during the investigation (before the fix):

| Check | Result |
|---|---|
| `stage run model` 10,080 bars | succeeded; model service `duration_ms: 6820` |
| `stage run model` 521,623 bars | failed `model did not answer in time` |
| direct full-year model call | 352.457 s; OOM; no bundle |
| `run fetch` 18 MB artifact | failed after 10 files |
| curl 18 MB artifact | 200; 0.19 s |
| fresh mini run | reproduced canonical digest `d15bc64f…` on the pre-11:42 image; main's AUD-23 sign fix (`4844fe2c`) later moved it to `7b52e4c9…` |
| `tools/gate.sh` | `gate passed: full`; 3,993 passed, 53 ignored |
| `tools/test_tiers.sh composed` | queue, Postgres, quorum, v4/v5 parity passed |

Post-fix targeted checks (before the final full gate):

| Check | Result |
|---|---|
| `cargo test -p quantrule-api sha256` | 7 passed |
| `cargo test -p quantrule-runtime --lib model` | 3 passed |
| `cargo test -p quantrule-model --lib run` | 13 passed, including cancellation equality |
| `cargo test -p quantrule-model-service --lib bundle` | 5 passed, including streaming publication |
| `cargo test -p quantrule-backtest-service` | 61 worker tests and stage tests passed |
| `cargo test -p quantrule-shell --test http_commands run_fetch` | 3 passed, including 18 MB stream and failed-download cleanup |
| `cargo test -p quantrule-app --lib the_btcusd_strategy_example_enables_its_entry_event` | 1 passed |
| `cargo test -p quantrule-evidence-service --lib stage::verify` | 5 passed |
| `cargo test -p quantrule-runtime --lib client::http` | 11 passed, including the long stage-completion deadline |
| `cargo clippy … --all-targets -- -D warnings` | clean for the affected crates |
| `tools/gate.sh` final | `gate passed: full`; 211 targets, 4,007 passed, 0 failed, 53 ignored; governance ok |
| real `run fetch` of the 29-artifact 7-day run | 71 MB written, including the 18 MB `model/readings.csv` |
| real `stage fetch` of the 12-artifact 7-day model stage | 68 MB written, including the 32 MB `simulation-1m.json` |
| `stage run model` 521,623 bars on the rebuilt stack | stage `sha256:b084f2bf…` succeeded in 515 s; 12 artifacts, largest 1.6 GB; containers 0 restarts, `OOMKilled=false` |
| `tools/test_tiers.sh composed` on the rebuilt stack | queue isolation, 17 Postgres targets, quorum/DLQ, and v4/v5 parity passed; v4 `7b52e4c9…`, v5 `f018e7df…` |
| `gh pr view 1574` | merged as `5289f5fe` after all required checks passed |
| `qr-governance worktree check` | clean; task worktree and local/remote branch removed |

The composed v4 digest differs from the v1.9.3 release value because main's
AUD-23 fix replaced `f64::signum()` with the three-valued `sign()`. That fix is
in `4844fe2c` on `main`; this branch's only model-crate change is the
cancellation refactor, and its non-cancelled output is asserted equal to
`ModelRun::compute`. The two replica runs still agree byte for byte.

The full gate, composed tier, full-year measurement, merge, and cleanup are
recorded in the execution plan verification table and PR #1574.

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
