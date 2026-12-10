# Full Project Independent Audit — Current Tree

- Date: 2026-12-09 (UTC)
- Status: Published
- Scope: program correctness, contract drift, test gaps, release and documentation consistency, and large-artifact behavior of the current `main` tree
- Baseline: `eebfdece485d324899bc12b8a50f3e8556467c6b` (`main`, clean tree at audit start)
- Workflow: [Audit Workflow](../../workflows/audit-workflow.md)
- Claim type: program audit; no model, strategy, or edge claim
- Independence: this audit did not read any earlier audit or refactor document, and no source, test, issue, or pull request was changed

## Summary

The Rust workspace gate, the browser suite, the generated command surface, and the
registry counts are green. The confirmed findings are **12 Major, 13 Minor, and
5 Info**, with no Critical finding. The Major findings are release-record and
gate drift, two large-artifact paths that still materialise whole files in
memory, a RabbitMQ TLS trust scope wider than the documented private-CA
boundary, two browser data-integrity defects, a disabled release checker, a
retired improvement command advertised as current, a CI classifier that can be
changed by the pull request it classifies, and two strategy event-identity
defects. The remaining findings are contract, logging, UI-state, documentation,
and local-hardening defects.

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-09-91 | Major | docs / governance | Living release markers are stale, and the current-release checker cannot see them | `AGENTS.md:74`; `docs/config/README.md:29,31`; `docs/config/2026-11-25/support-and-licence.md:4,18,65`; `docs/config/2026-12-04/accounts.md:3`; `docs/config/2026-11-24/registry.md:4`; `docs/tutorials/2026-11-17/end-to-end-verification.md:4,45,103`; `docs/workflows/full-run.md:139`; `crates/quantrule-governance/src/checks/current_release.rs:28-38,53-66`; `qr-governance check --checker current-release` exits 0 | Operators and agents are told v1.9.3 or 1.9.6 is current while the workspace is 1.9.7; the gate reports green | A extend the checker to `AGENTS.md`, workflows, tutorials, and linked config docs and add the missing marker forms; B remove hard-coded release literals and generate them from `Cargo.toml`; C add a separate release-consistency checker with negative fixtures | A + C | `qr-governance check --checker current-release` fails on a fixture with `AGENTS.md` at v1.9.3; after correction, a repository-wide stale-marker scan is empty | Verified | #1595 |
| AUD-2026-12-09-92 | Major | docs / release | The v1.9.7 release note cites the v1.9.6 rerun as its full-run verification and does not link the v1.9.7 full-run report | `docs/releases/2026-12-09/v1.9.7.md:58,66`; `docs/reports/2026-12-09/all-runs-verification-rerun.md:1,5,7`; `docs/reports/2026-12-09/all-runs-verification-v1.9.7.md:1,5,7,8`; `docs/workflows/full-run.md:139` | The release evidence chain attributes prior-release results to v1.9.7 and omits the v1.9.7 run's five `UNVERIFIED` rows, including the unverified published-image pull | A add a dated addendum that labels the v1.9.6 rerun as pre-release functional evidence and links the v1.9.7 report and its unverified rows; B rerun a v1.9.7 full run and record a new report; C state explicitly that the v1.9.7 run was outside release acceptance and link it | A | `rg -n 'v1.9.6' docs/releases/2026-12-09/v1.9.7.md`; `rg -n 'all-runs-verification' docs/releases/2026-12-09/v1.9.7.md`; the v1.9.7 report is linked; release-audit checker verifies the report version | Verified | #1595 |
| AUD-2026-12-09-93 | Major | evidence / performance | Run finalisation and artifact download still buffer whole artifacts in the evidence service | `crates/quantrule-evidence-service/src/evidence/artifacts.rs:68-71,79-96`; `crates/quantrule-evidence-service/src/routes/runs/download.rs:93`; `crates/quantrule-evidence-service/src/routes/stages.rs:647`; contrast `crates/quantrule-evidence-service/src/stage/verify.rs:73-81`; `crates/quantrule-model-service/src/bundle.rs:247,257` | A multi-gigabyte model or simulation artifact can exhaust the 5.6 GiB host during run finalisation, `run fetch`, or `stage fetch`; the v1.9.7 streaming fix did not cover evidence | A verify with the streaming `ObjectStore::hash` and serve with `get_file` plus a file body; B add a bounded streaming reader and temporary verified file; C cap served artifact size and document the limit (not recommended) | A | A fake store that rejects whole-file `get` and supports `hash`/`get_file` passes finalisation and download tests; a large-artifact peak-RSS check stays bounded | Verified | #1598 |
| AUD-2026-12-09-94 | Major | backtest / performance | Strategy and portfolio stage executors load every upstream artifact into memory | `crates/quantrule-backtest-service/src/stage/strategy.rs:253-280`; `crates/quantrule-backtest-service/src/stage/portfolio.rs:267-290,326`; contrast the streaming model staging in `crates/quantrule-backtest-service/src/stage/model.rs:150-215` | `stage run strategy` on a full-year model artifact, or `stage run portfolio` on a large decisions bundle, can OOM the worker | A stream each upstream artifact to a private staging file with `get_file` and pass paths into the workspace; B add a bounded loader that refuses an oversized file; C move these stages into the backtest worker's streamed model workspace | A | A fake store rejects `get` and supports `get_file`; strategy and portfolio stage tests run with a large synthetic upstream manifest and bounded peak RSS | Verified | #1598 |
| AUD-2026-12-09-95 | Minor | build / determinism | The "pinned target triple" invariant is not explicitly pinned in the workspace or the image build | `AGENTS.md:1134`; `docs/adr/2026-11-12/07-canonical-digest-and-claim-boundary.md:27`; `rust-toolchain.toml`; `.github/workflows/release.yml:282` | The determinism contract relies on the CI runner architecture and `docker build --platform linux/amd64`; a different runner or local ARM build is not refused by the source contract | A pin `--target x86_64-unknown-linux-gnu` in the release image build and assert it; B declare the platform pin as the target identity and test the rendered image architecture; C record the ambiguity as an accepted limitation | A + B | A release build check reports `x86_64-unknown-linux-gnu`; a non-amd64 build is refused or recorded as unsupported | Verified | #1601 |
| AUD-2026-12-09-96 | Info | docs | The tools index still describes image signing as a current release step | `tools/README.md:30`; `tools/release.sh:4-8,136`; `docs/releases/2026-12-09/v1.9.7.md:11` | An operator can read the release tool as signing the image, contradicting ADR-PC-001 and the released note | A describe `sign` and `verify` as historical reproduction commands and name the unsigned release path; B remove them from the current tool table and link the ADR | A | `tools/README.md` names the unsigned boundary and the historical sign/verify commands consistently with `tools/release.sh` | Verified | #1595 |
| AUD-2026-12-09-97 | Major | security / queue | RabbitMQ TLS extends the platform trust store instead of trusting only the private CA | `crates/quantrule-runtime/src/adapters/rabbitmq.rs:226-230,543-552`; `crates/quantrule-runtime/Cargo.toml:20`; `Cargo.lock` (`tcp-stream`, `rustls-connector`, `rustls-platform-verifier`); `docs/architecture/security.md:133-134`; `docs/config/2026-11-23/internal-tls.md:48` | The broker can be impersonated by a certificate from any CA in the container's platform store, not only the private internal CA; the documented trust boundary is wrong | A build a rustls root store containing only the private CA and use a verifier that replaces the platform store; B keep the wider trust but record it as accepted residual risk and pin the broker certificate or DNS | A | A TLS test with a public-root or unrelated-root chain is rejected; a private-CA chain succeeds; `security.md` and the module comment agree with the code | Verified | #1599 |
| AUD-2026-12-09-98 | Minor | queue / contract | A queue-less run submission is refused before its outbox intent, contrary to the documented behavior | `crates/quantrule-evidence-service/src/routes/runs/submit.rs:219-222,288-305`; `docs/architecture/http-api.md:133`; `docs/manual/06-backtest.md:165`; `docs/manual/12-troubleshooting.md:35`; `docs/architecture/services.md:118` | The documented degraded path commits the run row and outbox intent; the code returns `503 queue.unavailable` first. The standard service fails startup without a queue, so the path is currently unreachable there | A move the queue requirement after `runs.submit` so the row and intent commit and the publisher retries; B change the docs and `services.md` to the fail-fast behavior | A | A unit test with `state.queue = None` observes a run row and pending outbox intent; docs name one behavior | Verified | #1599 |
| AUD-2026-12-09-99 | Minor | logging / secrets | Text-format logs bypass the documented redaction safety net | `crates/quantrule-runtime/src/logging.rs:9-12,194-211,330-386`; `docs/architecture/security.md:126` | `QR_LOG_FORMAT=text` can print a DSN, bearer value, or `password=` in a free-text error verbatim; no current caller leak was reproduced | A apply the same redaction `FormatEvent` to text mode; B state that text mode disables redaction and restrict it to local debugging | A | A text-format sentinel test contains `<redacted>` and not the sentinel; JSON and text modes agree | Verified | #1599 |
| AUD-2026-12-09-100 | Info | security / temp files | Upload and staging files use predictable names in a shared temp directory | `crates/quantrule-data-service/src/upload.rs:77-98`; `crates/quantrule-data-service/src/routes/datasets.rs:97`; `crates/quantrule-data-service/src/configs/upload.rs:43-58`; `crates/quantrule-backtest-service/src/backtest/workspace.rs:52-56` | `File::create` follows a pre-created symlink; a local process that can write the service temp directory can redirect or block an upload or workspace creation. The host is the trusted zone, so this is local hardening | A create files with `O_EXCL` and a private per-request directory; B keep the current design and record the trusted-host limitation | A | A symlink pre-created at the generated name is refused; the private directory is mode 700 | Verified | #1599 |
| AUD-2026-12-09-101 | Major | browser / artifacts | Browser bundle downloads collapse artifact subdirectories to a basename and overwrite same-named files | `apps/web/src/lib/artifacts.ts:68-72`; `apps/web/src/lib/RunDetail.svelte:264-284`; `apps/web/src/lib/stage.ts:199-202`; `apps/web/src/lib/PortfolioStagePanel.svelte:180`; `apps/web/e2e/portfolio-stage.e2e.ts:28,36` | A run or stage bundle containing `execution/provenance.json` and `portfolio/provenance.json` saves only one `provenance.json`; the manifest lists both, and the browser cannot tell the user one file was lost | A preserve the relative path in the saved filename and add a collision regression test; B package the verified bundle server-side as an archive; C add a deterministic collision suffix and record the rename in the manifest | A | Browser download-all over a fixture with two same-basename nested artifacts saves two distinct files; the manifest matches the saved set | Verified | #1600 |
| AUD-2026-12-09-102 | Major | browser / report | The printable run report shows the live gateway image digest, not the run's recorded provenance image digest | `apps/web/src/lib/RunReport.svelte:181`; `apps/web/src/lib/RunDetail.svelte:433,515`; `docs/architecture/client.md:26` | A report printed after a deployment upgrade can attribute the run to the wrong image | A pass the run detail's recorded `provenance.image_digest` (and its unavailable reason) into the report; B add the image digest to the report contract and render the recorded value; C remove the image digest from the print header until the recorded value is available | A | A browser test with a run provenance image digest different from the live gateway health shows the run's digest in the printed header | Verified | #1600 |
| AUD-2026-12-09-103 | Minor | shell / parity | Shell `signal list` ignores the contract's default limit of 50; the browser sends 50 | `contracts/client-surface.json` (`signal list` option `limit`, default `50`); `crates/quantrule-shell/src/command/artifact_commands.rs:187-190`; `apps/web/src/lib/signals.svelte.ts:37,77`; `crates/quantrule-data-service/src/artifacts/routes.rs:285-299` | With more than 50 signals, the shell lists all and the browser lists 50; the clients are not at parity | A make the shell send the generated default when no limit is supplied; B remove the default from the contract and require an explicit limit | A | A fixture with more than 50 signals returns the same list through both clients | Verified | #1600 |
| AUD-2026-12-09-104 | Minor | browser state | After the watch timeout stops polling, Refresh does nothing and the first Resume click pauses | `apps/web/src/lib/RunsPanel.svelte:414-420,430-432,444-462,554-555` | The user must click Resume twice or reload the page to continue watching | A make Refresh call `refresh` directly when `watchStopped`, and give Resume a branch that clears the flag and starts polling; B remove the timeout flag and let the user pause explicitly | A | A browser test advances the timeout, clicks Refresh, then Resume once and observes a new read | Verified | #1600 |
| AUD-2026-12-09-105 | Minor | browser state | A transient report read failure is cached as `null` and never retried | `apps/web/src/lib/RunsPanel.svelte:191-215,240` | Published metrics stay blank for that run for the rest of the profile scope, with no error shown | A remove the id from `requestedReports` on failure or track a failed state and retry on manual refresh; B show the error and expose a retry action | A | A browser test fails the first report read, refreshes, and observes a successful retry | Verified | #1600 |
| AUD-2026-12-09-106 | Minor | browser capability | "Run again" only works when the run is in the newest 200 summaries | `apps/web/src/lib/RunDetail.svelte:183-189`; `apps/web/src/lib/runs.ts:78-80`; `crates/quantrule-api/src/run.rs:260-261` | A run opened by permalink or History outside the newest 200 cannot be rerun, although its config id is published in the detail | A add `config_id` to the web `RunDetail` type and use the detail field; B add an id-based config lookup | A | A browser test opens an old run by permalink and reruns it without a list scan | Verified | #1600 |
| AUD-2026-12-09-107 | Minor | shell completion | Bash completion advertises `--help`, which the parser rejects | `crates/quantrule-shell/src/command/completion.rs:142-145`; `target/debug/quantrule run --help` exits with `unknown run command '--help'` | The completion suggests a flag that immediately fails | A implement a real global `--help`; B remove `--help` from completion and add a test | B | The completion words are a subset of the parser's accepted options; `run --help` either succeeds or is not advertised | Verified | #1600 |
| AUD-2026-12-09-108 | Minor | browser state / scope | Operations verification can repopulate results from the previous profile after a scope switch | `apps/web/src/lib/OperationsPanel.svelte:39-54,178-197` | Old-profile digests can remain visible after a profile switch | A capture the scope revision and discard a response that no longer matches; B cancel in-flight verification on scope change | A | A browser test starts verification under profile A, switches to B, and observes no A result | Verified | #1600 |
| AUD-2026-12-09-109 | Info | browser determinism | The Backtests screen renders an "Updated" timestamp from the browser clock | `apps/web/src/lib/RunsPanel.svelte:358,407,500,558`; `docs/architecture/client.md:145` | The DOM changes across reads from the client clock, contrary to the stated client determinism rule | A remove the wall-clock display or label it as client-local and update the rule; B render a server-supplied timestamp | A | A browser test with a fixed clock produces the same DOM; or the rule and UI agree | Verified | #1600 |
| AUD-2026-12-09-110 | Major | release governance | The release renumbering-table check is silently disabled by a stale heading, and the current-tag map has already drifted | `docs/releases/README.md:56,146-154`; `crates/quantrule-governance/src/checks/releases/tags.rs:156`; `qr-governance check --checker releases` exits 0 | The map names v1.9.0 through v1.9.7 but the table ends at v1.8.0; the checker never reports the drift, so release-note/tag registry consistency is not enforced | A match the current heading by prefix or exact text, fail when the table is absent, and add the v1.9 rows; B update the fixture to the current heading and add negative tests for a missing table and both drift directions; C generate the table from the map | A + B | The checker fails on the current tree before the table is corrected; after correction and negative fixtures, a missing or extra tag is reported | Verified | #1595 |
| AUD-2026-12-09-111 | Major | governance / improvement tooling | `improvement run-current` is advertised as current but builds retired shell commands and writes the historical v2 store | `crates/quantrule-governance/src/improvement/run_current.rs:24-80`; `crates/quantrule-governance/src/improvement.rs:314`; `tools/improvement/README.md:3-4`; `data/README.md:85-86`; `AGENTS.md:377-379`; `target/debug/quantrule report model --help` fails | A documented current workflow command cannot execute; its default store is the path AGENTS calls historical, and its tests assert the retired command names | A retire `run-current` and point to the v3 `research` commands; B rewrite it to the current gateway/v3 research surface and current store, with an execution test; C mark it historical and remove it from current tooling | A or B (human decides whether the capability is still wanted) | A command execution test against the real shell surface passes; no current document names `data/improvement` as the write target | Verified | #1601 |
| AUD-2026-12-09-112 | Major | CI / gate | The scoped CI gate computes its mode from the pull request's own `quantrule-governance` checkout | `.github/workflows/ci.yml:63-65,94-96,286-301`; `crates/quantrule-governance/src/gate.rs:226-278` | A pull request that changes the classifier and an engine path can classify itself as `docs`, skipping the required Rust fmt/clippy/test/doc jobs while the aggregator reports success | A compute the plan from the base revision; B force `full` whenever `gate.rs`, `.github/workflows/ci.yml`, `tools/gate.sh`, or a checker source changes; C require the full gate for every pull request | B + A | A test PR changing the classifier and an engine path is forced to `full`; the aggregator fails when the Rust job is skipped | Verified | #1595 |
| AUD-2026-12-09-113 | Minor | docs / port parity | The port-parity README still says the composed tier is not executable | `docs/port-parity/README.md:33-35,181-182`; `tools/test_tiers.sh:29-30`; `tools/composed.sh:1-14`; `docs/workflows/end-to-end-verification.md:4` | Operators may skip required composed evidence or distrust a working tier | A replace the stale paragraphs with the current `tools/test_tiers.sh composed` contract; B move the text under a historical section | A | The README names the implemented command and matches the workflow | Verified | #1595 |
| AUD-2026-12-09-114 | Minor | backup / restore | Backup and restore cleanup failures can be hidden behind a zero exit | `tools/backup.sh:79-89`; `tools/restore.sh:134-144,290-291`; `docs/manual/08-operations.md:249-256` | A command can exit 0 with services left stopped; a forced restore can leave stale objects after claiming replacement | A make restart failure set a nonzero exit and state recovery; B verify the target bucket is empty or use an explicit expected-set check | A + B | A restart failure makes the command fail; a forced restore with an undeletable object fails and reports the object | Verified | #1601 |
| AUD-2026-12-09-115 | Minor | docs / data | Data documentation still names the retired `fetch` command as the current ingestion path | `data/README.md:85`; `tools/data/README.md:4`; `crates/quantrule-governance/src/checks/command_surface.rs:16-31`; `target/debug/quantrule fetch --help` fails | Operators and agents follow a command that no longer exists | A replace it with `dataset upload` and the data-service path; B mark the line and directory historical | A | The data docs name only commands in the generated shell registry | Verified | #1595 |
| AUD-2026-12-09-116 | Info | test infrastructure | The backup round-trip test carries a stale claim that the gateway cannot submit or read a run | `tools/test_backup.sh:11-16`; `crates/quantrule-evidence-service/src/migrations.rs:43-47`; `crates/quantrule-data-service/src/rows.rs:1-18` | The test seeds rows directly and hides whether normal run creation works | A update the comment and use a normal run where possible; B state the direct-seeding isolation reason and remove the false claims | A | The test comment matches the exercised path; a normal run submission is covered or explicitly deferred | Verified | #1595 |
| AUD-2026-12-09-117 | Info | manual | The operations manual says the token is printed by `make up`; only `make remote` prints it | `docs/manual/08-operations.md:123`; `Makefile:36-52`; `tools/remote.sh:191-195` | A documented setup step does not produce the named value | A change the example to `make remote`; B show `tools/token.sh` and the explicit token flow | A | The manual command produces the named token | Verified | #1595 |
| AUD-2026-12-09-118 | Major | strategy / registry | The generated strategy registry ignores the registry's `sources` aliases, so registered level events from EMA50/EMA200 and pivots are filtered out | `crates/quantrule-backtest/build.rs:59-81`; `docs/registry/indicators.json:1761-1785`; `crates/quantrule-model/src/events/codes.rs:324-328`; `target/gate/debug/build/quantrule-backtest-*/out/strategy_registry.rs`; `crates/quantrule-backtest/src/strategy/event_input.rs:204-216`; `crates/quantrule-backtest/src/strategy/event.rs:343-369` | A strategy cannot name `level.test`, `level.cross`, or `level.break` on sources 2, 3, 7, or 8 even though the registry marks them signal; the model publishes them and the strategy snapshot drops them | A expand every `sources` array in `build.rs`, merge roles, and assert every model-emitted identity is present; B emit only source 1 in the model (loses documented events); C add a build-time registry completeness check | A + C | A registry/source parity test proves every model-emitted `(type, subtype, source)` has a strategy role; a strategy condition on source 7 resolves | Verified | #1596 |
| AUD-2026-12-09-119 | Major | strategy / event identity | A strategy condition matches `(event_type, subtype, source)` but ignores the unique event code, so one condition can match several registered events | `crates/quantrule-backtest/src/strategy/event.rs:94-111,169-177`; `docs/registry/indicators.json` collisions at codes 43/44/45 `(3,11,6)` and 106/107/108/109 `(3,10,37)`; `crates/quantrule-backtest/src/strategy/event_input.rs:218-225`; `docs/registry/README.md:71,84` | A condition naming one event can enter or exit on a different correlated event, or return `Hold` when their directions disagree; this is the double-counting/identity problem the event code exists to prevent | A add `event_code` to `Condition::Event` and match it exactly; B make the triple unique by splitting or renaming colliding events; C keep the triple only when it resolves unambiguously and require the code for collisions | A | A collision-fixture test with two events sharing a triple proves only the named code matches | Verified | #1596 |
| AUD-2026-12-09-120 | Minor | analytics evidence | Analytics parsing rejects an absent volume even though the model bundle writes it as an empty field | `crates/quantrule-app/src/stages/analytics/evidence_parse.rs:168,230`; `crates/quantrule-app/src/artifact/model_bundle/artifacts.rs:52,407-408`; `crates/quantrule-data/src/candle.rs:21,28-30` | A valid model artifact from a candle with `volume: None` cannot be evaluated; analytics aborts instead of publishing null/reason | A parse an empty volume as `None` and keep `Some(0.0)` distinct; B reject absent volume earlier with a typed unsupported reason; C use the optional-column pattern and add an empty-volume fixture | A | An analytics test over a bundle with an empty volume field completes; measured zero still parses as zero | Verified | #1597 |

