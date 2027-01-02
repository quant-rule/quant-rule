# Changelog

All notable changes to QuantRule are documented here. The changelog is grouped
by release and records meaningful user-facing or developer-facing changes. It is
the release history, not the execution tracker: issues, sub-issues, pull
requests, and their status live on the GitHub Project.

The changelog starts at the 2026-11-07 workflow documentation reset. Earlier
release notes are in [`docs/releases/`](docs/releases/), and the detailed change
history is in Git and the pull requests.

> Release tags were renumbered on 2026-11-15 so the history reads `v0.1.0`
> through `v1.0.0`. On 2026-11-16 the release-note filenames and the sections
> below were normalized to those current tags, and the next two releases were
> cut as `v1.1.0` and `v1.2.0`. Each release note keeps its historical heading
> and records the version it was prepared as. The current tag is `v2.8.0`. See
> [`docs/releases/README.md`](docs/releases/README.md) for the mapping.

## [Unreleased]

## [2.8.0] - 2027-01-02

### Added

- Formal-methods integration (`CM0474`): documented executable lifecycle and authentication protocol models plus exhaustive Rust model tests for publication safety, lease/cancel behavior, single-use/expiry/replay, revocation and ownership; documented control-plane CTMC/queue performance model, Little's Law and strong-lumpability/canonical-digest equivalence tests.
- Evaluation-only probability integration (`CM0546`): deterministic distribution summaries, Holm/Bonferroni multiple-testing correction, statistical protocol validation and empirical transition/overdispersion diagnostics in `quantrule-research`; no statistical/probabilistic field enters model events or strategy decisions.
- Security integration (`CM0631`): living threat model and OWASP/ASVS mapping, gateway route complete-mediation classification test, defensive/DoS/supply-chain/hardening/audit-gap record; no passkey/TOTP or audit-schema migration in this change.
- Architecture and methodology integration (`CM0639`): style/hybrid decision matrix, data authority/cache contract, control-plane failure/recovery matrix, offline/disconnected-first runbook, development-method and evidence-spine contracts, release-readiness SLI/SLO/release-signal/recovery document, AI-assisted-development contract, methodology decision template and PR evidence fields.

### Changed

- The workspace, web package, client contract, generated contract hash, parity fixtures, and living release markers advance to `2.8.0`; the course package refreshes its release markers and 13 PDFs while retaining the verified `v2.6.0` submission baseline.
- Updated architecture characteristics/fitness evidence and course test inventory/PDFs to the current suites; no product behavior or model/strategy decision changed.

### Fixed

- Course-teachings verification closure: corrected auth attempt docs to the production five-attempt bound; made evaluation bootstrap intervals input-order invariant and added bootstrap golden coverage; fixed pre-registration checker fail-open JSON handling and nested seed counting (plus duplicate-metric validation); added 4-worker scale equivalence and calibration evidence; corrected the failure-matrix test reference; added operational-metric/digest boundary, method-level route classification, queue-backpressure contract, raw-HTML-injection, auth-doc, and architecture build-dependency checks; aligned data-governance integration/dual-read links and review/AI/requirements templates; tightened compatibility fixtures and documented the SBOM-diff release step; refreshed course inventory/PDFs to 5,551 Rust/70 ignored/404 Bun/250 e2e; marked the prior final closure Superseded with a correction note; no signal-path, API contract, database schema, or dependency change.
- Course-teachings final correctness closure: aligned formal run/stage/auth models with production attempt constants and liveness without owner cancel, corrected the performance-model balance equations and Student-t interval documentation, enforced prospective research pre-registration (new programmes/protocols only; historical records untouched), closed SEC-08 with a source-derived route/method authorization matrix, added bounded gateway request admission (`QR_MAX_INFLIGHT_REQUESTS`, `503 service.unavailable`), allowlist negative checks, schema compatibility fixtures, prospective plan/AI-log fields and bias/review/research-decision templates, corrected data-governance wording, added the course-to-contract map, aligned SEC-08 in the audit record, refreshed the course inventory/PDFs (security self-check 6 pages), and updated the prior closure record; no signal-path, API contract, database schema, or dependency change.
- Course-teachings gap closure: completed stage/outbox/auth exhaustive models, multi-stage CTMC/calibration and equivalence evidence, evaluation-only distribution/CI/process diagnostics with golden fixtures, governance pre-registration checker, corrected threat model and exhaustive route/method authorization matrix, key-management/audit-event evidence map, hardening/UID/SBOM-diff/secret-scan checks, SMART characteristics and architecture fitness checker, ADR/AI-log/testable-claim/risk templates with prospective enforcement, schema-compatibility fixtures, PII/retention map, release-readiness links, and refreshed course inventory/PDFs; no signal-path or command contract change.
- Corrected the prior integration plan's overclaimed verification rows: it is marked `Superseded` and the new closure plan records actual observed evidence; fixed the hardening record UID from 65532 to the image's UID 10001.

## [2.7.0] - 2027-01-02

### Changed

- The workspace, web package, client contract, generated contract hash, parity fixtures, and living release markers advance to `2.7.0`; the visible scope also includes the verified CM0639 course-compliance package pinned to its `v2.6.0` snapshot.
- 2027-01-01 dated correction: entries that shipped in v2.6.0 were moved to the `2.6.0` section below; this correction is recorded in the `2.7.0` release.

### Fixed

- Fresh whole-project audit remediation (`AUD-2027-01-01-01`..`AUD-2027-01-01-26`, plan `docs/execution-plans/2027-01-01/fresh-whole-project-audit-remediation.md`): gateway compute/render GETs use the long transfer deadline; PDF exports preserve `Content-Length`; shell default-profile writes are exclusive and symlink-safe; event inspection accepts the 600,000-candle bound and analysis/chart reads stream and project large `model/readings.csv` artifacts; change-scope classification and the model contract test follow the current `2027-01-07` contract; browser palette/Help/Overview reach tab and record controls, metric formatting and dataset history limits match the shell, and the Strategy notice names its frozen model input; manual, defaults, qualification, and deadline docs align with current contracts; gateway `/ready` includes the backtest worker and soak samples `/ready`; scratch DR scopes its MinIO policy to the scratch bucket, waits for readiness, and measures clean-restore queue state; queue bootstrap resolves the local rendered secret; object-archive restore defaults to the archive source and requires a fresh target; compute-limit variables are allowlisted and documented. Model findings `AUD-2027-01-01-07` and `-08` are corrected and frozen as `model:price-core@2027-01-07` / registry `2027-01-07.1`: `chaikin_oscillator` uses the shared accumulation/distribution line so zero-range and missing-volume bars publish null from that bar onward without seeding later EMAs, and `confirmed_pivot_rejection` evaluates the latest confirmed major high and low independently with bearish high-rejection precedence on a same-bar tie; prior editions remain frozen and no claim or baseline is accepted.
- Whole-project audit remediation (`AUD-2026-12-31-01`..`AUD-2026-12-31-31`, plan `docs/execution-plans/2027-01-01/whole-project-audit-remediation.md`): retest invalidation with missing/zero ATR and side-specific ELPM denominators freeze as `model:price-core@2027-01-06` / registry `2027-01-06.1`; shell/gateway transfer deadlines, artifact temp-file safety, evidence artifact bounds and stage owner redaction, gateway path allowlists, artifact-reference trimming, HA/DR/chaos-deploy fixes, observability fail-closed checks, verification evidence citations, web epoch formatting, probe naming, and release/changelog/registry/docs drift are corrected with regression guards and governance checks.

## [2.6.0] - 2026-12-31
<!-- 2027-01-01 dated correction: entries moved from [Unreleased] per AUD-2026-12-31-03; they shipped in v2.6.0. -->

### Added

- Unified the estimated liquidation-pressure (ELPM) surface into the `liquidity` domain line: the `liquidation-pressure` line is retired as a current line, `anchored_price_activity` moves to `liquidity`, and the artifact publishes the existing liquidity proxies beside the 80 fixed ELPM mass fields and separate `distribution.ndjson` under `model:liquidity@2026-12-31` / registry `2027-01-05.1`. Added `liquidation_pressure_long_share`, `liquidation_pressure_short_share`, `liquidation_pressure_imbalance`, `liquidation_pressure_abs_imbalance`, `signal.liquidation_pressure_imbalance` (code 192, source 95), three fixed parameters, and pending claims `CLM-0465`/`CLM-0466`; existing ELPM conservation, exact `u128` serialization, and `price-core` bytes are unchanged.
- Recorded the pre-registered `PROGRAM-2026-12-31-01` development screen for the ELPM scalar surface on five `model_dev` evaluation bundles: `CELL-01` magnitude failed and `CELL-02` direction is an evaluator stop because EURUSD-2018 had no code-192 prediction rows; both cells were retired and the programme closed `no_edge` with no claim or baseline accepted and no validation or confirmation access.
- Range-aware volume-profile scopes (rolling, developing session, composite), HVN/LVN nodes, naked-POC tracking, multi-leg Fibonacci retracements/extensions/confluence, and 12 new registered events in `model:price-core@2026-12-30` / registry `2026-12-29.2`, with claims `CLM-0451`..`CLM-0462` pending; frozen prior editions and historical baselines remain unchanged.
- The diagnostic `balance_price` volume-profile median reading in `model:price-core@2026-12-28` / registry `2026-12-28.1`: the volume-weighted median bin center of the existing 96-bar/24-bin rolling profile, with no events, new parameters, or strategy eligibility; existing readings and the historical `MODEL-2026-12-25-01` baseline are unchanged.
- The diagnostic `balance_price` derived readings (`balance_price_displacement_atr`, `balance_price_reclaim_signal`, `balance_price_migration_atr`, `balance_price_compression_atr`, `abs_balance_price_displacement_atr`, `balance_price_upper_stretch_atr`, `balance_price_poc_relation`) and `level.balance_price_test` event in `model:price-core@2026-12-29` / registry `2026-12-29.1`, with fixed parameters `model.balance_price.migration_bars = 20` and `model.balance_price.test_atr = 0.25`, claim `CLM-0450`, and no strategy access or baseline acceptance; existing readings, events, and the historical `MODEL-2026-12-25-01` baseline are unchanged.
- Two-step passwordless email sign-in (email request, code/link confirmation) and the Account hub (account, sessions, agent access, notifications, research profiles).
- Shared `quantrule.queue/v1` envelope encode/decode helpers; `route.not_found` in the client contract and regenerated client artifacts; independent model golden-policy, scoped-artifact, timestamp-convention, and regression tests; new architecture reference documents split from the HTTP API and command-surface contracts.
- The v3 Swarm renderer packages the read-only repository `config/` tree as one deterministic `quantrule_config_bundle` config; the data entrypoint unpacks it to `/srv/config` so `config list` serves repository configs.

### Changed

- The workspace, web package, client contract, generated contract hash, model-service oracle, and living release markers advance to `2.6.0`; the registry has 88 indicators, 188 active events, 466 claims, 169 parameters across 15 executable domain-model lines. The retired `model:liquidation-pressure@2026-12-20` identity is rejected as a current line; historical records remain readable.
- Evidence-service structure: split the in-memory stage store and the stage submission route along existing operation seams (`REF-2026-12-29-01`, `REF-2026-12-29-02`); routes, validation order, error strings, and engine outputs are unchanged.
- Volume-profile and Fibonacci final remediation frozen as `model:price-core@2027-01-01` / registry `2026-12-31.1`: band-entry re-arm evaluates the previous bar with the previous bar's ATR, and Fibonacci reaction/break episodes expire on the bar clock through missing or non-positive ATR; affected event revisions and formulas updated while prior editions, claims, and baselines remain frozen and all claims remain pending.
- Volume-profile and Fibonacci model remediation frozen as `model:price-core@2026-12-31` / registry `2026-12-30.1`: Fibonacci band tests, reactions, and breaks are scoped to confirmed leg identity; session-scoped profile events reset at session boundaries and `signal.profile_session_va_acceptance` follows the consecutive-close rule within one session; indicator claims `CLM-0463`..`CLM-0464` are appended pending, evidence tests and fixtures updated, and edition pins advanced while prior editions remain frozen.
- Model contracts: DI short-series availability/causality, `volume_per_range` and `obv_slope` availability, MACD zero-cross warm-up, high-activity ATR/tolerance handling, explicit VWAP event precedence, scoped event ownership/dependency closure, Close timestamp convention in spec/sessions, and safe session configuration, followed by the 2026-12-25 audit corrections (opening-range completion availability, sticky measured-move state with one target hit, strict TSI/Force Index zero-cross signs, registered `band_atr` for equal-highs/lows, and missing-RVOL suppression for profile VA breakout); the corrected implementation is frozen as `model:price-core@2026-12-25` with registry `2026-12-25.1`, and `MODEL-2026-12-25-01` supersedes `MODEL-2026-12-24-01` (which superseded `MODEL-2026-12-15-01`) after revalidation.
- Strategy, execution, research, and simulation contracts: context measurement availability, intrabar excursion boundaries, research availability and split/cost validation, metric definitions, simulation check/meta/chart/review behavior, and the full-run reference digests with recorded cause.
- Clients and docs: two-step passwordless email sign-in (email request, code/link confirmation) and the Account hub (account, sessions, agent access, notifications, research profiles); masthead sign-out failure handling, auth recovery with malformed local profiles, URL-backed profile tabs and ARIA/keyboard tabs, non-interactive stat tiles, shared exposure/percent formatting, corrected GUI/template/crate/command/baseline docs, and current full-run reference values.
- Fresh whole-project model remediation frozen as `model:price-core@2027-01-04` / registry `2027-01-03.1`: `signal.cmf_cross` direction now follows the CMF cross (`+1` cross-up, `-1` cross-down) instead of candle-body sign; measured-move target state and once-per-target `signal.measured_move_target_hit` emission are keyed by numeric target price across pivot-pair changes; `cmf`, `measured_move_targets`, and affected event revisions advanced with updated contracts, golden lock, model-service oracle, regression tests, and verification evidence; prior editions, claims, and baselines remain frozen and all claims remain pending.
- Model audit follow-up remediation frozen as `model:price-core@2027-01-05` / registry `2027-01-04.1`: `level.profile_va_reentry` now requires the current close inside `[VAL, VAH]` so full value-area jumps emit no re-entry, and `signal.ichimoku_cloud_break` and `signal.bollinger_breakout` publish the crossed boundary/band as primary with close as reference (`AUD-2026-12-30-58`, `AUD-2026-12-30-60`); affected indicator and event revisions, contracts, golden lock, model-service oracle, and verification evidence advanced while prior editions, claims, and baselines remain frozen.

### Fixed

- Release publishing now verifies the release note's tag line, any concrete commit/digest against the tag commit and built image, and rejects pending commit/digest fields in a Released note; a tag-time Prepared note may remain pending until the post-release evidence record fills them, matching the documented release procedure.
- Fresh whole-project audit program remediation (`AUD-2026-12-30-88`..`AUD-2026-12-30-118`): contrarian entry-direction validation now compares effective sides; `RunManifest` rejects duplicate names and verifies digests while canonical digest sorting is duplicate-safe; strict RFC3339 timestamp validation rejects malformed separators and unpadded fields; the v3 renderer refuses symlink output components and writes atomically; gateway accounts/SMTP loopback checks handle bracketed IPv6; shell `signal fetch` streams and verifies signal artifacts up to the 512 MiB contract cap; governance docs-mode classification includes Rust-test-read docs, checker loaders fail closed, root data Markdown is link-checked, and the Rust test scanner resolves real qualified tests/async tests without helper false positives; the 17-event construct test now asserts actual emission and cited row golden tests use a checked-in fixture; browser record routes, accounts signed-out state, simulation meta percent formatting, trade export bounds, research preflight scope race, and history default-limit labeling are corrected; release CI reuse is restricted to push-to-main runs; operational scripts pass bearer headers via stdin curl configs and use the safe mode-600 writer for `bearer_token`; current docs, tutorials, model-contract addendum, module map, manual error table, and data-source links are aligned. Model findings `AUD-2026-12-30-86` and `AUD-2026-12-30-87` are addressed in the separate model-change plan and the `model:price-core@2027-01-04` edition entry above.
- Whole-project independent audit remediation (`AUD-2026-12-30-80`..`AUD-2026-12-30-85`): `level.vwap_cross` now requires a strict crossing and equality emits nothing; `signal.vwap_slope`, `signal.obv_slope`, and `signal.profile_skew` publish neutral direction `0` on exact-zero transitions; the corrections are frozen as `model:price-core@2027-01-03` / registry `2027-01-02.1` with updated indicator/event revisions, golden lock, model-service oracle, contracts, and declared future-dated exception; the current model construct, multi-model column, and HTTP profile-header exception documents are aligned with the implementation; and `tools/token.sh`/`tools/secrets.sh` use checked atomic mode-600 writes that refuse symlink and non-regular targets with regression coverage. Tests, fixtures, registry artifacts, and validation evidence are recorded in the remediation plan and model validation report.
- Whole-project audit remediation (`AUD-2026-12-30-01`..`AUD-2026-12-30-49`): model-input identity now binds period and timestamp convention with explicit promoted/staged provenance checks and model-version verification; `position_concentration`, monthly/yearly calendar walks, and Monday-UTC weekly buckets are corrected with contract/manual alignment; simulation exit filtering is order-invariant; model validation rejects `profile_value_area = 0` and the registry declares `pivots` inputs; strategy, signal, and explain paths fail closed on unpublished events/states, latched exits retain condition-bar evidence, and strategy packs reuse the schema-aware typed parser; uploads acquire the ingest permit before spooling with RAII cleanup and startup sweep; research dataset references are durable across crash windows; compute routes admit bounded concurrency; timestamp validation rejects multibyte input without panicking; shell GET deadlines cover long gateway routes, raw SVG `--plain` output is preserved, and local writes are atomic; browser state labels cover all 12 fields, transient 503s recover, history limits match the shell, palette focus and unique action ids are restored, simulation window validation matches the shell, and sign-out clears profile storage; release/CI/governance/tooling gates check all shell scripts, release-note commit/digest and evidence naming, a broken AI-log link, repository-escaping/reference links, preview tiers, and issue-template front matter; deployment secrets reject unsafe characters, multi-host wrappers parse env data without sourcing, backup/restore honour custom secret/PKI dirs and Compose env, safe `--out` checks cover secrets and PKI, private-key scanning covers nested `pki/`, and builder/test images are digest-pinned; stale current-status/contract/manual docs are aligned with implementation.
- Audit follow-up remediation (`AUD-2026-12-30-51`..`AUD-2026-12-30-79`): the v3 Swarm renderer sets `QR_ALLOWED_HOSTS` from the descriptor ingress DNS; artifact downloads use the shared three-attempt retry policy and replace Unix targets atomically without pre-deleting them; shell local writes delegate to the shared atomic writer and replace symlinks safely; `run analysis` prints availability and note; parser family usage errors derive from the generated contract; the client `StageInput` view declares `model_artifacts`; browser config-upload default names match the shell and simulation chart markers are exposed under grouped roles; current config, backup/restore, retention, workflow, release, tutorial, manual, model-contract, and client-contract docs are corrected. Model event defects `AUD-2026-12-30-58`..`60` were routed to a separate Quant/model-edition change; `-58` and `-60` are corrected in the `model:price-core@2027-01-05` edition entry above (`-59` is corrected by the 2027-01-03 edition).
- Model identity dates (`AUD-2026-12-29-03`): declared the existing future-dated model editions and registry revisions as dated human-approved exceptions in `docs/registry/model-freeze-exceptions.json`, recorded the 2026-12-29 approval decision, amended the identity-and-naming contract, and added the `model-dates` governance checker rejecting undeclared future-dated editions, registry versions, and claim dates, future approval dates, and duplicate same-line same-day freezes; no model behavior, claim, or baseline changed.
- Whole-project audit remediation: `balance_price_poc_relation` now uses the published rolling POC; scoped `price-action` artifacts declare the confirmed-pivot dependency for `level.wick_test`; typed measurement projection resolves all advertised measurement columns or fails closed; profile event generation removes quadratic dedup/history scans; signal-artifact limit entries round-trip canonically; simulation exit lab rejects unusable entry prices; evidence dataset-reference releases reset on reuse; strategy/stage selection requires the current accepted baseline; v2 deploy validation parses `sslmode` and endpoint hosts; port-parity and Python guards fail closed; report emails surface attachment/metric fetch failures; `/programme` serves the current closed programme; dashboard/ELPM/history clear on profile scope loss and mutations gate on connection state; profile recovery reloads scope; shell option values equal to global flags and strategy-evidence labels are fixed; secrets env files are safely encoded; release pin counts, change-scope docs, Makefile guidance, full-run/tutorial digest formula, current model/config docs, and retired-Python wording are corrected; verify/secrets/release/tooling checks are wired into CI and the local gate. Intentional model-output changes update the extended-readings fixture, model golden lock, v5 golden digest, and coupled-baseline digest. `AUD-2026-12-29-03` (future-dated model identity) remains open for a human identity decision.
- Volume-profile and Fibonacci verification remediation frozen as `model:price-core@2027-01-02` / registry `2027-01-01.1`: `signal.profile_session_va_acceptance` emits once when a consecutive-close streak reaches `acceptance_bars` and re-arms after leaving that side or a new session; `signal.fib_reaction` wording is aligned to one reaction per retracement test episode; stale living model links and prior PR status are corrected; prior editions, claims, and baselines remain frozen and all claims remain pending.
- Volume-profile VAH/VAL test events now re-arm using the previous bar's high (VAH) or low (VAL) band condition instead of whether the previous bar's range crossed the level; the new event thresholds now reach the scoped detectors from `ExtendedConfig`; example run configs and current-model links were advanced to the `2026-12-30` edition.
- Whole-project audit remediation across analysis, model measurement, simulation, backtest, services, client contract, governance, and docs: close-convention and intraday derived-analysis/chart alignment and labels/availability, execution-provenance risk/exposure metrics, daily annualization and fractional Monte Carlo drawdown, trailing/leading page-break pagination, simulation meta/check filters, exact-step risk sizing and funding mark refresh, reference excursion/`valid_until` parity, v5 catalog validation parity, research sequence and object-deletion locking, private swept worker workspaces, bounded signal-artifact reads/registration, merged-bundle event conflict refusal, `model_confirmation`/coverage/baseline/token-401/profile-scoped email/tolerant-reason client parity, governance evaluator direction/split/bar-mapping/cluster/validation fixes, retired analytics/qualification stages, and partition/migration copy. The model measurement fixes update the extended-domain golden fixture and are frozen as `model:price-core@2026-12-25` / registry `2026-12-25.1`, with revalidated baseline `MODEL-2026-12-25-01` seeded by migration `0047`.
- Evidence stages now delete/expire only the requesting profile's submission, require owner cancellation, and persist stage lease epochs; simulation erase records durable object-key tombstones with a sweep; gateway email caps are atomic; data guard reads use the transaction connection; runtime private temp directories are randomized.
- Deploy and tooling safety: fixture secrets rejected in release validation with explicit lab opt-in, database URL host binding, scratch DR pgBackRest network attachment, safe `pki.sh --force`, Podman-compatible `remote.sh`, percent-encoded secret URLs, explicit `lab.sh --confirm`, and safe remote argument quoting.
- Governance checks cover stale root command counts, architecture doc lengths, crate inventories, workflow template index/registry, Python-guard root Compose/data coverage, and registry event ownership.
- The composed tier now runs the small-pool ladder guard and the simulation retention-sweep guard; the merged 2.5.2 live verification reproduced the documented v4/v5 digests and verified PDF export and strict accounts E2E.

### Security

- Fresh audit hardening (`AUD-2026-12-30-88`, `100`, `101`, `104`, `111`): signal fetch streams through a bounded temporary file with digest verification and atomic rename; the v3 renderer refuses symlink output paths and writes through per-file temporary files; RFC3339 validation requires exact separators and widths; gateway accounts/SMTP loopback checks handle bracketed IPv6; operational scripts remove bearer tokens from curl command arguments and use the checked atomic mode-600 writer for `secrets/bearer_token`.
- Audit hardening (`AUD-2026-12-30-04`, `13`, `14`, `18`, `19`, `30`, `42`): v2 deploy secrets are limited to safe characters and `infra.env` is consumed as data, never sourced; `tools/secrets.sh --out` uses marker/symlink/root/home safeguards; private-key scanning checks nested `pki/` directories; uploads bound and clean temporary spools; research references are released through durable tombstones; the timestamp validator returns a structured error for multibyte input; builder/test images are pinned by digest.
- Release mode rejects checked-in fixture credentials unless the explicit lab/test opt-in is set; destructive PKI rotation and lab provisioning require validated destinations/explicit confirmation; remote descriptor values are restricted and quoted; PDF document identity headers are forwarded through the gateway for verified exports.

## [2.5.2] - 2026-12-23

### Fixed

- Release CVE-gate closure: `Dockerfile.release` purges unused `apt`, `libapt-pkg7.0`, `libssl3t64`, and `openssl-provider-legacy` after package upgrades, closing unfixed High `CVE-2026-120664` without an allowlist waiver; no service binary links OpenSSL and the runtime entrypoint does not use apt. `v2.5.1` is withdrawn because its immutable tag's release workflow passed the GLIBC fix and composed suite but failed the CVE gate on two violations; `v2.5.2` supersedes it with the same product scope, runtime package purge, and `ubuntu-24.04` release-binary pin.

### Changed

- The workspace, web package, client contract, generated contract hash, and model-service version-string oracle advance to `2.5.2`; `model:price-core@2026-12-13` and `MODEL-2026-12-15-01` remain frozen.

## [2.5.1] - 2026-12-23

### Fixed

- Release workflow GLIBC compatibility: the `release-binaries` CI job is pinned to `ubuntu-24.04` so binaries require glibc no newer than the pinned Debian trixie-slim runtime's GLIBC 2.41. `v2.5.0` is withdrawn because its immutable tag's release workflow failed the composed suite with `GLIBC_2.43` missing; `v2.5.1` supersedes it with the same product scope and this compatibility fix.

### Changed

- The workspace, web package, client contract, generated contract hash, and model-service version-string oracle advance to `2.5.1`; `model:price-core@2026-12-13` and `MODEL-2026-12-15-01` remain frozen.

## [2.5.0] - 2026-12-23

### Added

- `quantrule-document`: a pure deterministic in-memory document/PDF crate using pinned `krilla 0.8.2`, `skrifa 0.42.0`, and bundled Liberation Sans 2.1.5 (OFL 1.1) with no clock, I/O, runtime font discovery, or external process; golden PDF and determinism tests pin its bytes.
- Server-generated document endpoints `GET /runs/{id}/report.pdf`, `GET /research/runs/{id}/comparison.pdf` (optional `baseline`), and `GET /simulation/runs/{id}/review.pdf`; the simulation review states `Research plane — never evidence.` and invents no run id or canonical digest. Responses carry `Content-Type: application/pdf`, a fixed attachment filename, schema, renderer version, SHA-256, and content length.
- `run export <run_id> --format pdf [--out]`, `research export <improvement_id> --format pdf --out <file> [--baseline <id>]`, and `simulation export <sim_id> --format pdf --out <file>` with atomic local writes, verified headers, and `DocumentExport` receipts (`kind`, `source_id`, `document_schema`, `renderer_version`, `sha256`, `bytes`, `filename`, nullable `saved_to`); `--out` is local-only and never sent to the gateway.
- Browser Download PDF controls (`run-report-pdf`, `research-export-pdf`, `simulation-export-pdf`) save server bytes unchanged, separate from browser-native Print (`printDocument.ts`); the report email action is labelled **Email report to me** with transport-acceptance wording and receipt audit fields.
- New contract views `DocumentExport`, `ReportEmailAttachment`, and `ReportEmailPreview`; regenerated contract tables now report 111 commands, 161 views, and 50 errors.
- PDF export and email-sharing hardening: the measured document layout reserves full chart height including wrapped legends, keeps headings with following content, moves charts to a new page when needed, repeats table headers without stranding them, and emits tagged PDFs with document language and heading/table structure.
- Browser PDF downloads verify HTTP success, media type, PDF magic, schema, renderer, filename, and SHA-256 with Web Crypto before saving; a server-derived receipt separates the PDF checksum from canonical/published evidence digests, and failed checks save nothing.
- Structured browser email receipts show every attachment candidate with size, included/omitted state, and reason, plus a distinct already-accepted state; Export/Share action groups are consistent across run report, research comparison, and simulation review, and browser Print is registered as presentation-only.
- Read-only document-email preview (`run email preview`, `research email preview`, `simulation email preview`) reuses the server attachment planner and ownership/mail checks without claiming, logging, or sending; preview dialogs show recipient, subject, attachments, and encoded size.
- Self-email for research comparison and simulation review (`research email`, `simulation email`) with document-type/source/baseline idempotency, cross-document hourly rate limiting, PDF-only attachment candidates, and corresponding browser actions/receipts.
- Export & Sharing UX Refinement: static high-fidelity mockup under `docs/design/2026-12-22/export-sharing-mockup/` (HTML/CSS/JS, 19 Chromium renders, render assertions, and component/command mapping); shared `DocumentOutputActions.svelte` surface with dominant Download PDF, separated Print, secondary Markdown/CSV, and an **Email a copy** group showing the verified recipient; wide **Email preview** dialog with dedicated attachment audit rows, omission reasons, expandable SHA-256 details, message-size block, collapsible body, and persistent footer; compact structured PDF/email receipts and actionable retry controls; clean print stylesheet suppressing the complete action surface and surrounding application chrome.

### Changed

- Browser PDF Print stays browser-native and is registered as a presentation-only adapter; no shell Print command exists.
- Print styling hides chrome, navigation, controls, forms, and transient banners, shows surface print headers, avoids splitting tables/figures/rows, repeats table headers, and switches chart tokens to a light high-contrast palette; Print is browser-native and never a PDF renderer.
- Report email now attaches the server run-report PDF first, then config files sorted by name, then run artifacts, and adds a mandatory deterministic `delivery-manifest.json` (`quantrule.email-delivery-manifest/v1`) when any candidate is omitted. Encoded MIME size is checked through the transport's own builder against the 10 MiB cap; the PDF and needed manifest fail closed, omitted candidates carry explicit reasons (`message_cap`, `unavailable`, `hash_mismatch`), and receipts keep `sent`/`reason` while adding `message_bytes` and typed `attachments`. `sent` now explicitly documents configured transport acceptance, not delivery or read; failed notifications omit the PDF with a body note; research decision emails stay text-only; non-2xx error envelopes and idempotency are unchanged and no `relay_accepted` field was added.
- Updates the report-email notes, client/API/manual documentation, ADR-2026-12-22-01, execution plan, and AI transparency log; canonical run records and digests are unchanged.

- The workspace, web package, client contract, generated contract hash, and model-service version-string oracle advance to `2.5.0`; `model:price-core@2026-12-13` and `MODEL-2026-12-15-01` remain frozen.

### Fixed

- Evaluator statistical-validity remediation: typed model-claim and directional/prediction evaluators now use Newey-West Bartlett HAC dependence-aware bounds (primary bandwidth 3H with H/2H/3H sensitivity), circular moving-block risk bounds, block-preserving deterministic controls, fail-closed singleton-cluster handling, enforced per-instrument replication for reading and interaction claims, and additive Monte Carlo resolution disclosure fields; deterministic synthetic calibration tests cover both evaluator paths; `--shuffle-draws` is rejected on reading and `interaction_delta` claims. Historical evidence, claims, and baselines are unchanged.
- Export and sharing UX remediation: dialog titles now use unique Svelte instance IDs so every open modal's accessible name resolves to its own heading; all buttons and disclosure summaries in the shared document output surface and wide email preview dialog meet 44 px minimum targets; preview failures and send failures are distinct, actionable states (`Preview not available` / `Email not accepted`) with correct retry controls and no false receipt; send failures stay visible inside the open preview dialog and never duplicate dispatch; accepted receipts expose transport-acceptance accessible wording. Expanded deterministic browser tests cover all three document surfaces, PDF/email errors and retries, already-sent preview, attachment SHA-256 details, recipient fallback, keyboard focus, unique dialog labels, short-viewport scrolling, and live accounts/Mailpit preview-send-repeat behavior.

## [2.4.1] - 2026-12-22

### Fixed

- The release-workflow failures of withdrawn `v2.4.0` are fixed: the shell Markdown export test normalizes CRLF checkout line endings for the shared fixture so the Windows CLI gate matches the shell's deterministic LF output, and `tools/verify.sh` plus the raw-curl tooling (`tools/accounts/seed.sh`, `tools/accounts/smoke.sh`, `tools/remote.sh`, `tools/test_backup.sh`, `deploy/v3/chaos/lib.sh`) send the generated `X-QuantRule-Client-Contract` header on non-probe API calls; README and security examples were updated and `tools/test_verify.sh` guards the header.
- `v2.4.0` is withdrawn because its release workflow failed the Windows CLI test and composed tier; `v2.4.1` supersedes it with the same product scope and these release-workflow fixes.

### Changed

- The workspace, web package, client contract, generated contract hash, and model-service version-string oracle advance to `2.4.1`; `model:price-core@2026-12-13` and `MODEL-2026-12-15-01` remain frozen.

## [2.4.0] - 2026-12-22

### Security

- `/auth/verify` now keys code attempts by normalized email and link-token attempts by token hash (10/min per key) with separate replica-global ceilings (the link ceiling is ten times the code ceiling) and the store's five-attempt code cap; expired limiter keys are pruned, so an unauthenticated invalid-link burst can no longer consume a shared `verify:unknown` bucket and lock out valid link sign-ins.
- The derived Patroni image runs as the non-root `postgres` user with an explicit `/bin/sh -c` entrypoint, and the rendered unit executes its secret-export wrapper; `.dockerignore` and the build-context checker exclude multi-host rendered `env`, `secrets.env`, and `pki` paths.

### Fixed

