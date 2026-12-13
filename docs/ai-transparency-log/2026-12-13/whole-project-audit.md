# AI Transparency Log — whole-project audit

- Date: 2026-12-13 (UTC)
- Tool: OpenCode with DeepSeek V4.1 Flash; three explore subagents for breadth
- Work item: whole-project audit, no issue number
- Artifact: [`docs/audits/2026-12-13/whole-project-audit.md`](../../audits/2026-12-13/whole-project-audit.md)
- Plans: [`whole-project-audit-remediation.md`](../../execution-plans/2026-12-13/whole-project-audit-remediation.md) and [`whole-project-audit-model-remediation.md`](../../execution-plans/2026-12-13/whole-project-audit-model-remediation.md)
- Status: program and model plans `Verified`; all 19 audit findings `Fixed`

## Intent and boundary

The human asked for a fresh whole-project Audit Workflow run and explicitly did
not want prior audit documents used as input. The work was limited to the Audit
Agent stage: inspect the current tree read-only, reproduce findings, and write a
`Status: Draft` audit with `Open` findings. No code, test, issue, pull request,
branch, worktree, or deployment was changed.

The baseline was `75e7bfee` on `main` with a clean working tree. The audit is
program-correctness and contract work; it does not claim a trading result and
produced no Quant Validator record.

## Verification and evidence

