<script lang="ts">
  import { onMount } from "svelte";
  import { errorText } from "./api";
  import ActionButton from "./ActionButton.svelte";
  import { saveArtifact } from "./artifacts";
  import { optionLimit, optionText } from "./commandFilters";
  import { VIEWS } from "./generated/contract";
  import OptionForm from "./OptionForm.svelte";
  import OptionsBar from "./OptionsBar.svelte";
  import {
    complete,
    effectiveValues,
    formFields,
    formPayload,
    initialValues,
    type FormValues,
  } from "./optionForm";
  import {
    downloadPack,
    type PackKind,
    type PackRecord,
    type PackState,
    type PackSummary,
  } from "./packs";
  import {
    create as registerPack,
    load as loadPacks,
    packs,
    select as selectPack,
    transition as transitionPack,
  } from "./packs.svelte";
  import RawJson from "./RawJson.svelte";
  import RecordDetail from "./RecordDetail.svelte";
  import RecordTable from "./RecordTable.svelte";
  import type { Formatters, Labels } from "./recordView";
  import { recordId } from "./router.svelte";
  import { bytes, shortId, submitted } from "./runs";
  import { requireCommand } from "./screens";
  import { downloadSignal } from "./signals";
  import {
    create as runSignalCreate,
    load as loadSignals,
    select as selectSignal,
    setLimit as setSignalLimit,
    signals,
  } from "./signals.svelte";

  type Tab = "packs" | "signals";
  type PackRecordRow = PackRecord & { allowed_actions?: readonly string[] };

  const packView = $derived(packs());
  const signalView = $derived(signals());
  const packListSpec = requireCommand("pack.list");
  const signalListSpec = requireCommand("signal.list");
  const signalCreateSpec = requireCommand("signal.create");
  const signalCreateFields = $derived(
    formFields(signalCreateSpec, ["model-artifact", "data-version", "config"]),
  );
  const signalCreateDefaults = $derived(initialValues(signalCreateFields));
  const frozenPacks = $derived(
    packView.items.filter(
      (item) => item.kind === "strategy" && item.state === "frozen",
    ),
  );
  const selectedPack = $derived(
    packView.detail as PackRecordRow | null,
  );
  const selectedSignal = $derived(
    signalView.detail?.summary.artifact_id === signalView.selected
      ? signalView.detail
      : null,
  );

  let tab = $state<Tab>("packs");
  let packFilters = $state<FormValues>({});
  let signalFilters = $state<FormValues>({});
  let signalValues = $state<FormValues>({});
  let strategyPackId = $state("");
  let downloadedFile = $state<string | null>(null);
  let downloading = $state<string | null>(null);
  let saved = $state<string | null>(null);
  let downloadError = $state<string | null>(null);
  let signalId = $state("");

  const signalCurrent = $derived(
    effectiveValues(signalCreateFields, signalValues, signalCreateDefaults),
  );
  const canCreateSignal = $derived(
    !signalView.unavailable &&
      !signalView.creating &&
      strategyPackId !== "" &&
      complete(signalCreateFields, signalCurrent),
  );

  const packLabels: Labels = {
    pack_id: "Pack",
    kind: "Kind",
    state: "State",
    name: "Name",
    version: "Version",
    owner: "Owner",
    bytes: "Bytes",
    created_at: "Created (UTC)",
    validated_at: "Validated (UTC)",
    frozen_at: "Frozen (UTC)",
    retired_at: "Retired (UTC)",
    allowed_actions: "Allowed actions",
  };

  const packFormatters: Formatters = {
    pack_id: (value) => shortId(String(value)),
    bytes: (value) => bytes(Number(value)),
    created_at: (value) => submitted(String(value)),
    validated_at: (value) =>
      value === null || value === undefined ? "none" : submitted(String(value)),
    frozen_at: (value) =>
      value === null || value === undefined ? "none" : submitted(String(value)),
    retired_at: (value) =>
      value === null || value === undefined ? "none" : submitted(String(value)),
  };

  const packDetailLabels: Labels = {
    summary: "Summary",
    "summary.pack_id": "Pack id",
    "summary.kind": "Kind",
    "summary.state": "State",
    "summary.name": "Name",
    "summary.version": "Version",
    "summary.owner": "Owner",
    "summary.bytes": "Bytes",
    "summary.created_at": "Created (UTC)",
    "summary.validated_at": "Validated (UTC)",
    "summary.frozen_at": "Frozen (UTC)",
    "summary.retired_at": "Retired (UTC)",
    "summary.allowed_actions": "Allowed actions",
    object_key: "Object key",
    sha256: "SHA-256",
    validations: "Validations",
    validator: "Validator",
    valid: "Valid",
    message: "Message",
    created_at: "Created (UTC)",
    events: "Lifecycle events",
    from: "From",
    to: "To",
    action: "Action",
    reason: "Reason",
    allowed_actions: "Allowed actions",
  };

  const packDetailFormatters: Formatters = {
    "summary.pack_id": (value) => String(value),
    "summary.bytes": (value) => bytes(Number(value)),
    "summary.created_at": (value) => submitted(String(value)),
    "summary.validated_at": (value) =>
      value === null || value === undefined ? "none" : submitted(String(value)),
    "summary.frozen_at": (value) =>
      value === null || value === undefined ? "none" : submitted(String(value)),
    "summary.retired_at": (value) =>
      value === null || value === undefined ? "none" : submitted(String(value)),
    valid: (value) => (value === true ? "yes" : "no"),
    message: (value) => (value === null || value === undefined ? "none" : String(value)),
    reason: (value) => (value === null || value === undefined ? "none" : String(value)),
    from: (value) => (value === null || value === undefined ? "—" : String(value)),
    created_at: (value) => submitted(String(value)),
  };

  const signalLabels: Labels = {
    artifact_id: "Signal",
    kind: "Kind",
    bytes: "Bytes",
    created_at: "Created (UTC)",
  };

  const signalFormatters: Formatters = {
    artifact_id: (value) => shortId(String(value)),
    bytes: (value) => bytes(Number(value)),
    created_at: (value) => submitted(String(value)),
  };

  const signalDetailLabels: Labels = {
    summary: "Summary",
    "summary.artifact_id": "Signal id",
    "summary.kind": "Kind",
    "summary.bytes": "Bytes",
    "summary.created_at": "Created (UTC)",
    object_key: "Object key",
    sha256: "SHA-256",
  };

  const signalDetailFormatters: Formatters = {
    "summary.artifact_id": (value) => String(value),
    "summary.bytes": (value) => bytes(Number(value)),
    "summary.created_at": (value) => submitted(String(value)),
  };

  onMount(() => {
    const id = recordId();
    if (id !== null) void selectPack(id);
    void loadPacks();
    void loadSignals();
  });

  function packKind(values: FormValues): PackKind | undefined {
    return optionText(packListSpec, values, "kind") as PackKind | undefined;
  }

  function packState(values: FormValues): PackState | undefined {
    return optionText(packListSpec, values, "state") as PackState | undefined;
  }

  async function filterPacks(values: FormValues = packFilters): Promise<void> {
    const kind = packKind(values);
    const state = packState(values);
    await loadPacks({
      ...(kind === undefined ? {} : { kind }),
      ...(state === undefined ? {} : { state }),
    });
  }

  function applySignalLimit(values: FormValues): void {
    setSignalLimit(optionLimit(signalListSpec, values));
  }

  async function uploadPack(event: Event): Promise<void> {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (file === undefined) {
      return;
    }
    downloadedFile = file.name;
    await registerPack(file);
    input.value = "";
    downloadedFile = null;
  }

  async function downloadSelectedPack(record: PackRecordRow): Promise<void> {
    downloading = record.summary.pack_id;
    downloadError = null;
    saved = null;
    try {
      const body = await downloadPack(record);
      const name = `${shortId(record.summary.pack_id)}.json`;
      saveArtifact(body, name);
      saved = name;
    } catch (error) {
      downloadError = errorText(error);
    } finally {
      downloading = null;
    }
  }

  async function downloadSelectedSignal(): Promise<void> {
    const record = selectedSignal;
    if (record === null) {
      return;
    }
    downloading = record.summary.artifact_id;
    downloadError = null;
    saved = null;
    try {
      const body = await downloadSignal(record);
      const name = `${shortId(record.summary.artifact_id)}.json`;
      saveArtifact(body, name);
      saved = name;
    } catch (error) {
      downloadError = errorText(error);
    } finally {
      downloading = null;
    }
  }

  async function submitSignal(): Promise<void> {
    if (!canCreateSignal) {
      return;
    }
    const payload = formPayload(signalCreateFields, signalCurrent);
    const modelArtifact = payload.options["model-artifact"];
    const dataVersion = payload.options["data-version"];
    const config = payload.options.config;
    if (
      typeof modelArtifact !== "string" ||
      typeof dataVersion !== "string" ||
      typeof config !== "string"
    ) {
      return;
    }
    await runSignalCreate({
      model_artifact_id: modelArtifact.trim(),
      data_version: dataVersion.trim(),
      config_id: config.trim(),
      strategy_pack_id: strategyPackId,
    });
  }
