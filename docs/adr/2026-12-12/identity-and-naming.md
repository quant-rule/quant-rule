# ADR — Line@Date Identity and One Model with Measurement Families

- Date: 2026-12-12 (UTC)
- Status: Accepted (2026-12-12 UTC)
- Decision owner: Human
- Approval: human decision 2026-12-12: `kind:line@UTC-date`; one model with momentum, volatility, and risk families
- Related: [`identity-and-naming.md`](../../architecture/identity-and-naming.md), [#1633](https://github.com/quant-rule/quant-rule/issues/1633)
- Supersedes: the `M1.x` / `SRxx` / `E1.0` / `P1.0` naming registry
- Claim type: ADR (Architecture Decision)

## Context

The model and strategy identities used `M1.0`, `M1.3`, `SR13`, `S1.0`, `E1.0`,
and `P1.0`. The forms read as semantic versions, collide across kinds, and force
a reader to know which family a number belongs to. Report artifacts also used
`model_version` for the package version while run provenance used it for the
model identity. The model currently carries 13 measurement taxonomies in one
aligned bundle; momentum has one indicator and risk has none.

## Decision

1. Every model, strategy, execution, portfolio, and policy identity is
   `<kind>:<line>@<YYYY-MM-DD>`. The line names the premise; the date is the UTC
   freeze date.
2. The current model is `model:price-core@2026-12-12`. It is one model stage and
   one aligned bundle with momentum, volatility, and risk added to the existing
   measurement families. The three families are not three model artifacts.
3. A strategy may read any subset of the published families. It remains the
   decision layer; a measurement family is not a prediction.
4. `model_version` means the model identity in every artifact. The package and
   serializer version moves to `object_version`.
5. The old model/strategy surface is purged from the current tree. Audits,
   execution plans, AI logs, releases, architecture, workflows, and port-parity
   evidence remain historical records. Git history is the archive.
6. Schema versions remain numeric parser contracts; they are not editions.

## Alternatives considered

| Alternative | Consequence | Rejected because |
|---|---|---|
| Keep `M1.x` / `SRxx` | Familiar | Still reads as a version number and collides across kinds |
| Pure semantic versions (`2.1.0`) | Sortable | Does not say what the premise is and reintroduces v-numbers |
| Codename + date (`atlas@2026-12-12`) | Memorable | Requires a lookup table; the name does not describe the premise |
| Content hash as identity | Exact | Not conversational; the human cannot name a research edition |
| Three model artifacts (one per family) | Independent family lineage | Moves composition into the strategy; requires multi-artifact alignment, run identity, and stage-contract changes; only three of 13 taxonomies would split |
| Three predictive experts | Ensemble/meta-model | The model publishes measurements, not predictions or confidence; out of scope for the rule-based path |
| Keep `model_version` as package version | No schema bump | Two meanings for one field; the defect remains |

## Consequences

- Current configs use the new grammar and reject legacy ids. Historical rows keep
  their recorded strings.
- The model edition is the composition identity; a family change freezes a new
  model edition. The strategy identity is independent and never embeds it.
- The purge removes the accepted compression baselines from the current tree.
  The strategy tier stays closed until the new model earns an accepted baseline.
- Report provenance and model result schemas bump to carry the identity and the
  object version unambiguously.
- A future model library with separate family artifacts requires a new ADR and a
  stage-contract change. It is deferred, not rejected forever.
