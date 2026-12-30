# 7. Improvement

- Status: Current
- Audience: quant researcher pre-registering a hypothesis and recording the human decision

## Goal

Pre-register an improvement run before execution, submit its coupled run,
compare published numbers with a baseline, and record one explicit human
decision.

## Before you start

| Need | Value |
|---|---|
| Hypothesis | One falsifiable sentence, fixed before the run |
| Tier | `model`, `strategy`, or `portfolio` |
| Partition | A partition valid for the tier |
| Dataset and config | Both already exist in the profile |
| Criteria | Required for strategy and portfolio; optional for model |
| Green criteria | A structured JSON scorecard recorded in the manifest; legacy free-form objects are accepted but not scored |
| Code commit | The commit that will execute the run |
| Human | The person who owns the decision |

An improvement run is a coupled pipeline run. The config must carry a strategy; a model-tier
run still freezes strategy and portfolio. Stages are never research inputs.

## Steps

| # | Shell | Browser | Expect |
|---:|---|---|---|
| 1 | `quantrule research validate --tier model --hypothesis "a retest holds" --partition model_dev --data-version <data_version> --config <config_id> --green-criteria '{"criteria":[{"metric":"1m.coverage_share","operator":"gte","target":0.9,"unit":"ratio"}]}' --code-commit <commit>` | **Research** → Validate preflight | Four checks pass; config/dataset windows and costs match; no record is written |
| 2 | `quantrule research create --tier model --hypothesis "a retest holds" --partition model_dev --data-version <data_version> --config <config_id> --green-criteria '{"criteria":[{"metric":"1m.coverage_share","operator":"gte","target":0.9,"unit":"ratio"}]}' --code-commit <commit>` | Research → Create pre-registration | A server-assigned `improvement_id` and `state: created` |
| 3 | `quantrule research submit <improvement_id>` | Research → open the record → Submit pipeline run | `pipeline_run_id`, `state: submitted` |
| 4 | `quantrule research list --tier model` | Research → improvement table | One row per pre-registration |
| 5 | `quantrule research show <improvement_id>` | Research → record detail | State, manifest, run link, lazy digest, timestamps |
| 6 | `quantrule research compare <improvement_id> --baseline <baseline_id>` | Research → Compare with baseline | Candidate, baseline, delta, and an availability note |
| 7 | `quantrule research decide <improvement_id> --decision accepted --note "criteria passed" --confirm-consequence` | Research → Human decision → select, note, confirm → Record decision | One decision and, when accepted, one baseline row |
| 8 | `quantrule baseline list` | Research → Accepted baselines | Append-only baseline rows |
| 9 | `quantrule baseline show model` | Research → Baseline detail | The current ledger head baseline, or `research.not_found` (none for the current model edition) |
| 10 | `quantrule invalidation list` | Research → Invalidation tombstones | Append-only tombstones |

The only accepted model baseline, `MODEL-2026-12-25-01`, is historical for
`model:price-core@2026-12-25`; no baseline is accepted for the current
`model:price-core@2027-01-02` edition.

`research validate` is the read-only preflight. It applies the same config,
partition-window, manifest, and green-criteria rules as create, but allocates no
id and writes no record. The browser blocks create until the preflight passes
for the exact inputs. A `portfolio_holdout` partition needs `--confirm-holdout`
in the shell and the holdout checkbox in the browser.

`research create` always assigns a new id. A repeated public create is a new
pre-registration; only an internal same-id create is idempotent. The manifest is
immutable after creation.

## The v3 manifest

| Field | Rule |
|---|---|
| `tier` | The changed tier |
| `changed` | The tier under test |
| `frozen` | The remaining engines, fixed before the run |
| `partition` | The named development, validation, or holdout partition |
| `data_version`, `config_id` | References, never payloads |
| `criteria_id` | Required for strategy and portfolio |
| `green_criteria` | The human-owned pass rule |
| `code_commit` | The commit to reproduce |
| `seed` | Recorded for any seeded work |
| `baseline` | Optional comparison baseline |

The manifest records references and decisions. It does not carry a reading, a
decision row, or an artifact.

## Two-step link and decision rules

| Stage | Rule |
|---|---|
| Submit | Links one pipeline run and refuses a second submit |
| Digest | Linked when the run succeeds, not at submission; `research show` can refresh it |
| Accepted decision | Requires a succeeded run, canonical digest, and `--confirm-consequence`; the browser form starts empty and asks for the confirmation |
| Rejected, no-edge, new-hypothesis, invalidated | May be recorded without a digest |
| Second decision | Refused with `research.conflict` |
| Accepted | Appends one baseline row in the decision transaction |
| Invalidated | Appends one invalidation tombstone |

The product command path has no automatic loop: nothing submits a run,
compares it, or accepts a decision on its own. An agent operator may run an
approved, bounded autonomous campaign, but it never promotes to validation or
accepts a baseline. The human owns the decision, and the note is required.

## What you see

| Field | Meaning |
|---|---|
| `improvement_id` | Server-assigned pre-registration id |
| `state` | `created`, `submitted`, or `decided` |
| `decision` | The recorded human decision, or `—` |
| `pipeline_run_id` | The one coupled run linked at submit |
| `canonical_digest` | The succeeded run's digest, or `—` |
| Comparison | Published coverage or portfolio metrics; never recomputed |
| Baseline row | Accepted tier, run, scope, supersession, and date |
| Invalidation row | Removed scope, date, commit, reason, and supersession |

Seeded historical baselines have no pipeline run, so their comparison values are
unavailable. That is a recorded limitation, not a zero.

## What it proves

**Governed evidence.** The improvement run proves a hypothesis was fixed before
execution, its coupled run is linked, and a human recorded the decision against
published numbers. The baseline is accepted evidence; a stage artifact remains
diagnostic and is never a baseline.

The committed `docs/improvement/` index and baseline registry are historical
records. A `quantrule.run/v2` record there is not runnable through the current
v3 research ledger. `research list`, `baseline list`, and `invalidation list`
are the current read paths; a seeded historical baseline is comparison context,
not a run you can replay.

## Failure

| Code or symptom | Cause | Next action |
|---|---|---|
| `research.not_found` | Unknown improvement id or tier baseline | Re-read `research list` or `baseline list` |
| `research.invalid` | Bad manifest, partition, config, dataset, criteria, or note | Read the message; fix the pre-registration |
| `research.conflict` | Duplicate submit/decision, or accepted without a succeeded digest | Read the record; wait for the run or use a non-accepted decision |
| `config.invalid` | The config is invalid or not coupled | Fix the config; a model-only config is refused |
| `run.not_found` | The linked run is missing | Re-submit only when the record is still `created` |
| `stage.not_found` | A stage artifact was offered as a run | Use the coupled run; a stage is never a research input |
| `service.unavailable` | A required service is down | Read `health`; stop |

## Related

- [Backtest](06-backtest.md)
- [Operations](08-operations.md)
- [Improvement Workflow](../workflows/improvement-workflow.md)
- [Run Contract](../workflows/run-contract.md)
