# Strategy RVOL Expansion — AI Transparency Log

- Date: 2026-12-15 (UTC)
- Tool: OpenCode agent session (DeepSeek V4.1 Flash)
- Work item: `STRATEGY-2026-12-15-01` / `docs/reports/2026-12-15/strategy-rvol-expansion-result.md`
- Claim type: Behaviour Claim; strategy development, no edge claim

## Intent and boundary

The human accepted the model baseline `MODEL-2026-12-15-01` and asked the agent
to provide the next strategy hypothesis and continue (`you prive it`;
`continue continue continue`). The agent drafted the rule, governance charter,
qualification criteria, and pre-registered 15-cell `strategy_dev` development
matrix; ran the feasibility preflight; submitted the 15 primary pipeline runs
through the gateway; reviewed the published metrics; and recorded the failed
development result. No model, execution, portfolio, data, or workflow code or
configuration changed beyond the strategy configuration tree and qualification
criteria record. The validation partition, 9 bps sensitivity runs, candidate
freeze, baseline acceptance, and `no-edge` decisions were not opened or
recorded by the agent.

## Implemented and verified

| Item | Observed |
|---|---|
| Hypothesis | `strategy:rvol-expansion-follow@2026-12-15` written by the agent at human request; event `(3,11,6,43)` direction 0, 1h, 2 ATR stop, 4 ATR target, 20-bar time stop |
| Pre-registration | `config/research/STRATEGY-2026-12-15-01/cells/` staged 15 primary 6 bps cells and 15 sensitivity 9 bps cells; 15 `STRATEGY-2026-12-15-01..15` records created before submission with fixed hypothesis, data/config IDs, criteria, and green criteria |
| Feasibility | `qr-governance improvement feasibility` passes at 6 and 9 bps for BTCUSD, ETHUSD, and EURUSD; worst breakeven EURUSD 9 bps 46.27% median, 49.79% P25 |
| Data | 15 calendar-year slices (2018–2022) derived from admitted M1 sources and uploaded to profile `strategy-rvol-2026-12-15`; dataset digests recorded in each manifest |
| Development | All 15 primary runs succeeded with canonical digests; pooled net -$8,032.28 (-5.3549%), profit factor 0.8584, 1,341 trades, 4/15 positive cells, 1/3 positive instruments, 0/5 positive annual slices, worst cell max drawdown 19.01%, 14/15 halted |
| Stop rule | 9 bps sensitivity not submitted and `strategy_validation` 2024 not opened after primary failure; no candidate frozen and no strategy baseline accepted |
| Reproducibility | Duplicate submission of `btcusd-2018-6bps` returned the existing run id and canonical digest; `run fetch` verified artifact hashes; no independent second run was performed |
| Governance | `qr-governance check --all` run after records; no code behavior changed |

## Learning

- The accepted model magnitude claim did not imply directional persistence.
  Using the event bar's close-open sign as a side selector lost after cost in
  11 of 15 cells, and costs exceeded the pre-cost loss.
- The 1h EURUSD cells produce many trades but the ATR/cost margin is thin;
  commission dominates the net result.
- The 15% drawdown halt latches on a close breach without force-closing the open
  position, so published max drawdown can overshoot the limit; this is recorded
  as a limitation, not changed in this work item.
- Human decisions remain open: the 15 research records are `submitted` and need
  `research decide --decision no-edge` to close; no validation or baseline was
  accepted.
