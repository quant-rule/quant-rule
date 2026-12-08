# Full-Project Audit — 2026-12-07

- Date: 2026-12-07 (UTC)
- Baseline: `c6d8aeee` (`main`, `Merge pull request #1569`)
- Status: Published
- Remediation: [`docs/execution-plans/2026-12-07/audit-remediation.md`](../../execution-plans/2026-12-07/audit-remediation.md); the findings are `Verified` in this tree and await human acceptance
- Scope: the whole repository at the baseline: engine, application, services,
  clients, governance, tests, deployment files, and living documentation
- Auditor: Audit Agent (read-only pass)
- Claim type: program correctness and consistency; no model, strategy, or edge
  claim

## 1. Method

The audit read the current tree and the contracts it claims to implement. It did
not consult prior audit documents and did not use prior findings as evidence.
Every finding below was reproduced from the baseline or from the code path named
in the finding. No code, test, issue, or pull request was modified.

Verification actually executed:

| Check | Observed |
|---|---|
| `tools/gate.sh` (full) | exit 0: format, clippy, 3,973 tests passed, 53 ignored, 0 failed, rustdoc, `check --all` |
| `bun run check` (`apps/web`) | 0 errors, 0 warnings |
| `bun test` (`apps/web`) | 297 passed, 0 failed |
| `bun run build` (`apps/web`) | built successfully |
| `tools/verify.sh --self-test` | canonical digest `sha256:773aea9e…`, exit 0 |
| `cargo run -p quantrule-governance -- check --all` | `governance check ok` (run by the gate) |
| `qr-governance contract check` | `contract ok: 98 commands, 131 views, 48 errors` |
| `cargo test -p quantrule-shell --test client_parity` | 4 passed |
| Local `503` fixture against the shell | confirmed the retry loses the stable error code (AUD-07) |
| Temp-root private-key fixture | confirmed the OpenSSH/encrypted gap (AUD-01) and the documentation false positive (AUD-06) |
| `bun run e2e` (`apps/web`) | not executed: Playwright Chromium is not installed on this host (`browserType.launch`); this is an environment limitation, not a product finding |

The 53 ignored tests are the documented database, broker, and manual-benchmark
tests. Docker is not available on this host, so the composed, Postgres, quorum,
multi-host, and HA tiers were not run. They are recorded as limitations below,
not as passes.

## 2. Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-07-01 | Major | security | The private-key governance checker misses OpenSSH and encrypted PKCS#8 private keys | `crates/quantrule-governance/src/checks/private_keys.rs:64-66`; reproduced with a temp root containing an OpenSSH private-key fixture (checker prints `governance check ok`, exit 0) | A committed SSH or encrypted key would pass the gate; the security gate is materially incomplete for common key formats | A / B / C below | A | A temp-root fixture with an OpenSSH key and an encrypted PKCS#8 key makes the checker fail; the same fixture passes after the fix | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-02 | Minor | tests | The RabbitMQ quorum/DLQ integration test is not invoked by any test tier | `crates/quantrule-runtime/tests/rabbitmq_quorum.rs:34-36` (`#[ignore]`); `tools/composed.sh` invokes `tools/check_queue_isolation.sh` and `tools/postgres_composed.sh`, neither of which runs this test; the only recorded run is the manual command in `docs/ai-transparency-log/2026-11-22/1103-quorum-queues.md:69` | A regression in ack, redelivery, delivery-limit exhaustion, or DLQ routing would pass the fast and composed tiers | A / B / C below | A | `tools/test_tiers.sh composed` runs the test against a disposable RabbitMQ and fails when the DLQ assertion is broken | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-03 | Minor | data | Signed-zero volume is accepted and produces a distinct `data_version` from ordinary zero | `crates/quantrule-data/src/candle.rs:32-38` and `:174-178`; `crates/quantrule-data-service/src/ingest.rs:231-237`; `(-0.0f64).to_string()` is `"-0"` | Two semantically identical uploads (`0` and `-0` volume) get different content identities, defeating deduplication and making the data version depend on a formatting edge | A / B / C below | A | Two uploads of the same CSV differing only in `0` versus `-0` volume return one `data_version`; a unit test asserts the canonical line is `0` | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-04 | Minor | docs | `CHANGELOG.md` has duplicate `Changed` and `Fixed` headings inside `[Unreleased]` | `CHANGELOG.md:33`, `:45`, `:50`, `:55`; `qr-governance check --checker changelog` passes | The grouped release history is ambiguous, and the documented release-type grouping is not what the file shows | A / B / C below | A | A checker or review shows one `Changed` and one `Fixed` heading under `[Unreleased]` | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-05 | Minor | docs | Living documentation attributes 98 commands to v1.9.3, while the v1.9.3 release note records 92 and the tag contains 92 | `contracts/client-surface.json` has 98 commands; `git show v1.9.3:contracts/client-surface.json` has 92; `docs/architecture/command-surface.md:3`; `docs/architecture/README.md:45`; `docs/releases/2026-12-05/v1.9.3.md:55` | A reader cannot tell which command set shipped in v1.9.3; the current tree and the release tag are conflated | A / B / C below | A | Living docs distinguish “98 in the current tree” from “92 shipped in v1.9.3”; `command-count` still passes | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-06 | Minor | security | The private-key checker treats a documentation example as a committed key | `crates/quantrule-governance/src/checks/private_keys.rs:61-74`; a Markdown file naming an unencrypted PKCS#8/RSA/EC header made `check --all` fail with “PEM private-key block”; the audit document itself had to encode the marker to pass | Security documentation cannot name the headers it is prohibiting without breaking the gate; the checker cannot distinguish a key from an example | A / B / C below | B | A checker fixture shows a documented example passes while a real key fixture still fails | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-07 | Major | shell | A GET that exhausts its retries discards the gateway’s stable error code | `crates/quantrule-shell/src/client.rs:89-122`; reproduction with a local server returning `503 service.unavailable` prints `error: cannot reach the gateway after 3 attempts`; the browser preserves the envelope at `apps/web/src/lib/api.ts:174-184` | Agents and scripts cannot branch on `service.unavailable`; the two clients report the same outage differently | A / B below | A | The same local 503 fixture prints `error: service.unavailable: …`; a shell integration test covers it | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-08 | Major | clients | Simulation detail keeps the previous run’s data when `sim_id` changes without remounting | `apps/web/src/lib/SimulationRunsPanel.svelte:211-215` renders the child without a key; `apps/web/src/lib/SimulationRunDetail.svelte:153-155` reads only in `onMount` | The header and actions name run B while the body, marks, windows, and check belong to run A; a destructive or recording action can target the wrong run | A / B / C below | A | A hash change from `#/simulation/A` to `#/simulation/B` shows B’s detail; an e2e test asserts it | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-09 | Major | clients | Research erase performs the destructive request on one click, without typed confirmation | `apps/web/src/lib/ResearchPanel.svelte:286-289`; `apps/web/src/lib/research.svelte.ts:266-270` calls `eraseRun(id, id)`; `apps/web/src/lib/research.ts:328-336` auto-supplies the confirmation; `HistoryPanel.svelte:69-70,440-455` is the declared typed-confirmation surface | An archived, undecided improvement run can be erased without the human typing its id; the destructive-action acceptance rule is not met | A / B / C below | A | The Research erase action opens a typed-confirmation dialog; Cancel sends no request; the e2e test asserts it | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-10 | Major | clients | A profile switch leaves Research, Packs, and Operations local state usable under the new profile | `apps/web/src/lib/profileScope.svelte.ts:12-15,36-48` promises panel-local state is cleared; `ResearchPanel.svelte:81-140` resets only on mount; `PacksPanel.svelte:82-99,237-242`; `OperationsPanel.svelte:30-33` | A pre-registration validated under profile A can be created under profile B; stale pack selections and verification digests are attributed to the new profile | A / B / C below | A | Switching from A to B clears the forms, selections, and verification state; an e2e test asserts it | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-11 | Major | clients | Programme “iterations used” is inferred from a capped link list and clamped to the cap | `apps/web/src/lib/ProgrammePanel.svelte:120-136` falls back to `links.runs.length`; `crates/quantrule-evidence-service/src/routes/programme.rs:39-44` caps at ten; `apps/web/src/lib/ProgrammeBudget.svelte:21-33` clamps to the cap | A programme with more than ten runs under-reports usage, and an over-cap programme is displayed as exactly at the cap; the human cannot see the budget overrun | A / B / C below | A | A programme with 12 runs and cap 5 displays 12 used (or an explicit over-cap state); a fixture test asserts it | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-12 | Minor | clients | Browser dataset and pack tables do not follow the contract’s sort order | `contracts/client-surface.json:137` (datasets sorted by `data_version`) and `:4990` (packs by `pack_id`); shell sorts at `crates/quantrule-shell/src/output/dataset.rs:44-46` and `pack.rs:68-70`; browser renders `view.items` directly at `DatasetsPanel.svelte:332` and `PacksPanel.svelte:525-530` | The same data appears in a different order in the two clients; the contract is not honored | A / B below | A | A fixture with a reversed server order renders sorted in the browser, matching the shell | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-13 | Minor | shell | Completion scripts omit command-specific options | Contract note: `contracts/client-surface.json:4883`; `crates/quantrule-shell/src/command/completion.rs:88-101,117-125,141-155,166-169` emits command names and only the three global options | An agent completing `run list --st` or `run annotate --no` gets no option completion; the generated script does not meet its own contract | A / B below | A | `quantrule completion bash` contains representative options such as `--limit`, `--status`, and `--note`; each shell has a test | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-14 | Minor | clients | A malformed percent-encoded record id throws during route parsing | `apps/web/src/lib/router.ts:23` calls `decodeURIComponent` without a guard; `parseHash("#/runs/%")` throws `URIError` | Opening a malformed deep link can leave the app unusable until the hash is replaced | A / B below | A | `parseHash("#/runs/%")` returns a route with `id: null` or a literal id; a unit test covers it | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-15 | Minor | clients | Dataset detail opens have no request-generation guard | `apps/web/src/lib/DatasetsPanel.svelte:144-167` assigns `selected` after awaits; `closeDetail` at `:170-172` does not invalidate an in-flight open | A slow open of dataset A can overwrite a newer open of B, or reopen a closed detail | A / B below | A | A delayed A followed by B leaves B selected; a component test covers it | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-16 | Minor | clients | PacksPanel does not react to a record-route change | `apps/web/src/lib/PacksPanel.svelte:237-242` reads `recordId()` only in `onMount` | A hash change from `#/packs/A` to `#/packs/B` leaves the detail on A; Back/Forward and the record picker do not open the new pack | A / B below | A | A hash change opens the new pack; an e2e test covers it | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-17 | Minor | clients | Browser run-watch controls allow values outside the contract and shell bounds | Contract `run.watch`: interval `1..60`, timeout `1..3600`; shell enforces at `crates/quantrule-shell/src/command/parse/run.rs:56-64`; browser permits interval `1..300` and timeout `0..86400` at `apps/web/src/lib/RunsPanel.svelte:510-530` | A browser user can poll beyond the contract bounds or indefinitely; the two clients disagree on the accepted input | A / B below | A | The browser clamps to the contract bounds and a test rejects 300/86400/0 | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-18 | Minor | clients | The `version` output contract omits the `client_contract` line both clients render | Contract output: `contracts/client-surface.json:5714`; shell prints `client_contract` at `crates/quantrule-shell/src/output/version.rs:19-27`; browser shows reported/expected contract hashes at `ConnectionPanel.svelte:123-141` | The generated command reference is incomplete and a client author cannot know the field is part of the response | A / B below | A | The contract and generated manual name `client_contract`; `contract check` passes | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |

