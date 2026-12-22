/**
 * Controllers for the two research-artifact tabs.
 *
 * The pack controller owns filtering, registration, lifecycle confirmation,
 * and pack download; the signal controller owns the create form, signal list,
 * document reads, and signal download. The panel keeps the tab shell and
 * passes one shared download result state through both tabs.
 */

import { errorText } from "./api";
import { saveArtifact } from "./artifacts";
import {
  complete,
  effectiveValues,
  formFields,
  formPayload,
  initialValues,
  type FormValues,
} from "./optionForm";
import { downloadPack, type PackKind, type PackState } from "./packs";
import {
  create as registerPack,
  load as loadPacks,
  packs,
  transition as transitionPack,
} from "./packs.svelte";
import { byPackId } from "./recordOrder";
import { bytes } from "./runs";
import { requireCommand } from "./screens";
import { downloadSignal, type ArtifactRecord } from "./signals";
import {
  create as runSignalCreate,
  setLimit as setSignalLimit,
  signals,
} from "./signals.svelte";
import {
  mergeSignalInputs,
  signalInputsFromDocument,
  signalInputsFromRecord,
  type SignalInputValues,
} from "./SignalInputs.svelte";
import { optionLimit, optionText } from "./commandFilters";
import { downloadStem, type LifecycleAction, type PackRecordRow } from "./packsPanel";

/** One download result shared by the pack and signal detail views. */
export class PanelDownloadState {
  downloading = $state<string | null>(null);
  saved = $state<string | null>(null);
  downloadError = $state<string | null>(null);

  reset(): void {
    this.downloading = null;
    this.saved = null;
    this.downloadError = null;
  }
}

/** The pack-tab flow. */
export class PackPanelController {
  filters = $state<FormValues>({});
  selectedPackFile = $state<File | null>(null);
  registerOpen = $state(false);
  pendingLifecycle = $state<LifecycleAction | null>(null);

  readonly view = $derived(packs());
  readonly listSpec = requireCommand("pack.list");
  readonly createSpec = requireCommand("pack.create");
  readonly freezeSpec = requireCommand("pack.freeze");
  readonly retireSpec = requireCommand("pack.retire");
  readonly selectedPack = $derived(this.view.detail as PackRecordRow | null);
  readonly sortedPacks = $derived([...this.view.items].sort(byPackId));
  readonly selectedPackName = $derived(this.selectedPackFile?.name ?? null);
  readonly registerMessage = $derived(
    this.selectedPackFile === null
      ? "Select a pack JSON file first."
      : `Register ${this.selectedPackFile.name} (${bytes(this.selectedPackFile.size)})? The server validates the document and assigns the content id; registration does not validate, freeze, or retire it.`,
  );
  readonly lifecycleTitle = $derived(
    this.pendingLifecycle === "retire" ? "Retire pack" : "Freeze pack",
  );
  readonly lifecycleMessage = $derived(
    this.pendingLifecycle === "retire"
      ? `Retire ${this.packLabel(this.selectedPack)}? It will no longer be selectable for new signals. Its bytes stay available for provenance.`
      : `Freeze ${this.packLabel(this.selectedPack)}? Freezing is irreversible; a change is a new pack, not an edit to this one.`,
  );

  private readonly downloads: PanelDownloadState;

  constructor(downloads: PanelDownloadState) {
    this.downloads = downloads;
  }

  reset(): void {
    this.filters = {};
    this.selectedPackFile = null;
    this.registerOpen = false;
    this.pendingLifecycle = null;
  }

  packKind(values: FormValues): PackKind | undefined {
    return optionText(this.listSpec, values, "kind") as PackKind | undefined;
  }

  packState(values: FormValues): PackState | undefined {
    return optionText(this.listSpec, values, "state") as PackState | undefined;
  }

  async filterPacks(values: FormValues = this.filters): Promise<void> {
    const kind = this.packKind(values);
    const state = this.packState(values);
    await loadPacks({
      ...(kind === undefined ? {} : { kind }),
      ...(state === undefined ? {} : { state }),
    });
  }

  choosePack(event: Event): void {
    const input = event.currentTarget as HTMLInputElement;
    this.selectedPackFile = input.files?.[0] ?? null;
    // Keep the File object while allowing the same path to be chosen again.
    input.value = "";
  }

  async confirmRegister(): Promise<void> {
    const file = this.selectedPackFile;
    if (file === null) {
      return;
    }
    this.registerOpen = false;
    await registerPack(file);
    if (packs().error === null) {
      this.selectedPackFile = null;
    }
  }

  async validateSelected(): Promise<void> {
    const record = this.selectedPack;
    if (record !== null) {
      await transitionPack(record.summary.pack_id, "validate");
    }
  }

  requestLifecycle(action: LifecycleAction): void {
    if (this.selectedPack !== null) {
      this.pendingLifecycle = action;
    }
  }

  async confirmLifecycle(): Promise<void> {
    const action = this.pendingLifecycle;
    const record = this.selectedPack;
    this.pendingLifecycle = null;
    if (action === null || record === null) {
      return;
    }
    await transitionPack(record.summary.pack_id, action);
  }

