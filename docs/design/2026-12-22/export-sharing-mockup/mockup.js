/**
 * Static QuantRule export/sharing mockup state renderer.
 * Illustrative fixture data only. No network, storage, or backend calls.
 */
const params = new URLSearchParams(location.search);
const capture = params.get("capture") === "1";
const surface = params.get("surface") ?? "run-report";
const state = params.get("state") ?? "actions";
const theme = params.get("theme") ?? "ink";

document.body.classList.toggle("capture", capture);
document.documentElement.dataset.theme = theme;
document.getElementById("control-surface").value = surface;
document.getElementById("control-state").value = state;
document.getElementById("control-theme").value = theme;

for (const [id, key] of [
  ["control-surface", "surface"],
  ["control-state", "state"],
  ["control-theme", "theme"],
]) {
  document.getElementById(id).addEventListener("change", (event) => {
    const next = new URLSearchParams(location.search);
    next.set(key, event.target.value);
    location.search = next.toString();
  });
}

const EMAIL = "verified-account@example.com";
const DIGEST = "sha256:" + "a".repeat(64);
const DATA = "sha256:" + "c".repeat(64);
const CONFIG = "sha256:" + "d".repeat(64);
const PDF_SHA = "sha256:56c49e07108dfae845f91aed7498be4678323946c409b0c5faae189d7cc02b71";

const ATTACHMENTS = {
  run: [
    { name: "run-report.pdf", kind: "Run report PDF (required)", bytes: "48.7 KB", included: true, reason: null, type: "application/pdf", sha: PDF_SHA },
    { name: "config/run.json", kind: "Configuration", bytes: "2.8 KB", included: false, reason: "Message size limit (message_cap)", type: "application/json", sha: CONFIG },
    { name: "artifacts/metrics.json", kind: "Run artifact", bytes: "1.2 KB", included: true, reason: null, type: "application/json", sha: DATA },
    { name: "delivery-manifest.json", kind: "Delivery manifest", bytes: "684 bytes", included: true, reason: null, type: "application/json", sha: DIGEST },
  ],
  research: [
    { name: "research-comparison.pdf", kind: "Research comparison PDF (required)", bytes: "38.2 KB", included: true, reason: null, type: "application/pdf", sha: PDF_SHA },
  ],
  simulation: [
    { name: "simulation-review.pdf", kind: "Simulation review PDF (required)", bytes: "41.9 KB", included: true, reason: null, type: "application/pdf", sha: PDF_SHA },
  ],
};

const DOCS = {
  "run-report": {
    label: "Run report",
    breadcrumb: "QUANTRULE / RESULTS / BACKTEST / RUN REPORT",
    title: "Portfolio report",
    status: "published metrics",
    note: "Published results, costs and assumptions lead; provenance follows the heatmap.",
    emailLabel: "Email report to me",
    subject: "Run report — succeeded",
    showFormats: true,
    attachmentKey: "run",
    boundary: null,
    messageBytes: "148.8 KB",
  },
  "research-comparison": {
    label: "Research comparison",
    breadcrumb: "QUANTRULE / RESEARCH / COMPARISON",
    title: "Comparison",
    status: "candidate vs baseline",
    note: "Published comparison rows and criteria; no value is recomputed.",
    emailLabel: "Email comparison to me",
    subject: "Research comparison — MODEL-2026-11-17-01",
    showFormats: false,
    attachmentKey: "research",
    boundary: null,
    messageBytes: "40.2 KB",
  },
  "simulation-review": {
    label: "Simulation review",
    breadcrumb: "QUANTRULE / RESULTS / SIMULATION / REVIEW",
    title: "Simulation review",
    status: "never evidence",
    note: "Research plane — never evidence. A simulation has no run id and no canonical digest.",
    emailLabel: "Email review to me",
    subject: "Simulation review — sim_682",
    showFormats: false,
    attachmentKey: "simulation",
    boundary: "Research plane — never evidence. A simulation has no run id and no canonical digest.",
    messageBytes: "44.1 KB",
  },
};

const doc = DOCS[surface] ?? DOCS["run-report"];

function esc(value) {
  return String(value).replaceAll("&", "&amp;").replaceAll("<", "&lt;").replaceAll(">", "&gt;").replaceAll('"', "&quot;");
}