## Detail

### AUD-2026-12-09-91 — Living release markers drift behind the workspace version

- Expected invariant: every living document names the workspace version, and the
  gate fails when one does not.
- Observed: `AGENTS.md:74` says the current release is `v1.9.3`;
  `docs/config/README.md:29,31` calls the support and accounts contracts current
  at v1.9.7, while `support-and-licence.md:4,18,65` and `accounts.md:3` still say
  v1.9.3; `docs/manual/README.md` links tutorials that say `Current in v1.9.3`
  and print a v1.9.3 startup line; `docs/workflows/full-run.md:139` expects
  product 1.9.6 for the 2026-12-09 run. `qr-governance check --checker
  current-release` exits 0.
- Root cause: `living_documents` in
  `crates/quantrule-governance/src/checks/current_release.rs:53-66` scans only
  `README.md`, `docs/config/README.md`, `docs/architecture`, and `docs/manual`.
  The marker list at `:28-38` also omits the plain `current release is ` form.
  Dated config documents, tutorials, workflows, and `AGENTS.md` are not scanned.
- Impact: an operator following the manual can expect a v1.9.3 stack; an agent
  reading the normative root file can treat v1.9.3 as current; the release gate
  cannot detect the drift.
- Affected contracts/docs: `AGENTS.md`; `docs/config/README.md` and the linked
  support, accounts, and registry contracts; `docs/manual` tutorial links;
  `docs/workflows/full-run.md`; the current-release checker.
