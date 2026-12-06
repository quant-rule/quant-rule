<script lang="ts">
  /**
   * One published portfolio CSV as a typed table.
   *
   * The artifact's columns are mapped to a label and a presentation format from
   * the known bundle schemas. A column this client does not know keeps a
   * humanised label and its published value, so a new field is visible rather
   * than dropped. Every cell keeps the raw published value in `data-value`.
   */
  import {
    formatCurrency,
    formatDecimal,
    formatEpochSeconds,
    formatInteger,
    formatPercent,
  } from "./format";
  import { labelFor } from "./recordView";
  import type { PortfolioTable } from "./types";

  type TableKind = "orders" | "fills" | "rejections" | "trades" | "risk_events";
  type CellFormat =
    | "text"
    | "integer"
    | "decimal"
    | "currency"
    | "percent"
    | "time";

  interface ColumnSpec {
    readonly key: string;
    readonly label: string;
    readonly format: CellFormat;
  }

  const COLUMNS: Readonly<Record<TableKind, readonly ColumnSpec[]>> = {
    orders: [
      { key: "order_id", label: "Order", format: "integer" },
      { key: "submitted_bar", label: "Submitted bar", format: "integer" },
      { key: "submitted_time", label: "Submitted (UTC)", format: "time" },
      { key: "side", label: "Side", format: "text" },
      { key: "quantity", label: "Quantity", format: "decimal" },
      { key: "reason", label: "Reason", format: "text" },
      { key: "trigger_kind", label: "Trigger", format: "text" },
      { key: "trigger_price", label: "Trigger price", format: "currency" },
      { key: "state", label: "State", format: "text" },
      { key: "filled_bar", label: "Filled bar", format: "integer" },
      { key: "filled_time", label: "Filled (UTC)", format: "time" },
      { key: "fill_id", label: "Fill", format: "integer" },
      { key: "rejection_reason", label: "Rejection reason", format: "text" },
    ],
    fills: [
      { key: "fill_id", label: "Fill", format: "integer" },
      { key: "side", label: "Side", format: "text" },
      { key: "quantity", label: "Quantity", format: "decimal" },
      { key: "reference_price", label: "Reference price", format: "currency" },
      { key: "price", label: "Price", format: "currency" },
      { key: "slippage", label: "Slippage", format: "currency" },
      { key: "fee", label: "Fee", format: "currency" },
      { key: "bar", label: "Bar", format: "integer" },
      { key: "time", label: "Time (UTC)", format: "time" },
      { key: "reason", label: "Reason", format: "text" },
    ],
    rejections: [
      { key: "order_id", label: "Order", format: "integer" },
      { key: "bar", label: "Bar", format: "integer" },
      { key: "time", label: "Time (UTC)", format: "time" },
      { key: "reason", label: "Reason", format: "text" },
    ],
    trades: [
      { key: "trade_id", label: "Trade", format: "integer" },
      { key: "side", label: "Side", format: "text" },
      { key: "quantity", label: "Quantity", format: "decimal" },
      { key: "entry_bar", label: "Entry bar", format: "integer" },
      { key: "entry_time", label: "Entry (UTC)", format: "time" },
      { key: "entry_price", label: "Entry price", format: "currency" },
      { key: "exit_bar", label: "Exit bar", format: "integer" },
      { key: "exit_time", label: "Exit (UTC)", format: "time" },
      { key: "exit_price", label: "Exit price", format: "currency" },
      { key: "gross_pnl", label: "Gross P&L", format: "currency" },
      { key: "execution_fees", label: "Execution fees", format: "currency" },
      { key: "commission", label: "Commission", format: "currency" },
      { key: "funding", label: "Funding", format: "currency" },
      { key: "net_pnl", label: "Net P&L", format: "currency" },
      { key: "return_fraction", label: "Return", format: "percent" },
      { key: "hold_bars", label: "Hold bars", format: "integer" },
      { key: "exit_reason", label: "Exit reason", format: "text" },
    ],
    risk_events: [
      { key: "bar", label: "Bar", format: "integer" },
      { key: "time", label: "Time (UTC)", format: "time" },
      { key: "drawdown", label: "Drawdown", format: "percent" },
      { key: "equity", label: "Equity", format: "currency" },
      { key: "peak_equity", label: "Peak equity", format: "currency" },
      { key: "limit", label: "Limit", format: "percent" },
    ],
  };

  let {
    table,
    kind,
    testId,
    empty,
  }: {
    table: PortfolioTable;
    kind: TableKind;
    testId: string;
    empty: string;
  } = $props();

  const specs = $derived(
    table.columns.map((column) => {
      const known = COLUMNS[kind].find((item) => item.key === column);
      return known ?? { key: column, label: labelFor(column), format: "text" as const };
    }),
  );

  function numeric(format: CellFormat): boolean {
    return format !== "text";
  }

  function display(value: string, format: CellFormat): string {
    if (value === "") return "—";
    switch (format) {
      case "integer":
        return formatInteger(value);
      case "decimal":
        return formatDecimal(value);
      case "currency":
        return formatCurrency(value);
      case "percent":
        return formatPercent(value);
      case "time":
        return formatEpochSeconds(value);
      default:
        return value.replace(/_/g, " ");
    }
  }
</script>

<div class="table-scroll">
  <table data-testid={testId}>
    <thead>
      <tr>
        {#each specs as spec (spec.key)}
          <th scope="col" class:num={numeric(spec.format)}>{spec.label}</th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#if table.rows.length === 0}
        <tr>
          <td colspan={specs.length} class="empty-cell">
            <p class="muted small">{empty}</p>
          </td>
        </tr>
      {:else}
        {#each table.rows as row, rowIndex (rowIndex)}
          <tr>
            {#each specs as spec, cellIndex (spec.key)}
              <td
                data-field={`${kind}.${rowIndex}.${spec.key}`}
                data-value={JSON.stringify(row[cellIndex] ?? "")}
                class:num={numeric(spec.format)}
              >
                {display(row[cellIndex] ?? "", spec.format)}
              </td>
            {/each}
          </tr>
        {/each}
      {/if}
    </tbody>
  </table>
</div>

<style>
  .empty-cell {
    padding: var(--space-4);
  }
</style>
