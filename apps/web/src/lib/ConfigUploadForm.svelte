<script lang="ts">
  /**
   * The config-bundle upload form.
   *
   * It owns the local file list, name, upload call, and profile-scope guard;
   * the panel supplies the contract test id on the form element.
   */
  import type { HTMLAttributes } from "svelte/elements";
  import { call, errorText } from "./api";
  import { configUploadName } from "./configUpload";
  import CommandPreview from "./CommandPreview.svelte";
  import { connection } from "./connection.svelte";
  import { canMutate } from "./connection";
  import { load } from "./configs.svelte";
  import { profiles } from "./profiles.svelte";
  import { scopeRevision } from "./profileScope.svelte";
  import { requireCommand } from "./screens";
  import type { ConfigSummary } from "./types";

  let { ...rest }: HTMLAttributes<HTMLFormElement> = $props();

  const configUploadSpec = requireCommand("config.upload");
  const link = $derived(connection());
  const mutable = $derived(canMutate(link.state));
  let uploadName = $state("");
  let uploadFiles = $state<FileList | null>(null);
  let uploading = $state(false);
  let uploadError = $state<string | null>(null);
  let seenProfile = $state<string | null>(null);
  let seenRevision = $state(scopeRevision());
  let scopeGeneration = $state(0);

  $effect(() => {
    const profile = profiles().active;
    const revision = scopeRevision();
    if (profile === seenProfile && revision === seenRevision) {
      return;
    }
    seenProfile = profile;
    seenRevision = revision;
    scopeGeneration += 1;
    uploadName = "";
    uploadFiles = null;
    uploading = false;
    uploadError = null;
  });

  async function upload(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (!mutable) {
      return;
    }
    const at = scopeGeneration;
    const files = uploadFiles === null ? [] : Array.from(uploadFiles);
    if (files.length === 0) {
      uploadError = "Select the config bundle files.";
      return;
    }
    const name = configUploadName(uploadName, files);
    const selected: Record<string, string> = {};
    for (const file of files) {
      const relative = (file as File & { webkitRelativePath?: string }).webkitRelativePath || file.name;
      selected[relative] = await file.text();
    }
    if (at !== scopeGeneration) {
      return;
    }
    // A directory picker prefixes every path with the selected folder. The
    // bundle root is the directory that holds run.json, so strip exactly that
    // prefix and keep every path below it relative to the bundle.
    const runKeys = Object.keys(selected).filter(
      (key) => key === "run.json" || key.endsWith("/run.json"),
    );
    if (runKeys.length !== 1) {
      uploadError = "A bundle must contain run.json.";
      return;
    }
    const runKey = runKeys[0]!;
    const prefix = runKey.slice(0, -"run.json".length);
    const map: Record<string, string> = {};
    for (const [key, body] of Object.entries(selected)) {
      if (prefix === "" || key.startsWith(prefix)) {
        map[key.slice(prefix.length)] = body;
      }
    }
    if (map["run.json"] === undefined) {
      uploadError = "A bundle must contain run.json.";
      return;
    }
    uploading = true;
    uploadError = null;
    try {
      await call<ConfigSummary>("/catalog/configs", {
        method: "POST",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ name, files: map }),
      });
      if (at !== scopeGeneration) {
        return;
      }
      await load();
      if (at !== scopeGeneration) {
        return;
      }
      uploadName = "";
      uploadFiles = null;
      const input = document.getElementById("config-upload-files") as HTMLInputElement | null;
      if (input !== null) input.value = "";
    } catch (failure) {
      if (at === scopeGeneration) {
        uploadError = errorText(failure);
      }
    } finally {
      if (at === scopeGeneration) {
        uploading = false;
      }
    }
  }

  // The native picker needs both spellings to be recognised across browsers;
  // `directory` has no Svelte type, so the action writes it on the element.
  function directoryInput(node: HTMLInputElement): { destroy: () => void } {
    node.setAttribute("webkitdirectory", "");
    node.setAttribute("directory", "");
    return {
      destroy: () => {
        node.removeAttribute("directory");
      },
    };
  }
</script>

<form class="upload" {...rest} onsubmit={(event) => void upload(event)}>
  <div class="row">
    <h3>Upload config bundle</h3>
    <span class="muted small">
      All files, including run.json, are sent as a relative-path map. Choose a
      directory to keep nested paths.
    </span>
  </div>
  <div class="row">
    <label class="row">
      <span class="muted small">Name</span>
      <input bind:value={uploadName} placeholder="config name" aria-label="Config name" />
    </label>
    <label class="row">
      <span class="muted small">Files</span>
      <input
        id="config-upload-files"
        type="file"
        multiple
        aria-label="Config bundle files"
        onchange={(event) => (uploadFiles = (event.currentTarget as HTMLInputElement).files)}
      />
    </label>
    <label class="row">
      <span class="muted small">or a directory</span>
      <input
        id="config-upload-directory"
        type="file"
        multiple
        webkitdirectory
        use:directoryInput
        aria-label="Config bundle directory"
        onchange={(event) => (uploadFiles = (event.currentTarget as HTMLInputElement).files)}
      />
    </label>
    <button type="submit" disabled={uploading || !mutable}>{uploading ? "Uploading…" : "Upload"}</button>
  </div>
  <CommandPreview
    command={configUploadSpec}
    values={{ directory: "", name: uploadName.trim() }}
    collapsible
  />
  {#if uploadError}<div class="notice error" role="alert">{uploadError}</div>{/if}
</form>

<style>
  .upload input {
    min-width: 18rem;
  }
</style>
