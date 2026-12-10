# AI Transparency Log — Full Project Audit — 2026-12-10

- Date: 2026-12-10 (UTC)
- Tool: OpenCode coding agent (DeepSeek V4.1 Flash 1017)
- Work item: full project audit
- Audit record: [`docs/audits/2026-12-10/full-project-audit.md`](../../audits/2026-12-10/full-project-audit.md)
- Baseline: `79a51121da23a075801d3674e5be49cfc2abb8ac`

## Intent and boundary

The human requested a fresh full-project audit and explicitly excluded the old
audit records as input. The work was limited to read-only inspection and to
writing the audit record and this log. No code, test, issue, or pull request was
changed.

## Work performed

- Inspected the repository state, worktrees, crate graph, command contract,
  workflows, model/data/backtest code, service adapters, browser client, and
  deployment descriptors.
- Ran the full workspace gate, the browser check/test/build, the browser e2e
  suite, the port-parity tier, the composed tier against the already-running
  v1.9.7 stack, Compose validation, and Rust and Bun dependency audits.
- Used live shell reads against the running stack for event counts and artifact
  digest verification.
- Used direct inspection plus specialist sub-passes for security, model
  determinism, docs and recordkeeping, and client parity. The docs, security,
  model, and client passes returned findings; every recorded finding was then
  reproduced by code inspection or a local probe. The sub-passes are advisory,
  not independent human reviews.

## Verification and evidence

The audit record contains the commands and observed results. The principal
evidence is:

- `tools/gate.sh`: 4,050 tests passed, 0 failed, 53 opt-in ignored; formatting,
  clippy, rustdoc, and governance checks passed.
- Web: 303 unit tests passed; 171 e2e tests passed, 1 skipped; production build
  completed.
- Port parity: `governance check ok`.
- Composed tier: gateway healthy, queue isolation, quorum/DLQ, v4/v5 parity.
- `cargo audit` and `bun audit`: 0 advisories.
- Live model evidence: 411/730 code-110 events and 730/730 code-83 events on the
  30-day BTC hourly series.
- The same-bar bracket test
  `the_position_bracket_is_live_when_ohlc_cannot_order_the_entry_bar` passes and
  asserts an entry and a stop on one bar.
- A read-only probe under `/tmp/opencode/audit-probe` produced
  `snapshot event codes: [8, 97]` and a code-135 condition returning `Hold` on
  a feed without the event.
- `.dockerignore`, the gateway auth queries, and the upload ingest path were
  read directly; the retention query search found no runtime delete.

## Learning

- The security pass found four material gaps that are independent of the model:
  secret/PKI files in the Docker context, non-atomic sign-in limits, unbounded
  auth tables, and multi-copy upload ingestion. Each was confirmed in code.
- The client pass found a browser-only simulation review, a false agreement
  message with zero matched pairs, a reference-blind config diff, and a parity
  test whose title overstates its coverage. Each was confirmed in the current
  browser source.
- The pattern and gap findings are behavior defects, not merely missing tests:
  the live event counts and the detector code agree on why they occur.
- The documentation findings were accepted only after the tag, changelog, file
  count, and diff were reproduced. A subagent claim that AGENTS.md omitted
  Simulation Research and Execution Plan was rejected after checking the line;
  the actual omission is Full-Run.
- A high `level.test` rate was recorded as an observation, not a finding,
  because the formula and claim are consistent and the audit does not test
  trading hypotheses.
- The live stack is the v1.9.7 release image, not HEAD; the shell contract
  mismatch was treated as an expected reproduction limitation, not a defect.
- Multi-host and HA were not run and are recorded as `Unverified`.

## Proposed versus implemented

Proposed: the findings and remediation options in the audit, and the work
packages in the remediation plan. Implemented: the audit document, this log,
and the `Proposed` execution plan only. On 2026-12-10 the human approved
proceeding with the audit; the audit moved to `Published` and its findings to
`Triaged`, but no fix was implemented and no finding was moved to `Fixed` or
`Verified` during the audit pass. The implementation is recorded in the
[remediation log](full-project-audit-remediation.md).