- Accepted model-tier research decisions now persist the linked run's exact single `model_version` (and refuse missing, multiple, or invalid identities) through both memory and Postgres ledgers; migration 44 seeds the accepted `MODEL-2026-12-15-01` baseline (`model:price-core@2026-12-13`, 2026-12-15) for fresh ledgers, and `baseline list/show` plus their command contracts expose `model_version`.
- Analytics publish `order_count` as the derived `fill_count + rejection_count` with matching observations, and the metric dictionary/contract document `loss_count = count(net_pnl < 0)` so break-even trades are neither wins nor losses.
- Simulation `event_rows` uses the last pre-entry bar for multi-bar confirmation (`close_back`), `best_cell` preserves documented table order on equal-mean ties, ELPM `compute_with_activity` fails closed with bars-aligned unavailable output on activity length mismatch, and bracket entry validates the triggered leg before OCO cancellation so a rejected trigger leaves the opposite leg live for its remaining validity window.
- Living docs match the implemented surfaces: the browser README names the 104-command contract, the packs gap text is removed, the HTTP API lists `/models` and `/models/selection/{config_id}`, simulation docs name registry `2026-12-20.1`, and the multi-host runbook documents TLS port `5671`, four-database backup/restore, sanitized queue definitions, and queue rebuild; a `living-docs` governance check guards these literals.
- Choppiness index now follows the registry 14-bar definition and becomes available at bar 13 with 14 true ranges, with the extended domain golden fixture regenerated; research pre-registration accepts run v5 `strategy_pack` configs, propagates cited model artifacts, and resolves `data`/`execution` filenames from `run.json`; stale price-core registry, data-plane model key, and `output_root` documentation were corrected.
- The Python guard scans source, tooling, deploy, and CI files (documentation excluded, intentional guard checks allowlisted), and the file-size checker now covers shell sources under `deploy/` and `tools/`; the v3 HA ingress helpers moved to `deploy/v3/ingress-failover.sh` to keep `deploy/v3/test.sh` under 1,000 lines.
- `tools/soak.sh` defaults to the 48-hour release gate and labels longer runs as non-goal samples, matching ADR-PC-001.
- `deploy/v3/dr/scratch.sh` creates the scratch Compose env file before applying its mode, and `tools/restore.sh` runs `db-bootstrap` on a fresh target so restore after `make reset` has the four databases and roles.
- The manager-quorum metric counts only Ready Swarm managers; remote copy scripts stage writes with `set -eu` and fail non-zero on a failed copy; and v2 queue URLs percent-encode the queue username and password.
- The gateway requires `X-QuantRule-Client-Contract` on every non-probe API route before authentication and refuses a missing or stale hash with `409 client.contract_mismatch` naming expected and reported hashes; the shell sends the header on every request, and the browser gates app content and data calls on a contract mismatch. The narrow masthead is compact at 390 px while retaining all navigation destinations, and option forms render lookup fields without duplicate nested labels. Stale frontend documentation was corrected (the 104-command count, client-native local paths, and the obsolete v2 signal-create gap).
- `run charts` refuses absolute, `.`, `..`, traversal, symlink, file, and non-empty directory targets before any gateway request, extracts through a fresh staging directory, and prints the run id in human output.
- ELPM grid validation bounds the anchor generation distance `max(|k_min|, |k_max|)` before iteration, so a small span far from the anchor is rejected promptly, and registered boundaries follow the contracted direct `B(k) = Q(A * r^k)` formula instead of recursive quantization.
- Model bundle cache keys now include the producing image identity, and cached artifacts are hash-verified and repaired on mismatch; ELPM unavailable-reason, distribution-coverage, and side code maps are registered in the indicator registry and generate both the shell and browser label tables.
- Model spec panel computation now rebuilds the panel in declared order and rejects extra instruments; measured-move invalidation counts equality at the origin as an ambiguous touch; promoted session events feed flat-report and v1-spec projections; POC-cross uses strict crossings with the crossing direction.
- Close-timestamp datasets aggregate M1 rows into higher-timeframe bars by interval start with close timestamps and availability, select strategy context bars by their close under the declared convention, and compute report, provenance, and session-coverage open times from `bar_start`; model bundles record `timestamp_convention` and refuse to merge mismatched conventions.
- First monthly and yearly analytics returns now compare period-end equity with `initial_cash` instead of peak equity, and trade-to-regime attribution maps each entry day to the causal trailing-regime offset `i - REGIME_WINDOW`, skipping entries before the 20-day warmup.
- Simulation UTC parsing validates calendar dates and unsigned clock fields, accepts documented offset-less forms as UTC, and exit/meta/check entry points refuse horizons above their documented maxima with checked arithmetic instead of panicking.
- Simulation meta/check responses publish numeric EMA-stack, RSI-zone, and ATR-bucket codes and structured check failure codes mapped by both clients through generated label tables; draft runs advertise mark/unmark/oracle only after selection, and a missing selection returns `simulation.mark_invalid`.
- Evidence reconciliation marks are scoped by profile in an additive table while legacy global marks remain untouched for rollback and are ignored, and stage citations that cannot be registered receive a terminal skip mark so they no longer starve later bounded reconciliation batches.
- Stage completion maps transient stage-store and object-store failures to `500 internal` and `503 service.unavailable` so the worker retries with its manifest retained, while definitive missing-manifest, mismatch, and artifact failures stay `stage.invalid`; stage summaries and details publish `cited` and omit `delete` for cited artifacts.
- Evidence compare, trades, and programme-version routes map malformed query and path extractor rejections to the JSON `run.invalid` or `research.invalid` error envelope instead of returning Axum plain text.
- Run submission now compares or inserts lineage atomically inside the Postgres transaction and validates memory lineage before mutating run state, so the same set is idempotent, an empty or different supplied set is refused, and a failed memory submission leaves no partial state.
- `QUANTRULE_API_URL` must be an absolute `http`/`https` URL and is rejected as a usage error before any request; stored-session parsing is deferred until no explicit or environment token is present, and `auth login`, `auth verify`, `auth logout`, and `auth status` still work with a corrupt `session.json`, which a new sign-in or logout replaces or clears.
- Shell and browser Markdown report exports use the generated view formats from one shared golden fixture; the browser gates app content and data calls on API or client-contract mismatch, renders session expiry as the server UTC instant, links help docs to repository documents, and uses inline expiry validation instead of inventing `token.invalid`.

### Changed

- Frontend UX evolution from `ASSESS-2026-12-22-01`: Overview prioritizes failed runs/decisions and adds a presentation-only Research Desk strip; narrow navigation uses compact scrolling strips with active-destination reveal and a persisted compact/comfortable table-density toggle; Dashboard surfaces period/sample/cost decision context; Run Report leads with published results/costs and moves provenance later; Analysis adds family navigation and unavailable summaries; Charts expose CLI source commands; Compare adds comparability context; Configs/Research group advanced inputs and make CLI previews collapsible; Workbench, Inspect, Datasets, Programme, Simulation, History, and Help add hierarchy and discovery improvements. All 104 commands, 158 views, defaults, validation, server-owned actions, and evidence boundaries are unchanged.
- The browser research dashboard is context-first: a shared run context strip (also persistent across every run-record tab), paired total return and maximum drawdown, four groups covering all 12 headline metrics with accessible definitions and unavailable reasons, ordered evidence and robustness, investigation links, retry states, and shared formatting with Analysis. Chart plots and standalone exports now use one theme-invariant dark palette—including canonical run/simulation SVGs, interactive SVG export, and the shell gallery—while responsive layouts avoid page-level overflow at 390, 768, 1024, and 1440 px and the simulation chart exposes Focus chart, a visible shortcut legend, and a pointer-independent readout.
- Client conformance now records the separation between shared domain capabilities, client-native integration adapters, and presentation-only entries, including the token-storage security rationale; browser parity tests check contract headers, methods, routes, query strings, and bodies across every declared command operation.
- Whole-project refactor: split oversized modules along capability seams, made the artifact-column contract registry-checked, extended the file-size gate to non-generated browser source, moved SVG chart rendering out of the research analysis module, and removed the shell contract dead-code allowance and unused generated fields. No command, artifact, numeric, or browser behavior changed.
- Whole-project refactor campaign 1: corrected the structure scorecard's production panic metric (inline tests, test directories, and comments excluded), extracted the shared PostgreSQL advisory gate into the runtime Postgres adapter, and consolidated Postgres run finalization under `postgres_runs/finalize` with shared outbox and stage helpers. No command, artifact, numeric, schema, or browser behavior changed.
- Whole-project refactor campaign 2: shared the gateway proxy family prologue, split the backtest stage runner into feed and manifest modules, and extracted run fingerprinting, path resolution, and strategy condition helpers from their composition roots. No command, artifact, numeric, schema, or browser behavior changed.
- Whole-project refactor campaign 3: documented the remaining lint allowances, moved the service client configuration-error mapping into `quantrule-runtime`, and replaced the duplicated browser store generation/reset/stale-response guard with one scoped-store helper. No command, artifact, startup error, schema, or browser behavior changed.
- Whole-project refactor campaign 4: shared the Model, Strategy, and Portfolio stage-panel scaffold, split the worker and simulation test support modules by concern, and moved the remaining inline test tails to sibling test modules. No command, selector, text, artifact, fixture, schema, or browser behavior changed.
- Whole-project refactor campaign 5: split the Configs, Packs, SimulationChart, RunDetail, and Runs panels into focused child components and controllers, with every panel below 600 lines. No command, route, request, selector, text, fixture, schema, or browser behavior changed.
- The workspace, web package, client contract, generated contract hash, and model-service version-string oracle advance to `2.4.0`; `model:price-core@2026-12-13` and `MODEL-2026-12-15-01` remain frozen.

## [2.3.0] - 2026-12-21

### Added

- ELPM verification and ten-premise exploratory model campaign: re-verified the ELPM production integration and recorded `PROGRAM-2026-12-20-01` evaluating ten new-typed event premises once on `model_dev` under the cumulative 897-opportunity correction (`CELL-04` nominal pass only; all ten retired `no_edge`), with raw claim results and evaluation manifests committed under `docs/reports/2026-12-20/model-verification-results/`. No claim accepted, no baseline changed, no validation/confirmatory access, and ELPM remains diagnostic-only with Record B incomplete.
- ELPM production integration: registered `anchored_price_activity` with an additive typed sparse output contract and diagnostic claim `CLM-0448`, added the `liquidation-pressure` 16th executable candidate line and `liquidation_pressure` taxonomy, added `quantrule.model/v5` optional ELPM configuration, scoped ELPM engine computation, fixed 80-column readings plus separate `distribution.ndjson` artifact/provenance/cache/digest coverage, and the shared `model elpm` reporting API and shell/browser parity. ELPM is diagnostic-only: no claim or baseline is accepted, strategy v12 rejects the line, Record B remains incomplete, and the existing fifteen model lines are unchanged.
- Development-only ELPM core: exact binary64-to-integer mass conversion, deterministic decimal price quantization, finite signed anchored grid construction, causal anchored price activity, five-scenario long/short pressure aggregation with exact integer conservation, fixed 80-field artifact rows, and canonical CSV/NDJSON development outputs. ELPM remains outside the production model registry and no claim or baseline is accepted.
- Multi-model gap closure: complete charter fields and experiment ledger for `PROGRAM-2026-12-17-01`, programme version 2 migration `0040_programme_search_space` covering the full recorded search space, trend and volatility research probes with enforced config content hashes, bounded fan-out/retry, model-portfolio and computation-identity schemas, and `quantrule_data::partition` purge/embargo helpers.

### Fixed

- Playwright visual baseline refresh for the ELPM production integration: updated the Programme and Help screenshots (`programme-{wide,narrow}`, `help-{wide,narrow}`) to the ELPM report panel and `model elpm` command layout; `visual.e2e.ts` passed 18 tests and PR #1758 CI `web-e2e` was corrected.
- ELPM production integration re-verification: separated the flat report schema token (`quantrule.elpm-flat-report/v1`) from the shared reporting view (`quantrule.elpm-report/v1`), bounded ELPM grid spans before allocation, serialized `distribution.ndjson` `pressure_mass_units` as exact decimal strings, added rendered browser coverage tests and shared shell/browser ELPM parity fixture data, and reconciled stale 16-line inventory, registry-count, and 104-command documentation.

### Changed

- Legacy absorption constructs are diagnostic-only and excluded from the new participation domain artifact; same-bar measured-move target/invalidation returns ambiguous code `2` without emitting a hit event; all 447 validation claims have contract records and four-dimensional relationship fields; D1/D2/D5/D7/D8 approvals and V01–V40 traceability are recorded.
- Multi-model gap closure 2: synchronized claim/contract/relationship records and added cross-file fail-closed checks; populated level-event precedence and concrete charters for the 21 pre-outcome cells; reconciled `PROGRAM-2026-12-17-01` to programme version 3 (`0041_programme_search_space_v3`) with the full recorded search ledger alpha `0.05/884`; committed claim result files, error records, manifests, and 150-cell `cell-results.json`; added deterministic property tests and required property evidence for every active indicator/event; documented `implementation_revision` and selective dependency-fingerprint cache identity; added a real 15-model worker integration test and composition-policy test; froze draft assessment `ASSESS-2026-12-19-01` while preserving `ASSESS-2026-12-18-01`. No claim/baseline accepted, no confirmation partition accessed, and no new release tag, deployment, or production migration created.
- Multi-model final closure: hardened direct evaluator state filters and added deterministic seeded permutation controls for non-event magnitude/context/risk claims; switched domain and cross-asset provenance to the canonical session token; restricted panel source paths to the spec directory and fixed the panel session-calendar test fixture; documented the baseline timezone split (`rvol_time_of_day` UTC slots versus session-local time-of-day/calendar baselines) and added causal tests; reconciled the programme to version 4 (`0042_programme_search_space_v4`) with 129 prior cells, 887 recorded opportunities and alpha `0.05/887`; added the 279-entry `experiment-ledger-v2.json` preserving the prior ledger as frozen history; and reconciled contract, status, plan, and V-table records. No claim/baseline accepted, no confirmation partition accessed, no production migration, and `model:price-core@2026-12-13` / `MODEL-2026-12-15-01` remain frozen.
- The workspace, web package, client contract, generated contract hash, and model-service version-string oracle advance to `2.3.0`; `model:price-core@2026-12-13` and `MODEL-2026-12-15-01` remain frozen.

## [2.2.1] - 2026-12-19

### Security

- Close the release CVE gate without weakening or allowlisting Critical findings: the runtime image purges unused `perl-base` and `libsqlite3-0`/`liblastlog2-2` packages that Debian/Grype falsely attributed the absent `Module::Load` and SQLite CLI-only `.recover` advisories to; the runtime uses no Perl and no service binary links SQLite.
- `v2.2.0` is withdrawn because its release workflow failed the CVE gate (2 Critical, 3 violations); `v2.2.1` supersedes it with the same product behavior and the runtime package purge.

### Changed

- The workspace, web package, client contract, generated contract hash, and model-service version-string oracle advance to `2.2.1`; `model:price-core@2026-12-13` and `MODEL-2026-12-15-01` remain frozen.

## [2.2.0] - 2026-12-19

### Added

- Final expert-assessment dossier `ASSESS-2026-12-18-01` freezes the merged WP0–WP6 multi-model closure state at snapshot `fc0f4233` (including the 15-model portfolio contracts, `PROGRAM-2026-12-17-01` no-edge/retired closure evidence, WP6 review and tier verification records, and the Phase 7 no-migration decision) in merged Markdown and PDF, with manifest/checker validation and a fresh-context no-gap audit.
- `qr-governance improvement evaluation-bundle` composes closed domain-model artifacts into one deterministic research evaluation bundle (joined readings columns and owned events with source/output SHA-256 manifest), and `cargo run -q -p quantrule-app --example model_report` runs the model-report use case locally for reproducible research artifacts.
- `model-claim` reports `alpha`, `primary_cells`, `corrected_alpha`, campaign-corrected lower/upper bounds, and `campaign_verdict`; indicator-state direction claims now use the registered `model-prediction` barrier evaluator, and event magnitude randomization follows `expected_direction`.
- Typed evaluator condition gates: context `state_all` accepts `oppose_prediction`, `match_column`, and `oppose_column` clauses; `interaction_delta` evaluates `state_all`, honors `expected_direction: decrease`, and emits campaign-corrected bounds and `campaign_verdict`; event magnitude/risk claims filter entries by reading state; and event risk claims gain a directional effect/coverage/random-control verdict path while indicator risk keeps its rank/ratio calibration.
- Remaining 14 `PROGRAM-2026-12-17-01` model waves were frozen and evaluated once on `model_dev`: 147 typed/support claims `CLM-0301`..`CLM-0447` observed (0 development pass, 138 fail, 5 insufficient, 4 evaluator stop), 21 premises closed as pre-outcome blockers, evaluator `interaction_delta` event-direction state matching and progression state output declarations completed; report `docs/reports/2026-12-18/model-premise-remaining-waves.md`; no claim accepted or baseline changed.
- Coupled frozen-probe execution: `POST /research/governance/probes/{probe_id}/execute` runs the frozen probe through the coupled model-tier pipeline path restricted to `model_dev`, appends diagnostic-only experiment-ledger evidence, and returns `quantrule.probe-execution/v1` with no claim acceptance or production selectability.
- Coupled multi-model orchestration: `quantrule.run/v4` `models` selection, concurrent reference-only worker fan-out to model bundles, sorted deterministic fan-in, `model/selection.json` + run-row `model_selection`, migration `0039_run_model_selection`, and shell/browser run-detail display.
- Domain model artifacts compute only their bound dependency closure through `ComputeScope` in both the application pipeline and model-service bundle/object computation; legacy `price-core` and non-candidate lines keep the full computation.
- `quantrule.model-spec/v2` supports `panel.max_staleness_secs`; panel readings and `panel.csv` publish resolved observation staleness and provenance records the bounded as-of policy.
- `PanelConfig.max_staleness_secs` adds a bounded as-of staleness policy to panel alignment while default zero preserves exact common-timestamp behavior.
- Each `TimeframeSeries` propagates canonical metadata and exposes explicit per-candle `candle_available_at` timestamps using its timeframe interval and timestamp convention.
- Claim relationship registry carries an explicit structured `evidence_dependence` scope for all 300 claims (pending evidence markers until accepted research evidence is linked); checker rejects empty/unscoped entries.
- `TimeframeSet` carries validated canonical metadata attached at the pipeline boundary; invalid metadata blocks model loading (`PipelineError::Metadata`).
- Typed `quantrule_data::CanonicalMetadata` with explicit bar bounds/availability arithmetic; `DataConfig::canonical_metadata` validation at the model bundle boundary; incompatible panel metadata (timestamp convention/adjustment/calendar) is rejected before alignment.
- Model-service model artifacts now record the exact catalog data digest and execution image identity in computation provenance; `canonical_input.data_identity` records the catalog digest beside the config label.
- Model artifact cache identity now includes a generated per-model dependency-definition fingerprint; unrelated model artifacts stay reusable while shared dependency changes invalidate dependents, and the model-service bundle prefix uses the dependency token for domain lines.
- Accepted baseline records carry an optional exact `model_version`; strategy v12 selection and multi-model stage submission reject a baseline that belongs to another model (`model-baseline-mismatch`); migration `0038_baseline_model_version` adds the column.
- Added evidence-service `POST /research/governance/probes/{probe_id}/evaluate` for frozen research-probe fixture evaluation; results never create acceptance or production strategy eligibility.
- `quantrule.model-spec/v2` panel declarations may carry per-instrument `panel.metadata` (denominations, timestamp convention, adjustment policy, universe version, session calendar); provenance records the declared metadata and its source.
- `qr-governance improvement claim-decision` appends validated immutable acceptance, validation, decision, or retirement history events to `validation.json`, bridging governance decisions to strategy claim eligibility without editing definitions.
- Domain model readings publish per-row `available_at` and domain event artifacts publish `occurred_at`/`available_at`; complete live contract records for active indicators/events/non-legacy claims are checked by the extended `model-contracts` checker (`docs/registry/contracts.json`).
- `model-contracts` governance checker enforcing four distinct indicator/event/claim/evidence schema responsibilities, derived model ownership, and complete four-dimensional claim relationship coverage; accepted-baseline validation on strategy selection and multi-model strategy stage submission (`model-baseline-unknown`); per-row timeframe canonical provenance and panel `available_at`/`staleness_secs` metadata; model-service reuse of a complete published bundle manifest before recomputation.
- `PROGRAM-2026-12-17-01` trend wave prerequisites: 12 pending trend claims (`CLM-0289`..`CLM-0300`, including four target direction claims), frozen `trend-protocol.json`, event-derived and indicator-state direction predictions, composite/alignment `state_all` gates, and `expected_direction` magnitude verdicts; no outcome read or claim accepted.
- The multi-model portfolio contract and `trend`/`volatility` vertical slice: a build-generated 15-line candidate model catalog with shared-registry indicator ownership, event/claim owner maps, dependency propagation, closed domain artifact projections and provenance.
- All 15 candidate domain lines now produce closed artifacts: fourteen single-series lines over existing registry inputs (`trend`, `momentum`, `volatility`, `risk`, `volume`, `participation`, `flow`, `liquidity`, `price-action`, `structure`, `progression`, `path`, `session`, `calendar`) and `cross-asset` over a point-in-time `quantrule.model-spec/v2` panel run; domain-only progression and session plus wave-one/wave-two indicator columns are isolated from the unchanged legacy `price-core` bundle.
- Wave-two candidate-model indicators/events are implemented and registered: `stochastic`, `cci`, `tsi`, `historical_extreme_range_ratio`, `adverse_close_streak`, `anchored_vwap`, `rvol_time_of_day`, canonical `high_activity_limited_progress` observation/resolution (absorption is a labelled hypothesis), `force_index`, `chaikin_oscillator`, `close_location_volume_pressure`, `price_impact_proxy`, `volume_per_range`, `confirmed_pivot_rejection`, `chart_pattern`, `equal_highs_lows`, `measured_move_targets`, `run_length`, `pullback_depth`, `bar_overlap_ratio`, `range_compression_ratio`, `choppiness_index` (narrow ADR), `relative_strength_slope`, `leadership_rotation`, `cross_asset_spread`, `time_of_day_baseline`, `session_opening_gap`, `session_overlap`, `opening_range_extension`, and `calendar_seasonality_baseline`; 86 indicators, 174 active events, 145 fixed parameters, 300 validation records (no new claims accepted), row golden fixtures, and verification matrices are current.
- Phase 0/1 contracts complete: four separate indicator/event/claim/evidence schemas and API types; canonical OHLCV metadata with explicit `bar_start`/`bar_end`/`available_at`; D3/D4/D6 construct and partition-allocation records; centralized rubric/programme error-budget governance; frozen research probe with fixture and strategy rejection; claim relationship registry (`computation_dependencies`, `semantic_overlap`, `evidence_dependence`, `composition_policy`); complete model computation identity/cache key and dependency-graph invalidation; evidence migration `0036_model_governance` with memory/Postgres stores and HTTP routes for programme versions, append-only experiment ledger, immutable evidence/validator/acceptance records, and frozen probes; stage migration `0037_model_selection` and multi-model `model_artifacts` strategy input with fail-closed bundle merge and `selection.json` model-selection manifest; typed evaluator extensions including direction-target `interaction_delta`; `models` and `model selection <config_id>` shell/browser read models; and orchestration fixtures/tests for two-model failure, synthetic 15-job fan-out/fan-in, scale invariance, and reference-only payloads.
- Wave-one `trend`/`volatility` NEW indicators are implemented: ATR-banded `supertrend` with `signal.supertrend_flip`, causal `ichimoku` with `signal.ichimoku_cloud_break`, rule-pure `bollinger_bands` MAD envelope with `signal.bollinger_breakout` (ADR accepted), and `chaikin_volatility`; 7 pending validation claims and registry verification evidence are registered without accepting any claim or baseline.
- The approved multi-model premise inventory `PROGRAM-2026-12-17-01` records 150 premises (10 per candidate domain model) for the research campaign and Expert Assessment evidence; screening against retired claims replaced 3 overlaps (`TR-08`, `SE-02`, `ST-03`) and execution remains blocked on model/indicator implementation and claim/config freezing.
- `quantrule.strategy/v12` selects one or more executable model identities, requires an exact `model_baselines` entry for each selected model, validates claim timeframes, enforces explicit pre-registered `claim_compositions` pairs for related/overlapping claims, and rejects research-probe references; `v11` remains readable.
- Execution plan and Phase 0/1 requirements/design contracts for the multi-model architecture; `price-core` remains frozen and no new indicators, claims, baselines, or confirmation data are introduced.
- Expert assessment dossier `ASSESS-2026-12-16-01` freezes the complete post-closeout model/strategy evidence at commit `247bb42c`, including registry v3, typed strategy, data admission, RVOL protocol/tooling, development no-edge result, and prior diagnoses.
- The human-supplied expert diagnosis for `ASSESS-2026-12-16-01` is recorded in Markdown and PDF at `docs/assessments/2026-12-16/diagnosis/ASSESS-2026-12-16-01.*`; the manifest status is `answered` and the diagnosis is triaged for a separate read-only evaluator audit.
- The read-only RVOL characterization evaluator audit `docs/audits/2026-12-16/rvol-evaluator-audit.md` confirms the diagnosis's six evaluator defects and records three additional findings: singleton-stratum variance omission, unenforced protocol admissible-year/exclusion rules, and double-counted matched non-overlap windows; status is `Published` with findings `Triaged`.
- Execution plan `docs/execution-plans/2026-12-16/rvol-evaluator-remediation.md` is approved (human, 2026-12-16) and maps `AUD-2026-12-16-01..09` to a gated v2 evaluator remediation with a P1 methodology freeze, synthetic calibration, Quant Validator review, and an append-only historical-evidence advisory; implementation remains gated by the P1 methodology addendum.
- The P1 methodology addendum `docs/governance/2026-12-16/rvol-evaluator-v2-methodology.md` is approved (human, 2026-12-16); it specifies v2 schemas, block wild sign-flip randomization, HAC and moving-block dependence scales, per-stratum preflight/power, five-group monotonicity, pair-aware calendar-time inference, timestamp/gap/cohort rules, and retirement of the separate chunk-shuffle gate.
- P2 adds separate `v2` protocol/cohort/observation/extraction modules under `crates/quantrule-governance/src/improvement/model_characterization/v2/`: v2 protocol and cohort-manifest validation, all-five-group A extraction, event/control time-preserving pairs, strict non-monotonic/phase/cadence checks with 15m gap purging, and pair-unit non-overlap counting. V1 remains unchanged.
- P3 adds v2 dependence-aware inference primitives: calendar-grid influence series for reading/matched/C contrasts, Bartlett HAC variance and LCB, circular moving-block bootstrap LCB, block wild sign-flip randomization, fail-closed singleton strata, scale helpers, and deterministic synthetic tests. V1 remains unchanged.
- P4 adds v2 per-stratum preflight and design-correct power/MDE, five-group monotonicity, all-scale HAC/bootstrap/randomization sensitivity, all fixed non-overlap offsets, fail-closed cell verdicts, and the `improvement model-characterization-v2` CLI writing `characterization-v2.json`; v1 output remains unchanged.
- P5 adds deterministic synthetic calibration/coverage tests for the v2 null, HAC and moving-block inference and records the sequential Quant Validator reproduction in `docs/reports/2026-12-16/rvol-evaluator-v2-validation.md`; the full workspace gate and governance checks pass.
- P6 adds the append-only RVOL methodology advisory `docs/reports/2026-12-17/rvol-characterization-methodology-advisory.md`, links it from the evidence-advisory registry and programme record, documents the separate v2 evaluator in `docs/config/2026-12-17/rvol-evaluator-v2.md`, and marks the v1 tooling contract historical; no claim, baseline, or frozen artifact changed.
- The first expert diagnosis for `ASSESS-2026-12-14-01` is recorded in Markdown and PDF under `docs/assessments/2026-12-14/diagnosis/`; the manifest status is `answered` and the assessment indexes link both formats.
- The ten-premise exploratory model campaign `PROGRAM-2026-12-15-01` records one `model_dev` context candidate, `CELL-10` (`rvol_regime=1` on `signal.momentum_zero_cross`), retires the other nine cells, and records its validation preflight as underpowered (162 eligible entries < 200); no baseline is accepted and the strategy tier remains closed.
- The hundred-premise continuation `PROGRAM-2026-12-15-02` evaluates 90 more `model_dev` premises (100 cumulative) with Bonferroni correction over 100 cells (alpha 0.0005) and records three development magnitude candidates (`CELL-15` `rvol_fast`, `CELL-52` `bars_since_low`, `CELL-57` `signal.rvol_expansion`); `CELL-10` fails the cumulative control threshold, and no baseline is accepted.
- One-shot validation on `model_validation` 2021–2022 with three-cell Bonferroni correction (alpha 0.01667) passes `CELL-15` and `CELL-57` and retires `CELL-52`; the human accepts `MODEL-2026-12-15-01` as the model baseline and registers the `rvol` and `signal.rvol_expansion` magnitude claims, while the strategy and portfolio tiers remain without baselines or runs.
- The expert assessment dossier `ASSESS-2026-12-15-03` is archived in Markdown and PDF under `docs/assessments/2026-12-15/dossier/` with the hundred-premise and validation evidence; prior drafts `ASSESS-2026-12-15-01` and `ASSESS-2026-12-15-02` are superseded, and the new manifest status is `draft`, awaiting the expert diagnosis.
- The first post-baseline strategy hypothesis `STRATEGY-2026-12-15-01` (`signal.rvol_expansion` 1h follow, 2 ATR stop / 4 ATR target / 20 bars) is pre-registered and tested on 15 `strategy_dev` annual cells (BTCUSD, ETHUSD, EURUSD); development fails the pre-registered green criteria (pooled net -5.3549%, profit factor 0.8584, 4/15 cells positive), the hypothesis is retired, and no strategy baseline or validation access is created.
- The frozen expert assessment dossiers `ASSESS-2026-12-15-04` (all post-reset model evidence, validations, and accepted baseline `MODEL-2026-12-15-01`) and `ASSESS-2026-12-15-05` (first post-baseline strategy development `strategy:rvol-expansion-follow@2026-12-15`) are archived in Markdown and PDF under `docs/assessments/2026-12-15/dossier/`; both are `draft`, awaiting expert diagnosis, and supersede `ASSESS-2026-12-15-03`.
- The AI-assisted, human-designated authoritative diagnosis for `ASSESS-2026-12-15-04` is recorded in Markdown and PDF at `docs/assessments/2026-12-15/diagnosis/ASSESS-2026-12-15-04.*`; the manifest status is `answered`.
- The proposed model-change research charter `PROGRAM-2026-12-16-01` (`docs/governance/2026-12-16/model-rvol-characterization.md`) defines the RVOL magnitude characterization experiments (value groups, incremental information, four forward intervals, native-timeframe 15m/1h portability, 100,000 deterministic draws, dependence-aware inference, count-only feasibility and statistical power gates, correction, acceptance, and retirement) on a separately versioned candidate while preserving `model:price-core@2026-12-13` and `MODEL-2026-12-15-01`; it is **Approved as a research specification, Revision 2** (human, 2026-12-16, instruction `aproved proceed`), with prerequisite implementation plans pending and no runs or implementation authorized by the charter.
- Four implementation plans are approved under `docs/execution-plans/2026-12-16/` for typed strategy consumption of validated claims, immutable claim identities/history, RVOL inference/evidence tooling, and data lifecycle expansion with additional validation years.
- The validation registry migrates to `quantrule.validation/v3` with immutable claim identities, definition hashes, append-only history, metadata, and acceptance/trust-grade eligibility; 206 current claims are preserved and two superseded historical claims are reconstructed.
- A typed strategy schema `quantrule.strategy/v11` consumes only accepted A/B claims by stable `claim_id`, projects selected published measurements with units/timeframe/horizon/model identity/availability, and rejects non-direction claims as side selectors; `v1` remains byte-reproducible.
- The `model_confirmation` partition covers 2023-01-01..2023-12-31 with eight screened instruments (`EURUSD`, `XAUUSD`, `XAGUSD`, `ESANDP500`, `AAPLUSUSD`, `GOOGLUSUSD`, `NVDAUSUSD`, `TSLAUSUSD`), and the blanket 2023 exclusion is removed; data versions and legal/provider admission remain pending.
- The RVOL characterization tooling gains the frozen 26-cell protocol validator, exact segment outcomes, block/cluster contrast inference, 100,000-draw randomization/shuffle controls with the `1/100,001` p-resolution floor, block bootstrap, non-overlapping sensitivity, purge rules, matching, count-only preflight, the separate power/MDE gate, and `qr-governance improvement model-characterization` with prepared observations or published model-bundle extraction (A/B/C/D/E including native 15m E), C conditional pair contrasts, and deterministic evidence output.
- The eight approved `model_confirmation` instruments pass the frozen 2023 quality gate, have normalized data-service `data_version` digests recorded, and are uploaded into profile `model-confirmation-2026-12-16` under `datasets/<digest>`.
- The 26-cell RVOL characterization protocol is approved for candidate edition `model:price-core@2026-12-16` with 2018–2020 development-derived per-instrument cutpoints, matching tolerance, and C threshold; 26 claims `CLM-0209`..`CLM-0234` are registered pending evaluation.
- A pre-run development quality check found 2018–2020 instrument-year exclusions under the frozen gate, including no admissible development year for `GOOGLUSUSD`; the admissible-year amended protocol parameters and `GOOGLUSUSD` exclusion were approved and adopted.
- The RVOL characterization development run over 14 admissible 2018–2020 year-slice model bundles completed with no passing cell (12 failed, 14 underpowered); on human review the programme closed `no_edge`, the 12 failed claims were retired, the 14 underpowered claims remain pending/unvalidated, no `model_confirmation` validation access was opened, and no baseline changed.

### Changed

