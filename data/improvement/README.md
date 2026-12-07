# Improvement runs

- Status: Historical local snapshot (v1/v2); current v3 runs live in the evidence service.
- Current record: [`docs/improvement/README.md`](../../docs/improvement/README.md) and [`docs/workflows/run-contract.md`](../../docs/workflows/run-contract.md)

This directory is the historical local store for v1/v2 improvement runs. Git
tracks this README only; manifests, configs, artifacts, and reviews stay on the
machine.

```text
data/improvement/
  index.json
  index.md
  <YYYY-MM-DD>/
    <RUN-ID>/
      manifest.json       the run contract, copied unchanged by the run adapter
      config/             copied run config and sibling JSON files
        sources.json      source paths and copy status
      artifacts/          shell bundles, then evidence.json
        model/
        strategy/
        execution/
        portfolio/
        analytical/
        evidence.json
      results.json        command, exit code, streams, artifact digests
      review.md           review template, verdict starts pending
      decision.md         decision template, verdict starts pending
```

## Run id

A run id is `MODEL-YYYY-MM-DD-NN`, `STRATEGY-YYYY-MM-DD-NN`, or
`PORTFOLIO-YYYY-MM-DD-NN`. The prefix names the tier the run changes. `NN` is a
two-digit sequence within that date and tier. The partition names come from
`data/partitions.json`.

A v1 manifest follows `quantrule.improvement-run/v1`; the later v2 contract is
also historical. `qr-governance improvement validate` reads these records for
historical reproduction. The changed tier must match the run tier and must not
appear in the frozen list. A development partition must record
`holdout_access: none`; `portfolio_holdout` must record `final`. A new run must
use the v3 `research create` path in the evidence service, not this folder.

## Lifecycle (historical v1/v2)

These steps reproduce a pre-v3 record.

1. `qr-governance improvement validate` accepts the manifest.
2. `qr-governance improvement run-current` refuses a non-empty run folder, copies provenance, runs the shell,
   and writes `results.json`.
3. `qr-governance improvement evidence` extracts the published numbers into `artifacts/evidence.json`.
4. The reviewer completes `review.md` and `decision.md`; the verdict starts as
   `pending` and is replaced deliberately.
5. `qr-governance improvement index` rebuilds `index.json` and `index.md` from the manifests.

## Index order

Rows sort by date directory, then tier (`model`, `strategy`, `portfolio`), then
run id. Both index files are generated from the same rows, so a rerun over the
same tree is byte-identical. The index never edits a manifest.

`docs/improvement/index.md` is the committed snapshot. `qr-governance improvement index` writes the local
`data/improvement/index.md`; copying the snapshot into `docs/` is a separate
committed step.
