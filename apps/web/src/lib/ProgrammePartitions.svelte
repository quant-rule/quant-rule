<script lang="ts">
  /**
   * The declared partitions as a chronological band and a table.
   *
   * The duration is the inclusive number of days between the two published
   * dates. It is a presentation of the declared window, never a measured
   * backtest span.
   */
  import { formatInteger } from "./format";
  import type { ProgrammePartition } from "./programme";

  let { partitions }: { partitions: readonly ProgrammePartition[] } = $props();

  interface Row {
    readonly partition: ProgrammePartition;
    readonly start: number | null;
    readonly end: number | null;
    readonly days: number | null;
    readonly duration: string;
  }

  interface Mark extends Row {
    readonly left: number;
    readonly width: number;
  }

  function epochDay(value: string): number | null {
    const match = /^(\d{4})-(\d{2})-(\d{2})$/.exec(value);
    if (match === null) {
      return null;
    }
    const year = Number(match[1]);
    const month = Number(match[2]);
    const day = Number(match[3]);
    if (month < 1 || month > 12 || day < 1 || day > 31) {
      return null;
    }
    return Math.floor(Date.UTC(year, month - 1, day) / 86_400_000);
  }

  function plural(value: number, unit: string): string {
    return `${formatInteger(value)} ${unit}${value === 1 ? "" : "s"}`;
  }

  function durationText(days: number | null): string {
    if (days === null) {
      return "—";
    }
    if (days >= 365) {
      return `${plural(days, "day")} (~${(days / 365.25).toFixed(1)} years)`;
    }
    if (days >= 60) {
      return `${plural(days, "day")} (~${(days / 30.44).toFixed(1)} months)`;
    }
    return plural(days, "day");
  }

  const rows = $derived(
    partitions.map((partition): Row => {
      const start = epochDay(partition.from);
      const end = epochDay(partition.to);
      const days = start !== null && end !== null && end >= start ? end - start + 1 : null;
      return { partition, start, end, days, duration: durationText(days) };
    }),
  );

  const dated = $derived(
    rows.filter((row) => row.start !== null && row.end !== null),
  );
  const firstDay = $derived(
    dated.length === 0 ? 0 : Math.min(...dated.map((row) => row.start ?? 0)),
  );
  const lastDay = $derived(
    dated.length === 0 ? 0 : Math.max(...dated.map((row) => row.end ?? 0)),
  );
  const spanDays = $derived(Math.max(1, lastDay - firstDay + 1));

  const marks = $derived(
    dated.map((row): Mark => {
      const start = row.start ?? 0;
      const end = row.end ?? start;
      return {
        ...row,
        left: ((start - firstDay) / spanDays) * 100,
        width: Math.max(0.75, ((end - start + 1) / spanDays) * 100),
      };
    }),
  );
</script>

<section class="card" data-testid="programme-partitions">
  <div class="row">
    <h3>Partitions</h3>
    <span class="spacer"></span>
    <span class="badge">inclusive windows</span>
  </div>

  {#if marks.length > 0}
    <div
      class="timeline"
      data-testid="programme-timeline"
      role="img"
      aria-label={`Partition timeline from ${dated[0]?.partition.from ?? ""} to ${dated[dated.length - 1]?.partition.to ?? ""}`}
    >
      {#each marks as mark (mark.partition.name)}
        <span
          class="segment"
          style:left={`${mark.left}%`}
          style:width={`${mark.width}%`}
          title={`${mark.partition.name}: ${mark.partition.from}..${mark.partition.to} (${mark.duration})`}
        ></span>
      {/each}
    </div>
    <div class="legend">
      {#each marks as mark (mark.partition.name)}
        <span class="legend-item">
          <span class="swatch" aria-hidden="true"></span>
          <span class="mono xs">{mark.partition.name}</span>
          <span class="muted xs">{mark.duration}</span>
        </span>
      {/each}
    </div>
  {:else}
    <p class="muted small">No partition date window is published.</p>
  {/if}

  <div class="table-scroll">
    <table>
      <thead>
        <tr>
          <th>Partition</th>
          <th>Window</th>
          <th>Duration</th>
          <th>Use</th>
        </tr>
      </thead>
      <tbody>
        {#if rows.length === 0}
          <tr>
            <td colspan="4" class="muted">No partitions are declared.</td>
          </tr>
        {:else}
          {#each rows as row (row.partition.name)}
            <tr>
              <td class="mono">{row.partition.name}</td>
              <td class="mono nowrap">{row.partition.from}..{row.partition.to}</td>
              <td class="nowrap" data-field="duration" data-value={JSON.stringify(row.days)}>
                {row.duration}
              </td>
              <td>{row.partition.use}</td>
            </tr>
          {/each}
        {/if}
      </tbody>
    </table>
  </div>

  <p class="muted xs">
    Windows are inclusive. A date outside every listed partition, such as 2023,
    is excluded from every partition and is not part of a development or
    validation sample.
  </p>
</section>

<style>
  .timeline {
    position: relative;
    height: 2.5rem;
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    background: var(--surface-sunken);
    overflow: hidden;
  }

  .segment {
    position: absolute;
    top: 0;
    bottom: 0;
    background: var(--accent-2);
    opacity: 0.55;
    border-right: 1px solid var(--panel);
  }

  .segment:hover {
    opacity: 0.8;
  }

  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-3);
  }

  .legend-item {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
  }

  .swatch {
    width: 0.65rem;
    height: 0.65rem;
    border-radius: var(--radius-1);
    background: var(--accent-2);
  }
</style>