- The master plan now carries the authoritative human-approved `VR-01..VR-25` closure checklist instead of the prior reconstructed table, records `VR-07` as a human-approved `Accepted risk` with the implemented worker-fan-out scope and residual risk, and documents the review/tier/rollback limitation record; human review/acceptance of draft dossier `ASSESS-2026-12-18-01` is recorded while the manifest remains `draft`, and stale `In Progress` headers on two fully verified WP5 plans are corrected.
- WP6 verification closes the remaining evidence gates: every `quantrule.strategy/v12` run/stage selection requires accepted model baselines for single- and multi-model runs, legacy strategy plus `run.json.models` and missing/malformed strategy files fail closed, `TradingCalendar` metadata uses canonical `utc-24x7`/`utc-weekly:...` tokens, context state gates and missing-bounds/control claim verdicts fail closed, and claim-relationship evidence scopes validate documented partitions/conditions and symlink-contained `docs/` paths. Fresh-context subagent reviews, a fresh Composed project (queue, 17 Postgres targets, quorum, v4/v5 parity), and the local multi-host tier passed on image `sha256:8b90…`; report `docs/reports/2026-12-19/wp6-verification.md`.
- `PROGRAM-2026-12-17-01` WP5 final closure records the 37 remaining blocked/unresolved premises as human-approved retired outcomes without new evidence (21 pre-outcome, 12 claim-mismatch/overlap, 4 evaluator stop), publishes the final closure and formal `no_eligible_baseline/no_edge` strategy closure, records Phase 7 as no production migration/release with `price-core` frozen, and normalizes all 447 claim-relationship `evidence_dependence` entries to structured `scope=...;condition=...;evidence=...` references enforced by the model-contracts checker.
- `PROGRAM-2026-12-17-01` trend wave executed once on `model_dev` using closed `trend` + `volatility` evaluation bundles; all ten primary cells and four support target claims failed the frozen screen and are retired (`docs/reports/2026-12-18/model-premise-trend-wave.md`); no claim accepted, no baseline changed, no confirmation access.
- The RVOL characterization evaluator remediation is merged in PR #1702 (`9492e944`); `AUD-2026-12-16-01..09` are `Verified`, the v2 evaluator is separate, and the v1 evaluator remains historical for reproduction. The historical 26-cell evidence and accepted baseline are unchanged; no claim or protocol run was added.
- Assessment records now live under a UTC date folder matching the assessment ID: `docs/assessments/<YYYY-MM-DD>/dossier/` and `docs/assessments/<YYYY-MM-DD>/diagnosis/`. The checker and renderer enforce the dated layout, and the first assessment moved to `docs/assessments/2026-12-14/`.

### Fixed

- The simulation service now admits recorded model bundles for the current `model:price-core@2026-12-13` edition and registry `2026-12-17.2` while refusing legacy or foreign identities; the simulation workflow, run template, and README current-model contract link now match the current contract.
- `ClaimCompositeConfig::new_with_lookup` now returns `ClaimUnregistered` when the claim lookup changes between validation and direction classification, instead of panicking.
- In-memory runtime, data-service, and evidence-service test doubles now use explicit poison recovery or return typed errors instead of panicking with `.expect()` on poisoned locks or a missing required run, satisfying the library error contract.
- `price_impact_proxy` now returns null on a zero-volume bar instead of dividing by zero, and returns `0.0` on a zero-range bar with positive volume as the D3 contract requires; new-domain and new-session readings are included in the shared edge/finiteness assertions and a mixed zero-volume/zero-range regression test is pinned.
- Domain and cross-asset provenance now records `bar_start = timestamp - timeframe_secs`, `bar_end = timestamp`, and `available_at = timestamp` under the close timestamp convention (and `timestamp`, `timestamp + timeframe_secs`, `timestamp + timeframe_secs` under the open convention), matching `CanonicalMetadata::bar_bounds`; the canonical OHLCV contract and close-convention test were corrected.
- The confirmation partition governance now agrees with `data/partitions.json`: `model_confirmation` is the approved 2023-01-01..2023-12-31 eight-instrument partition, `model_validation` remains 2021-2022, and the stale blanket 2023 exclusion/status wording was removed from the living workflow, architecture, and configuration indexes.
- A real 15-model identity orchestration test now plans, partitions, folds, and checks scale invariance for all 15 executable domain models without relying on synthetic jobs.
- Living documentation counts and statuses were reconciled (447 validation records, 15 executable model contracts, approved D6 allocation, canonical construct formulas), and the human-approved v2.2.0 release decision records the release-tag authorization while preserving frozen `price-core` and no production migration.
- Typed-claim validation now rejects state-filter keys on unsupported claim types, rejects malformed `state_all` bounds, and requires a present randomization control for event risk/campaign verdicts; WP5 review remediation reclassified 12 semantic-mismatch/overlap premises and 4 evaluator-stop cells as blocked/unresolved with immutable retired claim histories preserved.
- Wave-two oscillator warm-up now seeds the shared EMA after leading nulls, so `stochastic_d`, `tsi`, and `force_index` (and their registered events) publish causal values; scoped `session` artifacts publish the registered `signal.opening_range_extension` event. The `price-core` compatibility gate is shared by the model-service and spec adapter paths; golden fixtures and verification matrices were refreshed deliberately, and `model:price-core@2026-12-13` bytes remain unchanged.
- The typed-claim evaluator now separates MFE/MAE and drawdown/tail-loss definitions, fails closed on missing timestamps and malformed or gapped series, rejects unknown metrics, uses cluster-robust contrast confidence bounds, enforces the risk calibration contract with deterministic cluster-bootstrap inference and stability, and normalizes instrument identity for replication.
- Model-prediction evaluation counts distinct instruments, reports year and regime folds separately, and validates timestamp/bar continuity; model-spec voting groups correlated events by `(event_type, subtype)` family with deterministic conflict cancellation.

## [2.1.1] - 2026-12-14

### Security

- Update the transitive `ecdsa` dependency from `0.17.0` to `0.17.1`, closing `RUSTSEC-2026-0675` (P-521 prehash nonce reuse) and clearing the release CVE gate without an allowlist exception.
- `v2.1.0` is withdrawn because its release workflow failed the CVE gate; `v2.1.1` supersedes it and carries the same Expert Assessment Workflow and first dossier.

### Changed

- The workspace, web package, and client contract advance to version `2.1.1`; the model-service regression oracle hash moves only because the package version string is part of the object key and payload.

## [2.1.0] - 2026-12-14

### Added

- The Expert Assessment workflow packages a frozen, self-contained dossier for an external expert and records the diagnosis in Markdown and PDF. Dossiers and diagnoses live under `docs/assessments/dossier/` and `docs/assessments/diagnosis/`; the manifest, snapshot commit, hashes, evidence checks, and exclusions are recorded. The workflow is implemented in `docs/workflows/expert-assessment.md`.
- `qr-governance assessment build|render` builds the merged Markdown/PDF dossier from the recorded snapshot and renders a diagnosis Markdown to PDF. `qr-governance check --checker assessments` validates the record layout, manifest, full-file labels, evidence part, and diagnosis pairing.
- The first archived assessment is `ASSESS-2026-12-14-01` (`docs/assessments/dossier/`), the QuantRule expert briefing and system dossier from snapshot `241fc16dd1da290f946c470c0a8b5d9e52cf61a5`; the diagnosis directory is ready for the expert response.
- The typed model claim contract defines `direction`, `magnitude`, `risk`, `context`, `structure`, and `diagnostic` claims; direction is one claim type, not the model definition. Validation claims carry `claim_type`, a metric, and the target that fits the type; unclassified claims use the `legacy` migration state (`docs/model/2026-12-14/typed-claims.md`, ADR-2026-12-14).
- `qr-governance improvement model-claim` evaluates a registered direction, magnitude, risk, or context claim against its own target; the existing `model-prediction` command remains the directional barrier path.
- The `atr_term` registry publishes the `extended_atr_ratio` artifact column alias alongside `atr_ratio`.
- `docs/reports/2026-12-14/typed-claim-pilot.md` records the 15-claim `model_dev` pilot: no direction, risk, or context pass; two exploratory magnitude observations; no baseline or edge claim.
- `docs/architecture/decision-layers.md` records the model/strategy/execution/portfolio/analytics output boundary, the model-information and EV definitions, the Phase 0 diagnosis, and the bounded autonomous campaign.
- The Improvement Workflow, Model Research, Strategy Research, Portfolio Research, Research Mandate, and charter template record the Phase 0 diagnosis, the model-amplification premises, net EV, and the no-model-rescue rule.
- `docs/governance/2026-12-14/model-amplification.md` is a proposed model-tier charter with the candidate families; it is not approved and authorizes no run.
- `docs/reports/2026-12-14/model-information-diagnosis.md` records the Phase 0 diagnosis: the `model_dev` coverage gate fails on BTCUSD and ESANDP500, the available-data event-family lift is flat, and the route is Data Lifecycle before model amplification.
- `DATA-2026-12-14-BTCUSDT-MODEL-DEV-01` admits the dense Binance BTCUSDT series to `model_dev` and `model_validation` and removes BTCUSD, XAUUSD, and ESANDP500 from the model-tier partitions pending coverage fixes. The quality record is `docs/reports/2026-12-14/model-dev-data-validation.md`.
- `docs/reports/2026-12-14/model-information-diagnosis-v2.md` repeats Phase 0 on the admissible BTCUSDT/EURUSD series; no event family passes, the volume-profile state is persistent rather than event-timed, and the route is Model Change/amplification.
- `docs/reports/2026-12-14/model-amplification-campaign.md` records the approved three-cell campaign: `CELL-03` (POC cross in `context_code=1`) passed the exploratory screen with +6.26% lift, +2.36% LCB, controls 0.0010/0.0130, and a -4.32% back-lag. `CELL-01` failed and `CELL-02` was a persistent value-area state.
- `docs/reports/2026-12-14/cell-03-validation.md` records the one-shot `model_validation` failure: +1.89% lift, -1.49% LCB, random p 0.1658, shuffle p 0.1229. `CELL-03` is retired and no baseline is accepted.
- The metric dictionary distinguishes EV from expectancy, and the improvement manual states the product-versus-agent loop boundary.
- Model, strategy, execution, portfolio, and policy identities use `kind:line@UTC-date`; the parser rejects the retired `M1.x`/`SRxx`/`E1.0`/`P1.0` forms. The contract is `docs/architecture/identity-and-naming.md` and the decision is ADR-2026-12-12.
- The `price-core` model adds the momentum, volatility-asymmetry, and downside-risk measurement families: three indicators, eight events, fixed parameters, and their registry claims.
- `model_version` now carries the model identity; `object_version` carries the package version. Provenance v2 and model-result v5 record both.
- `docs/design.md` records the cross-interface design contract, and `AGENTS.md` section 15 requires it for user-facing CLI and GUI work.
- The client contract names each command's effect (`read`, `create`, `modify`, or `delete`) and GUI preview surface (`none`, `form`, or `confirmation`), and shell help exposes the effect in text and JSON.
- Mutating browser forms and confirmations show the equivalent `quantrule` command, generated from the contract.
- `check --checker design-conformance` validates the effect and preview fields, panel guide, browser component, example, docs, and preview surface.
- `contracts/design-tokens.json` records the shared semantic token roles, and the `design-tokens` checker enforces both renderers.
- `overview` prints the compact group strip; other commands keep the breadcrumb.
- The model report publishes an extended event count and by-source block; the v4 core counts stay unchanged.
- The London opening-range breakout (`signal.opening_range_breakout`, 133) and fade (`signal.opening_range_fade`, 134) are promoted from spec-only diagnostics to coupled `signal` events. The coupled model publishes them in `all_events`; the other session events stay spec-only. The model edition is `model:price-core@2026-12-13` and the registry is `2026-12-13.1`.
- The price-core events 151–158 carry row golden, causality, and determinism evidence in the verification manifest and matrix.
- The price-core reading families have deterministic property tests, an all-family event golden fixture, and edge coverage for all seven new columns.
- `check --checker doc-length` covers current `docs/config`, `docs/model`, `docs/workflows`, and `docs/design.md`, and honours a document's update date rather than only its folder.
- `check --checker current-release` reads `CHANGELOG.md` and verifies the release description on the README and architecture status surfaces.
- `check --checker browser-routes` compares every direct browser route literal with the client contract.
- `check --checker labels` also verifies the generated browser label table.
- A strategy pack carries a validated `strategy:<line>@<YYYY-MM-DD>` identity, and the registry refuses to freeze a strategy pack without it.
- Every scalar model reading publishes an unavailable reason beside a null value.
- The stage gate uses a non-blocking advisory lock with backoff, and research reconciliation records durable per-row marks instead of sweeping the whole history.
- Simulation window, oracle, and check inputs are bounded by documented maxima.

### Changed

- The workspace, web package, and client contract advance to version `2.1.0`; the model-service regression oracle hash moves only because the package version string is part of the object key and payload.
- A new Expert Assessment record kind, workflow, templates, docs layout, and record map are added; both dossier and diagnosis are stored in Markdown and PDF. `AGENTS.md` sections 5 and 11 and the documentation index record the new kind and route.
- The validation checker is claim-type-aware: a signal-role event is no longer forced into a directional barrier claim, and a `participation`, `volatility`, or `structure` claim can be evaluated against its own target. Context and diagnostic events are no longer forced to `none`/`not_applicable` when they carry a typed claim.
- The validation manifest is `quantrule.validation/v2`; the existing 206 claims migrate with a `legacy` bridge that cannot become a model baseline.
- The model research and model change workflows record the typed claim, target, horizon, and calibration before a run.
- The claim-aware evaluator accepts floating-point state-gate bounds, reports context `state_increment` as the effect, and uses 20-bar block clusters for dense magnitude/risk claims. The `rvol` pilot claim points at the published high code `1`.
- The absolute "no automatic selection loop, no try-until-pass" rule is replaced by an approved, bounded autonomous campaign: agents may generate, run, rank, and propose exploratory cells, but promotion to validation and baseline acceptance remain human-only.
- The model-amplification charter was approved and closed `no_edge`: three exploratory cells ran, `CELL-03` passed the development screen but failed its one-shot validation, and the cell is retired. `CELL-01` and `CELL-02` are retired; no baseline is accepted.
- The current model is `model:price-core@2026-12-13` with registry `2026-12-13.1`; `drawdown_atr` is filed under the `risk` taxonomy.
- The model bundle schema is `quantrule.model-bundle/v2`; its `model_version` is the model identity and the object-key segment remains the registry version.
- A strategy entry requires at least one `signal` event; `context` events filter an entry and cannot be the sole entry or choose a side.
- The momentum zero-cross contract requires both signs non-zero; a transition to or from exactly zero is not a cross.
- The analysis publishes unavailable cost and information-ratio fields instead of zero when the input cannot support them.
- The browser replaces the grouped left rail with horizontal group and screen tabs; badges, breadcrumbs, keyboard navigation, and the command palette are preserved.
- The design contract records the approved deviations and the per-feature conformance unit.
- The backtest worker, the stage contract tests, the shell default route fixture, and the shared run chart and analysis parsers are split into smaller modules. No behavior change.
- The registry is `2026-12-12.2`. Cross-asset and session event families are spec-only diagnostics (`scope: spec`), so a coupled strategy cannot name them; four duplicate level-break events are retired.
- Analysis statistics use the published `return_fraction` basis, the bootstrap is unavailable below two samples, Monte Carlo paths compound, and outlier removal uses the largest absolute return.
- Registration is closed unless `QR_REGISTRATION=open` is set.
- A run config validates every strategy context and condition timeframe against `model_timeframes` at load.

### Removed

- The pre-`price-core` model contracts, model and strategy research families, old run records, and their config trees were purged from the current tree on 2026-12-12. They remain in Git history.
- Event codes 76 (`level.keltner_break`), 78 (`level.donchian_break`), 79 (`level.structure_break`), and 143 (`level.opening_range_break`) are retired; the classified signal/structure event is the single publication of each occurrence.

### Fixed

- The server image build context copies `docs/registry/claim-relationships.json` so a clean image build succeeds; the change-scope gate classifies all compiled registry JSON inputs as full-gate; the Postgres research ledger's `baselines()` query selects `model_version`; and the local multi-host harness probes services with `qr-gateway --healthcheck` and uses token mode instead of nonexistent `curl`/open off-loopback binding.
- The model-service config staging directory uses the shared private-directory helper, creates files with owner-only mode, refuses a pre-created path, and rejects a bundle file name that escapes the staging directory.
- The qualification reader accepts the current model-result v5 and legacy v4 schemas; the strategy source record and the engine-artifacts contract use model provenance v2.
- The current-baseline query ignores pre-reset seeded rows; the historical baselines and invalidation tombstones remain readable through the list commands, and migration 0035 records the reset tombstone `RESET-2026-12-12`.
- The validation gate rejects an event construct citation whose test does not name the event code; the event claims cite their per-row contracts and the event verification matrix is regenerated.
- `help` accepts every command-word sequence and its JSON view is the declared `CommandHelp` array; history and archive/erase JSON use `HistoryRow` and `HistoryActionResult`.
- The client contract declares the auth-verify and config-upload fields and the `auth whoami`/`simulation chart` reads; browser defaults, enum values, metric labels, and family usage come from the generated contract, and the parity checks cover quoted routes, methods, and every contract command.
- Current status documents name the registry counts (52 indicators, 154 active events, 206 claims, 114 parameters, 25 signal subtypes); the indicator matrix counts active events; release, product, chapter, command, and tag claims agree.
- Simulation create/status documentation matches the API; the workflow index, record map, and AGENTS list use one status vocabulary and list every Current workflow; the doc-length wording says "at most".
- Model rustdoc distinguishes the core `events()` batch from `all_events()` and names the configured structure scale.
- `signal.momentum_slope_flip` publishes the contract reference `0.0` instead of the previous slope; the family and extended event fixtures and the coupled golden digests are updated.
- Extended-model zero-volume, zero-ATR, zero-gap, and flat-family reason handling now follows the measured-zero contract.
- A v2 model spec refuses empty or duplicate condition IDs with a stable error, matching v1.
- Report provenance no longer uses `model_version` for the package version; the ambiguity between the model identity and the object version is removed.
- The post-merge verification fixes the plan/report links and removes the retired SR qualification fixtures.
- The browser label test no longer hard-codes registry counts; the full gate runs the Bun check, unit suite, and build.
- The Monte Carlo metric dictionary and the strategy-input module doc match the implementation.
- The model service writes the model identity into the model bundle and model object; a v1 bundle is rejected.
- The purge history names the actual commit and counts, and the current docs no longer cite legacy identities or purged evidence paths.
- Momentum availability states the slope's later first bar, and the reading module docs point to the real detector modules.
- `QUANTRULE_PROFILE` now selects the session profile between `--profile` and the stored default; an invalid value is a usage error instead of a silent fallback.
- The shell resolves its state directory from `QUANTRULE_HOME`, `HOME`, `USERPROFILE`, or `HOMEDRIVE` + `HOMEPATH`, so a PowerShell session without `HOME` can store a profile and session.
- Shell completion lists `--color` and `--plain` in every script and completes the nested `stage run` and `simulation check` leaves.
- `run analysis` prints the contract headline list, and its next-action hint uses the full run id and `help run charts`; the generic footer no longer duplicates a command's own footer.
- The shell enforces the contract bounds on `--context-bars` and `--horizon-bars`, and `simulation chart --stdout --json` is refused before any request.
- `run charts` extracts into a staging folder and renames it into place only after the index is written, so a failed export leaves no partial folder.
- Artifact downloads retry the documented transport and transient statuses (`408`, `429`, `502`, `503`, `504`).
- The browser profile id validator rejects a leading or trailing hyphen, and a selected profile is stored only after the profile list confirms it.
- The browser reads the chart manifest and per-chart SVG routes named by the client contract and renders a per-chart error state instead of a stuck loading notice.
- Browser table sorting uses a locale-independent comparison, and the browser glossary terms come from the contract.
- The HTTP API reference lists the analysis and chart routes and names the control-plane time exception; the `model_version` rustdoc uses the identity contract's meaning.
- The README, architecture index, and changelog name `v2.0.7` with the CLI and checklist release description.
- Model event publication no longer emits a second event for one band, channel, pivot, or opening-range occurrence; ATR-free events publish without ATR history; the MACD slope, drawdown, direction-change, panel leader, co-movement, absorption-level, and configured-threshold drifts are corrected.
- The evidence stage gate cannot exhaust the shared Postgres pool, login CSRF is rejected, verification is rate-limited, sign-in mail is delivered off the request path, the file mailer never overwrites after restart, and the email log has a retention cutoff.
- A concurrent duplicate research create releases its orphan reference; baseline heads are unique per profile and tier; dead-lettered run and stage intents are re-armed; reconciliation work is bounded per pass.
- Data ingestion caps line length, fields, rows, and skipped detail; coverage counts a mid-series partial bucket; H4 is refused for non-24x7 session configs; catalog erase actions, object healing, staging names, v5 fallback validity, partition instruments, retention retries, and memory timestamps are corrected.
- The doc-length, current-release, browser-route, and label checkers cover the current surfaces, and the stale release claims are corrected.
- The analysis metric dictionary, alpha, return-to-volatility, regime, and outlier formulas match the published definitions.

## [2.0.7] - 2026-12-11

### Added

- Every human command family now prints the shared rich header (`QUANTRULE / family / command`, `PROFILE <id>`) and footer (`NEXT`, `HELP`); `--json` and raw SVG output stay exact.
- `run report` prints a deterministic monthly-return sparkline.
- Each analysis metric row has a one-click definition card with the formula, direction, source, and availability.
- KPI tiles are keyboard-focusable and expose their definition through an accessible label.
- The colour legend traps focus, closes on Escape, and restores focus to the opener.

### Fixed

- Trade-return percentiles are unavailable with `insufficient_observations` when fewer than two closed trades are published.

### Changed

- The version is 2.0.7 across Cargo, the web package, and the client contract.

## [2.0.6] - 2026-12-11

### Fixed

- The rail group badges show running backtests, pending research decisions, and an unhealthy or unreachable gateway instead of profile record counts.
- The analysis section filter defaults to Summary, exposes every section, and the shell accepts `--section summary`.
- The standalone benchmark chart compares strategy equity with buy-and-hold, normalized to the first equity point.
- The accordion group state persists across reloads; breadcrumbs include the short record id and active tab; `?` opens the active record-tab guide.
- The analysis and chart headers print `PROFILE <id>`; chart cards show the reading guide and source; the chart index and ZIP README list the generated chart titles and definitions.

### Added

- Cross-client navigation, analysis contract round-trip, gateway analysis/chart proxy, worked-formula, and one-trade/no-loss edge tests.
- The full-size release benchmark result (10,000 trades, 5,000 equity points, 5,000 candles) is recorded in the performance evidence.

### Changed

- The version is 2.0.6 across Cargo, the web package, and the client contract.

## [2.0.5] - 2026-12-11

### Added

- The client-surface contract publishes 131 metric ids, 18 panel guides, 15 charts, 7 semantic colours, and the full layout rules; the eight previously undocumented metrics, the three requested unavailable or not-applicable rows, and the three trade-return percentiles are included.
- Every command contract carries related commands, an example, a documentation link, its browser control, and its stable error codes; every panel guide carries its empty state, error state, related commands, and test ids; every chart names how to read it, its source, its unavailable reason, and its colour role; every colour names its use, what it must not mean, and its contrast rule.
- The shell analysis view prints the rich breadcrumb, headline sparkline, per-section rows, next action, and help pointer; `help groups` renders the generated navigation; `help metrics|charts|colors` prints the new fields and generated counts; `auth whoami`, `account show`, and `profile list` print structured identity, preference, and profile tables.
- The browser rail shows gateway state, navigation badges, a user account menu, and an accessible semantic-colour legend; the dashboard adds the canonical equity chart with peak and benchmark, a risk and statistics summary, and KPI definition hints; the analysis tab adds monthly, yearly, and regime tables and per-row definitions.
- The equity SVG now draws published equity, its running peak, and the benchmark normalized to the first equity point.
- Dedicated tests cover the 131-metric analysis read model, the unknown-chart `404 chart.not_found`, byte-identical analysis JSON and chart ZIPs, the safe shell chart folder and index, the shared analysis fixture across both clients, performance budgets, the help-surface scanner mutations, and the visual rules.

### Changed

- The help-surface checker scans `add`, `unavailable`, and `not_applicable` emission paths and the tuple-shaped dynamic ids, so a missing metric, section false positive, or removed field fails the gate.
- The analysis read model always publishes all 131 metric ids; a regime not observed in the run is unavailable with `regime_not_observed` instead of being omitted.
- The CLI skeleton is a solid pulse instead of a gradient, focus offset is zero, table headers are inverted, row headers and headers are sticky, and status badges carry a word, a glyph, and a tone.
- The version is 2.0.5 across Cargo, the web package, and the client contract.

## [2.0.4] - 2026-12-11

### Security

- Record the Debian trixie `perl-base 5.40.1-6+deb13u1` residual risk for `CVE-2026-148636` in the release allowlist, with owner `release`, ticket #1616, and expiry `2027-02-28`.

### Fixed

- The release workflow now has no CVE violation after the lettre and libc closure; v2.0.3 remains a source tag with no published image.

## [2.0.3] - 2026-12-11

### Security

- Update `lettre` to `0.11.26`, closing `RUSTSEC-2026-0665` through `RUSTSEC-2026-0669` (SMTP command injection, path traversal, line-ending denial of service, MIME and header injection).
- Record the Debian trixie `libc6`/`libc-bin 2.41-12+deb13u6` residual risk for `CVE-2026-146837` and `CVE-2026-146838` in the release allowlist, with owner `release`, ticket #1614, and expiry `2027-02-28`.

### Fixed

- The release workflow can now produce the v2.0.3 image, SBOM, and CVE report; v2.0.2 remains a source tag with no published image because its workflow failed at the CVE gate.

## [2.0.2] - 2026-12-11

### Added

- The panel, metric, chart, colour, layout, and navigation tables are generated from `contracts/client-surface.json`; the shell `help panels|metrics|charts|colors|layout` topics and the browser Help tabs read the same tables.
- A `help-surface` governance checker fails when an emitted metric or rendered chart has no dictionary entry, when a navigation screen has no panel entry, or when the shell/browser stop reading the generated surface.
- The canonical run-chart SVG and ZIP carry an explicit `run.chart.svg_export` presentation-only entry.
- The browser Help surface is tabbed (Commands, Panels, Metrics, Charts, Colours, Glossary, Workflows, CLI layout, Shortcuts), and every panel header has a Guide button.
- The Profile hub is split into Identity, Research profiles, Sessions, and Notifications; `#/account` and `#/profiles` redirect to `#/profile`.
- The Dashboard shows trade-P&L and trade-return distributions and the benchmark chart from the canonical export.
- Dedicated Rust route tests cover `/runs/{id}/analysis`, the chart manifest, every SVG, the ZIP entries, and profile isolation; dedicated browser tests cover the Analysis and Charts tabs and both downloads.
- The command palette searches panels and metrics, not only commands.
- A deterministic release benchmark covers 10,000 trades, 5,000 equity points, and 5,000 candles.

### Changed

- `--plain` now forces ASCII by mapping the shell glyphs and typographic punctuation at the output boundary; `--json` remains unchanged.
- The browser navigation is generated from the contract; the retired Account and Profiles screens are tabs inside Profile.
- The version is 2.0.2 across Cargo, the web package, and the client contract.

## [2.0.1] - 2026-12-11

### Added

- A Paper/Ink theme toggle, a per-panel Guide drawer with `?`, and a searchable panel/metric/chart/colour guide in Help.
- A dedicated Profile hub with Account/session and Research-profile tabs, plus a rich `auth whoami` user card.
- A monthly-return heatmap on the Dashboard and the fifteenth canonical chart, Monte Carlo final return.
- Weekly return mean/dispersion and the published drawdown-duration-bars metric.
- `run analysis --section`, `help --json`, deterministic error remedies, and manual chapters 20–22.

### Changed

- The shell analysis view filters by section while `--json` returns the complete response.
- The version is 2.0.1 across Cargo, the web package, and the client contract.

## [2.0.0] - 2026-12-11

### Added

- The browser and shell now expose one research workstation: a global rail, accordion navigation, breadcrumbs, record tabs, a profile hub, and in-app panel, metric, chart, colour, and layout guides.
- `run analysis <run_id>` and `GET /runs/{id}/analysis` publish a derived evaluation over the immutable run artifacts: trade, return, risk, risk-adjusted, benchmark, cost, statistical, exposure, regime, and robustness rows, each with a source, status, and stable unavailable reason.
- `run charts <run_id> <directory>` and `GET /runs/{id}/charts`, `/charts/{chart}.svg`, and `/charts.zip` export deterministic paper SVGs, a manifest, a README, and a standalone gallery.
- The browser Dashboard and the run Analysis and Charts tabs expose the portfolio KPIs, the published report, the chart gallery, and the robustness checklist without recomputing a value.
- `help panels`, `help metrics`, `help charts`, `help colors`, `help layout`, and `help user` print the same reference topics the browser Help screen renders.

### Changed

- The CLI has a shared structured layout with breadcrumbs, fixed-width sections, semantic colour behind `--color`, `--plain`, and deterministic next actions; `--json` remains byte-identical to the gateway response.
- The visual system is a neutral brutalist palette: black, white, and grey structure with green, red, yellow, blue, orange, and purple used only as documented semantic roles.
- The workspace, web client, and client contract are version 2.0.0, and the contract surface is 101 commands.

### Security

- RabbitMQ TLS now trusts only the configured private CA; the runtime disables the platform-verifier feature and loads the CA bundle into an otherwise empty rustls root store.
- Text-format logs apply the same URL-userinfo, bearer, and `password=` redaction as JSON logs.
- Dataset uploads and run workspaces create a private `0700` directory with `O_EXCL` before writing, so a pre-created symlink cannot redirect a staged file.
- The Docker build context excludes `secrets/` and `pki/`, and the build-context checker now fails when a private tree is not ignored.
- Sign-in requests are checked and recorded in one transaction or lock, so a concurrent burst cannot pass the same limit; expired requests, tokens, sessions, and never-verified accounts are swept hourly.
- Dataset ingest reads the spooled CSV one line at a time and serializes canonical parse work, so a large upload is not held as source text, candle vector, and canonical text at once.
- Evidence, stage, model, and artifact staging uses a `0700` directory and `0600` `O_EXCL` files; the config scanner refuses symlinks and paths outside its root.
- Strategy conditions and diagnostics are filtered by the exact registered event identity, and a condition naming an event absent from the model feed is refused before the fold.

### Changed

- `simulation review <sim_id>` is a new command: the simulation service pairs the human and oracle marks and publishes the quality matrix, and the shell and browser render that document instead of recomputing it.
- `signal.pattern_engulfing` requires the prior candle to be opposite and the current body to contain the prior body strictly; `level.gap_test` requires a nonzero gap; `level.vwap_test` is documented as a close-distance test.
- A stop-entry bracket starts on the next bar after the intrabar trigger, so a low from earlier in the trigger bar cannot become a pre-entry stop fill.
- `qr-governance improvement run-current` is retired; improvement runs use the v3 `research create` and `research submit` path, and `data/improvement/` is historical.
- The release binaries build for `x86_64-unknown-linux-gnu`, assert the X86-64 machine, and the release workflow re-asserts every binary before packaging.
- The tools index describes release signing as historical; the supported release path is unsigned under ADR-PC-001.
- The `queue.unavailable` error now means no queue is configured: `run submit` no longer declares it because a queue-less run returns `202` on its outbox intent, while a queue-less stage submission commits its row and intent before returning `503`.

### Fixed

- `qr-governance worktree check` reports local Docker/Podman containers whose Compose project or bind mount references the worktree and refuses archive or removal until the stack is stopped; `make up`, `make accounts`, and `make remote` refuse a linked worktree unless `ALLOW_WORKTREE_STACK=1`, so a disposable checkout cannot leave a stack that fails after removal.
- The queue adapter selects the ring rustls provider for its TLS transport, so a fresh image no longer panics when both ring and aws-lc are compiled; the S3 adapter keeps its explicit aws-lc provider.
- The staged model reader derives the four state CSV columns from the model's `states_at`, the benchmark uses a fixed notional, and panel provenance uses the SHA-256 source identity.
- The canonical digest documents the legacy `results.json` when present and states that the current `model/result.json` is excluded by design.
- The v1.9.4 release note carries a dated addendum, the release index lists every tag, `Full-Run` is in the workflow inventory and help, `research validate` is listed, and the record map includes simulation, verification, and programme records.
- `docs/manual/08-operations.md` is within the 330-line reference cap and the doc-length checker now scans the manual.
- The current-release checker now covers `AGENTS.md`, nested config contracts, tutorials, and workflows; the release-table check is live again; and CI forces the full gate when the classifier, a checker source, the CI workflow, or the gate script changes.
- Strategy conditions can name the stable `event_code`; the compiled strategy registry expands the registry's `sources` aliases, so EMA and confirmed-pivot level events are readable and a same-triple condition is rejected unless its code disambiguates it.
- Analytics reading parses an empty model-bundle volume as absent and keeps a measured zero distinct, so a run over candles without volume can be evaluated.
- Evidence verifies run artifacts with the streaming object-store hasher and serves a download from a verified temporary file, so run finalisation and `run fetch`/`stage fetch` do not buffer a multi-gigabyte artifact. The strategy and portfolio stage executors stream each upstream bundle to a private staging directory.
- A queue-less run submission commits the run row and its outbox intent and returns `202`, matching the documented degraded path; the publisher drains the intent when a queue is configured.
- Browser bundle downloads encode the artifact's nested path in the saved filename, so `execution/provenance.json` and `portfolio/provenance.json` are distinct; the bundle manifest records the saved name.
- The printable run report uses the run's recorded provenance image digest, not the live gateway health.
- Shell `signal list` sends the contract default limit of 50, matching the browser.
- The Backtests watch survives its timeout: Refresh reads once and a single Resume restarts polling; a failed report read is retried on Refresh; Run again uses the detail's config id instead of scanning the recent list; Operations verification drops a late response from the previous profile; and completion no longer advertises `--help`.
- The Backtests list no longer renders a client-clock timestamp, so the same fixture produces the same DOM.
- Backup and restore now fail with a nonzero exit when a service cannot restart, and a forced restore clears and verifies the object bucket before dropping tables, so an undeletable object is reported instead of hidden.
- The model stage now owns its private staging directory with a guard, so an executor failure, a cancellation, or a lost lease removes the multi-gigabyte bundle instead of leaving it in the temp directory; the model and backtest services also sweep stale staging directories at startup.
- The v1.9.7 release note has a dated evidence addendum that distinguishes the v1.9.6 rerun from the v1.9.7 full-run report.

