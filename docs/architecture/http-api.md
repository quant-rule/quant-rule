# HTTP API — `quantrule.api/v1`

- Status: Current; released as v1.3.0 on 2026-11-17; current in v2.5.0; the stage routes are part of this contract
- Part of: [`README.md`](README.md)
- Claim type: Behaviour Claim

The gateway is the only surface a client sees. The same routes also answer at `/` for probes and a same-origin operator; clients use the base. It never accepts a filesystem path, renders a label, or returns a raw engine type.
## 1. Conventions

| Rule | Value |
|---|---|
| Base | `/api/v1`; paths below are relative to it |
| Profile | `X-QuantRule-Profile` header on every record request; required except `/health`, `/ready`, `/version`, `/profiles`, and the public auth routes in §9 |
| Content type | `application/json` except upload, artifact download, and document PDF download |
| Version | `quantrule.api/v1` in `/version` and every error envelope |
| Client contract | `X-QuantRule-Client-Contract` header with the generated hash on every API request except `/health`, `/ready`, `/version`; missing or stale returns `409 client.contract_mismatch` naming both hashes |
| Identifier | Content hash or opaque catalog id; never a path |
| Time | Server-assigned; never accepted from the client |
| Request ID | `x-request-id` is returned on every response; an invalid client value is replaced |
| Metrics | `/metrics` is an internal listener, not a public API route |
| Errors | One envelope, stable codes |

The envelope is `{"v":"quantrule.api/v1","error":{"code":"run.not_found","message":"…"}}`; malformed query and path extractors return the same envelope.
## 2. Endpoints

| Method | Path | Request | Response |
|---|---|---|---|
| GET | `/health`, `/ready` | — | local liveness; readiness aggregates upstreams and answers `503` when required |
| GET | `/profiles`, `/version` | — | profiles with counts; product and contract versions |
| POST | `/profiles` | `profile_id`, `name` | `201` new, `200` existing, with the summary |
| GET | `/operations` | profile and token | diagnostic stage retention, store presence, last cleanup; bearer gate |
| GET | `/overview`, `/programme` | profile | the trader overview; the embedded programme record and profile-scoped research links |
| GET, POST | `/hypotheses`, `/hypotheses/{fingerprint}` | hypothesis JSON | one sealed hypothesis in the profile |
| GET, POST | `/catalog/datasets`, `/catalog/datasets/tolerant` | `name` query; CSV bytes | list, or `201` new / `200` existing; the tolerant variant adds a quality report |
| GET | `/catalog/datasets/{version}`, `/datasets/{version}/candles`, `/datasets/{version}/ladder/{timeframe}` | — | one dataset record; canonical CSV bytes with an ETag and `304` on `If-None-Match` |
| GET, POST | `/catalog/configs`, `/catalog/configs/{id}` | run-config bundle | summary list or one detail with path-redacted sections; `201` new or `200` existing |
| GET, POST | `/catalog/packs` | pack document; `kind` and `state` filters | pack list, or `201` new / `200` existing |
| GET | `/catalog/packs/{id}`, `/catalog/packs/{id}/bytes` | — | one record with lifecycle history; canonical bytes with an ETag and a verified hash |
| POST | `/catalog/packs/{id}/validate`, `/catalog/packs/{id}/freeze`, `/catalog/packs/{id}/retire` | — | one lifecycle transition; `409` on a refused state |
| POST; GET | `/model/compute`; `/model/elpm/report` | `{data_version, config_id, timeframes?}`; `data_version`, `config_id`, `timeframe`, optional `bar` | model object; shared ELPM report with grid, availability, coverage, accounting, and in-grid distribution rows |
| GET | `/models`, `/models/selection/{config_id}` | profile | model roster with accepted baselines and claim grades; one config's selected models and baseline |
| GET, POST | `/runs` | `status`, `limit`; submission | run summaries; `202`/`200` with `run_id` |
| GET | `/runs/{id}`, `/runs/{id}/digest`, `/runs/{id}/artifacts/{*name}`, `/runs/{id}/report`, `/runs/{id}/report.pdf`, `/runs/{id}/analysis`, `/runs/{id}/charts`, `/runs/{id}/charts/{chart}`, `/runs/{id}/charts.zip`, `/runs/{id}/trades`, `/runs/{id}/equity` | — | run detail; canonical digest; artifact bytes; published metrics or the run report PDF, analysis, chart manifest and SVG, chart ZIP, trades, and equity, or `available: false` with a note |
| GET, POST | `/runs/{id}/email/preview`, `/runs/{id}/email` | — | read-only preview (no claim, log, or send) or email the published report, its server PDF, config files, artifacts, and a manifest when anything is omitted, under the final encoded 10 MiB MIME cap; idempotent per run and capped per hour; receipt lists `message_bytes` and typed `attachments` |
| GET | `/runs/{id}/compare` | `baseline` query | candidate and baseline ids and statuses; availability, note, and metric rows |
| GET | `/runs/{id}/lineage` | — | recorded references; `404 run.lineage_not_found` |
| POST, DELETE | `/runs/{id}/archive`, `/runs/{id}`; `/research/runs/{id}/archive`, `/research/runs/{id}`; `/simulation/runs/{id}/archive`, `/simulation/runs/{id}`; `/catalog/datasets/{version}/archive`, `/catalog/datasets/{version}` | `confirm` on erase | archive one runtime record; erase after typed confirmation, returning a receipt; see [history-retention.md](history-retention.md) |
| GET/POST | `/runs/{id}/annotations` | profile | append-only note/tag versions; the shared run row and digest are unchanged |
| POST | `/runs/{id}/cancel` | — | `202` or `409` |
| GET, POST | `/signals`, `/signals/{id}`, `/signals/{id}/bytes` | `limit`; frozen model artifact, data version, config, strategy pack | signal metadata, or `201`/`200` signal record; document bytes with an ETag and a verified hash; create is `503` without the strategy service |
| GET | `/inspect/candles`, `/inspect/timeframes`, `/inspect/coverage`, `/inspect/events` | `data_version`, `timeframe` | counts and coverage; ladder; partition overlap; event batch |
| `GET/POST` | `/research/runs`, `/research/validate`, `/research/runs/{id}`, `/research/runs/{id}/submit`, `/research/runs/{id}/compare`, `/research/runs/{id}/comparison.pdf`, `/research/runs/{id}/email/preview`, `/research/runs/{id}/email`, `/research/runs/{id}/decision`, `/research/baselines`, `/research/baselines/{tier}`, `/research/invalidations` | v3 pre-registration, read-only preflight, coupled submit, compare or comparison PDF (same optional `baseline` query), read-only email preview, comparison self-email, decision, registries | records; the dry-run and preview write nothing; `accepted` requires a succeeded run and digest; the PDF and comparison email are presentation copies; comparison email identity includes the resolved baseline |

