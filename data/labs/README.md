# Labs

- Status: Historical; the local lab commands are retired.

One complete `backtest` result plus its root summary, produced by the retired
`backtest --out` and `lab summary` commands (Git history).

- Naming: `lab-result-YYYY-MM-DDTHH-MM-SSZ` in UTC.
- Produced by: `backtest --out data/labs/<lab>` followed by
  `lab summary <lab> --role ... --created-utc ...`.
- Content: the five bundles `model`, `strategy`, `execution`, `portfolio`, and
  `analytical`, plus one `summary.txt`.
- A lab is evidence only for the data version and configuration recorded in it.
- Delete a lab when it is no longer cited; a stale lab is misleading.
- Current evidence path: `run submit`, `run status`, `run fetch`, and the
  canonical digest; see the [backtest workflow](../../docs/workflows/backtest.md).