- Dependencies: none for the documentation correction; the checker extension is
  a governance test change.
- Effort: small to medium.
- Options:
  - A. Correct every living marker and extend `living_documents` plus the marker
    table, with a negative fixture for `AGENTS.md`, a workflow, and a tutorial.
  - B. Remove hard-coded release literals from living prose and generate the
    current version from `Cargo.toml` or the release index.
  - C. Add a separate `release-consistency` checker that validates every
    `Status: Current` line and every hard-coded `QuantRule v...` example.
- Recommendation: A, with C as the durable guard. B is attractive but is a
  larger documentation-generation change.
- Verification: the checker fails on the current tree before the correction and
  after adding a fixture; `rg` finds no `Current in v1.9.3`, `Current for v1.9.3`,
  or `1.9.6 for the 2026-12-09 run` marker outside historical records.

### AUD-2026-12-09-92 — The v1.9.7 release note carries v1.9.6 full-run evidence

- Expected invariant: a release note's verification table names the release under
  test, or explicitly labels prior-release evidence and its limitations; the
  same-tag full-run report is linked.
- Observed: `docs/releases/2026-12-09/v1.9.7.md:58` reports a composed tier with
  product 1.9.6, and `:66` links
  `docs/reports/2026-12-09/all-runs-verification-rerun.md`, whose title and
  release are v1.9.6 (`:1,5,7`). The v1.9.7 report exists at
  `docs/reports/2026-12-09/all-runs-verification-v1.9.7.md`, records product
  1.9.7, and reports five `UNVERIFIED` rows. The release note does not link it.
  The full-run workflow still hard-codes the 1.9.6 expected product at
  `docs/workflows/full-run.md:139`.
