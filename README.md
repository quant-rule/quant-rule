# QuantRule

QuantRule turns an OHLCV hypothesis into reproducible, portfolio-constrained
evidence — and keeps that evidence auditable after the client that submitted it
has closed. It is candles-only, rule-based, and deterministic. There is no
multi-tenancy, no cloud provider, and no live trading.

> **Status.** The current release tag is **v2.8.0** (2027-01-02), the
> course-teachings integration and verification closure release. The previous
> release **v2.7.0** was the audit-remediation and CM0639 course-compliance
> release; **v2.6.0** unified the estimated liquidation-pressure surface into the
> liquidity domain. **v2.5.1** is withdrawn because its
> release workflow failed the CVE gate on unfixed High `CVE-2026-120664`;
> **v2.5.0** is withdrawn because its release workflow failed on GLIBC 2.43
> versus the runtime GLIBC 2.41. **v2.4.0** is withdrawn because
> its release workflow failed the Windows CLI and composed-tier gates;
> **v2.3.0** is the ELPM production integration and ten-premise research
> release; **v2.2.1** is the release CVE gate closure for the multi-model domain
> portfolio release; **v2.2.0** is withdrawn because its release workflow failed
> the CVE gate; **v2.1.1** is the ECDSA CVE closure for the expert assessment
> workflow release, and **v2.1.0** is withdrawn (release CVE gate). **v2.0.7**
> is the CLI and checklist patch, **v2.0.6** is the workstation verification
> patch, **v2.0.5** is the research workstation gap closure, **v2.0.4** is the
> release CVE closure, **v2.0.3** the first CVE-closure patch, **v2.0.2** the
> research workstation gap-closure patch, **v2.0.1** the completion patch,
> **v2.0.0** the research workstation release, and **v1.9.7** the streaming
> model materialisation patch. The browser and shell share one masthead, group
> and screen tabs, dashboard, derived analysis, chart export, profile hub, and
> in-app documentation surface. The product carries the deterministic document/PDF
> engine, server and shell/browser PDF export and email-sharing surfaces with UX
> refinement, and the evaluator statistical-validity remediation with
> assessment/audit closure; `v2.5.0` is withdrawn because its release binaries
> required GLIBC 2.43 while the runtime provides GLIBC 2.41, and `v2.5.1` is
> withdrawn because its immutable tag failed the CVE gate on `CVE-2026-120664`;
> `v2.5.2` pins the release-binary build to `ubuntu-24.04` and purges unused
> apt/OpenSSL runtime packages without an allowlist waiver;
> `v2.4.1` is the previous release-workflow fix for the frontend UX evolution,
> whole-project audit remediation, and structural refactor release. The current
> model edition is `model:price-core@2027-01-07` with registry `2027-01-07.1`,
> carrying range-aware volume-profile scopes, HVN/LVN and naked-POC readings,
> multi-leg Fibonacci extensions/confluence/invalidation events, previous-bar
> ATR band semantics, the diagnostic `balance_price` derived readings, the
> strict VWAP-cross and neutral zero-transition event-boundary corrections, and
> the 2027-01-07 Chaikin AD-null and pivot-rejection kind/precedence corrections; the
> accepted model baseline `MODEL-2026-12-25-01` remains historical for frozen
> `model:price-core@2026-12-25`; `model:price-core@2026-12-24` and
> `MODEL-2026-12-24-01` are superseded history;
> no baseline is accepted for the current edition and no strategy or portfolio
> baseline is accepted; `v2.5.2` carries forward-only migrations `0043`–`0044`;
> `v2.8.0` carries forward-only migrations `0043`–`0047` (including `0045`
> stage lease epochs, `0046` seeding `MODEL-2026-12-24-01`, and `0047` seeding
> `MODEL-2026-12-25-01`) plus simulation migration `0018`, with the migration
> ledger updated accordingly. The current tree exposes the 111-command client surface.
> The final boundary is research-only: the image is published by digest and
> unsigned, HA evidence stops at `Simulated HA` on the single-host lab, the soak
> is 48 hours, the supported deployment is single-host, and accounts mode
> supports clients on another machine over HTTPS.
> Permanent non-goals: signed image; Real HA; second-machine client in open and token mode; a public CA and public deployment; 72-hour soak; v3 production deployment; v3 rolling update; service-to-service HTTP mTLS. The desktop
> distribution is retired, Python is removed from the repository, and the
> browser and headless CLI are the only clients. One image and seven services
> serve the server profile. The same image runs on one machine or across hosts;
> placement is configuration, not code
> ([portability](docs/architecture/portability.md)). Windows and Linux are the
> supported browser and CLI platforms; macOS is unsupported. The browser client
> and command shell share one `quantrule.api/v1` contract.
> Current note:
> [`docs/releases/2027-01-02/v2.8.0.md`](docs/releases/2027-01-02/v2.8.0.md);
> boundary: [`ADR-PC-001`](docs/adr/2026-11-29/1230-programme-boundary.md);
> remote accounts: [`ADR-2026-12-07-01`](docs/adr/2026-12-07/remote-accounts-client-boundary.md);
> mapping: [`docs/releases/README.md`](docs/releases/README.md). The
> architecture is specified in
> [`docs/architecture/`](docs/architecture/README.md).

