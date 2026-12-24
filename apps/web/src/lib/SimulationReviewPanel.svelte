<script lang="ts">
  /**
   * The simulation review.
   *
   * Review compares two published mark sets: the human marks and the
   * deterministic oracle marks. The counts, the quality matrix, and the
   * per-window breakdown are presentations of those records. They are not a
   * model reading and they never become evidence.
   */
  import type { ChartMark } from "./chart/types";
  import {
    countMarks,
    MARK_QUALITIES,
    type ReviewMatrix,
    type ReviewWindow,
  } from "./simulationReview";

  let {
    marks,
    loading,
    error,
    review,
    reviewLoading,
    reviewError,
    windowIds = [],
    onJump,
  }: {
    marks: ChartMark[];
    loading: boolean;
    error: string | null;
    review: ReviewMatrix | null;
    reviewLoading: boolean;
    reviewError: string | null;
    windowIds?: readonly number[];
    onJump?: (chart: number, bar: number) => void;
  } = $props();

  // Review counts are a server-review presentation, independent of the
  // chart/table origin filter. Fall back to the rows only while the review is
  // not loaded yet.
  const reviewHumanMarks = $derived(
    review === null
      ? marks
      : [
          ...review.matched.map((pair) => pair.human),
          ...review.humanOnly,
        ],
  );
  const reviewOracleMarks = $derived(
    review === null
      ? marks
      : [
          ...review.matched.map((pair) => pair.oracle),
          ...review.oracleOnly,
        ],
  );
  const human = $derived(countMarks(reviewHumanMarks, "human"));
  const oracle = $derived(countMarks(reviewOracleMarks, "oracle"));
  const emptyReview = (): ReviewMatrix => ({
    cells: MARK_QUALITIES.flatMap((humanQuality) =>
      MARK_QUALITIES.map((oracleQuality) => ({
        human: humanQuality,
        oracle: oracleQuality,
        pairs: [],
      })),
    ),
    matched: [],
    agreed: [],
    disagreed: [],
    humanOnly: [],
    oracleOnly: [],
    windows: [],
  });
  const matrix = $derived(review ?? emptyReview());
  const windowRows = $derived.by(() => {
    const byChart = new Map<number, ReviewWindow>(
      matrix.windows.map((window) => [window.chart, window]),
    );
    for (const chart of windowIds) {
      if (!byChart.has(chart)) {
        byChart.set(chart, {
          chart,
          human: 0,
          oracle: 0,
          matched: 0,
          agreed: 0,
          disagreed: 0,
          humanOnly: 0,
          oracleOnly: 0,
        });
      }
    }
    return [...byChart.values()].sort((left, right) => left.chart - right.chart);
  });
  const cell = $derived((humanQuality: string, oracleQuality: string) =>
    matrix.cells.find(
      (item) => item.human === humanQuality && item.oracle === oracleQuality,
    )?.pairs.length ?? 0,
  );

  function cellPairs(humanQuality: string, oracleQuality: string) {
    return (
      matrix.cells.find(
        (item) => item.human === humanQuality && item.oracle === oracleQuality,
      )?.pairs ?? []
    );
  }

  function rowTotal(humanQuality: string): number {
    return MARK_QUALITIES.reduce(
      (total, oracleQuality) => total + cell(humanQuality, oracleQuality),
      0,
    );
  }
</script>

