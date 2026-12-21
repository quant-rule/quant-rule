/** The minimal SVG surface the exporter needs; a real SVGSVGElement matches. */
export interface SvgSurface {
  outerHTML: string;
  cloneNode(deep: boolean): SvgSurface;
  setAttribute(name: string, value: string): void;
  appendChild?(node: SvgSurface): void;
  textContent?: string | null;
}

/** One legend row the exported chart must carry beside the plot. */
export interface SvgLegendEntry {
  label: string;
  role: string;
}

/**
 * The resolved chart palette for a standalone export.
 *
 * Values come from the token sheet at export time so the file is readable
 * without the application stylesheet while components still declare roles,
 * never colour literals.
 */
export interface ChartTheme {
  surface: string;
  text: string;
  muted: string;
  faint: string;
  grid: string;
  axis: string;
  equity: string;
  drawdown: string;
  good: string;
  bad: string;
  entry: string;
  exit: string;
  level: string;
  event: string;
  signal: string;
  markFill: string;
  markBadFill: string;
  crosshairFill: string;
  band: string;
}

const THEME_TOKENS: ReadonlyArray<[keyof ChartTheme, string]> = [
  ["surface", "--chart-surface"],
  ["text", "--chart-text"],
  ["muted", "--chart-muted"],
  ["faint", "--chart-faint"],
  ["grid", "--chart-grid"],
  ["axis", "--chart-axis"],
  ["equity", "--chart-equity"],
  ["drawdown", "--chart-drawdown"],
  ["good", "--chart-good"],
  ["bad", "--chart-bad"],
  ["entry", "--chart-entry"],
  ["exit", "--chart-exit"],
  ["level", "--chart-level"],
  ["event", "--chart-event"],
  ["signal", "--chart-signal"],
  ["markFill", "--chart-mark-fill"],
  ["markBadFill", "--chart-mark-bad-fill"],
  ["crosshairFill", "--chart-crosshair-fill"],
  ["band", "--chart-band"],
];

/** Read the active chart palette from the document tokens. */
export function readChartTheme(): ChartTheme | null {
  if (typeof document === "undefined" || typeof getComputedStyle === "undefined") {
    return null;
  }
  const styles = getComputedStyle(document.documentElement);
  const theme = {} as ChartTheme;
  for (const [key, token] of THEME_TOKENS) {
    const value = styles.getPropertyValue(token).trim();
    if (value === "") return null;
    theme[key] = value;
  }
  return theme;
}

/** CSS rules that make the interactive SVG standalone on the dark canvas. */
export function chartThemeStyles(theme: ChartTheme): string {
  return [
    `.background{fill:${theme.surface}}`,
    `.grid{stroke:${theme.grid};stroke-width:1}`,
    `.separator{stroke:${theme.grid};stroke-width:1}`,
    `.axis{fill:${theme.muted};font-size:10px;font-family:monospace}`,
    `.axis-tick{stroke:${theme.axis};stroke-width:1}`,
    `.panel-title{fill:${theme.muted};font-size:10px;font-family:monospace}`,
    `.wicks{stroke:${theme.axis};stroke-width:1;fill:none}`,
    `.candle.up{fill:${theme.good}}`,
    `.candle.down{fill:${theme.bad}}`,
    `.ema{fill:none;stroke-width:1.4}`,
    `.ema.fast{stroke:${theme.level}}`,
    `.ema.mid{stroke:${theme.signal}}`,
    `.ema.slow{stroke:${theme.event}}`,
    `.volume.up{fill:${theme.markFill}}`,
    `.volume.down{fill:${theme.markBadFill}}`,
    `.panel{fill:${theme.crosshairFill};stroke:${theme.grid};stroke-width:1}`,
    `.panel-line{fill:none;stroke:${theme.signal};stroke-width:1.4}`,
    `.panel-zero{stroke:${theme.grid};stroke-width:1}`,
    `.level line{stroke:${theme.axis};stroke-width:1;stroke-dasharray:4 4}`,
    `.level.major line{stroke-width:1.4;stroke-dasharray:none}`,
    `.level.high line{stroke:${theme.signal}}`,
    `.level.low line{stroke:${theme.text}}`,
    `.event-marker{fill:${theme.muted}}`,
    `.event-marker.bullish{fill:${theme.signal}}`,
    `.event-marker.bearish{fill:${theme.bad}}`,
    `.event-marker.neutral{fill:${theme.muted}}`,
    `.mark.good{color:${theme.good}}`,
    `.mark.bad{color:${theme.bad}}`,
    `.mark.neutral{color:${theme.muted}}`,
    `.mark path{fill:currentColor}`,
    `.mark.exit path{fill:${theme.surface};stroke:currentColor;stroke-width:1.5}`,
    `.mark-caption{fill:${theme.text};font-size:8px;font-family:monospace}`,
    `.crosshair{stroke:${theme.muted};stroke-width:1;stroke-dasharray:2 3}`,
    `.bar-highlight{fill:${theme.band}}`,
  ].join("");
}

/**
 * The title and legend an export carries.
 *
 * The on-screen legend is an HTML sibling of the SVG; an exported file is read
 * away from that page, so the same title and legend are appended inside the
 * standalone document.
 */
