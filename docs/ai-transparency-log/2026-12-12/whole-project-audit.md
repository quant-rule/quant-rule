# AI Transparency Log — Whole-Project Audit

- Date: 2026-12-12 (UTC)
- Work item: whole-project audit, baseline `0b47a2b1`
- Tool: DeepSeek V4.1 Flash via OpenCode
- Boundary: read-only audit. The agent ran commands, read source, docs, tests,
  and contracts, and wrote the audit record and this log. It did not modify
  code, tests, configs, issues, or pull requests, and it did not commit.
- Intent: find current defects, contract drift, verification gaps, and
  documentation defects against the stated baseline without relying on earlier
  audit documents.

## Verification and evidence

- `tools/gate.sh` passed in full mode (exit 0).
- `qr-governance check --all` passed inside the gate.
- `cargo audit` reported no vulnerability and five allowed yanked-crate
  warnings.
- `cd apps/web && bun run check` passed with 0 errors and 0 warnings.
- `cd apps/web && bun test` failed: 329 pass, 1 fail. The failure is
  `apps/web/src/lib/labels.test.ts:44`, which expects 150 events and receives
  158. The indicator assertion on line 45 is also stale (49 vs 52).
- `cd apps/web && bun run build` passed with one chunk-size warning.
- `cd apps/web && bun run e2e` passed 181 tests with 1 skipped on Chromium.
- The extended event fixture was counted with `awk`: codes 151–155 have
  records; 156–158 have none.
- The risk-event row tests were run directly and pass; inspection shows they
  assert a single-bar emission, not causality, determinism, or a numeric golden.
- The model report filter and the summary/JSON writers were read directly:
  the event total is built from `source_code < 19`, which is 25 of 158
  registered events.
- The registry was counted with `jq`: 158 events and 52 indicators.

## Learning

- The most consequential current failure is a copied count in a web unit test,
  not a product-logic failure. It shows why generated data should not be
  duplicated as literals in tests.
- The flat model report deliberately keeps a v4 core event domain, but its
  public `total` field and artifact documentation do not say so. The report is
  therefore misleading after the extended-event growth.
- The verification manifest maps properties to test names; the checker proves
  the names exist, not that the tests exercise the property. The new risk events
  expose that gap, including an empty golden fixture for 156–158.
- No remediation was attempted. The audit stops at the Planner gate, as the
  workflow requires.
- No credentials or sensitive values were read or recorded. The audit did not
  inspect the ignored local `secrets/` or `pki/` directories.
