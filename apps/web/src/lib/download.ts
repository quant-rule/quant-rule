/**
 * Browser file downloads.
 *
 * One helper keeps the anchor attached until the browser has started the
 * transfer and revokes the object URL in a later task. Detached anchors and
 * synchronous revocation can cancel downloads in headless and Firefox
 * contexts, so callers do not hand-roll the pattern.
 */

/** Offer an object URL to the browser as a file download. */
export function saveUrl(url: string, filename: string): void {
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = filename;
  document.body.appendChild(anchor);
  anchor.click();
  setTimeout(() => {
    anchor.remove();
  }, 0);
}

/** Offer bytes to the browser as a file download. */
export function saveDownload(blob: Blob, filename: string): void {
  const url = URL.createObjectURL(blob);
  saveUrl(url, filename);
  setTimeout(() => {
    URL.revokeObjectURL(url);
  }, 0);
}