### 2.1 Document PDF exports
The evidence and simulation services generate three deterministic tagged PDF documents with `quantrule-document` (pure Rust, embedded Liberation Sans, no clock/process/runtime font discovery, measured block layout with chart height/legend reservation, heading keep-with-next, repeated table headers, and logical reading order): `GET /runs/{id}/report.pdf`, `GET /research/runs/{id}/comparison.pdf` (optional `baseline` query), and `GET /simulation/runs/{id}/review.pdf` (prominently `Research plane — never evidence.`, no run id or canonical digest). Each replies `application/pdf` with fixed attachment filename, `Content-Length`, `X-QuantRule-Document-Schema`, `X-QuantRule-Renderer-Version`, and `X-QuantRule-Document-Sha256`; browser download, shell `--out`, and document-email attachment receive the same bytes. The browser additionally verifies the headers and SHA-256 before saving and shows a server-derived `DocumentExport` receipt with the PDF checksum separate from canonical/published evidence digests. The shell verifies schema, renderer, filename, and hash before atomic write and reports a `DocumentExport` receipt for `--json` (`kind`, `source_id`, `document_schema`, `renderer_version`, `sha256`, `bytes`, `filename`, nullable `saved_to`). PDFs are presentation copies; they never replace canonical evidence or digest.

### 2.2 Diagnostic stage extension

The stage surface is the extension contract in [`stage-surface.md`](stage-surface.md);
it is diagnostic only and never evidence.

| Method | Path | Request | Response |
|---|---|---|---|
| POST | `/stages/{kind}/runs` | model, strategy, or portfolio input | `202` stage run |
| GET | `/stages/runs` | `kind`, `state`, `limit` | stage summaries |
| GET | `/stages/runs/{id}` | — | stage state, provenance, artifact |
| DELETE | `/stages/runs/{id}` | — | `204` after the artifact is removed |
| GET | `/stages/runs/{id}/artifacts` | — | artifact files |
| GET | `/stages/runs/{id}/artifacts/{*name}` | — | one verified artifact |
| POST | `/stages/runs/{id}/cancel` | — | `202` or `409`; summaries/details carry `cited` and `allowed_actions`, omitting `delete` when cited |

`/health` names its process in `service`; `/ready` aggregates the configured
upstream reports and returns `503` when one is unreachable or misidentified.

