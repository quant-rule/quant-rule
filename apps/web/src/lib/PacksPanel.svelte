<script lang="ts">
  import PanelGuide from "./PanelGuide.svelte";
  import ActionButton from "./ActionButton.svelte";
  import { onMount } from "svelte";
  import ConfirmDialog from "./ConfirmDialog.svelte";
  import { connection } from "./connection.svelte";
  import { canMutate } from "./connection";
  import { VIEWS } from "./generated/contract";
  import OptionForm from "./OptionForm.svelte";
  import OptionsBar from "./OptionsBar.svelte";
  import PackSchemaHelp from "./PackSchemaHelp.svelte";
  import { type PackSummary } from "./packs";
  import {
    clearSelection as clearPackSelection,
    load as loadPacks,
    select as selectPack,
  } from "./packs.svelte";
  import {
    PACK_DETAIL_FORMATTERS,
    PACK_DETAIL_LABELS,
    PACK_FORMATTERS,
    PACK_LABELS,
    SIGNAL_DETAIL_FORMATTERS,
    SIGNAL_DETAIL_LABELS,
    SIGNAL_FORMATTERS,
    SIGNAL_LABELS,
    type Tab,
  } from "./packsPanel";
  import {
    PackPanelController,
    PanelDownloadState,
    SignalPanelController,
  } from "./packsPanel.svelte";
  import RawJson from "./RawJson.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import RecordTable from "./RecordTable.svelte";
  import { useRecordRoute } from "./recordRoute.svelte";
  import { scopeRevision } from "./profileScope.svelte";
  import { bytes, shortId } from "./runs";
  import {
    load as loadSignals,
    select as selectSignal,
  } from "./signals.svelte";
  import SignalInputs from "./SignalInputs.svelte";
  import SignalList from "./SignalList.svelte";
  import SignalPreview from "./SignalPreview.svelte";
  import { nextTabIndex } from "./tabKeyboard";

  const ARTIFACT_TABS: readonly { id: Tab; label: string }[] = [
    { id: "packs", label: "Packs" },
    { id: "signals", label: "Signals" },
  ];
  const downloads = new PanelDownloadState();
  const link = $derived(connection());
  const mutable = $derived(canMutate(link.state));
  const packPanel = new PackPanelController(downloads);
  const signalPanel = new SignalPanelController(downloads);
  let tab = $state<Tab>("packs");
  let tablist = $state<HTMLDivElement | null>(null);

  function moveTab(event: KeyboardEvent, index: number): void {
    const next = nextTabIndex(event.key, index, ARTIFACT_TABS.length);
    if (next === null) return;
    event.preventDefault();
    const target = ARTIFACT_TABS[next];
    if (target === undefined) return;
    tab = target.id;
    const buttons = tablist?.querySelectorAll<HTMLButtonElement>('[role="tab"]');
    buttons?.[next]?.focus();
  }

  const routeState = useRecordRoute(
    "packs",
    (id) => void selectPack(id),
    clearPackSelection,
  );

  function closePackDetail(): void {
    clearPackSelection();
    routeState.cleared();
  }

  let seenRevision = $state(scopeRevision());

  // A profile switch ends every local form, selection, document, and lifecycle
  // confirmation; the shared stores are reset by the profile scope itself.
  $effect(() => {
    const revision = scopeRevision();
    if (revision === seenRevision) {
      return;
    }
    seenRevision = revision;
    tab = "packs";
    packPanel.reset();
    signalPanel.reset();
    downloads.reset();
  });

  onMount(() => {
    void loadPacks();
    void loadSignals();
  });
</script>

