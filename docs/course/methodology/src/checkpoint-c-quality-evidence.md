# Checkpoint C — Quality and Residual Risk

## Spoken script

The risk that worries me most is look-ahead. A rule can look profitable because
it read a level before the level was confirmed. I track five risks: look-ahead,
non-determinism, silent artifact loss, a contract change that invalidates
recorded evidence, and a wrong input accepted as valid. The one that matters
most is look-ahead, because it can make a rule look profitable when it is not.
The control is availability bars and a causality test per event. The other four
risks have controls too: fixed accumulation order and sorted merges for
non-determinism; publish only after every hash verifies; versioned contracts and
immutable runs; strict config validation and cross-config checks. The non-test
control is contract versioning plus the review rule.

The behaviour I test is simple: an event appears only at or after the bar on
which it became knowable. I expect that appending later bars leaves every
earlier published value unchanged. In the current tree the causality and prefix
checks pass. The exact tests are in the appendix and the full test inventory
lists every test case. These are not coverage numbers. They are prefix checks
that would fail if a later bar changed an earlier value.

The limit is important. These checks prove the tested readings are causal. They
do not prove that a strategy built on top of them is causal. A strategy is a
separate rule and can still read a level before it is confirmed. The risk table
in the appendix names the residual for each risk.

Review kept the model output numeric and rejected labels at the service
boundary. The browser maps codes to words from one generated table, so two
clients cannot drift. That was the change the review deliberately kept. The
gate is the review control: a red gate blocks the change, and a review comment
blocks it too.

AI drafted architecture documents, tests, and work items. Each claim was
checked against code or the gate. I do not claim cross-machine determinism as
observed. The residual risk is that determinism is bounded to one machine until
a second machine runs the verification procedure. The shard-invariance tests
show the same digest with one pass and four shards, reversed order, and an
unsorted-merge counterexample. That proves digest invariance, not throughput.
The next step is to measure cross-machine determinism and throughput at scale.

## Evidence appendix

### Five risks — Risk / Control / Effort / Residual risk

| Risk | Control | Effort | Residual risk |
|---|---|---|---|
| Look-ahead leaks into a rule | availability bars; a causality/prefix test per event; model contract | medium | a new reading can repeat a past mistake; a strategy rule must still be checked separately |
| Non-determinism across runs | fixed accumulation order; sorted merges; one canonical digest; golden fixtures | medium | equality across two CPUs is unproven; reviewer-executed |
| A run loses an artifact silently | publish only after every hash verifies; acquisition re-checks manifest and artifact hashes | medium | a failure during verification is not exercised in production traffic (there is no hosted production environment) |
| A change breaks recorded evidence | versioned contracts; immutable runs; release note and rollback record | low | a digest definition change invalidates old bundles; recorded as an expensive change |
| A wrong input is accepted as valid | strict config schema/cross-config validation; dataset upload header/size checks; rejection codes | medium | a valid config can still be a bad hypothesis |

The **non-test control** is contract versioning plus the review rule; the
security and review controls are recorded in
[`security-self-check.md`](security-self-check.md).

### One behaviour — executable evidence

- **Risk:** look-ahead. An event must appear only at or after the bar on which
  it became knowable.
- **Expected:** appending later bars leaves every earlier published value
  unchanged.
- **Observed:** the causality and prefix tests pass in the current tree:
  - `crates/quantrule-model/tests/hardening.rs`:
    `every_prefix_keeps_the_output_lengths_and_ranges`
  - `crates/quantrule-model/tests/progression_golden.rs`:
    `every_prefix_matches_the_full_series`
  - `cargo test -p quantrule-model`
  - the full gate (`tools/gate.sh`) passes on the current tree; the current
    release note records the release gate and the complete test inventory
    (5,551 Rust cases with 70 ignored listed separately, 404 Bun unit tests,
    250 Playwright e2e source titles) is in
    [`../test-inventory.md`](../test-inventory.md).
- **Limit:** the tests prove the tested readings are causal, not a strategy
  written on top of them.

### Review, AI use, residual risk

- **Review decision:** kept numeric model output; rejected labels at the service
  boundary; labels are a client mapping in `apps/web` and the generated client
  contract. The review rule is the gate plus a review comment; a red gate
  blocks the merge.
- **AI use:** AI drafted architecture documents, checkpoints, and work items;
  each claim was checked against code, a test, or the gate. Corrections and
  rejected options are in [`docs/ai-transparency-log/`](../../../ai-transparency-log/);
  see the course-methodology and `2027-01-01` logs.
- **Residual risk:** determinism is bounded to one machine until a second
  machine runs the verification procedure. Scale invariance proves digest
  invariance, not throughput. Next step: reviewer-executed cross-machine
  determinism and throughput measurement.

Links: [baseline release (v2.6.0)](../../../releases/2026-12-31/v2.6.0.md),
[test inventory](../test-inventory.md),
[security self-check](security-self-check.md),
[scale-invariance log](../../../ai-transparency-log/2026-11-14/664-scale-invariance.md),
[client contract](../../../architecture/client-conformance.md).
