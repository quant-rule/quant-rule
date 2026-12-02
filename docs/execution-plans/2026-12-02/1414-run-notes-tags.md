# Run Notes and Tags

- Status: **Verified** (human approved the full schema on 2026-12-02)
- Issue: [#1414](https://github.com/quant-rule/quant-rule/issues/1414)
- Claim type: Behaviour Claim
- AI log: [2026-12-02/1414-run-notes-tags.md](../../ai-transparency-log/2026-12-02/1414-run-notes-tags.md)
- Workflow: [Requirements & Design](../../workflows/requirements-design.md) and [Execution Plan](../../workflows/execution-plan.md)

## Intent

Let a trader record a durable note and tags on a run so a result can be recalled,
filtered, and explained later. The annotation is evidence about the run, not a
model reading: it never changes a model, strategy, execution, portfolio, or
analytics value.

## Current state

- `runs.runs` stores the run record; `runs.submissions` scopes it to a profile.
- The evidence service owns runs and serves `/runs/{id}`.
- The browser run detail and the shell `run status` read the run record but have
  no annotation surface.
- A run record is content-addressed and shared across profiles; an annotation is
  profile-owned and must not mutate the shared run.

## Scope

Included:

- A `runs.annotations` table with append-only version rows.
- `GET /runs/{id}/annotations` and `POST /runs/{id}/annotations`.
- Contract commands `run annotate` and `run annotations`.
- A run-detail notes/tags panel and the shell output.
- Profile scope, validation, history, tests, docs, changelog, and AI log.

Explicit non-goals:

- No note/tag filter on the run list in this leaf.
- No edit-in-place or delete; a correction is a new version.
- No change to the shared run row, run identity, or canonical digest.
- No model, strategy, execution, portfolio, or analytics change.

## Schema

`runs.annotations`:

| Column | Rule |
|---|---|
| `profile_id` | The authoring profile; part of the key. |
| `run_id` | References `runs.runs(run_id)` and cascades on run removal. |
| `version` | Starts at 1 and increases per `(profile_id, run_id)`. |
| `owner` | The authoring profile id; never the shared run owner. |
| `note` | Trimmed text, at most 4,000 characters. |
| `tags` | Normalized unique strings, at most 32 tags of at most 64 characters. |
| `created_at` | Server UTC timestamp; ordering key with `version`. |

Primary key `(profile_id, run_id, version)`. No update or delete path. The
latest version is the current annotation; the full list is the history. A
request must carry a non-empty note or at least one tag. The version allocation
is serialized per run with a Postgres advisory lock; the memory store uses the
same rule.

## Decisions

| Decision | Choice | Consequence |
|---|---|---|
| Storage | Separate append-only table | The shared run row and digest stay unchanged; annotations are profile-owned. |
| Versioning | `max(version)+1` under an advisory lock | History is deterministic; no update races. |
| Author | `profile_id`, not `runs.runs.owner` | The operator who wrote the note is recorded; the run owner is separate. |
| Tags | Comma-separated shell input; JSON array on the wire | One wire shape, a simple shell input, no repeatable-flag parser change. |
| Empty annotation | Refused | A version that says nothing is noise; a correction uses a non-empty note/tag. |
| Browser read | One list call | The panel shows the latest version and the history from one response. |

## Acceptance criteria

- A note and tags can be appended to a visible run and read back in both clients.
- The history is append-only, ordered, and profile-scoped.
- An unknown run, an empty annotation, an overlong note, too many tags, and an
  overlong tag are refused with a stable error.
- The shared run record, canonical digest, and every model/strategy value are
  unchanged.
- The full gate passes.

## Work breakdown

| Step | Work | Paths |
|---:|---|---|
| 1 | API types and validation | `crates/quantrule-api/src/annotation.rs` |
| 2 | Migration and annotation store | `crates/quantrule-evidence-service/migrations/0028_run_annotations.sql`, `src/annotations/` |
| 3 | Routes and service wiring | `src/routes/runs/annotations.rs`, `src/state.rs`, `src/main.rs` |
| 4 | Contract commands and views | `contracts/client-surface.json`, generated hosts |
| 5 | Shell commands and output | `crates/quantrule-shell/src/command/`, `output/` |
| 6 | Browser panel and transport | `apps/web/src/lib/runAnnotations.ts`, `RunAnnotations.svelte`, `RunDetail.svelte` |
| 7 | Tests and docs | evidence/shell/web/E2E, manual, changelog, AI log |

## Verification table

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | Append and read | A note/tag append returns 201 and the list returns it | Evidence route test | version 1, same note/tags | Evidence route test: 201 then list; version 1, trimmed note, sorted tags | Pass | Implementation | 2026-12-02 |  |
| V2 | Append-only history | Two appends produce versions 1 and 2; no update/delete path | Store/route test | ordered history | Evidence route test: versions 2 then 1; append-only store | Pass | Implementation | 2026-12-02 |  |
| V3 | Profile scope | Another profile sees no versions for the run | Route test | empty list | Route test: another profile gets `run.not_found` | Pass | Implementation | 2026-12-02 |  |
| V4 | Unknown run | An annotation on an invisible run is refused | Route test | `run.not_found` | Route test: unknown run returns `run.not_found` | Pass | Implementation | 2026-12-02 |  |
| V5 | Validation | Empty, long note, too many tags, and long tags are refused | Route/API test | stable error | Route/API tests: empty, 4,001-char note, too many tags, long tag refused | Pass | Implementation | 2026-12-02 |  |
| V6 | Shell | `run annotate` and `run annotations` print the version and history | Shell test | text/JSON parity | `cargo test -p quantrule-shell --test http_commands run_annotate`: 2 passed | Pass | Implementation | 2026-12-02 |  |
| V7 | Browser | Save, latest, history, and validation work in the run detail | Chromium/Firefox E2E | same values | Chromium/Firefox E2E: save, latest, history, empty disabled | Pass | Implementation | 2026-12-02 |  |
| V8 | Contract/parity | Counts and view fixture update; shell/browser views match | `contract check`; `client_parity` | pass | Contract 81/102; `client_parity` 4 passed | Pass | Implementation | 2026-12-02 |  |
| V9 | Full gate | The workspace gate passes | `tools/gate.sh` | `gate passed: full` | `tools/gate.sh`: `gate passed: full` on the final tree | Pass | Implementation | 2026-12-02 |  |

## Risks and recovery

- A migration adds a table only; no existing row is rewritten. A failed migration
  leaves the existing run schema intact.
- The advisory lock serializes writers for one run; a stuck transaction blocks
  only that run's annotation writes.
- The annotation timestamp is server-owned. It is control-plane metadata, not a
  model value, and is never part of the run canonical digest.
- A note is free text. It is rendered as text, never as HTML.

## Stop conditions

- A required run-record schema change appears; stop and ask.
- The migration needs a destructive step; stop and ask.
- A note/tag would influence a model or strategy decision; stop and route to the
  owning quant workflow.