<section class="review" data-testid="sim-review-detail">
  <p class="muted small">
    Compare the human and oracle sets here. A disagreement is a finding, not a
    defect to hide.
  </p>

  {#if error}
    <div class="notice error" role="alert" data-testid="sim-review-error">{error}</div>
  {:else if loading && marks.length === 0}
    <div class="notice">Loading marks…</div>
  {:else}
    <div class="review-grid">
      <div class="review-card">
        <div class="row">
          <strong>Human</strong>
          <span class="badge ok">{human.total}</span>
        </div>
        <table class="counts">
          <tbody>
            <tr><th>Total</th><td data-testid="sim-review-human-total">{human.total}</td></tr>
            <tr><th>Good</th><td>{human.good}</td></tr>
            <tr><th>Bad</th><td>{human.bad}</td></tr>
            <tr><th>Neutral</th><td>{human.neutral}</td></tr>
            <tr><th>Long</th><td>{human.long}</td></tr>
            <tr><th>Short</th><td>{human.short}</td></tr>
            <tr><th>Entry</th><td>{human.entry}</td></tr>
            <tr><th>Exit</th><td>{human.exit}</td></tr>
          </tbody>
        </table>
      </div>

      <div class="review-card">
        <div class="row">
          <strong>Oracle</strong>
          <span class="badge warn">{oracle.total}</span>
        </div>
        <table class="counts">
          <tbody>
            <tr><th>Total</th><td data-testid="sim-review-oracle-total">{oracle.total}</td></tr>
            <tr><th>Good</th><td>{oracle.good}</td></tr>
            <tr><th>Bad</th><td>{oracle.bad}</td></tr>
            <tr><th>Neutral</th><td>{oracle.neutral}</td></tr>
            <tr><th>Long</th><td>{oracle.long}</td></tr>
            <tr><th>Short</th><td>{oracle.short}</td></tr>
            <tr><th>Entry</th><td>{oracle.entry}</td></tr>
            <tr><th>Exit</th><td>{oracle.exit}</td></tr>
          </tbody>
        </table>
      </div>
    </div>

    {#if reviewError}
      <div class="notice error" role="alert" data-testid="sim-review-error">{reviewError}</div>
    {/if}

    {#if review === null}
      <div class="notice" data-testid="sim-review-loading">
        {reviewLoading ? "Loading review…" : "No review available."}
      </div>
    {:else if human.total === 0 && oracle.total === 0}
      <div class="notice" data-testid="sim-review-empty">No marks to review.</div>
    {:else if oracle.total === 0}
      <div class="notice" data-testid="sim-review-waiting">
        Run the oracle to compare its marks with the human set.
      </div>
    {:else}
      <div class="matrix-block">
        <h4>Human versus oracle</h4>
        <p class="muted small">
          Rows are the human quality and columns are the oracle quality, paired on
          the same window, bar, action, and side. Off the diagonal is a
          disagreement; unmatched marks are counted below.
        </p>
        <table class="matrix" data-testid="sim-review-matrix">
          <thead>
            <tr>
              <th scope="col">Human ↓ / Oracle →</th>
              {#each MARK_QUALITIES as quality (quality)}
                <th scope="col">{quality}</th>
              {/each}
              <th scope="col">Total</th>
            </tr>
          </thead>
          <tbody>
            {#each MARK_QUALITIES as humanQuality (humanQuality)}
              <tr>
                <th scope="row">{humanQuality}</th>
                {#each MARK_QUALITIES as oracleQuality (oracleQuality)}
                  <td
                    class:disagreement={humanQuality !== oracleQuality &&
                      cell(humanQuality, oracleQuality) > 0}
                    data-testid={`sim-review-cell-${humanQuality}-${oracleQuality}`}
                    data-count={cell(humanQuality, oracleQuality)}
                  >
                    {#if cell(humanQuality, oracleQuality) > 0}
                      <button
                        type="button"
                        class="cell-jump"
                        title="Open the first paired bar on the chart"
                        data-testid={`sim-review-cell-jump-${humanQuality}-${oracleQuality}`}
                        onclick={() => {
                          const pair = cellPairs(humanQuality, oracleQuality)[0];
                          if (pair !== undefined) {
                            onJump?.(pair.chart, pair.bar);
                          }
                        }}
                      >
                        {cell(humanQuality, oracleQuality)}
                      </button>
                    {:else}
                      {cell(humanQuality, oracleQuality)}
                    {/if}
                  </td>
                {/each}
                <td class="total" data-testid={`sim-review-row-${humanQuality}`}>
                  {rowTotal(humanQuality)}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>

        <div class="row wrap">
          <span class="badge ok" data-testid="sim-review-agreed">{matrix.agreed.length} agreed</span>
          <span class="badge warn" data-testid="sim-review-disagreed-count">
            {matrix.disagreed.length} disagreed
          </span>
          <span class="badge" data-testid="sim-review-human-only">
            {matrix.humanOnly.length} human only
          </span>
          <span class="badge" data-testid="sim-review-oracle-only">
            {matrix.oracleOnly.length} oracle only
          </span>
        </div>

        {#if matrix.matched.length === 0}
          <p class="muted small" data-testid="sim-review-no-pairs">
            No anchored human/oracle pairs were matched.
          </p>
        {:else if matrix.disagreed.length === 0}
          <p class="muted small" data-testid="sim-review-agreement">
            Every anchored human mark agrees with the oracle.
          </p>
        {:else}
          <h4>Disagreements</h4>
          <ul class="jumps" data-testid="sim-review-disagreements">
            {#each matrix.disagreed as pair (`${pair.chart}-${pair.bar}-${pair.human.mark_id}-${pair.oracle.mark_id}`)}
              <li>
                <button
                  type="button"
                  data-testid={`sim-review-jump-${pair.chart}-${pair.bar}`}
                  onclick={() => onJump?.(pair.chart, pair.bar)}
                >
                  W{pair.chart} · bar {pair.bar} · {pair.action} {pair.side} · human
                  {pair.human.quality} vs oracle {pair.oracle.quality}
                </button>
              </li>
            {/each}
          </ul>
        {/if}

        <h4>Per window</h4>
        <table class="windows" data-testid="sim-review-windows">
          <thead>
            <tr>
              <th scope="col">Window</th>
              <th scope="col">Human</th>
              <th scope="col">Oracle</th>
              <th scope="col">Matched</th>
              <th scope="col">Agreed</th>
              <th scope="col">Disagreed</th>
              <th scope="col">Human only</th>
              <th scope="col">Oracle only</th>
            </tr>
          </thead>
          <tbody>
            {#each windowRows as window (window.chart)}
              <tr data-testid={`sim-review-window-${window.chart}`}>
                <th scope="row">W{window.chart}</th>
                <td>{window.human}</td>
                <td>{window.oracle}</td>
                <td>{window.matched}</td>
                <td>{window.agreed}</td>
                <td class:disagreement={window.disagreed > 0}>{window.disagreed}</td>
                <td>{window.humanOnly}</td>
                <td>{window.oracleOnly}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  {/if}
</section>

<style>
  .review {
    display: grid;
    gap: 0.6rem;
  }

  .review-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 0.8rem;
  }

  .review-card {
    border: 1px solid var(--line);
    border-radius: var(--radius-2);
    background: var(--panel);
    padding: 0.6rem 0.75rem;
  }

  .counts th,
  .counts td {
    padding: 0.2rem 0.4rem;
    border-bottom: none;
  }

  .matrix-block {
    display: grid;
    gap: 0.5rem;
  }

  h4 {
    margin: 0.4rem 0 0;
  }

  .matrix,
  .windows {
    border-collapse: collapse;
    width: 100%;
  }

  .matrix th,
  .matrix td,
  .windows th,
  .windows td {
    text-align: right;
    padding: 0.25rem 0.45rem;
    border-bottom: 1px solid var(--line);
  }

  .matrix th:first-child,
  .windows th:first-child {
    text-align: left;
  }

  .matrix .total {
    font-weight: 600;
  }

  .cell-jump {
    display: block;
    width: 100%;
    font: inherit;
    color: var(--accent);
    background: transparent;
    border: 0;
    padding: 0;
    cursor: pointer;
    text-align: right;
    text-decoration: underline;
  }

  .disagreement {
    color: var(--warn);
    font-weight: 600;
  }

  .jumps {
    list-style: none;
    margin: 0;
    padding: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 0.35rem;
  }

  .jumps button {
    font-size: var(--text-xs);
  }

  .wrap {
    flex-wrap: wrap;
  }

  @media (max-width: 900px) {
    .review-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
