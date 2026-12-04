# AI Transparency Log — 2026-12-04 — Docs and Code Alignment Audit

- Date: 2026-12-04 (UTC)
- Tool: OpenCode agent; model DeepSeek V4.1 Flash 1017
- Work item: `AUDIT-2026-12-04-docs-code-alignment`
- Audit record: [`docs/audits/2026-12-04/docs-code-alignment-audit.md`](../../audits/2026-12-04/docs-code-alignment-audit.md)
- Approved remediation plan: [`docs/execution-plans/2026-12-04/docs-code-alignment-audit.md`](../../execution-plans/2026-12-04/docs-code-alignment-audit.md)

## Intent and boundary

The human asked for the Audit Workflow to be run across the whole program so
that the README and docs are aligned with the code, and the code's documented
surfaces are aligned with the README and docs. The first pass was read-only
with respect to the program: no product code, test, issue, pull request,
release, or configuration change was made. The only files created were this
log and the audit record. The human then approved the audit; the Planner pass
re-read every finding, found none stale or duplicate of a prior audit,
published the audit with all ten findings `Triaged`, and wrote a `Proposed`
remediation plan. No fix has been implemented.

## What was examined

- Repository state: `git status --short --branch` (clean, `main` at
  `dc654fd54245aaf1ebc20e7f1d75e42df4e89bbe`), `git worktree list`, and the
  recent history.
- The living documentation set: `README.md`, `AGENTS.md`, `docs/README.md`,
  `docs/architecture/`, `docs/manual/`, `docs/workflows/`,
  `docs/model/2026-11-10/`, the current `docs/config/2026-11-2*` contracts,
  `docs/registry/`, `docs/roles/`, and `tools/README.md`.
- The code-side surfaces those documents name: the workspace manifest, the
  shell command registry and help, the gateway and service route tables, the
  Compose services and PKI bootstrap, the Dockerfile binaries, the model
  registry JSON, the browser package manifest, the shell storage and token
  modules, and the programme-boundary ADR.
- Historical audits, plans, AI logs, release notes, refactor records, and the
  deletion/history registries were read only as history. Their references to
  deleted paths are intentional and were not treated as current claims.

## Planner pass

The human approved the audit. The Planner re-read each of the ten findings
against `dc654fd5` and confirmed the evidence. None is `Stale` or `Duplicate`.
The nearest prior findings are different defects in the same files:
`AUD-2026-11-29-23` (chapter 13 section shape), `AUD-2026-11-30-27` (`make pki`
key check), `AUD-2026-12-03-25` (client-conformance view count), and
`AUD-2026-12-03-11` (AGENTS improvement-run format). The Planner published
`AUDIT-2026-12-04-docs-code-alignment` with all ten findings `Triaged`, wrote
the remediation plan, and created fix issues #1425–#1428 after the human
approved it. Execution moved the findings to `In progress`.

## Execution pass

The human approved the plan. The Planner created four fix worktrees and the
implementer applied the changes:

- **W1 #1426**: the Windows quick start now runs `tools/secrets.sh`,
  `tools/pki.sh`, the build, the image-id capture, and `up -d --wait`; manual 13
  and the agent runbook state the same-host client and profile-only storage.
- **W2 #1425**: the README maps all 19 workspace crates; `http-api.md` has
  `GET /runs/{id}/compare`; the simulation count is ten research routes; the
  `/operations` summary and the matching API, shell, and simulation code doc
  comments say the last cleanup; `contract generate --write` and
  `contract check` pass.
- **W3 #1427**: shell help names `QUANTRULE_TOKEN_FILE` and
  `QUANTRULE_CA_CERT` and states the token precedence; the new shell test passes
  and the baseline has zero occurrences of both strings.
- **W4 #1428**: no living doc says "unsupported in the next release"; AGENTS
  names v1.8.0 as current and the run contract as the current research contract;
  `docs/analytics/` remains history.

The records and fixes were committed on five branches and merged as #1429
(records), #1431 (W1), #1432 (W2), #1430 (W3), and #1433 (W4). The merged tree
at `1d227d0d` passed `tools/gate.sh` with `gate passed: full` and
`governance check ok`. Nine findings are `Verified`; `AUD-01` remains
`In progress` because V02 (the Windows live run) is `Blocked`. V14 (cleanup) and
V15 (merged-tree gate) are `Pass`; V12 is `Blocked` only by `AUD-01`.

## Post-merge verification and cleanup

- The merged-tree gate passed on `main` at `1d227d0d`; `qr-governance check --all`
  printed `governance check ok`; `contract check` printed `contract ok: 82
  commands, 107 views, 37 errors`.
