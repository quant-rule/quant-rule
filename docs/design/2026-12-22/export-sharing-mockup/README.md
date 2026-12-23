# Export & Sharing UI Mockup — 2026-12-22

Static high-fidelity mockup of the redesigned PDF export and email-sharing experience from `ASSESS-2026-12-22-04` at snapshot `b39c5531acf511b3d4a9be843d40b444792e3fd6`.

All data is illustrative fixture data. It is not production evidence, a baseline, a delivery measurement, or a claim.

## Open

Open `index.html` locally, or serve this directory with any static file server. No network, backend, or dependency is required to view it.

Query parameters:

- `surface=run-report|research-comparison|simulation-review`
- `state=actions|pdf-receipt|email-preview|email-preview-body|email-accepted|email-already|pdf-error|email-error|unavailable|print`
- `theme=ink|paper`
- `capture=1` hides the mockup-only controls

The interactive controls are labelled **Mockup controls — not product UI** and are hidden in captures.

## Re-render

From the repository root, with the existing `apps/web/node_modules` Playwright installation available:

```bash
bun docs/design/2026-12-22/export-sharing-mockup/render.mjs
```

The script writes the PNGs and `renders/capture-manifest.json` and asserts:

- zero horizontal overflow at 1440, 390, and 320 px;
- no external requests or console errors;
- every action button has an accessible name and at least 44 px height;
- desktop preview dialog width is 760–840 px and mobile fits the viewport;
- the footer remains within the viewport while the body scrolls;
- all attachment candidates are shown with omission reasons and technical details;
- PDF and email receipt states preserve checksum/evidence separation, acceptance caveat, and already-accepted wording;
- the print preview contains no application chrome or action surface;
- core surfaces use zero radius, no shadow, and no gradient.

## Delivered renders

- `renders/desktop-1440-run-report-actions.png`
- `renders/desktop-1440-run-report-pdf-receipt.png`
- `renders/desktop-1440-run-report-pdf-error.png`
- `renders/desktop-1440-run-report-email-preview.png`
- `renders/desktop-1440-run-report-email-preview-body.png`
- `renders/desktop-1440-run-report-email-accepted.png`
- `renders/desktop-1440-run-report-email-already.png`
- `renders/desktop-1440-run-report-unavailable.png`
- `renders/desktop-1440-research-comparison-actions.png`
- `renders/desktop-1440-research-comparison-email-preview.png`
- `renders/desktop-1440-simulation-review-actions.png`
- `renders/desktop-1440-simulation-review-email-preview.png`
- `renders/desktop-1440-print-preview.png`
- `renders/desktop-1440-run-report-paper.png`
- `renders/mobile-390-run-report-actions.png`
- `renders/mobile-390-run-report-email-preview.png`
- `renders/mobile-390-run-report-email-accepted.png`
- `renders/mobile-320-run-report-actions.png`
- `renders/mobile-320-run-report-email-preview.png`

## Mapping to production

| Mockup element | Existing production source | Contract/CLI invariant |
|---|---|---|
| Download PDF + receipt | `DocumentExportAction.svelte`, `DocumentExportReceipt.svelte`, `documentExport.ts` | Same `run export` / `research export` / `simulation export` operations and `DocumentExport` receipt |
| Print | `printDocument.ts`, `printDocument` tests | Browser-native presentation-only; no shell Print command |
| Preview email dialog | `EmailPreviewDialog.svelte`, `EmailAttachmentTable.svelte`, `DocumentEmailAction.svelte` | Same `run email preview` / `research email preview` / `simulation email preview` read-only server operations |
| Email a copy actions and receipts | `DocumentEmailAction.svelte`, `ReportEmailReceipt.svelte` | Same send operations, verified-account recipient, attachment planner, idempotency, hourly limit, transport-acceptance wording |
| Attachment audit rows | `EmailAttachmentTable.svelte`, `emailLabels.ts` | Server-provided attachment candidates; no client-side planning |
| Document surfaces | `RunReport.svelte`, `ResearchComparison.svelte`, `SimulationRunDetail.svelte` | Run report, research comparison, simulation review remain consistent; simulation states `Research plane — never evidence` |

## Design tokens

`styles.css` mirrors the Ink and Paper token values in `apps/web/src/app.css` for snapshot `b39c5531`. No second palette, radius, shadow, gradient, font, or external asset is introduced. Zero border radius, no box shadows, no gradients, semantic status colours paired with text.

## Boundaries and limitations

- Mockup only: no product code, contract, API, dependency, or test changes.
- No live gateway, database, queue, object store, SMTP relay, or external network.
- Values are illustrative, not production measurements.
- Print preview is the target printed-document design; production print CSS is not changed in Phase 1.
- Portions of the proposed redesign remain subject to Phase 2 review and automated verification.