export interface SvgExportMeta {
  title: string;
  legend: readonly SvgLegendEntry[];
  width: number;
  height: number;
}

const SVG_NS = "http://www.w3.org/2000/svg";
const DEFAULT_SURFACE = "Canvas";
const DEFAULT_TEXT = "CanvasText";

function xmlText(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;");
}

/** The footer fragment used when no DOM exists to append nodes. */
function footerFragment(
  meta: SvgExportMeta,
  footer: number,
  columns: number,
  surface: string,
  text: string,
): string {
  const parts = [
    `<g transform="translate(0 ${meta.height})">`,
    `<rect width="${meta.width}" height="${footer}" fill="${surface}"/>`,
    `<text x="16" y="18" font-family="monospace" font-size="12" fill="${text}">${xmlText(`${meta.title} · legend`)}</text>`,
  ];
  meta.legend.forEach((entry, index) => {
    const row = Math.floor(index / columns);
    const column = index % columns;
    const x = 16 + column * Math.floor(meta.width / columns);
    const y = 36 + row * 16;
    parts.push(
      `<text x="${x}" y="${y}" font-family="monospace" font-size="11" fill="${text}">${xmlText(`${entry.role} · ${entry.label}`)}</text>`,
    );
  });
  parts.push("</g>");
  return parts.join("");
}

function decorate(clone: SvgSurface, meta: SvgExportMeta, theme?: ChartTheme): void {
  const columns = 3;
  const rows = Math.max(1, Math.ceil(meta.legend.length / columns));
  const footer = 30 + rows * 16;
  const height = meta.height + footer;
  clone.setAttribute("viewBox", `0 0 ${meta.width} ${height}`);
  clone.setAttribute("height", String(height));
  const surface = theme?.surface ?? DEFAULT_SURFACE;
  const text = theme?.text ?? DEFAULT_TEXT;

  if (typeof document === "undefined" || typeof clone.appendChild !== "function") {
    clone.outerHTML = clone.outerHTML.replace(
      /<\/svg>\s*$/,
      `${footerFragment(meta, footer, columns, surface, text)}</svg>`,
    );
    return;
  }

  const group = document.createElementNS(SVG_NS, "g");
  group.setAttribute("transform", `translate(0 ${meta.height})`);

  const background = document.createElementNS(SVG_NS, "rect");
  background.setAttribute("width", String(meta.width));
  background.setAttribute("height", String(footer));
  background.setAttribute("fill", surface);
  group.appendChild(background);

  const title = document.createElementNS(SVG_NS, "text");
  title.setAttribute("x", "16");
  title.setAttribute("y", "18");
  title.setAttribute("font-family", "monospace");
  title.setAttribute("font-size", "12");
  title.setAttribute("fill", text);
  title.textContent = `${meta.title} · legend`;
  group.appendChild(title);

  meta.legend.forEach((entry, index) => {
    const row = Math.floor(index / columns);
    const column = index % columns;
    const item = document.createElementNS(SVG_NS, "text");
    item.setAttribute("x", String(16 + column * Math.floor(meta.width / columns)));
    item.setAttribute("y", String(36 + row * 16));
    item.setAttribute("font-family", "monospace");
    item.setAttribute("font-size", "11");
    item.setAttribute("fill", text);
    item.textContent = `${entry.role} · ${entry.label}`;
    group.appendChild(item);
  });
  clone.appendChild(group as unknown as SvgSurface);
}

/**
 * Serialize one rendered SVG with the namespace a standalone file needs.
 *
 * `XMLSerializer` is used in the browser; `outerHTML` is the fallback for a
 * host that does not expose it (the unit test environment). Metadata is
 * appended only when a DOM exists, and the original document is untouched.
 */
export function svgDocument(
  surface: SvgSurface,
  meta?: SvgExportMeta,
  theme?: ChartTheme,
): string {
  const clone = surface.cloneNode(true);
  clone.setAttribute("xmlns", SVG_NS);
  if (theme !== undefined) {
    clone.setAttribute("style", `background:${theme.surface}`);
  }
  if (meta !== undefined) {
    decorate(clone, meta, theme);
  }
  if (typeof XMLSerializer !== "undefined") {
    if (theme !== undefined && typeof document !== "undefined" && typeof clone.appendChild === "function") {
      const style = document.createElementNS(SVG_NS, "style");
      style.textContent = chartThemeStyles(theme);
      clone.appendChild(style as unknown as SvgSurface);
    }
    return new XMLSerializer().serializeToString(clone as unknown as SVGSVGElement);
  }
  let html = clone.outerHTML;
  if (theme !== undefined) {
    const style = `<style>${chartThemeStyles(theme)}</style>`;
    html = html.replace(/(<svg\b[^>]*>)/, `$1${style}`);
  }
  return html;
}

/** The stable filename for one chart window. */
export function svgFilename(simulationId: string, chart: number): string {
  return `quantrule-${simulationId}-window-${chart}.svg`;
}

/** Download a serialized chart without adding a runtime dependency. */
export function downloadSvg(
  surface: SvgSurface,
  filename: string,
  meta?: SvgExportMeta,
): void {
  const text = svgDocument(surface, meta, readChartTheme() ?? undefined);
  const blob = new Blob([text], { type: "image/svg+xml" });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  anchor.click();
  URL.revokeObjectURL(url);
}