The orchestrator ran the fast gate on the baseline:

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --workspace --all-targets -- -D warnings`: pass.
- `cargo test --workspace --no-fail-fast`: pass.
- `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps`: pass.
- `qr-governance check --all`: `governance check ok`.
- `cd apps/web && bun run check`: 0 errors, 0 warnings.
- `cd apps/web && bun test`: 330 pass, 0 fail.
- `cargo run -q -p quantrule-shell -- help stage run model`: exit 1;
  `help "stage run model"`: exit 0.
- `cargo run -q -p quantrule-shell -- --json help all | jq -r type`: `object`;
  the contract declares an array.

Three explore subagents covered the model contract, the client surface, and
documentation/workflow drift. Their reports were treated as leads, not evidence.
The orchestrator independently re-read the relevant code and documents and
reproduced every finding included in the audit. The `help` parser and `--json`
shape were reproduced with the local shell binary; the registry construct-test
citations were checked against the cited test source and fixtures. Lower-value
suggestions were folded into a grouped finding or omitted when they were style,
speculation, or not reproducible. The audit records 5 Major, 13 Minor, and 1
Info finding. No prior audit finding was adopted on trust.

One exploration subagent used a one-off `python3 -c` command to count registry
entries. It wrote no file and is not part of the repository, gate, CI, release,
or product image. The counts reported in the audit were re-derived by the
orchestrator with `jq` and `awk`.

After the human approved the audit, the Planner stage published the audit and
moved the findings to `Triaged`. It wrote two proposed execution plans: a
program plan for the non-model findings and a separate model plan for findings
11–13, because model behavior requires the Quant roles and must not be mixed
with a program fix. The human approved both plans.

The first implementation package, WP6 (model-service staging security,
AUD-2026-12-13-08), was implemented in worktree
`/home/zantgo/Proyectos/quant-rule--audit-model-staging` on branch
`fix/audit-model-staging`:

- `load_run_config` now uses `private_directory` and `private_file`; the staging
  directory is 0700, files are 0600, an existing path is not followed, and a
  `..`/absolute bundle file name is refused.
- Regression tests prove a parent-path bundle name is refused and a pre-created
  directory or file symlink is not followed.
- `cargo test -p quantrule-runtime --lib temp::tests` passes (5 tests),
  `cargo test -p quantrule-model-service` passes (4 config tests and the package
  suites), and `cargo clippy -p quantrule-model-service --all-targets -- -D
  warnings` passes.
- The full `tools/gate.sh` run passed after the final symlink test and the
  changelog update: formatting, clippy, the workspace tests, rustdoc,
  governance, and the Bun check, unit suite, and build.
- Issue #1663 tracks WP6; it carries the Behaviour Claim and the audit finding.

No commit, push, pull request, or merge was created at that checkpoint. No
model or strategy behavior changed.

WP6 was then committed, pushed as PR #1664, and merged. The PR checks, the full
gate, and the governance check passed. The worktree and local/remote branch were
removed after the merge; issue #1663 closed. AUD-2026-12-13-08 is `Fixed`; the
Improvement Verifier still needs to move it to `Verified`.

WP1 (AUD-2026-12-13-01, issue #1665) started in worktree
`/home/zantgo/Proyectos/quant-rule--audit-artifact-schema` on branch
`fix/audit-artifact-schema`: the qualification reader accepts model-result v5
and legacy v4, the strategy source record uses model provenance v2, the
engine-artifacts contract is updated, and a promoted run now copies the flat
`model/result.json` into its bundle so the qualification reader can find it.
The targeted tests and the full gate passed. WP1 was committed, pushed as PR
#1666, and merged; the worktree and local/remote branch were removed and issue
#1665 closed. AUD-2026-12-13-01 is `Fixed`.

WP2 (AUD-2026-12-13-02, issue #1667) started in worktree
`/home/zantgo/Proyectos/quant-rule--audit-baseline-registry` on branch
`fix/audit-baseline-registry`: the current-baseline query ignores rows accepted
before 2026-12-12, the seeded rows remain readable as history, migration 0035
records the reset as the append-only tombstone `RESET-2026-12-12`, and the
improvement registry, run contract, and tests are updated.

The targeted evidence-service tests prove that `baseline show model` and
`compare` return not-found for the seeded chain while `baseline list` returns
the three rows; the migration contract pins 0035; the full `tools/gate.sh` run
passes formatting, clippy, the workspace tests, rustdoc, governance, and the Bun
check, unit suite, and build. V-05 and V-06 are `Pass`. WP2 merged as PR #1668;
the worktree and local/remote branch were removed, issue #1667 is `Done`, and
AUD-2026-12-13-02 is `Fixed`. No model or strategy behavior changes.

WP3 (AUD-2026-12-13-03, issue #1669) started in worktree
`/home/zantgo/Proyectos/quant-rule--audit-validation-constructs` on branch
`fix/1669-validation-constructs`: the validation checker now requires an event
construct citation to reach the event's registered code constant, directly or
through a called helper. The pre-fix manifest produced 85 reachability
diagnostics; those event claims now cite their per-row contracts, and the event
verification matrix is regenerated. Negative and positive checker tests cover
an unreachable and a reachable citation.

The governance suite passes 252 tests, `qr-governance check --all` passes, and
the full `tools/gate.sh` run passes formatting, clippy, the workspace tests,
rustdoc, governance, and the Bun check, unit suite, and build. V-07 and V-08 are
`Pass`. WP3 merged as PR #1670; the worktree and local/remote branch were
removed, issue #1669 is `Done`, and AUD-2026-12-13-03 is `Fixed`. No model or
strategy behavior changes.

WP4 (AUD-2026-12-13-04, -05, -15, -16, -17, -18, issue #1671) started in
worktree `/home/zantgo/Proyectos/quant-rule--audit-client-contract` on branch
`fix/1671-client-contract`: `help` joins every command word and its JSON view is
the declared `CommandHelp` array; history and archive/erase JSON normalize to
`HistoryRow` and `HistoryActionResult`; the contract declares the auth-verify
and config-upload fields and the `auth whoami`/`simulation chart` reads; browser
controls read defaults, bounds, enum values, labels, and family usage from the
generated contract; browser routes scan quoted and template forms with methods,
client parity validates the real contract, and every contract command parses.

The full gate passes with 335 Bun tests and 254 governance tests. V-09 through
V-13 are `Pass`. WP4 merged as PR #1672; the worktree and local/remote branch
were removed, issue #1671 is `Done`, and AUD-2026-12-13-04, 05, 15, 16, 17, and
18 are `Fixed`. No model or strategy behavior changes.

WP5 (AUD-2026-12-13-06, 07, 09, 10, 14, 19, issue #1673) started in worktree
`/home/zantgo/Proyectos/quant-rule--audit-status-docs` on branch
`docs/1673-status-workflow-docs`: current documents now use the registry counts
(52 indicators, 154 active events, 206 claims, 114 parameters, 25 signal
subtypes); the verification-matrix generator and client-docs checker count
active events; simulation create/status documentation matches the API; release,
product, chapter, command, tag, workflow, record, and AGENTS claims agree; the
status index is the architecture index; and the doc-length wording says "at
most". AUD-14 corrects the model rustdoc for `events()`/`all_events()` and the
configured structure scale.

The full gate passes. V-14 through V-18 are `Pass`. WP5 merged as PR #1674; the
worktree and local/remote branch were removed, issue #1673 is `Done`, and
AUD-2026-12-13-06, 07, 09, 10, 14, and 19 are `Fixed`. No model or strategy
behavior changes.

The program plan is now `Verified`: WP6, WP1, WP2, WP3, WP4, and WP5 are merged,
the worktrees and branches are removed, and all 16 program findings are `Fixed`.
The three model findings (AUD-11, 12, 13) remain `Triaged` in the separate model
plan.

MWP1 (AUD-2026-12-13-11, issue #1676) started in worktree
`/home/zantgo/Proyectos/quant-rule--audit-momentum-reference` on branch
`fix/1676-momentum-slope-reference`: after the human approved M1, the momentum
slope-flip event publishes the contract reference `0.0` instead of the previous
slope. The unit contract, family fixture, 54 extended fixture rows, v5 golden
digest, and coupled worker digest are updated; no other event row changed.

The Quant Researcher, Quant Developer, and Quant Validator passes were
performed sequentially by the same agent, not by independent agents. The
reproduction is recorded in
[`docs/reports/2026-12-13/aud-11-momentum-reference.md`](../../reports/2026-12-13/aud-11-momentum-reference.md).
The model tests and the full gate pass. No edge claim or baseline is made.

MWP2 (AUD-2026-12-13-12, issue #1678) started in worktree
`/home/zantgo/Proyectos/quant-rule--audit-extended-edge-cases` on branch
`fix/1678-extended-model-edge-cases`. The participation series now publishes
`RV50=0` and `VO=-1` when a zero fast window has positive slow/long baselines;
a measured zero ATR no longer suppresses the extended level tests; the
`level.gap_test` registry formula is narrowed to `0 < abs(gap_atr) <= 0.2`; and
flat RSI/ADX/DI windows now report `InvalidDenominator` instead of
`InsufficientBars`.

The three new boundary tests were run against the pre-change tree in a
temporary worktree and failed there, then passed here. The family and extended
fixtures were regenerated; no row changed because their inputs do not contain
these edge cases. The Quant Researcher, Quant Developer, and Quant Validator
passes are again sequential same-agent passes, not independent agents.

MWP3 (AUD-2026-12-13-13, issue #1680) started in worktree
`/home/zantgo/Proyectos/quant-rule--audit-v2-condition-ids` on branch
`fix/1680-v2-condition-ids`. `ModelSpecV2::validate` now rejects an empty
condition ID and a duplicate condition ID with the new stable
`SpecV2Error::EmptyConditionId` and `SpecV2Error::DuplicateConditionId`
variants. Two negative tests pass; with the ID check temporarily removed, both
tests fail as expected. v1 already enforced the same rule and is unchanged.

The model plan is now `Verified`: MWP1, MWP2, and MWP3 are merged, their
worktrees and local/remote branches are removed, and AUD-11, AUD-12, and AUD-13
are `Fixed` with issue and PR links. This docs-only closure is prepared in
`/home/zantgo/Proyectos/quant-rule--model-audit-closure` on branch
`docs/model-audit-closure`. The Improvement Verifier still owns the move from
`Fixed` to `Verified`; no independent verification is claimed here.

## Learning

- The model provenance/result schema bump to v2/v5 reached the writers but not
  the qualification reader, the strategy source record, or the current artifact
  contract.
- The 2026-12-12 improvement reset updated the committed registry and status
  prose but not the seed migration or the current-baseline query, so a current
  command can report pre-reset evidence.
- Hand-maintained count and status sentences are the main source of documentation
  drift; the registry JSON, contract JSON, and source enums were consistently
  correct.
- The model-service config staging path predates the shared private-directory
  helper and did not adopt it. This is defense in depth on the trusted host, not
  a network-facing finding.
- The fast gate is green while these defects remain, so a green gate is not a
  substitute for contract inspection.
- The date cutoff is a code-level historical mark; the append-only correction is
  a tombstone, not an update to the seeded rows.
- A construct citation can name an existing family test and still never emit the
  event; reachability must be tied to the registered code constant, not only to
  a function name.
- A local JSON view can drift from the contract even when the command exists;
  the declared view and an exhaustive command test are the guard.
- A route scanner that accepts one quoting style reports coverage it does not
  have; parity must enumerate every call form and compare the method, not only
  the path.
- A generated matrix that counts every registry row instead of the active rows
  is a count-drift source; the checker now compares the matrix total to the
  active event count.
- Two documents can both claim to be the single status index; the workflow
  index must name one owner and defer to it.
- An occurrence-uniqueness key that ignores the primary measurement conflates
  two legitimate momentum events once their reference values both become the
  contract zero; the key must include the measured value it is comparing.
- A family-wide unavailable reason hides a zero denominator; the reason must
  follow each family's own seed and denominator rules, not just whether the
  value is null.
- A versioned validator that copies an earlier contract's shape can still omit
  its identity checks; mirror the invariants, not only the fields.