## [1.9.7] - 2026-12-09

### Changed

- The full-run workflow names the simulation label window (2018-2019) and check window (2020-2022), records the capacity-gated full-year coupled cell, and documents the multi-host and HA preflight limits instead of treating an unexecuted row as a pass.

### Fixed

- The backtest worker streams each model artifact to the run workspace instead of loading the whole file into memory, so a full-year model return no longer spikes the worker. The full-year coupled fold remains capacity-gated on a 5.6 GiB host.

## [1.9.6] - 2026-12-09

### Added

- The full-run workflow (`docs/workflows/full-run.md`) defines the ordered phases, evidence locations, expected values, verification checklist, and stop conditions for verifying every current surface on one release.

### Changed

- The HA, deploy, release, stateful, observability, queue, archive, soak, backup, accounts, and Patroni image tools use `--preview` instead of the ambiguous `--plan`; `make release-preview` and `make observability-preview` replace the old target names. Development Execution Plan documents and the product `history --dry-run` contract are unchanged.

## [1.9.5] - 2026-12-08

### Fixed

- Refreshed the `libc6` and `libc-bin` allowlist entries for Debian `2.41-12+deb13u6`, recovering the GHCR release of the v1.9.4 manual-records and Mailpit patch.

## [1.9.4] - 2026-12-08

### Added

- The accounts development overlay keeps Mailpit's SQLite database in a named `mailpit` volume, so the inbox survives `make accounts-down`; `make accounts-reset` deletes it.
- The simulation run publishes a continuous candle series with a 500-bar marking window, a configurable context margin, and per-candle OHLCV, EMAs, panel value, absolute bar, time, window bar, context, and markable flags; `simulation series --json` and the browser candle table expose the same numbers.
- `simulation chart` and the browser chart download produce the canonical numbered SVG from the server, with `data-bar`, `data-absolute-bar`, `data-time`, and `data-context` on every candle; `--stdout` prints the SVG text.
- `simulation meta` and the browser meta panel expose the indicator-at-marks evaluation: labelled rows with their forward path, context cells, the candidate cell, the check, and the unmatched count over the continuous bundle.
- The run detail, windows, and series publish the bundle timeframe, and the bundle picker labels the available simulation timeframes.
- The run report and the research decision can email the published report and its attachments to the signed-in account with `run email <run_id>` and the report-email action; a repeated request sends once and the account is capped at 10 report emails per hour.
- The simulation run exposes the exit lab: `simulation exit-lab <sim_id>` in the shell and the exit-lab panel in the run detail compare five fixed exit rules over the human entry marks and the run's recorded check event, with the label and check tables, the windows, the horizon, and the cost proxy.
- The browser client has a design-token layer with a light and a dark theme, one set of display and interaction primitives, and a type-aware formatter, so a published count prints as a count, a ratio as a ratio, and a timestamp as UTC text.
- The overview carries the canonical digest and the published return, drawdown, trade count, and profit factor of each recent result, shows a next-action card and a published-equity sparkline, and links every row to its record.
- A record is addressable: opening a run, stage, simulation, research run, pack, signal, dataset, or config writes the URL, a deep link opens it, Back and Forward move between records, and the run-detail and workbench tabs are addressable.
- The programme read model publishes `links.iterations_used`, so the browser budget shows the real iteration count instead of inferring it from the capped run list.
- The composed tier runs the ignored RabbitMQ quorum/DLQ integration test against a disposable broker; a broken publish, ack, delivery-limit, or dead-letter path fails the tier.

### Changed

- The user manual now has a simulation chapter and a records chapter, and the glossary separates result, evidence, governed evidence, report, email, artifact, lab, run workspace, deployment lab, and simulation. Runtime distribution is documented: the same seven-service image runs single-host or multi-host; placement is configuration, not code.
- The dev and test Cargo profiles keep line tables for development binaries and drop debug info for test binaries, so a full gate no longer accumulates a tens-of-gigabyte `target/gate` cache. Runtime behavior is unchanged.
- The living docs record multi-user accounts as current: accounts mode supports browser and CLI clients on another machine over HTTPS; open and token mode remain same-host or lab/reference. ADR-2026-12-07-01 amends ADR-PC-001. No code or model behavior changed.
- The simulation window default moves from 400 to 500 bars, and the series view can display fewer marking candles with read-only context on each side; the indicators remain the published continuous values and never restart at a window edge.
- The backtest list shows published metrics per run, sends the limit it shows, reports bulk progress and per-item failure, and labels candidate and baseline with a winner per metric.
- The run detail has a compact header with the digest, copy, permalink, and two-run verify, an artifact table with one verified download and a manifest, and pack links in the lineage.
- The diagnostic stages render labelled events, readable strategy evidence and one-bar explanations, typed portfolio tables, and a published-equity chart, and every destructive action confirms.
- Datasets and inspect use dataset and timeframe pickers, show coverage and quality inline, page and filter events, and print bar times as dates.
- Configs search, filter, page, render their sections as fields, diff two configs, and show the dataset and partition a submit will use.
- The design system replaces the record dump: a run record is a definition list with real tables for stages and artifacts instead of numbered key/value rows.
- Split the evidence stage conformance suite, the gateway account tests, and the evidence stage route tests into family modules, and the evidence runs route into submission, lifecycle, validation, model, and artifact-download modules. No route, command, response, test, or fixture changed.
- The control-plane queue topology moves to generation 2 (`QR_QUEUE_GENERATION=2`); drain and retire the generation-1 queues before upgrading. The notification queue has its own six-delivery limit and no dead-letter target, and result emails fan out to each submitting profile's owner with a five-attempt cap and a reclaimable claim lease.
- Config bundles are keyed by their full SHA-256 instead of the 48-bit display id, an insert is immutable, and the worker re-hashes the bytes before use.
- A model spec v2 rejects `readings.extended` and the registry's fixed tolerances; the extended readings are the contract defaults and the resolved values are recorded in provenance.
- A shell GET that exhausts its retries keeps the gateway's stable error code, so a `503 service.unavailable` still prints as that code.
- The browser keeps the programme over-cap state instead of clamping it, sorts datasets and packs by the contract key, clears local Research, Packs, and Operations state on a profile switch, and requires the typed id before erasing an improvement run.

### Removed

- Removed the v2 experiment-matrix runner, the retired lab guide, and nine v0.3.0 lab tutorials that invoked the removed `backtest` and `lab` commands. The runnable v2/lab path is gone; historical configs and the last commit remain in the registry history.

### Fixed

- `serde_json` is updated to 1.0.157, clearing three fixable High advisories before the v1.9.4 image gate.
- No published metric prints six decimals, no screen prints a raw epoch second, and no component declares an off-token colour or re-declares a shared utility class.
- A disabled server-owned action states why it is unavailable instead of going silent.
- The private-key gate detects OpenSSH, encrypted PKCS#8, SSH2, PuTTY, and P8 key files, and allows reviewed documentation examples while still failing on an unlisted key.
- A failed or cancelled run clears its digest and no longer serves an artifact set; its rows remain for retention cleanup.
- Stage retention re-checks a live stage row before deleting its manifest or blob, so a re-created or cited stage survives an old deletion event.
- A run keeps a lease-epoch tombstone per content identity; erasing and re-creating a run can no longer reuse a stale attempt's lease term.
- A full-year `600000`-candle model bundle uses a dedicated 900-second compute bound, publishes one artifact at a time instead of holding the whole bundle in memory, and stops between timeframes when the request is cancelled.
- `run fetch` and `stage fetch` stream each artifact to a `.part` file, verify its size and SHA-256, and rename it only on success, so an artifact over the old 10 MB `ureq` limit downloads without being buffered.
- `config/examples/btcusd-2024-strategy` enables the `compression_breakout` event its SR1 strategy entry names, so the example exercises an entry instead of only `hold`; `verify-mini` remains the zero-entry digest fixture.
- Token mode refuses to start without a bearer token source, and the request gate fails closed instead of serving every API route. Closed registration admits only an existing user with a verified email. A failed sign-in mail retries and keeps the anti-enumeration `202` response.
- Run artifacts and computed signal artifacts use separate object keys (`evidence/artifacts/` and `data/artifacts/`); the legacy shared `artifacts/` namespace is read-only and is never deleted, so one service's erase cannot remove bytes the other still owns.
- Sign-in returns light profile references and no longer depends on counted profile summaries; a later 401 clears the browser to the login screen, and a failed last-used refresh no longer rejects a valid session.
- The gateway refuses framing and sniffing; the browser clears local state only after a confirmed sign-out; a default-port public origin still permits cookie mutations; and CLI session/pending-login files are created mode 600 on Unix, removed on failure and logout, with Windows using the user-profile ACL.
- The shell trusts every certificate in `QUANTRULE_CA_CERT`, and `auth logout` revokes the stored CLI session even when an environment token is set; an open-mode refusal clears the local session file.
- A run erase records the legacy manifest and every lease-term manifest through the run's term, so the deferred sweep removes metadata a prior attempt left behind.
- `auth session list` and `auth session revoke` are contracted and reachable from the shell and browser; the account contract declares `internal`, `auth.email_invalid`, and `account.invalid`, the browser exposes token expiry and the declared status fields, and stale account/profile reads cannot overwrite newer state. A non-owner shared run no longer publishes `cancel`.
- The release gate enforces the security-review status addenda and requires the latest note to name each review; the security gate table names email accounts, the shell session storage and account examples are corrected, the current tag/command/manual/release-chain counts agree, and `QR_AUTH_PUBLIC_BIND`/`QR_SMTP_ALLOW_PLAINTEXT` are declared.
- A signed-zero volume is normalized to one data identity, and the private-key, config-bundle, and evidence fencing checks keep their regression guards.
- The model uses the kernel `sign` for every direction, so an equal close or a zero difference is neutral; OBV, event directions, and panel co-movement no longer fabricate a move.
- A zero-volume or zero-range bar leaves `rvol_ratio`, CMF, and AD unavailable instead of publishing `NaN` or a fabricated zero.
- The default model config enables MACD, an EMA reading override rebuilds the pair settings, `signal.extreme_new` emits both sides of an outside bar, a value-area break requires a previous inside close, and panel breadth is published without the instrument's own return.
- The divergence definition now states the configured `p±w` window, and the retest verification cites a row test that enables compression and checks causality, determinism, availability, and one occurrence.
- Browser completion scripts list the command options, the router survives a malformed escape, a simulation or pack id change opens the new record, a dataset open cannot overwrite a newer one, and run-watch inputs use the contract bounds.

## [1.9.3] - 2026-12-05

### Fixed

- `auth token list` and the Account screen show the last session use, and authenticated use refreshes `last_used_at` at most once per second.
- A personal-profile creation failure now fails the sign-in instead of silently returning no profiles. Personal profile ids use the full user id, so users whose ids share a prefix can no longer collide on one profile.
- The accounts execution plan, board records, and AI log are reconciled with the v1.9.2 release and the follow-up decisions.

## [1.9.2] - 2026-12-05

### Fixed

- The release image (`Dockerfile.release`) now applies Debian security updates at build time. The v1.9.1 entry changed only the local `Dockerfile`, so its release image still carried the stale OpenSSL packages and failed the CVE gate. `v1.9.1` is superseded and has no image or GitHub release; `v1.9.2` is the first image that passes the gate.

## [1.9.1] - 2026-12-05

### Fixed

- The release image refreshes Debian security updates at build time, so the runtime carries the fixed `libssl3t64` and `openssl-provider-legacy` packages that the v1.9.0 image gate refused. `v1.9.0` is superseded and has no image or GitHub release; `v1.9.1` is its replacement.

## [1.9.0] - 2026-12-04

### Added

- Email accounts: a one-time link and code, browser HttpOnly sessions, CLI sessions, named agent tokens, user-owned profiles, a configured legacy-profile claim, and optional run/research result emails. New commands: `auth status|login|verify|logout|whoami`, `auth token create|list|revoke`, `account show`, and `account notify`.
- A durable research-decision outbox and per-submitting-profile run emails. A shared run notifies every profile that submitted it, deduped per user by the email log.
- The disposable accounts development stack: `make accounts`, `make accounts-seed`, `make accounts-smoke`, a loopback Mailpit sink, and the `tools/accounts/` identity harness.
- A reproducible single-host Docker-in-Docker lab provisioner for the v3 profile: three Swarm nodes, a local registry, image push, PKI, descriptor, measurement, reset, and evidence. The lab runs three gateway replicas across the three nodes and remains `Simulated HA` at most.

### Changed

- The security boundary is the user. A profile is a user-owned organisational scope; the gateway checks ownership on every profile-scoped request. Open and legacy token modes remain available.
- The gateway owns the `gateway.users`, `sessions`, `login_tokens`, `email_preferences`, and `email_log` tables and the `owner_user_id` column. The new queue kind `notifications.gateway` carries ids-only terminal events.
- The browser and shell account screens replace the shared token field only in accounts mode; the legacy token mode is unchanged.

### Security

- Login links and codes are single-use and time-limited; sessions and agent tokens are hashed at rest; the browser cookie is HttpOnly and SameSite=Lax; a profile-scoped request proves the user owns the profile.
- A wrong sign-in code counts against a five-attempt budget on the address that requested it; a code without its address is refused. The stored code hash uses the required `QR_CODE_PEPPER_FILE`, so a database copy alone cannot check codes offline. The sign-in page sends `Referrer-Policy: no-referrer`, a cookie mutation requires a matching `Origin`, open mode refuses a non-loopback bind, and `/ready` reports the mail transport.
- Sign-in requests are per-email rate-limited and capped globally per minute; a magic link is consumed only after the reader confirms it in the browser. API responses carry `Cache-Control: no-store`, and the HTTPS logout deletion cookie repeats `Secure`, `HttpOnly`, `SameSite=Lax`, and `Max-Age=0`. Email enumeration is avoided, and the gateway does not log full email addresses.

### Fixed

- `make accounts` creates the gateway container before it reads the image id, so a clean accounts stack starts.
- A terminal run writes its `run.finalized` intent in the same transaction as the terminal state; the outbox retries it. A failed result email is re-claimed and retried instead of being recorded and dropped.
- Result emails carry the run configuration files and run artifacts, with a 10 MiB cap and a manifest fallback for the remainder.
- A research decision now writes its email intent in the decision transaction; the direct publish path is removed. Stale single-principal claims are removed from the architecture, manual, and tutorial docs.
- A failed result email retries with a fresh claim identity; an agent token cannot mint another token; only the first submitter may cancel a shared run; accounts origin validation rejects lookalike hosts; plaintext SMTP off loopback requires an explicit development flag.

- The shell help and generated command reference name `QUANTRULE_TOKEN_FILE` and `QUANTRULE_CA_CERT`, state the token precedence, and call `/operations` the last cleanup. The operator docs correct the Windows quick start and the same-host client boundary.

- Stage delete and citation insert now serialize on the stage row, so a citation that commits first protects the stage and an insert that follows a delete sees the stage is gone. The Postgres interleaving test covers both orders.

- A coupled strategy decision keeps the original condition bar in `condition_bar_index`/`condition_open_time` while `bar_index` remains the execution bar, so a latched exit is traceable and the portfolio stage still accepts the decisions bundle.

- The session registry formulas use `session_age==0` for the contiguous boundary, with a two-day UTC fixture. The verification matrix names the real gap-fade row test, and the Postgres tier runs the retention and citation suites with one test thread.

- The audit and end-to-end workflow canonical-digest lists include every `metrics.json`.

- The audit state machine is one contract: a draft audit may publish `Open` findings, `audit-backlog` ignores them until the document is published, and a release note dated 2026-12-03 or later requires every Critical/Major finding to be `Verified` or a dated human `Won't fix`. `Fixed` no longer passes `release-audit`; the v1.8.0 note carries a dated correction withdrawing its closure claim, the 2026-11-29 plan is `Superseded`, and the 2026-11-29 refactor findings 04/05/07 are `Refactored` until the verifier passes.

- `AGENTS.md` names the v3 `research.improvement_runs` record as the improvement-run format and defines `data_version` as the data service's catalog digest, with the config's caller-set string named as a source/coverage label.

- The architecture records agree on five test tiers; the new ADR supersedes ADR-13. The client-conformance page names all 107 views, the broken registry anchor is fixed, the links checker validates local fragments, and the Backtest Workflow canonical digest includes every `metrics.json`.

- The etcd client leaf is client-auth only, and the release supply-chain boundary is the released `v1.6.0` tag rather than the unreleased `v1.5.10` label. The change-scope table says the local `full` gate runs the workspace gate and the browser suite runs separately.

- Coupled strategy provenance names the model input identity, matching the model bundle's `config_hash`, so a verifier can tie the decisions to the model artifact.

- Browser reads and panel-local selections share one profile-scope revision: a late response from the previous profile or stage cannot repopulate the active view, and a bulk archive stops before posting the previous profile's run ids.

- `run trades --limit` accepts the contract's 1000-row maximum instead of the 200-row table limit.

- Model event predicates match the registry: compression uses the published context code, VWAP breaks require both closes beyond the band, gap continuation and fade follow the body, profile concentration requires a strict crossing, contiguous sessions publish their boundary, structure breaks use the current pivot, missing panel pivots break the comparison, and the effective v4 config is replayable.

- A strategy exit that arrives before `min_holding_bars` is latched and executed at the first eligible bar instead of being forgotten. `per_trade_risk` sizes ATR stops at the actual fill with slippage, fees, and commission, uses a guaranteed protective stop while the cap is active, and rejects an absolute price stop. Both commissions are charged on the position's entry equity, so a favorable mark before a gap cannot enlarge the exit commission. A next-open stop gap or entry gap therefore stays inside the declared risk budget; `per_trade_risk = 1.0` keeps the normal gap-fill convention.

- The 15-minute transfer deadline is selected after normalizing the documented `/api/v1` base, and the internal client keeps the 8 MiB typed JSON cap separate from a 64 MiB raw signal and pack body cap.

- The timeframe ladder cache is derivation-versioned and hash-verified. Dataset erase removes and tombstones every derived ladder key, and a ladder read that started before the erase cannot write the cache back.

- Config upload rejects a pack cited under the wrong kind, a rejected ladder row no longer mutates its summary, and upload spool or ingest I/O failures return `500 internal`.

- Stage manifests are scoped to the attempt's lease term, with the legacy shared key kept as a read-only fallback. A stale attempt can no longer overwrite or remove the live attempt's manifest, and stage erase and TTL name every attempt key.

- Stage artifact citations now verify the stage exists under a row lock, and run erasure writes durable stage/signal citation-release tombstones that the reconciler retries. A deleted stage cannot be cited, and a failed signal release cannot leave a citation blocking retention forever.

- The deferred object-deletion sweep rechecks the live stage/run owner before deleting a content-addressed key, and stage TTL writes a durable object-deletion event. A shared stage blob, a resubmitted run, or a failed TTL object delete no longer loses bytes or leaves an unrecoverable orphan. A database run erase now leaves blob deletion to the sweep with a 15-minute grace window, so a different run can finish its upload and artifact-row commit before an unreferenced blob is removed.

- A content-addressed signal read is exempt from the 64 MiB pack cap. A signal may exceed 64 MiB, and the data service verifies its stored hash before serving it; pack reads and typed JSON remain capped.

- `release-audit` accepts a `Won't fix` only when the audit status cell carries a date and the human decision. A bare `Won't fix` no longer satisfies the release gate.

- The v3 lab's RabbitMQ host config is copied to the Compose source path, HAProxy uses valid 3.2 check/default-server syntax, resolves stateful backends through Docker DNS, and Patroni receives etcd hosts without a duplicated scheme. Patroni data lives under `/var/lib/postgresql/data/pgdata`, and the migration job starts psql through the `postgres` host with a mode-600 pgpass file. The keepalived config is copied by the stateful manifest at mode 600, and `object-bootstrap` creates the application user before attaching its policy. The bootstrap accepts Docker 27's empty encrypted-overlay value, counts node labels through `docker node inspect`, and accepts the tag-only image row that Docker 27 prints. `tools/verify.sh` sends the bearer token on the raw config upload. The ingress retries a transient 5xx during a forced drain (`retry` middleware, `status: 500-599`). The evidence owner's default privileges now cover sequences and functions, so a fresh install's outbox sequence is usable by the application role. The disposable DinD lab has an explicit permission-relax mode; production file modes are unchanged.

### Deprecated

- The shared bearer token (`token` mode) is retained for existing deployments and is not the recommended remote gate. New deployments use `accounts` mode.

## [1.8.0] - 2026-12-02

### Added

- `programme` and the browser Programme screen show the read-only programme context: premise, rationale, tier, frozen inputs, partitions, budget/holdout, pre-registered cells, and profile-scoped runs/baselines. The Markdown charter remains a reference path.

- Run notes and tags: `run annotate` appends a profile-owned note/tag version, `run annotations` reads the append-only history, and the browser run detail adds a notes/tags panel. The shared run row and canonical digest are unchanged.

- The run Report tab draws a deterministic SVG equity/drawdown chart from the published series, with entry/exit trade markers that open the published bars and evidence. The chart has a keyboard path and an SVG export; the shell keeps the same series through `run equity` and `run trades`.

- `completion bash|zsh|fish|powershell` prints a shell completion script generated from the command table. The browser command palette (`Ctrl+K`/`Cmd+K`) searches the same commands and recent records; raw JSON remains behind a closed disclosure.

- `run export <run_id> --format markdown|csv` prints a report document from the published metrics; the browser report offers Markdown and CSV downloads. The run detail adds Run again prefill (dataset, config, optional frozen model artifact) and Compare to previous using `run.compare`.

- Numeric fields carry a contract `format` (`percent`, `currency`, `bps`, `R`, `duration`, `signed`) and `direction` metadata; one browser formatter renders the report, trades, equity, tables, and details. Backtest tables gain URL-backed filters, sorting, offset paging, column selection, and explicit bulk compare/archive.

- `run watch` polls one run until a terminal state and prints only observed status and stage transitions; `--json` prints one snapshot per change. The run detail adds a stage timeline with the same states and elapsed values, never an estimated percentage.

- `overview` and the browser Home are one server read model of active runs, recent results, pending decisions, accepted baselines, and dataset freshness. The sidebar groups the screens as Overview, Data, Design, Backtest, Results, Research, and System; `help groups` mirrors the groups in the shell.

- `research validate` is a read-only preflight that applies the create config, partition-window, manifest, and structured-criteria rules without allocating an id or writing a record. The browser preflight shows the checks, config/dataset windows, coverage, and costs; a `portfolio_holdout` requires explicit confirmation, and an accepted decision requires `--confirm-consequence`.

- `inspect coverage <data_version>` and the Inspect Coverage view present timeframe coverage shares and overlap with the fixed research partitions, including holdout and excluded-2023 warnings. The read is diagnostic and never evidence.

- Reference options and positionals carry a contract `lookup` source, and generated browser forms render a combobox that fetches the matching datasets, configs, stage artifacts, packs, baselines, signals, runs, stages, or simulation bundles. The shell `help` prints the same lookup hint; typed ids remain accepted.

- `research compare` now carries a structured green-criteria scorecard: metric, operator, target, observed, pass/fail, reason, and unit. New manifests use `{"criteria":[...]}`; legacy free-form criteria remain accepted for reproduction but are not scored. The Research screen renders the scorecard.

- `run compare <candidate> <baseline>` and the browser Compare view present candidate, baseline, delta, and direction for the published portfolio metrics. A non-succeeded or metrics-less run returns `available: false` with a note; no client recomputes a metric.

- `run trades` and `run equity`, with browser Run detail Trades and Equity views, present the published `portfolio/trades.csv` and `portfolio/equity.csv`. A queued, running, failed, or artifact-less run returns `available: false` with a note; no client recomputes a trade statistic, return, or drawdown.

- `run report <run_id>` and the browser Run detail **Report** view present a
  finished run's published `portfolio/metrics.json`: return, P&L, costs,
  drawdown, trade statistics, exposure, and monthly returns. A queued, running,
  failed, or metrics-less run returns `available: false` with a note; no client
  recomputes a metric.

### Changed

- The release is v1.8.0 and the client surface is 82 commands and 107 views.
  The model object changes only its embedded package version; readings, events,
  and reports are unchanged.
- The release records and all living architecture, manual, config, registry, and
  data documents name v1.8.0; historical records are unchanged.

### Fixed

- A clean image build copies `contracts/` into the Docker context, so the
  evidence service compiles and `make up` can build the current tree.
- Signal-mode v5 runs read the model ladder from `config.ladder`, so a frozen
  model stage can execute a signal artifact.
- `make remote` records the built image digest, so run and stage submissions are
  accepted.
- `history erase --kind stage` accepts the `204` response and prints a receipt;
  a missing byte count is `bytes=none`, never a synthetic zero.
- The browser History screen resets across a profile switch; simulation
  selection is generation-guarded; check verdicts render verbatim; simulation
  inputs are optional; stages can be erased from History; and Inspect renders
  generated event labels.
- The 2026-11-29 whole-project audit findings in build, deployment, data,
  gateway, runtime, evidence, model, backtest, portfolio, client, and
  documentation are closed with their regression guards and audit records.

## [1.7.0] - 2026-12-01

### Added

- Run, stage, research, pack, dataset, and simulation record responses carry a
  server-owned `allowed_actions` list computed from the state each route
  enforces. Both clients enable a control only from that list; no predicate is
  duplicated in a client. The simulation detail keeps its existing field names
  and status and decision tokens.
- The shell exposes `version`, `operations`, `simulation series`,
  `simulation unmark`, and `simulation check show`; the shared parity view and
  Help screen reach 67 commands. The simulation service publishes the stored
  check through `GET /simulation/runs/{id}/check`.
- The browser exposes the shell options and fields for datasets, profiles, runs,
  stages, research, packs, signals, and simulations, including a copy of the
  shell profile slug, verified download-all, stage evidence and intent, the
  research manifest, and the stored simulation check.

### Changed

- The client surface keeps no hand-written command table: the old
  `capabilities.COMMANDS` and the unused Help projection are removed, and a
  conformance test walks every generated command, view, option, positional,
  error, action, and screen binding. The legacy `view-49.json` snapshot is gone;
  the full normalized view and browser journeys remain.
- The research, simulation, history, help, connection, operations, profiles, and
  inspect screens render the generated views and server-owned action lists.
  Research and simulation actions use `ActionButton`/`actionState`, the
  simulation chart exposes every generated series field, history previews
  archive and erase without a server call, Help renders the generated glossary
  and workflow topics, and Connection compares the gateway `client_contract`
  with the embedded contract hash.
- The product version is 1.7.0 across the Rust workspace, the browser package,
  and the client contract; a version-consistency checker fails when they drift.
  The model object's embedded version string is 1.7.0; its key, byte length, and
  readings, events, and reports are unchanged.
- The shell renders `help`, `help <command>`, and `help all` from the generated
  command table and accepts each command's options and flags from the same
  generated contract; the hand-written 67-command registry is removed. `version`
  prints the gateway's client contract hash or `none`.
- The browser renders datasets and configs from the generated client contract:
  `OptionForm`, `RecordTable`, `RecordDetail`, and `RawJson` read the generated
  `CommandSpec`/`ViewSpec` fields, every cell and value carries `data-field` and
  JSON `data-value`, and `screens.ts` binds every command id explicitly so a new
  command fails `svelte-check` until a screen names it. `ActionButton` enables a
  control only from the record's server-owned `allowed_actions`.
- The workbench, runs, and packs screens render from the generated contract:
  stage and signal submit forms use `OptionForm`, stage/run/pack/signal records
  use `RecordTable`/`RecordDetail`, filter bars use the generated list options
  with the 50-row default, and cancel, delete, fetch, validate, freeze, and
  retire controls are gated by `allowed_actions`. Decision, event, coverage,
  portfolio, and record details expose `data-field`/`data-value`, with `RawJson`
  for run, pack, signal, decision, event, and lineage payloads.
- Client parity is enforced by one machine-readable client-surface contract and
  a read-only governance checker. The fixture names every command, option,
  gateway route, output, and browser control; the E–H waivers are removed and
  the final surface has no waivers.
- The client surface is now declared once in `contracts/client-surface.json`.
  `qr-governance contract generate` emits the shell table, the TypeScript
  contract, the legacy surface, the API/shell/web contract hash, and the command
  tables in README, the architecture document, and the manual. `qr-governance
  contract check` fails on any drift.
- Browser list defaults match the shell: 50 rows for the run, stage, research,
  simulation, and history lists, and history excludes archived records by
  default. The limits remain visible and editable.
- The browser uses hash routes and open-by-id for known records, and Help renders
  the generated usage, options, and output contract.
- The gateway proxy surface, the data-service route surface, and the deploy CLI
  tests are split along their existing seams. Routes, responses, command output,
  and test assertions are unchanged.
- The release checker is split into release-note, supply-chain, and changelog
  modules; the service HTTP envelope and profile helpers are shared in
  `quantrule_runtime::http`. No output or behavior changed.

### Fixed

- The browser blocks a stale client bundle with `client.contract_mismatch`
  instead of presenting a connected gateway it was not built against.
- The client contract exposes positional enum values, describes the
  `VersionInfo.contracts` tuple array as JSON, and the shell `version` command
  refuses a gateway contract hash mismatch with `client.contract_mismatch`.
- The evidence service's in-memory run history list now returns the archive
  marker on an archived row, so a published action list and the history table
  agree on whether a run can be erased.
- The browser renders the exact simulation check verdict, so `underpowered`
  is no longer shown as failed, and it shows the simulation run's `created_at`
  and counts, the research comparison ids and digests, and every contract
  version. The signals tab now sends `limit`, the mark form records a neutral
  quality, and the marks table deletes any human mark while keeping the
  session undo.
- The 2026-11-30 audit remediation batch fixes submission-reference ownership,
  stage-citation serialization and run-citation backfill, shared-run erase
  release, erased-object tombstones and sweeps, simulation mark mirrors, and
  signal-artifact collection. A staged worker with another image cannot claim a
  run, and the run manifest is read from its lease term.
- The strategy stage refuses a giveback config it cannot support and counts the
  time stop from the next open; a v5 stage submission returns `stage.invalid`.
  Release records follow the unsigned boundary, private PKI keys are checked,
  note/tag bindings are enforced, and the compiled registry selects the full
  gate.
- Unknown secret-adjacent `QR_*` variables fail closed and internal typed calls
  bound the response body. Research validation/holdout access is one-shot, a
  declared data window must be covered, dataset gaps and missing buckets are
  published, `inspect candles` uses the recomputed inspection, and v5 config
  lists resolve their packs. Research actions stay on the selected run, a
  missing asset is not cached as immutable HTML, and a terminal progression leg
  waits for target stability before publishing stage 5.
- The simulation check validates criteria keys, passes only when every declared
  side survives, names its event/window/cost/control/filter, and publishes a
  missing measurement as null; the shell gains `simulation show`.
- A direct trend-direction flip emits the new side, a new session does not
  compare the prior session's range, a lower Donchian touch publishes the lower
  band, and duplicate RSI levels or EMA pairs are refused. The model registry
  formulas and ADX availability now match the predicates.
- Pre-fix signal artifacts can be given their missing model-stage citation with
  the idempotent `qr-strategy --backfill-signal-refs <profile>` command.
- A legacy run with a NULL config hash or image digest now exposes the field as
  unavailable with a reason instead of a synthetic digest.
- `research compare` verifies each candidate and baseline artifact's byte length
  and SHA-256 before using its numbers, and stratified window selection now
  truncates to `max_windows` on a multi-year bundle.
- Runtime retention now follows one reference graph. A stage registers its
  dataset reference at submit and releases it on delete or TTL; a stage cited by
  a run or a signal survives delete and retention; a signal registers its model
  stage and a run registers each cited signal artifact. Stage recording and both
  cleanup paths share a PostgreSQL advisory lock, so two evidence replicas cannot
  delete a blob a new stage is recording.
- Simulation create now refuses a bundle whose model/registry is not
  `M1.3`/`2026-11-10.2`, or whose coverage leaves the `strategy_dev` 2018–2022
  partition. The run detail records the bundle data/model/registry identity and
  partition, and the check, exit, and review documents read the bundle identity
  instead of restating constants.
- The CSV upload boundary now requires the expected five- or six-column OHLCV
  header and rejects a seven-column row or a header-like row after the data
  starts; the tolerant path reports the skipped row.
- A failed or concurrent `research create` no longer releases the dataset
  reference held by an existing or competing research record, and an archived
  research id is no longer reused when the next id is allocated.
- Research ids are now allocated from a monotonic per-profile/tier/date
  sequence, and erased ids are kept as append-only tombstones, so an archived or
  erased id is never reissued.
- A new accepted research baseline now supersedes the tier's current baseline;
  `baseline show` and `compare` select the row without a successor, and the
  seeded model baselines are chained in acceptance order.

## [1.6.3] - 2026-11-29

### Changed

