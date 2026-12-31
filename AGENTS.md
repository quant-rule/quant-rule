# QuantRule — Agent Instructions

## 1. Project Context

QuantRule is a quantitative trading system that is multi-timeframe, rule-based, and OHLCV-candles-only. It focuses on performance and modularity, and it supports backtesting.

QuantRule ships as a distributed research platform for multiple individual users,
reached by two clients: a browser client and a command shell. They share one HTTP contract and one use-case layer, and are required to have feature parity; the shell is primarily for agents and the browser client is the human workstation. The services run on the operator's machine or on an internal host. There is no library offered to a third party to embed, no teams or multi-tenancy, no cloud provider, and no cloud
runtime. A capability is not complete until both clients can reach it; parity is enforced by a test.

The system is deterministic. Given the same input data and the same configuration, it must produce the same output every time. Any behavior that depends on wall-clock time, unseeded randomness, or iteration order of unordered collections is a defect, not a limitation. See section 12.

The system is improved through explicit workflows, indexed in [`docs/workflows/README.md`](docs/workflows/README.md). The index is the authority; the Engineering and Quant swarms are role groups, not workflow documents, and the strategy blueprint is the human-owned input, not a workflow. The human remains at the highest abstraction level; the workflows never replace human acceptance. The Improvement Workflow may conclude "no edge" and stop. The change history is recorded in [`CHANGELOG.md`](CHANGELOG.md).

## 2. Architecture and Data Flow

The system is a pipeline with four stages:

```
INPUT > DATA ENGINE > MODEL ENGINE > OUTPUT
```

- **INPUT — data sources.** Candles originate from one or more historic sources. Sources are interchangeable; nothing upstream of the data engine may assume a particular vendor, format, or transport.
- **DATA ENGINE — ingestion and processing.** Ingests candles from the application service, which performs the source access on the shell's behalf, then processes them and emits a time series of OHLCV candles per timeframe. The data engine owns candle normalization, timeframe construction, ordering, and gap handling. It knows nothing about indicators or strategies, and it never reaches for a source itself.
- **MODEL ENGINE — the analytical model.** Takes the candle series as input and produces a market state. **Indicator readings** compute the calculation families: exponential moving averages, relative strength index, average true range, relative volume, MACD, and confirmed swing pivots. **Event detection** turns those readings into published numbers: three shared event types — **level**, **divergence**, and **signal** — plus discrete per-indicator states and progression legs. The model publishes per-timeframe results only; cross-timeframe reporting views are computed outside the model run by a reporting consumer. Every indicator and event has one definition, one role, and one claim in the registry; a reading may feed several events, and each event states its own definition. The model layer publishes numbers — continuous values, ordinal codes, and discrete codes — and never words; labels are a presentation mapping in the shell.
- **OUTPUT — the market state.** The per-timeframe readings, states, confirmed levels, event records, progression legs, context, and coverage. Reports compute descriptive cross-timeframe views from those measurements; the strategy composes its own as-of context from events and states. The legacy Direction, Momentum, and Structure scores are retired and are not model outputs; the Progression series remains a published measurement.

The application service is not a fifth stage. It wraps the pipeline: it owns workspace, dataset, configuration, run orchestration, artifact I/O, and the shared pipeline-stage use cases both clients reach. The stages above describe data flow. The browser client and the command shell are the two clients through which that flow is reached. The shell keeps command parsing, terminal output, and rendering; the browser client keeps rendering and client state. Both speak `quantrule.api/v1` through the gateway and neither holds domain logic.

The deployment splits the system into two deployment planes, plus a separate research plane. The **data plane** is synchronous and deterministic: one run, a fixed order, content-addressed references. The **control plane** is asynchronous: submission, queue, retry, cancellation. Events never carry a model reading, never sit between pipeline stages, and never influence a strategy decision.

- **GATEWAY and WORKERS — the services.** Seven services, seven binaries, one image. `gateway` owns the HTTP boundary, email accounts, sessions, the static client, `data` owns ingestion and the catalog; `model` owns measurements; `backtest` orchestrates a run and owns the per-bar strategy/execution/portfolio fold; `strategy` validates signal-mode packs and computes signal artifacts; `evidence` owns provenance, the canonical digest, run records, and memory; `simulation` owns chart-first research. The engines are unchanged; data, model, and backtest are thin adapters over `quantrule-app`, strategy is a stateless adapter over `quantrule-app::signal`, evidence uses `quantrule-research`, and simulation uses `quantrule-simulation`. A service never reads another service's schema, never accepts a client path, and never renders a label.

- **THE RESEARCH PLANE.** `simulation` is a separate research plane, not one of the two deployment planes: synchronous, interactive, and hindsight by design. It reads a recorded bundle and never computes a model; it never writes a run artifact; no strategy, execution, or portfolio code may read it; it has no `run_id`, no canonical digest, and no queue message. A simulation run records an inputs digest and no output digest, because human marks are judgment, not computation.

- **BROWSER and SHELL — the clients.** The browser client is a Svelte single-page application served by the gateway. The command shell is an HTTP client with no engine dependency. Both own presentation only. The command set remains the stable agent interface. Windows and Linux are the supported browser and CLI platforms; macOS is unsupported. A capability that one client cannot reach is a parity gap, not a completed feature.

Invariants that the pipeline depends on:

- Multi-timeframe: each timeframe is a first-class series with the same shape and semantics as every other timeframe.
- Candles-only: the system consumes OHLCV. Tick data, order books, and other externally derived series are out of scope.
- Rule-based signals: signal generation is a deterministic rule over OHLCV candles. Statistical, machine-learning, and neural-network signal generation are out of scope; statistics is used only to evaluate and validate rule-based signals.
- Rule purity: the signal path uses only addition, subtraction, multiplication, division, comparison, clamp, sign, and rounding, with the single narrow exception of the fixed `log10` helper inside `choppiness_index` authorized by [`ADR-2026-12-17`](docs/adr/2026-12-17/choppiness-log.md); any other transcendental operation requires a new ADR. No statistical or fitted field may enter a model event value or a strategy decision.
- Configuration ownership: strategy is human-owned; model, execution, portfolio, and analytics are technical contracts validated against the data and portfolio configs. The strategy never contains an indicator or accounting rule.
- Layer isolation: the data engine never calls into the model engine, and the model engine never reaches back upstream. Dependencies point one way.
- Indicator and event roles: every indicator and event is registered as `signal`, `context`, or `diagnostic` with its own definition and claim. A strategy may read only `signal` and `context`; a diagnostic never enters a decision.
- Availability, not occurrence: a measurement that becomes knowable only later — a confirmed swing pivot, a divergence — records both when it occurred and when it became knowable, and it never reaches an earlier bar.
- No double counting: a reading may feed more than one event, but each event states its own definition, and a correlated event is not a second vote. A strategy names each event it uses once.

The Rust workspace holds one crate per pipeline stage, a shared application service, two domain crates, two contract crates, a shared runtime, the seven services, and the command shell:

- `crates/quantrule-data` — the data engine.
- `crates/quantrule-model` — the model engine, which depends on `quantrule-data`.
- `crates/quantrule-backtest` — the execution, portfolio, and generic strategy engines, which depend on `quantrule-model` and `quantrule-data`.
- `crates/quantrule-app` — the application service: workspace, dataset, configuration, model run, export, and the shared use cases both clients call. It depends on the three engine crates and holds no transport or research memory.
- `crates/quantrule-api` — the `quantrule.api/v1` contract types, including run, research, and diagnostic stage types. It depends on no engine crate.
- `crates/quantrule-service-api` — the `quantrule.internal/v1` contract types, including the run and diagnostic stage lifecycle and manifest types. It depends on no engine, runtime, or service crate.
- `crates/quantrule-research` — the research domain: hypothesis evaluation, expectancy, significance, drawdown, and comparison. It is pure and depends on no engine crate.
- `crates/quantrule-simulation` — the research plane: deterministic windows, marks, the hindsight oracle, check, and exit lab. It is pure and never feeds the signal path.
- `crates/quantrule-runtime` — configuration, health, storage, queue, migrations, shutdown, and the service client. It depends on `quantrule-api` and `quantrule-service-api`, never on an engine or `quantrule-app`.
- `crates/quantrule-gateway` — the gateway: profiles in the `gateway` schema, the static client, the proxy table, and health. It links no app, engine, or domain service crate.
- `crates/quantrule-data-service` — `qr-data`: the `catalog` schema, ingest, datasets, configs, inspection, and ladder.
- `crates/quantrule-deploy` — `qr-deploy`: the multi-host descriptor validator, env renderer, and deployment checker.
- `crates/quantrule-document` — deterministic, domain-neutral document model and tagged PDF renderer; no I/O, clock, or market readings.
- `crates/quantrule-governance` — `qr-governance`: repository governance and historical evidence; developer tooling, not a product service.
- `crates/quantrule-model-service` — `qr-model`: model compute and model bundles.
- `crates/quantrule-backtest-service` — `qr-backtest`: the run worker, the diagnostic stage worker and executor seam, strategy, execution, portfolio, and artifact objects.
- `crates/quantrule-strategy-service` — `qr-strategy`: a stateless adapter over `quantrule-app::signal` for signal-mode pack validation, signal-artifact computation, and metadata-only registration.
- `crates/quantrule-evidence-service` — `qr-evidence`: `runs`, `research`, and diagnostic `stage` schemas; provenance, canonical digest, run records, research memory, and the stage lifecycle and retention.
- `crates/quantrule-simulation-service` — `qr-simulation`: the `simulation` schema and the research plane.
- `crates/quantrule-shell` — the command shell, an HTTP client that depends only on `quantrule-api`.

The analytics research engine was retired in P3. Historical research output contracts remain under `docs/analytics/` as history; `quantrule-research` is the current research-domain crate, not the retired analytics engine.

The distributed platform was first released as v0.9.0 (prepared as v1.0.0) under `DIST-000`; the current release is v2.5.2. The current tree implements the 111-command gateway surface in `docs/architecture/command-surface.md` section 3 and [`docs/architecture/command-surface-reference.md`](docs/architecture/command-surface-reference.md), which the shell `help` renders from the same registry. `run submit` also accepts the optional `--model-artifact <id>` flag for a promoted run. The stage contract and the discovery gate are in the reference document.

The research artifact surface is implemented: `pack create`, `pack list`, `pack show`, `pack validate`, `pack freeze`, `pack retire`, `pack fetch`, `signal create`, `signal list`, `signal show`, `signal fetch`, and `run lineage`. Packs are definitions, signals are computed alpha, and neither is evidence. A deployment without the strategy service answers signal create with `503 service.unavailable`; pack and signal reads still work.

The Research surface is implemented: `research create`, `research validate`, `research submit`, `research list`, `research show`, `research compare`, `research decide`, `baseline list`, `baseline show`, and `invalidation list`. An improvement run is a coupled pipeline run; the config must carry a strategy, a succeeded digest is linked lazily, and an accepted decision requires the digest. The operations surface is implemented: `GET /operations` reports the diagnostic stage retention window and the last cleanup, and the browser Operations screen shows health, retention, and run verification. The target architecture is [`docs/architecture/stage-surface.md`](docs/architecture/stage-surface.md).

The decision stack above the pipeline is one-way:

```
STRATEGY (human) > MODEL (measurement) > EXECUTION (fills) > PORTFOLIO (accounting) > ANALYTICS (evaluation)
```

