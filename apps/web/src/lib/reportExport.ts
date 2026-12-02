/**
 * Report export documents.
 *
 * The export is a presentation of the published `RunReport`; it never
 * recomputes a metric. Markdown uses the generated number formats for
 * readability; CSV keeps the raw numbers so a spreadsheet can consume them.
 */

import { VIEWS } from "./generated/contract";
import { formatNumber } from "./recordView";
import type { RunReport } from "./types";

const METRICS = [
  "initial_cash",
  "final_equity",
  "total_return",
  "realized_pnl",
  "unrealized_pnl",
  "gross_pnl",
  "net_pnl",
  "execution_fees",
  "commission",
  "funding_paid",
  "funding_received",
  "max_drawdown",
  "max_drawdown_duration_bars",
  "trades",
  "wins",
  "losses",
  "win_rate",
  "profit_factor",
  "average_trade",
  "average_hold_bars",
  "exposure",
  "halted",
] as const;

/** A metric's display text from the generated format, or the raw value. */
function display(key: string, value: unknown): string {
  const field = VIEWS.RunMetrics.fields.find((item) => item.name === key);
  return formatNumber(field?.format ?? null, value) ?? (value === null || value === undefined ? "—" : String(value));
}

/** One Markdown report document. */
export function reportMarkdown(report: RunReport): string {
  const lines = [
    "# Run report",
    "",
    `- Run: ${report.run_id}`,
    `- Status: ${report.status}`,
    `- Data version: ${report.data_version}`,
    `- Config hash: ${report.config_hash ?? "unavailable"}`,
    `- Model artifact: ${report.model_artifact_id ?? "none"}`,
    `- Canonical digest: ${report.digest ?? "none"}`,
    `- Available: ${report.available}`,
    `- Note: ${report.note ?? "none"}`,
  ];
  if (!report.available || report.metrics === null) {
    return `${lines.join("\n")}\n`;
  }
  lines.push("", "| Metric | Value |", "|---|---:|");
  for (const key of METRICS) {
    lines.push(`| ${key} | ${display(key, report.metrics[key])} |`);
  }
  lines.push("", "| Month | Return |", "|---|---:|");
  const monthly = VIEWS.MonthlyReturn.fields.find((item) => item.name === "return_fraction");
  for (const month of report.metrics.monthly_returns) {
    const value = formatNumber(monthly?.format ?? null, month.return_fraction) ?? "—";
    lines.push(`| ${month.year}-${String(month.month).padStart(2, "0")} | ${value} |`);
  }
  return `${lines.join("\n")}\n`;
}

/** One CSV report document with raw published values. */
export function reportCsv(report: RunReport): string {
  const rows: string[] = ["field,value"];
  rows.push(`run_id,${report.run_id}`);
  rows.push(`status,${report.status}`);
  rows.push(`data_version,${report.data_version}`);
  rows.push(`config_hash,${report.config_hash ?? "unavailable"}`);
  rows.push(`model_artifact_id,${report.model_artifact_id ?? "none"}`);
  rows.push(`digest,${report.digest ?? "none"}`);
  rows.push(`available,${report.available}`);
  rows.push(`note,${report.note ?? "none"}`);
  if (report.available && report.metrics !== null) {
    for (const key of METRICS) {
      rows.push(`metric.${key},${report.metrics[key] ?? "none"}`);
    }
    for (const month of report.metrics.monthly_returns) {
      rows.push(`monthly.${month.year}-${String(month.month).padStart(2, "0")},${month.return_fraction ?? "none"}`);
    }
  }
  return `${rows.join("\n")}\n`;
}

/** Download one report document. */
export function downloadReport(report: RunReport, format: "markdown" | "csv"): void {
  const text = format === "csv" ? reportCsv(report) : reportMarkdown(report);
  const blob = new Blob([text], {
    type: format === "csv" ? "text/csv;charset=utf-8" : "text/markdown;charset=utf-8",
  });
  const url = URL.createObjectURL(blob);
  const link = document.createElement("a");
  link.href = url;
  link.download = `run-${report.run_id.slice(-12)}-report.${format === "csv" ? "csv" : "md"}`;
  link.click();
  URL.revokeObjectURL(url);
}