- The programme is closed at the research-only v1.6.3 boundary: the image is
  published unsigned by digest, HA evidence stops at `Simulated HA`, the soak is
  48 hours, and the supported client and deployment are single-host. A signed
  image, Real HA, a second-machine client, a 72-hour soak, a production v3
  deployment, a v3 rolling update, and service-to-service HTTP mTLS are permanent
  non-goals under `ADR-PC-001`.
- HA-22/HA-23 are `Permanent non-goal`; the v3 profile is a lab/reference shape,
  not a production deployment. The release checker accepts
  `Image signature: none (ADR-PC-001)` and rejects a pending signature.
- `tools/swarm.sh` validates a release descriptor and digest without a signature;
  the v1.6.3 version and release records are aligned.

### Removed

- The `deploy/v3/real-ha.sh` operator gate and the current documents that
  presented Real HA, a signed image, a second-machine client, a 72-hour soak, or
  a v3 rolling update as pending work.

## [1.6.2] - 2026-11-29

### Fixed

- A signal-mode `quantrule.run/v5` now executes the signal artifact it cites. The fold replays market-entry, bracket, and strategy-exit rows; bracket-fill, protective stop/target, and rejected/expired reports are not re-submitted as new orders. A mismatched row/bar fails closed.
- Portfolio policy packs now apply `per_trade_risk` and `max_exposure` as entry-notional caps and `min_holding_bars` as a strategy-exit delay. Protective stops and targets are execution-owned and are never delayed. `rebalance: bar_interval` is refused in v1 instead of being silently ignored.
- Current-release documentation now names `v1.6.2` as the current tag, and the v1.6.0 verification record marks the pending image signature as an accepted risk rather than a pass.

## [1.6.1] - 2026-11-28

### Added

- A `quantrule.run/v5` submission now carries an ordered reference set in the internal config bundle, resolves data-owned pack and signal objects by hash, and refuses a v5 model artifact that does not match the submitted model stage. The run row and its research-artifact lineage commit together, and `run lineage` reads the set back.
- The backtest worker now resolves a v5 reference set once, verifies every pack, signal and model byte, loads the run with `RunConfig::load_with`, and runs the fold from the resolved config without a legacy strategy file.
- `tools/soak.sh` runs the soak gate over the live Compose stack: a capacity preflight, alternating one- and two-worker cycles, fixed-run digest checks, and health, queue, PostgreSQL connection, disk, and memory evidence. The v1.6.1 gate is 48 hours (96 cycles); a shorter `--duration` is a sample, not the gate.

### Changed

- The v1.6.1 soak gate is 48 hours, human-approved on 2026-11-26, instead of the previously planned 72 hours. The release note must say 48 hours; the harness remains duration-configurable.
- The QuantRule software licence is now MIT. Every crate manifest and both container image labels declare `MIT`; `LICENSE` points to `LICENSE-MIT`. Releases up to v1.6.0 retain their published MIT OR Apache-2.0 dual grant, and `LICENSE-APACHE` is no longer part of the current tree.

### Fixed

- A new `quantrule.run/v5` run may cite only a frozen pack: config upload resolves every data-owned reference and refuses missing, mismatched or non-frozen packs, and submission re-checks the lifecycle before it writes the run row. The composed v5 fixture now validates and freezes its packs.
- A full `quantrule.run/v5` run without a promoted model artifact now computes its model: the model service resolves the bundle's pack and signal references once before loading the run, instead of calling the v5-rejecting legacy loader. The staged portfolio replay now receives the already-resolved run config, so no stage re-reads `run.json` and loses the v5 references.
- `qr-governance check --all` now skips the ignored local `pki/` directory, so `make up` no longer makes the private-keys checker fail on the operator's generated CA and server keys.
- The release body's distribution boundary now says that the image push, SBOM, and CVE scan are published tag artifacts; only the manual image signature and the three-VM lab remain `Unverified`. The previous line called all five unverified, which was false for the tag run.

## [1.6.0] - 2026-11-26

### Added

- The repository now carries `LICENSE-MIT`, `LICENSE-APACHE`, and a `LICENSE` pointer. The software is dual-licensed MIT OR Apache-2.0, matching every crate manifest and both container image labels; commercial support remains a separate agreement.
- HA-015 adds the eight-row `quantrule.research-readiness/v1` record at `docs/config/2026-11-25/research-readiness.json` and a `research-readiness` governance checker: RR-01..RR-08 cover point-in-time data, pre-registration and the holdout, multiple-testing records, failover and restore digest parity, pack/signal retention, remote client TLS/token, and queue drainage. The record states `research-only` and `trading: false`, four rows are `Current` and four are `Simulated HA`, and the single-host lab boundary is the human-accepted `AR-RESEARCH-SIMULATED-LAB` risk. The checker runs from `check --all` and refuses a missing row, unknown status, trading claim, or missing accepted risk.
- HA-014 adds the 23-row `quantrule.ha-matrix/v1` failure record at `docs/config/2026-11-24/chaos-matrix.json`: HA-01..HA-17 map to the static F01..F17 alert/check rows, HA-18..HA-21 are the live worker/evidence-leader kill, no-partial-publish, and digest-parity claims, and HA-22..HA-23 are the operator-only power/AZ gates. A new `ha-matrix` governance checker enforces the row ids, the status vocabulary, the `Current`/`Simulated HA`/`Real HA`/`Accepted risk`/`Retired` field rules, and the recorded AZ1 MinIO/ingress accepted risk; it runs from `check --all`, so a docs-only edit is checked.
- HA-014 adds `deploy/v3/chaos.sh`: `--plan` is Docker/SSH/jq/secret-free, `--chaos` requires `--confirm`, and the default `--skip-chaos` leaves every chaos row `Unverified`. The cases SIGKILL a backtest task and the evidence leader, SIGKILL a non-VIP gateway task, stop/start one etcd member, assert no succeeded run without a digest or referenced partial artifact, wait for the lease retry, and require `tools/verify.sh --expected` to reproduce the clean baseline; evidence is one value-free `quantrule.ha-evidence/v1` JSON per row under `QR_HA_EVIDENCE`/`QR_SWARM_EVIDENCE`. `deploy/v3/real-ha.sh` is the operator-only HA-22/HA-23 gate: it refuses `lab-single-host` and a missing human attestation, validates machine/product UUIDs and before/after digests, and never executes a power, reset, or disk command. No chaos, lab, or real-host run was performed; `Simulated HA` is the maximum and `Real HA` remains unclaimed.
- HA-013 phase 1a adds pgBackRest point-in-time recovery for all four logical databases: one `quantrule` stanza, an off-host S3 repository or a dedicated encrypted posix path on `backup.host`, AES-256-CBC, a `full_at`/`diff_at` UTC schedule, and an optional object-archive contract. A derived `ghcr.io/quant-rule/patroni-pgbackrest` image installs pgBackRest on the pinned Patroni base; the descriptors carry a labelled fixture digest that `qr-deploy validate --release` refuses, and `deploy/v3/images/patroni/build.sh` prints the real digest after a deliberate push. The renderer writes `pgbackrest-<host>.conf` and a backup/restore script, the Patroni units mount the config and mode-600 backup files, and the node-local `/srv/quantrule/wal-archive` placeholder is removed.
- HA-013 phase 2 corrects the backup reference: the sample and both `deploy/v3/reference/*.json` descriptors now use an operator-provided off-host S3 primary (`s3.example.internal:443`, bucket `quantrule-backup`, prefix `/quantrule`, private CA) and declare `pgbackrest_s3_access_key`/`pgbackrest_s3_secret_key`; the dedicated encrypted posix path remains the documented fallback, and the lab keeps its in-cluster MinIO repository labelled `not-off-host`.
- HA-013 phase 2 adds a stage lease and stage outbox in evidence migration 22: a claim is lease-fenced to `queued` or an expired `running` row, a live lease is never stolen, a heartbeat renews it, completion/failure carries the term, a terminal row is never claimed, and the request intent commits with the stage row. Evidence re-arms the unfinished stages at startup and on leader takeover; a duplicate delivery is one execution and one artifact set, and `quantrule_stage_outbox_pending` reports the stage outbox depth.
- `tools/queue-rebuild.sh` orchestrates recovery of an emptied broker: it imports the stored stripped topology, recreates the app user/vhost/permissions, restarts evidence so the run and stage outboxes re-arm, and prints the re-armed counts, pending gauges, and DLQ inspection path. `--plan` is Docker/SSH/jq/secret-free, `--confirm` is required live, the queue is never archived, and a missing stack prints `Unverified`. The empty-broker drill is a documented lab plan; `deploy/v3/lab.sh` and `test.sh` accept `--skip-queue-rebuild`.
- HA-013 phase 3 adds the one-way object archive: `tools/object-archive.sh` reads the source as the fixed read-only `qr_archive_reader` (`s3:GetObject`/`ListBucket` only), mirrors new or changed keys with `mc mirror --overwrite --summary`, and never deletes the source, watches it, uses `mc replicate`, or claims version history, a second site, or object replication. It writes a per-key SHA-256 manifest and value-free evidence with a redacted target; `--plan` is Docker/jq/mc/secret-free and `--restore` mirrors into a fresh scratch bucket before rows. The MinIO render writes `minio-archive-policy.json`, and `object-bootstrap` creates the reader when `object_archive_reader_secret_key` is declared.
- HA-013 phase 3 adds `deploy/v3/dr.sh`: a scratch target restores a fresh PGDATA and object bucket in its own Compose project, and `--in-place` requires `--confirm`, the disposable `lab-single-host` profile, and a fresh full pre-restore backup before restoring every lab Patroni node with `pgbackrest restore --delta`. It markers the source read-only, records `rpo_seconds` against the recovery target and the object RPO against the archive interval, splits RTO into restore/startup/digest, rebuilds the queue user and evidence re-arm, and reruns the same run/config; a canonical-digest mismatch fails. Evidence is value-free `quantrule.dr/v1`; skipped rows stay `Unverified`, the three-VM lab is `Simulated HA` at most, and `Real HA` remains HA-014. `deploy/v3/lab.sh --dr`/`--skip-dr` and `deploy/v3/test.sh --dr`/`--skip-dr` integrate the drill; `--plan` is Docker/SSH/jq/secret-free.
- `qr-deploy check` adds 13 Docker-free backup rows: stanza/path/port/socket, `archive-push`/`archive-get`, no placeholder, repository kind/endpoint/bucket/path/TLS/cipher/retention, a declared backup host with `node_exporter`, the off-host boundary (with the lab `not-off-host` label), `object_replication=false`, the derived image, secret-value absence, the rendered script, the UTC schedule, and the unit mounts. The Compose archive now dumps `qr_gateway`, `qr_catalog`, `qr_evidence`, and `qr_simulation` one dump each under `quantrule.backup/v2`, and `tools/restore.sh --check` verifies the four-database set without Docker; a partial set, a changed payload, an extra file, a missing sidecar, and a non-clean target are refused.
- A successful v3 full/diff writes `quantrule_backup_last_success_timestamp_seconds` to the `backup.host` node_exporter textfile at mode 644 with an atomic temp+mv; a dry-run, `info`, `verify`, `restore`, and every failure write no stamp. `BackupAgeHigh` is `absent(...) or time() - ... > 8d`, and the HA matrix dashboard has a Backup & DR age row.
- The reference deployment surface is executable: `deploy/v3/reference/three-az.json` (`swarm-ha`, eleven hosts, four rack domains across three AZs, the edge/VIP pair on one L2/AZ) and `deploy/v3/reference/single-az.json` (`single-az`, eleven hosts, four racks in one AZ) validate, render, and check with no new schema field. `deploy/v3/reference/sizing.json` is the machine-readable role matrix (edge, core, compute, infra, observability, lab, client) and `crates/quantrule-deploy/tests/reference.rs` keeps it aligned with the contract and the reference host roles. The lab template now names `10.10.0.11..13`, VIP `10.10.0.20`, public `10.10.0.11/12`, one `lab` domain, and three managers, with `/etc/hosts`, private-CA, certificate, and firewall preconditions documented. The managed-stateful boundary is deferred to a follow-up profile.
- The reference lab is executable behind an explicit blocker: `deploy/v3/lab.sh` selects `three-az`, `single-az`, or the three-VM `lab` descriptor, preflights `qr-deploy validate <descriptor> --release`, and stops at the app/`minio`/`minio_client` fixture field with `Unverified` before contacting a host. With a resolved image it runs stateful `network`/`copy`/`start`/`wait`/`queue-bootstrap`/`object-bootstrap`, `tools/swarm.sh --allow-unverified bootstrap`, observability `copy`/`start`/`wait`/`verify`, the remote/overlay/runtime check, and the lab-only `deploy/v3/test.sh` failure phase; `--confirm` gates the failure phase and `--skip-*` leaves rows `Unverified`. The remote client path is tested with `QUANTRULE_API_URL`/`QUANTRULE_CA_CERT`/`QUANTRULE_TOKEN` and `--profile`/`--token` (no shell `--remote`/`--cacert`/`--url`), and the lab-gated Playwright suite proves load, token, connected state, `/version`, and profiles/datasets with no certificate bypass. Evidence is value-free JSON; the live lab and `Real HA` remain `Unverified`, and `Real HA` is HA-014.
- Thirteen deployable infrastructure image pins (`traefik` through `blackbox_exporter`) and the Patroni base are resolved from registry metadata with their index and linux/amd64 digests in the registry contract; the derived Patroni pgBackRest image, `minio`, `minio_client`, and the application image remain exact blockers. `qr-deploy validate --release` now rejects the app fixture, both MinIO blockers, the derived Patroni fixture and base, and every retired infrastructure fixture at the exact `image.digest` or `images.<key>.digest` field, so a reverted pin cannot pass silently. The sample, lab, and reference descriptors share the new pins and the render goldens are regenerated.
- The release supply chain is executable: the application image is published at the public GHCR package `ghcr.io/quant-rule/quantrule-platform` and pulled by digest; `tools/release.sh` generates an SPDX SBOM from the exact digest, gates Grype plus `cargo audit` with a strict expiring `deploy/release/cve-allowlist.json`, signs into a Sigstore `cosign.bundle` plus a `cosign save` `signed-image/`, writes an offline OCI bundle with the real bundles and saved image, and pins only the descriptor app image. The release workflow pushes a staging digest, scans it, and pushes the version tag only after the gate passes; it attaches the SBOM and scan report and records their hashes, the `pending` manual signature-bundle step, and the PLAT-008 infrastructure-fixture blocker. `qr-deploy validate/check --release` rejects the labelled sample/lab fixture, `tools/swarm.sh bootstrap/upgrade` verifies the bundle before deploy and fails closed outside the explicit lab `--allow-unverified` path, and release notes at or after `v1.5.10` require the five supply-chain fields.
- `qr-deploy check --remote docker` compares every running task's `service ps` image with the descriptor image, ignoring a stopped task and failing a foreign or missing running image. `--remote docker --runtime` runs the descriptor image's `qr-gateway --healthcheck --print` probe on the overlay, requires all seven services (`/version`, and backtest `/health`) to report the descriptor digest, and fails closed; `deploy/v3/test.sh` runs it after deploy and after restore, prints only service + digest, and marks the all-service row `Measured` only when all seven match.
- The v3 observability tier is executable: `images` requires 16 pins (adding `node_exporter`, `promtail`, and `blackbox_exporter`), Prometheus and Alertmanager must sit on distinct declared hosts, and no four units may share one host (`deploy.observability.placement`). Prometheus scrapes the seven services through `tasks.<service>:9100`, Traefik 8082, Patroni 8008 with `basic_auth.password_file`, etcd 2381, HAProxy `8404/metrics`, RabbitMQ 15692, MinIO HTTPS 9000, node_exporter, blackbox, and itself.
- 38 bounded alert rules cover the 17 HA failure rows `F01`..`F17` with a `failure_row` label; the rules use Patroni 4 `patroni_primary`/`patroni_sync_standby` and received-minus-replayed lag, MinIO v2 drive/erasure-set/cluster-health names, and add `GatewayReplicaDown`, `EtcdNodeDown`, `PostgresNoPrimaryBackend`, `MinioClusterUnhealthy`, and `SwarmManagerQuorumAtRisk`. Alertmanager has one internal `quantrule-null` receiver and no external notification. Loki keeps 30 days of Docker JSON logs from a five-label-whitelisted promtail, Grafana serves four read-only dashboards as anonymous Viewer, and Prometheus keeps 30d/20GB. `tools/observability.sh` copies, starts, waits, verifies, and writes `quantrule_swarm_managers_ready` from `docker node ls`; no container socket is added.
- `qr-deploy check` adds 28 Docker-free observability rows: placement, the four units, per-host agents, 14 scrape jobs and their auth/TLS, 38 rules and the 17-row HA matrix, the null receiver, Loki/promtail/blackbox, Grafana provisioning/dashboards, the manifest, 50m×5 logging, internal Traefik/HAProxy metrics, and the Docker-socket/port boundaries. The `ha` tier starts the tier, proves `GatewaySyntheticDown` with a promtool rule unit, and asserts `SwarmManagerQuorumAtRisk` and `GatewayReplicaDown` fire and resolve during the existing reversible phases; `--skip-observability` leaves the row `Unverified`.
- The runtime publishes `quantrule_leader_term` from the evidence leadership, and evidence publishes `quantrule_runs_missing_digest`; the verify-age textfile is opt-in and its rule stays dormant without it.
- Traefik exposes internal metrics on 8082 (never published), HAProxy serves native metrics on the existing 8404 stats listener, MinIO sets `MINIO_PROMETHEUS_AUTH_TYPE=public` on the overlay, and app/infra units use `json-file` 50m×5 rotation.
- The v3 MinIO tier is executable: four nodes × one drive at EC:2 (lab 3 × 2 at EC:3) behind a health-checked HAProxy `minio:9000` TCP front door; `minio-<host>` nodes carry TLS-only 9000 and no console or published port. `stateful.minio.parity` is `auto` or `EC:<n>` and must exceed the largest per-node drive count so one node loss keeps the write quorum.
- `minio_root_user` and `minio_root_password` are required `minio`-scope stateful files copied only to MinIO hosts; the app `object_store_access_key` is the dedicated `qr_app` user, and `images.minio_client` runs the one-shot `mc`. The object bootstrap creates `quantrule`, enables versioning, recreates the bucket-scoped `quantrule-app` policy, adds `qr_app`, and proves put/get/delete.
- `qr-deploy check` adds the MinIO rows: the exact `MINIO_VOLUMES`/`EC:N`/browser/root `_FILE`/region config, the layout and write-quorum rule after one node loss (including refusal of `[2,1,1]`), the unique unit key/hostname/alias and `/certs` wrapper with no published 9001, the HAProxy `minio`/9000 health-checked frontend and shutdown-sessions, the manifest host selector/modes/SANs, the app `https://minio:9000`/`_FILE`/`qr_app` path with `object_replication: false`, and the MinIO leaf SAN/expiry. The rows stay Docker-free and read `--out`/`QR_DEPLOY_OUT`.
- The `ha` tier adds the MinIO node-loss phase: it writes a `qr_app` probe through `https://minio:9000` and records its SHA-256, stops one node whose loss leaves the EC:3 write quorum with `docker stop`, records the reduced `mc admin info` and re-reads the probe hash, starts the node, runs a bounded `mc admin heal -r qr/quantrule`, waits for zero healing, and re-reads the probe. Evidence is value-free `Simulated HA`; `--skip-object` leaves the row `Unverified`, the end-to-end digest is `Measured` only after `tools/verify.sh` (otherwise `Unverified`/`Blocked`), and `Real HA` remains HA-014.
- `backup.object_replication` must be false in v1.5.10; PLAT-005 owns local erasure/versioning, and HA-013 owns off-host/archive copies, restore drills, and any second-site replication. No object lock is added.
- The v3 queue tier is executable: three RabbitMQ brokers use short names (`rabbit@rabbitmq-<host>`), classic peer discovery, `pause_minority`, TLS-only 5671, `default_queue_type = quorum`, a 5 GiB disk alarm, a 60% memory high-watermark, JSON console logs, and `rabbitmq_prometheus` on 15692. A TCP `rabbitmq:5671` frontend on the HAProxy pair is health-checked; the shared `rabbitmq` alias is no longer on a broker.
- `stateful.rabbitmq.disk_free_limit_mib` (default 5120) and `memory_high_watermark_percent` (default 60) are validated; the broker list must be odd and at least three. `queue_url` must name `qr_queue`, the shared `rabbitmq` host, the `%2f` vhost, and port 5671.
- A required `rabbitmq_erlang_cookie` stateful secret (32+ URL-safe characters, distinct) is copied only to the brokers and installed as `.erlang.cookie` owner `rabbitmq` mode 600. The stateful manifest now carries a per-entry `hosts` selector, so the broker key, cookie, config, and queue PKI never reach a database host.
- The RabbitMQ boot order seeds the first broker, waits for `rabbitmq-diagnostics -q ping` and `rabbitmqctl await_startup`, then starts the other two. `tools/stateful.sh wait` checks three running nodes and no alarms; `queue-bootstrap` creates the app user, vhost, and permissions from `queue_url` with the password on stdin and a hash in the command, never a password argument.
- `quantrule.deploy/v3` renders per-broker `rabbitmq-<host>.conf`, `rabbitmq-enabled_plugins`, the RabbitMQ leaf, and `PKI_EXTRA_SANS` coverage of `rabbitmq` plus every `rabbitmq-<host>`.
- `qr-deploy check` adds the queue rows: TLS-only 5671 with no plaintext/management listener, the three classic short names, `pause_minority`, quorum default, alarms, Prometheus 15692, JSON logs, the HAProxy `rabbitmq`/5671 health-checked frontend, the broker unit (hostname/node name, mounts, cookie/TLS install, no long name/shared alias/published port), the manifest per-entry `hosts`/modes, and the RabbitMQ leaf SAN/expiry through `QR_DEPLOY_OPENSSL`. The rows stay Docker-free and read `--out`/`QR_DEPLOY_OUT`.
- `tools/queue-definitions.sh` exports the four HA-005 quorum queues from a broker, strips users/permissions/topic permissions, verifies the queues, delivery limit 3, DLX/DLQ, bindings, and no `runs.*`/`stages.*` policy, and stores mode-600 `<UTC>.json` plus a value-free manifest. It verifies live or stored definitions, imports only into an empty cluster (a live `.g*` generation needs `--force`), never purges/deletes, and prunes definition files after 30 days; HA-013 owns archive/off-host copy and the empty-broker drill.
- The `ha` tier adds the queue broker-loss phase: it stops the quorum leader with `docker stop`, proves two running nodes, a new leader, all queues quorum, no alarms, and a publisher-confirmed probe consumed through `rabbitmq:5671`, restores with `docker start`, publishes again, checks the app `/health`/`/ready`, compares the digest when available, and writes scoped `Simulated HA` evidence. `--skip-queue` leaves the row `Unverified`; the end-to-end digest is `Measured` only after `tools/verify.sh` succeeds (otherwise `Unverified`) and `Real HA` remains HA-014. The lab-only `queue_probe` example publishes, drains, and consumes the durable `qr.lab.queue-probe` queue without deleting it.

- The v3 stateful tier is executable: `images.patroni` is the twelfth pinned infrastructure image at that step (`images.minio_client` is the thirteenth), `stateful.postgres.watchdog` selects `off`, `automatic`, or `required`, and `synchronous_standby` must be exactly one. The renderer writes per-host Patroni, etcd, and HAProxy configuration with strict synchronous mode, overlay aliases (`patroni-<host>`, `etcd-<host>`), archive/recovery placeholders, etcd mTLS, Patroni REST auth, HAProxy `/primary` TCP passthrough, a `postgres` alias on both edges, and no published port; only `required` maps a watchdog device.
- Four stateful secrets (`postgres_superuser_password`, `patroni_replication_password`, `patroni_rewind_password`, `patroni_rest_password`) are required, distinct, strong, and URL-safe; `secrets/manifest.json` records their `stateful` scope, `bootstrap.sh` creates only app Swarm secrets, and `tools/stateful.sh` copies the stateful files to the hosts.
- `jobs/cluster-bootstrap.sh` creates the four databases and eight roles before `db-bootstrap.sh` and `migrate.sh`; `bootstrap.sh --network-only` creates or validates the overlay and exits before secrets, labels, jobs, or stack; `tools/stateful.sh` renders, copies, starts etcd -> Patroni -> HAProxy, and waits for quorum, leader, sync standby, and a primary psql. `deploy/v3/deploy.lab.json` is the three-VM `lab-single-host` fixture.
- `qr-deploy check` adds the stateful rows: Patroni strict sync/rewind/archive/TLS/pg_hba/aliases/REST/watchdog, three-member etcd mTLS and metrics, HAProxy `/primary`/`servers`/`shutdown-sessions`/overlay stats, the manifest SANs and modes, and the Postgres/etcd certificate SANs through `QR_DEPLOY_OPENSSL`; `--out` or `QR_DEPLOY_OUT` reads the rendered tree, and a missing `openssl` is a failed `limited` row.
- The `ha` tier defaults to `deploy/v3/deploy.lab.json` and adds the database phase: marker and LSN baseline, a `docker pause` of the Patroni primary with the watchdog off, a new leader and sync standby with measured RTO, a second write through `postgres`, digest/LSN comparison, a one-HAProxy pause whose control dials the surviving edge with `PGHOSTADDR` while keeping `verify-full`, the 8404/5432/8080/9000 negative controls, the rejoin (pg_rewind/reinit), and a value-free evidence JSON. `--skip-database` leaves the row `Unverified`; a three-VM lab is `Simulated HA`, never `Real HA`.