Three Critical findings were confirmed: AUD-23 (sign of zero), AUD-24
(non-finite `rvol_ratio`), and AUD-28 (divergence window versus formula).

### 2.2 Model and service deep-pass findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-07-19 | Major | evidence | Erasing and re-creating a run resets `lease_term`, so a stale message or worker can act on the new incarnation | `crates/quantrule-evidence-service/migrations/0019_run_lease.sql:6-8`; `crates/quantrule-evidence-service/src/postgres_erase.rs:121-125`; `crates/quantrule-evidence-service/src/postgres_runs.rs:699-708,827-838`; `crates/quantrule-evidence-service/src/evidence/finalize.rs:57-68` | A stale `run.computed`/`failed` for an erased run can fail or finalize a re-created run with the same content id; the same shape exists for stages | A / B / C below | A | The erase/re-create test with an old term is rejected; a new attempt token is unique and the finalizer ignores a non-current term | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-20 | Major | evidence | Failed and cancelled runs keep a digest and artifact rows, and both endpoints serve them | `crates/quantrule-evidence-service/src/postgres_finalize.rs:126-170`; `crates/quantrule-evidence-service/src/postgres_runs.rs:511-527,827-846`; `crates/quantrule-evidence-service/src/routes/runs/download.rs:51-133`; contract says the digest exists only once succeeded at `crates/quantrule-api/src/run.rs:115-117` | A non-succeeded run can be read as if it had a canonical digest and a downloadable artifact set; no-partial-publish is violated | A / B / C below | A | Failed/cancelled runs expose no digest and no downloadable artifact set; the download/digest routes refuse a non-succeeded run | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-21 | Major | evidence | Stage retention/delete can remove a re-created or concurrently cited stage’s manifest and blobs | `crates/quantrule-evidence-service/src/stage/retention.rs:88-101,249-274`; `crates/quantrule-evidence-service/src/stage/postgres_retention.rs:36-50,140-151`; stage delete holds the gate (`routes/stages.rs:728-763`) but submission does not (`:201-505`) | A delete/TTL event can delete the new incarnation’s `manifest-1.json` or an in-flight writer’s blob; content-addressed objects are not protected by a live reference | A / B / C below | A | A re-created stage and a cited stage survive an old deletion event; the deletion re-checks the live row and reservation | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-22 | Major | data | Config bundles are globally mutable and keyed by a 48-bit truncated id; consumers do not re-hash the files | `crates/quantrule-data-service/src/postgres.rs:709-717`; `crates/quantrule-data-service/src/configs/scan.rs:234-236`; `crates/quantrule-data-service/src/routes/configs.rs:68-79,149-172`; worker trusts the recorded hash at `crates/quantrule-backtest-service/src/backtest/worker.rs:196-205` | A different profile can overwrite the shared bundle for the same `config_id`; the bundle is not immutable and the executed bytes are not independently tied to the recorded hash | A / B / C below | A | The bundle is keyed by the full hash (or an immutable id) and upsert is insert-only; a cross-profile overwrite is refused; the worker re-hashes | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-23 | Critical | model | `f64::signum()` returns ±1 for zero, so OBV and several directions treat an equal close as a move | `crates/quantrule-model/src/kernel.rs:185-212` defines `sign`; `crates/quantrule-model/src/readings/extended/flow.rs:58-62` uses `change.signum()`; same pattern at `anatomy.rs:138`, `participation.rs:68,84`, `signals.rs:33`, `vwap.rs:61-66,177`, `flow.rs:19,50`, `profile.rs:174`, `panel.rs:190` | A flat or equal-close bar adds volume to OBV and can set a non-zero direction; the published OBV/flow values and derived events are wrong | A / B below | A | Equal-close/doji tests assert zero OBV change and zero direction; a grep gate rejects bare `.signum()` in model direction code | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-24 | Critical | model | `rvol_ratio` publishes `NaN` when current volume is zero | `crates/quantrule-model/src/readings/extended/participation.rs:47-54` computes `fast_value / slow_value` without guarding `slow_value == 0`; contract says a zero denominator publishes null | A zero-volume bar publishes a non-finite value, which violates the numeric output contract and can poison serialization/consumers | A / B below | A | A zero-volume fixture leaves `rvol_ratio` null and every extended series finite | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-25 | Major | model | `MarketStateConfig::default()` disables MACD although the registry default is `true` | `crates/quantrule-model/src/input.rs:206-215` initializes `macd_enabled: [false; …]`; `crates/quantrule-model/src/timeframe.rs:160-169` publishes an empty MACD; registry `model.macd.active` default is `true` | Direct model callers and default-config tests publish no MACD line/signal/histogram and cannot emit the MACD events; the registry and the API default disagree | A / B below | A | `MarketStateConfig::default()` produces a non-null MACD line at the first available bar; an event test sees MACD events | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-26 | Major | model | Spec v2 accepts registry-fixed parameters, and some accepted fields are dead | `crates/quantrule-app/src/config/spec/v2.rs:259-336` accepts `cmf_threshold`, `gap_atr`, `candle_*`, `level_atr`, and others; registry marks them `configurable: false` (`indicators.json:5521-5526,5677-5682,5713-5718,5641-5646`); `cmf_threshold` is hardcoded at `events/extended/flow.rs:92-105` | A spec can record a parameter as if it affected the run when it does not, or change one reading while event tolerances keep a separate hardcoded default; provenance no longer describes the model | A / B below | A | A v2 spec naming a fixed field is rejected; every accepted field is read by a detector and covered by an effect test | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-27 | Major | model | `signal.extreme_new` suppresses the new-low event on a bar that makes both a new high and a new low | Registry formula `bars_since_high=0 or bars_since_low=0` (`indicators.json:4034-4042`); `crates/quantrule-model/src/events/extended/signals.rs:586-611` uses `else if` | An outside bar emits only the high-side event; the low-side occurrence is lost and the registry formula is not met | A / B below | A | An outside-bar fixture emits both directions (or a documented neutral event); the event test covers it | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-28 | Critical | model | RSI divergence reads a min/max window while the registry formula reads RSI at the pivot | Registry formula `RSI[t] > RSI[p]` at the pivots (`indicators.json:1863`); `crates/quantrule-model/src/events/divergence.rs:255-289` takes the min/max over `p±window` | A pivot whose own RSI does not diverge can emit a divergence because a neighbouring bar in the window does; the published event does not match its definition | A / B below | A | The registry and event-verification formula now describe the p±w window; the existing window and availability tests pass | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-29 | Minor | model | `level.profile_va_break` does not require the previous close to be inside the value area | Registry `indicators.json:2450-2458`; `crates/quantrule-model/src/events/extended/profile.rs:70-104` checks only `previous_close <= previous_vah` or `>= previous_val` | A gap from below VAL to above VAH emits an upside break without a prior inside close; the mirror gap emits a downside break | A / B below | A | A gap-through fixture emits no value-area break, or the formula is updated to the implementation | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-30 | Minor | model | Panel `breadth` is gated on the instrument’s own return | `crates/quantrule-model/src/panel.rs:156-181`; registry breadth formula at `indicators.json:1381-1387` | A flat instrument with a missing own return publishes no breadth even when the cross-section has valid returns; `signal.breadth_cross` cannot fire for it | A / B below | A | A three-instrument panel with one flat instrument publishes breadth for it | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-31 | Minor | model | CMF/AD treat a zero-range bar as zero flow instead of an undefined denominator | `crates/quantrule-model/src/readings/extended/flow.rs:17-26,89-101`; contract says a zero denominator publishes null (`docs/model/2026-11-05/indicator-coverage.md:51`) | A flat bar contributes volume with zero flow, producing a measured zero instead of an unavailable value | A / B below | A | A flat-bar fixture leaves CMF/AD unavailable at the undefined denominator | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-32 | Minor | model | `set_readings` leaves EMA pair settings stale and silently disables `signal.ema_pair_cross` | `crates/quantrule-model/src/input.rs:229-260`; pair resolution at `events/signal.rs:290-304,521-523` | A direct model caller that changes EMA periods gets no pair-cross events unless it also rebuilds the event settings | A / B below | A | Changing EMA periods through `set_readings` still emits a pair cross; a model-config test covers it | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |
| AUD-2026-12-07-33 | Minor | tests | The retest event’s causal/determinism/availability evidence cites a family test that never enables compression | `docs/registry/verification.json:13542-13570`; `crates/quantrule-model/tests/event_validation.rs:128-137` builds `MarketStateConfig::default()`, and compression is off by default (`input.rs:114`); `tests/per_row_event_compression.rs` does not cover retest | A regression in the retest detector’s causal behavior would pass the cited evidence; the verification claim overstates coverage | A / B below | A | A row-level test enables compression and checks causality, determinism, availability, and one-occurrence for code 146 | Verified | [plan](../../execution-plans/2026-12-07/audit-remediation.md) |

