# Checkpoint B — Operating Model and Feedback

## Spoken script (about 3 minutes)

My main uncertainty is whether a rule-based edge exists at all. No lifecycle
removes that uncertainty; only disciplined experiments measure it. The user is
one researcher who must defend a result months later, and the value is a
reproducible bundle.

I use an iterative, incremental lifecycle with pre-registered increments. The
platform may iterate freely; a hypothesis may not. Each increment is a frozen
run: hypothesis, data version, costs, and green criteria are recorded before
execution. The platform is built in small units, one issue with one observable
acceptance criterion; a unit that grows past one deliverable is split. Done
means the gate passes, the change is merged, and the evidence is recorded.

One item starts when I write one sentence and one rule. I accept the premise.
Before the run, a human reviewer checks the data version, costs, and green
criteria. No run starts before that record exists. The run is unattended: the
worker executes the frozen config and the run record is the truth. The longest
wait is the run; that wait is intentional because the work is CPU-bound batch
work, not an interactive UI action.

Review is mine. I read the bundle and the digest. A Quant Validator joins when
model or strategy behavior changes. The decision is mine too: accept, revise,
or stop. A change after the run is a new pre-registration, not an edit.

Feedback comes from the reviewer and can change that decision. It arrives
before the config is frozen, while code can still be revised. After the run, a
change is a new record. The review rule is set before work: review the diff and
run the gate. A red gate or a review comment blocks the merge. The review
happens before the next hypothesis.

The course baseline release is v2.6.0 (living release v2.8.0). The pipeline, the bundle contract, the gate, and
the distributed run lifecycle are observed; the seven-service stack, 111-command
config surface, and browser/shell parity are current. Two equivalent runs on
the release host are the reproducibility check; the next hypothesis is
proposed, not yet run. The unknown is whether any rule survives out-of-sample.
A second-day and second-machine rerun remain reviewer-executed.

What would make me revise the method? A run that cannot be reproduced from its
own provenance, or a platform change that forces a completed hypothesis to be
rerun under new costs. Either stops feature work until the evidence chain is
fixed.

## Methodology decision record

- **Context:** QuantRule research on rule-based OHLCV evidence for individual
  researchers; the product value (reproducible evidence) is established, while
  the research question (does an edge exist) remains uncertain.
- **Dominant uncertainty:** whether a rule-based hypothesis survives costs and
  out-of-sample testing; the platform implementation uncertainty is lower.
- **Lifecycle chosen:** iterative, incremental development with pre-registered
  frozen hypothesis increments; platform changes and hypothesis experiments are
  separate work items.
- **Why this lifecycle:** it protects the evidence chain while allowing the
  platform to evolve incrementally; a single big design would delay feedback
  and mix implementation changes with hypothesis changes.
- **Feedback timing:** review before freeze; the run is unattended; review after
  the run changes the decision, not the frozen record.
- **Evidence:** the gate, run contract, and baseline release v2.6.0 records; the current
  test inventory lists every test case at this snapshot.
- **Limit:** the method cannot prove an edge; it can only make a test
  reproducible and prevent silent changes.
- **Revisit:** when a run cannot be reproduced from provenance, or a platform
  change forces a completed hypothesis to be rerun under new costs.
- **Owner:** Santiago Rojas (human decision owner).

## Evidence appendix

### One item, stage by stage

| Stage | What happens | Who checks or decides | Waits on |
|---|---|---|---|
| Hypothesis | one sentence and one rule | I write it; I accept the premise | the human |
| Pre-registration | data version, costs, green criteria | a human reviewer; no run before the record | review |
| Run | frozen config; unattended worker | worker and orchestrator; the run record is truth | the machine |
| Review | bundle and digest | me; a Quant Validator if behavior changed | the human |
| Decision | accept, revise, or stop | me; a change is a new record | the review |

Unit: one issue with one observable acceptance criterion. Done: the gate
passes, the change is merged, and the evidence is recorded. If a unit grows past
one deliverable, it is split. The review rule is set before work: review the
diff and run the gate (`cargo fmt --check`, `cargo clippy --all-targets -- -D
warnings`, `cargo test`, rustdoc, and the governance checks). A red gate or a
review comment blocks the merge.

### Observed, proposed, unknown

| Status | What |
|---|---|
| Observed | the pipeline, bundle contract, gate, and distributed run lifecycle; seven services, browser + CLI on `quantrule.api/v1`; v2.6.0 release note records the full gate, release workflow, composed tier, staging digest, SBOM, and CVE gate |
| Proposed | the next hypothesis uses the same frozen-run path |
| Unknown | whether any rule survives out-of-sample; a second-day and second-machine rerun remain reviewer-executed |

Links: [baseline release note](../../../releases/2026-12-31/v2.6.0.md),
[release map](../../../releases/README.md),
[run contract](../../../workflows/run-contract.md),
[improvement workflow](../../../workflows/improvement-workflow.md),
[test inventory](../test-inventory.md).
