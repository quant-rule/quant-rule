# Model Premise Campaign — Remaining Fourteen Waves

- Date: 2026-12-18 (UTC)
- Program: `PROGRAM-2026-12-17-01` (remaining `MO`, `VO`, `RI`, `VL`, `PA`, `FL`, `LQ`, `PR`, `ST`, `PG`, `PT`, `CA`, `SE`, `CL` cells)
- Status: Closed for development; 103 remaining premises development-resolved and 37 human-approved retired outcomes (21 pre-outcome, 12 claim-mismatch/overlap, 4 evaluator stop); no claim accepted
- Owner: Quant Researcher / Quant Developer / sequential same-agent Quant Validator pass (not independent)
- Protocol files: `config/research/PROGRAM-2026-12-17-01/*-protocol.json`
- Claims: `docs/registry/validation.json` `CLM-0301`..`CLM-0447`, plus blocked premises recorded in `config/research/PROGRAM-2026-12-17-01/claims.json`
- Claim type: Behaviour Claim; exploratory development result, no edge claim

## 1. Purpose and boundary

Execute each frozen wave protocol once on the `model_dev` cohort after the trend wave, using deterministic composed evaluation bundles whose manifests and raw claim results are committed under `docs/reports/2026-12-18/model-premise-results/` (historical evaluation used the 150-cell alpha; programme version 4 supersedes the version 3 884-opportunity envelope with the final 887-opportunity envelope and alpha `0.05/887 = 0.000056369785794813985`), with seed 0, 20-bar horizon, 0 bps costs, and 2,000 random/shuffle draws. No `model_validation`, `model_confirmation`, strategy, or portfolio partition was accessed; no claim was accepted, no baseline changed, and `model:price-core@2026-12-13` / `MODEL-2026-12-15-01` remain frozen. Sequential same-agent verification is not independent Quant Validator review.

## 2. Method and evaluator notes

- Direction/context claims use the registered `model-prediction` barrier path; magnitude/risk/structure claims use the typed `model-claim` evaluator; context lift/interaction claims resolve registered target claims.
- Event state filters apply at the event `available_bar_index`; interaction event-direction sign clauses compare the condition reading sign with the target event direction.
- The registry `progression` output list was completed with the already-published `leg_direction`, `progression_leg_direction`, and `progression_lifecycle_code` readings so context state clauses validate against the registry.
- Role promotions were not performed; `state_all` is conjunctive, so a union condition (`va_position < 0` or `> 1`) is a recorded blocker; `progress` one-bar change is not published; `signal.compression_breakout` is protocol-disabled in the frozen model config and needs a matched coiling baseline; zero-event events cannot be evaluated.
- Pre-outcome blocker counts: 21 of 140 premises (15 role-gate, 1 missing one-bar reading, 1 missing matched coiling baseline/disabled event, 1 unsupported union state condition, 3 zero-cohort-event targets).

## 3. Wave results

### momentum

Protocol: `config/research/PROGRAM-2026-12-17-01/momentum-protocol.json`; outcome: `closed_no_development_pass`; counts: {"error": 0, "fail": 10, "inconclusive": 0, "pass": 0, "retired_pre_outcome_blocker": 0}.

| Premise | Claim | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `MO-01` | `CLM-0301` | direction | 198 | 178 | -4.28% | -0.1683/— | 0.9035 | fail |
| `MO-02` | `CLM-0302` | direction | 212 | 185 | -6.36% | -0.1887/— | 0.9780 | fail |
| `MO-03` | `CLM-0303` | direction | 207 | 189 | +0.92% | -0.1196/— | 0.4273 | fail |
| `MO-04` | `CLM-0304` | direction | 210 | 194 | -4.38% | -0.1677/— | 0.9085 | fail |
| `MO-05` | `CLM-0305` | magnitude | 1035 | 706 | 0.3156 | -0.0885/0.7198 | 0.0055 | fail |
| `MO-06` | `CLM-0306` | magnitude | 3607 | 1303 | -0.0466 | -0.2656/0.1724 | 0.8496 | fail |
| `MO-07` | `CLM-0308` | context | 2956 | — | -0.1321 | -0.7703/0.5062 | — | fail |
| `MO-08` | `CLM-0310` | context | 3565 | 727 | -0.06% | — | 0.0365 | fail |
| `MO-09` | `CLM-0311` | direction | 13141 | 199 | -0.46% | -0.0176/— | 0.8696 | fail |
| `MO-10` | `CLM-0313` | context | 3020 | — | 0.5082 | -0.0635/1.0799 | — | fail |

