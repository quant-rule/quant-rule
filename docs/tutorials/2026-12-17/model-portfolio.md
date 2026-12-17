# Model Portfolio Roster and Selection

- Date: 2026-12-17 (UTC)
- Status: Current
- Audience: operator or agent reviewing the model portfolio

## Goal

Read the 15 candidate domain models with their claim grades, accepted
baselines, and the model selection declared by a `quantrule.strategy/v12`
configuration. Both clients show the same read model; neither computes a
reading or an acceptance.

## Steps

1. Read the roster, claim grades, and accepted baselines.

```bash
quantrule models
```

2. Read one configuration's selected models and baseline references.

```bash
quantrule model selection <config_id>
```

3. In the browser, open **Research → Programme**. The Model portfolio section
   shows the roster, claim grades, accepted baselines, and the selection form
   with the same fields.

## What it proves

The roster is a projection over the compiled registry and the evidence ledger.
Claim grades are not evidence of statistical independence between models, and
an executable model artifact is not an accepted model baseline.

## Failure

- `config.invalid`: the configuration is unknown, invalid, or not a v12 model
  selection.
- `profile.not_found`: the active profile is unknown.
- `service.unavailable`: the evidence or data service is not reachable.