function attachmentRows(attachments) {
  const included = attachments.filter((item) => item.included).length;
  const omitted = attachments.length - included;
  return `
    <div class="attachments" data-testid="email-preview-attachments">
      <div class="attachments-head">
        <h5>Attachment audit</h5>
        <span class="mono small" data-testid="email-preview-attachment-counts">${included} included · ${omitted} omitted · ${attachments.length} considered</span>
      </div>
      <ul class="attachment-rows" data-testid="email-preview-attachment-table">
        ${attachments.map((item) => `
          <li class="attachment-row" data-testid="attachment-row">
            <div class="attachment-primary">
              <div class="attachment-main">
                <span class="mono attachment-name">${esc(item.name)}</span>
                <span class="muted small">${esc(item.kind)}</span>
              </div>
              <span class="mono attachment-size">${esc(item.bytes)}</span>
              <span class="badge ${item.included ? "ok" : "warn"}">${item.included ? "Included" : "Omitted"}</span>
            </div>
            ${item.included ? "" : `<p class="omission small">Reason: ${esc(item.reason)}</p>`}
            <details class="attachment-details">
              <summary>Technical details</summary>
              <dl>
                <dt>Content type</dt><dd class="mono">${esc(item.type)}</dd>
                <dt>SHA-256</dt><dd class="mono xs">${esc(item.sha)}</dd>
              </dl>
            </details>
          </li>
        `).join("")}
      </ul>
    </div>
  `;
}

function actionSurface(disabledEmail = false) {
  return `
    <section class="document-output no-print" data-testid="document-output">
      <div class="document-output-head">
        <div>
          <h4>Document output</h4>
          <p class="muted small">Server-generated documents are integrity verified before save. Email copies go only to the verified account.</p>
        </div>
        <span class="badge ok">Verified workflow</span>
      </div>
      <div class="document-output-grid">
        <div class="action-group">
          <span class="action-group-label">Export</span>
          <div class="export-dominant">
            <button type="button" class="primary">Download PDF</button>
            <span class="xs export-support">Server-generated, integrity verified</span>
          </div>
          <div class="secondary-actions">
            <button type="button" class="secondary">Print</button>
            ${doc.showFormats ? '<button type="button" class="secondary">Markdown</button><button type="button" class="secondary">CSV</button>' : ""}
          </div>
          <p class="panel-note">Download PDF verifies the server-generated document before saving. Print opens your browser print dialog and is not the verified PDF.</p>
        </div>
        <div class="action-group">
          <span class="action-group-label">Email a copy</span>
          <div class="email-copy">
            <div class="recipient">
              <span class="xs muted">Recipient</span>
              <span class="mono small email">${EMAIL}</span>
              <span class="xs muted">Verified account email · no arbitrary recipients</span>
            </div>
            <div class="email-actions">
              <button type="button" class="secondary" ${disabledEmail ? "disabled" : ""}>Preview email</button>
              <button type="button" class="primary" ${disabledEmail ? "disabled" : ""}>${esc(doc.emailLabel)}</button>
            </div>
            ${disabledEmail ? '<p class="panel-note">The run has no published report.</p>' : ""}
          </div>
        </div>
      </div>
    </section>
  `;
}

