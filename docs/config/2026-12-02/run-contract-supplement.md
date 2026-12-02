# Run Contract Supplement — Holdout, History, Validation, and Distributed Execution

This file carries the long-form run-contract sections that are not needed on
every read. The current run identity, manifest, execution flow, baselines, and
invalidation policy remain in [run-contract.md](../../workflows/run-contract.md).

## Holdout access rule

`portfolio_holdout` is the final out-of-sample window. It is opened once for the
reset.

- Only a `PORTFOLIO` run with `partition: portfolio_holdout` may set
  `holdout_access: final`.
- Every other partition must set `holdout_access: none`. The validator refuses a
  development or strategy validation run that declares `final`.
- The run config must match the declared partition. A config that reads the
  holdout window under a development partition is a contract breach and
  invalidates the run.
- The candidate is frozen before the access. No threshold, cost, split, or
  criterion may change after the holdout result is seen.
- A byte-identical rerun for determinism verification is allowed and recorded. A
  rerun with a changed config is a new candidate, not another holdout access.
- If the holdout fails, no portfolio baseline is accepted. The 2025 window is
  not reused to tune a later candidate; a new hypothesis needs a new holdout
  window and a new human decision.

Every holdout access is recorded in the manifest and in the decision note.

The evidence service records each gated access in `research.partition_access`.
A validation key is the hypothesis text; the holdout key is `holdout`, so a new
hypothesis cannot open the 2025 window twice. The first create claims index 1
and a later create returns `research.conflict`; a byte-identical rerun returns
the first record. A `NewHypothesis` decision on the run that consumed the access
writes the next index, which the next create claims once. A declared `from` or
`to` must be covered by the dataset the run reads, or the create is refused.


## Historical v2 layout and tooling

The v2 contract wrote a manifest and copied config into a local folder under
`data/improvement/<YYYY-MM-DD>/<RUN-ID>/`, with `review.md`, `decision.md`, and a
generated index. That layout, the `tools/improvement/` Python validator and
run-store scripts, and the v2 manifest with `run_config`, `strategy_config`,
`qualification_criteria`, and `output_root` paths are **historical**. They are
recoverable from Git history only, to reproduce pre-v3 records. A v3 record does not create a local
run folder, does not copy a config, and does not use `output_root`.

The committed `docs/improvement/` files remain durable history. Do not import a
pre-reset experiment record, a historical audit, or a v2 folder as a v3 run.

## Validation before a run is accepted

1. The v3 manifest validates and the pre-registration exists once.
2. The improvement id, tier, changed/frozen split, partition, and holdout
   declaration agree.
3. `data_version`, `config_id`, and `criteria_id` are gateway references, not
   paths; a strategy or portfolio run has a criteria reference.
4. The pipeline run is linked once; the canonical digest is recorded once before
   an accepted decision.
5. The partition matches the tier; a holdout run declares `final`.
6. A rerun with the same inputs produces a byte-identical canonical digest.
7. The review compares against the declared baseline and names the costs,
   sample, stability, and limitations.
8. The human decision is recorded once with a non-empty note; an accepted
   decision carries the digest, and a non-accepted decision may omit it.
9. The committed baseline and invalidation registries agree with the evidence
   rows; a disagreement is resolved by a new human decision, not a rewrite.


## Distributed execution — v0.9.0 (prepared as v1.0.0)

An **improvement run** is a governed research record. A **run** is one execution of the
pipeline. The compound term is always written in full; a bare "run" always means
the pipeline execution.

From the distributed release (v0.9.0, prepared as v1.0.0) an improvement run is
produced by submitting a pipeline run:

| Field | Source |
|---|---|
| `run_id` | `sha256(data_version ‖ config_hash ‖ model_version ‖ image_digest)` |
| `data_version` | returned by the dataset upload |
| `config_hash` | computed by the data service: SHA-256 over the run, data, model, execution, portfolio, and optional strategy file bytes in that order, each followed by a NUL |
| `image_digest` | reported by `/health` and recorded in provenance |
| `canonical_digest` | returned by `GET /runs/{id}/digest` |

The v3 manifest keeps the hypothesis, tier, partition, changed/frozen split,
green criteria, references, seed, and stop rule. It carries no local artifact
path and no model measurement.

Reproducing a recorded improvement run requires the same `data_version`, the same
`config_hash`, and the same `image_digest`. A different image digest is a
different execution, even when the canonical digest matches; record it.