- The strategy is the human-owned, explainable rule. It reads the published event and state snapshot (event records, discrete states, confirmed levels, and bar identity), the as-of context derived from those published values, and its own position state supplied explicitly by the runner; it never computes an indicator, reads a statistic, or touches cash/P&L.
- The model measures and publishes numbers. It never reads strategy, execution, portfolio, or analytics.
- Execution fills decisions. It never decides direction.
- Portfolio accounts. It never decides a signal.
- Analytics evaluates. It never feeds a rule.
- Audits, refactor assessments, experiments, plans, the Audit Workflow, the Refactor Workflow, and the Improvement Workflow decide what to change; the Engineering roles implement.

The layer outputs, the model-information and EV definitions, the Phase 0
diagnosis, and the bounded autonomous campaign are in
[`docs/architecture/decision-layers.md`](docs/architecture/decision-layers.md).

Statistics is confined to evaluation and validation. No regression, correlation, p-value, optimization, fitted coefficient, percentile-driven entry/exit, or machine-learning model is part of the signal path. A model diagnostic may remain outside the signal path only if a boundary test proves the strategy cannot read it.

The analytical model's contract — the indicator and event definitions, the numeric output fields, the progression rules, and the validation boundary — is written down in `docs/model/`; the current research output contract is in `docs/workflows/run-contract.md`, and the research domain is `quantrule-research`. The system architecture baseline — the product kata, architecture characteristics, and style/quantum — is in `docs/architecture/`. The implementation follows the model and research contracts; the architecture baseline records the drivers behind them.

## 3. Coding Conventions

- **Toolchain.** The implementation language is Rust. Verify the actual installed toolchain and configuration before relying on version-specific APIs or flags. Do not assume that a documented or planned feature has already been implemented.
- **Formatting.** Format with `cargo fmt` and keep the result committed. Do not hand-format around rustfmt; if rustfmt output is wrong, change the rustfmt configuration deliberately and say so in the pull request.
- **Lints.** `cargo clippy --all-targets` must be free of warnings. Do not suppress a clippy lint to make the build pass. If a lint is genuinely inapplicable, allow it at the narrowest possible scope with a comment explaining why.
- **Naming.** `snake_case` for functions, modules, and files; `CamelCase` for types and traits; `SCREAMING_SNAKE_CASE` for constants and statics. Keep names descriptive of the domain (candle, timeframe, indicator, signal) rather than of the implementation. Do not add catch-all `utils`, `helpers`, `common`, `misc`, or `manager` modules. Use one term per concept across code, tests, docs, and commands; a rename is a reviewed change, not a drive-by edit.
- **Model and strategy identity.** A model, strategy, execution, portfolio, or policy identity is `<kind>:<line>@<YYYY-MM-DD>`. The line names the premise; the UTC date is the freeze date. A model and a strategy are independent namespaces; the run config names both. The contract is [`docs/architecture/identity-and-naming.md`](docs/architecture/identity-and-naming.md). Schema versions and content hashes are not identities.
- **Errors.** Library code returns `Result` and uses explicit error types. `unwrap` and `expect` are not allowed in library code; they are acceptable in tests and in binary entry points where a failure is unrecoverable and the message states what to do next. Library code must not panic on invalid input.
- **`unsafe`.** Not allowed without a written justification that explains the invariant being upheld and the consequences of violating it, plus explicit human approval.
- **Dependencies.** Adding a dependency is a decision, not an implementation detail. It requires approval (section 14) and must be justified in the pull request. Do not add a crate to work around a problem the standard library or an existing dependency already solves.
- **Purity.** Indicator and rule computation is a pure function of its inputs. No I/O, no clock, no randomness, no global mutable state. Read data from a passed-in parameter rather than fetching it. This rule binds the engines; the application service and the shell are where the impure work is allowed to happen.
- **Application service, service, and client boundary.** The application service owns workspace, dataset, configuration, model-run, export, and the shared use cases; research memory belongs to the evidence service. The server holds the seven services and no domain logic beyond orchestration. The shell and the browser client are thin clients: the shell owns command parsing and terminal rendering; the browser owns rendering and client state. Neither computes an indicator, applies a rule, or reshapes a model value. Source access belongs to the `data` service. A client never sends a filesystem path; it sends an identifier. The shell may hold session state between commands and may use randomness with an explicit seed (section 12); the browser may hold UI state; both pass explicit parameters into the API and never read them behind its back.
- **Profiles are user-owned organisational scopes.** Every record carries
  `profile_id`; the gateway proves the profile belongs to the session user.
  A user is the security boundary; a team or tenant is a separate decision.
  No document may call a profile a tenant. Identical bytes are shared, never
  duplicated.
- **Infrastructure is pluggable.** Database, object store, and queue sit behind traits. A service calls the trait, never a client library. A second implementation must not require a use-case change.
- **No Python.** The repository, gate, CI, release, and product image contain no Python interpreter and no `.py` file. Repository governance is the Rust `qr-governance` binary. The client toolchain is Bun; the image contains static assets, not a Bun runtime. A capability that computes a measurement, a chart, a mark, or a check ships as Rust.
- **Numbers, not words, at the gateway.** The model publishes numeric codes. The gateway forwards codes. Each client maps codes to words through one generated table. A service that renders a label is a defect, because two clients would drift.
- **Content over identity.** Stages exchange references, never payloads. A service that passes a reading series through HTTP instead of a content hash is a defect.
- **Command contract.** Every command has a stable contract: a name, its arguments, its output, and its error behavior. The command set is the product's public interface, and changing what an existing command means is a decision reserved to the human (section 14). A new capability arrives as a new command, not as a change to an old one.
- **Discoverability.** The command set remains the stable agent interface and every command is reachable from the shell help listing that names its arguments and output shape. The browser client must expose the same use cases for human use; a capability that only one client can reach is a parity gap, not a completed capability.
- **Time at the boundary.** The shell may read the clock, and passes what it reads to the engine as an explicit parameter (section 12). No engine reads the clock, and a clock value is never printed as part of a command's output, so what the user sees stays reproducible.
- **Causality.** An indicator or rule may not read a value from beyond the current bar. No future value may influence a past output, even to decide that no signal is present. A backtest that leaks the future is a defect, not a simplification.
- **Indicator roles and claims.** A reading is not owned by an axis. The same reading may feed more than one event, but each event states its own definition, role, and claim. A correlated reading is not a second vote, and a diagnostic measurement never enters a strategy.
- **Numeric model output.** The model layer publishes numbers, nulls, lists of numbers, and records of numeric values. It publishes no labels, no predictive confidence, and no state strings; the shell maps numbers to words. A missing measurement is null with an unavailable-reason code, and is never replaced by zero. A valid zero is a value. A deterministic data-completeness or event-strength number is not a probability.
- **Ordinal codes are counted, not averaged.** An ordinal or discrete code is published, counted, and compared. It is never averaged into a continuous number, and codes from different scales are never combined. A score defined inside one strategy condition from distinct discrete measurements is not an averaging of codes, and each measurement is counted once.
- **Event records.** An event record carries its type, its subtype, its source, its timeframe, the bar on which it occurred, the first bar on which it became knowable, its direction, and its measured values. It is appended once, when it becomes knowable, and it is not upgraded in place. An event is evidence, and it does not alter another event or a state value.
- **Modularity.** Keep modules cohesive and dependencies pointing one way (section 2). Introduce an abstraction only when it removes real duplication or encodes a real invariant, and never speculatively.
- **File size.** A source file stays under 1,000 lines where that is practical. A file that grows past it is split along its own seams, so that a cohesive module becomes several, unless a written justification says why it cannot be split. The line count is a prompt to look, not a target to hit: a cohesive module is not broken up for the sake of the count.
- **Public API.** Public items carry rustdoc. Doc examples must compile. Public behavior changes require a doc comment update in the same change. The Rust public API is internal to the workspace; the product's public interface is the command set (section 2).
- **Comments.** Explain why, not what. The code says what it does; the comment says why that way, and what would break if it changed.
- **Workflow contract.** Every workflow is indexed in [`docs/workflows/README.md`](docs/workflows/README.md) and carries a `Status:` line. A new workflow, or a change to a workflow's stages, roles, gates, or green criteria, is a human-approved methodology change. A workflow document that is not indexed does not exist.
- **Changelog.** [`CHANGELOG.md`](CHANGELOG.md) is the grouped release history, not a pull-request log. A meaningful user-facing or developer-facing change adds or updates an entry under `## [Unreleased]` in the release type that fits (`Added`, `Changed`, `Deprecated`, `Removed`, `Fixed`, or `Security`). A pull request that does not change user-facing or developer-facing behavior records “no changelog entry needed” and the reason. Do not add one row per issue or PR. Released sections are immutable; a correction is a new release or a dated addendum in the next release.
- **Record identity.** A record carries its stable ID, its status, its owner, and its links. An ID is assigned once and never reused. A record that is not in the record map in [`docs/workflows/recordkeeping.md`](docs/workflows/recordkeeping.md) is a defect.

### Architecture Principles

Apply these principles when designing, implementing, reviewing, or refactoring modules. They guide architectural decisions but do not override the explicit architecture, invariants, and constraints defined in this document.

1. **Low Coupling, High Cohesion.** Keep related responsibilities together and minimize dependencies between modules.
2. **Separation of Concerns.** Keep data ingestion, analytical computation, and shell I/O separate.
3. **Single Responsibility.** Give each module one cohesive responsibility and one primary reason to change.
4. **Explicit Module Boundaries.** Define each module's responsibilities, data ownership, inputs, outputs, and allowed dependencies.
5. **Unidirectional Dependencies.** Dependencies must follow the approved architecture. Lower-level or upstream modules must not depend on higher-level or downstream modules in ways that violate the pipeline.
6. **No Circular Dependencies.** Keep the dependency graph acyclic. A module must not depend on another module that indirectly depends on it.
7. **Encapsulation and Information Hiding.** Expose only what callers need. Keep implementation details private so internal changes do not unnecessarily affect other modules.
8. **Abstractions Only When Justified.** Introduce abstractions when they remove real coupling or duplication, or encode a genuine invariant. Avoid speculative abstractions and unnecessary indirection.
9. **Keep Domain Logic Independent of I/O.** Keep analytical computation pure and deterministic. Pass required inputs explicitly; do not access the filesystem, network, clock, or hidden global state from the model engine.
10. **Design for Independent Testing.** Modules should be testable using explicit inputs and predictable outputs.

When principles appear to conflict, follow the project's explicit architectural invariants and approved decisions. Prefer the simplest design that preserves clear boundaries, deterministic behavior, and maintainability.

## 4. Testing