The gateway owns `/profiles` and proxies `/catalog/*`, `/datasets/*`,
`/inspect/*`, `/model/compute`, `/runs/*`, `/stages/*`, `/research/*`,
`/signals*`, and `/operations` to their services with the injected profile. A
signal read goes to `data`; signal create is rewritten to the strategy service's
internal route, and an absent strategy service is `503 service.unavailable`. A
proxied response keeps its status, body, content type, and ETag; a closed
upstream is `503 service.unavailable`. `/inspect/events` goes to `qr-model`; the
data service never runs a model. `/operations` is operational metadata: retention
days and the last cleanup; an unrun cleanup is `null`.

The browser checks `/version` and `/health` and reports `connected`, `degraded`, `mismatch`, `contract_mismatch`, or `unreachable`; a different API version or client contract is a blocking mismatch, and a failed call is `unreachable`, never a stale healthy state. Both clients send `X-QuantRule-Client-Contract`; the gateway refuses a missing or stale header on every non-probe API route before authorization or a handler runs.

## 3. Submission

A submission carries `data_version`, `config_id`, and an optional
`model_artifact_id` naming a succeeded model stage; a coupled multi-model
config declares `models` and must match its `quantrule.strategy/v12` selection. The evidence service
validates the config and provenance, computes `run_id`, writes `queued`,
publishes `run.requested`, and returns `{run_id,status,created}`. `202` means new work; `200` means the identical run already exists, and `created` is `true` for `202` and `false` for `200`. A run is content-addressed and shared: each profile that submits it gets a submission row, and a duplicate submission republishes the message so a retry after a lost publish recovers.

A proxied timeout is `503 service.unavailable`; a repeated submission is safe, because uploads and run submissions are content-addressed and return the existing record.
Upload, artifact download, model compute, signal create, and signal bytes get 15 minutes; other calls get 30 seconds, on both the `/api/v1` base and the root form.
The internal client caps typed JSON at 8 MiB and pack bytes at 64 MiB. A content-addressed signal read is not subject to the pack cap: a signal may exceed 64 MiB, and the data service verifies its stored hash before serving it. Clients retry only GET reads (a transport failure or `408`/`429`/`502`/`503`/`504`).
A retry is never a mutation and is client-local: it does not change server idempotency or run identity.

## 4. Run detail

A run detail carries `run_id`, `status`, `owner`, `stages`, optional
`model_artifact_id`, optional `model_selection`, `provenance`, `artifacts`,
`digest`, and `error`. `elapsed_ms` is control-plane metadata and never appears inside an artifact.

`provenance.model_version` is the model identity from the run configuration (for example `model:price-core@2026-12-13`); `provenance.object_version` is the package version (`CARGO_PKG_VERSION`). The bundle manifest carries the identity; the registry version (`2026-12-20.1`) is in the report and object key. A legacy row omits `config_hash`/`image_digest` with a `*_unavailable` reason.

## 5. Error codes

| Code | HTTP | Meaning |
|---|---|---|
| `auth.unauthorized` | 401 | Missing or wrong bearer token (when configured) |
| `client.contract_mismatch` | 409 | Missing or stale `X-QuantRule-Client-Contract` header; message names the expected and reported hashes |
| `profile.*` | 404/400 | Unknown or missing profile, or a bad profile name |
| `dataset.*` | 404/400 | Unknown `data_version`, blank name, bad UTF-8, or a rejected candle |
| `config.invalid` | 400 | Schema or cross-config rule failed |
| `pack.*`, `artifact.*`, `signal.invalid` | 404/400/409 | Unknown or malformed pack/artifact, a refused lifecycle or retained artifact, or an invalid signal source |
| `hypothesis.not_found` | 404 | Unknown hypothesis fingerprint |
| `hypothesis.invalid` | 400 | A hypothesis failed validation |
| `run.not_found` | 404 | Unknown run id |
| `run.lineage_not_found` | 404 | The run has no recorded research artifact lineage |
| `run.invalid` | 400 | Malformed run id or submission |
| `run.model_artifact_invalid` | 400 | Unknown, non-succeeded, or mismatched frozen model artifact |
| `run.conflict` | 409 | Cancel after completion |
| `stage.not_found`, `stage.invalid`, `stage.conflict` | 404/400/409 | Unknown stage run, malformed stage request, or a disallowed stage transition |
| `research.not_found` | 404 | Unknown improvement id or tier baseline |
| `research.invalid` | 400 | Bad pre-registration, config, dataset, or note |
| `research.conflict` | 409 | Duplicate submit/decision, or accepted without a succeeded digest |
| `upload.too_large` | 413 | Over the configured limit |
| `queue.unavailable` | 503 | No queue is configured; a stage submission returns it after committing its row and intent, while a run submission returns 202 on its outbox intent |
| `service.unavailable` | 503 | A downstream service is unreachable or refused the proxied call |
| `route.not_found` | 404 | A proxy path guard refused an unknown route |
| `internal` | 500 | Unclassified; the message is returned without a stack trace |
| `simulation.not_found` | 404 | Unknown simulation run |
| `simulation.mark_invalid` | 400 | Bar outside the window, a schema violation, or an unusable exit-lab bracket |
| `simulation.check_incomplete` | 409 | Fewer than 30 events, or an unmarked check window |
| `simulation.check_absent` | 404 | The run has no stored check |
| `simulation.locked` | 409 | Marking or a second decision after the decision is recorded |
An upload is idempotent: the same bytes return the existing record, never a second row. A config row carries the whole bundle, so a run reproduces after staging is gone.
## 6. Simulation endpoints — the research plane

