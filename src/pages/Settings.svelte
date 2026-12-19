<script lang="ts">
  import { onMount } from "svelte";
  import { getSettings, setGlobalSettings } from "../lib/api";
  import type { Settings as SettingsData } from "../lib/types";

  let settings = $state<SettingsData | null>(null);
  let saving = $state(false);
  let error = $state<string | null>(null);

  onMount(async () => {
    try {
      settings = await getSettings();
    } catch (e) {
      error = String(e);
    }
  });

  async function toggle(key: "autoCleanAfterUpdate" | "defaultRetainOldVersions", ev: Event) {
    if (!settings) return;
    saving = true;
    const checked = (ev.currentTarget as HTMLInputElement).checked;
    try {
      settings = await setGlobalSettings(
        key === "autoCleanAfterUpdate" ? checked : settings.autoCleanAfterUpdate,
        key === "defaultRetainOldVersions" ? checked : settings.defaultRetainOldVersions,
      );
    } catch (e) {
      error = String(e);
    } finally {
      saving = false;
    }
  }
</script>

<h1>Settings</h1>

{#if error}<p class="err">{error}</p>{/if}

{#if settings}
  <div class="card">
    <label>
      <div>
        <strong>Auto-clean after updates</strong>
        <div class="tiny">
          Run the post-update cleaner automatically once an update finishes successfully.
        </div>
      </div>
      <input
        type="checkbox"
        checked={settings.autoCleanAfterUpdate}
        onchange={(e) => toggle("autoCleanAfterUpdate", e)}
        disabled={saving}
      />
    </label>

    <label>
      <div>
        <strong>Default: retain old versions</strong>
        <div class="tiny">
          Global fallback used by apps whose per-app policy is set to “Inherit”. Off = old versions
          are deleted after updates; on = old versions are kept.
        </div>
      </div>
      <input
        type="checkbox"
        checked={settings.defaultRetainOldVersions}
        onchange={(e) => toggle("defaultRetainOldVersions", e)}
        disabled={saving}
      />
    </label>
  </div>

  <div class="card">
    <strong>Cleaner exclusions</strong>
    <p class="tiny">
      Paths that should never be touched by the cleaner, one per line. Editing lands in the next
      milestone — for now they live in the settings file below.
    </p>
  </div>

  <p class="tiny">Stored at %APPDATA%\ms-util\settings.json</p>
{:else}
  <p class="muted"><span class="spinner"></span> loading…</p>
{/if}

<style>
  .card { margin-bottom: 14px; }
  label {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 24px;
    padding: 10px 0;
  }
  label + label { border-top: 1px solid var(--border); }
  .err { color: var(--danger); }
</style>