Support claims:

| Claim | Subject | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `CLM-0307` | `signal.momentum_threshold` | magnitude | 2956 | 1440 | 0.0603 | -0.1481/0.2687 | 0.1594 | fail |
| `CLM-0309` | `signal.momentum_zero_cross` | direction | 3607 | 734 | +1.60% | -0.0080/— | 0.0295 | fail |
| `CLM-0312` | `signal.cci_threshold` | magnitude | 3020 | 1626 | 0.1445 | -0.0610/0.3500 | 0.0110 | fail |

### volatility

Protocol: `config/research/PROGRAM-2026-12-17-01/volatility-protocol.json`; outcome: `closed_no_development_pass`; counts: {"error": 0, "fail": 8, "inconclusive": 0, "pass": 0, "retired_claim_mismatch": 1, "retired_pre_outcome_blocker": 1}.

| Premise | Claim | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `VO-01` | `CLM-0314` | magnitude | 215 | 172 | 1.2345 | 0.3746/2.0944 | 1.0000 | fail |
| `VO-02` | `CLM-0315` | magnitude | 231 | 198 | -0.1327 | -1.1412/0.8759 | 0.7091 | fail |
| `VO-03` | `CLM-0316` | magnitude | 897 | 483 | 0.1809 | -0.2829/0.6447 | 0.0370 | fail |
| `VO-04` | `CLM-0317` | magnitude | 3200 | 1552 | 0.0718 | -0.1160/0.2597 | 0.1174 | fail |
| `VO-05` | `CLM-0318` | magnitude | 5445 | 1743 | -0.1338 | -0.2632/-0.0043 | 0.0010 | fail |
| `VO-06` | — | blocked | — | — | — | — | — | blocked pre-outcome: signal.compression_breakout is disabled in the frozen model config and has zero cohort events; matched coiling non-breakout baseline is not implemented |
| `VO-07` | `CLM-0320` | context | 2956 | — | -1.5879 | -2.4268/-0.7490 | — | fail |
| `VO-08` | `CLM-0321` | magnitude | 33256 | 1868 | 0.0888 | -0.1152/0.2927 | — | fail |
| `VO-09` | `CLM-0322` | magnitude | 1724 | 1057 | 0.3736 | 0.0852/0.6620 | 0.0005 | fail |
| `VO-10` | `CLM-0323` | magnitude | 33317 | 1872 | -0.1139 | -0.3379/0.1101 | — | fail |

Support claims:

| Claim | Subject | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `CLM-0319` | `signal.momentum_threshold` | magnitude | 2956 | 1440 | 0.0603 | -0.1481/0.2687 | 0.1594 | fail |

### risk

Protocol: `config/research/PROGRAM-2026-12-17-01/risk-protocol.json`; outcome: `closed_no_development_pass`; counts: {"error": 0, "fail": 6, "inconclusive": 1, "pass": 0, "retired_overlapping_evidence": 2, "retired_pre_outcome_blocker": 1}.

| Premise | Claim | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `RI-01` | `CLM-0324` | risk | 33313 | 1868 | 0.0004 | -0.0327/— | — | fail |
| `RI-02` | `CLM-0325` | risk | 33313 | 1868 | -0.0450 | -0.0774/— | — | fail |
| `RI-03` | `CLM-0326` | risk | 33313 | 1868 | -0.0260 | -0.0424/— | — | fail |
| `RI-04` | `CLM-0327` | risk | 33313 | 1868 | -0.0260 | -0.0424/— | — | fail |
| `RI-05` | — | blocked | — | — | — | — | — | blocked pre-outcome: signal.risk_expansion has zero events in the frozen model_dev cohort; no evaluable risk-event entries |
| `RI-06` | `CLM-0328` | risk | 35 | 30 | -0.3489 | -1.7606/1.0629 | 0.1684 | insufficient |
| `RI-07` | `CLM-0329` | risk | 4219 | 1525 | 0.0160 | -0.1166/0.1487 | 0.3348 | fail |
| `RI-08` | `CLM-0330` | risk | 1631 | 890 | -0.0417 | -0.2650/0.1816 | 0.2469 | fail |
| `RI-09` | `CLM-0331` | risk | 33337 | 1872 | -0.0943 | -0.1293/— | — | fail |
| `RI-10` | `CLM-0332` | risk | 32988 | 1851 | -0.0334 | -0.0595/— | — | fail |