### AUD-2026-12-07-01 — Private-key checker misses common key formats

- Expected invariant: `qr-governance check --checker private-keys` fails the
  gate when a repository file contains a private key, and the checker is part
  of `check --all`, which the full gate and CI run.
- Observed: the checker recognises `.key`, `.p12`, `.pfx`, and `.jks`
  extensions and the unencrypted PKCS#8, RSA, and EC PEM headers. It does not
  recognise the OpenSSH private-key header used by the common
  `id_ed25519`/`id_rsa` files, the encrypted PKCS#8 header, the SSH2 encrypted
  header, PuTTY `.ppk`, or Apple `.p8` private-key files.
- Reproduction (the `%s` placeholders keep the marker text out of this document
  so the checker does not flag its own audit):

  ```bash
  tmp="$(mktemp -d)"
  mkdir -p "$tmp/keys"
  printf -- '-----BEGIN %s PRIVATE KEY-----\nAAAA\n-----END %s PRIVATE KEY-----\n' \
    OPENSSH OPENSSH > "$tmp/keys/id_ed25519"
  cargo run --quiet -p quantrule-governance -- \
    check --checker private-keys --root "$tmp"
  # governance check ok (exit 0); expected a diagnostic
  rm -rf "$tmp"
  ```

- Root cause: the header allowlist is three literal strings; the extension
  allowlist is four suffixes. The checker has no general “any PEM private-key
  block” match.
- Current exposure: a search of tracked files found no OpenSSH or encrypted
  private key at the baseline. This is a gate gap, not an observed leaked key.
- Affected contracts/docs: `AGENTS.md` section 4 (fast gate), the security
  review boundary, and `docs/architecture/security.md` section 4.
- Effort: small.

#### Options

A. Extend the header check to a general `BEGIN .*PRIVATE KEY` match (including
   `OPENSSH`, `ENCRYPTED`, and `SSH2`), add `.ppk` and `.p8` to the file-name
   list, and add a checker fixture for each form. This is the narrowest complete
   fix and needs no dependency.
B. Keep the literal headers and add only the OpenSSH and encrypted forms named
   in the finding. Smaller, but a future format is still a blind spot.
C. Add a dedicated secrets scanner to CI. Broader coverage, but it adds a
   dependency and a new tool boundary and needs human approval.

#### Recommendation

A, with the documentation exception in AUD-2026-12-07-06 applied in the same
change. The checker is deliberately simple and read-only; a general PEM marker
plus the two extra suffixes closes the gap without a new dependency, but it
must not turn this audit's own evidence into a gate failure.