- Root cause: the v1.9.7 note was prepared from the v1.9.6 rerun before the
  v1.9.7 full run was committed; the later report was not added as an addendum.
- Impact: the release record does not prove the released tree's full run, and the
  unverified published-image pull and other v1.9.7 rows are not visible from the
  release note. This is a release-evidence traceability defect, not a claim that
  the v1.9.7 code failed.
- Affected contracts/docs: release note, full-run workflow, v1.9.7 full-run
  report, release-audit checker.
- Dependencies: the human decides whether a dated addendum is sufficient or a new
  full run is required.
- Effort: small for the addendum; large for a new full run.
- Options:
  - A. Add a dated addendum that labels the v1.9.6 rerun as pre-release
    functional evidence, links the v1.9.7 report, lists its five `UNVERIFIED`
    rows, and records the human acceptance.
  - B. Rerun the v1.9.7 full verification and publish a new report.
  - C. State explicitly that the v1.9.7 full run was outside release acceptance
    and link it, while preserving the original note.
- Recommendation: A. Do not rewrite the released note.
- Verification: the release note links the same-tag report; the release-audit
  checker resolves the report version; a reader can see every `UNVERIFIED` row.

### AUD-2026-12-09-93 — Evidence still materialises whole artifacts

- Expected invariant: a multi-gigabyte model or simulation artifact is verified
  and served without becoming one `Vec<u8>` in the evidence service.
