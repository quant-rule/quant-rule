# Worktree Stack Guard — 2026-12-10

- Status: In Review; PR #1606 open; all required checks green
- Date: 2026-12-10
- Baseline: `9a18992a` (`main`)
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md) stages 2–3 (defect remediation)
- Claim type: Behaviour Claim
- Issue: none; the work item uses the slug `worktree-stack-guard`
- PR: [#1606](https://github.com/quant-rule/quant-rule/pull/1606)
- Branch / worktree: `fix/worktree-stack-guard` in `../quant-rule--worktree-stack-guard`
- AI log: [`docs/ai-transparency-log/2026-12-10/worktree-stack-guard.md`](../../ai-transparency-log/2026-12-10/worktree-stack-guard.md)

## 1. Intent

A task worktree was removed while the Compose stack it had started was still
registered with Docker. The containers kept a bind mount into the removed
directory, `restart: unless-stopped` kept them in the boot path, and RabbitMQ
then failed with exit 127 because its missing config file had been recreated as
an empty directory. The gateway reported `down`; `backtest` and `evidence`
restart-looped.

The outcome is a cleanup gate that refuses to remove a worktree while any local
container still references it, and a default that prevents the singleton stack
from being started from a linked worktree unless the human opts in. The affected
users are the operator and any agent performing merged-task cleanup.

## 2. Current state

- `qr-governance worktree check` inspects only Git status. It classifies local
  data, disposable caches, tracked changes, and untracked blockers; it has no
  container awareness.
- `AGENTS.md` section 9 requires the check before `git worktree remove`, so the
  check is the natural fail-closed seam.
- `compose.yaml` bind-mounts `pki/`, `secrets/`, `config/`, and
  `deploy/` files from the checkout. Long-running containers therefore depend on
  the checkout that created them.
- The stack is a host singleton on `127.0.0.1:8080`; `make up` from a worktree
  starts a second checkout of the same project name and volumes.

## 3. Scope

Included:

- `qr-governance worktree check` reports local container references and refuses
  archive/removal while they exist.
- `make up`, `make accounts`, and `make remote` refuse a linked worktree unless
  `ALLOW_WORKTREE_STACK=1` is set.
- Unit and integration tests with a fake container CLI; no live Docker in the
  fast tier.
- Documentation, changelog entry, and AI transparency log.

Deliberately excluded:

- Changing the image, model, strategy, execution, portfolio, or analytics.
- Moving secrets or PKI into named volumes.
- Per-worktree Compose project names or multiple concurrent stacks.
- `make up` ownership preflight and `create_host_path: false` (P3/P4).
- The separate Rustls provider regression observed on 2026-12-10 (reported, not
  fixed here).

## 4. Assumptions and uncertainty

- The container CLI is `docker` or `podman`, or `QR_CONTAINER_CLI` names it.
- A missing or unreachable runtime means no local container is observable; the
  check reports `unavailable` and the file checks still decide.
- A direct `git worktree remove --force` can bypass the gate; the supported
  cleanup path is protected, not an arbitrary bypass.
- Windows path comparison is component-based; the integration test with a fake
  CLI is Unix-only.

## 5. Decisions

| ID | Decision | Options | Recommendation | Approval |
|---|---|---|---|---|
| D1 | Where the container check lives | A `worktree check`; B separate `make` command | A | Human approved |
| D2 | Blocking policy | A blocker; B warning | A | Human approved |
| D3 | Worktree stack policy | A refuse by default with opt-in; B warn only | A | Human approved |
| D4 | Runtime availability | A report `unavailable`, do not block; B block | A | Human approved |
| D5 | Bind-mount hardening | A defer; B `create_host_path: false` | A | Deferred |

## 6. Work breakdown

1. Split `worktree.rs` into `worktree/mod.rs` and add `worktree/containers.rs`.
2. Probe `ps -aq` and `inspect`; match Compose labels and bind mount sources
   under the worktree; sort output deterministically.
3. Add the `docker` object to the check JSON and make `archive`/`remove` refuse
   when it reports a blocker.
4. Add tests for labels, mounts, sibling paths, stopped containers, missing
   runtimes, and the removal refusal.
5. Add `stack-check` to the `Makefile` and call it from `up`, `accounts`, and
   `remote`.
6. Update `AGENTS.md` section 9, `tools/README.md`, the agent runbook, the
   operations manual, and `CHANGELOG.md`.
7. Run the scoped tests, the full gate, the manual incident replay, and record
   the evidence.

## 7. Acceptance criteria

- A worktree referenced by a stopped or running container reports
  `docker.status: blocker`, the container name, and a nonzero exit.
- `archive` and `remove` refuse while that blocker exists.
- A sibling worktree name is not a false positive.
- Docker unavailable does not break the file classification.
- `make up` from a linked worktree exits 2 with a `make up` remedy; the same
  command with `ALLOW_WORKTREE_STACK=1` proceeds.
- `cargo test -p quantrule-governance` and `tools/gate.sh` pass.
- The running stack remains healthy and `make verify` prints one digest.

## Verification table

Every row is the reviewer's checklist. `Observed`, `Reviewer`, and `Date` record
the actual command result; the plan is not `Verified` until every row is `Pass`
or the human records an accepted exception.

| ID | Plan item | Acceptance criterion | Evidence / command | Expected | Observed | Status | Reviewer | Date | Notes |
|---|---|---|---|---|---|---|---|---|---|
| V1 | Container parser | Label, mount, sibling, stopped, and unavailable cases pass | `cargo test -p quantrule-governance containers` | All cases pass | 8 container tests pass; the full governance suite is 222 passed | Pass | AI implementation | 2026-12-10 | Fake runtime; no live daemon |
| V2 | Check JSON | A container reference reports `status: blocker` and a `docker` object | `cargo test -p quantrule-governance worktree` | Blocker status; file blockers stay empty | `a_container_blocker_blocks_inspection_and_removal` passes | Pass | AI implementation | 2026-12-10 | The JSON also reports `clear` on a clean tree |
| V3 | Removal refusal | Archive and remove refuse a container blocker | `cargo test -p quantrule-governance --test worktree_stack` | Nonzero; the worktree is preserved | Both CLI tests pass; the blocked worktree exists | Pass | AI implementation | 2026-12-10 | Uses `QR_CONTAINER_CLI` fake |
| V4 | Fast tier | The workspace gate passes | `tools/gate.sh` | Gate passes | `gate passed: full`; workspace tests, fmt, clippy, rustdoc, and `check --all` passed | Pass | AI implementation | 2026-12-10 | First run failed only on two documentation checks; fixed and rerun |
| V5 | Worktree refusal | A linked worktree refuses the singleton stack | `make stack-check` in this worktree | Exit 2 with the remedy | Exit 2; the message names `ALLOW_WORKTREE_STACK=1` | Pass | AI implementation | 2026-12-10 | This worktree is linked |
| V6 | Opt-in | The explicit override passes | `ALLOW_WORKTREE_STACK=1 make stack-check` | Exit 0 | Exit 0 | Pass | AI implementation | 2026-12-10 | The stack itself was not started from here |
| V7 | Incident replay | A real container that bind-mounts the worktree blocks; removing it clears | `docker create` with a bind mount; `qr-governance worktree check` | Blocker, then clean | Blocker with `mount:/tmp/opencode/qr-guard-replay`; after `docker rm`, clean and exit 0 | Pass | AI implementation | 2026-12-10 | Created, not started; the real Docker CLI answered |
| V8 | Repair | The host stack is healthy after the stale-container repair | `make up` equivalent with the last known-good v1.9.7 image; `/health` | `state: healthy`; all services healthy | `/health` and `/version` healthy; `make ps` shows every service healthy | Pass | AI implementation | 2026-12-10 | The fresh image exposed a separate Rustls regression (V10) |
| V9 | End-to-end | Two equivalent runs print one canonical digest | `make verify` | One digest | `canonical digest sha256:7b52e4c91c12fac8a80c08bc7aa2ed89fc9de74ce02ed2ddcda62c2baafa45cd` | Pass | AI implementation | 2026-12-10 | 13 artifacts per run |
| V10 | Fresh image rebuild | `make up` rebuilds and starts the current tree | `make up` | All services healthy | `evidence` panics: `Could not automatically determine the process-level CryptoProvider from Rustls crate features` | Blocked | AI implementation | 2026-12-10 | Separate finding, outside P0–P2; repair used the last known-good v1.9.7 image |

Limitations: the incident replay uses a created (not started) container; the
fake CLI test does not prove a live Docker daemon. The stack repair used the last
known-good v1.9.7 image because the fresh image exposed an unrelated Rustls
provider panic; that regression is recorded in V10 and is not fixed here.

## 9. Risks and recovery

- False positive on a path prefix: compare path components, not strings; a
  sibling `quant-rule--worktree-stack-guard-2` must not match.
- A container removed between `ps` and `inspect`: report `unavailable` and let
  the operator rerun the check.
- A rootless or remote runtime is not visible: the check reports `unavailable`;
  the operator must confirm no stack exists.
- The `Makefile` refusal could block a legitimate branch-stack test; the
  `ALLOW_WORKTREE_STACK=1` opt-in is the documented recovery.
- Rollback is the branch revert; no data migration is involved.

## 10. Stop conditions

- The check needs a new dependency or a live Docker call in the fast tier.
- The fake CLI cannot exercise the refusal without network or a live daemon.
- The change would alter the image or the model/strategy contract.
- The human withdraws the P1/P2 scope.
