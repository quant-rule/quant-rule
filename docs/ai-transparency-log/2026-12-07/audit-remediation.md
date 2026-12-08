# AI Transparency Log — Audit Remediation Plan 2026-12-07

- Date: 2026-12-07 (UTC)
- Tool: OpenCode agent, DeepSeek V4.1 Flash 1017
- Work item: `docs/execution-plans/2026-12-07/audit-remediation.md`
- Intent: turn the approved full-project audit into a reviewable remediation
  plan without implementing any finding before human approval.
- Boundary: read the audit and the current code; write the plan and this log;
  no code, test, migration, issue, or pull request change.

## What was done

- Grouped the 33 audit findings into six remediation phases: evidence fencing
  and visibility, data identity and config bundles, model values, clients,
  security checker, and records.
- Mapped every finding to a phase, a proposed issue/PR, and a verification row.
- Named the required roles: Quant Researcher/Developer/Validator for the model
  behavior changes, Security for the checker and destructive-action changes,
  and Test/Code Reviewer for every phase.
- Chose the audit's recommended option for each Critical/Major finding unless
  the plan states otherwise, and recorded the migration and rollback risks.
- R5: extended the private-key checker to match any PEM `BEGIN … PRIVATE KEY`
  header (OpenSSH, encrypted PKCS#8, SSH2), added `.ppk` and `.p8` extensions,
  and added a reviewed documentation allowlist for the security contract and
  the audit record. Added four checker tests and a changelog entry.
- Verified R5: `cargo test -p quantrule-governance private_keys` passed 4 tests;
  the OpenSSH temp-root fixture now fails the checker; `tools/gate.sh` passed;
  `qr-governance check --all` passed.
- R1b: failed and cancelled runs now clear `digest`; their artifact rows are
  retained for retention cleanup, but the digest and artifact routes refuse a
  non-succeeded run. The finalizer and memory store clear the digest on failure.
  Updated the lifecycle and digest-mismatch tests.
- Verified R1b: the lifecycle test and digest-mismatch test passed; the failed
  record has no digest, its artifact route is 404, and the retention erase test
  still removes the retained blob.
- R1c: stage retention now re-checks the live stage row before removing a
  manifest; if any stage in the expiry batch is live (re-created or cited), it
  leaves the batch's blobs for the next pass. Added a re-create retention test.
- Verified R1c: the re-create test passed; the full gate passed.
- R1a: added a durable `runs.run_lease_epochs` tombstone, a claim transaction
  that chooses a term above the live row and the tombstone, and a matching
  in-memory epoch. Erase leaves the tombstone, so a re-created content id starts
  above every stale attempt. Added migration `0033`, the ledger entry, and the
  memory re-create test.
- Verified R1a: the re-created run claims term 2 and a stale term-1 fail is a
  no-op; the full gate passed.
- R2a: normalized signed-zero volume in `Candle::new` and `canonical_line`, so
  `0` and `-0` share one data identity. Added the unit test.
- R2b: keyed config bundles by the full SHA-256 (migration `0011` plus ledger
  entry), made the memory and Postgres inserts insert-only with a byte
  comparison, and made the worker recompute the bundle identity from the
  received files before executing. Added the short-id collision, changed-bundle
  refusal, and worker re-hash tests.
- R3: replaced bare `signum()` with the kernel `sign` in every model direction;
  guarded the `rvol_ratio` denominator; enabled MACD in the default config;
  made spec v2 reject `readings.extended` and the registry-fixed fields;
  emitted both `signal.extreme_new` sides on an outside bar; required a
  previous inside close for the value-area break; published panel breadth
  without the own return; made zero-range money flow unavailable; rebuilt the
  EMA pairs from a reading override; added a retest row test and pointed the
  verification matrix at it. Corrected the published divergence formula to the
  `p±w` window. Regenerated the two affected model fixtures deliberately.
- R4: preserved the gateway code after retried 503s; remounted the simulation
  detail on an id change; bound the pack detail to the record route; guarded
  malformed percent escapes; added typed erase confirmation for research runs;
  cleared Research/Packs/Operations local state on a profile switch; published
  `links.iterations_used` and kept the over-cap state; sorted datasets and packs
  by the contract key; added options to every completion script; guarded stale
  dataset opens; clamped run-watch inputs to the contract bounds; and named
  `client_contract` in the `version` output contract.
- R6a: added `tools/quorum_composed.sh` and invoked it from the composed tier;
  added `QUANTRULE_QUORUM_CHECK`.
- R6b: merged the duplicate changelog headings, distinguished the current
  98-command tree from the 92 commands shipped in v1.9.3, and updated the tools
  README composed row.
- Verified: `cargo test -p quantrule-api -p quantrule-app
  -p quantrule-data-service -p quantrule-backtest-service` passed; the model
  suite, the shell suite, `qr-governance contract check`, `qr-governance check
  --all`, `bun run check`, and `bun test` passed. `tools/quorum_composed.sh`
  passed against a disposable RabbitMQ. The full gate is rerun at closure.

## What was not done

- No commit, pull request, migration, or release was created.
- The quorum/DLQ integration test was run against a disposable RabbitMQ and
  passed. The full Compose stack, Postgres, multi-host, and HA tiers were not
  run in this environment; those remain release-host checks.
- No browser E2E run was possible without the Playwright browser binaries; the
  web type check and unit suite passed, and the affected behavior has unit
  coverage where it is pure.
- The Quant Validator pass is recorded in
  [`docs/reports/2026-12-07/audit-remediation-model-validation.md`](../../reports/2026-12-07/audit-remediation-model-validation.md).
  It is a sequential AI pass, not an independent reviewer.

## Learning and uncertainty

- The lease and config-bundle fixes need migrations; the plan keeps them
  expand-only and reversible and does not delete legacy bytes before the new
  key is verified.
- The model fixes are correctness fixes, not new hypotheses, but they still
  change published model values; the Quant Validator reproduced the changed
  outputs and the two fixtures changed deliberately.
- AUD-29–AUD-33 all reproduced; the remaining risk is that the model fixture
  regeneration and the new row test are accepted as the new lock.
- Rejecting `readings.extended` in spec v2 is a deliberate contract tightening:
  the registry is the single authority, and the fixed extended defaults remain
  recorded in provenance. Existing research specs that set those fields are
  historical and are not silently reinterpreted.
- The plan was approved on 2026-12-07; the audit record moved to `Published`
  with the findings `Planned`, and R5 started.
