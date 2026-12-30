# Whole-Project Independent Audit — 2026-12-30

- Date: 2026-12-30 (UTC)
- Status: Published
- Baseline: `main` at `e1040655` (the tree checked out in the audit worktree)
- Scope: whole project — README, documentation, contracts, registry, tests, Rust and browser code, tooling, and workflow gates
- Workflow: [`docs/workflows/audit-workflow.md`](../../workflows/audit-workflow.md)
- Mode: read-only audit; no code, tests, issues, or pull requests were modified
- Audit ID prefix: `AUD-2026-12-30-80` onward (IDs already used by other records on this date are not reused)

## Scope and method

Before writing this document the complete workspace gate (`tools/gate.sh`) was run from the
audit worktree with its own `CARGO_TARGET_DIR`; the result was `gate passed: full`. The workspace
contained 5,296 passing tests, 0 failed, and 70 ignored (database-backed tests without a disposable
Postgres URL). The gate also passed `cargo fmt`, `cargo clippy --all-targets -D warnings`,
`cargo doc -D warnings`, `qr-governance check --all`, `svelte-check` (0 errors, 0 warnings), the
Bun unit suite (394 tests), the Vite build, and `tools/tooling-checks.sh`.

The audit then inspected the live documentation, contracts, registry, code paths, fixtures, and
tests around the findings below. The command-count, view/error-count, indicator/event/claim/parameter
counts, and model-edition references in the current tree were cross-checked against
`contracts/client-surface.json` and `docs/registry/*.json`. The previous audit documents under
`docs/audits/` were deliberately not read.

### Verified baseline commands

| Command | Observed result |
|---|---|
| `tools/gate.sh` | exit 0; `gate passed: full`; 5,296 passed, 0 failed, 70 ignored; `governance check ok`; `tooling checks ok`; Svelte 0 errors/0 warnings; Bun 394 pass/0 fail; Vite build succeeded |
| `jq … contracts/client-surface.json` | 111 commands, 161 views, 51 errors |
| `jq … docs/registry/indicators.json` | 88 indicators, 187 active events, 166 parameters |
| `jq … docs/registry/validation.json` | 464 claims |
| `tools/token.sh --out <symlink>` reproduction in `/tmp/opencode` | existing target was overwritten with a token and changed to mode 600; the symlink remained (see AUD-2026-12-30-85) |

### Limitations and unexamined areas

- The full gate's ignored tests are database-backed tests; they were not run against a disposable
  Postgres instance. No composed, multi-host, HA, live-browser Playwright, or live Mailpit tier was
  run in this audit.
- The audit did not read historical audit documents or assessments. It did inspect historical
  model contracts only where they are part of the current model index and needed to test current
  documentation consistency.
- Findings are reproducible by the cited code or documentation reference; no repository write was
  made other than this audit record and its AI transparency log.

## Findings