### volume

Protocol: `config/research/PROGRAM-2026-12-17-01/volume-protocol.json`; outcome: `closed_no_development_pass`; counts: {"error": 0, "fail": 8, "inconclusive": 0, "pass": 0, "retired_pre_outcome_blocker": 2}.

| Premise | Claim | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `VL-01` | `CLM-0333` | direction | 1479 | 797 | +0.55% | -0.0384/— | 0.3368 | fail |
| `VL-02` | `CLM-0334` | direction | 2406 | 640 | -1.09% | -0.0532/— | 0.8661 | fail |
| `VL-03` | — | blocked | — | — | — | — | — | blocked pre-outcome: signal.profile_va_breakout has zero events in the frozen model_dev cohort; no evaluable direction entries |
| `VL-04` | `CLM-0335` | direction | 3096 | 522 | +0.77% | -0.0172/— | 0.1829 | fail |
| `VL-05` | `CLM-0336` | structure | 3671 | 1224 | -0.0433 | -0.3639/0.2773 | 0.7851 | fail |
| `VL-06` | `CLM-0337` | structure | 2927 | 946 | -0.1412 | -0.5390/0.2567 | 0.9910 | fail |
| `VL-07` | `CLM-0338` | direction | 253 | 227 | -3.56% | -0.1499/— | 0.8861 | fail |
| `VL-08` | `CLM-0339` | direction | 373 | 335 | -2.66% | -0.1192/— | 0.8686 | fail |
| `VL-09` | — | blocked | — | — | — | — | — | blocked pre-outcome: signal.profile_poc_cross outside value area requires a union (va_position < 0 or > 1); state_all supports conjunctive clauses only |
| `VL-10` | `CLM-0340` | direction | 6481 | 312 | +0.05% | -0.0163/— | 0.4853 | fail |

### participation

Protocol: `config/research/PROGRAM-2026-12-17-01/participation-protocol.json`; outcome: `closed_no_development_pass`; counts: {"error": 0, "fail": 5, "inconclusive": 2, "pass": 0, "retired_evaluator_stop": 3, "retired_pre_outcome_blocker": 0}.

| Premise | Claim | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `PA-01` | `CLM-0341` | direction | — | — | — | — | — | error: /home/zantgo/quant-rule-data/tmp/model-premise-2026-12-18/eval-all/BTCUSDT-2018/prediction.csv: no prediction rows |
| `PA-02` | `CLM-0342` | direction | — | — | — | — | — | error: /home/zantgo/quant-rule-data/tmp/model-premise-2026-12-18/eval-all/BTCUSDT-2020/prediction.csv: no prediction rows |
| `PA-03` | `CLM-0343` | structure | 3 | 3 | -1.0054 | -2.3309/0.3202 | 0.6662 | insufficient |
| `PA-04` | `CLM-0344` | direction | — | — | — | — | — | error: /home/zantgo/quant-rule-data/tmp/model-premise-2026-12-18/eval-all/BTCUSDT-2018/prediction.csv: no prediction rows |
| `PA-05` | `CLM-0345` | direction | 37 | 35 | +21.13% | -0.0560/— | 0.0060 | fail |
| `PA-06` | `CLM-0346` | magnitude | 3755 | 1678 | 0.0620 | -0.0948/0.2187 | 0.1144 | fail |
| `PA-07` | `CLM-0347` | context | 37 | 35 | +0.93% | — | 0.0040 | fail |
| `PA-08` | `CLM-0349` | context | 18 | — | -0.7766 | -3.0267/1.4734 | — | insufficient |
| `PA-09` | `CLM-0350` | direction | 564 | 486 | -0.51% | -0.0831/— | 0.6287 | fail |
| `PA-10` | `CLM-0351` | magnitude | 32362 | 1816 | -0.3747 | -0.6557/-0.0936 | — | fail |

Support claims:

| Claim | Subject | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `CLM-0348` | `signal.high_activity_limited_progress` | magnitude | 18 | 16 | 0.3866 | -1.5508/2.3241 | 0.2489 | insufficient |

### flow

Protocol: `config/research/PROGRAM-2026-12-17-01/flow-protocol.json`; outcome: `closed_no_development_pass`; counts: {"error": 0, "fail": 10, "inconclusive": 0, "pass": 0, "retired_pre_outcome_blocker": 0}.

