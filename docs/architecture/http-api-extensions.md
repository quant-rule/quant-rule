# HTTP API — Simulation, Profiles, Prohibitions, and Accounts

- Status: Current; released as v1.3.0 on 2026-11-17; current in v2.6.0; extends [`http-api.md`](http-api.md)
- Part of: [`README.md`](README.md)
- Claim type: Behaviour Claim

This reference carries the remaining `quantrule.api/v1` surfaces split from
[`http-api.md`](http-api.md): the simulation research plane, profiles,
prohibitions, and accounts/sessions.

## 6. Simulation endpoints — the research plane

`simulation` is reachable under the same contract and the same principal. It has
no run lifecycle and no queue.

| Method | Path | Request | Response |
|---|---|---|---|
| GET | `/simulation/runs` | `status`, `limit` | simulation run summaries |
| POST | `/simulation/runs` | premise, bundle ref, inputs, seed, criteria | `201` with `sim_id` |
| GET | `/simulation/runs/{id}` | — | premise, bundle identity, partition, inputs digest, counts, status |
| POST | `/simulation/runs/{id}/archive` | — | archive one simulation run |
| POST | `/simulation/runs/{id}/windows` | — | deterministic window selection |
| GET | `/simulation/runs/{id}/windows/{chart}/series` | candles, context_bars | the continuous candle slice with context, EMAs, panel, events, levels, and window metadata |
| GET | `/simulation/runs/{id}/windows/{chart}/chart.svg` | candles, context_bars, origin | the canonical numbered SVG |
| GET | `/simulation/runs/{id}/meta` | origin=human or all | rows, cells, candidate, check, and unmatched marks |
| POST | `/simulation/runs/{id}/marks` | `chart`, `bar`, `action`, `quality`, `side`, `note` | `201` with `mark_id` |
| GET | `/simulation/runs/{id}/marks` | `origin` | human and oracle marks |
| DELETE | `/simulation/runs/{id}/marks/{mark_id}` | — | `204` |
| GET | `/simulation/runs/{id}/review` | — | the server review matrix and human/oracle totals |
| POST | `/simulation/runs/{id}/oracle` | — | oracle marks, deterministic |
| GET, POST | `/simulation/runs/{id}/review.pdf`, `/simulation/runs/{id}/email/preview`, `/simulation/runs/{id}/email` | — | the research-plane review PDF (never evidence, no run id/digest), read-only email preview, and review self-email; the review PDF is the only attachment candidate |
| GET | `/simulation/runs/{id}/check` | — | stored check table and verdict |
| POST | `/simulation/runs/{id}/check` | — | check table and verdict |
| POST | `/simulation/runs/{id}/exit-lab` | optional `horizon_bars`, `target_atr`, `stop_atr`, `partial_atr`, `cost_bps` | label and check exit tables over the human marks and the recorded check event |
| POST | `/simulation/runs/{id}/decision` | `test`, `refine`, or `stop`, plus a note | `201` |

The series/SVG read one continuous bundle; the window is a viewport. The meta evaluation is descriptive and never feeds the signal path. A run summary carries `sim_id`, `premise`, `status`, `windows`, `marks`, `bundle`, and `marked_windows`.
A create body carries `premise`, `bundle`, `inputs` (optional; absent records `unspecified`), `seed`, and `criteria`. The shared types live in `quantrule-api`; the service re-exports them.
Rules:

- Create refuses a bundle that is not `model:price-core@2027-01-07`/`2027-01-07.1` or leaves `strategy_dev` 2018–2022; the detail names data, model, registry, and partition.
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
| Header | `X-QuantRule-Profile`, required on every record request except `/health`, `/ready`, `/version`, `/profiles`, and the public auth routes `/auth/status`, `/auth/request`, `/auth/verify` (see §9) |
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