## Why it is distributed

Not because there are many users. Because the work outlives the client, can
exceed one machine, and must not collapse with the UI.

| Reason | Consequence |
|---|---|
| A run is longer than a session | Submit, close the client, return to the result |
| Compute can be larger than the laptop | Scale workers; the lab/reference profile can place them on another host |
| A crash must not take the UI down | Services fail independently |
| The CPU-bound stage is shardable | Scale `model` and `backtest` workers |

A monolith is the better choice when runs are seconds long and stay on one
machine. That was true before; it is not true now.

## Start

```bash
git clone git@github.com:quant-rule/quant-rule.git
cd quant-rule
make up
```

`make up` creates the local secrets and internal PKI, builds the image, starts
the stack, waits for health, and prints:

```text
QuantRule v2.8.0 ready → http://localhost:8080
```

`make` is the Linux path. Windows runs the same Compose file directly,
and make is optional there:

```powershell
wsl bash -c 'tools/secrets.sh && tools/pki.sh'
docker compose --env-file secrets/compose.env build
docker compose --env-file secrets/compose.env create gateway
$env:QR_IMAGE_DIGEST = (docker compose --env-file secrets/compose.env images -q gateway | Select-Object -First 1)
docker compose --env-file secrets/compose.env up -d --wait
```

A direct Compose start must create the secret files and PKI and set
`QR_IMAGE_DIGEST` to the built image id; `make up` does all three. A server
without the digest refuses run and stage submissions instead of inventing a
build identity. PostgreSQL, RabbitMQ and MinIO require TLS; see the
[internal TLS contract](docs/config/2026-11-23/internal-tls.md).

```bash
tools/secrets.sh
tools/pki.sh
docker compose --env-file secrets/compose.env build
QR_IMAGE_DIGEST="$(docker compose --env-file secrets/compose.env images -q gateway | head -n1)" \
  docker compose --env-file secrets/compose.env up -d --wait
```

Fedora may use Docker Engine or Podman: `make up COMPOSE="podman compose"`. The
default stack starts ten long-running containers, a one-shot PKI staging job, a
one-shot database bootstrap, and four one-shot migration jobs; see
[`docs/architecture/deployment.md`](docs/architecture/deployment.md).

| Target | Effect |
|---|---|
| `make help` | List every target |
| `make up` / `make secrets` / `make pki` | Create missing secrets and PKI, build, start on `127.0.0.1:8080`, wait, print the URL |
| `make stack-check` | Refuse to start the host singleton from a linked worktree (override: `ALLOW_WORKTREE_STACK=1`) |
| `make down` | Stop, keep data |
| `make reset` | Stop and delete volumes, after confirmation |
| `make logs` / `make ps` | Observe |
| `make scale N=4` | Scale model and backtest when those services are active in the Compose stack |
| `make verify` | Submit the two fixture configs through the gateway and print the canonical digest |
| `make test` / `make gate` | Fast tier / full workspace gate |
| `make test-composed` / `test-parity` / `test-ha` | Composed, port-parity, and opt-in Swarm HA lab tiers |
| `make remote` | Legacy token mode: write `secrets/bearer_token`, bind `:8080`, print the token and usage |
| `make accounts` / `accounts-seed` / `accounts-smoke` | Disposable email-accounts stack, test identities, isolation proof |
| `make token` | Print a new bearer token (`tools/token.sh --out PATH` writes a mode-600 file) |
| `make compose-check` | Validate base, remote, and accounts Compose files with disposable secrets and PKI |
| `make backup` / `make restore FILE=…` | Backup and restore; use `tools/restore.sh --check ARCHIVE` to verify without Docker |
| `make dev-web` | Web client dev server against `localhost:8080` |