`simulation` is reachable under the same contract and the same principal. It has
no run lifecycle and no queue.

| Method | Path | Request | Response |
|---|---|---|---|
| GET | `/simulation/runs` | `status`, `limit` | simulation run summaries |
| POST | `/simulation/runs` | premise, bundle ref, inputs, seed, criteria | `201` with `sim_id` |
| GET | `/simulation/runs/{id}` | — | premise, bundle identity, partition, inputs digest, counts, status |
| POST | `/simulation/runs/{id}/windows` | — | deterministic window selection |
| GET | `/simulation/runs/{id}/windows/{n}/series` | candles, context_bars | the continuous candle slice with context, EMAs, panel, events, levels, and window metadata |
| GET | `/simulation/runs/{id}/windows/{n}/chart.svg` | candles, context_bars, origin | the canonical numbered SVG |
| GET | `/simulation/runs/{id}/meta` | origin=human or all | rows, cells, candidate, check, and unmatched marks |
| POST | `/simulation/runs/{id}/marks` | `chart`, `bar`, `action`, `quality`, `side`, `note` | `201` with `mark_id` |
| GET | `/simulation/runs/{id}/marks` | `origin` | human and oracle marks |
| DELETE | `/simulation/runs/{id}/marks/{mark_id}` | — | `204` |
| POST | `/simulation/runs/{id}/oracle` | — | oracle marks, deterministic |
| GET, POST | `/simulation/runs/{id}/review.pdf`, `/simulation/runs/{id}/email/preview`, `/simulation/runs/{id}/email` | — | the research-plane review PDF (never evidence, no run id/digest), read-only email preview, and review self-email; the review PDF is the only attachment candidate |
| GET | `/simulation/runs/{id}/check` | — | stored check table and verdict |
| POST | `/simulation/runs/{id}/check` | — | check table and verdict |
| POST | `/simulation/runs/{id}/exit-lab` | optional `horizon_bars`, `target_atr`, `stop_atr`, `partial_atr`, `cost_bps` | label and check exit tables over the human marks and the recorded check event |
| POST | `/simulation/runs/{id}/decision` | `test`, `refine`, or `stop`, plus a note | `201` |

The series/SVG read one continuous bundle; the window is a viewport. The meta evaluation is descriptive and never feeds the signal path. A run summary carries `sim_id`, `premise`, `status`, `windows`, `marks`, `bundle`, and `marked_windows`.
A create body carries `premise`, `bundle`, `inputs` (optional; absent records `unspecified`), `seed`, and `criteria`. The shared types live in `quantrule-api`; the service re-exports them.
Rules:

- Create refuses a bundle that is not `model:price-core@2026-12-13`/`2026-12-20.1` or leaves `strategy_dev` 2018–2022; the detail names data, model, registry, and partition.
- `sim_id` is server-assigned; the client never supplies it.
- `marked_time_utc` is assigned by the server; the client clock is untrusted.
- `series`/`meta`/`check` publish numeric codes and structured failure codes; clients map codes to words.
- A mark is validated against the window's bar range and availability bar; duplicates upsert, and a decided run is `simulation.locked`.
- `allowed_actions` offers `mark`/`unmark`/`oracle` only after selection (unmark needs a human mark); missing selection is `simulation.mark_invalid`.
- `oracle` and `check` are synchronous and idempotent: the same inputs digest yields the same output. A decision is terminal: the first wins and a later one is `simulation.locked`.
- No simulation endpoint can write into a run artifact or read a strategy.
## 7. Profiles
| Rule | Value |
|---|---|
| Header | `X-QuantRule-Profile`, required on every request except `/health`, `/ready`, `/version`, and `/profiles` |
| Contract | `X-QuantRule-Client-Contract`, required on every request except `/health`, `/ready`, and `/version`; mismatch is `409 client.contract_mismatch` |
| Default profile | `default`, created by the first migration; a missing header is never defaulted |
| Scope | Datasets, hypotheses, run submissions, simulation, memory, and config rows; a config file bundle is shared by content id |
| Bytes | Shared and content-addressed; profiles never duplicate an object |
| Security | The user is the boundary. In accounts mode the gateway proves the profile is owned by the session user; a profile is never a tenant |
| Unknown profile | `404 profile.not_found`; the request is never defaulted silently |

