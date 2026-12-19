<script lang="ts">
  import { onMount } from "svelte";
  import { checkUpdates, formatBytes, getSettings, scanCleanTargets } from "../lib/api";
  import type { UpdateScan } from "../lib/types";

  let updateScan = $state<UpdateScan | null>(null);
  let cleanable = $state<number | null>(null);
  let loading = $state(false);

  onMount(async () => {
    loading = true;
    const [scan, settings] = await Promise.allSettled([checkUpdates(), getSettings()]);
    if (scan.status === "fulfilled") updateScan = scan.value;
    if (settings.status === "fulfilled") {
      try {
        const targets = await scanCleanTargets();
        cleanable = targets.reduce((sum, t) => sum + t.sizeBytes, 0);
      } catch {
        /* cleaner scan is optional here */
      }
    }
    loading = false;
  });
</script>

<h1>Dashboard</h1>
<p class="muted">One place to update what you have installed and clean what you don't need.</p>

<div class="grid">
  <div class="card">
    <h3>Winget engine</h3>
    <p class="muted">
      {#if updateScan === null}
        <span class="spinner"></span> checking…
      {:else if updateScan.wingetAvailable}
        <span style="color: var(--ok)">● detected</span> — updates will run through
        <code>winget</code>.
      {:else}
        <span style="color: var(--danger)">● not found</span> — install "App Installer" from the
        Microsoft Store.
      {/if}
    </p>
    {#if updateScan?.note}
      <p class="tiny">{updateScan.note}</p>
    {/if}
  </div>

  <div class="card">
    <h3>Reclaimable space</h3>
    <p class="muted">
      {#if cleanable === null}
        <span class="spinner"></span> scanning…
      {:else}
        <strong>{formatBytes(cleanable)}</strong> across temp folders and caches. See
        <em>Cleaner</em> for per-file control.
      {/if}
    </p>
  </div>

  <div class="card">
    <h3>How auto-clean works</h3>
    <p class="tiny">
      After every successful update, MS Util checks each app's retention policy
      (<strong>inherit</strong> → global default, <strong>keep all</strong>,
      <strong>keep last N</strong>, <strong>delete all</strong>) and removes superseded
      installers and old versions only when the policy allows it.
    </p>
  </div>
</div>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(280px, 1fr));
    gap: 14px;
    margin-top: 20px;
  }
  code {
    background: var(--bg-hover);
    padding: 1px 6px;
    border-radius: 4px;
  }
</style>