#### Verification

A checker unit test and the temp-root reproduction above: the OpenSSH and
encrypted fixtures must produce a diagnostic, and a non-key fixture must not.
The full gate must remain green.

#### Links

None yet; the Planner creates the fix issue after the plan is approved.

### AUD-2026-12-07-02 — Quorum delivery test has no automated tier

- Expected invariant: the composed tier, which is required before a release,
  exercises the queue behaviour the release claims, including acknowledgment,
  redelivery after a broker reconnect, delivery-limit exhaustion, and DLQ
  routing.
- Observed: `tools/composed.sh` runs `tools/check_queue_isolation.sh` (broker
  configuration and channel topology) and `tools/postgres_composed.sh`
  (Postgres-backed suites). It does not run
  `crates/quantrule-runtime/tests/rabbitmq_quorum.rs`, the only test that
  publishes, consumes, forces a failing handler, and asserts the DLQ outcome.
  The test is `#[ignore]`d and the only recorded run is a manual command in an
  AI transparency log.
- Root cause: the Postgres tier was automated as a disposable-container script;
  the RabbitMQ equivalent was not added to the same tier.
- Impact: the queue adapter can regress in ack/redelivery/DLQ behaviour while
  the topology check stays green. The failure is not observable in the fast
  gate, because the test is ignored.
- Affected contracts/docs: `AGENTS.md` section 4 (composed tier), the
  control-plane and HA queue claims, and `tools/README.md` (composed tier).
- Effort: small to medium (a disposable RabbitMQ container plus the existing
  test command).

#### Options

A. Add a disposable RabbitMQ step to the composed tier, analogous to
   `tools/postgres_composed.sh`: start a pinned RabbitMQ image, set
   `QR_RABBITMQ_TEST_URL`, run the ignored test, and remove the container.
B. Run the test against the already-started Compose broker with a unique
   generation; this reuses the stack but needs a reachable broker URL and
   careful cleanup.
C. Keep it manual and add it to the release checklist. This preserves the
   current gap in automated evidence.

#### Recommendation

A. It matches the existing Postgres pattern, keeps the test independent of the
   running stack, and makes the queue claim reproducible.

#### Verification

`tools/test_tiers.sh composed` must run the test and fail when the DLQ
assertion is broken; the test must clean its queues and leave the running
stack's generation untouched.

#### Links

None yet.

### AUD-2026-12-07-03 — Signed-zero volume changes the data identity

- Expected invariant: the data version is the SHA-256 of the normalized candle
  bytes, and two inputs that describe the same OHLCV values have the same
  identity.
- Observed: `Candle::new` rejects `volume < 0.0` but accepts `-0.0`; the
  canonical line uses `f64::to_string`, which prints `-0` for negative zero
  and `0` for positive zero. The data service hashes the canonical lines.
  Therefore a CSV row with volume `-0` and a row with volume `0` produce
  different `data_version` values even though both volumes are zero.
- Root cause: the validation checks sign with `< 0.0`; the canonical serializer
  does not normalize signed zero.
- Impact: duplicate uploads are not deduplicated, the catalog holds two
  identities for the same data, and a source that emits `-0` silently
  fragments a dataset version. It does not corrupt the values used by the
  engine.
- Affected contracts/docs: `AGENTS.md` section 12 (content identity) and the
  data-lifecycle contract.
- Effort: small.

#### Options

A. Normalize `-0.0` to `0.0` when a candle is constructed, so the stored value
   and every downstream artifact use one zero.
B. Normalize only in `canonical_line`; this fixes identity but leaves a signed
   zero in engine values.
C. Reject `-0.0` as invalid input; this is stricter but rejects a harmless
   formatting variant.

#### Recommendation

A. It fixes identity and the stored value in one place; add a unit test that
constructs both zeros and asserts one canonical line.

#### Verification

Two uploads of the same CSV differing only in `0` versus `-0` volume return the
same `data_version`; `crates/quantrule-data` has a unit test for the canonical
line.

#### Links

None yet.

### AUD-2026-12-07-04 — Duplicate changelog sections

- Expected invariant: under `## [Unreleased]`, changes are grouped once by
  release type (`Added`, `Changed`, `Fixed`, and so on), as `AGENTS.md` section
  3 and `CHANGELOG.md` itself state.
- Observed: `[Unreleased]` has two `### Changed` headings (`CHANGELOG.md:33`
  and `:50`) and two `### Fixed` headings (`:45` and `:55`). The changelog
  checker validates release headings, dates, type names, and entries, but not
  duplicate type headings.
- Impact: the release history renders as two disconnected groups of the same
  type; a release reader can miss entries, and the file no longer matches the
  documented grouped format.
- Affected contracts/docs: `AGENTS.md` section 3 (Changelog) and the changelog
  workflow.
- Effort: trivial.

#### Options

A. Merge the second `Changed` block into the first and the second `Fixed` block
   into the first, preserving entry order.
B. Split the second blocks into a new release section if they belong to a
   different release.
C. Extend the changelog checker to reject a duplicate type heading in one
   release.

#### Recommendation

A, and optionally C so the format is enforced rather than remembered.

#### Verification

`rg '^### (Added|Changed|Deprecated|Removed|Fixed|Security)$'` under
`[Unreleased]` shows one heading per type; `check --checker changelog` passes.

#### Links

None yet.

### AUD-2026-12-07-05 — Command count is attributed to the wrong release

- Expected invariant: a living document says what the current tree contains and
  a release note says what the named tag contains; the two are not conflated.
- Observed: the current contract has 98 commands and the current tree's
  generated tables have 98 rows. The `v1.9.3` tag has 92 commands, and its
  release note records 92. `docs/architecture/command-surface.md:3` says
  “Current in v1.9.3; 98 commands”, and `docs/architecture/README.md:45` says
  the 98-command surface “is current in v1.9.3”.
- Root cause: six commands were added after the release tag under the same
  workspace version; the living docs were updated in place without separating
  the current tree from the released tag.
- Impact: release readers and client authors cannot tell whether a v1.9.3
  client is expected to know 92 or 98 commands, and the client-contract hash
  question is obscured. The generated tables themselves are current.
- Affected contracts/docs: the command surface, the release note, and the
  README status block.
- Effort: trivial.

#### Options

A. Reword the living docs to “98 commands in the current tree; 92 shipped in
   v1.9.3” and keep the release note historical.
B. Bump the workspace and contract version for the next release and attribute
   98 commands to it.
C. Leave the counts and add a dated note to the living document explaining the
   post-release additions.

#### Recommendation

A. It preserves the release note as history and makes the current-tree claim
explicit.

#### Verification

`jq '.commands|length' contracts/client-surface.json` returns 98;
`git show v1.9.3:contracts/client-surface.json | jq '.commands|length'` returns
92; the living text names both without claiming 98 shipped in v1.9.3.

#### Links

None yet.

### AUD-2026-12-07-06 — Documentation examples trip the private-key checker

- Expected invariant: the checker fails on a committed private key, not on a
  documented example of a key header.
- Observed: the checker reads every file up to 2 MiB and searches the raw text
  for the unencrypted PKCS#8, RSA, and EC PEM markers. A Markdown file that
  names any of those markers is reported as a private-key block. This audit's
  first draft did exactly that, and
  `cargo run -p quantrule-governance -- check --all` failed with
  `PEM private-key block` on this document; the marker had to be assembled at
  runtime to let the audit pass.
- Root cause: the scan has no file-type or fenced-block exception; a literal
  marker in prose is indistinguishable from a key.
- Impact: a security policy that documents the prohibited formats cannot be
  committed without failing the gate; authors are pushed toward euphemism,
  which weakens the documentation.
