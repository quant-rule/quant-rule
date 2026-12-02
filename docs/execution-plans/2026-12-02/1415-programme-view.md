# Read-only Programme and Charter Context

- Status: **Verified** (human approved the read-only view on 2026-12-02)
- Issue: [#1415](https://github.com/quant-rule/quant-rule/issues/1415)
- Claim type: ADR (Architecture Decision)
- Workflow: [Requirements & Design](../../workflows/requirements-design.md) and [Execution Plan](../../workflows/execution-plan.md)
- AI log: [2026-12-02/1415-programme-view.md](../../ai-transparency-log/2026-12-02/1415-programme-view.md)

## Intent

Show the programme and charter context around a research result: premise,
economic rationale, tier, frozen inputs, partitions, budget, holdout state,
pre-registered cells, and links to the profile's runs and baselines.

## Scope

- `data/programme/programme.json` as the machine-readable record, embedded in the
  evidence service.
- `GET /programme` and the contract `programme` command/view.
- `ProgrammePanel.svelte` under the Research group.
- Shell output and browser screen, with profile-scoped run/baseline links.
- ADR, tests, docs, changelog, and AI log.

Non-goals: editing a programme, a generic programme registry, a new migration,
and any model/strategy/execution/portfolio value change.

## Decisions

| Decision | Choice | Consequence |
|---|---|---|
| Source | Embedded `data/programme/programme.json` | No filesystem path in a service; a release carries the record. |
| Markdown charter | Reference path only | The human-owned document stays authoritative; clients do not parse it. |
| Links | Research ledger query by tier | Profile-scoped and live; empty when no rows exist. |
| Holdout | Recorded string `closed`/`final` | The view shows state, not a permission. |
| Surface | `GET /programme` + `programme` command + screen | One read model for both clients. |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| P1 | Record schema | The embedded JSON parses and validates | Unit test | schema, premise, cells, partitions valid | Unit test: embedded record parses and validates | Pass | Implementation | 2026-12-02 |  |
| P2 | Route | `GET /programme` returns the record and profile links | Evidence route test | same record; links scoped | Evidence route test: record returned; run link present | Pass | Implementation | 2026-12-02 |  |
| P3 | Empty links | A new profile shows the record with empty links | Route test | empty runs/baselines | Route test: alpha profile links empty | Pass | Implementation | 2026-12-02 |  |
| P4 | Holdout | The budget holdout state is visible | Route/view test | `closed` | Route test: `holdout=closed` | Pass | Implementation | 2026-12-02 |  |
| P5 | Shell | `programme` prints the record and links | Shell test | text/JSON parity | Shell test: `programme` prints the record and links | Pass | Implementation | 2026-12-02 |  |
| P6 | Browser | Programme screen renders the record and links | Chromium/Firefox E2E | same values | Chromium/Firefox E2E: record, budget, cells, links, empty links | Pass | Implementation | 2026-12-02 |  |
| P7 | Contract/parity | Counts and view fixture update; both clients match | `contract check`; `client_parity` | pass | Contract 82/107; `client_parity` 4 passed | Pass | Implementation | 2026-12-02 |  |
| P8 | Full gate | The workspace gate passes | `tools/gate.sh` | `gate passed: full` | `tools/gate.sh`: `gate passed: full` | Pass | Implementation | 2026-12-02 |  |

## Risks and recovery

- The record is static; a programme change requires a new JSON and a release.
  That is the intended boundary, not a missing edit endpoint.
- Links are by tier, not by cell, because the summary row does not carry a
  partition; the UI still shows each run's state and timing. A future record may
  add a programme id to the manifest.
- The embedded record adds bytes to the evidence binary; it is small and
  deterministic.

## Stop conditions

- A programme edit or migration is requested; stop and ask.
- A model or strategy value would be read from the programme record; stop and
  route to the owning quant workflow.
