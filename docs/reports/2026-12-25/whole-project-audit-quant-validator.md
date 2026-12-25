# Quant Validator Record — Whole-Project Audit Remediation 2026-12-25

- Date: 2026-12-25 (UTC)
- Tool: OpenCode agent, sequential Quant Validator / Quant Researcher / Quant Developer role passes (not independent agents or human review)
- Audit: [whole-project-audit.md](../../audits/2026-12-25/whole-project-audit.md)
- Plan: [whole-project-audit-remediation.md](../../execution-plans/2026-12-25/whole-project-audit-remediation.md)
- Implementation tree: worktree `/home/zantgo/Proyectos/quant-rule--audit-whole-project-2026-12-25`, branch `docs/audit-whole-project-2026-12-25`, uncommitted changes on baseline `fc05b7847fed23a4a17bd28b14cd57c47741ee2e`
- Boundary: read-only verification of the behavior-changing fixes, tests, and golden updates; this pass made no code or test edits. It makes no profitability, edge, or baseline-acceptance claim.

## Scope

- WP-02 model measurement fixes: AUD-2026-12-25-12, -13, -33, -34, -35.
- WP-04 execution/portfolio/reference fixes: AUD-2026-12-25-30, -31, -32.
- WP-07 evaluator statistical/validation fixes: AUD-2026-12-25-20 through -28.
- WP-01 derived analysis/chart arithmetic reviewed as evaluation mathematics: AUD-2026-12-25-01, -02, -03, -04, -06, -08, -09.

## Reproduction observed

| Command | Observed |
|---|---|
| `cargo test -p quantrule-model --lib --tests --no-fail-fast` | 670 lib tests and all integration suites passed; 1 deliberate fixture-regeneration test ignored per suite; 0 failed |
| `cargo test -p quantrule-backtest --lib --no-fail-fast` | 262 passed, 0 failed |
| `cargo test -p quantrule-app --lib signal::` | 28 passed, 0 failed |
| `cargo test -p quantrule-app --lib stages::execution::policy` | 18 passed, 0 failed |
| `cargo test -p quantrule-governance -- --test-threads=1` | 510 lib tests (509 passed plus the legacy test rerun outside the git worktree) and all integration suites passed, 0 failed |
| `cargo test -p quantrule-research --lib analysis::` | 26 passed, 0 failed |
| `cargo test -p quantrule-evidence-service --test analysis_routes` | 9 passed, 0 failed, including close-convention benchmark parity and intraday chart-grid tests |
| `cargo test --workspace --no-fail-fast` | all workspace unit, integration, and doc tests passed; opt-in Postgres/RabbitMQ tests remained ignored |
| `cargo fmt --all -- --check` | passed |
| `cargo clippy --workspace --all-targets -- -D warnings` | clean |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | clean |
| `cd apps/web && bun run check && bun test && bun run build` | 0 errors/warnings, 382 tests passed, build succeeded |
| `cargo run --quiet -p quantrule-governance -- contract check` | `contract ok: 111 commands, 161 views, 51 errors` |
| `tools/gate.sh` (with worktree-local `target/gate` and temp dir outside the worktree) | `gate passed: full`; workspace tests, formatting, clippy, rustdoc, governance checks, and browser suite all passed |
| `qr-governance improvement model-claim` on archived validation bundles | `CELL-15` (`rvol_fast`) and `CELL-57` (`signal.rvol_expansion`) both verdict `pass`; effects +0.186199 / +0.276027 ATR, current HAC Bartlett LCBs +0.119096 / +0.166437, clusters 269 / 341; see `model-baseline-revalidation.md` |
| `cargo run --quiet -p quantrule-governance -- check --all` | `governance check ok` |

## Contract assessment

- **WP-02 model measurements:** `opening_range_extension` is withheld until the opening-range window is complete (AUD-12); measured-move target state is sticky across bars and emits one target-hit event (AUD-13); TSI and Force Index require strict opposite signs for zero-cross events (AUD-33); `equal_highs_lows` and its level event use registered `band_atr` and the unregistered tolerance parameter is removed (AUD-34); missing `rvol20` suppresses `signal.profile_va_breakout` instead of substituting zero (AUD-35). The extended-domain golden fixture was changed only for the intentional opening-range and measured-move rows; causality/determinism/golden/edge tests pass.
- **WP-04 execution/portfolio/reference:** `RiskBudget::quantity` and `cap_entry_quantity` share tolerant step arithmetic (`0.3/0.1 -> 3` steps) (AUD-30); funding refreshes `last_price` so `final_equity - initial_cash = net_pnl` holds immediately (AUD-31); reference excursions accumulate like execution and `valid_until` is checked at the decision bar (AUD-32). Non-behavior tests and parity tests pass; no strategy or portfolio baseline is accepted.
- **WP-07 evaluators:** negative-direction v2 characterization cells use direction-aware bounds (AUD-20); claim and interaction outcomes are split/gap/EOF purged (AUD-21); path/menu bar identifiers map to row indices (AUD-22); cluster counts use overlap-aware gap clustering (AUD-23); feasibility parsing is Unicode/overflow safe (AUD-24); finite/range validation covers statistical parameters (AUD-25); model-condition types fail closed (AUD-26); `--out == --bundle` is refused before writes (AUD-27); manifest `frozen` must be the exact complement of `changed` (AUD-28). Regression tests pass.
- **WP-01 evaluation math:** close-convention candle timestamps normalize to bar starts at the evidence boundary; chart and analysis share the UTC-daily benchmark grid; monthly/yearly chart labels pair with their filtered values; manifest availability matches renderer predicates; execution provenance supplies configured risk/exposure; annualization uses elapsed intervals; Monte Carlo drawdown is fractional peak-to-trough equity (AUD-01–04, -06, -08, -09). Tests and regression guards pass.

## Limitations and residual risk

- **AUD-12, -13, -33, -34, -35 / D4 model gate is resolved.** After the human approved the model edition and baseline revalidation (instruction `aproveproceed`, 2026-12-25), the corrections are frozen as `model:price-core@2026-12-25` with registry `2026-12-25.1`; the registry bumps the implementation revisions of the changed indicators/events and the model golden lock matches the new golden fixture digest. The accepted magnitude claim set was revalidated on the archived `model_validation` bundles and accepted as `MODEL-2026-12-25-01`, seeded by migration `0047` superseding `MODEL-2026-12-24-01`. The historical baseline rows and all earlier reports remain unchanged; no baseline was rewritten or invalidated.
- WP-04 behavior fixes and WP-07 evaluator changes have full fast-suite evidence but require human acceptance before merge; no out-of-sample or edge claim is made.
- The Postgres-only object-deletion/artifact-lock concurrency regression is compiled but needs a disposable `QR_TEST_DATABASE_URL` (composed tier) to execute; the in-memory lock and ordering tests passed.
- These are sequential AI role passes, not independent human review. The model golden fixture and lock were re-baselined against the archived validation bundles on 2026-12-25; the baseline acceptance was recorded by the human instruction `aproveproceed`.

## Verdict

**Pass** for the scoped WP-02 model edition/registry/baseline revalidation, WP-04 behavior contract fixes, and WP-07 evaluator fixes under the fast verification set and archived-bundle revalidation; no strategy edge or profitability claim is made.