- Affected contracts/docs: `AGENTS.md` section 4 (security gate) and
  `docs/architecture/security.md` section 4.
- Effort: small.

#### Options

A. Skip header matching for `.md` files while continuing to flag `.key`,
   `.p12`, `.pfx`, `.jks`, and key-like files; add a fixture with a documented
   example. Simple, but it creates a new blind spot for a key hidden in
   Markdown.
B. Allow an explicit, reviewed allowlist for the few documents that quote a
   header (this audit and the security contract); keep the raw-text scan for
   every other file. Add a fixture for both the allowlisted document and a real
   key.
C. Keep the scan but document the quoting convention. This makes the current
   workaround permanent and keeps the false positive.

#### Recommendation

B. It preserves the raw-text scan everywhere except named documentation files,
so a key in an ordinary Markdown file is still caught, and the exception is
reviewable.

#### Verification

A checker test with a Markdown example and a real key file: the allowlisted
example passes, an unlisted example and the key fail. The full `check --all`
passes on this audit document.

#### Links

None yet.

### AUD-2026-12-07-07 — Shell retries lose the gateway error envelope

- Expected invariant: a gateway error is printed with its stable code, for
  example `error: service.unavailable: …`, and the shell and browser agree on
  the failure.
- Observed: `Client::get` treats a retryable status as an empty `Ok` arm and
  never calls `checked`. After the third attempt it returns
  `RunError::transport(attempt)`. A local server returning `503` with
  `service.unavailable` makes `dataset list` print
  `error: cannot reach the gateway after 3 attempts`. The browser keeps the
  last response and parses its envelope.
- Root cause: the retry loop keeps only the attempt count, not the last
  response or its error kind.
- Impact: a shell agent cannot branch on the stable code during a transient
  outage, and the two clients disagree about the same event. The shell's own
  module documentation says the stable code is preserved.
- Affected contracts/docs: the client error contract and the command reference.
- Effort: small.

#### Options

A. Keep the last `Response`; after the retry budget is exhausted, call
   `checked(last_response, path)` and use `RunError::transport` only when the
   last attempt was an I/O failure.
B. Track the last failure as a response or an I/O error and add a shell
   integration test with three fixture `503` responses.

#### Recommendation

A. It preserves the existing single-attempt path and restores the documented
behavior without changing the retry policy.

#### Verification

The local `503` fixture prints `service.unavailable` and exits non-zero; a
three-response test asserts the stable code is printed, and a connection-refused
fixture still prints the transport message.

#### Links

None yet.

### AUD-2026-12-07-08 — Simulation detail is not remounted on an id change

- Expected invariant: the simulation detail always describes the `sim_id` in
  the route and the action buttons target the same run the body describes.
- Observed: `SimulationRunsPanel` renders `<SimulationRunDetail simId={selected}>`
  without a key. The child calls `openRun(simId)` once in `onMount`. The route
  hook updates `selected` when the hash changes, but the component instance is
  reused, so its store still holds the previous run. The header, actions, and
  the body then disagree.
- Root cause: lifecycle is tied to mount, while the id is a prop.
- Impact: a hash change or Back/Forward between two simulation deep links can
  show run A with run B's actions; a mark, oracle, check, or decision can be
  sent to the wrong run while the human sees the other run's evidence.
- Affected contracts/docs: the simulation screen binding and the research-plane
  isolation statement.
- Effort: small.

#### Options

A. Wrap the detail in `{#key selected}` so a new id destroys and recreates the
   component; `onMount` then loads the new run.
B. Replace the mount read with an `$effect` keyed on `simId` that resets the
   store before `openRun`.
C. Have the parent clear the selected simulation and remount explicitly.

#### Recommendation

A. It is the smallest change and uses the existing mount lifecycle correctly.

#### Verification

Open `#/simulation/A`, change the hash to `#/simulation/B`, and assert that the
header, windows, marks, and check all name B; an e2e test covers the transition.

#### Links

None yet.

### AUD-2026-12-07-09 — Research erase bypasses typed confirmation

- Expected invariant: a destructive action requires an explicit human
  confirmation, and the confirmation value is not supplied by the client on the
  human's behalf.
- Observed: `ResearchPanel.eraseSelected` calls `erase(id)`;
  `research.svelte.ts` calls `eraseRun(id, id)`; `research.ts` appends
  `?confirm=<id>` automatically. `HistoryPanel` has the declared typed-input
  dialog, but the Research detail's `Erase` action calls the mutation directly.
  The existing research e2e test asserts the one-click behavior.
- Root cause: the research store exposes an `erase(id)` convenience that
  forwards the id as its own confirmation.
- Impact: an archived, undecided improvement run can be erased with one click,
  without the human reading or typing the id. The destructive-action rule in
  the change history and the client acceptance criteria is not met.
- Affected contracts/docs: the research screen binding, the history/erase
  contract, and the destructive-action acceptance rule.
- Effort: small.

#### Options

A. Reuse the typed-confirmation dialog from `HistoryPanel` in
   `ResearchRunDetail`, and call `eraseRun(id, typed)` only after the value
   matches.
B. Remove erase from the Research detail and send the user to History with the
   record preselected, keeping one typed-confirmation destructive surface.
C. Keep the one-click path and weaken the requirement in the contract and
   tests. This is a product decision, not a defect fix.

#### Recommendation

A. It matches the existing History behavior and keeps the destructive surface
consistent across the client.

#### Verification

The Research erase action opens the dialog; Cancel or a wrong value sends no
request; the exact id sends one request. The e2e test must assert the dialog,
not the current one-click behavior.

#### Links

None yet.

### AUD-2026-12-07-10 — Profile switch does not clear panel-local state

- Expected invariant: changing the active profile ends the previous profile's
  scope, including forms, validated pre-registrations, selections, and
  verification results.
- Observed: `profileScope.clearProfileScope` resets the stores and increments
  `scopeRevision`. Its module documentation says panel-local state is cleared by
  the owning panel when the revision changes. `ResearchPanel` reads only on
  mount and keeps `createValues`, criteria, `validation`, and `validatedKey`;
  `PacksPanel` keeps signal/pack selections; `OperationsPanel` keeps
  `verified`/`against`.
- Root cause: the panels do not subscribe to `scopeRevision`; the documented
  reset contract is not implemented in the three panels.
- Impact: a pre-registration filled and validated in profile A can be submitted
  under profile B; stale pack selections and verification digests are shown
  under the new profile. This is a cross-profile attribution defect even though
  the server still enforces its own ownership.
- Affected contracts/docs: the profile-scope contract and the browser
  destructive/record rules.
- Effort: small to medium.

#### Options

A. Add an `$effect` in the three panels that watches the active profile and
   `scopeRevision`, resets local forms/selections/results, and returns Research
   to the pre-register step.
B. Key the panels by the active profile in `App.svelte` so they are destroyed
   and recreated on a switch.
C. Add a shared scope-reset callback that each panel registers.

#### Recommendation

A. It preserves the current layout and makes the reset explicit; B is an
acceptable simpler alternative if no panel needs to survive a switch.

#### Verification

Fill and validate a Research form in profile A, switch to B, and assert the form
is empty and `preflightReady` is false; repeat for Packs and Operations.

#### Links

None yet.

### AUD-2026-12-07-11 — Programme iteration count hides an overrun

- Expected invariant: the programme screen reports the actual number of
  improvement runs consumed against the declared cap, and an overrun is visible.
- Observed: `ProgrammePanel.iterationCount` falls back to
  `value.links.runs.length` because `ProgrammeBudget` has no
  `iterations_used` field. The evidence service caps `links.runs` at ten.
  `ProgrammeBudget` clamps the displayed count with `Math.min(cap, …)`.
  A programme with 12 runs shows `10 / 100`; with 15 runs and cap 5 it shows
  `5 / 5`.