- The sequential Improvement Verifier pass checked the merged diff, the shell
  regression test, the gate, the board, and the absence of unrelated changes.
  It disclosed that it is not an independent model judgment. Nine findings are
  `Verified`.
- `AUD-01` remains `In progress`: the original doc fix is merged, and the
  residual create-gateway step is fixed by #1435/#1436; the Linux Compose live
  check passed, but the Windows PowerShell/WSL syntax was not executed.
- Cleanup: `qr-governance worktree check` passed for the four fix worktrees and
  the audit worktree after removing a test-generated
  `crates/quantrule-app/target/` from W3. The five worktrees were removed; local
  and remote task branches were deleted; the board issues and PRs remain `Done`.

## Residual live check

The human requested a live check. This host is Linux Docker 29.10/Compose 5.8,
with no WSL or PowerShell. The exact corrected Windows sequence was run with
fresh secrets/PKI and isolated volumes. It failed at the image-id step:
`docker compose images -q gateway` returned empty before the gateway container
existed. Issue #1435 / PR #1436 adds `docker compose create gateway` and
combines the WSL secrets/PKI commands to keep `deployment.md` at 170 lines.

The clean rerun passed: digest
`sha256:e9446c23011ec2294ac84a2ff44ef49b0e1fa2d47a7a72c5afba07eadcecf9db`;
10 long-running containers healthy; the one-shot jobs exited; `/health` and
`/version`; `tools/verify.sh` canonical digest
`sha256:d15bc64f2c36ad324a7ab861b67ded2e38aaa4e7edb9ddfd4415f50c55486697`.
The disposable stack, image, and temporary secrets/PKI were removed; port 8080
is free. The human accepted the Linux Compose live check as the equivalent for
`AUD-01` on 2026-12-04. The Windows PowerShell/WSL syntax remains unexecuted
under that acceptance; `AUD-01` is `Verified`.

## Final acceptance

The human accepted the Linux Compose live check as the equivalent for `AUD-01`
on 2026-12-04. All ten findings are `Verified`; the plan is `Verified`. The
residual fix #1436 merged as `a5c54e66`. The final records PR is removed after
it merges, leaving only the `main` worktree.

## Verification and evidence

Commands actually run and the observed results:

| Command | Observed |
|---|---|
| `cargo run -q -p quantrule-governance -- check --all` | `governance check ok` |
| `qr-governance check --all --root <worktree>` after the audit was published and the plan written | `governance check ok` |
| `cargo run -q -p quantrule-governance -- contract check` | `contract ok: 82 commands, 107 views, 37 errors` |
| `jq -r '.commands | length' contracts/client-surface.json` | `82` |
| Generated README command table row count | `82` |
| Generated manual command reference row count | `82` |
| `jq '{indicators:(.indicators|length),events:(.events|length)}' docs/registry/indicators.json` | `49` indicators, `150` events; all 150 events have status `active` |
| `jq '{claims:(.claims|length)}' docs/registry/validation.json` | `199` claims |
| Compose service count and one-shot split | 16 services: 10 long-running, `pki-init`, `db-bootstrap`, and four `*-migrate` jobs |
| Dockerfile service build | seven `qr-*` service binaries |
| Workspace members | 19 crates; the README repository table now lists all 19 after the W2 fix |
| W1 governance | `qr-governance check --all --root <W1>` | `governance check ok`; `deployment.md` at its 170-line cap |
| W2 governance and contract | `qr-governance check --all --root <W2>`; `contract generate --write`; `contract check` | `governance check ok`; `contract ok: 82 commands, 107 views, 37 errors` |
| W3 governance and help test | `qr-governance check --all --root <W3>`; `cargo test -p quantrule-shell the_help_names_the_token_file_and_private_ca`; `cargo fmt --all -- --check` | `governance check ok`; 1 test passed; fmt clean; baseline had 0 occurrences of both variables |
| W4 governance | `qr-governance check --all --root <W4>` | `governance check ok` |
| Merged-tree gate | `tools/gate.sh` on `main` at `1d227d0d` | `gate passed: full`; `governance check ok` |
| Worktree cleanup | `qr-governance worktree check` for the five worktrees; `git worktree list`; `git branch -a` | all clean; only `main` remains; local and remote task branches deleted |
| Residual exact sequence | `docker compose ... images -q gateway` before/after `create`; `up -d --wait` | before: empty; after: `e9446c23…`; 10 long-running healthy |
| Residual live verify | `tools/verify.sh --api-url http://127.0.0.1:8080/api/v1` | canonical digest `d15bc64f…` |
| Residual cleanup | `down -v`; image removal; temp removal; port check | stack, image, and temp secrets/PKI gone; 8080 free |
| Shell dependency check | `quantrule-shell` depends on `quantrule-api` plus `serde_json` and `ureq`, no engine |
| `apps/web/package.json` | Svelte `^5.19.0`, Bun scripts, Vite |
| `data/partitions.json` | matches the AGENTS partition table; 2023 excluded |
| Living-doc inline code path scan | no missing current code path beyond the historical/deletion references noted in the audit |
| Module-map path existence check | all named current gateway, service, runtime, and shell paths exist |
| Shell storage code read | `profile.rs` stores one profile id; `token.rs` says the token is never shell state |

