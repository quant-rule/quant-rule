# User Journey

- Status: Current; released as v1.0.0 on 2026-11-15 (prepared as v1.1.0); current in v2.0.0; approved 2026-11-12
- Part of: [`README.md`](README.md)
- Claim type: Outcome Claim

The single authority for how the product is used and what it returns. Every other
document links here instead of restating it.

## 1. One host

| # | The operator does | Sees | Value |
|---|---|---|---|
| 1 | `make up` | `ready → http://localhost:8080` | one command, no configuration file |
| 2 | Opens the URL | `connected · v2.0.0` | a client that is only a browser |
| 2b | Creates a profile, or keeps `default` | the switcher shows the active profile | research lines stay separate |
| 3 | Uploads a candle CSV | `data_version`, candles, coverage | data identified by content |
| 4 | Picks a config, sees `valid`, submits | `202`, run appears `queued` | submission returns immediately |
| 5 | Closes the laptop | — | the run does not depend on the session |
| 6 | Returns and opens the URL | `succeeded`, stages, provenance, digest, artifacts | evidence with an audit trail |
| 7 | Copies the digest, or runs `make verify` | one hash | reproducible, comparable, defensible |

## 2. Remote accounts over HTTPS

The supported deployment is single-host. In accounts mode the browser and CLI
may run on another machine over HTTPS; open and token mode stay same-host or
lab/reference ([ADR-2026-12-07-01](../adr/2026-12-07/remote-accounts-client-boundary.md)).

| # | The user does | Value |
|---|---|---|
| 1 | Opens the HTTPS gateway URL from another machine | no install |
| 2 | Signs in with email | a verified user, not a shared token |
| 3 | Uses only their own profiles | the gateway proves ownership |
| 4 | Uploads the dataset once | the bytes cross the network once, not per run |
| 5 | Submits and closes the laptop | the run is server state |
| 6 | Returns from a supported machine over HTTPS | the run list is server state |
| 7 | Downloads the bundle or compares the digest | portable evidence |

## 3. Reviewer reproduction

| # | The reviewer does | Expects |
|---|---|---|
| 1 | `make up` | healthy stack |
| 2 | `make verify` | a canonical digest |
| 3 | Compares with the recorded digest | identical, or a recorded failure |

Four commands, one line of output. The reviewer does not need an account, a
credential, or access to the operator's machine.

## 4. Browser or CLI, when you want a client

| # | Does | Value |
|---|---|---|
| 1 | Opens the gateway URL | no install, no desktop package |
| 2 | Signs in with email, or enters the token in token mode | the same server, the same data |
| 3 | Uses the same screens and profiles | nothing to relearn |
| 4 | Or builds the CLI from source | deterministic agent access |

The browser is the only GUI. The CLI is the headless agent client. Neither holds
an engine or local data. In accounts mode the client may run on the gateway host
or another machine over HTTPS; in open or token mode it stays on the gateway
host or the lab/reference profile. Windows and Linux are supported; macOS is
unsupported.

## 4b. A multi-user deployment

| # | The user does | Sees | Value |
|---|---|---|---|
| 1 | Enters an email on the sign-in screen or `auth login` | a link and code in the inbox | no password |
| 2 | Opens the link or runs `auth verify <code>` | a private profile list | the session is a cookie or a 600-mode token |
| 3 | Uploads data and submits a run | only their own records | the gateway refuses another user's profile |
| 4 | Creates an agent token | a one-time token | the agent works without a mailbox |
| 5 | Opts in to result email | one email with config, metrics, and digest | the result is archived outside GitHub |

The legacy `default` profile is claimed by `QR_LEGACY_OWNER_EMAIL` on its first
verified login. A reviewer still reproduces from a portable bundle; reading a
run on the gateway needs an account.

## 5. The research loop

Before a run, the operator may explore:

| # | Does | Sees | Value |
|---|---|---|---|
| 1 | Creates a simulation run from a recorded bundle and a premise | window selection, seeded | a bounded, reproducible sample |
| 2 | Opens a window | chart with candles, EMAs, events, levels | the context, with the future visible |
| 3 | Marks entries and exits as good or bad (keys 1-8) | marks drawn on the chart | judgment captured in a schema, not in a note |
| 4 | Runs the oracle | the deterministic marks for the same window | a mechanical second opinion |
| 5 | Reviews the difference | review table | a candidate rule with at most two conditions |
| 6 | Runs the check on a later, unmarked window | event study, 30-event minimum | a screen, not an edge |
| 7 | Decides test, refine, or stop | decision record | a hypothesis for Strategy Research, or a stop |

The research loop is hindsight by design. It never feeds a run, and a strategy
can never read it.

## 6. What the product is worth

| Value | Because |
|---|---|
| **Reproducible** | The same inputs and image digest produce the same data artifacts |
| **Auditable** | Every result names its data version, config hash, model version, and image digest |
| **Detachable** | A run outlives the client that submitted it |
| **Portable** | A reviewer on a second deployment reproduces the digest; accounts mode supports clients on another machine over HTTPS |
| **Sovereign** | No vendor, no cloud; each user's data stays on the operator's network |
| **Honest** | A negative result is valid and the workflow can stop |

## 7. What the operator never does

- Send the server a filesystem path.
- Share one profile across users.
- Compare a bundle by hand.
- Wait with a terminal open.
