# Checkpoint A — Context and First Behaviour

## Spoken script (45–60 seconds)

My project is QuantRule. Backtests are cheap, but trustworthy backtests are not: one researcher must defend a result months later. The user is one quantitative researcher working alone on their own OHLCV candles; the reviewer reproduces the result without an account. My claim is a Behaviour Claim: for one quantitative researcher working alone on their own OHLCV candles, QuantRule will produce one evidence bundle from one rule over one dataset, and two equivalent runs over the same inputs and image digest will produce the same canonical digest, measured by a two-run comparison through the gateway, with the limitation that a digest says nothing about whether the rule has an edge. The first increment is one action: submit a rule over one dataset, receive one bundle, and read the data version, config hash, model identity, image digest, and canonical digest in provenance. Evidence is the client test and the two-run comparison. The limit is that a digest establishes reproducibility, not a trading edge. Non-goals: no profitability claim, no live trading, no tick, order-book, or machine-learning signal path.

## Handout

- **Panel:** Quantitative researcher · QuantRule — reproducible OHLCV evidence.
- **Description:** Reproducible evidence for rule-based OHLCV research.
- **Claim type:** Behaviour Claim.
- **Claim:** Same inputs and image digest, same evidence bundle and canonical digest, every time.
- **First increment:** submit one rule over one dataset → one bundle → provenance names data version, config hash, model identity, image digest, canonical digest.
- **Non-goals:** no profitability claim, no live trading, no tick/order-book/ML signal path.
- **Context:** candles-only; rule-based signals; deterministic; browser + command shell; course baseline release v2.6.0 (living release v2.8.0).

## Evidence appendix

First increment: `submit a rule over a dataset` → one bundle → `provenance.json`
records data version, config hash, model identity, image digest, and canonical
digest → command exits 0. The current repository has seven services in one
image behind one gateway contract; the run continues after the client closes.

| Evidence | What it shows |
|---|---|
| `cargo test -p quantrule-shell --test http_commands` | the shell prints the gateway result; no engine sits in the client |
| `tools/verify.sh` (`make verify`) | two equivalent runs over the same inputs print one canonical digest |
| a run's `provenance.json` | data version, config hash, model identity, image digest, canonical digest |
| [`docs/releases/2026-12-31/v2.6.0.md`](../../../releases/2026-12-31/v2.6.0.md) | baseline release record: full gate, release workflow gates, composed tier, staging digest, SBOM, CVE gate, `/health` digest check |
| [`docs/architecture/user-journey.md`](../../../architecture/user-journey.md) | the first-run journey, including browser + CLI and accounts mode |
| [`docs/course/methodology/test-inventory.md`](../test-inventory.md) | every test case at this snapshot |

**Limit:** fixture data and the release host; the digest does not establish an
edge. Cross-machine determinism is reviewer-executed. **Claim type:** Behaviour
Claim. **Snapshot:** v2.6.0 (2026-12-31); current release may be newer at
submission, so re-check the release map.
