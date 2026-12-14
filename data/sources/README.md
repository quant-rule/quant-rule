# Sources

Raw provider candles. This is the only data that cannot be rebuilt from the
repository.

- Naming: `<SYMBOL>_<TF>_<start>_<end>.csv`, for example
  `BTCUSD_M1_2024-01-01_2024-12-31.csv`.
- Intake: `dataset upload <csv-path> [--name <name>]`. The shell reads the file
  and sends it to the data service; the service normalizes, hashes, and stores
  the canonical form. There is no source-fetch command in the current product.
- Ladder inputs: `inspect timeframes` and a run consume a one-minute source.
  Native `5m`, `15m`, and `1h` files are inspection references and are rejected
  as ladder inputs.

## Accepted CSV shape

| Rule | Accepted |
|---|---|
| Encoding | UTF-8 without a BOM. |
| Header | Optional; if present, `date`/`timestamp`/`time`, `open`, `high`, `low`, `close`, and optional `volume`, case-insensitive. |
| Columns | Five (`timestamp,open,high,low,close`) or six (with `volume`); every row uses the same count. |
| Timestamp | Exactly `YYYY-MM-DD HH:MM:SS+00:00`; UTC only, whole-minute aligned. |
| Delimiter | A comma; quoted fields and ISO-8601 `Z` timestamps are not accepted. |
| Order | Strictly increasing; duplicates and out-of-order rows are rejected. |
| Volume | A sixth numeric column or empty; a zero-volume row is valid. |

A file that follows this shape becomes a dataset. A BOM, a quoted field, or an
ISO `Z` timestamp returns an error naming the expected header or timestamp
shape; the file is never silently repaired.

## Admission

- The source and its data version are explicit; never edit, trim, or rename a
  source in place. Fetch a new range instead. A new range may be sliced from an
  existing source with the same provider data when the network is unavailable;
  keep the new file and its data version explicit.
- A gap is recorded, not silently filled. `inspect timeframes` publishes
  `gaps` and `missing` buckets; a `partial_bucket` is only the trailing bucket.
- The Dukascopy historical archive is rebuilt with the retired Dukascopy archive
  tool (Git history) when the chart endpoint is incomplete. The archive can emit
  flat zero-volume candles for minutes without ticks; check its `flat_zero` and
  coverage output before admitting a file. The 2023 archive was rejected for
  this reason; see
  [`DATA-2026-11-09-SR8A-01`](../../docs/config/2026-11-09/data-change-SR8A-01.md).
- The current BTCUSD 2024 example is a slice of
  `BTCUSD_M1_2018-01-01_2024-12-31.csv`.
- `BTCUSDT_M1_2018-01-01_2025-12-31.csv` is the Binance spot series, imported
  with the retired Binance importer (Git history) from 96 checksum-verified
  monthly files. It is USDT-quoted, not USD; the 2023 basis against Dukascopy is
  recorded in
  [`DATA-2026-11-09-BINANCE-BTCUSDT-01`](../../docs/config/2026-11-09/data-change-BINANCE-BTCUSDT-01.md).
  It is admitted to `model_dev` and `model_validation` as the dense model-tier
  crypto series; BTCUSD remains the USD series in the later partitions. It is
  not spliced into BTCUSD.
- `COPPERCMDUSD` and `TSLAUSUSD` are admitted for price-only model research;
  COPPER volume is zero on most rows and TSLA volume is unit-unstable in 2020,
  so volume, participation, and flow events must not use them. See
  [`DATA-2026-11-08-MR7-01`](../../docs/config/2026-11-08/data-change-MR7-01.md).
