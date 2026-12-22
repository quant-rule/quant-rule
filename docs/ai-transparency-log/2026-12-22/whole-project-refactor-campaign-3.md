# AI Transparency Log — Whole-Project Refactor Campaign 3

- Date: 2026-12-22 (UTC)
- Tool: OpenCode agent (DeepSeek V4.1 Flash 1214)
- Plan: [whole-project-refactor-campaign-3.md](../../execution-plans/2026-12-22/whole-project-refactor-campaign-3.md)
- Assessment: [whole-project-refactor.md](../../refactors/2026-12-22/whole-project-refactor.md)

## Intent and boundary

Run campaign 3 of the 2026-12-22 whole-project refactor assessment: add missing rationale comments to lint allowances (`REF-2026-12-22-10`), move the service client configuration-error mapping into `quantrule-runtime` (`REF-2026-12-22-11`), and replace the repeated browser store generation/reset/stale-response guard with one scoped-store helper (`REF-2026-12-22-12`). The work is behavior-neutral: no command, response, artifact, startup error, browser flow, schema, API, dependency, fixture, or generated contract changes.

## Work performed

- Added adjacent rationale comments to the uncommented `#[allow]` attributes and doc-only too-many-arguments sites; the source scan now reports zero uncommented attributes.
- Added `client_config_error` in `crates/quantrule-runtime/src/error.rs` and replaced the five binary copies; added three runtime mapping tests and updated the worker source guard to expect the shared helper.
- Added `createScopedStore` in `apps/web/src/lib/scopedStore.ts` and migrated `configs`, `datasets`, `packs`, `runs`, and `signals`; added two helper unit tests.

## Verification and evidence

- `cargo test -p quantrule-runtime`: 185 lib tests plus integration suites passed (including the three new mapping tests).
- `cargo test -p quantrule-backtest-service --test worker source::the_worker_has_no_in_process_backtest_fast_path`: passed.
- `cargo clippy --workspace --all-targets -- -D warnings`: passed.
- `cd apps/web && bun run check`: 0 errors, 0 warnings.
- `cd apps/web && bun test`: 353 passed, 0 failed across 58 files.
- `cd apps/web && bun run build`: passed.
- `cd apps/web && bun run e2e -- e2e/profile-scope.e2e.ts`: 14 chromium tests passed.
- Full post-change `tools/gate.sh`: exit 0 (`gate passed: full`); 229 test-result groups, 4,889 passed, 59 ignored, 0 failed; `governance check ok`; browser 353 tests across 58 files, 0 failed; fmt, clippy `-D warnings`, rustdoc `-D warnings`, and build passed. Post-change Rust inventory: 4,948 tests (+3 runtime mapping tests); fixture manifest `99b9c2cc2359d448a8f49ca1b90bcd0da17c9cb74d06baa7d92e9bd408bca144` and shell-help SHA-256 `7c5d19e8f71bebf79d8735d67546df6848ef8ed7df56574a5580420a99fb797c` unchanged.

## Learning

- Campaign 2 is merged (PR #1816) and its findings are `Refactored` pending independent verification; campaign 3 is the next bounded three-cycle seam.
- The assessment's allow-attribute list includes one inline test helper in `events/extended/families.rs`; it gets a rationale comment so the source scan reports zero uncommented attributes. The inline test helper in `events/signal/tests.rs` and the `excessive_precision` attribute also carry adjacent rationale so a source scan reports zero uncommented attributes.
- Runtime client errors carry their service; deriving the `QR_*_URL` name from the error removes the five differing binary helpers while preserving the exact `ConfigError` fields. The worker source guard (`crates/quantrule-backtest-service/tests/worker/source.rs`) asserted the old helper name; it was updated to expect `client_config_error` rather than weakened, because the old literal no longer exists after the extraction.
- The browser stores' duplicate guard is plain TypeScript; a callback-based helper stays unit-testable with Bun while the store keeps Svelte `$state`. `profile-scope.e2e.ts` passed all 14 tests against the migrated stores.
- Adding the runtime mapping tests and browser helper tests increases the inventory (4,948 Rust tests, 353 browser tests); no existing test was removed.