- Observed: `evidence/artifacts.rs:69` calls `read_blob` for every manifest
  artifact; `read_blob` at `:79-96` calls `ObjectStore::get`, which returns the
  whole blob. `routes/runs/download.rs:93` returns those bytes from the run
  artifact route; `routes/stages.rs:647` does the same with `objects.get` for a
  stage artifact. The stage verifier already uses `objects.hash` and documents
  the full-year bundle as several gigabytes at `stage/verify.rs:73-81`; the model
  service uses `put_file` and `hash` at `model-service/src/bundle.rs:247,257`.
- Root cause: the run finaliser and download routes use the convenience
  `Vec<u8>` API; only the stage verifier and model publisher were migrated to the
  streaming object-store methods.
- Impact: on the documented 5.6 GiB host, a full-year model or simulation
  artifact can exhaust evidence memory during run finalisation, `run fetch`, or
  `stage fetch`. The existing 303 MB download run does not exercise the
  multi-gigabyte case.
- Affected contracts/docs: `docs/workflows/backtest.md:108-110`,
  `docs/architecture/command-surface.md:196`, and the run/stage fetch contracts.
- Dependencies: `ObjectStore::hash` and `get_file` already exist; a streamed file
  response is needed.
- Effort: medium.
- Options:
  - A. Verify with `ObjectStore::hash` (including the legacy key fallback) and
    serve downloads from a verified temporary file or streamed file body.
  - B. Add a bounded streaming reader that hashes while copying and exposes the
    file only after verification.
  - C. Cap artifact size and document the limit; this breaks the supported large
    artifact path and is not recommended.
- Recommendation: A.
- Verification: a fake object store that panics on `get` and supports
  `hash`/`get_file` passes run finalisation and both download routes; a large
  synthetic artifact test records bounded peak memory.

### AUD-2026-12-09-94 — Stage strategy and portfolio load upstream bundles into heap

- Expected invariant: a stage executor streams upstream artifacts to a private
  workspace, as the model stage already does.
- Observed: `stage/strategy.rs:253-280` collects every upstream model artifact
  into `Vec<u8>`; `stage/portfolio.rs:267-290` does the same for strategy
  artifacts; `Workspace::create` takes `&[(String, Vec<u8>)]` at
  `stage/portfolio.rs:326`. The model stage at `stage/model.rs:150-215` uses
  `objects.get_file` and a staging directory guard.
- Root cause: the strategy and portfolio executors predate the streamed model
  path and were not migrated with it.
- Impact: `stage run strategy` on a full-year model artifact, or
  `stage run portfolio` on a large decisions bundle, can OOM the worker even
  though the model stage succeeds.
- Affected contracts/docs: `docs/architecture/stage-surface.md` and the stage
  fetch and model-change workflows.
- Dependencies: none; the staging pattern already exists.
- Effort: medium.
- Options:
  - A. Stream each upstream artifact to a private staging file with `get_file`,
    pass paths into the workspace, and reuse the model staging cleanup guard.
  - B. Add a bounded loader that refuses an artifact above a declared cap.
  - C. Run strategy and portfolio stages inside the backtest worker's existing
    streamed model workspace.