- Root cause: the contract has no explicit full count, and the client invents
  one from a display-capped list.
- Impact: the human cannot see that the programme has exceeded its declared
  iteration cap, and the governance screen misstates the budget used.
- Affected contracts/docs: the programme contract, the shell `programme`
  output, and the improvement/run contract.
- Effort: small.

#### Options

A. Add `iterations_used` to `ProgrammeBudget`, compute the full count before
   capping `links.runs`, render it directly, and let the display show over-cap.
B. Keep the capped links but return a separate explicit total and render it
   without clamping.

#### Recommendation

A. The count is a published measurement; it should come from the server, not a
   client fallback.

#### Verification

A fixture with 12 linked runs and `iteration_cap: 5` renders `12 / 5` or an
explicit over-cap state; the shell `programme` output names the same count.

#### Links

None yet.

### AUD-2026-12-07-19 — Lease term is not monotonic across erase and re-create

- Expected invariant: a lease term is a fencing token for one attempt of one
  identity; a stale worker or delivery can never act on a later incarnation.
- Observed: a new run row takes the schema default `lease_term = 0`; its first
  claim becomes term 1. Erase deletes the row and a re-submit of the same
  content id creates a fresh row that again starts at 0. The `computed` and
  `failed` writes fence only on `status = 'running' AND lease_term = $term`,
  so a stale message from the first incarnation has the same term as the new
  attempt. The finalizer fails a `running` run with empty artifacts as “the run
  has no artifacts”, so a stale `run.computed` can fail the new run.
- Root cause: the term is scoped to the row, not to the content id; erase breaks
  the monotonic sequence.
- Impact: a stale worker or queue delivery can finalize or fail a re-created
  run. The same shape exists for stage claims and term-scoped stage manifests.
- Affected contracts/docs: the run/stage lifecycle and the queue delivery
  contract.
- Effort: medium.

#### Options

A. Give every claim a unique attempt/incarnation token (UUID or durable
   sequence) and include it in the payload, heartbeat, terminal writes, and
   manifest keys.
B. Keep a per-content-id tombstone/epoch and seed each new row above the last
   term, so a term is never reused.
C. Keep the term scoped to the row but have the finalizer compare the term and
   the run’s `submitted_at`/incarnation, ignoring a message whose incarnation is
   not current.

#### Recommendation

A. It closes the run and stage variants with one mechanism and does not depend
on a tombstone surviving an erase.

#### Verification

The erase/re-create test claims term 1, erases, re-creates, claims term 1, and
then sends the old `computed`/`failed`: the old term is rejected and the new run
continues. The stage equivalent is covered.

#### Links

None yet.

### AUD-2026-12-07-20 — Non-succeeded runs still publish a digest and artifacts

- Expected invariant: a run has a canonical digest and a downloadable artifact
  set only after it has succeeded; a failed or cancelled run is not evidence.
- Observed: the failed/cancelled transitions clear the lease but leave
  `digest` and `runs.artifacts`. `GET /runs/{id}/digest` returns the stored
  digest for any status; `GET /runs/{id}/artifacts/{name}` checks only profile
  and artifact membership. The API doc says the digest is present once the run
  has succeeded and absent for queued, running, failed, or cancelled. The
  lifecycle test currently pins the failed-run digest.
- Root cause: terminal failure was treated as a status change only, not as the
  inverse of publish; the read routes do not check status.
- Impact: a client can fetch a partial artifact set or a digest from a failed
  run and treat it as published evidence; the no-partial-publish invariant is
  not enforced at the read boundary.
- Affected contracts/docs: `RunDigest`, the run lifecycle, and the canonical
  digest contract.
- Effort: small to medium.

#### Options

A. Clear `digest` and delete/tombstone artifact rows in every non-success
   terminal transition, and remove/tombstone the manifest and blobs.
B. Enforce `status == Succeeded` on both read routes and keep the rows for
   diagnosis; return not-found/conflict otherwise.
C. Make cancel a conflict once a digest exists and finalize failure as a
   separate diagnostic record, never a run digest.

#### Recommendation

A, with B as a defense-in-depth read check. The state and the read boundary
should agree.

#### Verification

The failed-finalization test asserts `digest == None` and no artifact download;
the same for cancel. The existing test that pins the failed-run digest is
updated deliberately.

#### Links

None yet.

### AUD-2026-12-07-21 — Stage retention can delete a newer stage’s objects

- Expected invariant: a stage delete or TTL removes only the incarnation and
  objects that are no longer live; a re-created or cited stage is untouched.
- Observed: `remove_expiry` deletes every manifest key `1..=lease_term` and
  deletes an object when no `stage.artifacts` row names it. `purge_expired` calls
  it immediately after the row delete; stage submission does not hold the stage
  gate, and the worker uploads blobs before recording the artifact row. A
  re-created stage starts at term 1, so the new `manifest-1.json` is one of the
  keys the old deletion event names.
- Root cause: deletion is based on a stale list and a reference check that does
  not see in-flight uploads or a re-created live row.
- Impact: the new stage can lose its manifest or a blob, then fail
  `record_computed` and exhaust retries; a cited stage can be stripped of its
  artifact.
- Affected contracts/docs: the stage lifecycle, retention, and object ownership
  contracts.
- Effort: medium.

#### Options

A. Reuse the run deletion pattern: durable retention event, grace window, and a
   re-check of the live stage and citations at deletion time.
B. Include an incarnation/attempt id in the manifest keys and the deletion
   event so an old event cannot name a newer key.
C. Record an artifact reservation before uploading blobs and have deletion
   check reservations under the same gate.

#### Recommendation

A and B together: the re-check protects the live row, and the incarnation key
prevents a stale event from naming a new manifest.

#### Verification

The re-create/citation test above: an old deletion event leaves the new
manifest and blob intact; a cited stage survives.

#### Links

None yet.

### AUD-2026-12-07-22 — Config bundles are mutable and keyed by a truncated id

- Expected invariant: a config bundle is content-addressed, immutable, and
  scoped to the profile that uploaded it; the executed files match the recorded
  hash.
- Observed: `catalog.config_bundles` is keyed only by `config_id` and upserted
  with `ON CONFLICT DO UPDATE`. `config_id` is the first 12 hex characters of
  the content hash. A second profile with the same id can overwrite the shared
  bundle; reads return the shared files beside the row’s old metadata. The
  worker checks the row’s `config_hash` but never re-hashes the returned files.
- Root cause: a display id was used as the storage identity, and the bundle
  table was made mutable.
- Impact: a profile can mutate another profile’s bundle (at minimum its
  unreferenced file set); a 48-bit collision can substitute referenced bytes;
  the executed bytes are not independently tied to the recorded hash.
- Affected contracts/docs: content over identity, profile isolation, and the
  config hash contract.
- Effort: medium.

#### Options

A. Key bundles by the full hash (or an immutable UUID), insert only, and reject
   a conflicting file set; use the short id only for display.
B. Keep the short id but add a full-hash `bundle_key` and an insert-only
   conflict check; re-hash the files in the worker before use.
C. Make the bundle profile-scoped; this removes sharing but duplicates bytes.

#### Recommendation

A, plus a worker-side re-hash as a second check. B is acceptable if the schema
change must be smaller.

#### Verification

Two profiles upload bundles with the same short id but different file sets:
the second is rejected or stored under its own full key; the first is unchanged.
A changed bundle fails the worker’s re-hash.

#### Links

None yet.

### AUD-2026-12-07-23 — `signum()` treats zero as a direction

- Expected invariant: the contract’s `sign(x)` is `-1` for negative, `0` for
  zero, and `+1` for positive. A zero change is not a move.