- `qr-deploy` reads the closed `quantrule.deploy/v3` schema and validates the Swarm HA placement, 443-only ingress, failure domains, stateful quorum, TLS endpoints, digest pins, and `secrets.files`; v2 parsing, rendering, checking, and printed output are unchanged.
- The v3 ingress adds `ingress.vip` and `ingress.interface` (default `eth0`), a checked-in `deploy/v3/traefik.yml`, a rendered `traefik-dynamic.yml`, per-edge `keepalived-<host>.conf`, and a pinned keepalived unit on each edge host. Traefik has one 443 entrypoint with no port 80, no dashboard or public metrics, TLS 1.2+, 900 s timeouts, a 512 MiB body limit, HSTS one year without preload, nosniff, no-referrer, and `Server` removed. Cert mode mounts the certificate and key at `/etc/traefik/certs/`; there is no writable ACME state. The `acme` variant is reserved for the future path and is refused by validation with `deploy.ingress.tls` until that path lands.
- `qr-deploy check` adds the PLAT-002 ingress rows: static/dynamic/keepalived configuration, certificate file mode plus a `CertificateQuery` SAN/30-day check (`QR_DEPLOY_OPENSSL`), HTTPS response headers, port-80 closure, the four remote ingress mounts, and a `limited` VIP/firewall row. The shell gains `QUANTRULE_CA_CERT` for the private CA, `tools/verify.sh` gains `--cacert`/`QUANTRULE_CA_CERT`/`CURL_CA_BUNDLE`, and `deploy/v3/test.sh` gains a VIP-holder drain, a bounded 1 Hz `/health` probe, negative controls, `QR_SWARM_CACERT`, and `Simulated HA`/`UNVERIFIED` evidence.
- The v3 `bootstrap.sh` creates `quantrule_traefik` and `quantrule_traefik_dynamic` from the rendered static and dynamic files with the `quantrule.source_sha256` drift label before deploying the stack; a changed file stops the run, and cert mode still creates the ingress cert config and key secret.
- `quantrule.deploy/v3` now declares `swarm.managers` (three odd, distinct, declared hosts), places four MinIO nodes with one drive each in four failure domains, and renders service `/health` checks plus a health-gated rolling update. The reference topology uses `stop-first` because it has no spare slot; `start-first` is selected only when one exists.
- The generated `bootstrap.sh` applies the exact `quantrule.host`, `.domain`, `.profile`, `.deploy`, `quantrule.<service>` and `quantrule.ingress` labels, resolves a host by label then hostname then unique address, refuses ambiguity, a drained node, a foreign deployment, or a changed secret/config file (by its `quantrule.source_sha256` label), runs the database bootstrap and migrations before the stack, and waits for the pinned image and the one 443 port. Rotation remains a new object name plus a rolling update.
- The checked-in `tools/swarm.sh` wrapper exposes `render`, `validate`, `bootstrap`, `status`, `upgrade`, `rollback`, and `verify`; `upgrade` snapshots the previous stack before rendering and `rollback` redeploys it without removing the stack, volumes, secrets, or configs. `make swarm-*` targets call the same script; `make up` is unchanged.
- `qr-deploy render --target swarm|infra|all` writes the seven-service stack, the pinned per-host Patroni/etcd/HAProxy/RabbitMQ/MinIO/observability skeletons, ordered owner jobs, mode-600 secret and CA copies, and a deterministic `render.json`; `qr-deploy check` validates the local files and placement and probes the one HTTPS ingress.
- `qr-deploy check --remote docker` reads the live Swarm through a read-only Docker CLI seam and reports the local state and odd manager count, node roles/availability/labels, encrypted attachable overlay, service replicas and pinned image, one 443 host-mode port with no app port, task errors, and a limited health row; `--overlay` adds the overlay facts and a limited DNS/route row. The default check stays Docker-free, `QR_DEPLOY_DOCKER` selects the executable, and no row prints an environment value, secret/config payload, token, or full inspect body. Fake-Docker fixtures cover a healthy swarm, a missing service, a wrong replica or image, a second published port, an unencrypted overlay, a missing label, a manager count below three, and a command error.
- The opt-in `ha` test tier (`tools/test_tiers.sh ha`, `make test-ha`) runs `deploy/v3/test.sh`: `--plan` is Docker-free, a real run deploys the v3 stack, drains one worker, stops one manager on a distinct host, and verifies quorum, gateway/ingress delivery, the one 443 port, the pinned digest, a `tools/verify.sh` run digest, and surviving stateful containers and bind mounts. It requires `--confirm` for the loss phase, never removes a stack/volume/secret/config/node/service, and prints `UNVERIFIED` instead of a pass when the preflight is not met. The test-tier contract is now five tiers; three VMs on one host are `Simulated HA`, and `Real HA` remains HA-014.
- The image entrypoint resolves an unspecified internal bind to the Swarm task address and fails closed when no private address resolves. The deployment contract, manual chapter 15, and the token-rotation exception are added.
- PostgreSQL, RabbitMQ and MinIO now use TLS in the Compose and v2 multi-host profiles. `QR_DATABASE_TLS_CA_PATH` requires `sslmode=verify-full`, `QR_QUEUE_TLS_CA_PATH` requires `amqps://`, and `QR_OBJECT_STORE_TLS_CA_PATH` requires `https://`; a missing CA or a handshake failure fails closed with no plaintext fallback. `tools/pki.sh` and `make pki` create the offline-root/intermediate/180-day-leaf bundle, `pki-init` stages the key for the stock non-root services, and `make compose-check`, CI and `tools/remote.sh` create a disposable PKI. Internal HTTP, mTLS and client certificates remain deferred to HA-012; the residual risk is recorded.
- Every application secret now arrives as a `*_FILE` value naming an absolute, mode-600 file: `QR_DATABASE_URL_FILE`, `QR_DATABASE_OWNER_URL_FILE`, `QR_QUEUE_URL_FILE`, `QR_BEARER_TOKEN_FILE`, `QR_OBJECT_STORE_ACCESS_KEY_FILE` and `QR_OBJECT_STORE_SECRET_KEY_FILE`. A plain secret variable, both sources together, a relative/missing/oversized file, invalid UTF-8, NUL, an empty value or surrounding whitespace fails startup without printing the value; a database- or queue-owning service without its file fails closed.
- `make secrets` creates the local `secrets/` directory (mode 700, files 600) with random infrastructure passwords and the per-service secret files; `make up` depends on it and reuses existing values, `FORCE=1` rotates deliberately. `make compose-check` validates both Compose files with disposable secrets. The image entrypoint stages the mounted files for UID 10001 and drops privileges; no service binary runs as root.
- `qr-deploy render` writes `env/secrets/` at mode 700 with one mode-600 file per secret and renders `_FILE` keys; the multi-host role files mount them at `/run/secrets`.
- The gateway re-reads `QR_BEARER_TOKEN_FILE` every `QR_TOKEN_RELOAD_SECONDS` (default 5) and on `SIGHUP`, swaps one immutable snapshot, keeps the last good token on an invalid file, and counts `quantrule_auth_reload_failures_total{reason}` with `quantrule_auth_token_age_seconds`. A file present but invalid at startup fails closed.
- The shell accepts `QUANTRULE_TOKEN_FILE` in addition to `QUANTRULE_TOKEN` and `--token`.
- The shell and browser retry only GET reads with a bounded, jitter-free budget: 3 attempts, a 200 ms base, factor four, a 5 s cap and a 15 s deadline in the shell, and 3 attempts, a 250 ms base, factor four and a 4 s cap in the browser, on a transport error, 408, 429, 502, 503 or 504. Mutations, uploads, invalid responses and 401/403/404 stay single-attempt. The shell prints `cannot reach the gateway after N attempts` without a URL, token, or body; the browser shows one reconnect banner. Retries are client-local and do not change server idempotency or run identity.
- SIGTERM starts a real drain: `quantrule_ready=0` and `quantrule_draining=1` immediately, `/ready` answers `503 draining` without probing, `/health` stays live, the HTTP server waits `QR_DRAIN_TIMEOUT_HTTP` (20 s) and a worker `QR_DRAIN_TIMEOUT_WORK` (25 s), and the deadline exits `0` with `drain.deadline_exceeded`. Compose keeps a `40s` stop grace period and the image declares `STOPSIGNAL SIGTERM`.
- Every service serves `/ready`; the gateway probes each upstream `/ready` instead of `/health`, and the backtest worker gains an internal `/health`, `/ready` and `/metrics` listener.
- An evidence drain stops the leader consumer, outbox, reconcile, retention and leader election, releases the lease for immediate standby takeover, and never marks an in-flight run failed; the worker leaves an aborted run `running` with its lease for expiry recovery.
- `quantrule_runtime::retry` adds the bounded deterministic policy (3 attempts, 200 ms base, factor 4, 5 s maximum, 15 s deadline) for audited idempotent GETs and the two dataset-reference writes only; claims, computes, signal creates, stage creates, decisions, cancels and streaming bodies stay single-attempt.
- A queue consumer error reconnects in-process with 1–30 s backoff before the container restarts, and a shutdown during the backoff is a clean stop.
- The internal registry adds `quantrule_http_retries_total`, `quantrule_consumer_reconnects_total`, `quantrule_queue_depth`, `quantrule_workers`, `quantrule_runs_total`, `quantrule_stages_total`, `quantrule_leader` and `quantrule_outbox_pending`.
- The runtime publishes a deterministic in-house Prometheus registry on an internal `QR_METRICS_BIND` listener for all seven services: build, process start, readiness, draining, dependency, HTTP counter, duration histogram, and in-flight families. Families and label sets are sorted; route labels come from the axum route template, never a raw path or identifier.
- The gateway, data, model, evidence, simulation, and strategy routers gain request middleware that validates or mints `x-request-id`, accepts a valid W3C `traceparent`, opens one request span, and logs one completion event with method, route, status and duration. The gateway forwards only the two identifiers and returns `x-request-id`.
- JSON logs are the server default through `QR_LOG_FORMAT=json` (with `text` as the local-debugging opt-in); `QR_LOG` sets the filter, the process identity is added to every record, and URL userinfo, `Bearer` values and `password=` values are redacted.
- Compose sets JSON logs and the internal metrics bind on the private network, publishes no metrics port, and adds no Prometheus service (PLAT-006 owns it).
- `docs/architecture/observability.md` records the metric, log, identifier, internal-listener and non-goal contract; the manual and a runtime-observability tutorial show the operator commands.
- The command shell and browser surface the research artifact layer additively: `pack create/list/show/validate/freeze/retire/fetch`, `signal create/list/show/fetch`, and `run lineage`; the 49 earlier command contracts keep their name, arguments, output fields, errors and renderer.
- The gateway exposes `POST /signals` through the optional strategy service (`503 service.unavailable` when absent), `GET /signals`, `GET /signals/{id}`, `GET /signals/{id}/bytes`, and `GET /runs/{id}/lineage`; signal reads go to data, lineage to evidence, and the gateway decodes neither.
- The data service serves public signal aliases with profile scope, a fixed signal kind, a content ETag, and hash verification; the evidence service serves the public lineage read with the existing run-visibility rule.
- The browser adds a Packs screen with Packs and Signals tabs (list, filter, create, lifecycle, verified download, signal metadata and create) and a lineage block on run detail; a missing lineage is an empty state.
- `SignalRequest` and `SignalResponse` move to `quantrule-api`; `quantrule-service-api` re-exports them with identical wire bytes so the shell and browser name the public contract without a service crate.
- The pre-change command contracts and parity requests are pinned in `tests/fixtures/command-surface/help-49.json` and `tests/fixtures/client-parity/view-49.json`.
- `qr-governance gate plan` and `tools/gate.sh --changed` classify a change as docs, governance, web, or full; engine/shared changes, `main`, and releases keep the full gate.
- Historical research programs carry `retired` and are refused by `research batch` and `research cell`.
- ADR-RA accepts the research artifact layer, model artifact input, strategy/portfolio/execution packs, signal artifacts and the seventh strategy service.
- The research artifact pack envelope and strategy-pack schema validate a closed JSON contract, hash canonical bytes, reject duplicate name/version identities, and enforce the draft, validated, frozen and retired lifecycle.
- The portfolio policy pack schema validates sizing, per-trade risk, exposure, maximum positions, drawdown action, a deterministic rebalance rule and ordered declarative constraints; it shares the pack identity and lifecycle and rejects account cash, currency and statistical fields.
- The execution-simulation pack schema validates the fill timeframe, market-next-open order and stop-first tie rule, fee and slippage, commission, funding, zero-volume and end-of-data policy; it shares the pack identity and lifecycle and rejects broker, venue, routing and statistical fields.
- `quantrule.run/v5` references the model artifact, strategy pack, signal artifact, portfolio policy pack and execution-simulation pack by id and hash; a supplied reference resolver verifies every content hash, rejects a missing, mismatched or wrong-kind object, and materializes the strategy, execution and portfolio configurations.
- Every v5 pack and signal hash enters the config hash and therefore the run identity; the `RunId` formula is unchanged, the v4 config hash is unchanged, and a v5 fold or signal run records its references in the backtest manifest and provenance.
- ADR-HA accepts the Swarm HA profile, one Patroni cluster with four logical databases, quorum queues, distributed MinIO and the `quantrule.deploy/v3` descriptor.
- The `v1.6.0` execution plan, issue tree, research-artifacts architecture and HA architecture are recorded as the plan of record.
- The local and multi-host stacks use four logical PostgreSQL databases (`qr_gateway`, `qr_catalog`, `qr_evidence`, `qr_simulation`), each with a per-service owner role that migrates and an application role with DML only.
- `deploy/postgres/bootstrap.sh` and the one-shot `db-bootstrap` service create the four databases and eight roles idempotently; four one-shot `<service>-migrate` jobs run the service binary with `--migrate-only` and hold the owner URL.
- The schema-migration contract is recorded in `docs/architecture/migrations.md`: forward-only ledgers, one owner per database, expand/contract release order, checksum pinning, rollback compatibility, and the four-job order.
- `deploy/postgres/migration-ledger.json` pins every ledger version and SQL checksum; a fast test refuses a reordered ledger, an edited migration body, or a database-owning service without its `--migrate-only` entry point.
- The operator runbook covers a failed migration, a stopped migration job, and a rollback to the previous image digest while the old stack stays available.
- RabbitMQ run, evidence, and stage queues are durable quorum queues with a three-redelivery limit, a dead-letter exchange, a quorum dead-letter queue, and generated names (`QR_QUEUE_GENERATION`, default 1); a failed handler rejects so delivery-limit exhaustion is observable in the DLQ.
- The operator runbook, manual, and deployment docs document queue-generation retirement and the separate definitions backup/restore, which records topology but not messages.
- The evidence database adds `runs.outbox` (migration 18): a run row and its `run.requested` or `run.computed` notification commit in one transaction, and a publisher reconciles and drains the intents so a broker outage cannot lose a queued run.
- The evidence database adds `runs.dataset_reference_releases` (migration 18): an erase records the dataset-reference release in the same transaction as the consumer delete, and a reconciler retries the data-service call until it is confirmed.
- `docs/architecture/cross-database-consistency.md` records the outbox, reference, reconciliation, and tombstone contract, and the failure matrix for a crash after commit, a duplicate publish, a restart, and an erase.
- The evidence run row carries a per-run lease (`lease_holder`, `lease_term`, `lease_expires_at`, migration 19); a claim records a monotonic term, the worker renews the lease every 20 s from a control-plane task, and `computed`, `complete`, and `fail` carry the term so evidence refuses a stale worker.
- The data service owns a persistent research pack registry in the `catalog` schema (migration 7): a profile-scoped metadata and identity row, append-only validation records and lifecycle events, and an object key, hash and size. The object store is the single byte authority under `packs/<hash>`; registration writes the object first and commits the row second.
- The pack registry serves additive `/catalog/packs` routes for create, list, show, validate, freeze, retire and content-addressed byte fetch, plus service-to-service show and byte routes; registration is idempotent for one content hash and refuses a `(name, version)` label that names different bytes. Show, fetch, validate, freeze and retire re-read the object and verify its hash, and a missing object fails closed.
- The pack lifecycle is explicit and guarded: `draft` to `validated`, `validated` to `frozen`, and `frozen` to `retired`; freeze and retire are idempotent, a frozen pack cannot be validated again, a retired pack is never deleted, and each transition commits with its lifecycle event.
- The evidence database records a run's model, strategy, signal, portfolio and execution references with pack provenance (migration 20) through the internal lineage route; a repeated set is idempotent, a different set is refused, and the route is the run-v5 integration seam.
- The data service owns the generic computed-artifact retention seam (migration 8): content-addressed artifact rows, consumer references that protect them, and an internal retention pass that collects only unreferenced signal artifacts older than 30 days, writes a tombstone in the same transaction, and deletes only an unshared object.
- The signal artifact (`quantrule.signal-artifact/v1`) is the content-addressed output of a frozen model artifact and a signal-mode strategy pack: one row per execution bar with bar identity, availability, action, side, intent, reason and event/state evidence. A deterministic reference position handles event/state entries, the time stop, the ATR stop/target and a two-sided bracket whose side execution chooses; fold mode and giveback are refused, and execution and portfolio policy are not inputs.
- The seventh `strategy` service (`qr-strategy`) resolves a frozen model artifact and signal-mode strategy pack, refuses a fold pack before the model call, computes the signal with `quantrule_app::signal`, writes the canonical bytes directly under `artifacts/<sha256 hex>`, and registers the catalog row. It has no database, queue or config root, and makes one pack plus one model resolution per request.
- The data service accepts metadata-only artifact registration at `POST /internal/v1/artifacts/{kind}/{id}`: it re-reads the stored object, verifies its SHA-256 and byte count, and commits an idempotent `catalog.artifacts` row. A missing or mismatched object publishes no row; the existing 64 MiB body PUT route is unchanged.
- The internal contracts add `quantrule.signal-request/v1`, the signal response, metadata-only artifact registration, `ModelBundleManifest::artifact_id`, the `PackClient` and `ArtifactClient` runtime seams, and the `signal.invalid` error code. `ModelBundle::from_files` assembles a bundle from verified object bytes without a temporary directory.
- The single-host Compose stack starts seven services and ten long-running containers. `Service::Strategy` and the optional `QR_STRATEGY_URL` let the gateway probe the strategy service only when it is configured; the v2 multi-host profile remains six services and the v3 Swarm profile places all seven.
- `deploy/postgres/migration-ledger.json` pins catalog migrations 7, 8 and 9 and evidence migrations 20 and 21; the composed Postgres tier runs the pack, artifact, lineage, leader and outbox conformance suites.
- The simulation database adds migration 16: a decision-completeness constraint and a trigger that refuse a changed or cleared decision. The repository locks the run row for mark, check, decision, and erase transactions, so two simulation replicas cannot corrupt the mark set or overwrite a decision.
- The simulation service supports two replicas only through the HA-008 row-lock concurrency contract; the v2 multi-host profile remains single-instance.
- The evidence database adds `runs.leader_lease` (migration 21): one row carries the finalizer holder, a monotonic term and a database-time expiry. Acquisition swaps an expired row for a new term, renewal keeps the term, and a standby takes over after expiry.
- Only the evidence leader consumes `run.computed`; both replicas serve reads. A leader loss drops the consumer, the standby acquires a higher term, and the outbox re-arms the unfinished run.
- `complete` and `fail_finalization` lock `runs.leader_lease` and require the live leader term as well as the run-attempt term, so a stale leader cannot write a terminal state, a duplicate delivery is a lookup, and one run record and one canonical digest remain.
- The data service supports two replicas through the HA-007 active/active contract: content-addressed upload uses a database-backed object guard and `put_if_absent`, the `(profile_id, data_version)` row is inserted with `ON CONFLICT DO NOTHING`, and a retry returns the stored row and the same `data_version`.
- Pack and artifact registration return whether the row was created, so two replicas answer one duplicate with `201` and the other with `200` instead of racing a separate existence check.
- Catalog migration 9 indexes `datasets.object_key` and `artifacts.object_key` for the erase guard and artifact-sharing checks; the migration is pinned in `deploy/postgres/migration-ledger.json`.
- `docs/architecture/data-active-active.md` records the files the data service owns, the upload/erase interleavings, and the v2 placement boundary.

### Changed

- The runtime and web-builder bases are pinned by digest (`debian:trixie-slim@sha256:8aa5a7bf…` and `oven/bun:1.4.2@sha256:9114c058…`), so the release scan and the image content use the reviewed package set. The runtime no longer installs `curl` or a CA package; the gateway's `--healthcheck` mode serves the probes.
- The v1.6.0 execution plan is re-baselined to the 46-leaf board: the original 65 IDs are mapped, the intermediate release train is collapsed to `v1.5.3` + `v1.6.0`, the verification table records the 2026-11-25 lab evidence and the remaining gaps, and `AGENTS.md` now states the seven-service architecture and the `quantrule-strategy-service` crate.
- The HA-014 matrix records HA-08, HA-10, HA-12, HA-14, and HA-15 as `Simulated HA` from the 2026-11-25 single-machine lab: database RTO 30 s, RabbitMQ RTO 7 s, and MinIO 4 of 6 drives during the node loss, all with the canonical digest unchanged. Observability, chaos, and DR remain `Unverified`, and `Real HA` is not claimed.
- The `ha` lab reports per-phase results and a summary; it no longer prints an end-to-end `PASS` while PLAT-005 MinIO is unconfigured. The RabbitMQ phase is scoped `Simulated HA`; `--skip-queue` leaves it `Unverified`.
- The four stateful secrets are now five; `rabbitmq_erlang_cookie` joins the Patroni passwords and remains excluded from app Swarm secrets.
- `backtest` and `evidence` render `restart_policy: any` without a maximum attempt because they consume the queue; the other services keep the bounded `on-failure` policy. The readiness gap during a reconnect is deliberate and documented.
- `tools/stateful.sh` copies by manifest `hosts`, creates `/srv/quantrule/rabbitmq/{data,definitions,conf.d}` only on brokers, and includes RabbitMQ in `start`, `wait`, and `status`.
- The v3 sample now uses a private-CA `tls: cert` ingress with a VIP and a keepalived edge unit; the bootstrap no longer only checks for `quantrule_traefik`, and the edge infra files include the keepalived unit. The ingress contract is `docs/config/2026-11-23/ingress.md`.
- Runtime logs default to one JSON object per line; `QR_LOG_FORMAT=text` is the explicit local-debugging switch, and the driver crates stay at `warn` unless `QR_LOG` names them. Request and trace ids are observability data only and never enter an artifact or the canonical digest.
- The command surface grows to 61 commands; `help`, the README and manual command tables, the Help screen badge, and the command-surface registry list the new commands while every earlier row stays byte-identical.
- `docs/architecture/http-api.md`, `research-artifacts.md`, the pack and signal contracts, the client and architecture indexes, the manual and the multi-host guide describe the public signal routes, the Packs screen, run lineage, and the v2 signal-create gap.
- A simulation decision is terminal: the first decision wins and every later decision, including an identical retry, returns `simulation.locked`. A duplicate mark identity remains an idempotent upsert that keeps its stored id and creation time.
- Queue names now end in `.g<generation>`; the pre-generation classic queues are drained or retired by the operator instead of being redeclared with new arguments.
- A failed handler uses `basic.reject` rather than `basic.nack`, because RabbitMQ 4.3 and later count only a rejected delivery toward the quorum delivery limit.
- The multi-host renderer writes `QR_QUEUE_GENERATION=1`, and the composed queue check verifies the quorum type, delivery limit, dead-letter bindings, and generated names.
- `run submit` is accepted when the run row and its outbox intent commit; a broker that is down delays the notification instead of returning `503 queue.unavailable`, and a repeated submission republishes the queued run while returning the same run record.
- A run claim is lease-based: a queued run is claimable, a running run only when its lease is absent, expired, or continued by the same holder, and a live lease is never stolen. Cancellation increments the term and clears the lease; a terminal run releases it.
- Evidence finalisation is leader-only: a standby does not consume `run.computed`, and a finalisation that loses the lease is refused instead of acknowledging the delivery.
- A run erase releases its dataset reference from the committed tombstone rather than a best-effort call, so a crash between the databases leaves a retry instead of a reference that blocks the dataset forever.
- Each database-owning service receives only its own `QR_DATABASE_URL_FILE` and `QR_MIGRATE=0`; model and backtest receive no database URL. The long-running process never receives `QR_DATABASE_OWNER_URL_FILE`, so a compromised service cannot reconnect with DDL rights.
- The S3 adapter builds its client from the two file credentials and no longer calls `aws_config::defaults()`; `AWS_ACCESS_KEY_ID`, `AWS_SECRET_ACCESS_KEY` and the shared AWS config are not a second secret reader. `QR_OBJECT_STORE_URL` rejects userinfo.
- `tools/remote.sh` writes the gateway token file instead of exporting it, and `tools/token.sh --out` writes a mode-600 token. The shell reads its own `QUANTRULE_TOKEN_FILE`, never the gateway's mounted file.
- An existing local volume created with the documented `quantrule` store passwords keeps them. Export `QR_POSTGRES_PASSWORD`, `QR_RABBITMQ_PASSWORD` and `QR_OBJECT_STORE_PASSWORD` with the old values before the first `make secrets`, or reset the disposable stack with `make reset`.
- A rollback starts the previous image without its migration job: the runner refuses a database ahead of the binary, and the previous image must tolerate the expanded schema.
- No role is granted connect on another service's database.
- The multi-host `qr-deploy render` derives the four application URLs, the four migration owner URLs, and the eight role names from the v2 Postgres endpoint, so v2 remains readable.

- The pull-request CI gate is scope-aware: docs, governance, and web scopes skip Rust or web work they cannot observe, and a `gate` aggregator fails when a needed job failed or was wrongly skipped.
- The policy is now “No Python” repository-wide; current docs, the manual, the registry, and the verification evidence name `qr-governance` checkers instead of the deleted Python scripts.

### Security

- `make up` now binds the unauthenticated local gateway to `127.0.0.1:8080` only. `make remote` binds `0.0.0.0:8080` (or the address in `QR_GATEWAY_BIND`) and keeps the bearer gate, so a laptop on a shared network no longer exposes the API without a token by default.
- A plain secret environment variable is refused in the server profile, so `docker inspect` and `/proc/<pid>/environ` never carry a DSN, queue URL, token or S3 key. An invalid token file cannot silently disable gateway authentication.
- The private CA and server keys are Git-ignored and a `private-keys` governance checker refuses a committed key file or PEM private-key block. PostgreSQL and RabbitMQ do not request client certificates; a compromised overlay host can still impersonate a service over plaintext internal HTTP, as recorded in the TLS contract.

### Fixed

- The release workflow's post-push stack check now expects the ten long-running containers of the v1.6.0 default stack (seven services plus Postgres, MinIO, and RabbitMQ), not the nine-container v1.5.x count.
- The runtime image no longer carries `curl` or a system CA package. The gateway binary's `--healthcheck` mode now serves the Compose, Swarm, and `qr-deploy --runtime` probes, and `--print` returns the response body for the digest check; the image scan no longer reports the Critical curl CVEs. The private CA is mounted at `/run/pki` as before.
- The release scan now parses a RustSec CVSS v3.1 vector string and computes its base score, so a Critical advisory is still classified as Critical and the CVE gate no longer aborts with `Cannot iterate over string` when an advisory carries a CVSS vector.
- `quantrule-runtime` now enables only the AWS S3 client's modern `default-https-client` path, so the unused legacy rustls 0.21/hyper 0.14 graph is no longer resolved, and `url` is 2.5.9. The cargo audit gate has no remaining advisory and no allowlist entry is added.
- The release image now starts as root like the local image, so `quantrule-entry` can stage the file-backed secrets for UID 10001 and then drop privileges; the previous `USER 10001` left every migration job unable to read its owner URL.
- The release workflow now runs `tools/pki.sh` before the composed suite, so `pki-init` has the PostgreSQL, RabbitMQ, and MinIO certificates it stages and the snapshot/release image gate can complete.
- `tools/release.sh install-tools` no longer fails at exit with `temporary: unbound variable`; the EXIT trap now expands the temporary directory path before the function's local scope ends, so the release workflow can install cosign, syft, and grype.
- A Compose restore now keeps the dump's owner and ACL entries, so the four `qr_*_owner` roles still own the restored tables and the app roles keep their DML grants; the migration jobs and services can use the restored rows instead of failing with `permission denied`. `pg_restore --clean --if-exists` also replaces the empty schemas a fresh `db-bootstrap` leaves, so a restore into a freshly bootstrapped stack no longer fails on `schema already exists`.
- The backup round-trip test now restores into that freshly bootstrapped target, compares the current tables (the removed `catalog.profiles` table is gone), and proves the restored migration ledger and app grants survive.
- A migration-only process now validates `QR_DATABASE_OWNER_URL_FILE` against the TLS CA instead of the absent application URL, so `make up` can complete the four migration jobs with the documented TLS secrets.
- The four owner migration jobs no longer receive `QR_OBJECT_STORE_TLS_CA_PATH` without an object-store URL; a migration job uses only its database URL, so `make up` reaches the services with the TLS secrets.
- The single-host v3 lab now completes observability, database, queue, object, chaos, and the in-place DR in one harness pass. The observability copy preserves the Patroni REST secret, and the manager-quorum textfile is refreshed until Docker observes the stopped manager. Chaos runs carry a unique run name so the worker and evidence-leader SIGKILL cases hit an in-flight run; the leader probe reads the overlay address, and the task loops no longer lose their stdin to SSH. The queue bootstrap decodes the URL userinfo and uses the RabbitMQ 4.4 user API. The in-place DR archives objects at the recovery point, runs the fresh backup on the current Patroni leader, forces that backup with pgBackRest's timestamp format, restores every node and service, and bounds the evidence-log read. The full pass reports `Simulated HA` for the lab and `Measured` for the DR, with the canonical digest unchanged.
- A standby service now reopens a dead control-plane queue connection on readiness and before a publish, so a broker restart no longer leaves it `503` until promotion. The rendered stack probes `/health` on the task address (backtest on its `9100` metrics listener), mounts Swarm secrets for UID 10001, emits the Traefik `security-headers` wrapper and the default certificate in dynamic configuration, and reuses a prebuilt queue probe when the deployed image has no Rust toolchain. The HA harness accepts Docker 27 replica and task output, RabbitMQ 4.4 quorum status, Patroni's `Sync Standby` role, and an empty image-declared volume; `qr-deploy check` counts running tasks from `service ps`, accepts an encrypted overlay whose option value is empty, accepts a versioned dynamic-config name at the documented target, and reports a lab-local derived Patroni image as `local-lab` instead of a release failure.
- The MinIO object-loss preflight reads the drive count at the start of the summary line, so `6 drives online` is no longer treated as empty and the object phase can reach its loss, probe, and heal checks.
- A RabbitMQ consumer no longer retries a dead `Arc<Connection>`: the reconnect loop rebuilds the connection from the stored URL and CA on the next attempt, so one broker loss no longer ends the consumer or exhausts the container restart budget.
- The stale "queues rebuild from run rows" wording is corrected: an acknowledged message survives one broker loss in a quorum queue; rebuilding from rows is the lost-queue/DR path.
- Two concurrent identical dataset uploads now produce one catalog row and one content-addressed object; the loser of the unique-key race returns the winner's row instead of failing. A failed object write still publishes no row.
- Dataset reference register, release, and erase now lock the dataset row in Postgres, so two replicas cannot lose a reference, double-count one, or erase a dataset whose reference committed first.
- A concurrent erase and upload of the same content are serialised by the database object guard and a post-commit reference recheck, so a published row cannot point at deleted bytes.
- Concurrent simulation marks and the terminal decision no longer race: a mark that loses to a decision is refused instead of inserted, an erase takes the same run lock as a decision, and a failed mark transaction leaves no mark and no status change.
- The run outbox now re-arms a `running` run without a digest as `run.requested`; a startup reconciliation names every unfinished run even after its worker or delivery was lost, while a terminal run still deletes its intents and a retry cannot create a second run record.
- A running run whose worker died is reclaimed after its lease expires and a stale term is refused, so a rebuilt queue recovers the run without a partial artifact set or a duplicate run record.

## [1.5.2] - 2026-11-21

### Fixed

- The in-process fixture server makes each accepted socket blocking before the first read. On Windows an accepted socket could inherit the listener's non-blocking flag, the first read returned no data, and the client aborted with `os error 10053`. v1.5.0 and v1.5.1 are withdrawn because that gate failed; v1.5.2 carries the same feature scope.

## [1.5.1] - 2026-11-21

### Fixed

- The release CLI gate keeps its in-process fixture server alive after a peer vanishes and closes each response stream cleanly, so the Windows job no longer aborts with `os error 10053`. v1.5.0 is withdrawn because that gate failed; v1.5.1 carries the same feature scope.

## [1.5.0] - 2026-11-21

### Added

- `qr-governance` is the Rust repository tool for the checker gate, verification matrices, labels, worktrees, improvement records, and research programs.
- `main` publishes a `release-binaries-<sha>` artifact with a SHA-256 manifest; the release assembles the thin image from that exact commit and downloads the same artifact at tag time.

### Removed

- Retire the Tauri desktop shell, supervisor, AppImage, NSIS, and every installer.
- Retire the embedded desktop profile: SQLite, `rusqlite`, the filesystem CAS, and the in-process queue.
- Remove the desktop release job, artifacts, and publish dependency; releases publish the image and note only.
- Remove `apps/desktop-shell`, `tools/check_schema_prefixes.py`, and `tools/parity_desktop.sh`.
- Retire the historical Python research stack (`tools/research/`): the M2.x–M4.x runners, coverage checker, grid builders, edge diagnostics, and tests. Current research commands are `qr-governance research ...`; the committed configs and Git history are the record.
- Retire the historical Python improvement stack (`tools/improvement/`): the shared `common.py`, confidence, claim, count, matrix, and SR2 audit scripts, and their tests. Current improvement commands are `qr-governance improvement ...`; the run records and Git history are the record.

### Changed

- The browser is the only GUI; the headless `quantrule` CLI remains the agent client.
- Windows and Linux are the supported browser and CLI platforms; macOS is unsupported in the next release.
- The gate has 26 checkers after the desktop-only checker is removed.
- Remove every Python checker and checker test; `qr-governance check --all` is the gate and CI authority.
- Retire the Python data tooling (`tools/data/`); data-service ingestion and the committed sources are the record.
- CI no longer compiles or runs the historical research or improvement Python tests.
- The gate, CI, release, composed tier, and multi-host harness no longer invoke Python.

## [1.4.2] - 2026-11-20

### Fixed

- The packaged desktop parity smoke compares against the current canonical digest `sha256:a0372f02…`, so the packaged Linux and Windows profiles match the server profile.
- The v1.4.1 release is withdrawn because its desktop package smoke failed on the stale digest; v1.4.2 supersedes it.

## [1.4.1] - 2026-11-20

### Fixed

- The simulation Postgres list queries return `archived_at` as RFC3339 text and exclude archived runs from the active list, matching the shared row type and the SQLite store.
- The desktop shell `SHELL_VERSION` moves to 1.4.1, and the version-boundary test no longer hardcodes a version literal.
- The release recovery records the v1.4.0 workflow failure and supersedes it with v1.4.1.

## [1.4.0] - 2026-11-20

### Added

- The user manual adds chapter 13 (desktop install) and chapter 14
  (multi-host), plus an agent operator runbook with copyable prompts and
  guardrails.
- The Linux desktop install documents a user-level `.desktop` entry so
  QuantRule appears in GNOME Activities search; the Windows NSIS path is
  documented.
- Multi-host backup and restore wrappers reuse the single-host archive format
  against the infrastructure host, with an explicit application-stopped gate.
- The `multi-host` test tier runs the six services on separate container
  addresses, proves one image digest and gateway-only publication, and compares
  the canonical digest with one and two backtest workers.
- The multi-host validator now rejects public or unspecified hosts, external
  database/queue/object-store endpoints, template secrets, placeholder image
  digests, IPv6, port zero, and placements the role Compose files cannot run.
- The multi-host Compose files require `QR_BIND_IP`, set `pull_policy: never`,
  and require a healthy state in every healthcheck.
- `qr-deploy check` no longer sends the bearer token on open probes and prints
  the backtest worker as `SKIP` instead of a false success.
- The runtime redacts connection strings and the token from `Config`'s debug
  output and rechecks the internal bind at the serve boundary.
- The multi-host deployment profile adds `qr-deploy` and a
  `quantrule.deploy/v2` descriptor that validates placement, renders per-role
  env files, and checks the deployed image digest.
- HTTP services can refuse a public bind with `QR_INTERNAL_ONLY`; the
  multi-host profile sets it on the internal services.
- The browser History screen lists run, stage, research, simulation, and
  dataset records, archives them, and erases them with typed confirmation.
- The shell gains `history list`, `history archive`, and `history erase` for
  run, stage, research, simulation, and dataset records, with
  `--include-archived`, `--dry-run`, and typed confirmation.
- Evidence runs and research records can be archived, listed with
  `include_archived`, and erased after typed confirmation; succeeded runs and
  decided records refuse erase, run blobs are removed only when unreferenced,
  and current rows are reconciled into the dataset registry at startup.
- Simulation runs can be archived, listed with `include_archived`, and erased
  after typed confirmation; checked and decided runs refuse erase.
- Dataset runtime history: archive, a cross-service reference registry, and an
  erase that refuses a referenced dataset and deletes shared bytes only when the
  last catalog row is gone.
- `qr-governance history` lists, archives, and erases historical repository
  evidence with a verified manifest; it is developer tooling and is not in the
  product image.
- The model bundle publishes `simulation-<timeframe>.json` artifacts and stores
  each under `simulation/bundles/<sha256>.json`; the shell `simulation create`
  gains `--inputs`.
- The gateway's `/ready` endpoint aggregates the configured upstream services
  and returns `503` when one is down or answers under another service identity.
- RabbitMQ publishes wait for the broker's confirmation; a nack, a missing
  confirm mode, or a confirmation timeout is a failed publish.
- The composed tier runs the ignored Postgres conformance suites against a
  disposable database.

### Changed

- The shell command pipeline is split by command family into `command/parse/`,
  `command/dispatch/`, and `output/`, so a command change stays local; the
  global documentation index is now a navigation map, and status lives in the
  owning indexes.
- The research surface and improvement run have one glossary definition; the
  command and workflow lists live only in their indexes.
- The gateway's `quantrule-service-api` dependency is test-only.
- The legacy checker scans tracked and untracked non-ignored files, reducing its
  local runtime from about 61 seconds to about 4 seconds.

### Fixed

- Stage recording and stage row/blob deletion share one gate, so a concurrent
  delete waits for the record and keeps the new stage's blob.
- Determinism evidence now covers a reordered ladder and two workers on one
  run, and the checker gate has a registry meta-test plus a file-size unit test.
- The browser clears an open config detail on a profile switch, stage forms
  start empty instead of the fixture `cfg_abc`, and the packaged shell passes
  `--profile desktop` rather than inheriting the environment.
- `help` works with a malformed token, `simulation check` prints a table and
  verdict, and the parity suite exercises every command.
- The simulation tutorial uses a 1m bundle with enough bars for the default
  window and marks a bar inside the candidate zone, so the documented path
  creates windows and a mark.
- A conditional candle or ladder request with a matching `If-None-Match`
  returns `304` instead of the full CSV.
- The gateway gives uploads, artifact downloads, and model compute a 15-minute
  deadline and other proxied calls 30 seconds; a timeout is a retryable `503`.
- A non-numeric simulation chart returns the shared error envelope.
- The HTTP contract documents `created` and the `stage.*` error codes.
- The model bundle key includes the serving image identity, so a rebuilt image
  cannot reuse a bundle whose presentation bytes changed.
- Postgres and RabbitMQ are pinned by digest, and `make remote` refuses the
  local store defaults.
- The browser reports a clear secure-context error when Web Crypto or the
  clipboard is unavailable, instead of failing silently on a plain HTTP origin.
- The compose stack pins its DNS search to the stack network, so a stopped
  service name cannot resolve to a LAN host.
- A late detail response cannot replace a newer run, stage, or research
  selection in the browser.

- A run config reference is confined to the config directory: an absolute path
  or a `..` component in `run.json` is refused before the loader reads it.
- `tools/verify.sh` includes `metrics.json` in its canonical set, so the
  verifier recomputes the same digest as the service and the composed tier
  passes on a clean stack.

### Changed

- The release workflow runs the composed tier on the locally built image before
  pushing and requires a browser/tooling quality job.
- The old audit findings carry dated triage statuses; the release note names
  the audit status and `check_release_audit`/`check_audit_backlog` enforce it.
- The release workflow runs the desktop parity harness before it builds the
  desktop supervisor.
- Server artifact event, source, and stage words now come from the same registry
  values as the browser table; the label gate compares both.
- The backtest worker opens a channel per consumer with its own prefetch slot
  and starts `QR_BACKTEST_CONCURRENCY` run consumers.
- Stage retention sweeps at startup and hourly, so an expired stage no longer
  waits for an evidence restart.
- The documentation-length checker now covers `docs/README.md`.

### Fixed

- The configuration identity is one SHA-256 across the app, catalog, run
  record, and stage provenance. The old 64-bit FNV fingerprint is gone.
- The canonical digest now covers every `metrics.json`, so a metrics-only change
  cannot leave the digest unchanged.
- A model bundle names its model-input identity (data version label, model
  config, and ladder) in provenance. A strategy-only change reuses the frozen
  model artifact; the worker refuses a changed model input.
- `portfolio_holdout` excludes `COPPERCMDUSD` and `TSLAUSUSD` until a 2025
  source is admitted; the committed coverage for both ends on 2024-12-31.
- Restore now counts, drops, and round-trips all six schemas, including
  `gateway` and `stage`; a `--force` restore can no longer partially destroy a
  started stack.
- The evidence service refuses a run or stage submission when the server has no
  `QR_IMAGE_DIGEST`, instead of recording a synthetic image identity; `make up`
  records the built image id.
- Research creation rejects a run config whose data window leaves its declared
  partition, closing the `strategy_dev`/2024 and holdout leakage path.
- The Postgres run cancel is conditional on `queued`/`running`, so a concurrent
  complete cannot be overwritten by a later cancel.