For a multi-user deployment, start the disposable accounts stack:

```bash
make accounts          # gateway :8081, Mailpit :8025
make accounts-seed     # alice, bob, carol, legacy, agent-1
make accounts-smoke    # isolation, legacy claim, agent token
```

The test identities use `.test`; Mailpit accepts them on loopback.
The overlay has separate volumes and never changes `make up`. Production
accounts uses a real SMTP relay and `QR_PUBLIC_URL=https://…`; the browser and
CLI may then run on another machine over HTTPS. See
[accounts config](docs/config/2026-12-04/accounts.md). The legacy token path
remains same-host or lab/reference:

`make remote` reuses `QR_BEARER_TOKEN` or generates one, writes
`secrets/bearer_token` at mode 600, layers `compose.remote.yaml`, starts the
stack with `:8080` bound on all interfaces (or `QR_GATEWAY_BIND`), and prints
the token and a `curl` example. The local `make up` profile binds
`127.0.0.1:8080` only because it is unauthenticated. Token mode stays on the
gateway host or lab/reference; remote multi-user access uses accounts mode over
HTTPS.
The browser enters the token on the Connection screen and the shell reads
`--token`, `QUANTRULE_TOKEN` or `QUANTRULE_TOKEN_FILE`; both then send
`Authorization: Bearer` on every API call. Rotate by running `make remote` with
a new `QR_BEARER_TOKEN`; the script copies it into the gateway and signals a
reload. Keep the host on a private network, or terminate TLS at a reverse proxy;
internal PostgreSQL, RabbitMQ and MinIO traffic already uses TLS. See
[`docs/architecture/security.md`](docs/architecture/security.md) §2,
[file-backed secrets](docs/config/2026-11-23/secret-files.md), the
[internal TLS contract](docs/config/2026-11-23/internal-tls.md), and the
[token-mode tutorial](docs/tutorials/2026-11-12/03-remote-compute.md).
`make backup` and `make restore` call `tools/backup.sh` and `tools/restore.sh`.

To keep a token across restarts, generate one first:

```bash
export QR_BEARER_TOKEN="$(./tools/token.sh)"
make remote
export QUANTRULE_TOKEN="$QR_BEARER_TOKEN"
export QUANTRULE_CLIENT_CONTRACT="$(curl -fsS http://localhost:8080/version | jq -r .client_contract)"
curl -fsS -H "Authorization: Bearer $QUANTRULE_TOKEN" \
  -H "X-QuantRule-Client-Contract: $QUANTRULE_CLIENT_CONTRACT" \
  http://localhost:8080/profiles
```

`make verify` needs a healthy stack (`make up`). It uploads the checked-in
`config/examples/verify-mini` data and two configs with the same effective
behavior, submits both runs through the gateway, and prints one canonical
digest. A reviewer compares the line from a second host with
`tools/verify.sh --expected "canonical digest sha256:…"`.

Full deployment contract: [`docs/architecture/deployment.md`](docs/architecture/deployment.md).

## How it is used

1. `make up`, open the URL.
2. Upload candles once; the server returns a `data_version`.
3. Pick a config, submit. The response is immediate.
4. Close the laptop. The run continues.
5. Return: stages, provenance, artifacts, canonical digest.
6. Compare the digest, or hand it to a reviewer.

Full journey: [`docs/architecture/user-journey.md`](docs/architecture/user-journey.md).

## Clients and platforms

QuantRule has two clients and no desktop application:

| Client | Windows | Linux | macOS |
|---|---|---|---|
| Browser GUI | Yes | Yes | **No** |
| `quantrule` CLI | Yes | Yes | **No** |

The browser is the human workstation. The CLI is the agent and automation
client. Both reach the same gateway and hold no engine, database, or queue. There
is no Tauri shell, AppImage, NSIS, EXE, MSI, deb, rpm, or dmg.

Build the CLI from source:

```bash
cargo build --release -p quantrule-shell
```

A local server uses Docker or Podman Compose on Linux, or Docker Desktop on
Windows. macOS is unsupported. The step-by-step procedure is
[user manual chapter 13](docs/manual/13-client-access.md).

## The research loop