- Observed: the kernel already provides `sign` with the correct zero case, but
  production code uses `f64::signum()` in OBV and several directions.
  `f64::signum(0.0)` is `+1.0`; `f64::signum(-0.0)` is `-1.0`. The checked-in
  extended-readings golden fixture records OBV changing on two equal closes,
  so the fixture locks the bug rather than detecting it.
- Root cause: the standard-library signum was used where the contract defines a
  three-valued sign.
- Impact: equal-close bars add volume to OBV and can set a non-zero direction;
  the published readings and any derived events are wrong. The golden fixture
  hides the error.
- Affected contracts/docs: the indicator contract and the golden-fixture rule.
- Effort: small.

#### Options

A. Replace every production `.signum()` in model direction/OBV/slope logic with
   `kernel::sign` or an `i8` helper, and add equal-close/doji/zero-slope tests.
B. Keep `.signum()` only after an explicit zero branch and add a gate that
   rejects a bare `.signum()` in indicator/event code.

#### Recommendation

A. It removes the whole class rather than one call site.

#### Verification

A flat-close fixture publishes OBV unchanged and direction zero; the extended
golden fixture is regenerated deliberately and reviewed; a grep gate covers
new code.

#### Links

None yet.

### AUD-2026-12-07-24 — Zero-volume `rvol_ratio` is `NaN`

- Expected invariant: a division by a zero denominator publishes null, never a
  non-finite number.
- Observed: with current volume zero and positive fast/slow means, both
  `fast_value` and `slow_value` are zero, and `ratio = fast_value / slow_value`
  is `NaN`. The existing zero-volume test checks only `rvol_fast`.
- Root cause: the ratio guard checks the means, not the resulting slow value.
- Impact: a non-finite value can enter the published extended readings and any
  serializer or consumer that expects finite numbers.
- Affected contracts/docs: the numeric output contract and the extended
  readings.
- Effort: trivial.

#### Options

A. Publish the ratio only when `slow_value > 0`; otherwise leave it null, and
   add a `rvol_ratio` assertion to the zero-volume test.
B. Define the ratio as null when either RV is zero and add a finite-value
   assertion over the whole extended bundle.

#### Recommendation

A. It is the smallest correct guard.

#### Verification

A zero-volume fixture leaves `rvol_ratio` null; a finite-value sweep over all
extended readings passes.

#### Links

None yet.

### AUD-2026-12-07-25 — Default model config disables MACD

- Expected invariant: the registry default `model.macd.active = true` is the
  behavior of the default model configuration, and a default model run publishes
  MACD readings.
- Observed: `MarketStateConfig::new` initializes `macd_enabled` to `[false; …]`;
  `TimeframeModel::compute` publishes `MacdSeries::empty`. The production v4
  loader sets the flag from the config file, but direct model callers and the
  default event-validation test do not. The registry default is `true`.
- Root cause: a second enable flag was added with a false default and never
  aligned with the registry.
- Impact: default-config runs publish no MACD line/signal/histogram and cannot
  emit MACD events; the event-validation test never exercises the MACD family.
- Affected contracts/docs: `model.macd.active` and the model API default.
- Effort: small.

#### Options

A. Initialize `macd_enabled` to `true` and let an explicit disable turn it off;
   align `macd_enabled_for` for configured timeframes.
B. Remove the second flag and drive MACD activation from the reading config, or
   make the registry default `false` if off is intended.

#### Recommendation

A. It matches the documented default and keeps the explicit disable path.

#### Verification

`MarketStateConfig::default()` publishes a non-null MACD line at the first
available bar; an event test observes the MACD events.

#### Links

None yet.

### AUD-2026-12-07-26 — Spec v2 accepts fixed parameters and dead fields

- Expected invariant: a spec may change only a parameter the registry marks
  `configurable: true`; every accepted field changes an observable output and is
  recorded in provenance.
- Observed: `parse_extended` accepts `cmf_threshold`, `gap_atr`, `candle_body`,
  `candle_wick`, `candle_close`, `level_atr`, and others. The registry marks
  them fixed. `cmf_threshold` is hardcoded in the event detector; the candle
  fields are not read by a production detector; `level_atr` changes readings but
  event tolerances use a separate hardcoded default.
- Root cause: the parser grew field-by-field without checking the registry’s
  `configurable` flag, and some fields were never wired into the detector.
- Impact: a spec can record a parameter as if it affected the run while the
  output is unchanged, or change one reading while the event keeps its own
  constant. The run provenance and the result disagree.
- Affected contracts/docs: the registry, model spec v2, and provenance.
- Effort: small to medium.

#### Options

A. Reject every registry-fixed field in `parse_extended` and add negative tests
   for each named field.
B. Make the named fields genuinely configurable in the registry, wire them into
   the detectors, and add an effect test for each.

#### Recommendation

A. It restores the registry as the single authority and avoids inventing new
   behavior.

#### Verification

A v2 spec naming `cmf_threshold` or `candle_body` is rejected; every accepted
extended field has a test that changes it and observes the output.

#### Links

None yet.

### AUD-2026-12-07-27 — Both-new-extreme bar loses the low event

- Expected invariant: the registry formula `bars_since_high=0 or
  bars_since_low=0` emits the event for either side, including a bar that makes
  both.
- Observed: the detector uses `if high == 0 { … } else if low == 0 { … }`, so a
  bar that makes both a new high and a new low emits only the high direction.
- Root cause: an `else if` where the contract is a disjunction.
- Impact: an outside bar loses the low-side occurrence; the event stream does
  not match the formula.
- Affected contracts/docs: `signal.extreme_new`.
- Effort: trivial.

#### Options

A. Use independent `if` branches and rely on the dedup key to keep distinct
   directions; add an outside-bar test.
B. Define a single neutral event for the both-new case and document it in the
   registry.

#### Recommendation

A. It matches the formula and keeps two distinct records.

#### Verification

An outside-bar fixture emits both direction records; the event test covers it.

#### Links

None yet.

### AUD-2026-12-07-28 — RSI divergence window contradicts the formula

- Expected invariant: the event formula is the one the registry and the event
  verification matrix publish.
- Observed: the registry says `RSI[t] > RSI[p]` at consecutive confirmed pivots;
  the detector takes the minimum/maximum RSI over `p ± window`. The window is a
  registry parameter, but the formula does not name it. A pivot whose own RSI
  does not diverge can emit because a neighbouring bar does.
- Root cause: the detector was changed to a window without updating the formula,
  or the formula was written for a direct read.
- Impact: the published divergence can disagree with its definition; an event
  that should not exist can enter strategy context.
- Affected contracts/docs: the divergence definitions and verification matrix.
- Effort: small.

#### Options

A. Read RSI only at the pivot bar and update the tests to the direct formula.
B. Keep the window and update the registry/verification formula to state the
   min/max window, the tolerance, and the availability clamp.

#### Recommendation

A, unless the window is an intended research feature; in that case B with a new
row-level test.

#### Verification

The two-pivot fixture where only a neighbouring RSI differs emits nothing; a
positive fixture still emits; the verification matrix names the chosen formula.

#### Remediation note (2026-12-07)

Option B was selected after the plan approval: the configurable
`model.divergence.window` is an intended model parameter with existing window
and availability tests, so the registry and event-verification formula were
corrected to describe `p±w` rather than removing the window. Model output is
unchanged; this closes the contract drift, not the windowed behavior.

#### Links

None yet.

#### Minor deep-pass notes

- `AUD-2026-12-07-29`: `level.profile_va_break` accepts a gap from outside the
  value area; require the previous close inside, or update the formula.
- `AUD-2026-12-07-30`: breadth is computed inside the instrument’s own-return
  branch; compute the cross-section independently or update the formula.
