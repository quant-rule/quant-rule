# AI Transparency Log — #1455 Accounts Closure

- Date: 2026-12-04 (UTC)
- Tool: OpenCode / DeepSeek V4.1 Flash
- Work item: #1455
- Execution plan: `docs/execution-plans/2026-12-04/1455-accounts-closure.md`

## Intent and boundary

The human approved closing every remaining gap in the #1438 plan. AI performed
the code, tests, documentation, and release preparation. The tag, independent
security acceptance, and residual-risk decision remain human gates. The security
pass is a sequential role pass by the same agent; no independent review is
claimed.

## Implemented

- `research.outbox` plus migration 32; decision writes its intent in the same
  transaction; a publisher drains it; the direct publish is removed.
- `RunStore::submitters`, an internal evidence route, and gateway fan-out to
  every profile that submitted a shared run.
- Test-only ownership bypass, legacy identity preservation, expanded route
  matrix, HTTPS cookie, and research outbox tests.
- Stale single-principal documentation corrected.
- Version 1.9.0, changelog section, and a prepared release note.

## Verification and learning

- Full gate: passed, exit 0; CI-grade Rust, docs, clippy, and governance checks.
- Accounts stack: clean start, product `1.9.0`, seed and smoke 17/17.
- Composed tier with a legacy agent token: queue isolation, 15 Postgres targets,
  v4 digest `sha256:d15bc64f…`, v5 digest `sha256:312e5ab0…`.
- Browser: fixture e2e and the live Alice/Bob two-context test passed.
- Gateway accounts tests: 14 passed, including the expanded route matrix,
  HTTPS cookie, legacy identity, and ownership mutation.
- Live shared-run fan-out: legacy and alice submitted the same two runs; Mailpit
  received one result email for each user and each run (four messages), and the
  email log recorded four sent rows.
- `research.outbox` exists on the live stack; the decision unit test writes one
  intent and publishes once.
- The earlier checklist found that a green unit test can still miss a real route
  or release gate; the mutation, full-matrix, and release checks are the
  correction.

## Independent review

A separate read-only subagent reviewed the closure. It found two Major issues:
the retry kept the old email id, and any submitter could cancel a shared run.
Both were fixed with tests. It also found prefix-based origin validation, owner
metadata disclosure, stale contract/manual text, and an unsalted short-code hash.
The first four were fixed; the short-code hash and the listed residual risks need
human acceptance. No Critical finding was reported.

## Follow-up

Tag creation, residual-risk acceptance, and final human acceptance remain human
decisions.