| Premise | Claim | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `FL-01` | `CLM-0352` | direction | 4928 | 608 | -0.15% | -0.0195/— | 0.6042 | fail |
| `FL-02` | `CLM-0353` | direction | 3534 | 695 | -1.46% | -0.0488/— | 0.9685 | fail |
| `FL-03` | `CLM-0354` | direction | 4376 | 587 | -0.74% | -0.0290/— | 0.8376 | fail |
| `FL-04` | `CLM-0355` | direction | 5217 | 447 | -0.89% | -0.0296/— | 0.9125 | fail |
| `FL-05` | `CLM-0356` | direction | 219 | 207 | -1.19% | -0.1343/— | 0.6587 | fail |
| `FL-06` | `CLM-0357` | direction | 297 | 264 | -0.10% | -0.1049/— | 0.5582 | fail |
| `FL-07` | `CLM-0358` | direction | 383 | 334 | +0.88% | -0.0839/— | 0.3873 | fail |
| `FL-08` | `CLM-0359` | direction | 286 | 259 | +0.39% | -0.1068/— | 0.4663 | fail |
| `FL-09` | `CLM-0360` | context | 2555 | 679 | -0.78% | — | 0.8441 | fail |
| `FL-10` | `CLM-0362` | context | 3980 | — | -0.0841 | -0.3473/0.1792 | — | fail |

Support claims:

| Claim | Subject | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `CLM-0361` | `signal.force_index_cross` | magnitude | 3980 | 1419 | -0.0173 | -0.2009/0.1662 | 0.6552 | fail |

### liquidity

Protocol: `config/research/PROGRAM-2026-12-17-01/liquidity-protocol.json`; outcome: `closed_no_development_pass`; counts: {"error": 0, "fail": 8, "inconclusive": 0, "pass": 0, "retired_claim_mismatch": 2, "retired_pre_outcome_blocker": 0}.

| Premise | Claim | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `LQ-01` | `CLM-0363` | direction | 33307 | 216 | -1.13% | -0.0181/— | 1.0000 | fail |
| `LQ-02` | `CLM-0364` | magnitude | 33337 | 1872 | 0.0203 | -0.0997/0.1404 | — | fail |
| `LQ-03` | `CLM-0365` | magnitude | 33337 | 1872 | -0.0487 | -0.2418/0.1443 | — | fail |
| `LQ-04` | `CLM-0367` | context | 2956 | — | -0.1985 | -0.6162/0.2191 | — | fail |
| `LQ-05` | `CLM-0368` | magnitude | 33337 | 1872 | 0.2493 | -0.0636/0.5622 | — | fail |
| `LQ-06` | `CLM-0369` | direction | 575 | 314 | +3.12% | -0.0651/— | 0.0710 | fail |
| `LQ-07` | `CLM-0370` | direction | 623 | 300 | +5.79% | -0.0337/— | 0.0020 | fail |
| `LQ-08` | `CLM-0371` | context | 196 | 164 | -7.96% | — | 0.9225 | fail |
| `LQ-09` | `CLM-0373` | context | 575 | — | 0.5579 | -0.4156/1.5313 | — | fail |
| `LQ-10` | `CLM-0374` | context | 674 | — | +15.49% | -0.2840/0.5938 | — | fail |

Support claims:

| Claim | Subject | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `CLM-0366` | `signal.momentum_threshold` | magnitude | 2956 | 1440 | 0.0603 | -0.1481/0.2687 | 0.1594 | fail |
| `CLM-0372` | `signal.confirmed_pivot_rejection_high` | magnitude | 575 | 365 | 0.1199 | -0.4062/0.6460 | 0.2064 | fail |

### price-action

Protocol: `config/research/PROGRAM-2026-12-17-01/price-action-protocol.json`; outcome: `closed_no_development_pass`; counts: {"error": 0, "fail": 2, "inconclusive": 0, "pass": 0, "retired_pre_outcome_blocker": 8}.

