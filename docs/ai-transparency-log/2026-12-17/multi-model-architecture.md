# AI Transparency Log — Multi-Model Architecture Vertical Slice

- Date: 2026-12-17 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: `multi-model-architecture`; no issue number assigned
- Plan: `docs/execution-plans/2026-12-17/multi-model-architecture.md`
- Branch: `feat/multi-model-architecture`

## Intent and boundary

Implemented the approved Phase 0/1 multi-model contracts and the
`trend`/`volatility` vertical slice: generated a 15-line candidate model catalog
from the source registry, assigned deterministic indicator/event owners and
shared dependency propagation, projected closed domain artifacts and provenance,
added owner-model metadata to compiled claims, and added `quantrule.strategy/v12`
model-selection enforcement.

Explicitly not done in this pass: no new indicators or formula changes, no
accepted claims or baselines, no confirmation-data access, no production
migration, and no full 15-model implementation. `model:price-core@2026-12-13`
and `MODEL-2026-12-15-01` remain frozen.

## Verification

Observed on 2026-12-17 (sequential same-agent pass; not independent review):

| Command | Observed result |
|---|---|
| `cargo test -q -p quantrule-model --lib portfolio` | 4 passed |
| `cargo test -q -p quantrule-backtest --lib strategy` | 71 passed |
| `cargo test -q -p quantrule-app --lib artifact::model_bundle` | 20 passed |
| `cargo test -q -p quantrule-app --lib config::strategy` | 33 passed |
| `cargo test -q -p quantrule-app --lib stages::strategy` | 19 passed |
| `cargo test -q -p quantrule-app --test run_v5_e2e --test run_v5_public --test run_v5_signal_e2e` | 3+4+3 passed |
| `cargo test -q -p quantrule-model-service --test bundle` | 4 passed |
| `cargo test -q --workspace --no-fail-fast` | All executed suites passed (ignored database/opt-in tests remain unexecuted) |
| `cargo fmt --all -- --check` | Passed |
| `cargo clippy -p quantrule-model -p quantrule-backtest -p quantrule-app --all-targets -- -D warnings` | Passed; full gate clippy also passed |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | Passed |
| `tools/gate.sh` | `gate passed: full` (workspace tests, governance checks, Bun 335 tests, production web build) |
| `cargo run -q -p quantrule-governance -- check --all` | `governance check ok` |

Limitations: no full 15-model implementation, no new indicators, no claim or
baseline acceptance, no confirmation-data access, no database migration, and no
production `price-core` migration. Independent review and any PR/release gates
remain open.

## Merge and cleanup

PR #1704 merged into `main` at `cb8b6f7d` after all required GitHub checks
passed (`plan_and_check`, `sync`, `rust`, `web`, `web-cross-browser`, `web-e2e`,
`Gate`). The task worktree `/home/zantgo/Proyectos/quant-rule--multi-model-architecture`
passed `qr-governance worktree check` after generated ignored directories were
removed; the worktree and local/remote `feat/multi-model-architecture` branches
were removed. This is a sequential same-agent verifier pass, not independent
review.

## Learning and rejected suggestions

- The expert review's caution that deterministic modules are not statistically
  independent was retained in the contract language; no independence claim is
  made.
- A bulk implementation of the 53-indicator backlog was rejected; the vertical
  slice uses only existing registry indicators.
- Domain artifacts are strict runtime projections, not evidence records; no
  validation grade or acceptance status is written into provenance.
