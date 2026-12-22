<script lang="ts">
  /**
   * Loads the optional analysis and config context for one run's strip.
   *
   * The strip lives above the tabs, so these reads are owned here and persist
   * across tab switches for the same run.
   */
  import { call, errorText } from "./api";
  import { buildRunContext } from "./dashboard";
  import RunContextStrip from "./RunContextStrip.svelte";
  import type { ConfigDetail, RunAnalysis, RunDetail } from "./types";

  let { detail }: { detail: RunDetail | null } = $props();

  let contextAnalysis = $state<RunAnalysis | null>(null);
  let contextConfig = $state<ConfigDetail | null>(null);
  let contextLoading = $state(false);
  let contextError = $state<string | null>(null);
  let contextNonce = $state(0);
  let contextGeneration = 0;

  const context = $derived(
    buildRunContext({
      runId: detail?.run_id ?? "",
      status: detail?.status ?? "—",
      configId: detail?.config_id ?? "",
      dataVersion: detail?.provenance.data_version ?? "not published",
      detail,
      analysis: contextAnalysis,
      config: contextConfig,
    }),
  );

  function retryContext(): void {
    contextNonce += 1;
  }

  $effect(() => {
    const id = detail?.run_id ?? null;
    const configId = detail?.config_id ?? "";
    contextNonce;
    const at = ++contextGeneration;
    contextAnalysis = null;
    contextConfig = null;
    contextError = null;
    if (id === null || id === "") {
      contextLoading = false;
      return;
    }
    contextLoading = true;
    const failures: string[] = [];
    const analysisRead = call<RunAnalysis>(`/runs/${encodeURIComponent(id)}/analysis`)
      .then((value) => {
        if (at === contextGeneration) contextAnalysis = value;
      })
      .catch((failure) => {
        failures.push(errorText(failure));
      });
    const configRead =
      configId === ""
        ? Promise.resolve()
        : call<ConfigDetail>(`/catalog/configs/${encodeURIComponent(configId)}`)
            .then((value) => {
              if (at === contextGeneration) contextConfig = value;
            })
            .catch((failure) => {
              failures.push(errorText(failure));
            });
    void Promise.all([analysisRead, configRead]).finally(() => {
      if (at !== contextGeneration) return;
      contextLoading = false;
      contextError = failures.length > 0 ? [...new Set(failures)].join("; ") : null;
    });
  });
</script>

<RunContextStrip
  {context}
  loading={contextLoading}
  error={contextError}
  onRetry={retryContext}
/>