Before a run, the platform supports chart-first exploration: create a simulation
run from a recorded bundle, mark good and bad entries and exits on the chart with
the future visible, compare against a deterministic oracle, and check the implied
rule on a later unmarked window. It is hindsight by design, it is isolated by
test, and a strategy can never read it.

Details: [`docs/architecture/user-journey.md`](docs/architecture/user-journey.md).

## Architecture in one screen

```text
browser ── HTTP ── gateway ── postgres
                     │            ▲
                     │            └── evidence ── minio
                     ▼
                  rabbitmq ── backtest ── minio
                                │   └── model
                                └────── data
```

- **Two planes.** A synchronous, deterministic data plane computes one run. An
  asynchronous control plane decides which run happens when.
- **Seven services.** `gateway`, `data`, `model`, `backtest`, `evidence`,
  `simulation`, `strategy`; the v2 multi-host profile places six and the v3
  Swarm HA profile places all seven behind one 443-only ingress and a
  keepalived VIP.
- **One image.** One digest pins the whole compute stack, so version skew cannot
  occur.
- **References, not payloads.** Stages exchange content hashes; bytes live in
  object storage.
- **The engines did not change.** `data`, `model`, and `backtest` are thin
  adapters over `quantrule-app`; `strategy` uses `quantrule-app::signal`,
  `evidence` uses `quantrule-research`, and `simulation` uses
  `quantrule-simulation`.
- **No Python.** The repository, image, and tools are Rust; the client is built
  with Bun.

Details: [`services.md`](docs/architecture/services.md),
[`data-plane.md`](docs/architecture/data-plane.md),
[`control-plane.md`](docs/architecture/control-plane.md),
[`http-api.md`](docs/architecture/http-api.md),
[`multi-host.md`](docs/architecture/multi-host.md).

## Commands (current surface)

The shell is a thin client over `quantrule.api/v1`. Most commands make one
gateway call; `run fetch`, `stage fetch`, `stage explain`, `stage events`,
`simulation chart`, and `auth whoami` read more than one. It depends only on the contract crate and its HTTP
transport, and it holds no engine. Every command accepts `--token`, `--json`, `--color`, and `--plain`;
`--profile` is the global selection flag except on `profile use`, which names
the profile as its argument. Direct local data ingestion and local stage
execution were removed in the distributed release (v0.9.0, prepared as v1.0.0).

The [user manual](docs/manual/README.md) teaches each journey and lists the
browser control for every command; the table below is the command index.

