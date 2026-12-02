# ADR-1415: Read-only programme and charter context

- Date: 2026-12-02
- Status: Accepted
- Issue: [#1415](https://github.com/quant-rule/quant-rule/issues/1415)
- Supersedes: the `#1401` placeholder decision

## Context

A research result is only meaningful inside the programme that produced it: the
premise, the pre-registered cells, the frozen inputs, the partitions, the budget,
and whether the holdout was opened. That context lived in Markdown charters,
which the services cannot parse without rendering words and drifting from the
human-owned document.

## Decision

Add `data/programme/programme.json` as the machine-readable programme record and
serve it read-only through the evidence service at `GET /programme`. The
evidence service embeds the record in its binary, so a service never reads a
filesystem path and a release carries the exact context it serves. The route
composes links to the profile's improvement runs and accepted baselines from the
research ledger; the record itself carries no run payload.

The Markdown charter remains the human-owned document. The JSON carries the same
premise, economic rationale, tier, frozen inputs, partitions, budget, cells,
charter path, and ADR path. Adding a programme is a new record and a release,
not a client-side composition.

The browser and the shell render the same record and links. Neither computes a
metric, evaluates a criterion, or changes a model or strategy value.

## Consequences

- The programme context is deterministic and testable against one JSON schema.
- The record is read-only; a programme change is a human-owned document and a
  new record, not a mutation endpoint.
- Links are profile-scoped and may be empty when the profile has no matching
  research rows.
- A markdown-only programme without a JSON record is not visible to the clients;
  the record is the contract.
- No dependency, no migration, and no signal-path change.