| ID | Severity | Area | Finding | Evidence | Impact | Options | Recommended | Verification | Status | Links |
|---|---|---|---|---|---|---|---|---|---|---|
| AUD-2026-12-30-80 | Minor | model | `level.vwap_cross` emits a false cross with bearish direction when the current close equals VWAP | `crates/quantrule-model/src/events/extended/vwap.rs:41-46,59-71`; `docs/registry/indicators.json:3768-3786`; `crates/quantrule-model/src/events/extended/shared.rs:150-167` | Equality is not a `cross_up`/`cross_down`; a touch from either side emits a spurious Level event, and a touch from below is labelled `-1` | A / B | A | Strict crossing predicate; new equality test passes | Fixed | [Plan](../../execution-plans/2026-12-30/whole-project-independent-audit-remediation.md), [model validation](../../reports/2026-12-30/whole-project-independent-audit-model-validation.md), [PR #1863](https://github.com/quant-rule/quant-rule/pull/1863); fixed under `model:price-core@2027-01-03` / registry `2027-01-02.1` |
| AUD-2026-12-30-81 | Minor | model | Three sign-change context events report a zero transition as `-1` (bearish) instead of neutral | `crates/quantrule-model/src/events/extended/flow.rs:48-64`; `vwap.rs:127-145`; `profile.rs:515-532`; `events/mod.rs:90`; `events/signal.rs:399-417` | Neutral zero transitions are published with a fabricated bearish implication and can condition strategy decisions incorrectly | A / B | A | New zero-transition tests assert direction `0`; existing event tests pass | Fixed | [Plan](../../execution-plans/2026-12-30/whole-project-independent-audit-remediation.md), [model validation](../../reports/2026-12-30/whole-project-independent-audit-model-validation.md), [PR #1863](https://github.com/quant-rule/quant-rule/pull/1863); fixed under `model:price-core@2027-01-03` / registry `2027-01-02.1` |
| AUD-2026-12-30-82 | Minor | docs | Current model construct contract still documents the superseded typical-price volume-profile allocation | `docs/model/2026-12-17/model-constructs.md:24-33`; `docs/model/2027-01-02/volume-profile-fibonacci.md:21-40`; `crates/quantrule-model/src/readings/extended/profile.rs:513-571`; `docs/model/README.md:18` | Readers/agents can use a conflicting allocation rule and miss the range-aware contract now implemented | A / B | A | Contract text matches the current allocation contract; links and checks pass | Fixed | [Plan](../../execution-plans/2026-12-30/whole-project-independent-audit-remediation.md), P1, [PR #1863](https://github.com/quant-rule/quant-rule/pull/1863) |
| AUD-2026-12-30-83 | Minor | docs | Multi-model contract column inventory omits current volume-profile, balance-price, and Fibonacci outputs | `docs/model/2026-12-17/multi-model-contracts.md:100-117`; `crates/quantrule-model/src/portfolio.rs:445-498,593-629`; `docs/registry/indicators.json:472-502,1829-1862` | The documented domain artifact schema is stale; clients and reviewers cannot rely on it for the current edition | A / B | B | Column table matches `VOLUME_COLUMNS`/`STRUCTURE_COLUMNS` and registry outputs; checker/generation passes | Fixed | [Plan](../../execution-plans/2026-12-30/whole-project-independent-audit-remediation.md), P1, [PR #1863](https://github.com/quant-rule/quant-rule/pull/1863); generated drift checker remains a follow-up |
| AUD-2026-12-30-84 | Minor | docs | HTTP extension reference's profile-header exception list contradicts the gateway's public auth routes | `docs/architecture/http-api-extensions.md:52,92-93`; `docs/architecture/http-api.md:14`; `crates/quantrule-gateway/src/auth/middleware.rs:20-31` | Login/status/verify routes are anonymous, not profile-bearing; the exception table misleads client and server implementers | A / B | A | Table lists the same anonymous routes as the contract and middleware | Fixed | [Plan](../../execution-plans/2026-12-30/whole-project-independent-audit-remediation.md), P1, [PR #1863](https://github.com/quant-rule/quant-rule/pull/1863) |
| AUD-2026-12-30-85 | Minor | security | `tools/token.sh --out` follows symlinks, overwrites the target, and writes non-atomically | `tools/token.sh:54-57`; `tools/secrets.sh:216-223`; `crates/quantrule-app/src/artifact/write.rs:73-124`; `/tmp/opencode` reproduction | A local symlink/TOCTOU can cause a privileged operator to overwrite an arbitrary file and change its mode; an interrupted write exposes a partial token file | A / B | A | Symlink path is refused with target unchanged; normal write is atomic and mode 600; self-tests pass | Fixed | [Plan](../../execution-plans/2026-12-30/whole-project-independent-audit-remediation.md), P2, [PR #1863](https://github.com/quant-rule/quant-rule/pull/1863) |

### AUD-2026-12-30-80 — `level.vwap_cross` emits on equality and assigns `-1`

- Expected invariant: event 21 is defined as `cross_up(C, VWAP) or cross_down(C, VWAP)` in
  `docs/registry/indicators.json:3776`; the shared crossing helpers in
  `crates/quantrule-model/src/events/extended/shared.rs:150-167` require a strict current side
  (`now > level && previous <= level`, or the mirror). A close equal to VWAP is not a cross and
  has no direction.
- Observed: `crates/quantrule-model/src/events/extended/vwap.rs:41-46` computes `crossed` from
  `(previous_close - previous_vwap) * (close - vwap) <= 0.0` plus inequality of the two
  differences. If the current close equals VWAP while the previous close differs, the product is
  zero and the differences differ, so `crossed` is true. The emitted direction at line 68 is
  `if close > vwap { 1 } else { -1 }`, which yields `-1` for `close == vwap`, even when the price
  approached from below. The precedence branch at lines 59-71 then emits `level.vwap_cross`
  whenever no reclaim is present. Existing VWAP tests cover clean crosses, reclaim, rejection, and
  overlap precedence (`events/extended/tests.rs:75-85`, `events/extended/tests/precedence.rs`) but
  do not test equality.
- Root cause: the sign-product crossing predicate treats a zero endpoint as a crossing, and the
  direction ternary maps zero to the bearish branch.
- Impact: exact-touch bars produce an event that the registry formula excludes, with a fabricated
  bearish direction. The event is part of the extended model event batch and can be consumed by
  strategy conditions and canonical run artifacts/digests. A touch from below is labelled bearish
  rather than neutral or absent.
- Affected contracts/docs: `docs/registry/indicators.json:3768-3786`;
  `docs/model/2026-11-06/event-verification.md:31`;
  `docs/model/2026-12-17/model-constructs.md:34-42` documents the strict cross convention used for
  profile POC.
- Dependencies: none.
- Effort: small (one predicate, one direction mapping, regression tests).

#### Options

A. Replace the product test with the strict per-bar predicates used by the shared helpers (check
   `previous_close <= previous_vwap && close > vwap` for up, and the strict mirror for down), and
   emit `level.vwap_cross` only when one predicate is true; keep equality out of the event.
B. Keep the product expression but add `close != vwap` and derive the direction from
   `sign(close - vwap)`; this fixes equality but leaves the cross condition harder to audit than
   the shared helpers.
C. Suppress every event on a bar whose close equals VWAP; this also changes unrelated rejection
   or break handling and is broader than needed.

#### Recommendation

A: use the shared strict crossing semantics (or a local predicate identical to them). It makes the
implementation match the registry formula and the documented strict `cross` convention, and it
removes the need for a special equality branch. Add a regression test with a fixed VWAP and a
previous close below VWAP followed by a close exactly at VWAP (and the mirror above).

#### Verification

`cargo test -p quantrule-model` with a new equality regression test; `cargo test -p quantrule-model
--test per_row_extended_session_events`; `cargo test -p quantrule-model --test event_validation`;
and `cargo run --quiet -p quantrule-governance -- check --all`.

#### Links

[Remediation plan](../../execution-plans/2026-12-30/whole-project-independent-audit-remediation.md), [model validation record](../../reports/2026-12-30/whole-project-independent-audit-model-validation.md); fixed in the worktree under `model:price-core@2027-01-03` / registry `2027-01-02.1`, merge pending.

### AUD-2026-12-30-81 — Zero transitions in sign-change events are labelled bearish

- Expected invariant: `EventRecord::direction_code` is documented as `-1` bearish, `0` neutral,
  `+1` bullish (`crates/quantrule-model/src/events/mod.rs:90`). The nearby
  `signal.macd_histogram_slope_flip` implementation explicitly maps a zero current slope to `0`
  (`crates/quantrule-model/src/events/signal.rs:399-417`), and the kernel `sign` helper returns
  `0.0` for zero (`crates/quantrule-model/src/kernel.rs:202-212`).
- Observed: `signal.obv_slope` (`events/extended/flow.rs:48-64`), `signal.profile_skew`
  (`events/extended/profile.rs:515-532`), and `signal.vwap_slope`
  (`events/extended/vwap.rs:127-145`) use `sign(new) != sign(previous)` without requiring a
  non-zero new side. When the new value is exactly zero and the previous value is non-zero, the
  condition is true and the direction expression `if value > 0.0 { 1 } else { -1 }` publishes
  `-1`. The registry formulas for these events are sign-change formulas
  (`docs/registry/indicators.json:3945,4154,4554`), and the profile contract repeats the signal
  skew rule (`docs/model/2027-01-02/volume-profile-fibonacci.md:144`).
- Root cause: the direction is derived from a one-sided ternary instead of the sign of the new
  value; the three detectors diverge from the already-correct MACD slope-flip pattern.
- Impact: a transition to a flat reading is published as a bearish context event rather than a
  neutral one. Context events are available to strategy conditions; a strategy can be conditioned
  on a direction that the current value does not have, and the event stream/digest differs from the
  contract's directional semantics.
- Affected contracts/docs: `docs/registry/indicators.json:3937-3945,4146-4154,4546-4554`;
  `docs/model/2026-11-06/event-verification.md:39,49,69`;
  `docs/model/2027-01-02/volume-profile-fibonacci.md:144`.
- Dependencies: none.
- Effort: small.

#### Options

A. Compute the direction from `sign(new)` (or an equivalent explicit `> 0`, `< 0`, `else 0`
   mapping), preserving the current sign-change event condition and making a zero transition
   neutral.
B. Require both signs to be non-zero before emitting (making the events strict opposite-sign
   crossings, like the strict zero-cross rules elsewhere); this changes the published event count
   and requires a model-edition/registry formula update.
C. Keep the event but publish no direction field; this is not available because direction is a
   non-optional numeric contract field.

#### Recommendation

A: map zero to `0`. It matches the documented direction codes, the existing MACD slope-flip
implementation, and the registry sign-change formulas without changing which transitions emit.
If the product instead wants zero transitions suppressed, that is option B and belongs to a
separately approved model edition.

#### Verification

Add a unit/row regression for each detector with a non-zero previous value and a zero current
value; assert the emitted record's `direction_code` is `0` (or, for option B, that it is absent).
Run `cargo test -p quantrule-model` and the event validation/golden tests after regenerating only
the intentionally changed fixture.

#### Links

[Remediation plan](../../execution-plans/2026-12-30/whole-project-independent-audit-remediation.md), [model validation record](../../reports/2026-12-30/whole-project-independent-audit-model-validation.md); fixed in the worktree under `model:price-core@2027-01-03` / registry `2027-01-02.1`, merge pending.

### AUD-2026-12-30-82 — Model construct contract still describes the superseded typical-price volume profile

- Expected invariant: the current frozen model contract for `volume_profile` is range-aware
  allocation: a zero-range bar puts its volume in its typical-price bin; every other bar spreads
  volume across every price bin its high-low range overlaps, with volume conserved
  (`docs/model/2027-01-02/volume-profile-fibonacci.md:21-40`). The implementation follows that
  rule (`crates/quantrule-model/src/readings/extended/profile.rs:513-571`). `docs/model/README.md:18`
  lists `docs/model/2026-12-17/model-constructs.md` as a current construct contract covering
  “reconstructed VWAP/profile allocation”.
- Observed: `docs/model/2026-12-17/model-constructs.md:24-33` says “Existing `volume_profile` uses
  ... a candle's entire volume is allocated to the bin containing its typical price (no spreading
  across the candle range) ... These rules are frozen and a change requires a new allocation
  contract.” That directly contradicts the current allocation contract and code; the new
  allocation contract exists in `volume-profile-fibonacci.md` but `model-constructs.md` was not
  updated or marked historical for that paragraph.
- Root cause: the 2026-12-30 model edition changed the allocation and added the new contract, but
  the earlier living construct document retained the old normative sentence and the model index
  continues to present it as current.
- Impact: a reader, agent, or reviewer following the model index can implement or audit the wrong
  allocation. The two current contracts disagree on a model-output formula, which is contract
  drift in the model layer.
- Affected contracts/docs: `docs/model/2026-12-17/model-constructs.md:19-33`;
  `docs/model/2027-01-02/volume-profile-fibonacci.md:19-40`;
  `docs/model/README.md:18`; `docs/model/2027-01-02/price-core.md:317-324` records the edition
  change.
- Dependencies: none; no code change is required for the documentation correction.
- Effort: small.

#### Options

A. Update the volume-profile bullets in `model-constructs.md` to distinguish the current
   range-aware allocation (with a link to `volume-profile-fibonacci.md`) from the historical
   typical-price allocation used by `balance_price` and older editions, and state which edition
   introduced the change.
B. Mark `model-constructs.md` as historical/superseded for the volume-profile section and point to
   `2027-01-02/volume-profile-fibonacci.md` as the current contract while keeping the old text as
   history.
C. Delete the old allocation text; this loses the historical record and conflicts with the
   append-only documentation convention.

#### Recommendation

A: retain the historical context but make the current rule unambiguous and link the current
contract. The same wording should be checked against the registry contract’s
`reconstruction_methodology` field when the Planner updates related living documents.

#### Verification

Review the edited document against `docs/model/2027-01-02/volume-profile-fibonacci.md:21-40` and
the registry formula at `docs/registry/indicators.json:452`; run
`cargo run --quiet -p quantrule-governance -- check --all` (links and model-contract checks) and
confirm no current claim of “no spreading across the candle range” remains.

#### Links

[Remediation plan](../../execution-plans/2026-12-30/whole-project-independent-audit-remediation.md), Phase 1.

### AUD-2026-12-30-83 — Multi-model domain artifact column inventory is stale

- Expected invariant: the executable domain artifact table in
  `docs/model/2026-12-17/multi-model-contracts.md:100-117` lists the reading columns after base
  identity for each domain model. The executable column constants include the current edition’s
  outputs: `VOLUME_COLUMNS` at `crates/quantrule-model/src/portfolio.rs:445-498` includes
  `profile_hvn_nearest`, `profile_lvn_nearest`, `profile_hvn_count`, `profile_lvn_count`,
  `session_profile_*`, `composite_*`, `naked_poc_*`, and the eight `balance_price*` readings;
  `STRUCTURE_COLUMNS` at `crates/quantrule-model/src/portfolio.rs:593-629` includes
  `fib_leg_state`, `fib_leg_age_bars`, `fib_origin`, `fib_1272`, `fib_1618`, `fib_2618`,
  `fib_nearest_extension_*`, `fib_secondary_*`, and `fib_confluence_*`. The registry outputs
  agree (`docs/registry/indicators.json:472-502,1829-1862`).
- Observed: the `volume` row at `docs/model/2026-12-17/multi-model-contracts.md:106` stops after
  the old `poc_migration`/`anchored_vwap` columns and omits all new range-profile, naked-POC,
  session/composite, balance-price columns. The `structure` row at line 111 lists the old
  Fibonacci levels and nearest fields only and omits the new lifecycle, origin, extension,
  secondary-leg, and confluence fields. The table therefore no longer describes the artifact
  produced by the current `portfolio.rs` column constants.
- Root cause: the table is hand-maintained and was not regenerated after the 2026-12-30/2027-01-02
  model-edition additions.
- Impact: the contract reference for clients, research tooling, reviewers, and agents is incomplete
  and can lead to missing or rejected columns when consuming domain artifacts. It is also a
  regression risk for future model editions because no check derives this table from the column
  constants.
- Affected contracts/docs: `docs/model/2026-12-17/multi-model-contracts.md:100-117`;
  `crates/quantrule-model/src/portfolio.rs:445-498,593-629`;
  `docs/registry/indicators.json:472-502,1829-1862`;
  `docs/model/2027-01-02/volume-profile-fibonacci.md:87-101,215-221`.
- Dependencies: none for the documentation update; a generator/checker would touch
  `crates/quantrule-governance` or the model build script.
- Effort: small to update the table; medium to add a generated consistency check.

#### Options

A. Update the `volume` and `structure` rows (and any other stale row) to list the current
   columns, with a note of the model edition.
B. Generate the “Reading columns” table from the same source as `VOLUME_COLUMNS`,
   `STRUCTURE_COLUMNS`, and the registry outputs, and add a governance checker that fails on drift.
C. Replace the explicit column lists with a link to the per-model provenance/catalog; this avoids
   duplication but changes the contract document’s current presentation.

#### Recommendation

B, with A as the immediate correction if a generator/checker is not approved in the same plan:
the table is derived data and should not be hand-maintained. At minimum the current rows must be
updated before any reader treats the document as current.

#### Verification

Compare the rendered `Reading columns` rows against `VOLUME_COLUMNS`/`STRUCTURE_COLUMNS` and the
registry `outputs` arrays for indicators 12, 48, and 88; run
`cargo run --quiet -p quantrule-governance -- check --all`; if option B is implemented, run the
new drift checker against a deliberately changed column list to prove it fails closed.

#### Links

[Remediation plan](../../execution-plans/2026-12-30/whole-project-independent-audit-remediation.md), Phase 1; generated drift checker is a follow-up.

### AUD-2026-12-30-84 — Profile-header exceptions in HTTP extension reference omit public auth routes

- Expected invariant: the profile header is required on record routes, while the public auth routes
  `/auth/status`, `/auth/request`, and `/auth/verify` are anonymous. `docs/architecture/http-api.md:14`
  lists the exceptions as `/health`, `/ready`, `/version`, `/profiles`, and the public auth routes;
  `docs/architecture/http-api-extensions.md:92-93` also says the header is required on record routes
  and names those three auth routes as anonymous; the gateway open-path list in
  `crates/quantrule-gateway/src/auth/middleware.rs:20-31` and the route table at
  `crates/quantrule-gateway/src/server/routes.rs:38-40` implement that behavior.
- Observed: `docs/architecture/http-api-extensions.md:52` says the header is required on every
  request except `/health`, `/ready`, `/version`, and `/profiles`, omitting the three public auth
  routes that the same document’s §9 calls anonymous and that the gateway serves without a
  profile.
- Root cause: the profile table’s exception list was not updated when the public auth routes were
  added or was copied from an older profile-only exception set.
- Impact: documentation inconsistency can cause clients, fixtures, or tests to send a profile
  header on auth routes or to assume auth requires one; support and security reviews may misread
  the trust boundary.
- Affected contracts/docs: `docs/architecture/http-api-extensions.md:49-58,90-93`;
  `docs/architecture/http-api.md:14`.
- Dependencies: none.
- Effort: small.

#### Options

A. Add the three public auth routes to the exception list at line 52 and point to the anonymous
   route table in §9.
B. Replace the inline exception list with a reference to the canonical rule in `http-api.md:14`
   and the anonymous-route table in §9, avoiding a second list that can drift.
C. Make the table say only “required on record routes” and remove exceptions; this is terse but
   less useful for an implementer scanning §7 alone.

#### Recommendation

A (with B as the longer-term cleanup): the table should state the complete exception set and link
the canonical rule. Update the manual/curl examples only if any of them currently send the header
on an anonymous route.

#### Verification

Read the edited §7 against `http-api.md:14`, `http-api-extensions.md:92-93`, and the gateway
`OPEN_PATHS` constant; run `cargo run --quiet -p quantrule-governance -- check --all` for link
checks.

#### Links

[Remediation plan](../../execution-plans/2026-12-30/whole-project-independent-audit-remediation.md), Phase 1.

### AUD-2026-12-30-85 — `tools/token.sh --out` follows symlinks and is not atomic

- Expected invariant: a secret/token-writing helper must write a mode-600 regular file without
  following a symlink, and should not expose a partial file on interruption. The repository already
  treats `--out` paths as untrusted in `tools/secrets.sh:63-67` (refusing a symlink or non-directory
  output directory) and uses a sibling temporary plus rename in
  `crates/quantrule-app/src/artifact/write.rs:73-124` (mode 600, create-new temp, rename). The
  shell's local file writers have the same atomic-replacement policy.
- Observed: `tools/token.sh:54-57` writes directly with `printf '%s\n' "$token" > "$out"` and then
  `chmod 600 "$out"`. If `$out` is a symlink, the shell follows it and overwrites the target. A
  reproduction in `/tmp/opencode` created `out.txt -> target.txt` with `target.txt` initially mode
  644, ran `./tools/token.sh --out out.txt`, and observed `target.txt` replaced by a 64-hex token
  and changed to mode 600 while `out.txt` remained a symlink. The direct redirect also truncates
  an existing regular file in place, so a crash between truncate and write can leave a partial
  token. `tools/secrets.sh:216-223` has the same direct `> "$out/$name"`/`chmod` pattern for
  individual secret files; the directory-level guard there does not reject a symlink inside an
  already-marked directory when `--force` is used (the non-force branch can also accept an
  existing symlink target because `-f` follows it).
- Root cause: the helper trusts the destination pathname and uses shell redirection rather than a
  checked, atomic write.
- Impact: a local attacker who can place a symlink at a predictable `--out` path, or an accidental
  symlink, can cause an operator running the helper to overwrite an arbitrary writable file and
  change its permissions; an interrupted write can leave a partial secret file. This is a
  local-filesystem security and reliability defect in operator tooling, although it does not
  bypass the gateway auth boundary.
- Affected contracts/docs: `tools/token.sh:1-60`; `tools/secrets.sh:63-67,216-223`;
  `crates/quantrule-app/src/artifact/write.rs:67-124`; `docs/architecture/security.md:126-130`
  (secret files are mode 600; secrets are files).
- Dependencies: none; no new dependency is needed.
- Effort: small.

#### Options

A. Make both helpers use a checked atomic write: create a sibling temporary with `O_EXCL`/mode
   600 (or `install -m 600` where available), refuse if the destination exists as a symlink or
   non-regular file, write and flush, then rename to the destination; for `secrets.sh`, apply the
   same check to every secret file (including under `--force`).
B. Refuse `--out` when the destination exists at all (`-e`/`-L`), require the operator to remove the
   old file or choose a new path, and still write through a temporary then rename; simpler but
   makes rotation slightly less convenient.
C. Only add a symlink check before the current redirect; this prevents symlink following but
   leaves the non-atomic truncate/write window and the `secrets.sh` file-level hole.

#### Recommendation

A: use the existing atomic-write pattern (temporary sibling, mode 600, rename) and reject symlink
or non-regular targets for every file in `token.sh` and `secrets.sh`. Add a regression test in
`tools/test_secrets.sh`/the token tool test that creates a symlink target, asserts a non-zero exit
with target bytes unchanged, and checks a normal `--out` write has mode 600 and no leftover
temporary.

#### Verification

Run the symlink reproduction again after the fix: `tools/token.sh --out <symlink>` must exit
non-zero and leave the target unchanged; run `tools/test_secrets.sh`, `bash -n tools/token.sh`,
`bash -n tools/secrets.sh`, and `tools/tooling-checks.sh`.

#### Links

[Remediation plan](../../execution-plans/2026-12-30/whole-project-independent-audit-remediation.md), Phase 2.

## Summary

Six findings are recorded, all Minor at this baseline. The Planner verified them against the
current code and published the remediation plan at
[`docs/execution-plans/2026-12-30/whole-project-independent-audit-remediation.md`](../../execution-plans/2026-12-30/whole-project-independent-audit-remediation.md).
All six fixes are now implemented and gate-green in the worktree: the three live-document contract
drift fixes and the operator-tooling symlink/atomic-write hardening are in the approved P1/P2
paths, and the two model-event boundary defects (`vwap_cross` equality and zero-side directions in
three sign-change events) are corrected under the human-approved `model:price-core@2027-01-03` /
registry `2027-01-02.1` edition with the Quant validation record at
[`docs/reports/2026-12-30/whole-project-independent-audit-model-validation.md`](../../reports/2026-12-30/whole-project-independent-audit-model-validation.md).
The full workspace gate passes with 5,298 Rust tests passed, 0 failed, and 70 ignored; the
implementation is committed as `996283d4` and merged in PR #1863 after all checks passed. All six
findings are `Fixed`; independent closure verification remains with the Improvement Verifier. The
complete baseline gate was green and no Critical or Major finding was identified in this pass.