<!-- BEGIN GENERATED COMMAND TABLE -->
| Command | Family | Purpose |
|---|---|---|
| `overview` | Overview | Read the trader overview: active runs, recent results, pending decisions, baselines, and data freshness. |
| `programme` | Programme | Read the current research programme and charter context. |
| `models` | Research | Read the model portfolio roster, claim grades, and accepted baselines. |
| `model selection` | Research | Read one v12 strategy configuration’s model selection and baseline references. |
| `model elpm` | Research | Read one ELPM diagnostic pressure report for a dataset, config, timeframe, and bar. |
| `health` | Gateway | Read the gateway's health report. |
| `dataset list` | Catalog | List the datasets in the active profile. |
| `dataset show` | Catalog | Read one dataset record, including its stored object identity. |
| `dataset upload` | Catalog | Upload one CSV and print the record the gateway created or reused. |
| `config list` | Catalog | List the run configurations in the active profile. |
| `config show` | Catalog | Read one configuration summary and its validation state. |
| `config inspect` | Catalog | Read one configuration and its normalized sections. |
| `config upload` | Catalog | Upload one run-config bundle from a directory. |
| `run submit` | Runs | Submit a run and print its id and initial state. |
| `run status` | Runs | Read one run's stages, provenance, artifacts, and digest. |
| `run watch` | Runs | Poll one run until a terminal state and print stage transitions. |
| `run report` | Runs | Read one run's published portfolio report. |
| `run analysis` | Runs | Read the derived evaluation of one completed run. |
| `run charts` | Runs | Download the canonical chart export of one run into a local folder. |
| `run email` | Runs | Email the published report, its PDF, and its attachments to the signed-in account. |
| `run export` | Runs | Export one run's published portfolio report as Markdown, CSV, or a server-generated PDF. |
| `run trades` | Runs | Read one run's published closed trades. |
| `run equity` | Runs | Read one run's published equity and drawdown series. |
| `run compare` | Runs | Compare two runs' published portfolio metrics. |
| `run annotate` | Runs | Append a note and tags to a run. |
| `run annotations` | Runs | Read a run annotation history. |
| `run list` | Runs | List runs in the active profile. |
| `run fetch` | Runs | Download every artifact of a run into a local directory. |
| `run cancel` | Runs | Cancel a queued or running run and print its new state. |
| `stage run model` | Stages | Submit a diagnostic model stage run. |
| `stage run strategy` | Stages | Submit a diagnostic strategy stage over a frozen model artifact. |
| `stage run portfolio` | Stages | Submit a diagnostic portfolio stage over a frozen decisions artifact. |
| `stage explain` | Stages | Read one published strategy decision record. |
| `stage list` | Stages | List diagnostic stage runs in the active profile. |
| `stage show` | Stages | Read one diagnostic stage run and its artifact files. |
| `stage events` | Stages | Read the model event batch for one timeframe. |
| `stage fetch` | Stages | Download every artifact of a stage into a local directory. |
| `stage cancel` | Stages | Cancel a queued or running stage and print its new state. |
| `stage delete` | Stages | Delete one diagnostic stage run and its artifact objects. |
| `research create` | Research | Create one v3 improvement-run pre-registration. |
| `research validate` | Research | Validate a research pre-registration without creating it. |
| `research submit` | Research | Submit the coupled pipeline run for a created pre-registration. |
| `research list` | Research | List improvement runs in the active profile. |
| `research show` | Research | Read one improvement run and lazily link a successful digest. |
| `research compare` | Research | Compare the candidate's published numbers with a baseline. |
| `research export` | Research | Export one improvement run's published comparison as a server-generated PDF. |
| `research decide` | Research | Record exactly one human decision and its registry row. |
| `baseline list` | Research | List accepted baselines in the active profile. |
| `baseline show` | Research | Show the current accepted baseline for one tier. |
| `invalidation list` | Research | List append-only invalidation tombstones. |
| `inspect candles` | Inspection | Read a dataset's candle count and coverage. |
| `inspect timeframes` | Inspection | Read a dataset's complete bars, gaps, and partial buckets per timeframe. |
| `inspect coverage` | Inspection | Read a dataset's timeframe coverage and research-partition overlap. |
| `inspect events` | Inspection | Read a dataset's event batch for one timeframe. |
| `verify` | Evidence | Print the canonical digest the gateway recorded for a completed run. |
| `profile list` | Profiles | List the profiles the gateway knows, with their record counts. |
| `profile create` | Profiles | Create a profile, or return the existing one. |
| `profile use` | Profiles | Store the local default profile after the gateway confirms it exists. |
| `simulation list` | Research | List the research-plane simulation runs in the active profile. |
| `simulation create` | Research | Create a simulation run over a recorded model bundle. |
| `simulation windows` | Research | Select the simulation windows deterministically from its seed. |
| `simulation mark` | Research | Add one human mark to a simulation window. |
| `simulation marks` | Research | List a simulation's human and oracle marks. |
| `simulation review` | Research | Compare a simulation's human and oracle marks. |
| `simulation export` | Research | Export one simulation run's research-plane review as a server-generated PDF. |
| `simulation oracle` | Research | Ask the gateway for the deterministic oracle marks. |
| `simulation check` | Research | Run the event study over the unmarked window. |
| `simulation decide` | Research | Record the research decision and close marking. |
| `history list` | History | List one runtime-history kind in the active profile. |
| `history archive` | History | Archive one runtime record without deleting its bytes. |
| `history erase` | History | Erase one archived runtime record after typed confirmation. |
| `help` | Shell | Print the command map, one command contract, or a reference topic. |
| `completion` | Shell | Print a shell completion script generated from the command table. |
| `pack create` | Research artifacts | Register one local pack document. |
| `pack list` | Research artifacts | List the packs in the active profile. |
| `pack show` | Research artifacts | Read one pack record and its lifecycle history. |
| `pack validate` | Research artifacts | Re-validate one draft pack. |
| `pack freeze` | Research artifacts | Freeze one validated pack. |
| `pack retire` | Research artifacts | Retire one frozen pack for new runs. |
| `pack fetch` | Research artifacts | Download one pack's canonical bytes into a local file. |
| `signal create` | Research artifacts | Compute one signal artifact from a frozen model artifact and strategy pack. |
| `signal list` | Research artifacts | List signal artifact metadata in the active profile. |
| `signal show` | Research artifacts | Read one signal artifact record. |
| `signal fetch` | Research artifacts | Download one signal document into a local file. |
| `run lineage` | Research artifacts | Read the research artifact references a run recorded. |
| `simulation show` | Research | Show one simulation run's recorded identity, criteria, and decision. |
| `version` | Gateway | Read what the gateway is and which contracts it speaks. |
| `operations` | Gateway | Read the evidence service's retention and last cleanup snapshot. |
| `simulation series` | Research | Read one chart window's published series. |
| `simulation unmark` | Research | Delete one human mark from a simulation run. |
| `simulation check show` | Research | Read the stored event-study check for a simulation run. |
| `simulation exit-lab` | Research | Compare five fixed exit rules over the human marks and the recorded check event. |
| `simulation chart` | Research | Download the canonical numbered chart SVG, or print it to stdout. |
| `simulation meta` | Research | Read the indicator-at-marks meta evaluation over the continuous bundle. |
| `auth status` | Account | Read the gateway's account mode, registration policy, and mail readiness. |
| `auth login` | Account | Request a one-time sign-in link and code by email. |
| `auth verify` | Account | Complete a sign-in with the one-time code from the email. |
| `auth logout` | Account | Revoke the current session and remove the local session file. |
| `auth whoami` | Account | Read the signed-in user and their owned profiles. |
| `auth session list` | Account | List the signed-in user's browser, CLI, and agent sessions. |
| `auth session revoke` | Account | Revoke one browser, CLI, or agent session. |
| `auth token create` | Account | Create a named agent token that does not require email. |
| `auth token list` | Account | List named agent tokens without their secrets. |
| `auth token revoke` | Account | Revoke one named agent token. |
| `account show` | Account | Read the signed-in account and notification preferences. |
| `account notify` | Account | Opt in or out of result emails. |
| `run email preview` | Runs | Preview the run-report email intended for the signed-in account without sending. |
| `research email` | Research | Email the research comparison PDF to the signed-in account. |
| `research email preview` | Research | Preview the research comparison email without sending. |
| `simulation email` | Research | Email the simulation review PDF to the signed-in account. |
| `simulation email preview` | Research | Preview the simulation review email without sending. |
<!-- END GENERATED COMMAND TABLE -->