- The portfolio ledger caps a fixed notional at current equity, refuses an entry
  that would make cash negative or a halted account, and marks funding at the
  charge price. The golden short fixture is unchanged; the long-entry tests use
  a funded account.
- Session VWAP no longer substitutes zero for a missing candle volume; it is
  unavailable from the first missing-volume bar for the rest of the session and
  resets at the next session. The normal-volume golden fixture is unchanged.
- A divergence RSI window is clamped to the pivot's availability bar, so it
  cannot read past the bar on which the event claims to be knowable. The model
  v4 config now refuses a window above the pivot-scale lookback. The default
  and golden fixtures are unchanged.
- A one-bar Donchian or Keltner window no longer indexes the previous bar at
  bar zero; the position events require a prior bar. The normal-window golden
  fixtures are unchanged.
- VWAP slope now subtracts the VWAP from one full window back
  (`S[t] = VWAP[t] - VWAP[t - window]`), matching the registered formula. The
  first value appears at bar `2*window - 1`, and the extended readings and
  event goldens were regenerated deliberately.
- `structure.scale` now selects the confirmed pivot scale for the structure
  readings and the lower-high/lower-low sequence events. The default `major`
  scale keeps the existing output; a `minor` scale now changes the structure
  output as the registry states.
- VWAP bands and slope publish when the ATR family is inactive, and range
  expansion no longer requires ATR; only the ATR distance stays null without
  ATR.
- The `session` indicator registers `session_vwap` as a published reading, and
  the session row contract covers it against the golden fixture.
- Event edge evidence now names an event-constructing suite that covers the
  empty, single, short, flat, zero-volume, missing-volume, equal-tie, and gap
  inputs. The checker rejects a readings-only test as event-edge evidence.
- The breakout-retest-hold event has its own golden fixture, and the extended
  indicators' edge evidence names the family tests that check their readings.
- The strategy event snapshot excludes unregistered and `diagnostic` events,
  and no longer exposes the raw model `ContextBar`. The model-bundle reader
  applies the same registry filter.
- The run loader rejects a strategy execution timeframe that differs from the
  fill timeframe, and the coupled `run submit` rejects `quantrule.run/v3`.
- The execution contract states the conservative entry-bar bracket convention:
  OHLC cannot order a pre-trigger low or high against the entry, so the bracket
  is live for the whole entry bar. A fixture with a pre-trigger low now proves
  the rule; no fill behavior changed.
- The model event batch and bounded history now include the extended events as
  well as the core batch, matching the retention contract. The retention test
  asserts both sources are present.
- The data-v3 document no longer requires the retired policy universe; the
  loader's non-empty instrument and ordered-ladder checks are the actual
  admission rules.
- Current documentation now matches the tree: the `AGENTS.md` crate and workflow
  map, the workflow and stage status, the HTTP stage routes, the config-upload
  cap, the service digest ownership, the improvement index table, and the
  `docs/README.md` length cap.

### Changed

- The documentation-length checker now covers `docs/README.md`.
- An execution plan must resolve to a same-name AI transparency log or carry a
  recorded `- AI log:` link; the execution-plan checker enforces it.

## [1.3.0] - 2026-11-17

The stage execution surface release. QuantRule now runs the model, strategy, and
portfolio engines alone for diagnosis, promotes a frozen model artifact into a
coupled run, records governed improvement evidence in the v3 research ledger,
and verifies the deployment from the Operations screen. The coupled backtest
remains the only evidence run; diagnostic stages never become a baseline. The
compiled product version is the only intended model-object delta.

### Added

- The stage resource contract and schema: `quantrule.api/v1` stage kinds,
  states, input references, artifact bundles, and provenance;
  `quantrule.stage-manifest/v1` with a computed bundle digest and
  `evidence: false`; and the evidence service's profile-scoped `stage` schema
  with Postgres and SQLite migrations and a content-addressed stage store.
- The diagnostic stage control plane: `stage.*` queue routes with id-only
  payloads, evidence submit/list/detail/artifacts/cancel/delete routes, the
  backtest worker's executor seam and cancellation boundaries, `QR_STAGE_RETENTION_DAYS`
  cleanup that never touches a run, and the gateway `/stages/*` proxy.
- The model stage vertical slice: a real `StageExecutor` that reuses the
  content-addressed model bundle byte-for-byte, verified stage artifact
  download, the `stage run model`, `stage list`, `stage show`, `stage events`,
  `stage fetch`, `stage cancel`, and `stage delete` shell commands, and the
  browser Workbench Data and Model tabs with parity coverage.
- The strategy stage vertical slice: a profile-scoped artifact lookup that
  derives the dataset from a succeeded model stage, a strategy executor that
  writes only `decisions.ndjson`, `summary.txt`, and `provenance.json`, the
  `stage run strategy` and `stage explain` shell commands, and the browser
  Workbench Strategy tab with parity and divergence coverage.
- The portfolio stage vertical slice: a profile-scoped decisions-artifact lookup,
  an executor that replays execution and portfolio into prefixed `execution/`
  and `portfolio/` bundles, the `stage run portfolio` shell command, and the
  browser Workbench Portfolio tab with parity and invariant coverage.
- Backtest promotion: `run submit --model-artifact` reuses a succeeded model
  stage, records the artifact id on the run, recomputes strategy, execution, and
  portfolio, and keeps the full-run canonical digest unchanged.
- The stage execution and evidence-boundary ADR: diagnostic stage runs are
  server-side and content-addressed, while the coupled backtest remains the only
  evidence path and canonical-digest producer.
- The Engine Execution workflow: four stage runbooks, the diagnostic/evidence
  rule, model artifact reuse, and the strategy and portfolio recompute rule.
- The Backtest workflow: the coupled evidence path from freeze and preflight
  through fetch, verify, validate, record, and reproduce.
- The End-to-End Verification workflow: the clean-stack procedure from health
  and upload through a verified canonical digest, owned by Release & Operations.
- The `docs/manual` user-manual kind and its 12-chapter skeleton; the status
  index now names the accepted model baselines and no strategy or portfolio
  baseline.
- The research-ledger schema and manifest v3: `quantrule.improvement-run/v3`
  gateway-reference pre-registrations in the evidence service, a one-time
  pipeline-run link, a one-time canonical-digest record when the run produces it,
  a one-time human decision with a note, append-only baseline and invalidation
  registries with append methods, Postgres `0016` and SQLite `0004` migrations,
  and the committed model baselines and tombstones seeded for the `default`
  profile.
- The research surface: `research create/submit/list/show/compare/decide`,
  `baseline list/show`, and `invalidation list`; evidence `/research` routes with
  the stable `research.*` error family; the gateway `/research` proxy; the
  browser Research screen with create, submit, compare, decision, baseline, and
  invalidation controls; and parity, command-surface, and client-doc coverage.
  A model-tier research run is a coupled full run, the comparison reads only
  published numbers, and an accepted decision requires a succeeded run and
  digest.
- The operations surface: `GET /operations` reports `QR_STAGE_RETENTION_DAYS`,
  whether a stage store exists, the last startup cleanup's UTC instant, removed
  stage and object counts, and an optional cleanup error; the evidence service
  keeps the shared cleanup status; the gateway proxies `/operations`; the
  browser Operations screen shows health, version, image digest, active profile,
  token presence, retention, and a run-digest verification form. The
  End-to-End Verification tutorial records `make up`, `make verify`, the expected
  two-run digest, and the composed tier.
- The user manual: twelve chapters covering the first run, data, model,
  strategy, portfolio, backtest, improvement, operations, all 46 commands, every
  browser screen and Workbench tab, the glossary, and the stable error families.
  `tools/check_manual.py` keeps the chapters, command rows, screen rows, section
  shape, and evidence labels aligned with the registry. The stage-to-backtest
  tutorial records the diagnostic-to-promoted-run journey.

### Changed

- The Improvement Run Contract now treats `quantrule.improvement-run/v3` as
  current and v2 as historical; the v3 pre-registration lives in the evidence
  service and the committed `docs/improvement/` registry remains human-owned.
- The command surface grows from 37 to 46 commands; the shell, browser, gateway,
  and evidence service expose the same research use cases.

### Fixed

- The shell's `simulation marks` usage error no longer advertises `--origin all`,
  which the parser rejects; the hint now matches `help` and the accepted values.

## [1.2.0] - 2026-11-16

The version alignment release. The product version, the current tag, the
release records, the documentation, and the course deliverables now name
`1.2.0` / `v1.2.0`. The canonical pipeline output is unchanged; the only
model-object delta is the compiled product version.

### Changed

- The workspace and its 16 lockfile entries, the web package, the desktop shell,
  the supervisor, the Tauri config, `SHELL_VERSION`, and the desktop version
  test move to `1.2.0`.
- The release index, current-tag map, README, status docs, architecture status
  index, deployment and user-journey examples, and course sources name
  `v1.2.0`; the course PDFs are rebuilt.

### Fixed

- The model-object regression oracle is regenerated for `1.2.0`. The object is
  66,022 bytes, one byte differs, and a semantic diff reports only
  `.model_version`; no reading, event, report, or canonical artifact value
  changed.

## [1.1.0] - 2026-11-16

The 1.1.0 alignment release. The existing 1.1.0 tree is published under the
corrected tag sequence, and the release history is normalized so the note
filenames, changelog headings, and current tags agree. The server platform and
the desktop package are unchanged; the browser client gains the remaining
inspection and verification surface, the composed test tier and the release
checks land, and the missing-volume and artifact-verification fixes are
included. No model, strategy, execution, or portfolio behavior changed.

### Added

- The browser client reaches the full shell surface: it inspects candles,
  timeframe ladders, and event batches, verifies a run's recorded digest, and
  downloads an artifact only after its SHA-256 matches the run record. The
  shared parity fixture enumerates all 27 registered commands.
- The composed test tier runs a real suite through `tools/composed.sh` and is
  called by `tools/test_tiers.sh composed` and the release workflow.
- `tools/check_client_docs.py` keeps the client screen and store tables, the
  navigation labels, and the 49/150 indicator/event counts aligned with the
  tree and the registry.
- The release workflow validates the current-tag map before it resolves a
  release note, and the desktop supervisor exports a package digest computed
  over the installed sidecars.
- The browser reaches `dataset show` and `config show` through record detail
  views, and a simulation chart exports its rendered SVG. The capability table
  and parity test now verify a control test id, not only a command name.
- The checker gate parses documented shell invocations, scans Current config
  contracts for retired commands, rejects a Current workflow link to a
  Historical workflow, and rejects a living-doc tag outside the current-tag map.

### Changed

- The simulation create request and list summary are the `quantrule-api`
  contract types; the service re-exports them, and the shell's older body keeps
  its wire shape because an empty `inputs` field is omitted.
- A profile switch and a disconnection clear every profile-scoped store, and
  the browser no longer presents a previous profile's runs, simulations, or
  inspection result while a new read is pending.
- The release image is built and checked locally before any push, and the
  release concurrency key uses the tag name for both a tag push and a manual
  dispatch.
- Worktree cleanup verifies the archive manifest, deletes the archived local
  data, and removes the worktree without `--force`.
- The desktop Continue action opens the gateway that answered the probe, not
  the typed candidate, while the typed URL remains the persisted setting.
- Release tags were renumbered on 2026-11-15 to a continuous `v0.1.0`–`v1.0.0`
  history. Commits, images, and published artifacts are unchanged; historical
  release notes keep their original version headings.
- The Current runbooks and config contracts now name the 27-command gateway
  surface and the run v4 path; the retired policy layer is removed from the
  Current workflows, and the living release/status docs use the current tags.
- The storage, HTTP, control-plane, deployment, operations, and characteristics
  docs match `datasets/`, the evidence-side submission path, the pinned MinIO
  image, the nine-container stack, and the six services.

### Fixed

- A price-only or partially missing-volume candle series publishes `null` for
  mean volume, VWAP, volume profile, flow, MFI, CMF, and participation; OBV and
  AD stay null after the first missing volume. A valid zero volume is unchanged.
- The runtime clock returns a typed error instead of panicking, filesystem CAS
  uses a no-replace hard link with a locked fallback, and migration planning
  refuses an unordered version set.
- `verify` resolves a run's recorded digest, and an artifact whose bytes do not
  match the run record is refused rather than saved.
- The current runbooks use the positional shell grammar; the retired local-stage
  command names no longer appear as Current contract instructions. The model
  docs point to M1.3 and the 100-parameter registry, and the `model_version`
  rustdoc distinguishes the run-config identity, registry version, and package
  version.

### Removed

- The retired local SQLite research memory and its `rusqlite` dependency were
  removed from `quantrule-app`; research memory lives in the evidence service.

## [1.0.0] - 2026-11-15

The desktop release. The same six services, HTTP contracts, and deterministic
output now run from one installer with no Docker: SQLite replaces Postgres, a
filesystem content-addressed store replaces S3, and a durable in-process queue
replaces RabbitMQ, while a supervisor starts and stops the six sidecars. The
Linux AppImage and Windows NSIS package carry the shell, the supervisor, and the
six services, and the packaged profile reproduces the v1.0.0 server canonical
digest `sha256:453c90b4…`. The v1.0.0 distributed platform remains the baseline.

### Added

- The evidence service can start on the embedded SQLite profile.
  `QR_PROFILE=desktop` with `QR_DATA_DIR` opens `quantrule.sqlite`, applies the
  runs/research SQLite baseline under the shared `runs` ledger, serves the
  existing `RunStore` and `HypothesisStore` traits through SQLite
  implementations, and reports `sqlite` at `/health`. Run claims, decisions, and
  finalization use `BEGIN IMMEDIATE` and re-read the row inside the transaction,
  preserving the queued/running/succeeded/failed/cancelled state machine, the
  retry budget, the artifact set, and the canonical digest; the sealed-hypothesis
  trigger refuses update and delete. Postgres remains the default.
- The gateway can start on the embedded SQLite profile. `QR_PROFILE=desktop`
  with `QR_DATA_DIR` opens `quantrule.sqlite`, applies the gateway's SQLite
  baseline to one shared `schema_migrations` ledger with a `ledger` column,
  serves `/profiles` through the existing `ProfileStore` trait, and reports
  `sqlite` at `/health`. `quantrule-runtime` maps `schema.table` to
  `schema__table`, stores JSON as `TEXT`, timestamps as RFC 3339 `TEXT`, and
  runs repository calls on the blocking pool through the workspace's existing
  `rusqlite` 0.42.