- `AUD-2026-12-07-31`: zero-range money flow is treated as zero flow; make the
  denominator unavailable or define the zero in the registry.
- `AUD-2026-12-07-32`: `set_readings` leaves EMA pair periods stale; derive the
  pairs from the reading roles or update them with the readings.
- `AUD-2026-12-07-33`: the retest verification cites a family test that never
  enables compression; add a row-level retest test or narrow the claim.

## 3. Confirmed strengths

These were checked and found consistent; they are not findings:

- The workspace dependency direction is one-way: the gateway and shell link no
  engine; the engines link no service; the evidence service links the research
  domain, not the model or backtest engines.
- The model output is numeric by type. Causal availability is represented
  explicitly for pivots and divergences, and the tested boundary projects only
  registered signal/context events and states into the strategy snapshot. The
  deep pass found value defects in that output (AUD-23 to AUD-28); they are
  findings, not a contradiction of the type boundary.
- Event and state code paths use ordered collections or explicit sorts; the
  reviewed model paths do not read the clock or an unseeded random source.
- The canonical digest sorts `(path, sha256)` entries and the shell
  implementation reproduces the same byte construction; `tools/verify.sh
  --self-test` passes.
- The gateway profile-ownership gate is enforced before every proxy; the
  gateway filters forwarded headers and rejects encoded traversal segments. The
  data service's shared config-bundle store has a separate immutability finding
  (AUD-22).
- PostgreSQL statements are parameterized. The Python guard passes; the
  private-key guard has the two findings above (AUD-01, AUD-06).
- The full Rust gate passes with 3,973 tests and no test was skipped except the
  53 documented integration/manual tests.
- The `contract check` and the shell/browser conformance tests pass for the
  generated command surface; the findings above are behavioral gaps inside the
  generated surface, not a missing command.

## 4. Limitations and unexamined areas

- The composed, multi-host, HA, and quorum tiers were not run: Docker is not
  available on this host. Their absence is a limitation of this audit, not a
  finding that they fail.
- The browser end-to-end suite was not run: Playwright Chromium is not
  installed. Unit, type, production-build, and client-conformance checks passed.
- The source was sampled along the high-risk paths (auth, proxies, registries,
  data/model/backtest seams, core event detectors, config workspaces, retention,
  and governance checkers); it was not line-by-line for all 315,000 Rust lines.
- The model deep pass did not exhaust every indicator. Lower-confidence
  observations that need a contract decision or an independent oracle (level
  strength tolerance, subtype enum coverage, ADX threshold minimum, diagnostic
  claim drift, absorption/strength reference fields, golden fixtures generated
  from the implementation, and one process-kill test that injects a failure
  rather than sending `SIGKILL`) are recorded here but not promoted to IDs.
- Numeric cross-machine determinism was not measured on two CPU architectures.
  The reviewed signal path contains no transcendental operation; a cross-machine
  digest experiment remains a reviewer step.
- No live market data, real SMTP relay, object store, or broker was contacted.
- No prior audit document was used as evidence.

## 5. Conclusion

The baseline passes its full fast gate, governance checkers, web unit/type/build
checks, contract/conformance checks, and digest self-test, but the audit found
three Critical and thirteen Major findings. The Critical findings are silent
wrong model values: a three-valued sign implemented as `f64::signum()` (AUD-23),
a non-finite `rvol_ratio` (AUD-24), and a divergence that reads a neighbouring
RSI window rather than the pivot RSI its formula publishes (AUD-28). The Major
findings are at the state boundaries: lease-term reuse after erase (AUD-19),
non-succeeded runs that still publish a digest and artifacts (AUD-20), stage
retention that can delete a newer stage (AUD-21), mutable config bundles keyed
by a truncated id (AUD-22), and the model/client defaults and contracts around
them (AUD-25 to AUD-27 and AUD-01, AUD-07 to AUD-11). The seventeen Minor
findings are the queue-test gap, signed-zero identity, documentation drift,
checker usability, and smaller client/model inconsistencies.

The audit is `Draft`; the Planner should reproduce the findings, mark stale or
duplicate findings, group the remediation by state boundary (evidence lease and
artifact visibility, data bundles, model values, client scope), and write the
remediation plan for human approval. The Critical model-value findings and the
evidence-integrity findings should be fixed before the next release. A release
with an open Critical finding requires explicit human residual-risk acceptance
under the audit workflow.

## Verification Addendum — 2026-12-08

- Verifier: Improvement Verifier (separate AI agent; not the Auditor, the
  Planner, or a human reviewer).
- Merge: `488412b5` (`main`, [PR #1571](https://github.com/quant-rule/quant-rule/pull/1571)); the remediation worktree and its local and remote task branch are absent.
- Independent checks: `tools/gate.sh` → `gate passed: full`; `qr-governance
  contract check` → `contract ok: 98 commands, 131 views, 48 errors`; `bun run
  check` → 0 errors, 0 warnings; `bun test` → 301 passed; `bun run build` →
  passed; `bun run e2e` → 160 passed, 1 skipped (2.2m).
- Findings: 27 are `Verified`. Six remain `Fixed` because the merged tree does
  not carry the regression guard the finding's own verification names: AUD-08
  (no hash-change test), AUD-10 (no local-state reset test), AUD-11 (no
  over-cap or `iterations_used > 10` fixture), AUD-15 (no dataset-open race
  test), AUD-16 (no pack-route change test), and AUD-30 (the new breadth test
  passes on the pre-fix code because the flat instrument's own return is
  `Some(0.0)`, not missing). The fixes themselves are present; the guards are
  not.
- Model validation: the two model fixtures changed deliberately and
  [`docs/reports/2026-12-07/audit-remediation-model-validation.md`](../../reports/2026-12-07/audit-remediation-model-validation.md)
  is present. It is a sequential AI pass, not independent Quant validation;
  this addendum makes no edge or profitability claim.
- Limits: the composed, Postgres, quorum, multi-host, and HA tiers were not run
  (Docker is unavailable in this environment); the browser E2E suite was run and
  passed. The header line above records the state at publication, not this
  addendum.
- Decision: closure is **not accepted** for the six findings above; the audit
  remains `Published` and the plan remains `In Review` pending their guards.
- Record: [`docs/reports/2026-12-08/audit-remediation-verification.md`](../../reports/2026-12-08/audit-remediation-verification.md).

## Re-verification Addendum — 2026-12-08

- Verifier: the same Improvement Verifier (separate AI agent; not a human).
- Guard commit: [PR #1572](https://github.com/quant-rule/quant-rule/pull/1572),
  `62b0d476`, merged into the verification branch as `a190e703`; it changes
  only five E2E files and the `panel.rs` test fixture.
- The six findings left `Fixed` by the first pass are now `Verified`: AUD-08,
  AUD-10, AUD-11, AUD-15, AUD-16, and AUD-30. The new guards exercise the
  simulation and pack hash changes, the profile-switch Research/Packs/Operations
  local state, the 12-run/5-cap display, the delayed dataset open, and a
  zero-range panel instrument whose own return is genuinely unavailable.
- Re-verification: `cargo test -p quantrule-model --lib
  a_flat_instrument_still_gets_the_cross_section_breadth` → 1 passed; seven
  targeted Chromium guard tests → 7 passed; the five affected E2E files → 43
  passed; `bun run check` → 0 errors, 0 warnings; `bun test` → 301 passed;
  `tools/gate.sh` → `gate passed: full`.
- Result: all 33 findings are `Verified`. The first addendum's "closure not
  accepted" is superseded; closure is accepted. The composed, Postgres, quorum,
  multi-host, and HA tiers remain unrun release checks.
- Record: [`docs/reports/2026-12-08/audit-remediation-verification.md`](../../reports/2026-12-08/audit-remediation-verification.md).