### Stage, research, and operations surface

The stage and research surface is implemented: diagnostic stage runs, the
coupled `run submit --model-artifact` path, and the research records, baselines,
and invalidations. The operations surface adds `GET /operations` for retention
and cleanup status and the browser Operations screen. The research artifact
surface adds pack lifecycle, signal metadata and verified downloads, and run
lineage in both clients; the browser reaches them on the Packs screen and the
run detail. The document surface adds deterministic tagged server-generated PDFs shared by
verified browser download, `run export`, `research export`, `simulation export`,
and document-email attachments; browser downloads show a server-derived receipt,
document email has a read-only preview and self-email for run report, research
comparison, and simulation review, and Print remains browser-native (registered
as presentation-only). The canonical record and digest are unchanged. The contract is
[`docs/architecture/stage-surface.md`](docs/architecture/stage-surface.md).

## Principles

- **Deterministic.** Same data version, config, and image digest produce the same
  artifacts. No wall-clock time, unseeded randomness, or unordered iteration in
  the signal path.
- **Auditable.** Every result names its data version, config hash, model version,
  and image digest.
- **Candles-only and rule-based.** No ticks, order books, machine learning, or
  statistical signal generation.
- **Email accounts or a local single user.** Accounts mode supports multiple
  users and remote clients over HTTPS; each user owns private profiles. Teams,
  sharing, and tenancy are out of scope.
- **Human acceptance.** The engine measures and evaluates; the human owns the
  criteria and the final decision.

## Documentation

