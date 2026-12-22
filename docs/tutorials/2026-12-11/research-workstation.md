# Research Workstation

- Date: 2026-12-11 (UTC)
- Status: Current
- Audience: operator or agent opening one result in both clients

## Goal

Read the derived evaluation of one succeeded run, compare it with the published
portfolio report, and export the canonical chart folder.

## Steps

1. Find a succeeded run.

```bash
quantrule run list --status succeeded --limit 5
```

2. Read the published portfolio report. This is the record from
   `portfolio/metrics.json`; it does not recompute a value.

```bash
quantrule run report <run_id>
```

3. Read the derived analysis. It adds trade, return, risk, risk-adjusted,
   benchmark, cost, statistical, exposure, regime, and robustness rows. Every
   unavailable row carries a stable reason.

```bash
quantrule run analysis <run_id>
```

Narrow the human view to one section:

```bash
quantrule run analysis <run_id> --section risk
```

4. Export the canonical chart folder. The shell downloads the same deterministic
   SVGs, manifest, and README that the browser's Download all action saves.
   The same presentation-only rule covers the server-generated research
   comparison and simulation review PDFs; `--out` writes locally and atomically.

```bash
quantrule run charts <run_id> ./charts
quantrule research export <improvement_id> --format pdf --out comparison.pdf
quantrule simulation export <sim_id> --format pdf --out review.pdf
quantrule run email preview <run_id>
quantrule research email <improvement_id> --baseline <baseline_id>
quantrule research email preview <improvement_id> --baseline <baseline_id>
quantrule simulation email <sim_id>
quantrule simulation email preview <sim_id>
```

Open `./charts/index.html` in a browser or inspect one SVG.

5. In the browser, open **Results → Backtests**, select the run, and use the
   **Analysis** and **Charts** tabs. The masthead keeps the active profile and
   the same navigation groups; **Help** contains the panel guide, metric
   dictionary, chart dictionary, colour legend, and command reference.

## What it proves

The analysis is a derived evaluation, not evidence. The run's canonical digest
and its published artifacts remain the evidence. The chart export is
presentation only.

## Failure

- `run.not_found`: the run id is unknown for the active profile.
- `run.invalid`: the run does not publish the artifact required by the view.
- `service.unavailable`: the evidence service is not reachable.