function pdfReceipt() {
  return `
    <section class="receipt" data-testid="document-export-receipt" aria-live="polite" aria-label="PDF export receipt">
      <header class="receipt-head">
        <span aria-hidden="true" style="color:var(--ok);font-weight:700">✓</span>
        <h4>PDF export completed</h4>
        <span class="badge ok">Verified</span>
      </header>
      <dl class="receipt-grid">
        <div><dt>Document</dt><dd class="mono">${surface === "run-report" ? "run-report.pdf" : surface === "research-comparison" ? "research-comparison.pdf" : "simulation-review.pdf"}</dd></div>
        <div><dt>Size</dt><dd class="mono">${surface === "run-report" ? "31,565" : surface === "research-comparison" ? "24,988" : "33,048"} bytes</dd></div>
        <div class="wide"><dt>Integrity</dt><dd>SHA-256 verified against the server header</dd></div>
      </dl>
      <details>
        <summary>Technical details</summary>
        <div class="tech-details">
          <dl class="receipt-grid">
            <div><dt>Media type</dt><dd class="mono">application/pdf</dd></div>
            <div><dt>Document schema</dt><dd class="mono">${surface === "run-report" ? "quantrule.run-report-document/v1" : surface === "research-comparison" ? "quantrule.research-comparison-document/v1" : "quantrule.simulation-review-document/v1"}</dd></div>
            <div><dt>Renderer</dt><dd class="mono">quantrule.pdf-renderer/v1</dd></div>
            <div><dt>Format</dt><dd>PDF / A4 <span class="muted xs">renderer contract</span></dd></div>
            <div class="wide"><dt>Document checksum (PDF bytes)</dt><dd class="hash-row"><span class="mono hash">${PDF_SHA}</span><button type="button" class="secondary">Copy</button></dd></div>
          </dl>
        </div>
      </details>
      <div class="evidence">
        <h5>Published evidence — unchanged</h5>
        ${doc.boundary ? `<p class="notice xs">${esc(doc.boundary)}</p>` : `<div class="evidence-row"><span class="xs">Canonical run digest — published evidence, unchanged</span><span class="mono hash">${DIGEST}</span></div>`}
        <p class="muted xs">The document checksum verifies this exported PDF only. It does not validate, replace, or reproduce the published evidence digest.</p>
      </div>
      <footer class="muted xs">Saved by your browser. The canonical record remains the evidence.</footer>
    </section>
  `;
}

function emailReceipt(already = false) {
  if (already) {
    return `
      <section class="email-receipt already" data-testid="report-email-receipt" data-state="already-accepted">
        <header class="receipt-head">
          <span aria-hidden="true">•</span>
          <h4>Already accepted — no new email sent</h4>
          <span class="badge">No new send</span>
        </header>
        <dl class="meta-grid">
          <div><dt>Recipient</dt><dd>Already accepted; no new message sent to ${EMAIL}</dd></div>
          <div><dt>Reason</dt><dd class="mono">already_sent</dd></div>
        </dl>
        <p class="small">No new message was dispatched. The earlier accepted message is unchanged. This response does not include its attachment list.</p>
      </section>
    `;
  }
  return `
    <section class="email-receipt" data-testid="report-email-receipt" aria-live="polite">
      <header class="receipt-head">
        <span aria-hidden="true" style="color:var(--ok);font-weight:700">✓</span>
        <h4>Accepted by the mail transport</h4>
        <span class="badge ok">Accepted</span>
      </header>
      <dl class="meta-grid">
        <div><dt>Recipient</dt><dd>Accepted by the mail transport for ${EMAIL}</dd></div>
        <div><dt>Email ID</dt><dd class="mono">email-${surface === "run-report" ? "1" : surface === "research-comparison" ? "research-1" : "sim-1"}</dd></div>
        <div><dt>Accepted at</dt><dd class="mono">2026-12-22T09:05:00Z</dd></div>
        <div><dt>Message size</dt><dd class="mono">${surface === "run-report" ? "152,340" : surface === "research-comparison" ? "41,200" : "45,200"} bytes encoded</dd></div>
      </dl>
      ${attachmentRows(ATTACHMENTS[doc.attachmentKey])}
      <footer class="muted xs">Transport acceptance does not guarantee delivery or that the email was read. The canonical record remains the evidence.</footer>
    </section>
  `;
  }

function previewDialog() {
  const attachments = ATTACHMENTS[doc.attachmentKey];
  const bodyOpen = state === "email-preview-body" ? "open" : "";
  return `
    <div class="preview-dialog">
      <div class="dialog-card" role="dialog" aria-modal="true" aria-labelledby="email-preview-title" data-testid="email-preview-dialog">
        <header class="dialog-head">
          <h3 id="email-preview-title">Email preview</h3>
          <span class="badge warn" data-testid="email-preview-status">Not sent</span>
          <button type="button" class="close" aria-label="Close dialog">Close</button>
        </header>
        <div class="dialog-body">
          <div class="row">
            <span class="xs muted">DOCUMENT</span>
            <span class="small">${esc(doc.label)}</span>
          </div>
          <dl class="meta-grid">
            <div><dt>Recipient</dt><dd data-testid="email-preview-recipient">${EMAIL}</dd></div>
            <div><dt>Subject</dt><dd class="preview-subject" data-testid="email-preview-subject">${esc(doc.subject)}</dd></div>
          </dl>
          ${attachmentRows(attachments)}
          <div class="message-size" data-testid="email-preview-size">
            <span class="small muted">Message size</span>
            <strong class="mono">${esc(doc.messageBytes)}</strong>
            <span class="small muted">of 10 MiB maximum</span>
          </div>
          <details data-testid="email-preview-body" ${bodyOpen}>
            <summary>Message body</summary>
            <div class="preview-body"><pre>QuantRule ${esc(doc.label.toLowerCase())} copy.

This is illustrative fixture text. The canonical record remains the evidence; this email is a convenience copy.
Open the record in QuantRule to inspect the published values.</pre></div>
          </details>
          <p class="muted xs">Preview only. No send claim, email history entry, or message dispatch has occurred. Sending re-plans on the server using the same ownership, verified-email, mail-configuration, and attachment rules.</p>
        </div>
        <footer class="dialog-footer">
          <button type="button" class="secondary">Cancel</button>
          <button type="button" class="primary" data-testid="email-preview-send">Send email</button>
        </footer>
      </div>
    </div>
  `;
}

