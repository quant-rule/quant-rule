/**
 * Shared browser rules for config-bundle uploads.
 *
 * The default name matches the shell rule: the selected directory basename,
 * with `files[0].name` only as the flat-file fallback.
 */

/** The minimal file shape the default-name rule reads. */
export interface ConfigUploadFile {
  name: string;
  webkitRelativePath?: string;
}

/** Resolve the catalog name sent with a config-bundle upload. */
export function configUploadName(entered: string, files: readonly ConfigUploadFile[]): string {
  const trimmed = entered.trim();
  if (trimmed !== "") return trimmed;
  const first = files[0];
  const relative = first?.webkitRelativePath ?? "";
  const directory = relative.includes("/") ? relative.split("/")[0] : "";
  return directory || first?.name || "config";
}