- The simulation service can start on the embedded SQLite profile
  (DIST-201, #693 P1d). `QR_PROFILE=desktop` with `QR_DATA_DIR` opens
  `quantrule.sqlite`, applies `migrations/sqlite/0001_simulation.sql` to the
  `simulation` ledger, and serves the eleven research endpoints through the
  existing `SimulationStore` trait, so no route, contract, or engine changes.
  The baseline writes `simulation__runs` and `simulation__marks` with `TEXT`
  JSON and RFC 3339 `TEXT` instants, keeps the mark identity unique, and keeps
  a decision and its time together. SQLite has no `FOR UPDATE`, so every mark
  and decision mutation opens an immediate transaction and re-reads the run row;
  triggers refuse a mark after a decision and freeze a decided run. Profile
  scoping, the transactional mark upsert, the decision lock, the server
  timestamps, the idempotent oracle and check reads, and the CSV mirror are
  unchanged. The object-store wiring lands with the desktop backend wiring.
- The desktop profile is wired end to end (DIST-203, #695 P2c/P2d/P3d). One
  `quantrule-runtime::backends` construction path selects the backend set from
  `QR_PROFILE`: the server keeps Postgres, S3, and RabbitMQ, and the desktop
  opens one SQLite file at `<QR_DATA_DIR>/quantrule.sqlite` for state and the
  durable queue, plus a filesystem CAS at `<QR_DATA_DIR>/objects`. The data,
  model, evidence, simulation, and backtest binaries now select the object
  store and the queue by profile, so a published `run.requested` is a row
  `qr-backtest` claims from the shared file and evidence's `run.computed` is
  visible to the finalizer. The full verify-mini fixture completes through the
  gateway with no Docker: 12 canonical artifacts, 3,559,171 bytes, canonical
  digest
  `sha256:453c90b4442dd049074e126bb46b400b6f61baa986443c97fa27c3edd41c1daa`,
  byte-identical to the server profile. `tools/parity_desktop.sh` runs the
  desktop fixture and compares the digest, the canonical artifact bytes, and
  the run status with a server-profile gateway or an isolated Compose oracle;
  a seeded difference fails. `tools/verify.sh --evidence-dir` retains the
  compared evidence. The server profile remains the default.
- `FilesystemStore`, the object-store adapter for the desktop profile
  (DIST-202, #694 P2a). A publish is a temporary file in the destination
  directory, an fsync, and an atomic rename; a key whose last segment is a bare
  SHA-256 is verified on write and read; a staged write that never commits is
  invisible, a killed writer process leaves no visible object, and a stale
  temporary file is ignored; traversal, empty, and non-portable key segments are
  refused; an identical republish is a no-op and a different body under an
  existing key is refused.
- `InProcessQueue`, the durable queue for the desktop profile (DIST-202, #694
  P2b). The queue stores `queue__messages` and `queue__dead_letter` in the
  shared SQLite file: a publish commits before it returns, a claim takes a lease
  and counts the delivery in one immediate transaction, a successful handler
  deletes the row, and a failed handler makes it ready again, matching the
  RabbitMQ adapter's immediate requeue. A killed consumer's lease expires and
  the same bytes are redelivered with `redelivered` set; the caller can apply
  the worker's three-delivery 5 s/25 s policy through the explicit claim, nack,
  and dead-letter surface, which files `run.dead` with the original payload;
  cancellation removes a ready message by routing key and payload digest and
  survives a reopen.
- The desktop package now carries and supervises the six service binaries. A
  dependency-free `qr-desktop` supervisor starts them on loopback, waits for
  health, restarts a crashed child within a bounded budget, and stops them when
  the shell exits; a guard around each service also ends the children of a
  crashed supervisor. The Linux AppImage and Windows NSIS jobs build the six
  services from the same commit, stage all seven executables and the example
  configs, and fail when one is missing or an interpreter appears. The packaged
  build selects the desktop profile by default; the parity harness and its
  digest evidence are recorded in the desktop wiring entry above.
- The packaged desktop profile is verified from the artifacts, not the tree
  (DIST-203, #695 P3c/P3d).
  `apps/desktop-shell/tests/smoke-package-parity-linux.sh` extracts the
  AppImage, checks the payload, starts the packaged supervisor with a fresh
  `QR_DATA_DIR`, runs the verify-mini fixture from the staged config, requires
  the server canonical digest `sha256:453c90b4…`, and fails on a seeded wrong
  digest. `apps/desktop-shell/tests/smoke-package-parity.ps1` performs the same
  silent-install, six-sidecar, fixture, and digest check for the Windows NSIS
  artifact; the release desktop job runs both after the existing package
  checks.
- The data service can start on the embedded SQLite profile (DIST-201, #693
  P1b). `QR_PROFILE=desktop` with `QR_DATA_DIR` opens `quantrule.sqlite`, applies
  the catalog's SQLite baseline to the shared `schema_migrations` ledger under
  the `catalog` name, and serves `/catalog/datasets` and `/catalog/configs`
  through the existing `DatasetCatalog` and `ConfigCatalog` traits; `/health`
  reports `sqlite`. The baseline is `catalog__datasets`, `catalog__configs`, and
  `catalog__config_bundles`, with JSON as `TEXT` checked by `json_valid`,
  booleans as `INTEGER`, and RFC 3339 UTC timestamps. A config upsert writes its
  shared bundle and profile-scoped row in one transaction, and a dataset keeps
  its object key shared across profiles. The server profile remains on Postgres.
- The desktop SQLite surface has one conformance guard and one written contract
  (DIST-201, #693 P1e). `tools/check_schema_prefixes.py` reads every
  `crates/*/migrations/sqlite/*.sql` baseline and every service store against a
  declared ledger inventory: service-owned `service__table` prefixes, no
  `CREATE SCHEMA`, `jsonb`, `timestamptz`, or `FOR UPDATE`, exactly one baseline
  per ledger, one store module per service, the ledger row in the service's
  profile branch, and the `QR_PROFILE=desktop` with `QR_DATA_DIR` branch that
  opens the single `quantrule.sqlite` file. Each service source outside its
  `#[cfg(test)]` modules may name only its own prefixes. The runtime queue is
  covered through its adapter-owned DDL and its two tables, because it takes no
  service ledger. `docs/architecture/desktop.md` records the environment
  contract, the mapping, the ledgers, the guard, start and stop, and the
  server-profile default.

### Changed

- The desktop shell probes the supervisor's `8080`–`8089` loopback range after
  the configured gateway, and does not persist a fallback address. A development
  shell with no supervisor beside it still opens the configured gateway.

### Fixed

- The desktop filesystem content-addressed store maps each logical key segment
  to a portable filename. `:` and `%` are percent-encoded, a trailing dot or
  space is escaped, and a Windows device name has its first character encoded,
  so `runs/sha256:<digest>/manifest.json` no longer fails with a Windows
  filename error. The logical key, the byte-address check, immutable publish,
  and idempotent republish are unchanged.

## [0.9.0] - 2026-11-15

The first distributed release. One image digest carries six service binaries and
the built browser client; the default Compose stack runs nine containers behind
one published port; the browser, the command shell, and the desktop shell reach
the same `quantrule.api/v1` contract; and the simulation research plane runs as a
separate, hindsight-by-design service. The image contains no Python and
no Bun runtime, and the release publishes the image digest, a Linux AppImage, and
a Windows NSIS installer.

### Changed

- Reviewer verification (`tools/verify.sh`, `make verify`) now runs on the
  distributed path. It uploads the checked-in mini fixture and two
  `verify-mini` configs through the gateway, submits two distinct runs with the
  same effective parameters, waits for both, downloads every canonical
  artifact, computes the digest from the downloaded bytes, cross-checks the run
  record and `/runs/{id}/digest`, and prints one line. A wrong `--expected`
  exits nonzero. The script holds no engine and calls no local `backtest run`;
  the two configs differ only in the run name, so their config hashes and run
  ids differ while their data artifacts must not.

### Fixed

- Run artifact downloads accept nested artifact names. The evidence route
  matches `/runs/{id}/artifacts/{*name}`, and the gateway registers that route
  and refuses an absolute, empty, parent, backslash, or encoded separator or
  parent segment before proxying the full relative name. `run fetch` and the
  reviewer verification download `execution/fills.csv`, `model/readings.csv`,
  and the rest of the canonical set by name.

### Security

- The gateway enforces `QR_BEARER_TOKEN` when it is set. Every API route except
  `/health` and `/version` requires `Authorization: Bearer`, a refusal is `401
  auth.unauthorized` with `WWW-Authenticate: Bearer`, and the static client
  stays reachable so the browser can load. An unset token keeps the documented
  private-network behavior; `/internal/*` never falls back to the SPA.
- The native command boundary now rejects filesystem paths outside the opened
  workspace and memory directory. The desktop Settings, Memory, and Run panels
  use the native dialog picker, and every selected path is scope-validated
  before I/O; typed paths remain validated inline.

### Added

- The product is gated against Python. `tools/check_python.py` fails on a
  `.py` file outside the governance `tools/` and historical `docs/` trees, and
  on a `python` or `python3` reference under `crates/`, `apps/`, `docker/`, or
  `Dockerfile`; it runs in `tools/gate.sh` and CI. The image asserts the same
  invariant directly: `docker/check-no-python.sh` fails on an interpreter or a
  `.py` file, runs in the Dockerfile final stage, and runs again in the release
  image job, so a base-image change cannot quietly reintroduce Python.
- The shell and the browser send the remote profile's bearer token. The shell
  accepts `--token <token>` or `QUANTRULE_TOKEN`, attaches `Authorization:
  Bearer` to every gateway request when set, and keeps the token out of printed
  output, error messages, `Debug` rendering, and local state. The browser's
  Connection screen takes the token, stores it in `localStorage`, sends the same
  header, and turns a `401` into a token-required state with no stale connected
  identity; `Forget token` clears it. The token never enters the URL, a cookie,
  a query string, or the build. An unset token keeps the unauthenticated local
  behavior.
- `make remote` and `make token` implement the remote exposure profile. The
  remote script reads `QR_BEARER_TOKEN` or generates a 256-bit token with
  `tools/token.sh`, exports it to the gateway, starts the stack with only `:8080`
  published, verifies the 401/401/200 token matrix and the published-port set,
  and prints the token with a `curl` example plus the browser and shell token
  steps. The script writes it to no file. Compose passes `QR_BEARER_TOKEN` to
  the gateway with an empty default, so `make up` stays unauthenticated.
- Event inspection is served by `qr-model`. The gateway forwards
  `GET /inspect/events?data_version=…&timeframe=…` to a model-owned internal
  event-batch route with the validated profile, so the data service never
  computes a model. The batch is the full availability-ordered record set the
  `events` command publishes, and inspection writes no object.
- `/profiles` reports the dataset count from the data service, the run count
  from evidence, and the simulation count from simulation, per profile. A run or
  simulation count is the service list page and is bounded at 200 records.
- `quantrule-server` is retired. The gateway is now `quantrule-gateway`
  (`qr-gateway`): profiles in the `gateway` schema, the static client, the proxy
  table, and health, with no `quantrule-app`, engine, or domain service
  dependency. The backtest worker and `qr-backtest` moved to
  `quantrule-backtest-service`. The six binary names, the worker's HTTP path,
  its retry and cancellation boundaries, and the canonical digest are unchanged.
- The #651 service boundary guard reads the workspace manifests, sources, and
  migrations, and fails on a gateway-to-app/engine edge, a second service
  binary, a cross-schema read, or a simulation strategy read, run write, queue
  publish, or model compute. Every rule has a seeded-violation test; the shell's
  27-command contract is untouched.
- `qr-data` serves the catalog, dataset, config, and inspection surface, plus
  the internal config-bundle, dataset-object, and dataset-count references the
  gateway and the worker consume. The gateway proxies `/catalog/*`,
  `/datasets/*`, and `/inspect/*` unchanged and has no data handler.
- `qr-model` serves the public model compute and the internal model-bundle
  reference. The gateway proxies `/model/*` unchanged and has no model handler;
  the public model object is byte-identical to the coupled route, and the
  internal manifest lists every model-bundle artifact with its SHA-256.
- `qr-evidence` serves the run lifecycle and research memory: submission,
  listing, detail, cancel, artifact download, digest, and hypotheses, plus the
  internal claim/read/computed/failed calls the worker uses. Evidence owns the
  `runs` and `research` schemas, validates a submission through the data
  service, and publishes `run.requested`; the gateway proxies `/runs*` and
  `/hypotheses*`, writes no run row, and holds no research store. The parked
  attempt-count migration is registered in the evidence ledger, and the worker
  reaches evidence through the runtime client seam.
- The backtest worker runs on the HTTP data plane. It reads the config and
  dataset through the data client, obtains the model bundle from the model
  client, runs strategy, execution, and portfolio from that bundle through
  `AppService::run_backtest_from_model`, and finalizes through evidence. The
  in-process `AppService::run_backtest` fast path is gone; the model is not
  recomputed. The coupled baseline's artifact names, bytes, and canonical
  digest are unchanged, and the worker checks cancellation after the claim,
  before the model call, before the backtest, and before the first CAS write.
- `qr-simulation` serves the eleven documented simulation endpoints from its own
  `simulation` schema. Runs and marks are scoped by the injected profile, mark
  writes are transactional against the decision lock, timestamps are
  server-assigned, and the human and oracle marks mirror to annotator-schema
  CSV objects. Window selection, the oracle, and the check use the faithful
  `quantrule-simulation` domain crate unchanged; oracle and check are
  idempotent for the same inputs digest. The gateway proxies `/simulation/*`
  with the P3/P4/P5 boundary and keeps no simulation store. The service has no
  queue, no run artifact, no model compute, and no strategy input.
- `quantrule-runtime` gains the concrete HTTP service transport and a
  `DataClient` with an in-memory fake. The runtime migration runner takes a
  ledger schema, so the catalog, gateway, and run migration lists record under
  separate ledgers.
- The six-binary service inventory is complete at milestone M1:
  `quantrule-data-service`, `quantrule-model-service`, and
  `quantrule-simulation-service` add `qr-data`, `qr-model`, and `qr-simulation`
  health/version skeletons, and a workspace guard fails when a service binary is
  removed or an extra one appears. At M1 the gateway still served every route;
  P3 moves the data routes to `qr-data`.
- The service runtime and the internal contract are their own crates:
  `quantrule-runtime` owns configuration, health, logging, clock, shutdown, the
  HTTP serve helper, the Postgres/S3/RabbitMQ adapters, the migration runner, and
  the bytes-only `ServiceClient` seam; `quantrule-service-api` owns the
  `quantrule.internal/v1` run record, claim/complete/fail payloads, run manifest
  and canonical digest, config bundle, dataset object, and model bundle
  manifest. `quantrule-server` keeps its three binaries, routes, and behavior.
- The release pipeline (`.github/workflows/release.yml`) builds the server
  image, records its digest, builds the Linux AppImage and the Windows NSIS
  installer, and attaches the digest and both artifacts to the GitHub release.
  Publishing to a registry is opt-in through documented repository values; a
  `workflow_dispatch` run is a build-only dry run.
- Backup and restore over both durable stores: `tools/backup.sh` writes one
  timestamped archive with a custom-format Postgres dump, an object mirror of
  the bucket, and a manifest carrying the SHA-256 of every payload file plus a
  detached archive digest; `tools/restore.sh` verifies every hash before it
  writes, refuses a corrupt or incomplete archive, refuses a non-empty stack
  without `--force`, and writes objects before rows. The opt-in
  `tools/test_backup.sh` proves a byte-identical round trip on an isolated
  Compose project.
- The single server image and the Compose stack start the full nine-container
  topology by default: one `quantrule-server` image carries `qr-gateway`,
  `qr-data`, `qr-model`, `qr-backtest`, `qr-evidence`, `qr-simulation`, and the
  built client; Postgres, MinIO, and RabbitMQ complete the stack behind
  health-gated startup. `data` serves the catalog, dataset, config, and
  inspection routes through `qr-data`, `model` serves `/model/compute` through
  `qr-model`, `evidence` serves runs and research through `qr-evidence`, and
  `simulation` serves the research plane through `qr-simulation`, while the
  gateway proxies all four; the off-by-default `six-binaries` profile is
  retired. The gateway, `data`, `evidence`, and `simulation` each apply their own
  migration ledger. One published port (`8080`), one bridge
  network, three named volumes. The pinned `bitnamilegacy/minio` archive remains
  a stopgap overridable with `QR_OBJECT_STORE_IMAGE` until the permanent
  registry decision is recorded.
- The operator interface is one command: `make up` builds the default stack,
  waits for health, and prints the URL, and `make help` lists every target.
  `make down`, `make reset` (confirmed), `make logs`, `make ps`, `make scale`,
  `make gate`, `make test`, and the preserved `make verify` and test-tier
  targets complete the set. Windows runs `docker compose up -d` without make,
  and Fedora may use Podman through `make COMPOSE="podman compose"`. The
  `remote` and `token` targets are wired and name their owning distribution
  issue until those scripts land; `backup` and `restore` call
  `tools/backup.sh` and `tools/restore.sh`.
- The shell is a `quantrule.api/v1` client: `health`, `dataset`, `config`,
  `run`, `inspect`, `verify`, `profile`, `simulation`, and `help` commands, a
  global `--profile`, and a `--json` machine view. Every command makes one
  gateway operation; printed output is stable and covered by fixture-server
  tests.
- Client parity is enforced from one shared fixture: the shell's `--json`
  surface and the browser's API layer read the same
  `tests/fixtures/client-parity/api.json` for health, datasets, configs, runs,
  and profiles under one fixed profile, and both must produce the same
  normalized `view.json`. A seeded divergence fails each suite's comparator.
- The simulation research plane gains its meta-label stage: a human entry is
  labelled by its forward path, grouped by EMA stack and ATR bucket, and the
  best cell with enough marks is checked on an unmarked window. `PORT-001`
  registers the simulation domain port from the Python harness at `0814a129`:
  45 real-data cases cover SIM-01..SIM-10 and the named edge cases, every number
  is compared to `1e-9`, and the bulky shared inputs live in
  `docs/port-parity/PORT-001.datasets.json`.
- The desktop shell (`apps/desktop-shell`) is a Tauri 2 window over the gateway
  URL. It remembers the gateway, leaves the active profile to the web client,
  checks GitHub Releases for a newer shell, and shows the bundled client only as
  the disconnected fallback. It owns no IPC command, reads no data file, and
  embeds no engine. The Linux AppImage and Windows NSIS artifacts are unsigned;
  publishing them waits on the release workflow.
- Testing is recorded as three tiers: the fast unit/integration gate, the
  opt-in Compose tier required before a release, and port parity backed by
  golden fixtures from the retired implementation. `tools/check_port_parity.py`
  runs in the gate and fails on a missing registry entry, fixture, marker, or
  comparison test.
- Reviewer verification is four commands and one line: `tools/verify.sh` runs
  the mini fixture twice, compares the canonical digest, and `--expected`
  compares a second host's line. `make verify` is the shortcut. The full
  example remains the release run.
- Crash tests prove that a backtest stopped before the manifest leaves no run
  prefix and no artifact, and that an evidence process stopped before `complete`
  leaves the run `running`; each restarts from the durable object set and
  finishes. A real `SIGKILL` remains composed-tier evidence (#643).
- A scale-invariance harness proves one pass and four model shards share one
  object digest in any completion order, and a reversed requested ladder
  produces the same bytes; an unsorted merge changes the digest.
- A source guard over the signal path fails on transcendental, power, and
  fused-multiply-add calls; `sqrt`, rounding, and the four arithmetic operations
  remain allowed. The benchmark and test fixtures are outside the guard.
- The client label table is generated from `docs/registry/indicators.json` into
  `apps/web/src/lib/labels.generated.ts`; `check_labels` fails the gate when the
  checked-in table drifts, so every numeric code has one word mapping.
- The simulation chart is a client-side SVG renderer for candles, volume,
  EMA 20/50/200, one indicator panel, event markers, confirmed levels, and a
  mark layer. Pointer position maps to a bar through the rendered scale, keys
  1–8 capture the eight entry/exit × good/bad × long/short mark classes, `Z`
  undoes the last session mark, and a note is capped at 500 characters. Marks
  post through one seam against `/simulation/runs/{id}/marks`; the browser test
  mocks that contract until the `simulation` service ships.
- The simulation screens: the browser lists simulation runs, creates one from a
  premise, bundle ref, inputs, seed, and criteria, and opens a run with its
  window navigator, chart, mark toolbar, human and oracle marks, review counts,
  check table, and decision. A decision shows its note and locks marking in the
  toolbar and the mark endpoint; a disconnected gateway clears the list. The
  screens read the documented `simulation` contract through one seam; the real
  service (#680) is still pending, so the browser tests mock that contract.
- The browser client distinguishes a gateway API mismatch from a healthy
  connection and shows the version it expected; a shared Playwright fixture
  router drives the connected, mismatch, degraded, and unreachable tests.
- The control-plane queue topology: `runs.backtest`, `runs.evidence`, and
  `runs.dead-letter` are named durable queues. A run records its attempt count;
  a retryable failure holds the delivery for 5 s, then 25 s; the third failure
  marks the run `failed` and publishes `run.dead`. A broker redelivery reclaims
  an uncomputed running run. Cancelling publishes `run.cancelled`, and every
  message carries the run id only.
- The backtest worker core: `POST`-submitted runs are claimed, their six-file
  config and catalogued dataset are materialized into a private workspace, the
  coupled backtest runs, artifacts are written to CAS, and the canonical digest
  is computed over `results.json`, `*.csv`, and `*.ndjson`. The run stays
  `running` for evidence. `qr-backtest` consumes `run.requested`; duplicate
  deliveries skip a terminal or running run, and a cancel before finalization
  leaves it cancelled.
- The evidence service: `qr-evidence` consumes `run.computed`, verifies every
  artifact against its recorded size and SHA-256, recomputes the canonical
  digest, rejects a missing, changed, or mismatched artifact, and marks the run
  `succeeded` with the evidence stage `Done`. A finalized run is never finalized
  again. The gateway and worker now publish the run id only.
- A `QueueConsumer` trait with a RabbitMQ implementation and an in-memory fake;
  a successful handler is acked, a failed one is nacked.
- The model compute route: `POST /model/compute` loads a catalogued dataset and
  run config by reference, materializes the config bundle, computes the declared
  ladder per timeframe, merges the reports sorted, and stores one JSON object in
  CAS. A single timeframe and the full ladder produce identical bytes.
- Config rows are profile-scoped while the file bundle is shared by content id:
  a repository scan writes a row for the requesting profile, an upload writes
  one for its profile, and a run submission scans the mount on a miss. Switching
  the client profile reloads the config list.
- A catalogued config stores its whole bundle, not just `run.json`. A repository
  scan reads the five referenced files; an uploaded config keeps the validated
  path-to-body map. A run can reproduce the configuration after the staging
  directory is gone.
- The Datasets screen exposes tolerant upload: a "Skip bad rows" control uses
  the tolerant route and renders the quality report, including the first skipped
  line and its reason.
- Tolerant ingest: `POST /catalog/datasets/tolerant` skips a bad row instead of
  failing the upload and records the accepted candles plus a quality report
  (rows read, accepted, rejected, duplicate, out of order, invalid, and each
  skipped line with its reason). The accepted rows keep the identity a strict
  upload of the same clean rows would produce, and the report is stored on the
  dataset record.
- Config uploads: `POST /catalog/configs` accepts a run-config bundle as
  relative paths and bodies, stages it privately, validates it with the same
  loader as the mount, and catalogues it as `upload`. A path that is absolute
  or contains `..` is refused; an invalid bundle is still catalogued with its
  parser message.
- Run detail: the browser opens a run from the inbox and shows the stage
  timeline, provenance including the image digest, the artifact list with
  hashes, and the canonical digest with a copy action. A failed run shows its
  error and hides the artifact section.
- The configs screen: the browser lists the config catalog with origin and
  validity, renders the parser message verbatim, disables submit on an invalid
  config or with no dataset, and submits a run from a valid config without a
  path. A queued run can be opened in the runs inbox.
- The runs inbox: the browser lists runs from the server with status, config,
  data version, submission time, and duration; it polls every 2 s while a run is
  active and every 30 s otherwise, cancels only an active run, drops the rows on
  a failed read, and shows a disconnected state instead of stale evidence.
- Run submission: `POST /runs` validates the dataset and the run config, derives
  `run_id` from `data_version`, `config_hash`, `model_version`, and
  `image_digest`, stores a queued run, and publishes `run.requested`. A duplicate
  returns `200` with the same run. `GET /runs`, `GET /runs/{id}`, and
  `POST /runs/{id}/cancel` complete the control-plane surface. Runs are shared
  across profiles through submission rows, so identical inputs produce one run.
- The config catalog: `GET /catalog/configs` scans the read-only run-config
  mount, validates each `run.json` with its referenced files, and lists a
  content-derived id, validity, the parser message, and a SHA-256 over the five
  files. A second read refreshes the rows without duplicating them. Config
  uploads remain planned.
- The gateway serves the built client from `QR_STATIC_DIR`: assets are cached
  immutably, an unknown page falls back to `index.html`, a write method is not
  served the SPA, and an `/api/*` path never falls back.
- A Playwright harness for the client: create a profile, switch it, survive a
  reload, and surface an unknown stored profile. The API is mocked at the
  network boundary, so the tests need no backend.
- The profile switcher and Profiles screen: the client lists profiles, creates
  one, remembers the active id locally, and sends it on every call. Switching
  reloads the dataset list for that profile.
- The browser client's Datasets screen: it lists `data_version`, candles, and
  UTC coverage, uploads a CSV with the file as the request body (no path field),
  shows an indeterminate upload bar, and renders the stable error code. A
  duplicate upload returns the existing record and does not add a row.
- The gateway now serves the full API under `/api/v1`, the base the client
  already uses, while the same routes remain at the root for probes.
- The stored ladder: `GET /datasets/{version}/ladder/{timeframe}` folds the
  canonical M1 bytes into one timeframe's CSV and writes it under
  `ladder/{data_version}/full/{timeframe}`. A repeat request reuses the object.
  `LadderWriter` streams the same buckets as `TimeframeSet`, so an emitted bar
  and a published bar cannot disagree.
- Hypotheses are profile-scoped: migration 0008 adds `profile_id`, the store keys
  by `(profile_id, fingerprint)`, and the hypothesis routes require a known
  profile. The same hypothesis can be sealed in two profiles without one
  becoming visible to the other.
- The candle stream: `GET /datasets/{version}/candles` returns the stored
  canonical CSV after re-hashing it against `data_version` and sets an ETag, so
  a run consumes exactly the bytes the catalog identifies.
- Read-only inspection over stored bytes: `GET /inspect/candles` returns counts
  and coverage, and `GET /inspect/timeframes` returns complete bars and partial
  buckets per timeframe. The object is re-hashed before it is parsed, so a
  catalog row and its bytes cannot disagree silently.
- The ladder's streaming count (`LadderSummary`) folds the same buckets as
  `TimeframeSet` without retaining the series, so a large dataset can be
  inspected in bounded memory.
- Ingest now refuses an out-of-order, duplicate, misaligned, or coarser-than-M1
  source instead of cataloguing a series the ladder would reject.
- Profiles are real records: `GET /profiles` lists them with dataset counts,
  `POST /profiles` creates one idempotently, and migration 0007 seeds the
  `default` profile. The dataset routes now refuse an unknown profile instead of
  accepting any syntactically valid id.
- The dataset catalog: `POST /catalog/datasets` turns CSV bytes into a
  content-addressed, profile-scoped record, `GET /catalog/datasets` lists the
  profile's summaries, and `GET /catalog/datasets/{version}` returns one record.
  A repeat upload is idempotent and returns the existing record.
- The code module map at `docs/architecture/module-map.md`: crate and module
  ownership, reading order, and the where-to-add guide for a reading, event,
  command, configuration field, use case, or desktop command.
- Native file and folder pickers in the desktop Settings, Memory, and Run
  panels. A selected path still passes the backend workspace/memory scope check
  before any I/O, and typed paths remain available.
- The shell `memory` command family and the desktop memory write forms:
  status, record with computed model counts, workspace/run lists, metric,
  claim, and note CRUD, logical export/import, and SQLite backup/restore. The
  shared application service owns the validation; the command surface now has
  16 implemented commands.
- The board permanence checker (`tools/check_board_permanence.py`) and the
  project-sync status test. CI rejects a delete or archive mutation in the board
  automation and proves that `Done` stays terminal.

### Changed

- The simulation domain is a faithful Rust port of the Python harness. Window
  selection reproduces the reference's seeded MT19937 year-stratified event
  sample, marks validation and the CSV round-trip match the annotator schema,
  and the oracle, review, check, exit lab, and meta stages reproduce the
  reference numbers. The earlier equal-span selector, forward-return oracle,
  two-set review, and three-policy exit lab are gone. `PORT-001` compares the
  full domain across SIM-01..SIM-10 to `1e-9`.
- The shell depends only on `quantrule-api`, `ureq`, and `serde_json`. Local
  source fetch and local stage execution are gone; a run is submitted to the
  gateway and read back through the run and inspection routes.
- Run artifacts publish atomically: bytes live at `artifacts/{sha256}` and one
  `runs/{run_id}/manifest.json` is the publish point. A worker stopped mid-write
  leaves blobs but no manifest, no recorded artifact, and no succeeded run.
- The v4 strategy example uses a 1m execution fill to match the strategy. The
  worker exposed that the app requires the strategy execution timeframe and the
  execution fill timeframe to agree; the v4 contract now states it.
- The model engine's extended signal detector now sits under
  `events/extended/`, the extended submodules use explicit imports, and source
  codes are defined once in `events/source_codes.rs`.
- The stage-provenance reader is shared by the model, strategy, execution, and
  portfolio bundles; the duplicate reader error names are gone.
- The desktop command boundary is split into `views`, `scope`, `workspace`, and
  `memory` modules.
- The model report and data-inspection use cases now live behind
  `quantrule-app`; the model bundle, report renderer, labels, and model-spec
  parser moved out of the shell. The shell keeps parsing and terminal output.
- The strategy, execution, portfolio, backtest, qualification, and analytics
  use cases now live behind `quantrule-app`; the shell is a parse/render/fetch
  adapter and the desktop has one Tauri command per use case.
- The desktop UI has a Pipeline section for inspecting data and running the
  model, strategy, execution, portfolio, backtest, qualification, and analytics
  stages. Source fetch remains shell-only.
- The desktop UI is a first-class surface of the same program as the shell. Both
  call the shared application service and are required to have feature parity;
  the shell is primarily for agents. The
  [one-program ADR](docs/adr/2026-11-11/one-program-first-class-desktop.md) and
  the [audit remediation plan](docs/execution-plans/2026-11-11/audit-app-service-native-remediation.md)
  record the target and the remaining parity extraction.
- The project board is append-only history. A `Done` item is terminal and is
  never deleted, archived, removed, bulk-cleaned, or moved back to an earlier
  status; worktree and branch cleanup never touches the board.
- `project-sync.sh` now keeps a `Done` leaf or container `Done` instead of
  resetting an open leaf to `Todo` or recomputing a container when a child
  reopens.
- Execution plans now carry a delivery sequence and a verification table with a
  row for every work-breakdown phase, acceptance criterion, and closure step. The
  template names roles, dependencies, and affected paths, and the plan checker
  rejects duplicate IDs, empty core cells, and unresolved rows on a `Verified`
  plan.

### Removed

- The local stage commands (`candles`, `candles-tolerant`, `timeframes`,
  `events`, `report model`, `run check`, `strategy explain`, `strategy run`,
  `execution run`, `portfolio replay`, `backtest run`, `qualify`, and
  `analytics evaluate`), source `fetch`, and the local `memory` command are
  removed from the shell in v1.0.0. Their capability moves into the run and
  read-only inspection.
- The Python simulation harness, chart annotator, Progression replay oracle, and
  trade-context exporter under `tools/simulation`, `tools/charts`,
  `tools/oracle`, and `tools/trades`, with their tests and READMEs. The Rust
  `simulation` service and the browser client own chart-first research, and
  `PORT-001` keeps the golden fixture that compares the port at `1e-9`. The
  golden fixtures needed no move: the Progression fixture is already under
  `crates/quantrule-model/tests/fixtures/` and the simulation fixture is under
  `docs/port-parity/`. The run folders under `data/simulation/` remain local
  data. The retired-path gate now rejects a reintroduced path in a current
  document or source file.

### Fixed

- The migration runner pins the advisory lock to one Postgres session: it
  acquires one `PoolConnection`, applies the ledger and migrations, and releases
  on that same connection. A release through the pool could land on another
  connection and leave the lock on an idle session, which deadlocked concurrent
  migrators in #772. A composed two-migrator test with a 10 s budget covers the
  fix and its postcondition.
- The in-memory run store now rejects a `complete` or `fail` transition from a
  queued or terminal run, matching the Postgres `status = 'running'` predicate;
  a test that accepted a transition production rejects can no longer pass.
- An invalid uploaded config now keeps the `upload` origin; the shared record
  loader had hard-coded `repository` on the invalid branch.
- The client's startup load no longer loops: the two initial requests run from
  `onMount` instead of an effect that read the state it updated.
- Stale module docs that described the shell as the only surface, the backtest
  runner as future work, the app as the only configuration parser, the desktop
  as doing no path resolution, the model as six scalar readings, and the flat
  report as the M1.0 view. The shell glossary now names M1.3 as the current
  model.

### Added

- The v1.0.0 distributed architecture record: eight decision records under
  `docs/adr/2026-11-12/`, the service catalog, and the data-plane,
  control-plane, HTTP API, deployment, client, user-journey, security, and
  operations contracts under `docs/architecture/`.
- The distributed execution plan
  `docs/execution-plans/2026-11-12/dist-000-distributed-platform.md` and its
  issue tree `DIST-000` … `DIST-090`.
- Verification tutorials for the distributed target: run a backtest, verify the
  canonical digest, use remote compute, and scale workers.

- The `simulation` service and the research plane: chart-first, hindsight-labeled
  research, isolated from the signal path, with an inputs digest and no output
  digest (`ADR-2026-11-12-09`).
- The Python boundary: the product image carries no Python interpreter; Python is
  confined to repository governance (`ADR-2026-11-12-10`).

- Profiles: organisational scoping over every record, with shared content-addressed
  bytes and no security promise (`ADR-2026-11-12-11`).
- A Tauri desktop shell over the gateway URL, and backend adapter traits so the
  embedded desktop profile is additive rather than a fork (`ADR-2026-11-12-12`).

### Changed

- The board is aligned to the kata: six issues carry the six requirements
  (hypothesis record, exploration, costs, statistical significance,
  out-of-sample validation, comparison). Profiles and the desktop shell stay in
  scope because they serve the same single user; multi-user is not built.
- The platform grows from five services to six; the deployment from eight
  containers to nine.
- The browser client renders charts as SVG and captures marks in the page; the
  server no longer renders PNGs.
- The client toolchain is Bun; the image carries static assets, not a Bun runtime.
- `AGENTS.md` now describes a distributed single-operator platform: a browser
  client and a command shell on one HTTP contract, two planes, two test tiers,
  and a bounded determinism claim.
- `README.md` now states the v1.0.0 target and keeps the implemented command
  table labelled as the v0.3.0 tree.
- `docs/architecture/` now separates current decisions from target contracts;
  every target document carries `Status: Target v1.0.0`.

## [0.8.0] - 2026-11-11

### Added

- The four-stage development workflow: `Todo`, `In Progress`, `In Review`, and
  `Done`, with a required claim type, start and close dates, a human review gate,
  and an execution-plan verification table that the reviewer checks row by row.
  The new `check_claims.py` and `check_execution_plans.py` gates cover the
  templates and current plans.
- The Tauri Platform definition: local-first ADR, course folders, kata,
  architecture characteristics, architecture-description outline, methodology
  checkpoints, and a Dockerized PDF build. The current product is solo and local;
  the team cloud is future work.
- The `quantrule-app` application service: workspace discovery, dataset summaries,
  run validation, model-run summaries, and deterministic run-summary export. The
  command shell and the future desktop UI call the same service; `run check` now
  goes through it.
- The local research memory: `quantrule.research-memory/v1` over bundled SQLite,
  with workspace, dataset, config, run, metric, claim, and note records, ordered
  queries, deterministic JSON export/import, and consistent backup/restore.
  `AppService::record_run` writes a validated run and its workspace, dataset, and
  configuration in one call.
- The Tauri 2 + Svelte 5 desktop UI in `apps/desktop`: workspace, data, configs,
  model run, research memory, export/backup, and settings over the application
  service. It has no account, network path, or domain computation. Frontend unit
  tests, Playwright browser E2E, and a native Xvfb launch smoke test cover it.
- The Linux distribution path: desktop version `0.9.0`, Tauri `.deb` and
  `.AppImage` bundles, a static download page at `site/`, SHA-256 checksums, and
  `site/check.py` verification. The page is distribution only; no account,
  backend, or cloud runtime.

### Changed

- The current run schema is `quantrule.run/v3`; the policy layer is removed and
  `run check` replaces `policy check`. Portfolio capital, sizing, costs,
  drawdown, leverage, and position limits remain first-class constraints. The
  qualification dimension `prop_firm_limits` is removed.
- The course deliverables are final: the architecture description now cites the
  implemented desktop, application service, memory, and distribution code, the
  characteristics and methodology checkpoints match the Phase 3 evidence, and
  all nine PDFs are rebuilt. The 0.9.0 release-readiness record is added; the tag
  remains a human gate.

### Removed

- The current `policy.json`, policy loader, `policy check` command, and policy
  cross-config checks. Historical `run/v2` evidence remains read-only.

## [0.7.0] - 2026-11-11

### Added

- The Binance BTCUSDT public-archive importer and coverage audit, with 96
  checksum-verified monthly files covering 2018–2025. The source is admitted for
  cross-venue robustness outside the formal partitions; 2023 remains excluded.
- `analytics evaluate` now publishes buy-and-hold and matched random-timing
  benchmarks in `analytics/benchmarks.csv` and `analytics/metrics.json`, with an
  explicit seed, path count, cost assumptions, and null reasons.
- A deterministic 15m trade-chart tool that renders one 1,000-candle chart per
  trade, with OHLC, volume, model EMA 20/50/200, entry/exit markers, and a manifest.
- A local data-cleanup record: large historical evidence is archived outside the
  working tree and reachable through the original `data/` symlinks.
- The `tools/trades/` context exporter, annotation mapper, and exit-quality
  table. Each trade gets a 250-bar entry/exit window with all readings, events,
  decisions, orders, and fills; the post-fill window is separate.
- A local click-to-annotate chart page. It maps a click to the candle from the
  chart manifest and writes `annotations.csv` directly, with no hand-edited CSV
  and no pixel detection.
- The `M1.2` model structure extensions: confirmed pivot-sequence counts and
  lower-high/lower-low events, causal Fibonacci retracements and level tests,
  and multi-touch horizontal support/resistance bands and level tests. The
  readings CSV grows to 121 columns and every annotation context carries them.
  The registry is `2026-11-10.1` with 49 indicators and 150 events.
- Strategy position excursions: entry price/ATR, unrealized ATR, MFE, MAE, and a
  configurable giveback exit with an arming threshold. The strategy still sees
  no cash, equity, P&L, fill, order, or quantity.
- The `tools/trades/annotation_zones.py` zone extractor and the 2018–2019
  annotation zone report. It publishes EMA-tap, Fibonacci, band, pivot-sequence,
  and forward-return features around each human mark.
- A deterministic raw-edge diagnostic (`tools/research/raw_edge.py`) that measures
  forward returns, MFE/MAE, and barrier outcomes for a published entry signal,
  with event-only, state-only, and unconditional controls. It writes only an
  evaluation report and never a strategy artifact.
- A configurable event-edge screen (`tools/research/event_edge.py`) that applies
  the same forward and barrier measurements to a declared event identity and
  window, with an all-bars control. It rejects event subtypes the strategy
  engine cannot read.
- A deterministic SBE-01 scale screen (`tools/research/scale_screen.py`) that
  tests a range-fraction stop/target geometry for cost feasibility against a
  published compression range and ATR. It writes only an evaluation report and
  no strategy or portfolio artifact.
- A fresh-onset 5m breakout screen (`tools/research/breakout_edge.py`) with nine
  fixture tests and the SR13 development record. The 6-bar pooled result is
  negative; no candidate and 2024 remains closed.
- Undo for the click annotator: `Ctrl+Z`, `Cmd+Z`, or the **Undo** button
  reverses the last save or delete in the current server session.
- The simulation-run harness (`tools/simulation/`) and the
  `simulation-research` workflow. A run selects deterministic M1.3 windows,
  renders clean charts, writes hindsight good/bad marks in the annotator schema,
  reviews the candle-shape context, and checks the extracted rule on 2020–2022
  with an unfiltered control and a 6 bps proxy. It is exploration only; a
  survivor goes to Strategy Research. The same harness includes the SIM-01
  human-mark meta-label and the SIM-03 five-exit comparison.
- A persistent local data root outside the repository and every worktree
  (`$QUANTRULE_DATA_ROOT` or `$HOME/quant-rule-data`), and the
  `tools/worktree_cleanup.py` guard. The guard classifies local data, archives
  it with a SHA-256 manifest, and refuses to remove an unmerged or unclassified
  worktree. The merged-task cleanup now checks and archives before removal.

### Changed

- Merged-task cleanup is mandatory: `AGENTS.md` now requires removing the task
  worktree and deleting its local and remote branches before a task is reported
  complete. The completion report says `Clean up` while cleanup remains;
  `No action` is reserved for after cleanup.
- The BTC 15m break-only long control is not promoted. On the dense Binance
  BTCUSDT series, 2018–2022 is 65 trades, −$389.64, PF 0.871, and 2023 is 8
  trades, −$202.50, PF 0.229; the Dukascopy lead is not venue-robust.
- The model identity is `M1.3` with registry `2026-11-10.2`. It corrects the
  M1.2 sequence-event occurrence bar, makes `level.fib_test` a bar-range
  intersection with one event per tested level, and fixes the Fibonacci/band
  tolerances as model constants; M1.2 remains historical.
- The annotation-zone close-based features are renamed `fib_close_proximity`
  and `band_close_inside` and are documented as distinct from the model's
  `level.fib_test` and `level.band_test` events.

### Fixed

- Pivot-sequence events now record the confirmed pivot's occurrence bar
  separately from its confirmation availability bar.
- `level.fib_test` now detects a level the bar trades through, not only a level
  near the candle high or low, and emits one event per tested level.
- Spec v2 now rejects the fixed `fib_test_atr` and `band_atr` overrides, and the
  model validates both tolerances for programmatic callers.
- The strategy contract now describes the registered-subtype rule the
  event-composite validator actually enforces.
- The `band` reading no longer uses `expect` in library code; an empty cluster
  or band publishes null instead of panicking.
- Trade charts now render the model's `ema_fast`/`ema_mid`/`ema_slow`
  (20/50/200) instead of a chart-side EMA 10/50/200 calculation.
- Trade charts now draw the exit marker and label the exit action (`SELL` for a
  long, `BUY` for a short); previously only the entry marker was visible.

## [0.6.0] - 2026-11-09

### Added

- An optional `session` calendar in `data.json` and session-aware coverage
  fields in the model report. Weekends and declared holidays no longer count as
  missing bars for session-bound instruments; the existing span coverage is
  retained.
- The `signal.breakout_retest_hold` event: a compression breakout followed by a
  4-bar retest within 0.2 ATR that closes back on the breakout side. It is a
  signal event with code 146, subtype 24, source 5; the break-only event is the
  control.
- The `vol_regime` and `structure_state` context states. `vol_regime` is the
  persistent 0/1/2 volatility regime; `structure_state` is the confirmed major
  +1/0/-1 swing structure. Both are strategy-readable and leave existing event
  values unchanged.
- `help workflows` in the shell: an intention-to-workflow selection guide with
  the first command or tool for each workflow.
- The workflow lab now shows the command-level selection table and the model
  research/swarm quick path.
- The model-prediction condition gate accepts the published `level_touches`
  reading and integer `min`/`max` bounds, enabling a location-conditioned model
  evaluation without a Rust model change.
- The `MR`/`SR`/`PR` research-family prefix and the `-Cnn` configuration suffix;
  historical `M2.x`–`M4.x` aliases remain in `docs/registry/history.md`.
- Per-cell model configuration in the research runner, with the model config
  hash recorded in provenance.
- Sequence, confluence, freshness, and descriptive path evaluators for model
  research; the MR5 inherited-coverage checker, grid builder, and reference
  grid.
- Event-family sequence conditions (`first_events` / `second_events`), a strict
  ordering gap, and a confirmed-level filter on the confirming bar.
- Per-hypothesis timeframes, a configurable family/run prefix, and synthesized
  run configs for an extra instrument in the research grid builder.
- The MR6 ordered-confirmation grid (15 cells, five primary, reverse-order
  controls) and its `no_edge` development result.
- The `M1.1` opening-range sweep and no-reclaim control events, with the
  `session.sweep_atr` spec field; the registry moves to 145 events and 191
  validation claims.
- `COPPERCMDUSD` and `TSLAUSUSD` as price-only instruments, with aliases
  `COPPER` and `TSLA`; volume, participation, and flow events exclude them.
- The MR7 opening-range sweep grid (15 cells) and its `no_edge` result.
- The research report applies a declared mean-net-R path gate before naming a
  candidate.
- An optional `contrarian` boolean on an event-composite event entry: the
  entry takes the opposite side of the matched event while the event identity
  and evidence stay unchanged. The default is `false`; the parser rejects the
  field on a state condition and on the compression-bracket engine.
- The SR1 compression-breakout fade strategy config, 15-cell development
  matrix, 9 bps sensitivity configs, and per-cell qualification criteria.
- A deterministic strategy feasibility preflight
  (`tools/improvement/feasibility.py`) and its Strategy Research gate: a
  hypothesis whose target is below its round-trip cost, whose breakeven win
  rate exceeds 50% after costs, or whose timeframe exceeds 1 hour is rejected
  before any backtest cell. The SR1 development run stopped early as
  infeasible after 10 of 15 cells; the completed cells all halted, and the 4:1
  payoff failed the preflight.
- The SR2-A BTCUSD robustness audit and its read-only analysis tool: the
  positive BTC lead survives 9 bps and the 5% drawdown run in sign, but is
  concentrated in the top five trades, is not statistically significant, and is
  about 0.1%/month at the 5% ceiling. The audit generates condition hypotheses
  but no candidate.
- The SR2 dual-design fade configs and its 30-cell development run: 1h with a
  1 ATR stop / 3 ATR target and 15m with a 1 ATR stop / 4 ATR target, both on
  BTCUSD/EURUSD/XAUUSD. Both designs returned `no_edge`; the 9 bps sensitivity
  and the 2024 validation were not opened.
- The `rvol_regime` model context state: `-1` below 1.4, `0` from 1.4 to 2.0,
  and `+1` at or above 2.0. It is published in `readings.csv` and `report.json`
  and is readable as a strategy state; no event value changes.
- The SR2-BTC-FEATURES top-trade attribution tool and record: 139 decision-bar
  feature rows, five 1,000-candle charts, and the stack-aligned low-RVOL fade
  hypothesis. The 2019 loss persists in every filter subset.
- The SR3-FEATURES feature-filtered BTCUSD fade programme: eight 2018–2022
  variants, 40 base cells, and 30 9 bps sensitivity cells. The 1h sides are
  positive at 6 and 9 bps but have 9–21 trades per side; the 15m entry is
  negative; H4 long reaches 5.04%. Verdict: no candidate; 2024 not opened.
- The SR4-STACK-FADE multi-instrument programme: three 1h rules × BTCUSD,
  EURUSD, and XAUUSD × two sides × 2018–2022, 90 base cells. The pooled S1 sides
  are positive but BTC-only; EURUSD and XAUUSD are negative on every variant and
  side, and the BTC cells breach 5% drawdown. Verdict: no candidate; 9 bps and
  2024 not opened.
- The SR5 absorption-rejection programme and its count gate: 15m
  `signal.absorption_rejection` with a 1h EMA-stack context on BTCUSD. A1 has 5
  long and 8 short events over 2018–2022, below the 30-per-side gate; the
  event-only control is 15/17. Verdict: underpowered; no backtest, 9 bps, or
  2024 access.
- The SR6-VWAP programme: 15m `signal.vwap_rejection` with a 1h EMA-stack
  context on BTCUSD, 30 base cells. V1 long and short are negative with PF
  0.966/0.853 and every cell breaches 5% drawdown. Verdict: no candidate; 9 bps
  and 2024 not opened.
- The SR7-H3-CRYPTO programme: BTCUSD+ETHUSD H3 1h fade, 20 base cells. H3
  long is +$2,289 with PF 2.098 and 5/5 positive years but 27 trades and 5.62%
  drawdown; H3 short is PF 1.067 with 1/5 years and a negative ETH side.
  Verdict: no candidate; 9 bps and 2024 not opened.
- The SR8-H3-BUFFER programme: one-shot 2023 BTC buffer for the frozen H3 rule.
  2023 1h coverage is 61.3%, below the 95% gate; H3 long has 0 trades and H3
  short 4. Verdict: buffer ineligible; no no-edge conclusion; 2024 not opened.
- The SR8-A-H3-ARCHIVE check: the Dukascopy 2023 archive has 525,600 rows but
  38,948 flat zero-volume placeholders; only 61.4% of 1h hours are genuine. The
  archive is rejected, no H3 run is made, and 2024 remains closed.
- The SR9-15M-STRUCTURE campaign: 15m structure-transition on BTCUSD, XAUUSD,
  and EURUSD. All six primary cells are below 30 trades and five have PF below
  1.0; the break-only BTC long control is positive at 6 and 9 bps (30 trades,
  PF 1.746, max drawdown 2.87%) but is not promoted. Verdict: no candidate,
  underpowered; 2024 not opened.

### Changed

- `run.json` accepts an optional `model_timeframes` ladder. The model computes
  only the selected timeframes while the data engine still builds the full data
  ladder; the selected timeframe's model output is unchanged. The SR2 cells
  dropped from minutes to seconds.

### Fixed

- The SR9 data configs resolve the source path from `config/sr9/data` with three
  parent levels; the previous path skipped one too many and could not rerun.
- The event-composite strategy accepts registered signal subtypes above 7; it
  previously rejected `signal.vwap_rejection` (subtype 14) even though the
  registry marks it a signal. Diagnostics remain rejected.
- The SR5 absorption count gate now filters on the unique event code 52; the
  first gate also matched `signal.absorption_break` (code 51). The corrected A1
  count is 5 long / 8 short; the underpowered verdict is unchanged.
- The model condition evaluator accepts float `min`/`max` bounds for continuous
  readings such as `rvol_ratio` and `atr`; integer `values` is unchanged.
- The strategy event snapshot selects its event window by binary search over
  the availability-sorted event batch instead of rescanning the full batch on
  every execution bar. The selected events are unchanged; a one-year 1-minute
  cell no longer spends its runtime in a quadratic scan.

## [0.5.0] - 2026-11-07

### Added

- Workflow index, tier runbooks for model research, model change, strategy
  research, and portfolio research, and engineering workflows for requirements,
  release/operations, deprecation, and recordkeeping.
- Workflow and record templates, including the workflow skeleton, policy change,
  data change, release, deprecation, and requirements records.
- Workflow, changelog, and partition checkers, with CI coverage.
- Current improvement run adapter (`tools/improvement/run_current.py`) and the
  `quantrule.improvement-run/v2` manifest.
- Issue templates for task, audit, refactor, research programme, data, policy,
  release, deprecation, and remediation work.
- Workflow lab tutorial.

### Changed

- `AGENTS.md`, `README.md`, and `docs/README.md` now describe the current S3
  command surface and point to the workflow index.
- The improvement run contract is `quantrule.improvement-run/v2`; v1 is
  historical.
- `data/partitions.json` uses canonical instrument IDs with aliases for the
  historical research configs.
- The improvement evidence extractor reads the current analytics, portfolio,
  qualification, and model bundles.

### Fixed

- Removed stale pre-S3 status claims from the workflow, architecture, policy, and
  model documentation.
- The improvement run adapter invokes `backtest run`, `qualify`, and
  `analytics evaluate` instead of the retired `backtest` command.

### Removed

- No runtime surface was removed in this change.

## Release rules

- `## [Unreleased]` accumulates entries until a release.
- A released section is `## [<version>] - YYYY-MM-DD`.
- Entries are grouped under `Added`, `Changed`, `Deprecated`, `Removed`,
  `Fixed`, or `Security`.
- One entry per meaningful user-facing or developer-facing change, not one per
  pull request. Internal refactors, test-only changes, CI-only changes, and typo
  fixes do not need an entry.
- A pull request that does not change user-facing or developer-facing behavior
  records "no changelog entry needed" and the reason in its description.
- Released sections are immutable. A correction is a new release or a dated
  addendum in the next release.
- A release tag `vX.Y.Z` has a matching `## [X.Y.Z] - YYYY-MM-DD` section and a
  release note at `docs/releases/<YYYY-MM-DD>/vX.Y.Z.md`.
- Published tags are immutable. A bad release gets a new tag; a published tag is
  never moved, deleted, or reused.
- The changelog is not a duplicate of the GitHub Project, the AI transparency
  log, or the audit/refactor/improvement records. Each layer answers a different
  question.