function pdfError() {
  return `
    <div class="notice error" role="alert" data-testid="document-export-error">
      <strong>PDF not saved.</strong> document.checksum_mismatch: the server document checksum does not match the received bytes.
      <div class="row" style="margin-top:var(--space-2)"><button type="button" class="secondary">Try again</button></div>
    </div>
  `;
}

function emailError() {
  return `
    <div class="notice error" role="alert" data-testid="report-email-error">
      <strong>Email not accepted.</strong> report.rate_limited: the account reached the document-email hourly limit.
      <div class="row" style="margin-top:var(--space-2)"><button type="button" class="secondary">Try preview again</button></div>
    </div>
  `;
}

function printSheet() {
  return `
    <div class="print-sheet" data-testid="print-sheet">
      <div class="print-head">
        <h1>QuantRule run report</h1>
        <p class="mono">Run sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb</p>
        <p class="mono">Canonical digest ${DIGEST}</p>
        <p class="mono">Image digest sha256:eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee</p>
        <p>Printed from the published report. No value is recomputed.</p>
        <p>Canonical record remains the evidence; this printout is a presentation copy.</p>
      </div>
      <section>
        <h2>Portfolio metrics</h2>
        <table><thead><tr><th>Metric</th><th>Value</th></tr></thead><tbody>
          <tr><td>Initial cash</td><td>10,000.00</td></tr>
          <tr><td>Final equity</td><td>10,840.00</td></tr>
          <tr><td>Total return</td><td>8.40%</td></tr>
          <tr><td>Maximum drawdown</td><td>6.20%</td></tr>
          <tr><td>Closed trades</td><td>142</td></tr>
        </tbody></table>
      </section>
      <section>
        <h2>Cost assumptions</h2>
        <table><thead><tr><th>Cost</th><th>Amount (currency)</th></tr></thead><tbody>
          <tr><td>Execution fees</td><td>42.00</td></tr>
          <tr><td>Commission</td><td>50.00</td></tr>
          <tr><td>Funding paid</td><td>18.00</td></tr>
        </tbody></table>
      </section>
      <p class="print-foot">QuantRule — presentation copy, not evidence.</p>
    </div>
  `;
}

let html = "";
if (state === "print") {
  html = printSheet();
} else {
  html += `
    <header class="page-head">
      <div class="breadcrumb">${esc(doc.breadcrumb)}</div>
      <div class="page-title-row">
        <h1>${esc(doc.title)}</h1>
        <span class="badge">${esc(doc.status)}</span>
      </div>
      <p class="muted small">${esc(doc.note)}</p>
    </header>
    <main class="stack">
      ${actionSurface(state === "unavailable")}
      ${state === "pdf-receipt" ? pdfReceipt() : ""}
      ${state === "pdf-error" ? pdfError() : ""}
      ${state === "email-accepted" ? emailReceipt(false) : ""}
      ${state === "email-already" ? emailReceipt(true) : ""}
      ${state === "email-error" ? emailError() : ""}
      ${state === "unavailable" ? '<div class="unavailable-note">This run publishes no portfolio metrics. Markdown, CSV, and email are disabled; Download PDF remains available to present the unavailable note.</div>' : ""}
      ${state === "email-preview" || state === "email-preview-body" ? previewDialog() : ""}
    </main>
  `;
}

document.getElementById("app").innerHTML = html;
