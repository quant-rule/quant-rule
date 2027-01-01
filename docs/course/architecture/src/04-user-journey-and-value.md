# QuantRule — User Journey and Value

## 1. The users

- **Researcher:** one of multiple individual users who own private profiles,
  upload candles, choose hypotheses, submit batch runs, and decide to accept,
  revise, or stop. A user is the security boundary; a profile is an
  organisational scope, not a tenant.
- **Reviewer:** a secondary reader who reproduces a result from a portable
  bundle, image digest, and canonical digest without an account.
- **Operator:** the person who runs the single-host stack and keeps secrets and
  backups outside the repository.

The product supports one machine or a small internal server. There is no team,
sharing, tenancy, or cloud runtime.

## 2. The first run

| # | The operator or researcher does | Sees | Value |
|---|---|---|---|
| 1 | Clones the repository and runs `make up` | `ready → http://localhost:8080` | one command, no configuration file |
| 2 | Opens the URL | `connected · v2.6.0` (or the current release) | a client that is a browser, not an engine |
| 3 | Creates a profile, or keeps `default` | the active profile in the switcher | research lines stay separate |
| 4 | Uploads a candle CSV once | `data_version`, candles, coverage | data identified by content |
| 5 | Picks a config, sees `valid`, submits | `202`, the run appears `queued` | submission returns immediately |
| 6 | Closes the laptop | — | the run does not depend on the session |
| 7 | Returns and opens the URL, or uses the shell | `succeeded`, stages, provenance, digest, artifacts | evidence with an audit trail |
| 8 | Copies the digest, or runs `make verify` | one canonical digest | reproducible, comparable, defensible |

## 3. Remote accounts over HTTPS

The supported deployment is single-host. In accounts mode the browser and CLI
may run on another machine over HTTPS; open and token modes stay on the gateway
host or lab/reference profile.

| # | The user does | Value |
|---|---|---|
| 1 | Opens the HTTPS gateway URL from another machine | no install |
| 2 | Signs in with email | a verified user, not a shared token |
| 3 | Uses only their own profiles | the gateway proves ownership |
| 4 | Uploads the dataset once | bytes cross the network once, not per run |
| 5 | Submits and closes the laptop | the run is server state |
| 6 | Returns from a supported machine | the run list is server state |
| 7 | Downloads the bundle or compares the digest | portable evidence |

The account flow uses a single-use link/code, an HttpOnly session cookie for
the browser, and a mode-600 token or stored session for the shell. Email is
the only factor in v1; residual risks and the accepted boundary are recorded in
[`docs/architecture/security.md`](../../../architecture/security.md).

## 4. The research loop (hindsight plane)

Before committing to a run, the researcher can explore in `simulation`:

| # | Does | Sees | Value |
|---|---|---|---|
| 1 | Creates a simulation run from a recorded bundle and a premise | seeded window selection | a bounded, reproducible sample |
| 2 | Opens a window | candles, EMAs, events, levels | context with the future visible |
| 3 | Marks entries and exits as good or bad | marks drawn on the chart | judgment captured in a schema |
| 4 | Runs the oracle | deterministic marks for the same window | a mechanical second opinion |
| 5 | Reviews the difference | candidate rule with at most two conditions | a testable hypothesis |
| 6 | Runs the check on a later, unmarked window | event study, 30-event minimum | a screen, not an edge |
| 7 | Decides test, refine, or stop | a decision record | a hypothesis for Strategy Research, or a stop |

The loop is hindsight by design. It never feeds a run, and a strategy can never
read it; the service boundary test enforces the isolation.

## 5. Profiles

Profiles organise research: one per instrument, timeframe set, or campaign.
They share content-addressed bytes and keep separate records. They are owned by
one user and are never called tenants.

## 6. What the product is worth

| Value | Because |
|---|---|
| **Reproducible** | The same inputs and image digest produce the same data artifacts; the canonical digest is the comparison unit |
| **Auditable** | Every result names data version, config hash, model identity, image digest, and canonical digest |
| **Detachable** | A run outlives the client that submitted it |
| **Portable** | A reviewer reproduces from a portable bundle; accounts mode supports clients on another machine over HTTPS |
| **Organised** | Profiles keep separate research lines separate |
| **Sovereign** | No vendor and no cloud; candle data stays on the operator's network |
| **Honest** | A negative result is valid and the workflow can stop |

## 7. What the user never does

- Send a filesystem path to the server.
- Share one profile across users.
- Compare a bundle by hand.
- Wait with a terminal open.
- Create an account in open or token mode.
- Install a desktop shell; the desktop distribution is retired.
