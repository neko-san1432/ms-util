<script lang="ts">
  import { cleanEntries, cleanSuggestedFiles, formatDate, formatBytes, scanCleanTargets, scanSuggestedFiles } from "../lib/api";
  import type { CleanReport, ScannedTarget, SuggestedFile } from "../lib/types";

  let targets = $state<ScannedTarget[]>([]);
  let excluded = $state<Set<string>>(new Set());
  let suggestions = $state<SuggestedFile[]>([]);
  let keptSuggestions = $state<Set<string>>(new Set());
  let scanning = $state(false);
  let cleaning = $state(false);
  let error = $state<string | null>(null);
  let report = $state<CleanReport | null>(null);
  let expanded = $state<string | null>(null);

  async function scan() {
    scanning = true;
    error = null;
    report = null;
    try {
      const [t, s] = await Promise.all([scanCleanTargets(), scanSuggestedFiles()]);
      targets = t;
      suggestions = s;
      keptSuggestions = new Set(s.map((f) => f.path));
    } catch (e) {
      error = String(e);
    } finally {
      scanning = false;
    }
  }

  function toggleExclude(target: ScannedTarget) {
    const next = new Set(excluded);
    if (next.has(target.id)) next.delete(target.id);
    else next.add(target.id);
    excluded = next;
  }

  function toggleKeep(path: string, set: Set<string>) {
    const next = new Set(set);
    if (next.has(path)) next.delete(path);
    else next.add(path);
    return next;
  }

  let selectedPaths = $derived(
    targets
      .filter((t) => !excluded.has(t.id))
      .flatMap((t) => t.entries.map((e) => e.path)),
  );
  let selectedSize = $derived(
    targets
      .filter((t) => !excluded.has(t.id))
      .reduce((sum, t) => sum + t.sizeBytes, 0),
  );

  async function cleanSelected() {
    cleaning = true;
    error = null;
    try {
      report = await cleanEntries(selectedPaths);
      await scan();
    } catch (e) {
      error = String(e);
    } finally {
      cleaning = false;
    }
  }

  async function cleanSuggested() {
    cleaning = true;
    error = null;
    const paths = suggestions.filter((f) => !keptSuggestions.has(f.path)).map((f) => f.path);
    try {
      report = await cleanSuggestedFiles(paths);
      await scan();
    } catch (e) {
      error = String(e);
    } finally {
      cleaning = false;
    }
  }
</script>

<div class="head">
  <h1>Cleaner</h1>
  <button class="primary" onclick={scan} disabled={scanning}>
    {scanning ? "Scanning…" : "Scan"}
  </button>
</div>

{#if error}<p class="err">{error}</p>{/if}
{#if report}
  <p class="ok">
    Freed {formatBytes(report.freedBytes)} ({report.removedCount} items)
    {#if report.failed.length}· {report.failed.length} failed (in use or protected){/if}
  </p>
{/if}

<p class="tiny">
  Scaffold note: deletion is permanent for now — Recycle-Bin support is on the roadmap. Uncheck
  anything you want to keep.
</p>

{#each targets as t (t.id)}
  <div class="card target">
    <div class="row">
      <input type="checkbox" checked={!excluded.has(t.id)} onchange={() => toggleExclude(t)} />
      <div class="info">
        <strong>{t.label}</strong>
        {#if t.requiresAdmin}<span class="badge admin">admin</span>{/if}
        <div class="tiny">{t.description}</div>
      </div>
      <span class="muted size">{formatBytes(t.sizeBytes)} · {t.fileCount} files</span>
      <button class="link" onclick={() => (expanded = expanded === t.id ? null : t.id)}>
        {expanded === t.id ? "hide" : "review"} items
      </button>
    </div>
    {#if expanded === t.id}
      <ul>
        {#each t.entries as e (e.path)}
          <li>
            <span title={e.path}>{e.path.split("\\").pop()}</span>
            <span class="tiny">{formatBytes(e.sizeBytes)} · {formatDate(e.modifiedMs)}</span>
          </li>
        {/each}
        {#if t.truncated}<li class="tiny">…and more (list truncated)</li>{/if}
      </ul>
    {/if}
  </div>
{/each}

{#if targets.length > 0}
  <div class="actions">
    <button class="primary" onclick={cleanSelected} disabled={cleaning || selectedPaths.length === 0}>
      {cleaning ? "Cleaning…" : `Clean selected (${formatBytes(selectedSize)})`}
    </button>
  </div>
{/if}

<h2>Suggested deletions</h2>
<p class="tiny">Old installers and big stale files found in your Downloads folder.</p>

<div class="card">
  {#if suggestions.length === 0}
    <p class="muted">Nothing suggested right now.</p>
  {:else}
    <ul>
      {#each suggestions as f (f.path)}
        <li>
          <input
            type="checkbox"
            checked={keptSuggestions.has(f.path)}
            onchange={() => (keptSuggestions = toggleKeep(f.path, keptSuggestions))}
            title="Check to KEEP this file"
          />
          <span title={f.path}>{f.path.split("\\").pop()}</span>
          <span class="tiny">{formatBytes(f.sizeBytes)} · {formatDate(f.modifiedMs)} · {f.reason}</span>
        </li>
      {/each}
    </ul>
    <button class="danger" onclick={cleanSuggested} disabled={cleaning}>
      Delete unchecked suggestions
    </button>
  {/if}
</div>

<style>
  .head { display: flex; justify-content: space-between; align-items: center; }
  .target { margin-bottom: 12px; padding: 14px 16px; }
  .row { display: flex; align-items: center; gap: 12px; }
  .info { flex: 1; }
  .size { white-space: nowrap; }
  .link {
    background: none; border: none; color: var(--accent);
    padding: 4px; font-size: 12.5px;
  }
  ul { list-style: none; margin: 12px 0 0; padding: 0 0 0 27px; max-height: 220px; overflow-y: auto; }
  li { display: flex; gap: 10px; align-items: center; padding: 4px 0; font-size: 13px; }
  li span:first-of-type { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .actions { margin: 16px 0 28px; }
  .err { color: var(--danger); }
  .ok { color: var(--ok); }
  h2 { margin-top: 28px; }
</style>
