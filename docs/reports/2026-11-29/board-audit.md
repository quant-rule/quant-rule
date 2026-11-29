# Board Audit — 2026-11-29

- Date: 2026-11-29 (UTC)
- Scope: the `quant-rule` Project #1 board at programme closure
- Claim type: Behaviour Claim

## Counts

| Measure | Observed |
|---|---|
| Items | 1,268 |
| Status `Done` | 1,268 |
| `Item type` = `Issue` | 502 |
| `Item type` = `Pull request` | 740 |
| `Item type` missing at audit | 26 |
| `Item type` backfilled | 26 |
| `Item type` remaining exception | 0 |
| Open issues | 0 |
| Open pull requests | 0 |

All items are `Done`; no item is open or in review. No item was deleted,
archived, or moved by this closure.

## Defect and disposition

The board rule requires `Item type` on every item. Twenty-six historical items
lacked the field. The closure identified and backfilled all 26 after the
GraphQL rate limit cleared; there is no remaining item-type exception. No
status, date, or content was rewritten.

The `Claim Type` field is read by the project-sync script; the closure did not
rewrite a historical item into a claim it never carried. The undated, unlabelled
residue is visible in the `Missing claim type` view rather than silently filled.

## Project README

The board README now names `v1.6.3` as the final release and points at
[ADR-PC-001](../../adr/2026-11-29/1230-programme-boundary.md). The update was
applied through the project API after the rate limit cleared.