## 8. Prohibitions

- No endpoint accepts a path.
- No endpoint returns a human-readable label for a numeric code.
- No endpoint returns a clock-derived value inside a result artifact, model reading, or strategy decision.
- No endpoint executes a single pipeline stage.

> **Control-plane time exception.** `RunSummary` and `RunDetail` publish
> `submitted_at` and `elapsed_ms`, and a diagnostic stage publishes its own
> submission time and elapsed duration. These describe when the control plane
> handled the record, not a measurement inside the result, and they are excluded
> from the canonical digest.

> **Stage-run exception.** Diagnostic stage runs are defined by
> [ADR-2026-11-16-01](../adr/2026-11-16/01-stage-execution-and-evidence-boundary.md); they are never evidence,
> and the coupled run remains the only canonical-digest producer. The implemented endpoints are in
> [stage-surface.md](stage-surface.md); `GET /stages/runs/{id}/artifacts/{*name}` downloads one verified artifact.

## 9. Accounts and sessions

Accounts mode replaces the shared bearer principal with an email identity. The
public routes are `GET /auth/status`, `POST /auth/request`, and
`POST /auth/verify`; the authenticated routes are `GET /auth/session`,
`POST /auth/logout`, `GET /account`, `PATCH /account`, `GET /auth/sessions`,
`DELETE /auth/sessions/{id}`, `GET/POST /auth/tokens`, and
`DELETE /auth/tokens/{id}`. The browser completes
the sign-in with an `HttpOnly` cookie; the CLI asks for the `cli` form and stores
the returned bearer token itself. A link token is exchanged from the URL
fragment so a mailbox scanner cannot consume it.

| Concern | Rule |
|---|---|
| Profile | `X-QuantRule-Profile` is still required on every record route; in accounts mode it must name a profile owned by the session user. |
| Anonymous routes | `/health`, `/ready`, `/version`, `/auth/status`, `/auth/request`, `/auth/verify`, and the static client. |
| Rate limit | A sign-in email is per-address cooldown-limited; a refused request is `429 auth.rate_limited`. |
| Document email | The recipient is the signed-in account's verified email; run report, research comparison (with resolved baseline), and simulation review have distinct idempotency identities; a repeat sends nothing; more than 10 document emails per user per hour is `429 report.rate_limited`. A read-only preview uses the same planner and ownership/mail checks and never claims, logs, or sends. No external recipient or share link exists. `sent: true` means the configured transport accepted the message, not delivery or read; failures keep standard non-2xx envelopes; the receipt carries `message_bytes` and the included/omitted attachment audit (`message_cap`, `unavailable`, `hash_mismatch`); the PDF and a needed `delivery-manifest.json` fail closed under the 10 MiB cap; failed notifications omit the PDF with a body note; research emails stay text-only. |
| Code attempts | `POST /auth/verify` with a code requires the `email` that received it. A wrong code consumes one of five attempts on that row; a sixth cannot succeed. |
| Enumeration | A valid format answers `202` whether or not the email is registered. |
| Cookie mutation | A cookie-authenticated mutation requires an `Origin` equal to `QR_PUBLIC_URL`; an absent or different origin is `401 auth.invalid`. The sign-in page sends `Referrer-Policy: no-referrer`. |
| Token storage | A link, code, session token, and agent token are hashed at rest; only the explicit create response shows a new agent token. |
| Legacy claim | `QR_LEGACY_OWNER_EMAIL` claims unowned profiles at its first verified login. |

New error codes: `auth.required`, `auth.invalid`, `auth.rate_limited`, `auth.email_invalid`, `auth.mode_disabled`, `auth.conflict`, `mail.unavailable`, `report.rate_limited`, `session.not_found`, and `token.not_found`. The legacy `auth.unauthorized` remains the token-mode gate.
