<script lang="ts">
  /**
   * One status word with a tone.
   *
   * The word comes from the gateway; the tone is presentation. An unknown word
   * renders neutral rather than guessing a meaning.
   */
  let { status, tone }: { status: string; tone?: "ok" | "warn" | "error" | "info" | "neutral" } =
    $props();

  const TONES: Readonly<Record<string, "ok" | "warn" | "error" | "info">> = {
    succeeded: "ok",
    success: "ok",
    done: "ok",
    ready: "ok",
    covered: "ok",
    frozen: "ok",
    validated: "ok",
    decided: "ok",
    survives: "ok",
    sent: "ok",
    failed: "error",
    failure: "error",
    error: "error",
    rejected: "error",
    invalidated: "error",
    cancelled: "error",
    erased: "error",
    no_pattern: "error",
    queued: "info",
    running: "info",
    pending: "info",
    submitted: "info",
    marking: "info",
    in_progress: "info",
    draft: "warn",
    reviewed: "warn",
    checked: "warn",
    underpowered: "warn",
    degraded: "warn",
    blocked: "warn",
    retired: "warn",
    archived: "warn",
  };

  const resolved = $derived(tone ?? TONES[status] ?? "neutral");

  const GLYPHS: Readonly<Record<string, string>> = {
    ok: "✓",
    error: "✗",
    warn: "●",
    info: "·",
    neutral: "·",
  };
</script>

<span class="badge {resolved}" title={status}>
  <span class="glyph" aria-hidden="true">{GLYPHS[resolved] ?? "·"}</span>
  <span class="label">{status}</span>
</span>