The audit record lists the full finding evidence. The two Major findings were
static code-read results. The off-host client statement is corrected and
checked. The Windows doc is corrected, but the live Windows/WSL run is
`Blocked`, so `AUD-01` is not `Fixed` until that run passes or the human records
a dated exception.

## Learning, corrections, and rejected suggestions

- **Corrected during the pass:** an early path scan flagged deleted
  `crates/quantrule-model/src/axes/*`, `crates/quantrule-shell/src/chart/*`, and
  `config/v5-swing/*` paths. Reading the surrounding files showed they are
  deliberate entries in `docs/registry/deletion-manifest.*`,
  `docs/registry/history.md`, and historical plans. Those are not current
  documentation defects, so they were excluded. The audit records why.
- **Verified before keeping:** the "four dashboards including Backup & DR"
  claim was checked against the dashboard JSON. The Backup & DR row is a panel
  in `ha-matrix.json`, not a fifth dashboard, so the claim was not recorded as a
  defect.
- **Verified before keeping:** the 49/150/199 model registry numbers and the
  38-rule/F01..F17 observability numbers were checked against the registry and
  the generated alert-rule fixture. They matched; only the simulation endpoint
  count did not.
- **Corrected severity:** the client credential-storage claim was initially
  considered a security finding. The code shows the shell is safer than the
  document (it stores no token or URL), so the finding is recorded as a Minor
  documentation defect, not a secret-exposure defect.
- **Not executed:** Windows, the browser suite, the composed and HA tiers, and
  the model/strategy research contracts. The W3 full gate and the merged-tree
  gate passed. The Linux Compose live check passed and exposed the missing
  create-gateway step; the Windows PowerShell/WSL syntax was not executed.
- **Merged and verified; human accepted the Linux equivalent:** the five PRs
  and the residual #1436 merged; all ten findings are `Verified`. The human
  accepted the Linux Compose live check as the equivalent for `AUD-01` on
  2026-12-04; the Windows PowerShell/WSL syntax remains unexecuted under that
  acceptance. The plan is `Verified`.

## Limitations

The pass is not an independent human review and is not exhaustive. It focused
on the living documentation and the machine-enumerable code surfaces in the
scope above. It did not re-derive every model formula, research result, or
browser interaction. The governance, contract, command, manual, and client
checks that cover those surfaces passed on the baseline. The plan is
`Verified`; all ten findings are `Verified`. The human accepted the Linux
Compose live check as the equivalent for `AUD-01` on 2026-12-04; the Windows
PowerShell/WSL syntax remains unexecuted under that acceptance.

## Links

- Audit: [`docs/audits/2026-12-04/docs-code-alignment-audit.md`](../../audits/2026-12-04/docs-code-alignment-audit.md)
- Approved plan: [`docs/execution-plans/2026-12-04/docs-code-alignment-audit.md`](../../execution-plans/2026-12-04/docs-code-alignment-audit.md)
- Fix issues: [#1426](https://github.com/quant-rule/quant-rule/issues/1426) (W1), [#1425](https://github.com/quant-rule/quant-rule/issues/1425) (W2), [#1427](https://github.com/quant-rule/quant-rule/issues/1427) (W3), [#1428](https://github.com/quant-rule/quant-rule/issues/1428) (W4)
- Pull requests: [#1429](https://github.com/quant-rule/quant-rule/pull/1429) (records), [#1431](https://github.com/quant-rule/quant-rule/pull/1431) (W1), [#1432](https://github.com/quant-rule/quant-rule/pull/1432) (W2), [#1430](https://github.com/quant-rule/quant-rule/pull/1430) (W3), [#1433](https://github.com/quant-rule/quant-rule/pull/1433) (W4), [#1436](https://github.com/quant-rule/quant-rule/pull/1436) (residual create gateway)
- Residual issue: [#1435](https://github.com/quant-rule/quant-rule/issues/1435)
- Merged tree: `1d227d0d`; `tools/gate.sh` printed `gate passed: full`
- Audit Workflow: [`docs/workflows/audit-workflow.md`](../../workflows/audit-workflow.md)
- Baseline release: [`docs/releases/2026-12-02/v1.8.0.md`](../../releases/2026-12-02/v1.8.0.md)
