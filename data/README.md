# Local data workspace

Everything under `data/` is local. Git tracks only this file, the README in each
subdirectory, and `partitions.json`; candles, charts, reports, databases, and run
artifacts never leave the machine.

## Current workspace

| Path | Holds |
|---|---|
| [`sources/`](sources/README.md) | Provider candles, the only input data |
| [`partitions.json`](partitions.json) | The partition windows, instruments, and aliases |
| `README.md` | This guide |

## Local data root

The persistent local data root is outside the repository and every worktree:

```text
$QUANTRULE_DATA_ROOT        (default: $HOME/quant-rule-data)
  backups/                  backup archives when QR_BACKUP_DIR is unset
  worktree-archive/         archives written before a worktree is removed
  sources/                  local source copies, when needed
```

`tools/backup.sh` writes to `QR_BACKUP_DIR`, then
`$QUANTRULE_DATA_ROOT/backups`, then `$HOME/quant-rule-data/backups`. Simulation
runs are records in the simulation service, not local directories. A task
worktree must not keep the only copy of persistent local data; the Rust cleanup
guard [`qr-governance worktree`](../tools/README.md) checks and archives `data/`
before `git worktree remove`.

## Historical local directories

The following directories are retained locally for the reproducibility of
historical records. They are not current tool defaults, and no current command
writes to them:

- `charts/` — retired chart artifacts.
- `db/` — retired SQLite stores.
- `improvement/` — historical v1/v2 improvement-run snapshot; current v3 runs live in the evidence service.
- `labs/` — retired lab bundles and historical local data; do not create new labs. Current evidence is `run submit`, `run status`, `run fetch`, and a run workspace under `$QUANTRULE_DATA_ROOT`.
- `notes/` — human-authored notes.
- `reports/` — retired report bundles.
- `research/` — retired research exports and programme artifacts.
- `scratch/` — disposable intermediate output.
- `simulation/` — historical Python-harness simulation records; current runs live in the simulation service.
- `macd-pilot/`, `model-gate/`, `model-v4/`, `path-pilot/`,
  `prediction-pilot/`, `session-spike/`, `structure-pilot/` — historical
  programme artifacts.

Their content is evidence, not a current surface. A cleanup is a separate,
explicitly authorized change.

## Archived local evidence

On 2026-11-09, large historical directories were moved to
`/home/zantgo/quant-rule-archive/2026-11-09/` and left in place as symlinks. The
original paths still resolve; the repository listing and `du` no longer carry
the full payload. The cleanup record is
[`docs/reports/2026-11-09/local-data-cleanup.md`](../docs/reports/2026-11-09/local-data-cleanup.md).

| Path | Archive |
|---|---|
| `model-v4/` | `data/model-v4/` |
| `model-gate/` | `data/model-gate/` |
| `session-spike/` | `data/session-spike/` |
| `prediction-pilot/` | `data/prediction-pilot/` |
| `macd-pilot/` | `data/macd-pilot/` |
| `path-pilot/` | `data/path-pilot/` |
| `structure-pilot/` | `data/structure-pilot/` |
| `improvement/2026-11-08/STRATEGY-2026-11-08-01/` | the same relative path |
| `improvement/2026-11-08/STRATEGY-2026-11-08-02/` | the same relative path |
| `improvement/2026-11-08/SR3-FEATURES/` | the same relative path |
| `improvement/2026-11-09/SR4-STACK-FADE/` | the same relative path |
| `improvement/2026-11-09/SR6-VWAP/` | the same relative path |

## Rules

1. No file sits at the root except this README and `partitions.json`; the
   directories above are allowed.
2. A source is `<SYMBOL>_<TF>_<start>_<end>.csv`.
3. A source candle file is immutable. Everything regenerable is disposable;
   `scratch/` may be emptied at any time.
4. `dataset upload` writes the source through the data service. The v3
   `research` commands own the current research records; `data/improvement/`
   is historical.
5. Keep a run only while it is cited or still reproducible. Delete it otherwise.
6. A run may cite only a partition and instrument declared in `partitions.json`.
7. A data defect is fixed through the Audit Workflow and gets a new data version;
   see [`docs/workflows/data-lifecycle.md`](../docs/workflows/data-lifecycle.md).
8. Persistent local data lives in the external data root. A task worktree's
   `data/` is a working copy; `qr-governance worktree check` and
   `qr-governance worktree archive` classify and archive it before the worktree
   is removed.