- Recommendation: A.
- Verification: a fake store rejects `get` and supports `get_file`; strategy and
  portfolio stage tests use a large synthetic upstream manifest and bounded peak
  memory.

### AUD-2026-12-09-95 — The target triple is implicit, not pinned

- Expected invariant: the determinism contract's "pinned target triple" is
  explicit and enforced for the release image and the signal path.
- Observed: `AGENTS.md:1134` and the canonical-digest ADR state the invariant.
  `rust-toolchain.toml` pins only the channel and components; there is no
  `.cargo/config.toml` target. The release image relies on
  `docker build --platform linux/amd64` at `.github/workflows/release.yml:282`
  and on the CI runner's architecture.
- Impact: a non-amd64 runner or local build is not refused by the source
  contract; the cross-machine claim is not explicit in the build.
- Affected contracts/docs: `AGENTS.md` section 12, the canonical-digest ADR, the
  release workflow, and `rust-toolchain.toml`.
- Dependencies: the Windows CLI build must not inherit a server target.
- Effort: small.
- Options:
  - A. Pin `--target x86_64-unknown-linux-gnu` in the server image build and
    assert the resulting binary architecture.
  - B. Declare `docker build --platform linux/amd64` as the target identity and
    add an image-architecture check.
  - C. Record the implicit pin as an accepted limitation.
- Recommendation: A, with B as the runtime assertion.
- Verification: the release build log and image metadata name
  `x86_64-unknown-linux-gnu`; a non-amd64 build fails.

### AUD-2026-12-09-96 — The tools index still presents signing as current

- Expected invariant: the current tool documentation matches the unsigned
  release boundary in ADR-PC-001.
- Observed: `tools/README.md:30` says the release evidence tool "signs a digest
  into a Sigstore bundle plus cosign save signed image and verifies it offline",
  while `tools/release.sh:4-8` says signing is retained only for historical
  reproduction and the release path is unsigned. The v1.9.7 note records
  `Image signature: none`.
- Impact: an operator can read the current tool table as requiring a signing key
  or a signed image.
- Affected contracts/docs: `tools/README.md`, `tools/release.sh`, ADR-PC-001.
- Dependencies: none.
- Effort: small.
- Options:
  - A. Describe `sign` and `verify` as historical reproduction commands and name
    the unsigned release path.
  - B. Remove them from the current table and link the ADR.
- Recommendation: A.
- Verification: the tools index names the unsigned boundary; a term or link
  check finds no current signing instruction.

### AUD-2026-12-09-97 — RabbitMQ trusts the platform store as well as the private CA

- Expected invariant: only the private internal CA is trusted for the AMQP
  connection, as stated by `security.md:133-134` and the
  `connect_with_tls` documentation.
- Observed: `connect_state` passes the CA PEM as
  `OwnedTLSConfig.cert_chain` (`rabbitmq.rs:543-552`). In the resolved
  `tcp-stream`/`rustls-connector` versions that field is documented as
  **additional** roots that extend the selected store; `lapin`'s default
  `rustls` feature selects the platform verifier. The container therefore
  trusts its OS roots plus the private CA, not the private CA alone.
- Root cause: the field name suggests a replacement root, but the library
  semantics are additive.
- Impact: a certificate issued by a CA in the platform store, combined with
  control of the internal broker name or DNS, can impersonate the broker. The
  trusted host/network boundary lowers likelihood; the trust mismatch remains.
- Affected docs: `docs/architecture/security.md`,
  `docs/config/2026-11-23/internal-tls.md`, and the `rabbitmq.rs` module comment.
- Dependencies: a rustls root-store or custom-verifier seam in the queue
  adapter.
- Effort: medium.
- Options:
  - A. Build a root store containing only the private CA and install a verifier
    that replaces the platform verifier; add a rejection test for a public-root
    chain.
  - B. Keep the wider trust, record it as accepted residual risk, and add
    certificate/DNS pinning as a compensating control.
- Recommendation: A.
- Verification: a private-CA broker handshake succeeds; a chain from an
  unrelated root fails; the docs and module comment say the same thing.

### AUD-2026-12-09-101 — Browser bundle downloads lose nested artifact names

- Expected invariant: a verified bundle saves every artifact under a distinct
  name, and the manifest names exactly the saved set.
- Observed: `saveArtifact` uses `name.split("/").pop()`
  (`artifacts.ts:68-72`); both the run download-all loop (`RunDetail.svelte:264`)
  and the stage bundle (`stage.ts:199-202`) pass the nested artifact name. The
  fixture contains `execution/provenance.json` and `portfolio/provenance.json`
  (`e2e/portfolio-stage.e2e.ts:28,36`), both become `provenance.json`; the
  manifest still lists both. The shell preserves the relative path
  (`dispatch/run.rs:221-236`).
- Root cause: the browser save helper discards directories.
- Impact: a successful bundle can silently save one file where the manifest
  claims two; the bundle is not complete even though the UI says it is.
- Affected docs: `docs/architecture/client.md` verified-download behavior and
  the run/stage detail screens.
- Dependencies: none.
- Effort: small.
- Options:
  - A. Preserve the relative path in the saved filename and add a same-basename
    regression test.
  - B. Package the verified set server-side as one archive.
  - C. Add a deterministic collision suffix and record the rename in the
    manifest.
- Recommendation: A.
- Verification: browser download-all over the two-provenance fixture saves two
  distinct files; the manifest entries match the saved names.

### AUD-2026-12-09-102 — Printable report uses the live image digest

- Expected invariant: the report attributes the run to the image digest recorded
  in that run's provenance.
- Observed: `RunReport.svelte:181` renders
  `connection().health?.image_digest`; the parent passes only `runId`
  (`RunDetail.svelte:433`), while the recorded digest is available at
  `RunDetail.svelte:515`.
- Root cause: the report component was not given the run provenance and falls
  back to live connection state.