| Premise | Claim | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `PR-01` | — | blocked | — | — | — | — | — | blocked pre-outcome: direction claim requires a signal-role event; signal.candle_momentum is context role and role promotion is not authorized |
| `PR-02` | — | blocked | — | — | — | — | — | blocked pre-outcome: direction claim requires a signal-role event; signal.candle_rejection is context role and role promotion is not authorized |
| `PR-03` | — | blocked | — | — | — | — | — | blocked pre-outcome: direction claim requires a signal-role event; signal.candle_marubozu is context role and role promotion is not authorized |
| `PR-04` | `CLM-0375` | magnitude | 3925 | 1577 | -0.0276 | -0.2243/0.1692 | 0.6952 | fail |
| `PR-05` | — | blocked | — | — | — | — | — | blocked pre-outcome: direction claim requires a signal-role event; signal.pattern_engulfing is context role and role promotion is not authorized |
| `PR-06` | — | blocked | — | — | — | — | — | blocked pre-outcome: direction claim requires a signal-role event; signal.pattern_hammer is context role and role promotion is not authorized |
| `PR-07` | — | blocked | — | — | — | — | — | blocked pre-outcome: direction claim requires a signal-role event; signal.pattern_star is context role and role promotion is not authorized |
| `PR-08` | — | blocked | — | — | — | — | — | blocked pre-outcome: direction claim requires a signal-role event; signal.pattern_three_soldiers is context role and role promotion is not authorized |
| `PR-09` | — | blocked | — | — | — | — | — | blocked pre-outcome: direction claim requires a signal-role event; signal.pattern_three_crows is context role and role promotion is not authorized |
| `PR-10` | `CLM-0376` | direction | 249 | 162 | +0.35% | -0.1181/— | 0.4713 | fail |

### structure

Protocol: `config/research/PROGRAM-2026-12-17-01/structure-protocol.json`; outcome: `closed_no_development_pass`; counts: {"error": 0, "fail": 10, "inconclusive": 0, "pass": 0, "retired_pre_outcome_blocker": 0}.

| Premise | Claim | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `ST-01` | `CLM-0377` | structure | 33893 | 1826 | 0.0131 | -0.0749/0.1010 | 0.0005 | fail |
| `ST-02` | `CLM-0378` | structure | 5900 | 1508 | 0.0045 | -0.2467/0.2557 | 0.4473 | fail |
| `ST-03` | `CLM-0379` | structure | 8241 | 1666 | 0.1200 | -0.0863/0.3262 | 0.0005 | fail |
| `ST-04` | `CLM-0380` | structure | 19399 | 1660 | -0.1242 | -0.2835/0.0350 | 1.0000 | fail |
| `ST-05` | `CLM-0381` | structure | 605 | 462 | 0.5758 | -0.2101/1.3617 | 0.0005 | fail |
| `ST-06` | `CLM-0382` | structure | 528 | 445 | -0.1674 | -0.7097/0.3750 | 0.8636 | fail |
| `ST-07` | `CLM-0383` | magnitude | 2632 | 1256 | 0.1673 | -0.1321/0.4667 | 0.0060 | fail |
| `ST-08` | `CLM-0384` | context | 2632 | — | 0.2761 | -0.4927/1.0450 | — | fail |
| `ST-09` | `CLM-0386` | context | 310 | 242 | -1.10% | — | 0.5352 | fail |
| `ST-10` | `CLM-0387` | structure | 252 | 155 | -0.4372 | -1.1171/0.2427 | 0.9875 | fail |

Support claims:

| Claim | Subject | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `CLM-0385` | `signal.trend_continuation` | direction | 635 | 462 | +1.14% | -0.0619/— | 0.3138 | fail |

### progression

Protocol: `config/research/PROGRAM-2026-12-17-01/progression-protocol.json`; outcome: `closed_no_development_pass`; counts: {"error": 0, "fail": 8, "inconclusive": 0, "pass": 0, "retired_claim_mismatch": 1, "retired_pre_outcome_blocker": 1}.

| Premise | Claim | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `PG-01` | `CLM-0388` | magnitude | 16760 | 1649 | -0.1061 | -0.4899/0.2776 | — | fail |
| `PG-02` | `CLM-0389` | magnitude | 18169 | 1743 | -0.1669 | -0.6258/0.2921 | — | fail |
| `PG-03` | `CLM-0391` | context | 388 | 302 | -1.80% | — | 0.6272 | fail |
| `PG-04` | `CLM-0393` | context | 3323 | — | -0.06% | -0.1422/0.1411 | — | fail |
| `PG-05` | `CLM-0395` | context | 3200 | — | -0.3283 | -1.0559/0.3993 | — | fail |
| `PG-06` | `CLM-0396` | magnitude | 170 | 148 | -0.2091 | -0.9122/0.4940 | 0.2224 | insufficient |
| `PG-07` | `CLM-0398` | context | 57 | 46 | +2.82% | — | 0.3813 | fail |
| `PG-08` | — | blocked | — | — | — | — | — | blocked pre-outcome: one-bar progress change is not a published reading; magnitude contrast cannot be computed from the progress level alone |
| `PG-09` | `CLM-0400` | context | 629 | 454 | +0.29% | — | 0.2909 | fail |
| `PG-10` | `CLM-0401` | structure | 230 | 169 | -0.0794 | -0.8357/0.6768 | 0.6197 | fail |

