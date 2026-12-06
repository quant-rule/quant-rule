<script module lang="ts">
  /**
   * Signal input references.
   *
   * The signal-list record publishes metadata only. A newer record may embed an
   * `inputs` or `provenance` object; the document itself carries the model
   * artifact, data version, and strategy pack. The config id is part of the
   * create request, not the signal document, so it is shown only when the
   * record or the create response published it. Nothing here computes a
   * signal, a fill, or a metric.
   */

  export interface SignalInputValues {
    readonly model_artifact_id?: string;
    readonly data_version?: string;
    readonly config_id?: string;
    readonly strategy_pack_id?: string;
  }

  export interface SignalInputField {
    readonly key: keyof SignalInputValues;
    readonly label: string;
  }

  export const SIGNAL_INPUT_FIELDS: readonly SignalInputField[] = [
    { key: "model_artifact_id", label: "Model artifact id" },
    { key: "data_version", label: "Data version" },
    { key: "config_id", label: "Config id" },
    { key: "strategy_pack_id", label: "Strategy pack" },
  ];

  type Bag = Record<string, unknown>;
  type MutableInputs = {
    -readonly [Key in keyof SignalInputValues]: SignalInputValues[Key];
  };

  function bag(value: unknown): Bag {
    return value !== null && typeof value === "object" && !Array.isArray(value)
      ? (value as Bag)
      : {};
  }

  function text(value: unknown): string | undefined {
    if (typeof value === "string" && value.trim() !== "") {
      return value;
    }
    if (typeof value === "number" && Number.isFinite(value)) {
      return String(value);
    }
    return undefined;
  }

  function pick(sources: readonly Bag[], keys: readonly string[]): string | undefined {
    for (const source of sources) {
      for (const key of keys) {
        const value = text(source[key]);
        if (value !== undefined) {
          return value;
        }
      }
    }
    return undefined;
  }

  /** Read whatever input references a list record or document publishes. */
  export function signalInputsFromRecord(record: unknown): SignalInputValues {
    const row = bag(record);
    const summary = bag(row.summary);
    const sources: readonly Bag[] = [
      bag(row.inputs),
      bag(summary.inputs),
      bag(row.provenance),
      row,
      summary,
    ];
    const model = pick(sources, ["model_artifact_id", "model_artifact"]);
    const data = pick(sources, ["data_version", "dataset"]);
    const config = pick(sources, ["config_id", "config"]);
    const strategy = pick(sources, [
      "strategy_pack_id",
      "strategy_pack",
      "pack_id",
    ]);
    return {
      ...(model === undefined ? {} : { model_artifact_id: model }),
      ...(data === undefined ? {} : { data_version: data }),
      ...(config === undefined ? {} : { config_id: config }),
      ...(strategy === undefined ? {} : { strategy_pack_id: strategy }),
    };
  }

  /** Read the input references embedded in a downloaded signal document. */
  export function signalInputsFromDocument(value: string): SignalInputValues {
    try {
      return signalInputsFromRecord(JSON.parse(value) as unknown);
    } catch {
      return {};
    }
  }

  /** Later sources fill only the references an earlier source left empty. */
  export function mergeSignalInputs(
    ...values: readonly (SignalInputValues | null | undefined)[]
  ): SignalInputValues {
    const merged: MutableInputs = {};
    for (const value of values) {
      if (value === null || value === undefined) {
        continue;
      }
      for (const field of SIGNAL_INPUT_FIELDS) {
        const next = value[field.key];
        if (next !== undefined && next !== "" && merged[field.key] === undefined) {
          merged[field.key] = next;
        }
      }
    }
    return merged;
  }
</script>

<script lang="ts">
  import { jsonValue } from "./recordView";

  let {
    inputs,
    onLoad,
    loading = false,
    compact = false,
  }: {
    inputs: SignalInputValues;
    onLoad?: () => void;
    loading?: boolean;
    compact?: boolean;
  } = $props();

  const canRead = $derived(
    inputs.model_artifact_id === undefined ||
      inputs.data_version === undefined ||
      inputs.strategy_pack_id === undefined,
  );
</script>

<dl class="inputs" class:compact data-testid="signal-inputs">
  {#each SIGNAL_INPUT_FIELDS as field (field.key)}
    {@const value = inputs[field.key]}
    <div class="input-row">
      <dt>{field.label}</dt>
      <dd data-field={field.key} data-value={jsonValue(value)}>
        {#if value}
          <span class="mono small wrap">{value}</span>
        {:else}
          <span
            class="muted small"
            title={field.key === "config_id"
              ? "The config id is part of the create request; the signal document does not carry it."
              : "This record does not publish the value."}
          >not published</span>
        {/if}
      </dd>
    </div>
  {/each}
</dl>

{#if onLoad && canRead}
  <button
    type="button"
    class="ghost xs"
    data-testid="signal-inputs-read"
    onclick={onLoad}
    disabled={loading}
  >
    {loading ? "Reading document…" : "Read inputs from document"}
  </button>
{/if}

<style>
  .inputs {
    display: grid;
    gap: var(--space-1);
    margin: 0;
  }

  .inputs.compact {
    gap: 0;
  }

  .input-row {
    display: grid;
    grid-template-columns: minmax(7rem, 10rem) minmax(0, 1fr);
    gap: var(--space-2);
    align-items: baseline;
    padding: var(--space-1) 0;
    border-bottom: 1px solid var(--line);
  }

  .inputs.compact .input-row {
    grid-template-columns: minmax(5.5rem, 7rem) minmax(0, 1fr);
    padding: 0;
    border-bottom: 0;
  }

  .input-row:last-child {
    border-bottom: 0;
  }

  dt {
    color: var(--muted);
    font-size: var(--text-xs);
  }

  dd {
    margin: 0;
    min-width: 0;
  }

  @media (max-width: 720px) {
    .input-row,
    .inputs.compact .input-row {
      grid-template-columns: minmax(0, 1fr);
      gap: 0;
    }
  }
</style>
