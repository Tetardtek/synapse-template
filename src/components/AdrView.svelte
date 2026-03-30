<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  interface Props { brainPath: string; onBack: () => void; focusAdr?: string }
  let { brainPath, onBack, focusAdr }: Props = $props();

  interface Adr { filename: string; title: string; status: string; scope: string; date: string; source: string }

  let adrs: Adr[] = $state([]);
  let statusFilter = $state("all");
  let scopeFilter = $state("all");
  let expandedAdr: string | null = $state(null);
  let adrContent = $state("");
  let loadingContent = $state(false);

  async function load() {
    try {
      adrs = await invoke("get_adrs", { brainPath });
      // Auto-expand if navigated to a specific ADR
      if (focusAdr) {
        const match = adrs.find(a => a.filename === focusAdr || a.filename.includes(focusAdr));
        if (match) toggleExpand(match.filename);
      }
    } catch {}
  }
  load();

  let scopes = $derived([...new Set(adrs.map(a => a.scope).filter(Boolean))].sort());
  let statuses = $derived([...new Set(adrs.map(a => a.status).filter(Boolean))].sort());

  let filtered = $derived.by(() => {
    let result = [...adrs];
    if (statusFilter !== "all") result = result.filter(a => a.status === statusFilter);
    if (scopeFilter !== "all") result = result.filter(a => a.scope === scopeFilter);
    return result;
  });

  async function toggleExpand(filename: string) {
    if (expandedAdr === filename) {
      expandedAdr = null;
      adrContent = "";
      return;
    }
    expandedAdr = filename;
    loadingContent = true;
    try {
      adrContent = await invoke("read_adr_content", { brainPath, filename });
    } catch {
      adrContent = "";
    }
    loadingContent = false;
  }

  const STATUS_COLORS: Record<string, string> = {
    accepted: "var(--accent-green)",
    identified: "var(--accent-yellow)",
    proposed: "var(--accent-cyan)",
    deprecated: "var(--text-muted)",
    superseded: "var(--text-muted)",
  };

  function statusColor(status: string): string {
    return STATUS_COLORS[status.toLowerCase()] || "var(--accent-cyan)";
  }

  const SCOPE_ICONS: Record<string, string> = {
    kernel: "⚙️",
    infra: "🏗️",
    product: "🎨",
    agent: "🧠",
    security: "🔒",
    distribution: "📦",
    brain: "🧠",
  };

  function scopeIcon(scope: string): string {
    return SCOPE_ICONS[scope] || "📋";
  }
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>← Dashboard</button>
    <h2>📋 Decisions</h2>
    <span class="total">{filtered.length}/{adrs.length}</span>
  </div>

  <!-- Filters -->
  <div class="toolbar">
    <div class="filter-group">
      <span class="toolbar-label">Status</span>
      <button class="chip" class:active={statusFilter === "all"} onclick={() => (statusFilter = "all")}>All</button>
      {#each statuses as s}
        <button class="chip" class:active={statusFilter === s} onclick={() => (statusFilter = s)}>
          {s}
        </button>
      {/each}
    </div>

    <div class="filter-group">
      <span class="toolbar-label">Scope</span>
      <button class="chip" class:active={scopeFilter === "all"} onclick={() => (scopeFilter = "all")}>All</button>
      {#each scopes as s}
        <button class="chip" class:active={scopeFilter === s} onclick={() => (scopeFilter = s)}>
          {scopeIcon(s)} {s}
        </button>
      {/each}
    </div>
  </div>

  <!-- List -->
  <div class="list">
    {#each filtered as adr}
      <div class="adr-block" class:expanded={expandedAdr === adr.filename}>
        <button class="adr-row" onclick={() => toggleExpand(adr.filename)}>
          <span class="expand-icon">{expandedAdr === adr.filename ? "▾" : "▸"}</span>
          <span class="adr-id">{adr.filename}</span>
          <span class="adr-title">{adr.title}</span>
          <span class="spacer"></span>
          {#if adr.scope}
            <span class="scope-badge">{scopeIcon(adr.scope)} {adr.scope}</span>
          {/if}
          {#if adr.status}
            <span class="status-badge" style="color: {statusColor(adr.status)}; border-color: {statusColor(adr.status)}">{adr.status}</span>
          {/if}
          {#if adr.date}
            <span class="adr-date">{adr.date}</span>
          {/if}
        </button>

        {#if expandedAdr === adr.filename}
          <div class="adr-detail">
            {#if loadingContent}
              <p class="muted">Loading...</p>
            {:else if adrContent}
              <pre class="adr-content">{adrContent}</pre>
            {:else}
              <p class="muted">No content available</p>
            {/if}
          </div>
        {/if}
      </div>
    {/each}
    {#if filtered.length === 0}
      <p class="empty">No ADRs match this filter</p>
    {/if}
  </div>
</div>

<style>
  .view { padding: 1rem 1.25rem; overflow-y: auto; height: 100% }
  .view-header { display: flex; align-items: center; gap: 1rem; margin-bottom: 0.75rem }
  .back { padding: 0.3rem 0.7rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.8rem; transition: all 0.2s }
  .back:hover { border-color: var(--accent-violet); color: var(--accent-violet) }
  h2 { font-size: 1rem; font-family: var(--font-mono); flex: 1 }
  .total { font-size: 0.75rem; color: var(--text-muted); font-family: var(--font-mono) }

  .toolbar { display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center; margin-bottom: 0.75rem; padding: 0.5rem 0.75rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius) }
  .filter-group { display: flex; align-items: center; gap: 0.3rem; flex-wrap: wrap }
  .toolbar-label { font-size: 0.65rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; margin-right: 0.2rem }
  .chip { padding: 0.2rem 0.5rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 12px; color: var(--text-muted); cursor: pointer; font-size: 0.65rem; transition: all 0.2s; white-space: nowrap }
  .chip:hover { border-color: var(--accent-violet); color: var(--text-primary) }
  .chip.active { border-color: var(--accent-violet); color: var(--accent-violet); background: rgba(201, 160, 255, 0.1) }

  .list { display: flex; flex-direction: column; gap: 0.2rem }

  .adr-block { border-radius: var(--radius); overflow: hidden }
  .adr-block.expanded { border: 1px solid var(--accent-violet) }

  .adr-row {
    display: flex; align-items: center; gap: 0.5rem; width: 100%;
    padding: 0.5rem 0.75rem; background: var(--bg-secondary);
    border: 1px solid var(--border); border-radius: var(--radius);
    font-size: 0.8rem; cursor: pointer; color: var(--text-primary); text-align: left;
    transition: background 0.2s;
  }
  .adr-block.expanded .adr-row { border-radius: var(--radius) var(--radius) 0 0; border-color: var(--accent-violet); border-bottom: none }
  .adr-row:hover { background: var(--bg-tertiary) }

  .expand-icon { font-size: 0.7rem; color: var(--text-muted); flex-shrink: 0; width: 0.8rem }
  .adr-id { font-family: var(--font-mono); font-size: 0.65rem; color: var(--accent-cyan); min-width: 70px; flex-shrink: 0 }
  .adr-title { color: var(--text-primary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap; font-size: 0.8rem }
  .spacer { flex: 1 }
  .scope-badge { font-size: 0.6rem; padding: 0.1rem 0.4rem; border: 1px solid var(--border); border-radius: 4px; color: var(--text-muted); flex-shrink: 0; white-space: nowrap }
  .status-badge { font-size: 0.6rem; padding: 0.1rem 0.4rem; border: 1px solid; border-radius: 4px; flex-shrink: 0 }
  .adr-date { font-size: 0.6rem; color: var(--text-muted); flex-shrink: 0; font-family: var(--font-mono) }

  .adr-detail {
    padding: 0.75rem 1rem; background: var(--bg-tertiary);
    border: 1px solid var(--accent-violet); border-top: none;
    border-radius: 0 0 var(--radius) var(--radius);
    max-height: 400px; overflow-y: auto;
  }

  .adr-content {
    font-family: var(--font-mono); font-size: 0.75rem;
    color: var(--text-secondary); line-height: 1.6;
    white-space: pre-wrap; word-wrap: break-word;
    margin: 0;
  }

  .muted { color: var(--text-muted); font-style: italic; font-size: 0.8rem }
  .empty { text-align: center; color: var(--text-muted); padding: 2rem; font-style: italic }
</style>
