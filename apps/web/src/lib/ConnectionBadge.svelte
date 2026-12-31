<script lang="ts">
  /**
   * One connection-state word with a tone.
   *
   * The state code is the data; the label is this table. Both panels show the
   * same state set, so the mapping lives in one place. The wrapper keeps the
   * `data-field`/`data-value` seam that the conformance suite addresses.
   */
  import StatusBadge from "./StatusBadge.svelte";
  import type { ConnectionState } from "./connection";
  import { jsonValue } from "./recordView";

  let {
    state,
    testId,
    field = "state",
    value = "state",
  }: {
    state: ConnectionState;
    testId?: string;
    field?: string;
    /** Whether `data-value` carries the state code or the rendered label. */
    value?: "state" | "label";
  } = $props();

  const LABELS: Readonly<Record<ConnectionState, string>> = {
    unknown: "unknown",
    connected: "connected",
    degraded: "degraded",
    mismatch: "version mismatch",
    contract_mismatch: "contract mismatch",
    unreachable: "unreachable",
    unauthorized: "token required",
    signed_out: "signed out",
  };

  const TONES: Readonly<
    Record<ConnectionState, "ok" | "warn" | "error" | "neutral">
  > = {
    unknown: "neutral",
    connected: "ok",
    degraded: "warn",
    mismatch: "error",
    contract_mismatch: "error",
    unreachable: "error",
    unauthorized: "error",
    signed_out: "warn",
  };

  const label = $derived(LABELS[state]);
  const tone = $derived(TONES[state]);
  const dataValue = $derived(value === "label" ? label : state);
</script>

<span
  data-testid={testId}
  data-field={field}
  data-value={jsonValue(dataValue)}
>
  <StatusBadge status={label} {tone} />
</span>
