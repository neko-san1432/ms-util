<script lang="ts">
  import { onMount } from "svelte";
  import { checkUpdates, getSettings, scanInstalledApps, setAppPolicy } from "../lib/api";
  import type { InstalledApp, RetentionMode } from "../lib/types";

  let apps = $state<InstalledApp[]>([]);
  let policies = $state<Record<string, RetentionMode>>({});
  let loading = $state(false);
  let error = $state<string | null>(null);
  let filter = $state("");

  const modes: { value: RetentionMode; label: string }[] = [
    { value: "inherit", label: "Inherit global default" },
    { value: "keep-all", label: "Keep all old versions" },
    { value: "keep-last", label: "Keep last 2 old versions" },
    { value: "delete-all", label: "Auto-delete old versions" },
  ];

  onMount(refresh);

  async function refresh() {
    loading = true;
    error = null;
    try {
      const [list, settings] = await Promise.all([scanInstalledApps(), getSettings()]);
      apps = list;
      policies = settings.appPolicies;
    } catch (e) {
      error = String(e);
    } finally {
      loading = false;
    }
  }

  async function changePolicy(app: InstalledApp, ev: Event) {
    const mode = (ev.currentTarget as HTMLSelectElement).value as RetentionMode;
    try {
      const settings = await setAppPolicy(app.id, mode, mode === "keep-last" ? 2 : null);
      policies = settings.appPolicies;
    } catch (e) {
      error = String(e);
    }
  }

  $effect(() => {
    // Update candidates will be wired to winget in the next milestone;
    // surface engine availability early so the UI doesn't lie.
    void checkUpdates();
  });

  let visible = $derived(
    apps.filter((a) => a.name.toLowerCase().includes(filter.toLowerCase())),
  );
</script>

<div class="head">
  <h1>Apps &amp; Updates</h1>
  <button class="primary" onclick={refresh} disabled={loading}>
    {loading ? "Scanning…" : "Scan installed apps"}
  </button>
</div>

{#if error}
  <p class="err">{error}</p>
{/if}

<input class="search" placeholder="Filter by name…" bind:value={filter} />

<div class="card table">
  {#if apps.length === 0}
    <p class="muted">
      {loading ? "Reading the registry…" : "No apps yet — hit “Scan installed apps”."}
    </p>
  {:else}
    <table>
      <thead>
        <tr>
          <th>Name</th>
          <th>Version</th>
          <th>Publisher</th>
          <th>Old versions after update</th>
        </tr>
      </thead>
      <tbody>
        {#each visible as app (app.id)}
          <tr>
            <td>{app.name}</td>
            <td class="muted">{app.version ?? "?"}</td>
            <td class="muted">{app.publisher ?? "—"}</td>
            <td>
              <select
                value={policies[app.id] ?? "inherit"}
                onchange={(e) => changePolicy(app, e)}
              >
                {#each modes as m (m.value)}
                  <option value={m.value}>{m.label}</option>
                {/each}
              </select>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p class="tiny">
      {visible.length} of {apps.length} apps · one-click updates and per-app auto-clean land with
      the winget integration.
    </p>
  {/if}
</div>

<style>
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .search {
    margin: 16px 0;
    width: 280px;
    background: var(--bg-panel);
    border: 1px solid var(--border);
    border-radius: 8px;
    color: var(--text);
    padding: 8px 12px;
    font-family: var(--font);
  }
  table {
    width: 100%;
    border-collapse: collapse;
  }
  th {
    text-align: left;
    font-size: 12px;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--text-faint);
    padding: 6px 10px;
    border-bottom: 1px solid var(--border);
  }
  td {
    padding: 8px 10px;
    border-bottom: 1px solid var(--border);
  }
  .err {
    color: var(--danger);
  }
</style>
