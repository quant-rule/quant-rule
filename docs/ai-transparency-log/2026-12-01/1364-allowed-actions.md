# AI Transparency Log — Server Action Availability

- Date: 2026-12-01 (UTC)
- Tool: OpenCode, DeepSeek V4.1 Flash 1017
- Work item: #1364 (server action availability and contract hash)
- Plan: [`docs/execution-plans/2026-12-01/1357-strict-client-parity.md`](../../execution-plans/2026-12-01/1357-strict-client-parity.md)
- Base: `main` at `aab77e2a`

## Intent and boundary

Populate `allowed_actions` on the record responses each owning service returns,
using the view types added by #1359. The list is computed at the route boundary
from the state the route already enforces. The change touches the evidence, data,
and simulation services only; it does not change a route path, method, request
body, existing field, or existing JSON value. No schema migration, no dependency,
and no Python are added.

The `/version` contract hash from #1360 is not on `main` in this branch, so
`VersionInfo::current` is unchanged and the hash wiring remains pending #1360.

## Verification and evidence

- `cargo fmt --all -- --check` — clean.
- `cargo test -p quantrule-evidence-service -p quantrule-backtest-service -p quantrule-data-service -p quantrule-simulation-service` — see the PR table for the observed counts.
- `cargo clippy -p quantrule-evidence-service -p quantrule-backtest-service -p quantrule-data-service -p quantrule-simulation-service --all-targets -- -D warnings` — clean.
- The action modules unit-test every state in the matrix and serialize the list
  to the expected tokens; route tests assert the serialized response for each
  record family.

## Learning, including rejected or corrected suggestions

- `RunDetail` and `ImprovementRunDetail` carry no profile-scoped archive marker,
  so `archive`/`erase` cannot be computed from the detail record. The issue's
  stop condition forbids adding a new read, so the detail views publish
  `cancel`/`fetch` and `submit`/`decide`/`compare`, and the summary views that
  the history rows consume publish `archive`/`erase`. A targeted store read or a
  detail field remains an open decision for #1364.
- Reading the archive marker with the existing `list_including_archived` would
  have avoided a new store method but scans every row for one flag on each
  detail request; rejected as a performance defect, not a correctness fix.
- The in-memory run history list never attached `archived_at` to its summary: it
  looked the submission up with the wrong map key. The archive action depended on
  it, so the one-line fix is included with a regression assertion in the
  retention test. The Postgres implementation already returned the marker.
- The run `erase` action mirrors the erase route's protection: only an archived
  failed or cancelled run is erasable. Publishing `erase` for an archived
  succeeded run would enable a control the server refuses.
- The improvement `decide` action is published only for `submitted`, not for
  every non-decided state, because the decision route refuses a `created`
  record with a conflict.