  async downloadSelectedPack(record: PackRecordRow | null): Promise<void> {
    if (record === null) {
      return;
    }
    this.downloads.downloading = record.summary.pack_id;
    this.downloads.downloadError = null;
    this.downloads.saved = null;
    try {
      const body = await downloadPack(record);
      const name = `${downloadStem("pack", record.summary.pack_id)}.json`;
      saveArtifact(body, name);
      this.downloads.saved = name;
    } catch (error) {
      this.downloads.downloadError = errorText(error);
    } finally {
      this.downloads.downloading = null;
    }
  }

  packLabel(record: PackRecordRow | null): string {
    return record === null
      ? "this pack"
      : `${record.summary.name} ${record.summary.version}`;
  }
}

/** The signal-tab flow. */
export class SignalPanelController {
  filters = $state<FormValues>({});
  values = $state<FormValues>({});
  strategyPackId = $state("");
  signalId = $state("");
  rememberedSignals = $state<Record<string, SignalInputValues>>({});
  documentText = $state<Record<string, string>>({});
  documentInputs = $state<Record<string, SignalInputValues>>({});
  documentErrors = $state<Record<string, string | undefined>>({});
  documentError = $state<string | null>(null);
  readingSignals = $state<Record<string, boolean>>({});

  readonly view = $derived(signals());
  readonly listSpec = requireCommand("signal.list");
  readonly createSpec = requireCommand("signal.create");
  readonly fields = $derived(
    formFields(this.createSpec, ["model-artifact", "data-version", "config"]),
  );
  readonly defaults = $derived(initialValues(this.fields));
  readonly frozenPacks = $derived(
    packs().items.filter(
      (item) => item.kind === "strategy" && item.state === "frozen",
    ),
  );
  readonly selectedSignal = $derived(
    this.view.detail?.summary.artifact_id === this.view.selected
      ? this.view.detail
      : null,
  );
  readonly current = $derived(
    effectiveValues(this.fields, this.values, this.defaults),
  );
  readonly canCreateSignal = $derived(
    !this.view.unavailable &&
      !this.view.creating &&
      this.strategyPackId !== "" &&
      complete(this.fields, this.current),
  );
  readonly selectedSignalId = $derived(
    this.selectedSignal?.summary.artifact_id ?? null,
  );
  readonly selectedDocument = $derived(
    this.selectedSignalId === null ? null : (this.documentText[this.selectedSignalId] ?? null),
  );
  readonly selectedDocumentError = $derived(
    this.selectedSignalId === null ? null : (this.documentErrors[this.selectedSignalId] ?? null),
  );
  readonly selectedSignalInputs = $derived(
    this.selectedSignal === null ? {} : this.inputValues(this.selectedSignal),
  );

  private readonly downloads: PanelDownloadState;

  constructor(downloads: PanelDownloadState) {
    this.downloads = downloads;
  }

  reset(): void {
    this.filters = {};
    this.values = {};
    this.strategyPackId = "";
    this.signalId = "";
    this.rememberedSignals = {};
    this.documentText = {};
    this.documentInputs = {};
    this.documentErrors = {};
    this.documentError = null;
    this.readingSignals = {};
  }

  applySignalLimit(values: FormValues): void {
    setSignalLimit(optionLimit(this.listSpec, values));
  }

  async submitSignal(): Promise<void> {
    if (!this.canCreateSignal) {
      return;
    }
    const payload = formPayload(this.fields, this.current);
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
      strategy_pack_id: this.strategyPackId,
    });
    const created = signals().created;
    if (created !== null) {
      this.rememberedSignals = {
        ...this.rememberedSignals,
        [created.artifact.summary.artifact_id]: {
          model_artifact_id: modelArtifact.trim(),
          data_version: dataVersion.trim(),
          config_id: config.trim(),
          strategy_pack_id: this.strategyPackId,
        },
      };
    }
  }

  inputValues(record: ArtifactRecord): SignalInputValues {
    const id = record.summary.artifact_id;
    return mergeSignalInputs(
      signalInputsFromRecord(record),
      this.rememberedSignals[id] ?? null,
      this.documentInputs[id] ?? null,
    );
  }

  async readDocument(record: ArtifactRecord): Promise<void> {
    const id = record.summary.artifact_id;
    this.readingSignals = { ...this.readingSignals, [id]: true };
    this.documentErrors = { ...this.documentErrors, [id]: undefined };
    this.documentError = null;
    try {
      const body = await downloadSignal(record);
      const text = new TextDecoder().decode(body);
      this.documentText = { ...this.documentText, [id]: text };
      this.documentInputs = { ...this.documentInputs, [id]: signalInputsFromDocument(text) };
    } catch (failure) {
      const message = errorText(failure);
      this.documentErrors = { ...this.documentErrors, [id]: message };
      this.documentError = message;
    } finally {
      const next = { ...this.readingSignals };
      delete next[id];
      this.readingSignals = next;
    }
  }

  readingFor(record: ArtifactRecord): boolean {
    return this.readingSignals[record.summary.artifact_id] === true;
  }

  async downloadSelectedSignal(): Promise<void> {
    const record = this.selectedSignal;
    if (record === null) {
      return;
    }
    this.downloads.downloading = record.summary.artifact_id;
    this.downloads.downloadError = null;
    this.downloads.saved = null;
    try {
      const body = await downloadSignal(record);
      const name = `${downloadStem("signal", record.summary.artifact_id)}.json`;
      saveArtifact(body, name);
      this.downloads.saved = name;
    } catch (error) {
      this.downloads.downloadError = errorText(error);
    } finally {
      this.downloads.downloading = null;
    }
  }
}
