<script lang="ts">
  /**
   * The model portfolio roster, claim grades, accepted baselines, and strategy
   * model selection. It renders server read models only and computes no
   * indicator, claim acceptance, or baseline.
   */
  import { errorText } from "./api";
  import {
    fetchModelSelection,
    fetchModels,
    type ModelPortfolioView,
    type ModelSelectionView,
  } from "./models";
  import { profiles } from "./profiles.svelte";
  import { scopeRevision } from "./profileScope.svelte";

  let roster = $state<ModelPortfolioView | null>(null);
  let rosterError = $state<string | null>(null);
  let loading = $state(false);
  let configId = $state("");
  let selection = $state<ModelSelectionView | null>(null);
  let selectionError = $state<string | null>(null);
  let selectionLoading = $state(false);
  let loadedKey = $state("");

  const active = $derived(profiles().active);

  $effect(() => {
    const key = `${active}:${scopeRevision()}`;
    if (key === loadedKey) {
      return;
    }
    loadedKey = key;
    selection = null;
    selectionError = null;
    void loadRoster();
  });

  async function loadRoster(): Promise<void> {
    loading = true;
    rosterError = null;
    try {
      roster = await fetchModels();
    } catch (failure) {
      roster = null;
      rosterError = errorText(failure);
    } finally {
      loading = false;
    }
  }

  async function loadSelection(): Promise<void> {
    const config = configId.trim();
    if (config === "") {
      selectionError = "config.invalid: enter a configuration id";
      return;
    }
    selectionLoading = true;
    selectionError = null;
    try {
      selection = await fetchModelSelection(config);
    } catch (failure) {
      selection = null;
      selectionError = errorText(failure);
    } finally {
      selectionLoading = false;
    }
  }
</script>

<section class="stack" data-testid="model-roster">
  <div class="row">
    <h3>Model portfolio</h3>
    <span class="spacer"></span>
    <button class="ghost" onclick={() => void loadRoster()} disabled={loading}>Refresh</button>
    {#if roster}<span class="badge">{roster.registry_version}</span>{/if}
  </div>
  {#if rosterError}
    <p class="notice error" role="alert">{rosterError}</p>
  {:else if roster}
    <p class="muted small">
      Deterministic domain models forming a modular portfolio; overlapping price and volume
      information means grades are not evidence of statistical independence.
    </p>
    <div class="table-wrap">
      <table>
        <thead>
          <tr>
            <th>Model</th>
            <th>Area</th>
            <th>Executable</th>
            <th>Indicators</th>
            <th>Inputs</th>
            <th>Owned events</th>
            <th>Claims</th>
            <th>Eligible</th>
          </tr>
        </thead>
        <tbody>
          {#each roster.models as model (model.line)}
            <tr>
              <td>{model.line}</td>
              <td>{model.area}</td>
              <td>{model.executable ? "yes" : "no"}</td>
              <td>{model.indicators.join(", ")}</td>
              <td>{model.computation_inputs.join(", ")}</td>
              <td>{model.owned_events.length}</td>
              <td>{model.total_claims}</td>
              <td>{model.eligible_claims}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    <h4>Claim grades</h4>
    {#each roster.models as model (model.line)}
      {#if model.claims.length > 0}
        <details>
          <summary>{model.line}: {model.eligible_claims}/{model.total_claims} eligible</summary>
          <div class="table-wrap">
            <table>
              <thead>
                <tr>
                  <th>Claim</th>
                  <th>Subject</th>
                  <th>Type</th>
                  <th>Grade</th>
                  <th>Acceptance</th>
                  <th>Predictive</th>
                  <th>Eligible</th>
                </tr>
              </thead>
              <tbody>
                {#each model.claims as claim (claim.claim_id)}
                  <tr>
                    <td>{claim.claim_id}</td>
                    <td>{claim.subject}</td>
                    <td>{claim.claim_type}</td>
                    <td>{claim.trust_grade ?? "—"}</td>
                    <td>{claim.acceptance_status}</td>
                    <td>{claim.predictive_status}</td>
                    <td>{claim.eligible ? "yes" : "no"}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        </details>
      {/if}
    {/each}
    <h4>Accepted baselines</h4>
    {#if roster.baselines.length === 0}
      <p class="muted small">No accepted baselines in this profile.</p>
    {:else}
      <div class="table-wrap">
        <table>
          <thead>
            <tr>
              <th>Baseline</th>
              <th>Tier</th>
              <th>Accepted</th>
              <th>Scope</th>
            </tr>
          </thead>
          <tbody>
            {#each roster.baselines as baseline (baseline.baseline_id)}
              <tr>
                <td>{baseline.baseline_id}</td>
                <td>{baseline.tier}</td>
                <td>{baseline.accepted_on}</td>
                <td>{baseline.scope}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  {/if}

  <div class="stack" data-testid="model-selection">
    <h3>Strategy model selection</h3>
    <div class="row">
      <input
        type="text"
        placeholder="config_id"
        bind:value={configId}
        aria-label="Configuration id"
      />
      <button onclick={() => void loadSelection()} disabled={selectionLoading}>
        Read selection
      </button>
    </div>
    {#if selectionError}
      <p class="notice error" role="alert">{selectionError}</p>
    {:else if selection}
      <p class="small">
        strategy: {selection.strategy_id ?? "—"} · selection digest: {selection.selection_digest}
      </p>
      <div class="table-wrap">
        <table>
          <thead>
            <tr>
              <th>Selected model</th>
              <th>Owner</th>
              <th>Executable</th>
              <th>Baseline reference</th>
              <th>Referenced claims</th>
              <th>Eligible claims</th>
            </tr>
          </thead>
          <tbody>
            {#each selection.selected_models as model (model.model_id)}
              <tr>
                <td>{model.model_id}</td>
                <td>{model.owner_model ?? "—"}</td>
                <td>{model.executable ? "yes" : "no"}</td>
                <td>{model.baseline_ref}</td>
                <td>{model.claim_ids.join(", ") || "—"}</td>
                <td>{model.eligible_claims}/{model.total_claims}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </div>
</section>