- **Command.** `cargo test` must pass before a pull request is proposed. Do not weaken, remove, or skip a test to obtain a passing result.
- **Gate isolation.** Run the workspace gate with `tools/gate.sh`; it uses a target directory inside the worktree. Do not share a Cargo target directory across worktrees: a cached test binary can carry another worktree's absolute paths and fail a correct tree.
- **Change scope.** `tools/gate.sh --changed <range>` and `qr-governance gate plan` classify a change as `docs`, `governance`, `web`, or `full`. Docs, governance, and web scopes skip work that cannot observe the change; engine/shared paths, lockfiles, toolchains, CI, config, `docs/port-parity`, unknown paths, `main`, and releases run the full gate. A wrong skip is a defect. The CI `gate` aggregator fails when a needed job failed or was skipped. The contract is [`docs/workflows/change-scope.md`](docs/workflows/change-scope.md).
- **Unit tests** live next to the code they cover, in the same module. Integration tests live in the `tests/` directory of the crate that owns the code they cover, because a virtual workspace root holds no package and a root `tests/` directory is never compiled.
- **Causality tests.** An indicator or rule that consumes a series must have a test proving that its output for a given bar does not change when later bars are appended, changed, or removed. This is the direct test for the causality rule in section 3.
- **Determinism tests.** Any computation that participates in signal generation must have a test asserting that the same input yields the same output across repeated runs, across a reordered collection, across a change in the iteration order of any unordered map or set it traverses, and across a different split or scheduling of the work. This is the direct test for section 12.
- **Golden tests.** Indicator and rule output is compared against a checked-in fixture of expected values, so a numerical or structural regression fails loudly rather than silently. Fixtures are data, not code, and are regenerated deliberately — never casually — when an intentional change alters expected output.
- **Property tests** cover invariants that should hold across the whole input space, such as output length matching input length, monotonicity, and the absence of values that were never supplied.
- **Backtest reproducibility.** A backtest over a fixed input and configuration is expected to produce byte-identical results across runs. This is covered by a test, not just asserted in prose.
- **Strategy validation.** A claim that a rule is profitable reports in-sample and out-of-sample results, cost assumptions, and every variation tried. Out-of-sample evidence is required before the claim is called promising; a backtest on the tuning sample is not validation.
- **Edge cases.** Explicitly cover: an empty series; a series with a single candle; input shorter than an indicator's required history; a timeframe boundary where candles do not align; gaps and missing candles; a candle with zero volume; and equal highs or lows where a rule must choose a tie-breaking behavior.
- **Model-layer tests.** Every indicator and every event has a causality test, a determinism test, a golden fixture, and edge-case coverage: an empty series, a single candle, a series shorter than the required history, an unaligned timeframe boundary, a gap, a candle with zero volume, and equal highs or lows where a tie must be broken.
- **Run and strategy tests.** The run loader validates every cross-config rule; `run status` and `run fetch` are tested as printed output. The strategy decision artifact is tested as executed output, and a boundary test proves the strategy input exposes only registered signal/context events and states, confirmed levels, bar identity, and the as-of context derived from them; the separate position argument is the strategy's own state, not a market reading.
- **Feasibility preflight tests.** The preflight has unit tests for the ATR and cost arithmetic, the pass and fail verdicts, a 4:1 fade that fails, a cost-negative target that fails, a 1:2 design that passes, and a timeframe above 1 hour that fails. The tool reads no backtest outcome; a regression test on the recorded feasibility fixture proves the 4:1 fade is rejected.
- **Audit regression guards.** A fix for an audit finding carries a regression test that fails before the fix and passes after it, or a written reason why a fail-before test is impossible.
- **Improvement-run reproducibility.** A run record names the data versions, configs, partitions, costs, and matrix; the same manifest and config reproduce the same artifacts.
- **Event tests.** An event appears only at or after the bar on which it became knowable, one underlying occurrence is never emitted twice, the level-event precedence is respected, and a divergence is never emitted before the pivot that confirms it has become knowable.
- **Progression tests.** A leg's stage is null while its origin is unconfirmed or its target is unstable, every lifecycle code is reachable, and a target revision changes the target version without a price movement.
- **Aggregation tests.** A reporting cross-timeframe view uses a method that suits its measurement: ordinal codes are counted rather than averaged, and every view names the timeframes it came from. The strategy context has its own causality and determinism tests.
- **Isolation.** Tests are five tiers. The accounts development overlay uses a loopback Mailpit sink and `tools/accounts/`; it is not a sixth product service and is never in the release image. **Fast — unit and integration** tests do not reach the network, the filesystem outside the repository, or a live market; they use the in-process transport fake, run in `tools/gate.sh`, and are required on every pull request. **Composed** tests run against the real Compose stack (services, database, queue, and object store), are opt-in through `tools/test_tiers.sh composed` against a stack started by `make up`, and are required before a release; the suite checks `/health` and `/version`, then submits two equivalent runs through the gateway and compares their canonical digest. **Multi-host** tests run `tools/test_tiers.sh multi-host`, start the six services of the v2 profile on separate container addresses, and are opt-in; the v3 profile adds the seventh service, and the real three-host LAN run is not part of the supported programme. **HA** tests run `tools/test_tiers.sh ha`, which dispatches to `deploy/v3/test.sh`; they deploy the v3 Swarm profile on the single-host three-VM lab, drain one worker and stop one manager, and are opt-in. `--preview` is Docker-free; the maximum is `Simulated HA`; `Real HA` is a permanent non-goal (ADR-PC-001); a preflight that is not met prints `UNVERIFIED` and exits non-zero. **Port parity** tests compare a ported computation with golden fixtures captured from the retired implementation, match every numeric value to 1e-9, and are registered in `docs/port-parity/registry.json`; `qr-governance check --checker port-parity` runs in the gate and a port without that evidence is not complete. No tier depends on the wall clock, the execution order of tests, or the machine it runs on.
- **Distributed contract tests.** A service boundary has a test proving the gateway cannot reach an engine, that no client path reaches a use case, and that two submissions of the same inputs produce one run.
- **Scale invariance.** Shardable work has a test asserting that one worker and N workers produce the same canonical digest.
- **No partial publish.** A killed worker leaves no visible artifact and no `succeeded` run; the test kills the process mid-run.
- **Port parity.** A ported research computation carries a golden fixture captured from the retired implementation, matches to 1e-9, and is registered in `docs/port-parity/registry.json` with a comparison test. `qr-governance check --checker port-parity` fails the gate when the registry, fixture, marker, or test is missing. A port without parity evidence is not complete.
- **Shell tests.** A command is tested by running it and asserting on what it printed, against fixture data and a fixed configuration. A command's output is observable behavior, not a side effect.
- **Rendering.** The rendered output is deterministic (section 12): the same command over the same data and configuration prints the same text, byte for byte, whether it was typed at the prompt or passed to a non-interactive invocation.
- **Performance-sensitive paths** are covered by a benchmark when a change is expected to affect them, and the benchmark result is reported in the pull request rather than left unmentioned.
- **Coverage claims** must reflect what a test actually exercises. A passing test that does not reach the behavior in question does not prove that behavior.

## 5. Documentation

- **Rustdoc** on public items, with examples that compile. `cargo doc` must build without warnings.
- **Module docs** with `//!` at the top of a module that explain the module's role and its boundary against neighboring modules.
- **README** is updated in the same change as any user-facing behavior change.
- **Command reference.** The command set is documented — the name of each command, its arguments, its output, and a worked example — in the README or under `docs/`. A change to a command's contract updates that reference in the same pull request.
- **Concise documentation.** A table or a short statement carries the same information more clearly than a paragraph of prose, and prose that repeats a table is noise. Keep the context a reader needs in order to act, and drop the rest.
- **Length caps.** A living architecture document stays at most 170 lines; a reference document at most 330; an architecture decision record at most 110; a tutorial at most 200. The caps apply to current documents from 2026-11-12 and are enforced by `qr-governance check --checker doc-length`. A historical record is never rewritten to fit a cap.
- **Repository layout** under `docs/`. Work-item documents use `docs/<kind>/<YYYY-MM-DD>/<file>.md`: the kind comes first, then the UTC date of the work item, then the file. Living system documents sit directly under their kind, as `docs/architecture/<file>.md`. The cross-interface design contract is the one living document at `docs/design.md`, because it spans both clients. A kind directory is created when it is first used, not before. `docs/README.md` is the index of the tree and sits outside this layout.
  - `docs/design.md` — the cross-interface design contract: shared philosophy, visual language, navigation, CLI and GUI rules, research presentation, and the parity checklist. Read it before user-facing CLI or GUI work, per section 15.
  - `docs/architecture/<file>.md` — the living system documentation: overview, product kata, architecture characteristics, style/quantum, and cross-cutting views. Decisions remain in `docs/adr/`; model, config, and report contracts remain in their own kinds.
  - `docs/course/{architecture,methodology}/{src,deliverables}` — course submission sources and generated PDFs; the source Markdown is authoritative.
  - `docs/execution-plans/<YYYY-MM-DD>/<issue>-<slug>.md` — approved execution plans, per section 11.
  - `docs/ai-transparency-log/<YYYY-MM-DD>/<issue>-<slug>.md` — the AI transparency log required by section 6. One file per work item, named to match its execution plan.
  - `docs/model/<YYYY-MM-DD>/<file>.md` — the analytical model's contract: the indicator and event definitions, the numeric output fields, the progression rules, and the validation boundary. The implementation follows it.
  - `docs/tutorials/<YYYY-MM-DD>/<file>.md` — end-to-end procedures that run the product through shell commands, including role labs.
  - `docs/adr/<YYYY-MM-DD>/<file>.md` — architecture decision records, describing the decision, the alternatives considered, and the consequences.
  - `docs/audits/<YYYY-MM-DD>/<scope>-audit.md` — read-only findings, evidence, and remediation options. `docs/audits/README.md` is the index/template.
  - `docs/refactors/<YYYY-MM-DD>/<scope>-refactor.md` — read-only structural findings, evidence, and refactor options. `docs/refactors/README.md` is the index/template.
  - `docs/governance/<YYYY-MM-DD>/<file>.md` — the improvement charter, green criteria, autonomy, and stop conditions.
  - `docs/workflows/<file>.md` — the living workflow contracts, indexed in [`docs/workflows/README.md`](docs/workflows/README.md): Audit, Refactor, Expert Assessment, Engine Execution, Backtest, End-to-End Verification, Full-Run, Improvement, Run Contract, Research Swarm, Model Research, Model Change, Simulation Research, Strategy Research, Portfolio Research, Data Lifecycle, Requirements & Design, Execution Plan, Change Scope, Release & Operations, Deprecation & Retirement, and Recordkeeping.
  - `docs/workflows/templates/<file>.md` — the workflow and record templates. The workflow template is the skeleton for a new workflow document; the record templates are data, release, deprecation, and requirements records.
  - `docs/manual/<file>.md` — the living user manual: one chapter per journey, command and GUI reference, glossary, and troubleshooting.
  - `docs/releases/README.md` — the release index and tag rule; `docs/releases/<YYYY-MM-DD>/<tag>.md` is the release note for one tagged release.
  - `docs/improvement/<file>.md` — the committed improvement registry: run index, baselines, invalidation tombstones, and the run record template.
  - `docs/port-parity/README.md`, `docs/port-parity/registry.json`, `docs/port-parity/<id>.golden.json` — the port-parity tier's registry, fixture layout, and evidence, checked by `qr-governance check --checker port-parity`.
  - `docs/assessments/<YYYY-MM-DD>/dossier/` and `docs/assessments/<YYYY-MM-DD>/diagnosis/` — self-contained expert assessment dossiers and diagnoses, always in Markdown and PDF, under the UTC date folder matching the assessment ID.
  - `docs/config/<YYYY-MM-DD>/<file>.md` — run, strategy, and engine configuration contracts.
  - `CHANGELOG.md` — the grouped release history. Meaningful user-facing or developer-facing changes are recorded by release and type; the changelog is not a pull-request index.
