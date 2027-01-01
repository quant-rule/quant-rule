# QuantRule — Project Overview

A deterministic research platform that helps individual researchers find a
rule-based trading edge by turning an OHLCV hypothesis into reproducible,
cost-aware evidence.

- **Users:** multiple individual quantitative researchers on one machine or a
  small internal server; each user owns private profiles. A reviewer reproduces
  a result from a portable bundle and digest without an account. One operator
  runs the stack.
- **What exists:** a deterministic pipeline — data, model, backtest
  (strategy/execution/portfolio), and evidence — plus a separate simulation
  research plane. Released as `v2.6.0`: seven services, seven binaries, one
  image, ten long-running containers plus one-shot setup/migration jobs, a
  PostgreSQL instance with four logical databases, MinIO, and RabbitMQ. Clients
  are the Svelte browser client and the `quantrule` command shell; the desktop
  distribution is retired.
- **How it is judged:** the same candles, configuration, and image digest
  produce the same canonical digest; a reviewer compares one digest; a negative
  result is a valid outcome. The architecture is a service-based system with a
  synchronous deterministic data plane, an asynchronous control plane, and a
  separate hindsight research plane.
- **Constraints and non-goals:** candles-only; rule-based deterministic signals
  (no ML/statistical signal path); no teams, tenancy, cloud runtime, or hosted
  production environment; no live trading; no profitability claim. The
  supported deployment is single-host; multi-user remote access uses accounts
  over HTTPS; no Real HA/failover and no signed image.
- **Team:** individual project; Santiago Rojas is the sole named human
  contributor and decision owner. AI assistance and its verification are recorded in
  [`docs/ai-transparency-log/`](../../../ai-transparency-log/) and summarized in
  [`00-general-notes.md`](00-general-notes.md).
