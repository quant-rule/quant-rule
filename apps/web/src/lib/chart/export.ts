/** The minimal SVG surface the exporter needs; a real SVGSVGElement matches. */
export interface SvgSurface {
  outerHTML: string;
  cloneNode(deep: boolean): SvgSurface;
  setAttribute(name: string, value: string): void;
  appendChild?(node: SvgSurface): void;
}

/** One legend row the exported chart must carry beside the plot. */
export interface SvgLegendEntry {
  label: string;
  role: string;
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

function xmlText(value: string): string {
  return value
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;");
}

/** The footer fragment used when no DOM exists to append nodes. */
function footerFragment(meta: SvgExportMeta, footer: number, columns: number): string {
  const parts = [
    `<g transform="translate(0 ${meta.height})">`,
    `<rect width="${meta.width}" height="${footer}" fill="Canvas"/>`,
    `<text x="16" y="18" font-family="monospace" font-size="12" fill="CanvasText">${xmlText(`${meta.title} · legend`)}</text>`,
  ];
  meta.legend.forEach((entry, index) => {
    const row = Math.floor(index / columns);
    const column = index % columns;
    const x = 16 + column * Math.floor(meta.width / columns);
    const y = 36 + row * 16;
    parts.push(
      `<text x="${x}" y="${y}" font-family="monospace" font-size="11" fill="CanvasText">${xmlText(`${entry.role} · ${entry.label}`)}</text>`,
    );
  });
  parts.push("</g>");
  return parts.join("");
}

function decorate(clone: SvgSurface, meta: SvgExportMeta): void {
  const columns = 3;
  const rows = Math.max(1, Math.ceil(meta.legend.length / columns));
  const footer = 30 + rows * 16;
  const height = meta.height + footer;
  clone.setAttribute("viewBox", `0 0 ${meta.width} ${height}`);
  clone.setAttribute("height", String(height));

  if (typeof document === "undefined" || typeof clone.appendChild !== "function") {
    // A host without a DOM (the unit test environment) still gets a
    // self-contained document by appending the same footer as markup.
    clone.outerHTML = clone.outerHTML.replace(
      /<\/svg>\s*$/,
      `${footerFragment(meta, footer, columns)}</svg>`,
    );
    return;
  }

  const group = document.createElementNS(SVG_NS, "g");
  group.setAttribute("transform", `translate(0 ${meta.height})`);

  const background = document.createElementNS(SVG_NS, "rect");
  background.setAttribute("width", String(meta.width));
  background.setAttribute("height", String(footer));
  background.setAttribute("fill", "Canvas");
  group.appendChild(background);

  const title = document.createElementNS(SVG_NS, "text");
  title.setAttribute("x", "16");
  title.setAttribute("y", "18");
  title.setAttribute("font-family", "monospace");
  title.setAttribute("font-size", "12");
  title.setAttribute("fill", "CanvasText");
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
    item.setAttribute("fill", "CanvasText");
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
export function svgDocument(surface: SvgSurface, meta?: SvgExportMeta): string {
  const clone = surface.cloneNode(true);
  clone.setAttribute("xmlns", SVG_NS);
  if (meta !== undefined) {
    decorate(clone, meta);
  }
  if (typeof XMLSerializer !== "undefined") {
    return new XMLSerializer().serializeToString(clone as unknown as SVGSVGElement);
  }
  return clone.outerHTML;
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
  const text = svgDocument(surface, meta);
  const blob = new Blob([text], { type: "image/svg+xml" });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  anchor.click();
  URL.revokeObjectURL(url);
}
