<script lang="ts">
  /**
   * The explicit simulation mark form.
   *
   * Quick keys capture a class at the pointed bar; this form is the deliberate
   * path that also names the window and bar the mark is recorded against. The
   * server still validates both against the selected windows.
   */
  import type { MarkAction, MarkQuality, Side } from "./chart/types";
  import CommandPreview from "./CommandPreview.svelte";
  import { requireCommand } from "./screens";

  let {
    action = $bindable(),
    quality = $bindable(),
    side = $bindable(),
    chart = $bindable(),
    bar = $bindable(),
    note = $bindable(),
    canMark,
    busy,
    onSubmit,
  }: {
    action: MarkAction;
    quality: MarkQuality;
    side: Side;
    chart: number;
    bar: number;
    note: string;
    canMark: boolean;
    busy: boolean;
    onSubmit: (event: SubmitEvent) => void;
  } = $props();

  const markSpec = requireCommand("simulation.mark");
  const previewValues = $derived({
    chart: String(chart),
    bar: String(bar),
    action,
    quality,
    side,
    note,
  });
</script>

<form class="mark-form" onsubmit={onSubmit} data-testid="mark-form">
  <span class="muted small">Explicit mark, including a neutral quality:</span>
  <label>
    <span class="muted small">Action</span>
    <select
      bind:value={action}
      disabled={!canMark}
      data-testid="mark-action"
      data-field="action"
      data-value={JSON.stringify(action)}
    >
      <option value="entry">entry</option>
      <option value="exit">exit</option>
    </select>
  </label>
  <label>
    <span class="muted small">Quality</span>
    <select
      bind:value={quality}
      disabled={!canMark}
      data-testid="mark-quality"
      data-field="quality"
      data-value={JSON.stringify(quality)}
    >
      <option value="good">good</option>
      <option value="bad">bad</option>
      <option value="neutral">neutral</option>
    </select>
  </label>
  <label>
    <span class="muted small">Side</span>
    <select
      bind:value={side}
      disabled={!canMark}
      data-testid="mark-side"
      data-field="side"
      data-value={JSON.stringify(side)}
    >
      <option value="long">long</option>
      <option value="short">short</option>
    </select>
  </label>
  <label>
    <span class="muted small">Window</span>
    <input
      type="number"
      min="0"
      step="1"
      bind:value={chart}
      disabled={!canMark}
      data-testid="mark-chart"
      data-field="chart"
      data-value={JSON.stringify(chart)}
    />
  </label>
  <label>
    <span class="muted small">Bar</span>
    <input
      type="number"
      min="0"
      step="1"
      bind:value={bar}
      disabled={!canMark}
      data-testid="mark-bar"
      data-field="bar"
      data-value={JSON.stringify(bar)}
    />
  </label>
  <button type="submit" disabled={busy || !canMark} data-testid="mark-submit">
    Record mark
  </button>
</form>

<label class="note">
  <span class="muted small">Note (optional, {note.length}/500)</span>
  <textarea
    bind:value={note}
    maxlength="500"
    rows="2"
    placeholder="Why this bar: the visual reason and the event or indicator reason."
    disabled={!canMark}
    data-testid="mark-note"
    data-field="note"
    data-value={JSON.stringify(note)}
  ></textarea>
</label>
<CommandPreview command={markSpec} values={previewValues} />

<style>
  .mark-form {
    display: flex;
    flex-wrap: wrap;
    align-items: end;
    gap: 0.5rem;
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: 0.5rem 0.6rem;
  }

  label {
    display: grid;
    gap: 0.2rem;
  }

  select,
  input,
  textarea {
    font: inherit;
    color: inherit;
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    padding: 0.3rem 0.5rem;
  }

  .mark-form select {
    width: auto;
  }

  .mark-form input {
    width: 5.5rem;
  }

  .note {
    display: grid;
    gap: 0.25rem;
  }

  textarea {
    padding: 0.45rem 0.6rem;
    resize: vertical;
  }
</style>
