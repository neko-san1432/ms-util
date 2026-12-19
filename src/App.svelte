<script lang="ts">
  import Dashboard from "./pages/Dashboard.svelte";
  import Apps from "./pages/Apps.svelte";
  import Cleaner from "./pages/Cleaner.svelte";
  import SettingsPage from "./pages/Settings.svelte";

  type Page = "dashboard" | "apps" | "cleaner" | "settings";

  let page = $state<Page>("dashboard");

  const nav: { id: Page; label: string; icon: string }[] = [
    { id: "dashboard", label: "Dashboard", icon: "M3 13h8V3H3v10zm0 8h8v-6H3v6zm10 0h8V11h-8v10zm0-18v6h8V3h-8z" },
    { id: "apps", label: "Apps & Updates", icon: "M12 2a10 10 0 1 0 10 10A10 10 0 0 0 12 2zm1 15h-2v-2h2zm0-4h-2V7h2z" },
    { id: "cleaner", label: "Cleaner", icon: "M16 11h-1V3a3 3 0 0 0-6 0v8H8a3 3 0 0 0-3 3v7h14v-7a3 3 0 0 0-3-3z" },
    { id: "settings", label: "Settings", icon: "M19.4 13a7.9 7.9 0 0 0 0-2l2.1-1.6-2-3.5-2.5 1a8 8 0 0 0-1.7-1L14.9 3h-4l-.4 2.9a8 8 0 0 0-1.7 1l-2.5-1-2 3.5L6.4 11a7.9 7.9 0 0 0 0 2l-2.1 1.6 2 3.5 2.5-1a8 8 0 0 0 1.7 1l.4 2.9h4l.4-2.9a8 8 0 0 0 1.7-1l2.5 1 2-3.5z" },
  ];
</script>

<div class="shell">
  <aside>
    <div class="brand">
      <div class="logo"></div>
      <span>MS Util</span>
    </div>
    <nav>
      {#each nav as item (item.id)}
        <button class="nav-item" class:active={page === item.id} onclick={() => (page = item.id)}>
          <svg viewBox="0 0 24 24" width="16" height="16" fill="currentColor">
            <path d={item.icon} />
          </svg>
          {item.label}
        </button>
      {/each}
    </nav>
    <div class="tiny footnote">scaffold v0.1.0</div>
  </aside>

  <main>
    {#if page === "dashboard"}
      <Dashboard />
    {:else if page === "apps"}
      <Apps />
    {:else if page === "cleaner"}
      <Cleaner />
    {:else}
      <SettingsPage />
    {/if}
  </main>
</div>

<style>
  .shell {
    display: flex;
    height: 100vh;
  }

  aside {
    width: 220px;
    flex-shrink: 0;
    background: var(--bg-panel);
    border-right: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    padding: 16px 10px;
  }

  .brand {
    display: flex;
    align-items: center;
    gap: 10px;
    font-weight: 700;
    font-size: 15px;
    padding: 4px 10px 18px;
  }

  .logo {
    width: 22px;
    height: 22px;
    border-radius: 6px;
    background: linear-gradient(135deg, #0d1117, #18202c);
    border: 1px solid var(--accent);
    box-shadow: inset 0 0 6px var(--accent-dim);
  }

  nav {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 10px;
    text-align: left;
    background: transparent;
    border: none;
    border-radius: 8px;
    padding: 10px 12px;
    color: var(--text-dim);
  }

  .nav-item:hover {
    background: var(--bg-hover);
    color: var(--text);
  }

  .nav-item.active {
    background: var(--accent-dim);
    color: var(--accent);
  }

  .footnote {
    margin-top: auto;
    padding: 10px;
  }

  main {
    flex: 1;
    overflow-y: auto;
    padding: 28px 32px;
  }
</style>
