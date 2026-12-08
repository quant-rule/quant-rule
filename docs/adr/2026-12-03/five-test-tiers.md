# ADR — Five Test Tiers: Fast, Composed, Multi-Host, HA, and Port Parity

- Date: 2026-12-03 (UTC)
- Status: Accepted
- Owner: Human
- Claim type: ADR (Architecture Decision)
- Supersedes: [`ADR-13`](../2026-11-14/13-three-tier-testing.md)
- Related: [`AGENTS.md`](../../../AGENTS.md) §4; [`tools/test_tiers.sh`](../../../tools/test_tiers.sh); [`run-contract.md`](../../workflows/run-contract.md)

## Context

ADR-13 named three tiers: Fast, Composed, and Port parity. The distributed
platform added two isolation questions that the three-tier decision does not
name: whether services compose across separate container addresses, and whether
the Swarm profile survives a worker drain and a manager stop. `AGENTS.md` and
`tools/test_tiers.sh` already describe five tiers, so the decision record and
the normative rules disagree.

## Decision

**Five tiers, one name and one command each. Fast and the port-parity registry
check run on every pull request. Composed is required before a release.
Multi-host and HA are opt-in evidence tiers. No tier depends on the wall clock,
the execution order of tests, or the machine it runs on.**

| Tier | Evidence | Command | When |
|---|---|---|---|
| Fast — unit and integration | In-process transport fake; no socket, no filesystem outside the repository, no live market | `tools/gate.sh` (`make test`) | Every pull request |
| Composed | The real Compose stack: gateway, services, Postgres, MinIO, RabbitMQ | `tools/test_tiers.sh composed` (`make test-composed`) | Opt-in; required before release |
| Multi-host | Six services of the v2 profile on separate container addresses; the v3 profile adds the seventh | `tools/test_tiers.sh multi-host` | Opt-in |
| HA | The v3 Swarm profile on the single-host three-VM lab; drain one worker and stop one manager | `tools/test_tiers.sh ha` (`deploy/v3/test.sh`) | Opt-in; maximum `Simulated HA` |
| Port parity | Golden fixtures from the retired implementation, every numeric value matched to `1e-9` | `tools/test_tiers.sh parity`; `qr-governance check --checker port-parity` | Registry check every pull request; comparison when a port is registered and before release |

`Real HA` is a permanent non-goal under ADR-PC-001. A preflight that is not met
prints `UNVERIFIED` and exits non-zero; a tier that cannot run is not a pass.

## Alternatives considered

| Alternative | Why rejected |
|---|---|
| Keep ADR-13's three tiers and treat multi-host and HA as composed sub-cases | The isolation questions, commands, and evidence differ; a single label hides which boundary was tested |
| Run every tier on every pull request | Docker, Swarm, and lab availability would make the common gate slow and flaky |
| Document the five tiers only in `AGENTS.md` | The current decision record would still conflict with the normative rules |
| Drop multi-host because v3 is the current profile | The v2 service isolation remains a contract boundary and the tier is cheap to name |

## Consequences

- ADR-13 is superseded; its historical three-tier decision remains readable.
- `AGENTS.md`, the manual, `tools/test_tiers.sh`, and the architecture
  characteristics use the same five names.
- A release is not green until Composed has run and every registered port
  matches. Multi-host and HA evidence is opt-in and reported as such.
- A tier that is skipped is `Unverified`, never a pass.

## Verification

- `tools/test_tiers.sh --preview` lists the five tiers without Docker.
- `tools/gate.sh` runs Fast and the port-parity registry check.
- `tools/test_tiers.sh composed`, `multi-host`, and `ha` dispatch to their
  documented commands and fail closed when a prerequisite is missing.
- `qr-governance check --all` passes with this decision and the updated
  characteristics page.