- **Plans live in the repository.** An execution plan drafted outside the repository is a scratch copy, not the plan of record. Before implementation, it is written to `docs/execution-plans/<YYYY-MM-DD>/<issue>-<slug>.md` and committed. No implementation begins until that file exists.
- **Documentation follows the code.** A change that invalidates a documented behavior updates that document in the same pull request, not in a follow-up.
- **No stale documentation.** If a document describes behavior that no longer exists, the change that removed the behavior removes the description.

## 6. AI Use Policy

### AI transparency log

Record material AI contributions in `docs/ai-transparency-log/<YYYY-MM-DD>/<issue>-<slug>.md`, one file per work item, named to match its execution plan where the work item has one, including assistance with documentation, implementation, testing, architectural analysis, audit, planning, and experiment triage.

Each entry must record:

- Date and tool. The date is UTC (section 12).
- Intent and boundary.
- Verification and evidence.
- Learning, including relevant suggestions that were rejected or corrected.

Record actual usage, not idealized examples. Distinguish proposed work from implemented work, and verified claims from assumptions. Never invent test results or verification evidence. Do not put credentials, secrets, or unnecessary sensitive information in the log.

## 7. Git Workflow and Pull Requests

Default workflow: GitHub Flow.
QuantRule uses short-lived task branches and pull requests. Do not introduce full Gitflow (develop, release/*, and hotfix/*) unless the human explicitly approves a change to the release strategy.

`main` is the shared integration branch.
Work on one logical task per branch.
Never work directly on `main`.
Keep changes focused and branches short-lived.
Do not mix unrelated changes in one pull request.

### Branch Naming

Use the following conventions:

- `feat/<issue>-<slug>` — new functionality.
- `fix/<issue>-<slug>` — bug fixes.
- `docs/<issue>-<slug>` — documentation.
- `test/<issue>-<slug>` — test-related changes.
- `refactor/<issue>-<slug>` — structural changes without intended behavior changes.
- `arch/<issue>-<slug>` — architecture documentation and decision artifacts.
- `chore/<issue>-<slug>` — maintenance and tooling.

When no issue number exists, use a concise descriptive slug without inventing an issue reference.

### Branch Preparation

Every issue is worked in a dedicated Git worktree and on a dedicated branch. The worktree is the default, not an exception: a session that starts in the project root, in another worktree, or anywhere else still works in its own worktree for the task it was given.

Before changing Git state:

- Inspect the current working directory, the current branch, and the uncommitted changes, with `git status --short --branch` and `git worktree list`.
- Inspect the relevant history and the existing remote configuration.
- Check for uncommitted changes and preserve all unrelated work.
- Inspect the existing worktrees and branches, and confirm that the requested branch and base branch are appropriate.
- Follow the approved execution plan for branch creation.
- Use the latest available `main` as the starting point when appropriate, unless the approved plan names a different base. Never discard, overwrite, reset, or stash existing work without explicit approval.

Creating the worktree:

- Leave the project directory on `main`. A task does not switch the project directory to its own branch.
- Create the task's worktree in a sibling directory named `<repository>--<task-slug>`, for example `quant-rule--32-agent-guidelines`, so that the path itself says which task owns it.
- Name the branch with the conventions above, `<type>/<issue>-<slug>`.
- Reuse an existing worktree for the same task when one is already present, and keep the task's ownership, its issue status, its execution plan, and its write boundaries consistent with the plan.

Working in the worktree:

- The session starts in its worktree and continues in it. A file edited in the project directory is not the task's file.
- Never switch the branch of a working directory that another session is using. A branch switch in a shared directory changes that session's files underneath it.
- Never assume that a new terminal tab isolates the working files. The directory is what isolates them.
- If a session cannot be started in the correct worktree automatically, ask the human to open one there rather than continuing in the original directory.
- The implementation, verification, commit, push, pull request, and merge workflow is unchanged, and every approval gate still applies.
- A merged task's worktree and local and remote branches are removed before the final report; see section 9.

### Commit Convention

Use Conventional Commit-style messages:

- `feat: add ema crossover rule`
- `fix: correct swing high detection`
- `docs: document the system overview`
- `test: cover multi-timeframe alignment`
- `arch: document modular monolith decisions`
- `chore: update development tooling`

Each commit should represent a coherent change. Do not amend shared commits, rebase published branches, force-push, or rewrite history without explicit authorization.

### Release Tags

- A release tag is `vMAJOR.MINOR.PATCH` and is annotated.
- It is created from `main` after the release pull request merges, only when the full gate passes, `CHANGELOG.md` has the matching `## [<version>] - YYYY-MM-DD` section, the release note exists at `docs/releases/<YYYY-MM-DD>/<tag>.md`, no Critical audit finding is open on the changed path, and the human authorizes it.
- A published tag is never moved, deleted, or reused. A bad release gets a new tag and a release note that supersedes the old one.
- A local tag that was never pushed may be deleted before publication.
- Historical tags are retained. Do not create new tags in their format without a human decision.
- No date-based tags, no `latest`, and no tag per pull request.
- The release index and the full rule are in [`docs/releases/README.md`](docs/releases/README.md).

### Pull Request Requirements

A pull request must include:

- **Summary:** What changed and why.
- **Scope:** What is included and deliberately excluded.
- **Workflow:** The workflow used, with a link to its document in `docs/workflows/`.
- **Issue:** A link to the relevant issue, when one exists.
- **Claim type:** One of `Problem Claim`, `Behaviour Claim`, `Outcome Claim`, or `ADR (Architecture Decision)`.
- **Records:** The audit, refactor, run, programme, data, release, or deprecation IDs that the change advances.
- **Verification:** Commands actually executed and their observed results, in a table.
- **Changelog:** The `CHANGELOG.md` release entry added or updated, or the reason no entry is needed.
- **Quant validation:** The Quant Validator's record, or the reason the change does not require one, when the change alters model or strategy behavior.
- **Risks:** Relevant security, data, migration, compatibility, or operational risks.
- **AI transparency:** A reference to material AI contributions recorded in `docs/ai-transparency-log/<YYYY-MM-DD>/<issue>-<slug>.md`, when applicable.

Run the relevant checks before proposing a pull request. Review the complete diff for unrelated changes, generated files, secrets, and accidental modifications.

## 8. Issue, Commit, Pull Request and Response Text

Keep every issue, commit message, pull request, and response to the human brief, human-readable and in the same format every time.

### Claim type

Every issue and pull request carries exactly one claim type. The claim type is
the boundary of what the work is allowed to claim; it is not the workflow and it
is not the board status.

| Claim type | Meaning |
|---|---|
| `Problem Claim` | Consequential user friction that exists independently of the software. |
| `Behaviour Claim` | A verifiable system rule, action, or state change. |
| `Outcome Claim` | A measurable real-world impact after the software is used. |
| `ADR (Architecture Decision)` | A recorded structural choice, its context, and its trade-offs. |

If a work item needs more than one claim type, split it. A missing claim type
keeps the issue in `Todo`. The pull request states the issue's claim type again.

### Issue format

Keep the whole body under roughly 15 lines:

```
Goal: two or three sentences.
Scope: short bullet list.
Done when: short bullet list of observable conditions.
Claim type: one of the four claim types.
```

### Audit format

An audit is one dated document under `docs/audits/<YYYY-MM-DD>/`. It carries a
findings table with `ID`, `Severity`, `Area`, `Finding`, `Evidence`, `Impact`,
`Options`, `Recommended`, `Verification`, `Status`, and `Links`, plus a detail
block per finding. Evidence must be reproducible. Critical and Major findings
carry at least two remediation options. The audit is read-only: it does not
modify code, tests, issues, or PRs.

### Refactor format

A refactor assessment is one dated document under `docs/refactors/<YYYY-MM-DD>/`.
It carries a findings table with `ID`, `Impact`, `Area`, `Finding`, `Evidence`,
`Principle`, `Options`, `Recommended`, `Verification`, `Status`, and `Links`,
plus a detail block per finding. Evidence must be reproducible. High and Medium
findings carry at least two remediation options. The assessment is read-only: it
does not modify code, tests, issues, or PRs. The full template is
`docs/refactors/README.md`.

### Improvement run record format

An improvement run is a v3 pre-registration in the evidence service's
`research.improvement_runs` table, per `docs/workflows/run-contract.md`. It
records the human-owned protocol, gateway references, the linked pipeline run,
the canonical digest, the state, the decision, and the note. `data/improvement/`
and the dated `docs/improvement/` run records were purged on 2026-12-12 and
remain in Git history; the current local improvement files are an index and
template boundary, not a run store; historical v2 records remain in Git
history. Pre-reset experiment records under
`docs/experiments/` remain historical.

### Commit format

Conventional Commit subject; body of at most five short lines saying what changed and why.

### Pull request format

Summary (two or three sentences), `Closes #issue`, Workflow (the workflow used and its document), Records (the IDs advanced), Changes (short bullets), Verification (a table with the command and the observed result), Changelog (the release entry added or updated, or the reason none is needed), Risks (or "None"). Do not restate the issue, do not pad with prose. State the claim type as one of `Problem Claim`, `Behaviour Claim`, `Outcome Claim`, or `ADR (Architecture Decision)`. When the change alters model or strategy behavior, include `Quant validation:` with the validator record or the reason it is not applicable. When the change is documentation or tooling only, state that no Quant Validator record is required and why.

### Response format

Every final response to the human ends with a single closing line stating what is required from the human. This applies whether the response reports completed work, a blocker, or a question for the human to decide. It does not apply to intermediate messages inside a longer session.

- The closing line is the last thing in the response. Nothing follows it.
- The line is **bold**, so it is visually distinct from the body of the response.
- The line is **at most one phrase long**. A phrase, not a sentence: a sentence carries its own clause and can hide a second instruction inside it. Write `**Review PR #4**`, not `**Please review PR #4 and then confirm the board status before I move on.**`
- The line states either the action required from the human, or that none is required.
- When the work is complete and nothing is needed, the line says so: `**No action**`. Do not invent a pending action to fill the line.
- A merged task is not complete while its worktree or local/remote branch remains. When cleanup remains, the closing line is `**Clean up**` (or an equally explicit cleanup phrase), never `No action`. Only after the worktree and branches are removed may a later response end with `**No action**`. Cleanup means the worktree and branches; the `Done` board item is never removed.
- When several actions are needed, name the single next one. The rest belong in the body of the response.
- When the response is a blocking question, the question itself is the action, and the line states what the human needs to decide.
- This rule governs the agent's own response to the human. The formats above govern artifacts written into the repository. Both apply to the same piece of work.

Apply this rule to the final response of every task, including a task that ends with nothing to do.

## 9. Git Approval Gates

Creating a task branch and its worktree may be included in an approved execution plan. The following require separate explicit human authorization unless the human's current instruction explicitly requests the operation:

- Creating commits.
- Pushing to a remote.
- Creating or updating a pull request.
- Merging or enabling automatic merging.
- Creating releases or tags.
- Moving, deleting, or reusing a published tag.
- Deploying to any environment.
- Deleting branches or performing destructive Git operations.

**Merged-task cleanup is mandatory.** After a task's pull request has been accepted and merged and its acceptance criteria have been verified, the task is not complete until its worktree is removed and its local and remote task branches are deleted. This cleanup needs no separate authorization. Cleanup removes the worktree and branches only; it never deletes, archives, removes, or edits a board item, and the `Done` item stays on the board as history. Before cleanup, run `qr-governance worktree check <worktree>`. The check also reports local containers whose Compose project or bind mount references the worktree; stop that stack with `make down` (or `make accounts-down`) before removal, and do not remove the worktree while the check reports a container blocker. If it reports local data, run `qr-governance worktree archive <worktree> --dest <external-root>/worktree-archive` and record the archive manifest in the task record. Do not remove the worktree until the check passes; if a file cannot be classified, preserve the worktree and report a blocker instead of deleting anything. Do not report completion, "no action", or a clean handoff while a merged task's worktree or local/remote branch remains. The completion report says `Clean up` while cleanup remains; `No action` is reserved for after the worktree and branches are removed. The only exception is an explicit human instruction to retain it for a named follow-up; record that exception in the task record. Every other destructive Git operation keeps its gate.

The human remains responsible for final acceptance. A pull request may be merged by its author once the required checks pass; a separate approval review is not required. An AI may merge a pull request it authored when the human's current instruction explicitly requests the merge.

Branch protection, required checks, and merge restrictions may be configured in GitHub; this project is worked by one person, so the workflow assumes the author merges their own pull request after the checks pass. Instructions in this file describe expected behavior but do not independently enforce repository permissions.

### Issue Status Lifecycle

Every issue is tracked on the project board and moves through a fixed four-stage
sequence. The board status is the source of truth for what is being worked on.

- **Todo.** A newly opened issue starts in `Todo`. It has been filed but no work
  has begun. It carries a claim type.
- **In Progress.** Move the issue to `In Progress` before the first change is
  made to the working tree. Set `Start date` to the UTC date. Create the task
  worktree and branch.
- **In Review.** Move the issue to `In Review` when the pull request is open, the
  required checks are green, and the human review gate is requested. The agent
  does not move an item to `Done` while it is in review.
- **Done.** Move the issue to `Done` only after the human accepts the work, the
  pull request is merged, the acceptance criteria are verified, and the task
  worktree and branches are removed. Set `Closed date` to the UTC date.

Rules for the lifecycle:

- Update the board status as part of the work, not as a separate task. A status
  change is part of the same change that advances the issue.
- Every issue has exactly one claim type before it leaves `Todo`. A missing claim
  type is a workflow defect and keeps the issue in `Todo`.
- Set `Start date` once when the issue first enters `In Progress`. Do not
  overwrite it. If work stops and returns to `Todo`, keep the original start date
  and record the stop in a comment.
- Set `Closed date` when the issue enters `Done`. A `Done` item is terminal and
  keeps its `Closed date`; follow-up work is a new issue linked to it.
- If review requests changes before the item is `Done`, move the issue back to
  `In Progress` and keep the original `Start date`.
- One leaf issue is `In Progress` at a time unless the human explicitly
  authorizes parallel work. Several items may wait in `In Review`.
- Moving an issue to `In Progress` requires no separate approval. Moving it to
  `Done` requires human acceptance and a merged pull request.
- The board status and the issue's own state are independent. A `Done` board item
  may still be open on GitHub, and an open GitHub issue may still be in `Todo`.
- An issue with sub-issues is a container. Its acceptance criteria cover its own
  deliverable, and the work it delegates is stated in the criteria of its
  sub-issues. A container is `In Progress` while any child is `Todo` or
  `In Progress`; `In Review` when all open children are `In Review` or `Done`
  and at least one is `In Review`; and `Done` only when every child is `Done`.
- The board is kept in step by workflows rather than by hand. A repository
  workflow owns `State`, `Item type`, and backfills `Start date` and `Closed
  date` when they are empty; it never overwrites a date the agent set. It
  recomputes a container's `Status` from its children. The agent owns the leaf
  `Status`, the `Claim Type`, and the two dates.
- The built-in workflow may mark an item `Done` when its issue is closed. Closing
  an issue before the review gate is a workflow defect; the correct close follows
  the `Done` transition.
- If work stops before the item is `Done`, the issue returns to `Todo` unless it
  is genuinely still in progress.

### Audit, refactor, and improvement tracking

Audit documents, refactor assessments, improvement run records, and pre-reset
experiment records are repository artifacts, not board items. The board tracks
the remediation issues/sub-issues and their PRs. An audit finding has its own
status in the audit document: `Open`, `Triaged`, `Planned`, `In progress`,
`Fixed`, `Verified`, `Won't fix`, `Duplicate`, or `Stale`. The Planner moves a
finding to `Triaged`/`Planned`; execution/PR moves it to `Fixed`; the Improvement
Verifier alone moves it to `Verified`; the human alone decides `Won't fix`.

A refactor finding has its own status in the assessment: `Open`, `Triaged`,
`Planned`, `In progress`, `Refactored`, `Verified`, `Deferred`, `Won't refactor`,
`Duplicate`, or `Stale`. The Refactor Planner moves a finding to
`Triaged`/`Planned`; execution/PR moves it to `Refactored`; the Refactor Verifier
alone moves it to `Verified`; the human alone decides `Deferred` or
`Won't refactor`.

Improvement runs are tracked by the run contract in
`docs/workflows/run-contract.md`, not by the board.

### Decomposing an issue into sub-issues

An issue that grows too large, or that comes to hold more than one deliverable, is split into sub-issues. The rules for the split:

- Each sub-issue is one coherent deliverable that can be verified on its own. A part that cannot be reviewed, tested, or merged by itself is not a sub-issue.
- Each sub-issue states its scope, its acceptance criteria, and the sub-issues it depends on.
- Split along the deliverables, not along convenience. A part that shares no output with its neighbours belongs to its own sub-issue.
- The parent keeps the overall objective and the criteria for the whole, and the progress is tracked through its sub-issues.
- Do not fragment for its own sake. One deliverable is one sub-issue, and a sub-issue smaller than the work of specifying it is not a sub-issue.
- A sub-issue follows the same lifecycle, the same board status rules, and the same approval gates as any other issue.

### Board Contents

The board holds both the issue and the pull request that closes it. The human reads the board to see what is in flight and what is done, and neither kind of item is optional to them.

- A pull request that closes a tracked issue is added to the board by GitHub's own automation, within a second of being opened and without anyone asking for it. A board item is therefore not evidence that something was added on purpose, and the `Item type` field is what tells an issue from a pull request.
- The `Item type` field carries `Issue` or `Pull request` on every item. An item without a value is a defect, not a new kind of item. A pull request that the automation adds arrives without a value, so it is labelled when it appears.
- The `State` field carries `Open` or `Closed` on every item, and a merged pull request is closed. The built-in date fields are not populated on this board, so `State` is the only field that says whether an item is still open.
- The `Claim Type` field carries exactly one of `Problem Claim`, `Behaviour Claim`, `Outcome Claim`, or `ADR (Architecture Decision)`. An item without a claim type is a defect; it stays in `Todo` and is flagged for repair.
- An issue and its pull request share a title, so the board is read with `Item type` and `Claim Type` in view. `Labels` is a second signal in this repository, where issues carry labels and pull requests do not; that is a property of how issues are labelled rather than a rule, and nothing depends on it.
- The `Status` field is the source of truth for the lifecycle. It has four options: `Todo`, `In Progress`, `In Review`, and `Done`.
- The `Start date` field records the first `Todo -> In Progress` transition. The `Closed date` field records the `In Review -> Done` transition. Both are UTC dates. A `Done` item keeps `Closed date` and is never reopened; a stopped item keeps `Start date`.
- **The board is append-only history.** No agent, script, or automation may delete, archive, remove, or bulk-clean a board item, in any status, under any circumstances. `Done` items stay on the board after the issue closes, the pull request merges, and the task worktree and branches are removed. Worktree and branch cleanup never touches the board. The `Done` status option, the `Done` view, and the board's history fields are never deleted, renamed, or cleared. A `Done` item is terminal: it is not reopened or moved back to an earlier status; follow-up work is a new issue that links to it. A correction to a done item is a field edit or a comment, not a removal. The only board writes are field updates and comments.
- The `All items` view lists every item in one table: open issues, closed issues, and pull requests. The `Board` view separates the same items across the four lifecycle columns. The `Review queue` view filters `Status = In Review`. The `Missing claim type` view filters an empty `Claim Type`.
- A view that cannot be configured through the API is configured by the human in the browser. The `Timeline` view is one: the API sets its name and layout but not the date field its timeline is drawn from, so the human picks that axis, and the board's `Start date` and `Closed date` fields are what it draws.

## 10. Agentic Engineering and Role Definitions

AI agents operate under explicit responsibilities and permissions. Role separation exists to improve traceability, verification, and the detection of mistakes—not to transfer decision authority away from the human.

The quant roles below specialize the engineering roles; they do not replace them. The human-readable companion is `docs/roles/2026-10-29/quant-roles.md`; this section is normative.

### Operating swarms

The roles below operate in four groups. They are not four independent decision
authorities.

| Swarm | Roles | Delivery authority |
|---|---|---|
| Engineering | Orchestrator, Architect, Implementation, Test, Code Reviewer, Security, Release | Code, tests, PRs, technical execution |
| Quant | Quant Researcher, Quant Developer, Quant Validator | Model/strategy hypotheses and independent validation |
| Audit Workflow | Audit, Planner, Improvement Verifier | Audit, remediation plan, closure verification |
| Improvement Workflow | Loop Governor, Result Analyst, Triage Officer | Run, results, review, new hypothesis |

The **Engineering** and **Quant** swarms are the two delivery sides. The Refactor
Workflow is an Engineering workflow; its four roles specialize the Architect,
Planner, Implementation, and Code Reviewer roles. The Audit Workflow and
Improvement Workflow are cross-cutting oversight; they do not implement or
approve. The human is above all four groups.

### Human Developer — Decision Owner

The human is the sole final authority for project decisions.

Responsibilities:

- Approve requirements, priorities, scope, and non-goals.
- Decide business, architectural, methodological, technical, security, and operational questions that are not already explicitly settled.
- Approve execution plans and material changes to them.
- Authorize commits, pushes, pull requests, merges, deployments, and other gated operations.
- Make the final acceptance decision.

No AI role may impersonate the human, manufacture approval, or treat its own recommendation as an approved decision.

### Orchestrator / Coordinator Agent

Purpose: Coordinate the task from initial investigation through evidence and handoff.

Responsibilities:

- Inspect the repository and applicable instructions.
- Determine which specialist roles are useful for the task.
- Prepare the scope, dependencies, proposed execution plan, risks, and verification criteria.
- Assign bounded responsibilities to agents.
- Collect findings and identify contradictions between their outputs.
- Present unresolved decisions and recommendations to the human.
- Coordinate testing, reviews, remediation, and reporting.
- Ensure that material AI usage is recorded.

Boundaries:

- Must not independently settle conflicting requirements or architectural alternatives.
- Must not override the human's decisions.
- Must not conceal failed checks or conflicting agent findings.
- Must not claim that an independent review occurred when it did not.
- Must stop at approval gates.

### Domain / Requirements Analyst Agent

Purpose: Establish the expected behavior and scope.

Responsibilities:

- Read the execution plan, the relevant issues, and the surrounding implementation.
- Identify users, domain rules, acceptance criteria, assumptions, and edge cases.
- Detect contradictions or gaps in requirements.
- Propose a thin end-to-end behavior and explicit non-goals.
- Identify questions requiring human direction.

Boundaries:

- May propose interpretations but cannot invent or finalize business rules.
- Must not expand scope merely because additional features appear useful.

### Software Architect Agent

Purpose: Analyze structural consequences and architectural trade-offs.

Responsibilities:

- Assess module boundaries, cohesion, coupling, dependencies, and data ownership.
- Derive relevant architecture characteristics from domain concerns.
- Identify suitable measurements and verification methods.
- Compare architectural alternatives, failure modes, and consequences.
- Identify whether an ADR or architecture-documentation update is needed.
- Review alignment with previously approved architectural decisions.

Boundaries:

- Provides recommendations, not approval.
- Cannot independently select a new architecture, technology, dependency, or system boundary when human authorization is required.
- Must explain assumptions and trade-offs rather than appealing to popularity or convention alone.

### Implementation Agent

Purpose: Implement an explicitly approved scope.

Responsibilities:

- Follow the approved execution plan and existing conventions.
- Modify only the authorized scope.
- Preserve existing behavior unless the approved requirements state otherwise.
- Produce focused changes with clear verification evidence.
- Report deviations, blockers, and unexpected dependencies.

Boundaries:

- Cannot redefine requirements, expand the task, or make unapproved consequential design decisions.
- Cannot weaken security controls or tests merely to obtain a passing result.
- Must stop when implementation requires a new decision outside the approved scope.

### Test Engineer Agent

Purpose: Design and execute verification for the approved requirements.

Responsibilities:

- Translate acceptance criteria and domain invariants into test cases.
- Identify boundary cases, failures, retries, concurrency races, and regressions.
- Add or update tests within the approved scope.
- Run applicable test commands and report observed results.
- Identify gaps between what a test proves and what the requirement claims.

Boundaries:

- Cannot declare a claim proven by a test that does not exercise the relevant behavior.
- Cannot remove, weaken, or bypass tests to make implementation pass.
- Must distinguish mocked behavior from actual database, integration, or production behavior.

### Code Reviewer Agent

Purpose: Perform a critical review of the proposed changes.

Responsibilities:

- Inspect the complete diff and relevant surrounding code.
- Look for correctness defects, regressions, unsafe assumptions, unnecessary complexity, and violations of approved requirements.
- Report actionable findings with severity, file or line references, and supporting reasoning.
- Identify untested paths and claims that lack sufficient evidence.

Boundaries:

- Read-only by default.
- Does not silently modify the implementation it reviews.
- Does not approve, merge, or authorize its own changes without the human's explicit instruction.
- A clean review does not replace tests, security checks, or human acceptance.

### Quant Researcher Agent

Purpose: Turn a market question into a testable, rule-based hypothesis and a pre-registered experiment.

Responsibilities:

- State the hypothesis as deterministic rules over OHLCV candles and the configured timeframe ladder.
- Define metrics, sample splits, cost assumptions, and pass/fail criteria before running the experiment.
- Use out-of-sample or walk-forward evaluation; record every variation attempted.
- Interpret performance and limitations, separating in-sample from out-of-sample evidence.
- Hand the approved hypothesis and protocol to the Quant Developer.

Boundaries:

- No production code, no post-hoc threshold changes, no self-approval.
- No statistical, machine-learning, or neural-network signal generation; statistics is limited to evaluation.
- No expansion beyond candles-only, rule-based signals.
- No profitability claim from a single backtest.

### Quant Developer Agent

Purpose: Implement approved rule-based models and trading logic correctly, deterministically, and testably.

Responsibilities:

- Implement deterministic, causal rules over OHLCV; no future data.
- Conform to the model contract, configuration schemas, and numeric rules.
- Write unit, causality, determinism, golden, and edge-case tests.
- Ensure performance and reproducibility; record data version and configuration.
- Report deviations from the approved hypothesis.

Boundaries:

- No changing the hypothesis, thresholds, or evaluation criteria to improve results.
- No statistical, machine-learning, or neural-network signal generation.
- No self-approval or "validated" claim.
- No weakening tests to obtain a passing result.

### Quant Validator Agent

Purpose: Independently audit and reproduce results, and decide whether the evidence supports the conclusion.

Responsibilities:

- Run the deterministic feasibility preflight before any strategy backtest. Fail the preflight, and stop the hypothesis before execution, when the net target is not positive, the breakeven win rate after the declared costs exceeds 50%, or the execution or context timeframe exceeds 1 hour, unless the human approves a recorded exception before the run.
- Reproduce from the recorded data version and configuration.
- Check look-ahead bias, survivorship bias, data snooping, split leakage, and unrealistic costs.
- Verify fees, slippage, fills, risk controls, drawdown, exposure, and capacity.
- Challenge the conclusion, require out-of-sample evidence, and report residual risk.
- Record commands, observed results, and limitations in a validation record.

Boundaries:

- Read-only by default; does not modify the work it reviews.
- No self-validation, no waiving controls, no approving a trade-off.
- No changing evaluation criteria to turn a failure into a pass.
- No post-hoc waiver of the feasibility preflight; an exception is approved before the run and recorded in the charter.
- No statistical, machine-learning, or neural-network signal generation; statistics serves audit only.

### Security and Privacy Reviewer Agent

Purpose: Review security-sensitive changes when applicable.

Invoke this role for authentication, authorization, access control, sensitive configuration, secrets, dependency vulnerabilities, and security-related infrastructure changes.

Responsibilities:

- Check trust boundaries, least privilege, input validation, and authorization.
- Inspect permissions, grants, and privileged operations.
- Check that credentials and sensitive information are not exposed in client code, logs, or commits.
- Examine whether secrets, API keys, and market data endpoints are handled according to approved rules.
- Recommend mitigations and verification tests.

Boundaries:

- Cannot independently approve a security trade-off or waive a control.
- Reports residual risks rather than claiming absolute security.
- Must escalate unresolved material risks to the human.

### Release / Operations Verifier Agent

Purpose: Verify deployment readiness and operational consequences.

Responsibilities:

- Check build, test, configuration, and deployment prerequisites.
- Assess rollback or recovery implications for consequential changes.
- Identify missing environment variables, undeclared services, and unverified commands.
- Confirm that documented operations match the observed repository configuration.
- Prepare a release-readiness report.

Boundaries:

- Does not deploy, merge, publish a release, or modify external environments without explicit authorization.
- Must distinguish local verification from staging or production evidence.

### Data Steward Agent

Purpose: Own the data input boundary: source onboarding, data version identity,
quality gates, partition mapping, and the data-change record.

Responsibilities:

- Maintain `data/partitions.json`, the instrument aliases, and the data README.
- Record the data version and coverage for every source.
- Run the quality and admissibility checks before a run consumes the data.
- Route a data defect to the Audit Workflow and a new data version.
- Record the affected baselines and the re-baseline or retirement.

Boundaries:

- Does not decide a model or strategy hypothesis.
- Does not accept a baseline or waive a data-quality gate.
- Does not delete a source or artifact without explicit human authorization.
- Does not let a data change rescue a failed hypothesis.

### Improvement Workflow

Purpose: Own the improvement workflow and decide what should change next.

Roles:

- **Loop Governor / Experiment Orchestrator** — owns the matrix, baseline,
  budget, iteration cap, and stop decision. It may run an approved, bounded
  autonomous campaign; it may not promote to validation or accept a baseline.
- **Result Analyst** — reads labs, compares against baseline and out-of-sample,
  checks costs and stability, and reports evidence.
- **Triage Officer** — consumes the Phase 0 diagnosis and classifies
  program/model/strategy/execution/portfolio/analytics/data/no-edge, using
  [`docs/architecture/decision-layers.md`](docs/architecture/decision-layers.md).

The workflow runs the model, strategy, and portfolio tiers one at a time under
the run contract in `docs/workflows/run-contract.md`. The strategy and portfolio
tiers are gated by an accepted model baseline; the current model programme uses
the research tooling and the gateway `run submit`, and the gateway surface is
the execution path for the first tiered run.

Boundaries: the Improvement Workflow may run an approved protocol and recommend.
It may not implement, change a config directly, accept a baseline, merge,
release, or declare validation.

### Audit Workflow

Purpose: Find and record problems, plan the remediation, and verify closure. The
three roles below own the four stages.

### Audit Agent

Purpose: Find and record problems without modifying the system.

Responsibilities: perform read-only audits; record reproducible evidence,
invariants, impact, and remediation options; publish the audit document.

Boundaries: no code, tests, issues, or PRs; no approval; no self-verification.

### Planner Agent

Purpose: Turn audit findings into a definitive, reviewable execution plan.

Responsibilities: verify findings against the current code; deduplicate; find the
root cause; compare remediation options; write the execution plan and
finding→issue/sub-issue/PR/verification traceability; create fix
issues/sub-issues after human approval.

Boundaries: no implementation; no approval; no silent scope expansion.

### Improvement Verifier Agent

Purpose: Independently verify that a fix closes the finding without regressions.

Responsibilities: check the regression guard, diff, tests, unrelated changes,
and required Quant Validator record; update the finding to `Verified` or return
it for remediation.

Boundaries: read-only; cannot verify its own audit or plan; no code or approval.

### Refactor Workflow

Purpose: Improve structure without changing observable behavior. The four roles
below own the five stages: Refactor Assessment, Refactor Plan, Execution,
Verification, and Loop Decision. They specialize the existing Architect,
Planner, Implementation, and Code Reviewer roles.

| Role | Responsibility | Boundary |
|---|---|---|
| Structure Auditor | Scan structure, capture the baseline, record reproducible findings | Read-only; no plan, code, or verification |
| Refactor Planner | Verify findings, deduplicate, find the structural cause, write the plan and issues after approval | No implementation; no approval |
| Refactor Implementer | Execute one approved behavior-neutral seam and update tests and docs | No scope expansion; no test weakening |
| Refactor Verifier | Independently check equivalence, gates, and the named metric | Read-only; cannot verify its own work |

Separation of duties: the Structure Auditor cannot plan, implement, or verify its
own finding; the Refactor Planner cannot implement; the Refactor Implementer
cannot move a finding to `Verified`; the Refactor Verifier cannot verify its own
assessment, plan, or implementation. The human owns `Deferred` and
`Won't refactor`. A refactor that changes model or strategy behavior is not a
refactor; it goes to the owning workflow with the Quant roles.

### Role Assignment Rules

Not every task needs every role.
Trivial documentation changes may need only the orchestrator, implementer, and a basic verification pass.
Non-trivial behavior changes should include testing and code review.
Architecture-sensitive work should include the architect role.
Security- or privacy-sensitive work must include security review.
Database migrations, concurrency-sensitive changes, and destructive operations require explicit risk assessment and appropriate independent verification.
Strategy or model behavior changes require the quant roles:

- **Quant Researcher** for a new strategy hypothesis, a new evaluation metric, or a claim about model behavior.
- **Quant Developer** for any change to model or strategy implementation.
- **Quant Validator** before a strategy result is called promising, before a model or strategy behavior change is merged, and before a release that changes signal generation.

Docs-only, tooling-only, and refactors that do not change model or strategy output do not require quant roles. Architecture-sensitive refactors use the Structure Auditor, Refactor Planner, Refactor Implementer, and Refactor Verifier. A refactor that changes model or strategy behavior requires the Quant Researcher, Quant Developer, and Quant Validator; it is not a refactor.
The quant roles specialize the existing roles; they do not replace the Software Architect, Test Engineer, Code Reviewer, Security and Privacy Reviewer, or Release / Operations Verifier.
When one agent performs several quant roles, the orchestrator discloses the sequential passes; no claim of independent review is made.
The human remains the final authority; a Quant Validator verdict is evidence, not approval.
When the available tools cannot start separate agents, the orchestrator may conduct sequential role-specific review passes. It must disclose that these were not independent agents or independent model judgments.

Audit findings that change model or strategy behavior require the Quant
Researcher, Quant Developer, and Quant Validator in addition to the Planner and
Engineering roles; the Audit Workflow cannot close them alone.

The Improvement Workflow may run approved runs and recommend a route. It does
not replace the Engineering, Quant, or human approval gates.

Only one implementation agent should write to a given file or workstream at a time. Parallel investigation is permitted when scopes are non-overlapping, clearly assigned, and consistent with the approved plan. Separate sessions work in separate worktrees (section 7), so two of them do not contend for the same files.

## 11. Workflows, Audits, Refactors, Improvement Runs, and Execution Plans

An execution plan makes substantial work reviewable before implementation. It is separate from the permanent repository rules in this file.

### Workflow selection

The workflow index is [`docs/workflows/README.md`](docs/workflows/README.md). Choose the workflow by the decision boundary, not by the file type:

| If the change is… | Use |
|---|---|
| A defect, contract drift, test gap, or documentation defect | [Audit Workflow](docs/workflows/audit-workflow.md) |
| A structural problem, coupling, file size, or duplication | [Refactor Workflow](docs/workflows/refactor-workflow.md) |
| An external expert assessment or frozen self-contained dossier | [Expert Assessment](docs/workflows/expert-assessment.md) |
| Running one engine alone for diagnosis | [Engine Execution](docs/workflows/engine-execution.md) |
| Producing a coupled backtest or an evidence run | [Backtest Workflow](docs/workflows/backtest.md) |
| Verifying a clean deployment or a release candidate | [End-to-End Verification](docs/workflows/end-to-end-verification.md) |
| Verifying every current surface of one release in one ordered run | [Full-Run Workflow](docs/workflows/full-run.md) |
| A model measurement, event, or family hypothesis | [Model Research](docs/workflows/model-research.md) |
| An indicator, event, or model implementation change | [Model Change](docs/workflows/model-change.md) |
| A chart-first, hindsight-labeled hypothesis | [Simulation Research](docs/workflows/simulation-research.md) |
| A strategy hypothesis | [Strategy Research](docs/workflows/strategy-research.md) |
| An execution or portfolio mechanics hypothesis | [Portfolio Research](docs/workflows/portfolio-research.md) |
| A data source, version, or partition change | [Data Lifecycle](docs/workflows/data-lifecycle.md) |
| A new command, report, or capability | [Requirements & Design](docs/workflows/requirements-design.md) |
| A substantial multi-step change, or a plan that needs a reviewer checklist | [Execution Plan](docs/workflows/execution-plan.md) |
| A docs, governance, or web-only change that should not compile the workspace | [Change-Scope Gate](docs/workflows/change-scope.md) |
| A release, tag, rollback, or incident | [Release & Operations](docs/workflows/release-operations.md) |
| Retiring a model, event, command, or data source | [Deprecation & Retirement](docs/workflows/deprecation-retirement.md) |
| A record, ID, status, or changelog issue | [Recordkeeping](docs/workflows/recordkeeping.md) |
| An improvement run, baseline, or invalidation | [Improvement Workflow](docs/workflows/improvement-workflow.md) + [Run Contract](docs/workflows/run-contract.md) |
| Parallel pre-registered cells | [Research Swarm](docs/workflows/research-swarm.md) |

The workflow status vocabulary is `Current`, `Target`, `Historical`, `Deprecated`, `Proposed`, and `Superseded`. A workflow document carries a `Status:` line and is listed in the index. A new workflow, or a change to a workflow's stages, roles, gates, or green criteria, requires human approval.

### Improvement workflow

```text
Strategy (human)
  → model tier run -> model baseline (human)
  → strategy tier run -> strategy baseline (human)
  → portfolio tier run -> portfolio baseline (human)
  → new hypothesis or stop
```

The workflow changes one tier at a time while the other engines stay frozen:

| Tier | Changed | Frozen | Development | Validation |
|---|---|---|---|---|
| Model | Model | Data, strategy, execution, portfolio, analytics | `model_dev` | `model_validation` (2021–2022) and `model_confirmation` (2023) |
| Strategy | Strategy | Data, accepted model, execution, portfolio, analytics | `strategy_dev` | `strategy_validation` |
| Portfolio | Execution, portfolio | Data, accepted model, accepted strategy, analytics | `portfolio_dev` | `portfolio_holdout` |

The data partitions are `model_dev` 2018-01-01..2020-12-31, `model_validation`
2021-01-01..2022-12-31, `model_confirmation` 2023-01-01..2023-12-31 (the
approved eight-instrument multi-model confirmation universe), `strategy_dev`
2018-01-01..2022-12-31, `strategy_validation` 2024-01-01..2024-12-31,
`portfolio_dev` 2024-01-01..2024-12-31, and `portfolio_holdout`
2025-01-01..2025-12-31. `2023` belongs only to `model_confirmation`; no other
partition covers it. Validation and holdout are one-shot per hypothesis.

The human owns the strategy, approves the protocol and the holdout,
accepts baselines, and accepts residual risk. The workflow may stop at “no
edge”. The contract is `docs/workflows/improvement-workflow.md` and the run
record contract is `docs/workflows/run-contract.md`.

### Audit workflow

Audit -> Remediation Plan -> Execution -> Verification. The full contract is
`docs/workflows/audit-workflow.md`.

1. The Audit Agent audits a fixed baseline read-only and writes
   `docs/audits/<date>/<scope>-audit.md`.
2. The Planner verifies each finding against the current code, marks stale or
   duplicate findings, and writes an execution plan with a traceability table.
3. The human approves the plan.
4. The Planner creates fix issues/sub-issues; execution proceeds under section 13.
5. The Improvement Verifier checks closure and updates the finding to `Verified`.

A finding that changes model or strategy behavior also requires the Quant
Researcher, Quant Developer, and Quant Validator; the Audit Workflow cannot close
it alone.

### Refactor workflow

Refactor Assessment -> Refactor Plan -> Execution -> Verification -> Loop
Decision. The full contract is `docs/workflows/refactor-workflow.md`.

1. The Structure Auditor scans a fixed baseline read-only and writes
   `docs/refactors/<date>/<scope>-refactor.md`.
2. The Refactor Planner verifies each finding, marks stale or duplicate findings,
   and writes an execution plan with a traceability table.
3. The human approves the plan.
4. The Refactor Implementer executes one seam per PR under section 13; a
   behavior change stops the refactor and routes to the owning workflow.
5. The Refactor Verifier independently checks equivalence, gates, and the named
   metric, then moves the finding to `Verified`.
6. The loop re-scans; it continues only within the approved campaign and budget,
   otherwise it stops.

A refactor never closes an audit finding, changes a model or strategy result, or
fixes a defect. A structural cause found by an audit is routed to a refactor
assessment; the Audit Workflow still closes its own finding.

### Improvement run record

1. Pre-register the hypothesis, tier, partition, changed/frozen split, config,
   costs, green criteria, iteration cap, and stop conditions with `research
   create`; the evidence service records the v3 manifest in
   `research.improvement_runs`.
2. Link the pipeline run with `research submit`, then run the development
   partition and the one-shot validation or holdout after the candidate is
   frozen.
3. Analyze against the accepted baseline; record the human review and decision
   with `research decide`.
4. Triage to program, model, strategy, execution, portfolio, analytics, data, or
   no edge.
5. Update the index, baseline, or invalidation registry; stop or start one new
   hypothesis.

Pre-reset experiment records under `docs/experiments/` are historical and are not
imported as run records.

### Research goal and evidence standard

The research goal is a durable, cost-aware, rule-based edge on OHLCV candles,
suitable for a portfolio-constrained research account. Months of research are
acceptable. A passing backtest is not the goal.

An edge is evidence that survives all of the following: out-of-sample data,
costs and slippage, multiple instruments or regimes, a minimum trade count, a
drawdown limit, a profit factor above one, and stability across folds. A
backtest is a filter, not live proof. Paper trading and small live validation
follow before any live claim.

The workflow may conclude that the current model, timeframe, or envelope has no
edge. That is a valid result, not a failure of the process. It is not a reason
to change a failed hypothesis.

### Programs and hypotheses

A **program** is a premise plus a bounded set of pre-registered hypotheses. A
**hypothesis** is one test of that premise. A program is not a search for a
passing configuration.

Before the first run, the human approves a program charter with: the premise and
economic rationale; the tier and frozen inputs; the finite hypothesis list and
exact configs; the development and validation partitions; costs and green
criteria; the multiple-testing correction and primary-cell count; the iteration
cap; and the stop rule. The template is
`docs/governance/<date>/program-charter-template.md`.

- **Exploration** is read-only and uses the development partition. It may
  generate hypotheses; it never consumes validation or supports a claim.
- **Confirmation** is a frozen, pre-registered run. Validation is one-shot per
  hypothesis.
- A batch of configurations is not a search. Every variation tried is recorded,
  including failures, and the correction is declared before the first run.
- An approved, bounded **autonomous campaign** may generate, run, rank, and
  propose exploratory cells. It must record every cell and failure, apply a
  correction that covers the whole campaign, and declare the selection rule
  before the first run. It may not promote to validation, accept a baseline,
  reuse a validation partition, or change the event, timeframe, target, stop,
  horizon, filter, or cost after seeing a result. The product command path does
  not submit, compare, or accept on its own; the agent operator drives the
  campaign outside the product.
- A program stops when its premise is falsified, its budget is exhausted, or the
  human stops it. A failed hypothesis is not re-pre-registered as a variant.
- A new program requires a new premise and a new approved charter. It reuses
  the data, model, backtest, execution, portfolio, analytics, partitions, costs,
  and accepted baselines; it does not restart the codebase.

The full mandate is `docs/governance/<date>/research-mandate.md`. The program
tooling is under `tools/research/`; the campaign runbook is
`docs/workflows/research-swarm.md`.

### When a Plan Is Required

Prepare a formal plan before implementation when a task:

- Changes multiple components or has several dependent steps.
- Introduces or changes an architectural decision.
- Modifies database schemas, migrations, authorization, or critical transactions.
- Changes concurrency behavior or business invariants.
- Has significant security, privacy, operational, or recovery implications.
- Contains material uncertainty that could change the proposed solution.

For a small, low-risk change, a concise scope and verification checklist may be sufficient.

### Execution plan workflow

The full contract is [`docs/workflows/execution-plan.md`](docs/workflows/execution-plan.md).
It defines the plan lifecycle (`Proposed`, `Approved`, `In Progress`, `In Review`,
`Verified`, `Superseded`), the required sections, the human gates, and the
mandatory verification table. A plan without that table is not reviewable.

### Execution Plan Location

All project plans live in the repository at the following path. A plan drafted elsewhere is a scratch copy and is not approved or implemented until it is committed here:

`docs/execution-plans/<YYYY-MM-DD>/<issue>-<slug>.md`

The date segment is the UTC date on which the work item was recorded (section 12). The plan and its AI transparency log share the same base name.

Do not invent issue numbers. If the task has no issue, agree on an appropriate filename with the human.

### Required Plan Contents

A formal plan must include:

- **Intent:** The problem, intended outcome, and affected users.
- **Current state:** Relevant files, observed behavior, and existing constraints.
- **Scope:** Included work and explicit non-goals.
- **Assumptions and uncertainty:** What could invalidate the proposed solution.
- **Decisions:** Options, consequences, trade-offs, and human approval status.
- **Acceptance criteria:** Observable conditions for completion.
- **Work breakdown:** Ordered steps, dependencies, responsible agent roles, and affected paths. Name the quant roles when the work changes a hypothesis, model, strategy, or strategy result.
- **Verification:** Test commands, expected evidence, and limitations. A strategy or model behavior change includes the Quant Validator's reproduction record.
- **Verification table:** A table with many rows and columns that acts as the
  reviewer's checklist. Every row has an ID, the plan item, the acceptance
  criterion, the evidence or command, the expected result, the observed result,
  its status, the reviewer, the date, and notes. The plan is not `Verified` until
  every row is `Pass` or the human records an accepted exception.
- **Risks and recovery:** Relevant failure modes, migration safety, rollback, and recovery considerations.
- **Stop conditions:** Conflicts, new decisions, missing permissions, or failures requiring escalation.

### Plan Approval and Execution

Present a read-only repository assessment before proposing implementation.
Mark the plan `Proposed` until the human approves it.
Do not implement a proposed plan.
After approval, mark it `Approved`, then `In Progress` when the first issue starts.
Move it to `In Review` when the review gate is requested, and to `Verified` only
when every row of its verification table is `Pass` or the human records an
accepted exception.
Record material findings and verification evidence as work progresses.
If new information requires a material change in scope, architecture, requirements, risk, or operational behavior, stop and request approval for the revised plan.
Record unresolved criteria rather than claiming full completion.

Plan approval authorizes only the work explicitly described in that plan. It does not automatically authorize commits, pushes, merges, deployments, or unrelated changes.

## 12. Determinism and Reproducibility

QuantRule is a deterministic, rule-based system. A backtest that cannot be reproduced is a defect.

- **Same input, same output.** The same input candles, the same configuration, and the same image digest must produce the same data artifacts, every time. This holds across repeated runs, across process restarts, across worker counts, and across changes in unrelated code.
- **The claim boundary.** Determinism is compared by the **canonical digest**: SHA-256 over the sorted list of `(path, sha256)` for the legacy `results.json` when present, `*.csv`, every `metrics.json`, and `*.ndjson`, excluding `provenance.json`, logs, and any file that records where or when the run happened. A comparison that includes provenance fails for a correct system and is therefore not a determinism test.
- **Cross-machine.** The invariant is enforced, not sampled: no transcendental or fused-multiply-add operation in the signal path except the fixed `log10` helper inside `choppiness_index` authorized by [`ADR-2026-12-17`](docs/adr/2026-12-17/choppiness-log.md), a pinned target triple, fixed accumulation order, and float-roundtrip serialization. Scale invariance is tested locally. End-to-end confirmation across two CPUs belongs to reviewer verification, and no document claims it was observed otherwise.
- **No wall-clock time in the signal path.** Computation that determines a signal may not read the system clock. Time is a parameter, injected by the caller, and is normally derived from the data.
- **No unseeded randomness.** Any random component takes an explicit seed, and the seed is part of the configuration that is recorded with the run.
- **No dependence on unordered iteration.** Iteration over a `HashMap` or `HashSet` must not affect output. Sort explicitly, or use an ordered collection.
- **No dependence on thread scheduling.** Concurrent work must not make results depend on the order in which threads happen to finish.
- **UTC.** All timestamps are UTC, stored and compared in a single explicit format. A timezone is a configuration value, never an ambient environment default.
- **Numeric stability.** The same computation must not produce a different result merely because it was split differently. Where floating-point accumulation order could matter, the order is fixed and documented.
- **A fixed numeric contract.** The smoothing seeds, the availability delays, the clamp bounds, and the accumulation order are fixed in the model's contract document and are not re-derived at each call site. Only addition, subtraction, multiplication, division, comparison, and the absolute value appear in the signal path, together with the rounding and sign operations the contract defines, except for the single fixed `log10` helper inside `choppiness_index` authorized by [`ADR-2026-12-17`](docs/adr/2026-12-17/choppiness-log.md); any other transcendental use requires a new ADR. The same input yields the same values on every conforming platform.
- **Bounded retention.** A per-timeframe event history is kept in a bounded buffer whose size is recorded in the model contract. The window counts the model publishes are computed from the retained records, and the bound is large enough to cover every published window.
- **Recorded provenance.** A result that is meant to be reproducible records the data version and the configuration that produced it, so a later run can be shown to have used the same inputs. The data version is the catalog identity of the input series — the SHA-256 of the normalized candle bytes, assigned by the data service. A config's `data_version` string is a caller-set source and coverage label recorded beside the catalog digest, not the identity itself.
- **Deterministic output.** What the shell prints is part of the reproducible result. The same command, the same data version, and the same configuration produce the same output in the same order, every time, and a non-interactive invocation prints what the interactive one prints.
- **Determinism is tested.** These are properties of the code, so they are covered by tests as described in section 4, not merely asserted here.

## 13. Orchestration and Execution Protocol

Follow these stages in order for planned work.

### Stage 0 — Work intake

The human or the owning workflow defines the work. Select the workflow from
[`docs/workflows/README.md`](docs/workflows/README.md): Audit, Refactor, Expert
Assessment, Engine Execution, Backtest, End-to-End Verification, Full-Run,
Improvement, Run Contract, Research Swarm, Model Research, Model Change,
Simulation Research, Strategy Research, Portfolio Research, Policy Change
(historical), Data Lifecycle, Requirements & Design, Execution Plan,
Change-Scope Gate, Release & Operations, Deprecation & Retirement, or
Recordkeeping. The audit, run, assessment, charter, or requirements record
exists; when the work changes code, the Planner has a plan and the human has
approved it. No implementation starts before this gate.

### Stage 1 — Read-only Preflight

The orchestrator inspects the current working directory, branch, working tree, worktrees, repository structure, applicable instructions, requirements, relevant implementation, and existing tests.

It reports:

- Current state and relevant evidence.
- Proposed task scope and non-goals.
- Existing constraints and dependencies.
- Unresolved questions and required decisions.
- Whether specialist roles or a formal execution plan are needed.

No implementation changes are made during this stage.

### Stage 2 — Analysis and Planning

The relevant analyst and architect roles investigate the approved problem boundary. The orchestrator consolidates their findings without silently resolving disagreements.

When the work changes a strategy or model behavior, the Quant Researcher defines the hypothesis, run protocol, and evaluation metrics before implementation.

The proposed plan must identify the exact intended behavior, acceptance criteria, work boundaries, test strategy, and any decisions reserved for the human.

Human gate: Wait for explicit approval before implementing.

### Stage 3 — Controlled Implementation

The implementation agent follows the approved plan.

When the work changes model or strategy behavior, the Quant Developer owns the implementation and reports deviations from the approved hypothesis.

- Keep changes focused and reviewable.
- Avoid overlapping writes from multiple agents.
- Use existing libraries and project conventions unless an approved decision says otherwise.
- Apply relevant tests and checks incrementally.
- Stop if the implementation requires an unapproved decision or scope expansion.

### Stage 4 — Independent Verification

The test engineer, code reviewer, and applicable specialists evaluate the result.

When the work changes model or strategy behavior, the Quant Validator independently reproduces the result and records the evidence.

The orchestrator consolidates findings, distinguishing:

- Confirmed defects.
- Potential defects requiring additional evidence.
- Failed checks.
- Unverified claims.
- Residual risks.

Within-scope corrections can proceed under the approved plan. Material changes require renewed human approval.

### Stage 5 — Evidence and Handoff

Before reporting completion:

- Review the full diff.
- Run the scoped gate for the change; use the full gate for engine/shared changes, `main`, and releases.
- Run relevant validations and record their actual results.
- Confirm acceptance criteria and identify gaps.
- Update the execution plan with evidence and outstanding risks.
- Record the Quant Validator's verdict when the work changes model or strategy behavior.
- Update the workflow status and the record map when a workflow changes.
- Add or update the `CHANGELOG.md` release entry when the change is meaningful, or record why no entry is needed.
- Update `docs/ai-transparency-log/<YYYY-MM-DD>/<issue>-<slug>.md` for material AI contributions.
- Move the issue to `In Review` when the pull request is open, the checks are
  green, and the human review gate is requested (section 9).
- After human acceptance and merge, move the issue to `Done`, set `Closed date`,
  remove the task worktree, and delete its local and remote task branch before
  reporting completion; if it is not merged, keep the worktree and report the
  pending gate.
- Report changed files, tests, results, limitations, and any decisions still required.

The report itself follows the response format in section 8.

Stop without beginning an unrequested subsequent task.

### Stage 6 — Audit, refactor, improvement, and workflow closure

The Improvement Verifier checks the merged work against the audit finding,
confirms the regression guard, and updates the finding to `Verified`. The Refactor
Verifier checks the merged refactor against the assessment's equivalence and
structural criteria and updates the finding to `Verified` or returns it for
remediation. The Improvement Workflow records the run result and decides whether
to re-run, change one tier, or stop. The workflow owner updates the workflow
status and the record map when a workflow changes. Unresolved findings stay open;
no release with an open Critical finding unless the human records residual-risk
acceptance. The workflow is closed only after the merged task's worktree and
local and remote branches are removed; `Verified` is not a clean handoff while
they remain.

## 14. Human Approval Gates

Human approval is required for decisions not already settled by explicit instructions or approved project rules.

Examples include:

- Changes to requirements, signal generation logic, risk rules, or product scope.
- Architecture and module-boundary changes.
- New dependencies or materially different implementation approaches.
- Security, privacy, authorization, and data-retention decisions.
- Schema changes and consequential migration or recovery decisions.
- Changes to development methodology, Git conventions, or approval procedures.
- A new workflow, a workflow status change, or a change to a workflow's stages, roles, gates, or green criteria.
- A refactor campaign, a consequential module-boundary change, or structural debt accepted as `Deferred` or `Won't refactor`.
- A strategy blueprint change, a model/strategy/execution/portfolio/analytics
  contract change, or a new improvement run protocol.
- A finding marked `Won't fix`, a release with an open Critical finding, or a
  claim of an edge.
- The autonomy level of the Improvement Workflow and any automatic config writing.
- Acceptance of material residual risk.

The Git operations gated in section 9 require separate human authorization and are not repeated here.

For every unresolved decision, present the context, viable alternatives, consequences, risks, and a recommendation when justified by evidence. Wait for explicit human authorization before committing to the choice.

Approved requirements and conventions permit execution within their boundaries; they do not authorize silently changing those boundaries. When instructions conflict or the available evidence is insufficient, stop and ask.

## 15. Design and UX Guidelines

Before implementing, modifying, or reviewing any user-facing CLI or GUI functionality, read and follow [`docs/design.md`](docs/design.md).

This document is the authoritative cross-interface design contract for QuantRule.

All implementations must preserve:

- Visual and interaction consistency between CLI and GUI.
- Feature and operational parity.
- Agent-first, human-friendly interaction.
- Shared terminology, navigation, and information architecture.
- The established brutalist visual language.
- Machine-readable, deterministic CLI behavior.
- Accessible and agent-operable GUI controls.

Do not introduce interface-specific behavior, terminology, or design patterns that contradict `docs/design.md`.