<section class="stack">
  <div class="row">
    <h2>Research artifacts</h2>
    <PanelGuide panel="packs" />
    <span class="badge">packs are definitions · not evidence</span>
    <span class="badge">signals are computed alpha · not evidence</span>
  </div>

  <div class="row" role="tablist" aria-label="Research artifact tabs" bind:this={tablist}>
    {#each ARTIFACT_TABS as item, index (item.id)}
      <button
        type="button"
        role="tab"
        id={`tab-${item.id}`}
        aria-selected={tab === item.id}
        aria-controls={`packs-${item.id}`}
        tabindex={tab === item.id ? 0 : -1}
        class:active={tab === item.id}
        onclick={() => (tab = item.id)}
        onkeydown={(event) => moveTab(event, index)}
      >
        {item.label}
      </button>
    {/each}
  </div>

  <div id={`packs-${tab}`} role="tabpanel" aria-labelledby={`tab-${tab}`} class="stack">
  {#if tab === "packs"}
    <p class="muted small">
      A pack is an immutable definition. Freeze is a human decision backed by a
      Quant Validator record; a change is a new pack. Lifecycle: draft →
      validated → frozen → retired.
    </p>

    <PackSchemaHelp />

    <div class="row">
      <OptionsBar
        command={packPanel.listSpec}
        bind:values={packPanel.filters}
        busy={packPanel.view.loading}
        prefix="Pack"
        onChange={(values) => void packPanel.filterPacks(values)}
      />
      <button onclick={() => void loadPacks()} disabled={packPanel.view.loading}>Refresh</button>
    </div>

    <div class="stack tight register">
      <label>
        <span>Register pack</span>
        <input
          type="file"
          accept="application/json,.json"
          data-testid="pack-create"
          data-field="pack.json"
          data-value={JSON.stringify(packPanel.selectedPackName)}
          onchange={(event) => packPanel.choosePack(event)}
          disabled={packPanel.view.acting !== null || !mutable}
        />
      </label>
      <div class="row">
        {#if !packPanel.registerOpen}
          <button
            type="button"
            data-testid="pack-register"
            onclick={() => (packPanel.registerOpen = true)}
            disabled={packPanel.selectedPackFile === null || packPanel.view.acting !== null || !mutable}
          >
            Register pack
          </button>
        {/if}
        {#if packPanel.selectedPackFile}
          <span class="muted small">
            Selected {packPanel.selectedPackFile.name} · {bytes(packPanel.selectedPackFile.size)}
          </span>
        {/if}
      </div>
      <p class="muted xs">
        Selecting a file does not register it. The server validates and
        content-addresses the document only after the explicit confirmation.
      </p>
    </div>

    {#if packPanel.view.error}
      <div class="notice error" role="alert">{packPanel.view.error}</div>
    {/if}
    {#if packPanel.view.created}
      <div class="notice small" data-testid="pack-created">
        Registered {shortId(packPanel.view.created.summary.pack_id)} in state
        {packPanel.view.created.summary.state}.
      </div>
    {/if}

    {#if packPanel.view.loading && packPanel.view.items.length === 0}
      <div class="notice">Loading packs…</div>
    {:else if packPanel.view.items.length === 0}
      <div class="notice">No packs. Register one above.</div>
    {:else}
      <div data-testid="packs-table" aria-busy={packPanel.view.loading}>
        <RecordTable
          view={VIEWS.PackSummary}
          rows={packPanel.sortedPacks}
          labels={PACK_LABELS}
          formatters={PACK_FORMATTERS}
          rowKey={(row) => (row as PackSummary).pack_id}
        >
          {#snippet actions(row)}
            {@const item = row as PackSummary}
            <button
              class="link"
              aria-label={`Open pack ${item.pack_id}`}
              onclick={() => routeState.visited(item.pack_id)}
            >
              Open
            </button>
          {/snippet}
        </RecordTable>
      </div>
    {/if}

    {#if packPanel.view.detailLoading}
      <div class="notice">Loading pack…</div>
    {:else if packPanel.selectedPack}
      <div class="stack" data-testid="pack-detail">
        <div class="row">
          <h3>Pack detail</h3>
          <span class="badge">definition · not evidence</span>
          <button type="button" onclick={closePackDetail}>Close</button>
        </div>
        <RecordDetail
          view={VIEWS.PackRecord}
          value={packPanel.selectedPack}
          labels={PACK_DETAIL_LABELS}
          formatters={PACK_DETAIL_FORMATTERS}
          testIds={{ validations: "pack-validations", events: "pack-events" }}
        />
        <div class="row">
          <span class="action" data-testid="pack-validate">
            <ActionButton
              record={packPanel.selectedPack}
              action="validate"
              disabled={packPanel.view.acting !== null}
              onAction={() => void packPanel.validateSelected()}
            />
          </span>
          <span class="action" data-testid="pack-freeze">
            <ActionButton
              record={packPanel.selectedPack}
              action="freeze"
              disabled={packPanel.view.acting !== null}
              onAction={() => packPanel.requestLifecycle("freeze")}
            />
          </span>
          <span class="action" data-testid="pack-retire">
            <ActionButton
              record={packPanel.selectedPack}
              action="retire"
              disabled={packPanel.view.acting !== null}
              onAction={() => packPanel.requestLifecycle("retire")}
            />
          </span>
          <span class="action" data-testid="pack-fetch">
            <ActionButton
              record={packPanel.selectedPack}
              action="fetch"
              label="Download"
              disabled={downloads.downloading !== null}
              onAction={() => void packPanel.downloadSelectedPack(packPanel.selectedPack)}
            />
          </span>
        </div>
        {#if downloads.saved}
          <div class="notice small">{downloads.saved} matched the record and was saved.</div>
        {/if}
        {#if downloads.downloadError}
          <div class="notice error" role="alert">{downloads.downloadError}</div>
        {/if}
        <RawJson value={packPanel.selectedPack} label="Raw pack record" testId="pack-raw" />
      </div>
    {/if}
  {:else}
    <p class="muted small">
      A signal is computed alpha for one frozen model artifact and one frozen
      signal-mode strategy pack. The list is metadata only; the download is the
      document.
    </p>
    <p class="muted xs">
      A record that publishes an <span class="mono">inputs</span> or
      <span class="mono">provenance</span> object shows those references in the
      list. Otherwise the model artifact, data version, and strategy pack are
      read from the verified document; the config id is part of the create
      request, not the signal document, so it appears only when the record or
      this session's create request carries it.
    </p>

    <div class="row filters">
      <OptionsBar
        command={signalPanel.listSpec}
        only={["limit"]}
        bind:values={signalPanel.filters}
        busy={signalPanel.view.loading}
        prefix="Signal"
        testIds={{ limit: "signal-limit" }}
        onChange={(values) => signalPanel.applySignalLimit(values)}
      />
      <span class="muted small">The server default is 50; the shell sends `--limit`.</span>
    </div>

    <div class="stack signal-form">
      <div class="row">
        <OptionForm
          command={signalPanel.createSpec}
          only={["model-artifact", "data-version", "config"]}
          bind:value={signalPanel.values}
          labels={{
            "model-artifact": "Model artifact id",
            "data-version": "Data version",
            config: "Config id",
          }}
          placeholders={{
            "model-artifact": "sha256:…",
            "data-version": "sha256:…",
            config: "cfg_…",
          }}
          submitLabel={null}
          disabled={!signalPanel.canCreateSignal}
          onSubmit={() => void signalPanel.submitSignal()}
        />
        <label>
          Strategy pack
          <select bind:value={signalPanel.strategyPackId} data-field="strategy-pack" data-value={JSON.stringify(signalPanel.strategyPackId)}>
            <option value="">select a frozen strategy pack</option>
            {#each signalPanel.frozenPacks as item (item.pack_id)}
              <option value={item.pack_id}>{item.name} {item.version}</option>
            {/each}
          </select>
        </label>
        <button
          type="button"
          data-testid="signal-create"
          disabled={!signalPanel.canCreateSignal || !mutable}
          onclick={() => void signalPanel.submitSignal()}
        >{signalPanel.view.creating ? "Computing…" : "Create signal"}</button>
      </div>
      {#if signalPanel.frozenPacks.length === 0}
        <div class="notice small">Freeze a strategy pack before creating a signal.</div>
      {/if}
    </div>

    {#if signalPanel.view.error}
      <div class="notice error" role="status">
        {signalPanel.view.error}
        {#if signalPanel.view.unavailable}
          <button type="button" data-testid="signal-retry" onclick={() => void loadSignals()}>Retry</button>
        {/if}
      </div>
    {/if}
    {#if signalPanel.view.created}
      <div class="notice small" data-testid="signal-created">
        Created {shortId(signalPanel.view.created.artifact.summary.artifact_id)} with
        {bytes(signalPanel.view.created.artifact.summary.bytes)}.
      </div>
    {/if}
    {#if signalPanel.documentError}
      <div class="notice error" role="alert">{signalPanel.documentError}</div>
    {/if}

    <form class="row" onsubmit={(event) => { event.preventDefault(); if (signalPanel.signalId.trim() !== "") void selectSignal(signalPanel.signalId.trim()); }}>
      <input bind:value={signalPanel.signalId} placeholder="Open signal by id" aria-label="Open signal by id" spellcheck="false" class="mono" />
      <button type="submit" disabled={signalPanel.signalId.trim() === ""}>Open signal</button>
    </form>

    {#if signalPanel.view.loading && signalPanel.view.items.length === 0}
      <div class="notice">Loading signals…</div>
    {:else if signalPanel.view.items.length === 0}
      <div class="notice">No signals. Create one above.</div>
    {:else}
      <div data-testid="signal-table" aria-busy={signalPanel.view.loading}>
        <SignalList
          items={signalPanel.view.items}
          labels={SIGNAL_LABELS}
          formatters={SIGNAL_FORMATTERS}
          inputFor={(record) => signalPanel.inputValues(record)}
          selected={signalPanel.view.selected}
          loading={signalPanel.view.loading}
          loadingFor={(record) => signalPanel.readingFor(record)}
          onOpen={(id) => void selectSignal(id)}
          onReadInputs={(record) => void signalPanel.readDocument(record)}
        />
      </div>
    {/if}

    {#if signalPanel.view.detailLoading}
      <div class="notice">Loading signal…</div>
    {:else if signalPanel.selectedSignal}
      {@const signal = signalPanel.selectedSignal}
      <div class="stack" data-testid="signal-detail">
        <div class="row">
          <h3>Signal detail</h3>
          <span class="badge">computed alpha · not evidence</span>
        </div>
        <RecordDetail
          view={VIEWS.ArtifactRecord}
          value={signal}
          labels={SIGNAL_DETAIL_LABELS}
          formatters={SIGNAL_DETAIL_FORMATTERS}
        />
        <SignalInputs
          inputs={signalPanel.selectedSignalInputs}
          loading={signalPanel.readingFor(signal)}
          onLoad={() => void signalPanel.readDocument(signal)}
        />
        <div class="row">
          <button
            data-testid="signal-fetch"
            onclick={() => void signalPanel.downloadSelectedSignal()}
            disabled={downloads.downloading !== null}
          >Download</button>
        </div>
        {#if downloads.saved}
          <div class="notice small">{downloads.saved} matched the record and was saved.</div>
        {/if}
        {#if downloads.downloadError}
          <div class="notice error" role="alert">{downloads.downloadError}</div>
        {/if}
        <SignalPreview
          text={signalPanel.selectedDocument}
          loading={signalPanel.readingFor(signal)}
          error={signalPanel.selectedDocumentError}
          onLoad={() => void signalPanel.readDocument(signal)}
        />
        <RawJson value={signal} label="Raw signal record" testId="signal-raw" />
      </div>
    {/if}
  {/if}
  </div>
</section>

<ConfirmDialog
  open={packPanel.registerOpen}
  title="Register pack"
  message={packPanel.registerMessage}
  confirmLabel="Register pack"
  danger={false}
  busy={packPanel.view.acting === "create"}
  command={packPanel.createSpec}
  previewValues={{ "pack.json": packPanel.selectedPackFile }}
  onConfirm={() => void packPanel.confirmRegister()}
  onCancel={() => (packPanel.registerOpen = false)}
  testId="pack-register-confirm"
/>

<ConfirmDialog
  open={packPanel.pendingLifecycle !== null}
  title={packPanel.lifecycleTitle}
  message={packPanel.lifecycleMessage}
  confirmLabel={packPanel.pendingLifecycle === "retire" ? "Retire pack" : "Freeze pack"}
  danger={packPanel.pendingLifecycle === "retire"}
  busy={packPanel.view.acting !== null}
  command={packPanel.pendingLifecycle === "retire" ? packPanel.retireSpec : packPanel.freezeSpec}
  previewValues={{ pack_id: packPanel.selectedPack?.summary.pack_id ?? "" }}
  onConfirm={() => void packPanel.confirmLifecycle()}
  onCancel={() => (packPanel.pendingLifecycle = null)}
  testId="pack-lifecycle-confirm"
/>

<style>
  section {
    max-width: 80rem;
  }

  .action {
    display: inline-flex;
  }

  form,
  .signal-form,
  .register {
    border: 1px solid var(--line);
    border-radius: var(--radius-3);
    padding: var(--space-4);
    gap: var(--space-3);
  }

  button.active {
    border-color: var(--accent);
    color: var(--accent);
  }

  .link {
    background: transparent;
    border: none;
    padding: 0;
    color: var(--accent);
    font-family: var(--mono);
    cursor: pointer;
  }
</style>