- Impact: a report printed after a deployment upgrade names the wrong image;
  the report is no longer attributable to the run.
- Affected docs: `docs/architecture/client.md:26` and the run report/GUI
  reference.
- Dependencies: a run-detail-to-report prop or a report-contract field.
- Effort: small.
- Options:
  - A. Pass the run detail's `provenance.image_digest` and unavailable reason
    into the report.
  - B. Add the image digest to the report contract and render the recorded
    value.
  - C. Remove the digest from the print header until the recorded value is
    available.
- Recommendation: A.
- Verification: a browser test with a run provenance digest different from the
  live gateway health prints the run's digest.

### AUD-2026-12-09-110 — The release renumbering checker is dead

- Expected invariant: every current-tag-map key appears in the renumbering table,
  and a missing table or a map/table mismatch fails the `releases` checker.
- Observed: `docs/releases/README.md:56` is
  `### Renumbering (2026-11-15 and 2026-11-16)`, while
  `crates/quantrule-governance/src/checks/releases/tags.rs:156` searches for
  `### Renumbering (2026-11-15)`. `table_start` is `None`, so the comparison at
  `:162-199` is skipped. The map has `v1.9.0` through `v1.9.7`
  (`README.md:146-154`); the table ends at `v1.8.0` (`README.md:91`).
  `qr-governance check --checker releases` exits 0.
- Root cause: a literal heading was left behind when the section was renamed, and
  the fixture at `checks/releases/tests.rs:44` still uses the old heading.
- Impact: release-note/tag-map drift can pass the gate; the table and map have
  already drifted by eight rows.
- Affected docs: release index, release workflow map resolver,
  `qr-governance release note --tag`.
- Dependencies: none.
- Effort: small.
- Options:
  - A. Match the current heading by prefix or exact text, fail when the table is
    absent, and add the `v1.9.*` rows.
  - B. Update the fixture to the current heading and add negative tests for a
    missing table and both drift directions.
  - C. Generate the table from the map.
- Recommendation: A + B.
- Verification: the checker fails on the current tree before the table is
  corrected; after correction and negative fixtures, a missing or extra tag is
  reported.

### AUD-2026-12-09-111 — `improvement run-current` targets retired commands

- Expected invariant: a command listed as current in the improvement tooling
  executes the current stage-command surface and writes the current store.
- Observed: `run_current.rs:24-80` builds `report model`, `backtest run`,
  `qualify`, and `analytics evaluate`; the shell reports `unknown command
  'report'` for the first. `improvement.rs:314` defaults `--store-root` to
  `data/improvement`, which AGENTS calls historical v2. The tool README calls the
  command current.
- Root cause: the v2 runner and its tests were not migrated when the command
  surface cut over to the research commands.
- Impact: the documented workflow cannot execute; a user who follows it gets a
  shell error or writes into the historical directory.
- Affected docs: `tools/improvement/README.md`, `data/README.md`,
  `docs/workflows/improvement-workflow.md`, `docs/workflows/run-contract.md`.
- Dependencies: the v3 research commands already exist.
- Effort: small to remove, medium to rewrite.
- Options:
  - A. Retire `run-current` and point to the v3 `research` commands.
  - B. Rewrite it against the current gateway/v3 research surface and current
    store, with an execution test.
  - C. Mark it historical and remove it from the current tool table.
- Recommendation: A unless the human still wants the runner; then B.
- Verification: a real shell-surface execution test passes; no current document
  names `data/improvement` as the write target.

### AUD-2026-12-09-112 — The CI gate can be classified by the PR it evaluates

- Expected invariant: the mode that selects required jobs comes from trusted
  code, not from the pull request under test.
- Observed: `.github/workflows/ci.yml:63-65` runs `cargo run -p
  quantrule-governance -- gate plan` from the PR checkout. `gate.rs:226-278`
  contains the classifier, and the `rust` job is conditional on its output
  (`ci.yml:94-96`). The `docs` aggregator branch checks only `plan_and_check`
  (`ci.yml:286-288`). There is no base-revision classifier and no protected-path
  force to `full`.
- Root cause: the decision code and the code being evaluated are the same tree.
- Impact: a PR that changes the classifier and an engine path can skip the
  required Rust fmt/clippy/test/doc jobs while the aggregate gate reports
  success.
- Affected docs: `docs/workflows/change-scope.md` and the CI gate contract.
- Dependencies: none.
- Effort: small to force full on protected paths; medium for a base-revision
  classifier.
- Options:
  - A. Compute the plan from the base revision.
  - B. Force `full` whenever `gate.rs`, `.github/workflows/ci.yml`,
    `tools/gate.sh`, or a checker source changes.
  - C. Require the full gate for every pull request.
- Recommendation: B now, A as the durable fix.
- Verification: a test PR changing the classifier and an engine path is forced
  to `full`; the aggregator fails if the Rust job is skipped.

### AUD-2026-12-09-118 — Strategy registry drops registered source aliases

- Expected invariant: every event the model can publish has a strategy identity
  with its documented role; a strategy condition on a registered source
  resolves.
- Observed: `docs/registry/indicators.json:1761-1785` declares `sources`
  `[1,2,3,7,8]` for `level.test`; the model's `FAMILIES` at
  `events/codes.rs:324-328` matches. The generated strategy table contains only
  `(1,1,1)` and no source 2, 3, 7, or 8. `event_input.rs:204-216` and
  `event.rs:343-369` filter or reject an identity absent from the table.
- Root cause: `crates/quantrule-backtest/build.rs:59-81` reads the singular
  `source` field and ignores the `sources` array; the generated table is
  independent of `FAMILIES`.
- Impact: a strategy cannot name level events on EMA50, EMA200, or confirmed
  pivots even though the registry marks them signal.
- Affected docs: registry `level.test`/`level.cross`/`level.break` rows and the
  strategy event contract.
- Dependencies: build-time registry generation.
- Effort: small.
- Options:
  - A. Expand every `sources` array in `build.rs`, merge roles, and assert every
    model-emitted identity is present.
  - B. Emit only source 1 in the model; this loses documented events.
  - C. Add a registry completeness checker.
