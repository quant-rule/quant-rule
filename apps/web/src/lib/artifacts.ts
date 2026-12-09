/**
 * Artifact download and its integrity check.
 *
 * The run record names each artifact's size and SHA-256. The browser reads the
 * bytes, hashes them, and refuses a body that does not match, so a truncated or
 * substituted download is never presented as the run's result. The hash is a
 * transport check, not a model measurement.
 */

import { fetchBytes } from "./api";
import type { ArtifactRef, Digest } from "./types";

/** Fetch one artifact's bytes without interpreting them. */
export async function artifactBytes(runId: Digest, name: string): Promise<ArrayBuffer> {
  const path = name
    .split("/")
    .map((segment) => encodeURIComponent(segment))
    .join("/");
  return fetchBytes(`/runs/${encodeURIComponent(runId)}/artifacts/${path}`);
}

/** The clear error for a page that cannot use the Web Crypto API. */
export class SecureContextRequiredError extends Error {
  constructor() {
    super(
      "Artifact verification requires HTTPS or localhost; this page is not a secure context",
    );
    this.name = "SecureContextRequiredError";
  }
}

/** The lowercase `sha256:<hex>` digest of one byte body. */
export async function sha256Hex(bytes: BufferSource): Promise<Digest> {
  return sha256HexWithSubtle(bytes, globalThis.crypto?.subtle);
}

/** The testable seam: hash with an explicit Web Crypto implementation. */
export async function sha256HexWithSubtle(
  bytes: BufferSource,
  subtle: SubtleCrypto | undefined,
): Promise<Digest> {
  if (!subtle) {
    throw new SecureContextRequiredError();
  }
  const digest = await subtle.digest("SHA-256", bytes);
  const hex = [...new Uint8Array(digest)]
    .map((byte) => byte.toString(16).padStart(2, "0"))
    .join("");
  return `sha256:${hex}`;
}

/** Fetch one artifact and verify it against the run record. */
export async function downloadArtifact(
  runId: Digest,
  artifact: ArtifactRef,
): Promise<ArrayBuffer> {
  const bytes = await artifactBytes(runId, artifact.name);
  const digest = await sha256Hex(bytes);
  if (digest !== artifact.sha256 || bytes.byteLength !== artifact.bytes) {
    throw new Error(
      `artifact ${artifact.name} does not match the run record; the download was refused`,
    );
  }
  return bytes;
}

/** The relative name a verified artifact is offered under.
 *
 * Browsers cannot create directories from a download, so the nested path is
 * encoded with `__` instead of `/`. The encoding keeps two same-basename
 * artifacts distinct without relying on a browser-specific sanitizer.
 */
export function downloadName(name: string): string {
  const segments = name
    .split("/")
    .filter((segment) => segment !== "" && segment !== "." && segment !== "..");
  return segments.join("__") || "artifact";
}

/** Offer verified bytes to the browser as a file download. */
export function saveArtifact(bytes: ArrayBuffer, name: string): void {
  const url = URL.createObjectURL(new Blob([bytes]));
  const anchor = document.createElement("a");
  anchor.href = url;
  // Preserve the artifact's relative path so two nested files with the same
  // basename are distinct downloads; `downloadName` also refuses traversal.
  anchor.download = downloadName(name);
  // The anchor must be in the document for a headless browser to follow it;
  // revoking the URL or removing the anchor in the same task can cancel the
  // download before it starts.
  document.body.appendChild(anchor);
  anchor.click();
  setTimeout(() => {
    anchor.remove();
    URL.revokeObjectURL(url);
  }, 0);
}
