# Model Portfolio Roster and Selection

- Date: 2026-12-17 (UTC)
- Status: Current
- Audience: operator or agent reviewing the model portfolio

## Goal

Read the 16 candidate domain models with their claim grades, accepted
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

3. Read one ELPM diagnostic report for a stored dataset, v5 config, timeframe,
   and optional bar. The command is diagnostic only; no ELPM claim or baseline
   is accepted and ELPM is not strategy-selectable.

```bash
quantrule model elpm <data_version> <config_id> --timeframe 1h
```

4. In the browser, open **Research → Programme**. The Model portfolio section
   shows the roster, claim grades, accepted baselines, the selection form, and
   the ELPM diagnostic report with the same fields.

## What it proves

The roster is a projection over the compiled registry and the evidence ledger.
Claim grades are not evidence of statistical independence between models, and
an executable model artifact is not an accepted model baseline.

## Failure

- `config.invalid`: the configuration is unknown, invalid, or not a v12 model
  selection.
- `profile.not_found`: the active profile is unknown.
- `service.unavailable`: the evidence or data service is not reachable.