Support claims:

| Claim | Subject | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `CLM-0390` | `signal.trend_continuation` | direction | 635 | 462 | +1.14% | -0.0619/— | 0.3138 | fail |
| `CLM-0392` | `signal.momentum_threshold` | direction | 2956 | 648 | +0.36% | -0.0319/— | 0.3383 | fail |
| `CLM-0394` | `signal.range_expansion` | magnitude | 3200 | 1552 | 0.0718 | -0.1160/0.2597 | 0.1174 | fail |
| `CLM-0397` | `signal.ema_pair_cross` | direction | 1009 | 457 | +0.09% | -0.0596/— | 0.4883 | fail |
| `CLM-0399` | `signal.macd_zero_cross` | direction | 1107 | 606 | +0.90% | -0.0412/— | 0.2959 | fail |

### path

Protocol: `config/research/PROGRAM-2026-12-17-01/path-protocol.json`; outcome: `closed_no_development_pass`; counts: {"error": 0, "fail": 9, "inconclusive": 0, "pass": 0, "retired_evaluator_stop": 1, "retired_pre_outcome_blocker": 0}.

| Premise | Claim | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `PT-01` | `CLM-0403` | context | 1073 | 552 | -0.07% | — | 0.1699 | fail |
| `PT-02` | `CLM-0404` | context | 1051 | 547 | -0.02% | — | 0.1559 | fail |
| `PT-03` | `CLM-0405` | context | 4012 | — | -7.57% | -0.3558/0.2044 | — | fail |
| `PT-04` | `CLM-0406` | context | 4012 | — | +4.65% | -0.3031/0.3960 | — | fail |
| `PT-05` | `CLM-0408` | context | 58 | 58 | -4.41% | — | 0.7856 | fail |
| `PT-06` | `CLM-0410` | context | 246 | 182 | -1.42% | — | 0.5662 | fail |
| `PT-07` | `CLM-0411` | context | 183 | 168 | -1.26% | — | 0.5417 | fail |
| `PT-08` | `CLM-0413` | context | — | — | — | — | — | error: the interaction claim has no evaluable in/out state entries (in=0, out=3200) |
| `PT-09` | `CLM-0415` | context | 13 | 13 | -16.04% | — | 0.9295 | fail |
| `PT-10` | `CLM-0416` | context | 293 | 199 | +1.86% | — | 0.1339 | fail |

Support claims:

| Claim | Subject | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `CLM-0402` | `signal.momentum_zero_cross` | direction | 3607 | 734 | +1.60% | -0.0080/— | 0.0295 | fail |
| `CLM-0407` | `signal.momentum_threshold` | direction | 2956 | 648 | +0.36% | -0.0319/— | 0.3383 | fail |
| `CLM-0409` | `signal.trend_continuation` | direction | 635 | 462 | +1.14% | -0.0619/— | 0.3138 | fail |
| `CLM-0412` | `signal.range_expansion` | magnitude | 3200 | 1552 | 0.0718 | -0.1160/0.2597 | 0.1174 | fail |
| `CLM-0414` | `signal.ema_pair_cross` | direction | 1009 | 457 | +0.09% | -0.0596/— | 0.4883 | fail |

### cross-asset

Protocol: `config/research/PROGRAM-2026-12-17-01/cross-asset-protocol.json`; outcome: `closed_no_development_pass`; counts: {"error": 0, "fail": 5, "inconclusive": 0, "pass": 0, "retired_claim_mismatch": 1, "retired_pre_outcome_blocker": 4}.

