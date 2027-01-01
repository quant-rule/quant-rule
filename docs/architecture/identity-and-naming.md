# Identity and Naming

- Date: 2026-12-12 (UTC)
- Status: Current
- ADR: [`ADR 2026-12-12`](../adr/2026-12-12/identity-and-naming.md)
- Scope: model, strategy, execution, portfolio, and policy identities
- Claim type: naming and traceability contract; no edge claim

## 1. Purpose

A model, a strategy, an execution contract, a portfolio contract, and a policy
each have one immutable identity. The identity says **what the thing is** and
**when its edition was frozen**. It is not a run id, a schema version, or a
content hash.

The grammar replaces the old `M1.x` / `SRxx` / `E1.0` / `P1.0` forms, which read
as version numbers and collided across kinds.

## 2. Grammar

```text
identity = kind ":" line "@" edition
kind     = "model" | "strategy" | "execution" | "portfolio" | "policy"
line     = ALPHA (ALPHA | DIGIT | "-"){1,39}
edition  = YYYY "-" MM "-" DD
```

Examples:

| Kind | Identity | Slug |
|---|---|---|
| Model | `model:price-core@2027-01-07` | `model-price-core-2027-01-07` |
| Strategy | `strategy:compression-fade@2026-12-12` | `strategy-compression-fade-2026-12-12` |
| Execution | `execution:next-open@2026-12-12` | `execution-next-open-2026-12-12` |
| Portfolio | `portfolio:fixed-risk@2026-12-12` | `portfolio-fixed-risk-2026-12-12` |
| Policy | `policy:research@2026-12-12` | `policy-research-2026-12-12` |

## 3. Rules

1. Lowercase only. No whitespace, dots, underscores, or trailing hyphen in the
   line. The line starts with a letter and is 2–40 characters.
2. The edition is a valid UTC Gregorian date. It is the **freeze date**, assigned
   by a human; no engine reads the clock for it. A future-dated edition requires
   a dated human approval recorded in
   [`docs/registry/model-freeze-exceptions.json`](../registry/model-freeze-exceptions.json);
   an undeclared future date fails the `model-dates` gate.
3. An identity is immutable and never reused. A changed premise is a new line. A
   changed rule within the same premise is a new edition date.
4. One freeze per line per UTC day. A second same-day freeze waits for the next
   UTC day; duplicate same-line same-day freezes are rejected by the
   `model-dates` checker.
5. A model and a strategy never share an identity. No identity embeds another
   identity. The run config is the only place they meet.
6. Run records keep `MODEL-YYYY-MM-DD-NN`, `STRATEGY-YYYY-MM-DD-NN`, and
   `PORTFOLIO-YYYY-MM-DD-NN`. They are chronological records, not identities.
7. The line is a premise, not a feature list. `price-core` names the flat
   price/volume measurement model; `compression-fade` names one strategy rule.
8. A retired identity stays retired. Git history is the archive.

## 4. Field semantics

| Field | Meaning |
|---|---|
| `model_id` | model identity |
| `execution_id` | execution identity |
| `portfolio_id` | portfolio identity |
| `policy_id` (where present) | policy identity |
| strategy `id` | strategy identity |
| `model_version` in run, stage, simulation, report, model result, model object, and model bundle manifest | model identity |
| `object_version` | package/serializer version (`CARGO_PKG_VERSION`) |
| `registry_version` | registry date-dot version, `2027-01-07.1` |
| pack `name` | human label; not an identity |
| pack `version` | human label; not the pack identity |

The pack identity remains the SHA-256 of its canonical bytes. `name` and
`version` are labels; a pack may follow the strategy line and edition date by
convention, but neither field is validated as an identity.

## 5. What is not an identity

- **Schema version.** `quantrule.model/v4`, `quantrule.run/v5`,
  `quantrule.model-bundle/v2`, `quantrule.strategy/v1`, and
  `quantrule.pack/v1` are wire-format parser contracts. They stay numeric and
  independent of the edition.
- **Run id.** A run is identified by its canonical digest or run record id.
- **Content id.** A pack, signal, model artifact, and dataset are identified by
  their SHA-256.
- **File path.** A worktree, branch, or artifact path uses the slug; the slug is
  not the identity.

## 6. Lifecycle

```text
candidate -> frozen edition -> accepted baseline -> superseded -> retired
```

Only a human freezes an edition or accepts a baseline. A model edition does not
imply a strategy edition, and a strategy edition does not imply a model edition.
A run record names both identities explicitly.

## 7. Migration

The old identities are rejected in current configs. A current file must use the
new grammar; a malformed or legacy value is a config error naming the expected
shape. Historical run rows keep their recorded strings.

The model edition is `model:price-core@2027-01-07`; its families are momentum,
volatility, and risk, together with the existing trend, structure, volume, flow,
participation, price-action, path, cross-asset, session, calendar, and
progression families. A family is a taxonomy group inside the model edition, not
a separate model artifact.

## 8. Enforcement

- `crates/quantrule-api/src/identity.rs` parses and validates the grammar.
- `crates/quantrule-app/src/config/run.rs` validates `model_id`, `execution_id`,
  and `portfolio_id`.
- `crates/quantrule-app/src/config/strategy.rs` validates a strategy `id`.
- `crates/quantrule-model-service/src/bundle.rs` writes the model identity into
  the model bundle manifest; the v5 model artifact header checks it.
- The simulation entry identity and the model artifact header compare the same
  canonical string.
- `docs/registry/model-golden-lock.json` locks the model golden fixture digest
  to the model identity and registry version; the `model-identity` checker
  requires the lock, identity, and registry to move together.
- `model-dates` rejects future-dated model editions, registry versions, and
  claim dates unless covered by the dated human approval record, and rejects
  duplicate same-line same-day freezes; see
  [`docs/registry/model-freeze-exceptions.json`](../registry/model-freeze-exceptions.json)
  and the dated decision at
  [`docs/governance/2027-01-01/fresh-whole-project-audit-model-freeze-approval.md`](../governance/2027-01-01/fresh-whole-project-audit-model-freeze-approval.md);
  earlier approvals remain historical.
- Registry, validation, verification, and doc-length checkers run in the gate.