</script>

<section class="stack">
  <div class="row">
    <h2>Research artifacts</h2>
    <span class="badge">packs are definitions · not evidence</span>
    <span class="badge">signals are computed alpha · not evidence</span>
  </div>

  <div class="row" role="tablist" aria-label="Research artifact tabs">
    <button
      role="tab"
      aria-selected={tab === "packs"}
      class:active={tab === "packs"}
      onclick={() => (tab = "packs")}
    >
      Packs
    </button>
    <button
      role="tab"
      aria-selected={tab === "signals"}
      class:active={tab === "signals"}
      onclick={() => (tab = "signals")}
    >
      Signals
    </button>
  </div>

  {#if tab === "packs"}
    <p class="muted small">
      A pack is an immutable definition. Freeze is a human decision backed by a
      Quant Validator record; a change is a new pack.
    </p>

    <div class="row">
      <OptionsBar
        command={packListSpec}
        bind:values={packFilters}
        busy={packView.loading}
        prefix="Pack"
        onChange={(values) => void filterPacks(values)}
      />
      <label class="create">
        <span>Register pack</span>
        <input
          type="file"
          accept="application/json,.json"
          data-testid="pack-create"
          data-field="pack.json"
          data-value={JSON.stringify(downloadedFile)}
          onchange={(event) => void uploadPack(event)}
          disabled={packView.acting !== null}
        />
      </label>
      <button onclick={() => void loadPacks()} disabled={packView.loading}>Refresh</button>
    </div>

    {#if packView.error}
      <div class="notice error" role="alert">{packView.error}</div>
    {/if}
    {#if packView.created}
      <div class="notice small" data-testid="pack-created">
        Registered {shortId(packView.created.summary.pack_id)} in state
        {packView.created.summary.state}.
      </div>
    {/if}

    {#if packView.loading && packView.items.length === 0}
      <div class="notice">Loading packs…</div>
    {:else if packView.items.length === 0}
      <div class="notice">No packs. Register one above.</div>
    {:else}
      <div data-testid="packs-table" aria-busy={packView.loading}>
        <RecordTable
          view={VIEWS.PackSummary}
          rows={packView.items}
          labels={packLabels}
          formatters={packFormatters}
          rowKey={(row) => (row as PackSummary).pack_id}
        >
          {#snippet actions(row)}
            {@const item = row as PackSummary}
            <button
              class="link"
              aria-label={`Open pack ${item.pack_id}`}
              onclick={() => void selectPack(item.pack_id)}
            >
              Open
            </button>
          {/snippet}
        </RecordTable>
      </div>
    {/if}

    {#if packView.detailLoading}
      <div class="notice">Loading pack…</div>
    {:else if selectedPack}
      <div class="stack" data-testid="pack-detail">
        <div class="row">
          <h3>Pack detail</h3>
          <span class="badge">definition · not evidence</span>
        </div>
        <RecordDetail
          view={VIEWS.PackRecord}
          value={selectedPack}
          labels={packDetailLabels}
          formatters={packDetailFormatters}
          testIds={{ validations: "pack-validations", events: "pack-events" }}
        />
        <div class="row">
          <span class="action" data-testid="pack-validate">
            <ActionButton
              record={selectedPack}
              action="validate"
              disabled={packView.acting !== null}
              onAction={() => void transitionPack(selectedPack.summary.pack_id, "validate")}
            />
          </span>
          <span class="action" data-testid="pack-freeze">
            <ActionButton
              record={selectedPack}
              action="freeze"
              disabled={packView.acting !== null}
              onAction={() => void transitionPack(selectedPack.summary.pack_id, "freeze")}
            />
          </span>
          <span class="action" data-testid="pack-retire">
            <ActionButton
              record={selectedPack}
              action="retire"
              disabled={packView.acting !== null}
              onAction={() => void transitionPack(selectedPack.summary.pack_id, "retire")}
            />
          </span>
          <span class="action" data-testid="pack-fetch">
            <ActionButton
              record={selectedPack}
              action="fetch"
              label="Download"
              disabled={downloading !== null}
              onAction={() => void downloadSelectedPack(selectedPack)}
            />
          </span>
        </div>
        {#if saved}
          <div class="notice small">{saved} matched the record and was saved.</div>
        {/if}
        {#if downloadError}
          <div class="notice error" role="alert">{downloadError}</div>
        {/if}
        <RawJson value={selectedPack} label="Raw pack record" testId="pack-raw" />
      </div>
    {/if}
  {:else}
    <p class="muted small">
      A signal is computed alpha for one frozen model artifact and one frozen
      signal-mode strategy pack. The list is metadata only; the download is the
      document.
    </p>

    <div class="row filters">
      <OptionsBar
        command={signalListSpec}
        only={["limit"]}
        bind:values={signalFilters}
        busy={signalView.loading}
        prefix="Signal"
        testIds={{ limit: "signal-limit" }}
        onChange={applySignalLimit}
      />
      <span class="muted small">The server default is 50; the shell sends `--limit`.</span>
    </div>

    <div class="stack signal-form">
      <div class="row">
        <OptionForm
          command={signalCreateSpec}
          only={["model-artifact", "data-version", "config"]}
          bind:value={signalValues}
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
          disabled={!canCreateSignal}
          onSubmit={() => void submitSignal()}
        />
        <label>
          Strategy pack
          <select bind:value={strategyPackId} data-field="strategy-pack" data-value={JSON.stringify(strategyPackId)}>
            <option value="">select a frozen strategy pack</option>
            {#each frozenPacks as item (item.pack_id)}
              <option value={item.pack_id}>{item.name} {item.version}</option>
            {/each}
          </select>
        </label>
        <button
          type="button"
          data-testid="signal-create"
          disabled={!canCreateSignal}
          onclick={() => void submitSignal()}
        >{signalView.creating ? "Computing…" : "Create signal"}</button>
      </div>
      {#if frozenPacks.length === 0}
        <div class="notice small">Freeze a strategy pack before creating a signal.</div>
      {/if}
    </div>

    {#if signalView.error}
      <div class="notice error" role="status">{signalView.error}</div>
    {/if}
    {#if signalView.created}
      <div class="notice small" data-testid="signal-created">
        Created {shortId(signalView.created.artifact.summary.artifact_id)} with
        {bytes(signalView.created.artifact.summary.bytes)}.
      </div>
    {/if}

    <form class="row" onsubmit={(event) => { event.preventDefault(); if (signalId.trim() !== "") void selectSignal(signalId.trim()); }}>
      <input bind:value={signalId} placeholder="Open signal by id" aria-label="Open signal by id" spellcheck="false" class="mono" />
      <button type="submit" disabled={signalId.trim() === ""}>Open signal</button>
    </form>

    {#if signalView.loading && signalView.items.length === 0}
      <div class="notice">Loading signals…</div>
    {:else if signalView.items.length === 0}
      <div class="notice">No signals. Create one above.</div>
    {:else}
      <div data-testid="signal-table" aria-busy={signalView.loading}>
        <RecordTable
          view={VIEWS.ArtifactSummary}
          rows={signalView.items.map((item) => item.summary)}
          labels={signalLabels}
          formatters={signalFormatters}
          rowKey={(row) => (row as { artifact_id: string }).artifact_id}
        >
          {#snippet actions(row)}
            {@const item = row as { artifact_id: string }}
            <button
              class="link"
              aria-label={`Open signal ${item.artifact_id}`}
              onclick={() => void selectSignal(item.artifact_id)}
            >
              Open
            </button>
          {/snippet}
        </RecordTable>
      </div>
    {/if}

    {#if signalView.detailLoading}
      <div class="notice">Loading signal…</div>
    {:else if selectedSignal}
      <div class="stack" data-testid="signal-detail">
        <div class="row">
          <h3>Signal detail</h3>
          <span class="badge">computed alpha · not evidence</span>
        </div>
        <RecordDetail
          view={VIEWS.ArtifactRecord}
          value={selectedSignal}
          labels={signalDetailLabels}
          formatters={signalDetailFormatters}
        />
        <div class="row">
          <button
            data-testid="signal-fetch"
            onclick={() => void downloadSelectedSignal()}
            disabled={downloading !== null}
          >Download</button>
        </div>
        {#if saved}
          <div class="notice small">{saved} matched the record and was saved.</div>
        {/if}
        {#if downloadError}
          <div class="notice error" role="alert">{downloadError}</div>
        {/if}
        <RawJson value={selectedSignal} label="Raw signal record" testId="signal-raw" />
      </div>
    {/if}
  {/if}
</section>

<style>
  section {
    max-width: 80rem;
  }

  .create {
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
  }

  .action {
    display: inline-flex;
  }

  form,
  .signal-form {
    border: 1px solid var(--line);
    border-radius: 10px;
    padding: 0.8rem;
    gap: 0.6rem;
  }

  .link {
    background: transparent;
    border: none;
    padding: 0;
    color: var(--accent);
    font-family: var(--mono);
    cursor: pointer;
  }

  button.active {
    border-color: var(--accent);
    color: var(--accent);
  }
</style>