| Document | Answers |
|---|---|
| [`docs/README.md`](docs/README.md) | Index and document map |
| [`docs/architecture/README.md`](docs/architecture/README.md) | Architecture entry point and glossary |
| [`docs/architecture/kata.md`](docs/architecture/kata.md) | Why the product exists |
| [`docs/architecture/characteristics.md`](docs/architecture/characteristics.md) | Measurable qualities and fitness functions |
| [`docs/architecture/deployment.md`](docs/architecture/deployment.md) | How to run it |
| [`docs/architecture/multi-host.md`](docs/architecture/multi-host.md) | How the six services of the v2 profile run across hosts; v3 adds the seventh |
| [Deployment v3](docs/config/2026-11-22/deploy-v3.md) | The Swarm HA descriptor, render targets, Patroni/etcd/HAProxy tier, check, and remote/overlay inspector |
| [Ingress](docs/config/2026-11-23/ingress.md) | Traefik behind a keepalived VIP, DNS/TLS, cert rotation, headers, body limits, ingress check rows, private-CA client trust, and the VIP-loss lab |
| [Swarm control plane](docs/config/2026-11-23/swarm-control.md) | Managers, node labels, drift refusal, drain order, remote check, `ha` tier, and `tools/swarm.sh` |
| [HA deployment manual](docs/manual/15-ha-deployment.md) | Render, bootstrap, check, upgrade, and rotate the v3 profile |
| [`docs/architecture/cross-database-consistency.md`](docs/architecture/cross-database-consistency.md) | Outbox, dataset references, reconciliation and tombstones across four databases |
| [`docs/architecture/observability.md`](docs/architecture/observability.md) | Metrics, JSON logs, request/trace ids, the Prometheus/Alertmanager/Loki/Grafana tier, and non-goals |
| [User manual](docs/manual/README.md) | Every journey, command, screen, term, and error |
| [Stage to backtest tutorial](docs/tutorials/2026-11-17/stage-to-backtest.md) | Diagnostic stages to a promoted evidence run |
| [End-to-end verification tutorial](docs/tutorials/2026-11-17/end-to-end-verification.md) | Clean-stack proof and the two-run digest |
| [`docs/workflows/README.md`](docs/workflows/README.md) | Workflow index |
| [`docs/model/2027-01-07/price-core.md`](docs/model/2027-01-07/price-core.md) | Current model contract |
| [`CHANGELOG.md`](CHANGELOG.md) | Grouped release history |
| [`AGENTS.md`](AGENTS.md) | Repository rules and approval gates |

## Repository

| Path | Role |
|---|---|
| `crates/quantrule-data` | Data engine |
| `crates/quantrule-model` | Model engine |
| `crates/quantrule-backtest` | Strategy, execution, portfolio, benchmark |
| `crates/quantrule-app` | Shared application service |
| `crates/quantrule-research` | Research domain: hypothesis evaluation, expectancy, significance, drawdown, comparison |
| `crates/quantrule-simulation` | Research plane: deterministic windows, marks, oracle, check, exit lab |
| `crates/quantrule-api` | HTTP contract types |
| `crates/quantrule-service-api` | Internal service contract types |
| `crates/quantrule-runtime` | Configuration, logging, metrics, health, storage, queue, migrations |
| `crates/quantrule-gateway` | Gateway: profiles, static client, proxy, health |
| `crates/quantrule-data-service` | Data service (`qr-data`) |
| `crates/quantrule-model-service` | Model service (`qr-model`) |
| `crates/quantrule-backtest-service` | Backtest worker (`qr-backtest`) |
| `crates/quantrule-evidence-service` | Evidence service (`qr-evidence`) |
| `crates/quantrule-simulation-service` | Simulation service (`qr-simulation`) |
| `crates/quantrule-strategy-service` | Strategy service (`qr-strategy`) |
| `crates/quantrule-shell` | Command shell |
| `crates/quantrule-deploy` | Deployment descriptor validator, environment renderer, and checker (`qr-deploy`) |
| `crates/quantrule-document` | Deterministic in-memory document model and tagged PDF renderer |
| `crates/quantrule-governance` | Repository governance and historical evidence (`qr-governance`) |
| `apps/web` | Svelte 5 browser client, built with Bun |
| `docs/` | Contracts, workflows, plans, releases; CM0639 course package in [`docs/course/`](docs/course/README.md) |
| `tools/` | Data, research, and checker tooling |

## Development

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
tools/gate.sh
```

`tools/gate.sh --changed <range>` classifies docs, governance, web, and full
changes and runs only the work the change can observe. Engine/shared changes,
`main`, and releases always run the full gate. Full mode also runs the Bun
check, unit suite, and build, so Bun must be on `PATH`; the end-to-end suite
stays in the web scope. The contract is
[`docs/workflows/change-scope.md`](docs/workflows/change-scope.md).

## Non-goals

- Tick data, order books, machine learning, statistical signal generation.
- Teams, sharing, multi-tenancy, billing, a public CA or public deployment, cloud provider deployment, production high availability.
- Live trading, or a profitability claim from a single backtest.
- A third-party embedded library or a public API.