| Premise | Claim | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `CA-01` | — | blocked | — | — | — | — | — | blocked pre-outcome: direction claim requires a signal-role event; signal.relative_strength_cross is diagnostic role and promotion is not authorized |
| `CA-02` | — | blocked | — | — | — | — | — | blocked pre-outcome: direction claim requires a signal-role event; signal.lead_lag_cross is diagnostic role and promotion is not authorized |
| `CA-03` | `CLM-0417` | magnitude | 19416 | 1280 | 0.1921 | -0.3009/0.6851 | — | fail |
| `CA-04` | — | blocked | — | — | — | — | — | blocked pre-outcome: context claim subject co_movement is diagnostic role; promotion is not authorized |
| `CA-05` | `CLM-0418` | magnitude | 19416 | 1280 | 0.2896 | -0.1402/0.7193 | — | fail |
| `CA-06` | `CLM-0419` | direction | 19400 | 308 | -0.10% | -0.0198/— | 0.6797 | fail |
| `CA-07` | `CLM-0420` | direction | 4233 | 303 | +1.11% | -0.0103/— | 0.0680 | fail |
| `CA-08` | `CLM-0422` | context | 895 | — | +7.69% | -0.2280/0.3818 | — | fail |
| `CA-09` | — | blocked | — | — | — | — | — | blocked pre-outcome: subject/events relative_strength_cross and breadth_cross are diagnostic role; direction target and context claim require role promotion |
| `CA-10` | `CLM-0424` | context | 2166 | — | 0.2028 | -0.4609/0.8665 | — | fail |

Support claims:

| Claim | Subject | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `CLM-0421` | `signal.ema_pair_cross` | direction | 759 | 351 | -1.29% | -0.0821/— | 0.7766 | fail |
| `CLM-0423` | `signal.momentum_threshold` | magnitude | 2166 | 1076 | 0.1208 | -0.1323/0.3738 | 0.0605 | fail |

### session

Protocol: `config/research/PROGRAM-2026-12-17-01/session-protocol.json`; outcome: `closed_no_development_pass`; counts: {"error": 0, "fail": 9, "inconclusive": 0, "pass": 0, "retired_claim_mismatch": 1, "retired_pre_outcome_blocker": 0}.

| Premise | Claim | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `SE-01` | `CLM-0425` | direction | 800 | 657 | -0.66% | -0.0724/— | 0.6737 | fail |
| `SE-02` | `CLM-0426` | magnitude | 800 | 685 | -0.1042 | -0.5031/0.2946 | 0.7851 | fail |
| `SE-03` | `CLM-0427` | context | 248 | 214 | -1.92% | — | 0.8011 | fail |
| `SE-04` | `CLM-0428` | context | 800 | — | -0.1295 | -1.0719/0.8130 | — | fail |
| `SE-05` | `CLM-0429` | context | 412 | 345 | -1.44% | — | 0.8271 | fail |
| `SE-06` | `CLM-0431` | context | 409 | 340 | -0.23% | — | 0.8731 | fail |
| `SE-07` | `CLM-0432` | context | 800 | — | -0.4125 | -1.6141/0.7891 | — | fail |
| `SE-08` | `CLM-0433` | context | 412 | 345 | -1.44% | — | 0.8271 | fail |
| `SE-09` | `CLM-0434` | context | 417 | 348 | +3.06% | — | 0.4018 | fail |
| `SE-10` | `CLM-0435` | direction | 567 | 518 | +0.81% | -0.0676/— | 0.3718 | fail |

Support claims:

| Claim | Subject | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `CLM-0430` | `signal.opening_range_fade` | direction | 767 | 619 | -2.29% | -0.0904/— | 0.9075 | fail |

### calendar

Protocol: `config/research/PROGRAM-2026-12-17-01/calendar-protocol.json`; outcome: `closed_no_development_pass`; counts: {"error": 0, "fail": 2, "inconclusive": 0, "pass": 0, "retired_claim_mismatch": 4, "retired_pre_outcome_blocker": 4}.