- Recommendation: A + C.
- Verification: a source/identity parity test covers all 150 events; a strategy
  condition on source 7 resolves.

### AUD-2026-12-09-119 — Strategy conditions cannot distinguish same-triple events

- Expected invariant: a strategy condition names exactly one registered event;
  the event code is the runtime identity, and a correlated event is not a second
  vote.
- Observed: `Condition::Event` has no event-code field
  (`strategy/event.rs:94-111`); matching filters only type, subtype, source
  (`:169-177`). The registry has active collisions: codes 43/44/45 share
  `(3,11,6)` and codes 106/107/108/109 share `(3,10,37)`. `EventView` carries
  `event_code` (`event_input.rs:218-225`) but the condition never reads it.
- Root cause: the condition schema predates the explicit event identity; the
  triple was treated as unique.
- Impact: a strategy naming one event can match a different correlated event or
  return `Hold` when directions disagree; this is the double-counting problem
  the registry code is meant to prevent.
- Affected docs: `docs/registry/README.md:71,84`, the strategy config contract,
  and the event/pack definitions.
- Dependencies: strategy config schema and pack parser.
- Effort: medium.
- Options:
  - A. Add `event_code` to `Condition::Event` and match it exactly.
  - B. Make the triple unique by splitting or renaming colliding events.
  - C. Keep the triple only when it resolves unambiguously and require the code
    for collisions.
- Recommendation: A.
- Verification: a collision fixture with two events sharing a triple proves only
  the named code matches; a pack that names an ambiguous triple is rejected.

### Minor and Info findings

The remaining findings are recorded in the table so the Planner can triage them
without a second audit. In summary:

- AUD-98 is a queue-less submission contract drift; the code refuses before the
  outbox row, while three current documents say the row commits.
- AUD-99 is a text-logging redaction gap; JSON mode redacts, text mode does not.
- AUD-103 through AUD-108 are browser or shell parity/state defects with direct
  reproductions in the table.
- AUD-113, AUD-115, and AUD-117 are stale current documentation.
- AUD-114 is a best-effort backup/restore cleanup that can exit 0 after leaving
  services stopped or objects stale.
- AUD-120 is an analytics parse failure on a valid absent volume.
- AUD-95, AUD-96, AUD-100, AUD-109, and AUD-116 are contract, documentation, or
  local-hardening observations.

## Verification performed

| Check | Command | Observed |
|---|---|---|
| Workspace gate | `tools/gate.sh` | `gate passed: full`; exit 0 |
| Rust tests | full gate, `cargo test --workspace --no-fail-fast` | 4,016 passed, 0 failed, 53 ignored |
| Formatting and lints | full gate, `cargo fmt --all -- --check` and `cargo clippy --workspace --all-targets -- -D warnings` | pass |
| Rust documentation | full gate, `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps` | pass |
| Governance checkers | `qr-governance check --all` | `governance check ok` |
| Release-marker checker | `qr-governance check --checker current-release` | `governance check ok` despite the stale markers in finding 91 |
| Release-table checker | `qr-governance check --checker releases` | `governance check ok` despite the map/table drift in finding 110 |
| Retired shell commands | `target/debug/quantrule report model --help`; `target/debug/quantrule fetch --help` | both exit 1 with `unknown command` (finding 111 and 115) |
| Browser type check | `cd apps/web && bun run check` | 0 errors, 0 warnings |
| Browser unit tests | `cd apps/web && bun test` | 301 passed, 0 failed |
| Browser build | `cd apps/web && bun run build` | built; one chunk-size warning (869.32 kB) |
| Browser end-to-end | `cd apps/web && bun run e2e` | 167 passed, 1 skipped |
| Command surface | `jq '.commands | length' contracts/client-surface.json`; generated table count | 98 commands; 98 generated rows |
| Registry counts | `jq` over `docs/registry/indicators.json` and `validation.json` | 49 indicators, 150 active events, 199 validation claims |
| Tree state | `git status --short --branch` | clean `main` at the baseline before the audit record |

## Coverage and limitations

- Reviewed: workspace layout and dependency direction; command surface and
  client parity; release and record consistency; model/event registry counts;
  signal-path purity and determinism guards; profile and session boundary;
  gateway header and path allowlists; object-store verification and finalisation;
  stage and browser test coverage.
- No Critical finding was confirmed. The twelve Major findings cover release
  identity and evidence drift, the release-table gate, the CI classifier, two
  large-artifact paths, RabbitMQ TLS scope, two browser data-integrity defects,
  a retired improvement command, and two strategy event-identity defects. The
  remaining findings are documented in the table and the minor/info summary.
- Not executed: a live RabbitMQ TLS handshake, the composed tier, the multi-host
  harness, the HA lab, backup and restore, a published-image pull, or an external
  PostgreSQL/RabbitMQ run. The 53 ignored gate tests are the external-database,
  broker, manual benchmark, and fixture-regeneration tests recorded by the full
  gate; they are not evidence of a pass.
- The audit did not read an earlier audit or refactor document. It did read the
  committed release reports and release notes because they are the evidence under
  review.
- The browser build emits a single 869 kB chunk warning. It is a performance
  observation, not a confirmed defect, and is not counted as a finding.
- This audit is read-only. It records no fix implementation, issue, plan, or PR.

## Links

- Audit format: [docs/audits/README.md](../README.md)
- Audit workflow: [docs/workflows/audit-workflow.md](../../workflows/audit-workflow.md)
- Remediation plan: [full-project independent audit remediation](../../execution-plans/2026-12-09/full-project-independent-audit-remediation.md)
- AI transparency: [full-project independent audit log](../../ai-transparency-log/2026-12-09/full-project-independent-audit.md)
- Planner action: the remediation plan is `Verified`; all findings are
  `Verified` by the independent Improvement Verifier on 2026-12-10.

---

*Published audit. Findings are Verified; the remediation plan is
[`docs/execution-plans/2026-12-09/full-project-independent-audit-remediation.md`](../../execution-plans/2026-12-09/full-project-independent-audit-remediation.md).
No document in this folder is a remediation plan.*