| Premise | Claim | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `CL-01` | — | blocked | — | — | — | — | — | blocked pre-outcome: context claim subject calendar_bucket is diagnostic role; context-role promotion is not authorized |
| `CL-02` | — | blocked | — | — | — | — | — | blocked pre-outcome: context claim subject calendar_bucket is diagnostic role; context-role promotion is not authorized |
| `CL-03` | `CLM-0437` | context | 3200 | — | -0.1070 | -0.7235/0.5094 | — | fail |
| `CL-04` | `CLM-0439` | context | 215 | — | -0.2618 | -2.0939/1.5703 | — | fail |
| `CL-05` | `CLM-0441` | context | 224 | 193 | +0.75% | — | 0.5252 | fail |
| `CL-06` | `CLM-0443` | context | 2867 | — | 0.1528 | -0.4838/0.7895 | — | fail |
| `CL-07` | — | blocked | — | — | — | — | — | blocked pre-outcome: signal.absorption_break has zero events in the frozen model_dev cohort; no evaluable context target lift |
| `CL-08` | — | blocked | — | — | — | — | — | blocked pre-outcome: context claim subject calendar_bucket is diagnostic role; context-role promotion is not authorized |
| `CL-09` | `CLM-0445` | context | 2096 | 549 | -0.28% | — | 0.9200 | fail |
| `CL-10` | `CLM-0447` | context | 439 | 352 | -3.95% | — | 0.9420 | fail |

Support claims:

| Claim | Subject | Type | n | Clusters | Effect | Corrected bound | Control p | Screen |
|---|---|---|---:|---:|---:|---|---:|---|
| `CLM-0436` | `signal.range_expansion` | magnitude | 3200 | 1552 | 0.0718 | -0.1160/0.2597 | 0.1174 | fail |
| `CLM-0438` | `signal.atr_compression` | magnitude | 215 | 172 | 1.2345 | 0.3746/2.0944 | 0.0005 | fail |
| `CLM-0440` | `signal.opening_range_breakout` | direction | 800 | 657 | -0.66% | -0.0724/— | 0.6737 | fail |
| `CLM-0442` | `signal.rvol_expansion` | magnitude | 2867 | 1623 | 0.2900 | 0.0524/0.5277 | 0.0005 | fail |
| `CLM-0444` | `signal.rsi_threshold` | direction | 5817 | 437 | -1.13% | -0.0309/— | 0.9660 | fail |
| `CLM-0446` | `signal.vwap_reclaim` | direction | 1479 | 797 | +0.55% | -0.0384/— | 0.3368 | fail |

## 4. Disposition and limitations

Mechanically observed claims: 147 total (0 development pass, 138 fail, 5 insufficient/inconclusive, 4 evaluator stop). Final closure: 103 of 140 remaining premises are development-resolved and 37 are human-approved retired outcomes without new evidence (21 pre-outcome, 12 claim-mismatch/overlap, 4 evaluator stop); all 150 premises across the programme have final dispositions. See `docs/reports/2026-12-18/programme-2026-12-17-01-final-closure.md` and `docs/reports/2026-12-18/wp5-review-remediation.md`. Development passes are not accepted claims or baselines; no confirmation partition was accessed.

- Two instruments, five instrument-years (four for cross-asset), one timeframe, one 20-bar horizon, zero cost; no execution, position sizing, P&L, or portfolio result.
- The checks are a sequential same-agent pass, not an independent Quant Validator record.
- Underpowered or zero-entry results are blockers/insufficient, never passes.

## 5. Post-review remediation

See [`wp5-review-remediation.md`](wp5-review-remediation.md) for the 12 semantic-mismatch/overlap reclassifications, 4 evaluator-stop distinctions, and the immutable-history boundary. Mechanical outcome rows above remain the original observations; only mutable resolution status changed.

## 6. Final closure

All 150 premises have final dispositions. The 37 blocked/unresolved remaining cells are closed as human-approved retired outcomes without new evidence; see [`programme-2026-12-17-01-final-closure.md`](programme-2026-12-17-01-final-closure.md).


## 7. Version 3 reconciliation and committed evidence

Programme version 3 (migration `0041_programme_search_space_v3`) recorded the
884-opportunity envelope at `0.05/884 = 0.00005656108597285068`.
Programme version 4 (migration `0042_programme_search_space_v4`) supersedes
that accounting with the complete 887-opportunity envelope
(`0.05/887 = 0.000056369785794813985`, including all three prior
`PROGRAM-2026-12-14-01` cells) across all 15 protocols, `claims.json`, and the
programme decision records.
The historical raw claim results under
`docs/reports/2026-12-18/model-premise-results/` were generated with the
original 150-cell alpha; all 147 remaining-wave registered claims have
fail/insufficient/stop outcomes, so the stricter correction cannot create a
development pass. Evaluation bundle manifests are committed alongside the
claim results; the external raw evaluation bundles remain historical inputs and
the result files are the repository evidence. No claim was accepted, no
baseline changed, and no confirmation partition was accessed.
