<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { renderMarkdown } from "../lib/markdown";

  type ViewState = string | { project: string } | { intention: string } | { adr: string };

  interface Props { brainPath: string; onBack: () => void; navigate?: (target: ViewState) => void }
  let { brainPath, onBack, navigate }: Props = $props();

  interface HandoffFile {
    name: string;
    status: string;
    context_tier: string;
    consumed_by: string;
    project: string;
    preview: string;
    content: string;
  }

  let handoffs: HandoffFile[] = $state([]);
  let loading = $state(true);
  let expandedHandoff: string | null = $state(null);
  let renderedHtml = $state("");
  let statusFilter = $state("all");

  async function load() {
    try { handoffs = await invoke("get_handoffs", { brainPath }); } catch {}
    loading = false;
  }
  load();

  // Stats
  let stats = $derived({
    active: handoffs.filter(h => h.status === "active").length,
    consumed: handoffs.filter(h => h.status === "consumed").length,
    archived: handoffs.filter(h => h.status === "archived").length,
    total: handoffs.length,
  });

  let filtered = $derived.by(() => {
    if (statusFilter === "all") return handoffs;
    return handoffs.filter(h => h.status === statusFilter);
  });

  async function toggleExpand(name: string) {
    if (expandedHandoff === name) {
      expandedHandoff = null;
      renderedHtml = "";
      return;
    }
    expandedHandoff = name;
    const h = handoffs.find(h => h.name === name);
    if (h) {
      renderedHtml = await renderMarkdown(h.content);
    }
  }

  function statusIcon(status: string): string {
    switch (status) {
      case "active": return "🔴";
      case "consumed": return "✅";
      case "archived": return "📦";
      default: return "🔴";
    }
  }

  function tierIcon(tier: string): string {
    switch (tier) {
      case "hot": return "🔥";
      case "warm": return "🟡";
      case "cold": return "❄️";
      default: return "";
    }
  }
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>← Back</button>
    <h2>🤝 Handoffs</h2>
    <span class="total">{filtered.length}/{handoffs.length}</span>
  </div>

  <!-- Stats bar -->
  <div class="stats-bar">
    <div class="stat" title="Handoffs en attente de reprise">
      <span class="stat-value stat-active">{stats.active}</span>
      <span class="stat-label">pending</span>
    </div>
    <div class="stat" title="Handoffs repris par une session">
      <span class="stat-value">{stats.consumed}</span>
      <span class="stat-label">consumed</span>
    </div>
    <div class="stat" title="Handoffs archives">
      <span class="stat-value">{stats.archived}</span>
      <span class="stat-label">archived</span>
    </div>
    {#if stats.active > 0}
      <div class="pending-alert" title="Des handoffs attendent d'etre repris">
        ⚡ {stats.active} pending
      </div>
    {/if}
  </div>

  <!-- Filters -->
  <div class="toolbar">
    <div class="filter-group">
      <span class="toolbar-label">Status</span>
      <button class="chip" class:active={statusFilter === "all"} onclick={() => statusFilter = "all"} title="Tous les handoffs">All</button>
      <button class="chip" class:active={statusFilter === "active"} onclick={() => statusFilter = "active"} title="En attente de reprise">🔴 Pending</button>
      <button class="chip" class:active={statusFilter === "consumed"} onclick={() => statusFilter = "consumed"} title="Repris par une session">✅ Consumed</button>
      <button class="chip" class:active={statusFilter === "archived"} onclick={() => statusFilter = "archived"} title="Archives">📦 Archived</button>
    </div>
  </div>

  {#if loading}
    <p class="muted">Loading...</p>
  {:else}
    <div class="list">
      {#each filtered as h}
        <div class="handoff-block" class:expanded={expandedHandoff === h.name} class:is-active={h.status === "active"}>
          <button class="handoff-row" onclick={() => toggleExpand(h.name)}>
            <span class="expand-icon">{expandedHandoff === h.name ? "▾" : "▸"}</span>
            <span class="status-dot" title="Status : {h.status}">{statusIcon(h.status)}</span>
            <span class="handoff-name">{h.name}</span>
            {#if h.context_tier}
              <span class="tier-badge" title="Priorite : {h.context_tier}">{tierIcon(h.context_tier)} {h.context_tier}</span>
            {/if}
            <span class="spacer"></span>
            {#if h.project}
              <button class="project-link" onclick={(e) => { e.stopPropagation(); navigate?.({ project: h.project }) }} title="Projet lie — cliquer pour voir la fiche">
                📦 {h.project}
              </button>
            {/if}
            {#if h.consumed_by && h.consumed_by !== "~"}
              <span class="consumed-badge" title="Repris par cette session">↩ {h.consumed_by}</span>
            {/if}
          </button>
          {#if expandedHandoff !== h.name && h.preview}
            <div class="handoff-preview">{h.preview}</div>
          {/if}
          {#if expandedHandoff === h.name}
            <div class="handoff-detail markdown">{@html renderedHtml}</div>
          {/if}
        </div>
      {/each}
      {#if filtered.length === 0}
        <p class="muted">No handoffs match this filter</p>
      {/if}
    </div>
  {/if}
</div>

<style>
  .view { padding: 1rem 1.25rem; overflow-y: auto; height: 100% }
  .view-header { display: flex; align-items: center; gap: 1rem; margin-bottom: 0.75rem }
  .back { padding: 0.3rem 0.7rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.8rem; transition: all 0.2s }
  .back:hover { border-color: var(--accent-violet); color: var(--accent-violet) }
  h2 { font-size: 1rem; font-family: var(--font-mono); flex: 1 }
  .total { font-size: 0.75rem; color: var(--text-muted); font-family: var(--font-mono) }

  /* Stats bar */
  .stats-bar {
    display: flex; align-items: center; gap: 1.25rem;
    padding: 0.6rem 1rem; background: var(--bg-secondary);
    border: 1px solid var(--border); border-radius: var(--radius);
    margin-bottom: 0.75rem;
  }
  .stat { display: flex; flex-direction: column; align-items: center }
  .stat-value { font-family: var(--font-mono); font-size: 1.1rem; font-weight: 700 }
  .stat-active { color: var(--accent-pink, #ff79c6) }
  .stat-label { font-size: 0.6rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em }
  .pending-alert { margin-left: auto; font-size: 0.7rem; font-family: var(--font-mono); font-weight: 600; color: var(--accent-pink, #ff79c6); padding: 0.2rem 0.5rem; background: rgba(255, 121, 198, 0.1); border: 1px solid rgba(255, 121, 198, 0.25); border-radius: 8px; animation: pulse 2s ease-in-out infinite }
  @keyframes pulse { 0%, 100% { opacity: 1 } 50% { opacity: 0.6 } }

  /* Toolbar */
  .toolbar {
    display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center;
    margin-bottom: 0.75rem; padding: 0.5rem 0.75rem;
    background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius);
  }
  .filter-group { display: flex; align-items: center; gap: 0.35rem }
  .toolbar-label { font-size: 0.65rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; margin-right: 0.25rem }
  .chip { padding: 0.25rem 0.6rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 12px; color: var(--text-muted); cursor: pointer; font-size: 0.7rem; transition: all 0.2s; white-space: nowrap }
  .chip:hover { border-color: var(--accent-violet); color: var(--text-primary) }
  .chip.active { border-color: var(--accent-violet); color: var(--accent-violet); background: rgba(201, 160, 255, 0.1) }

  /* List */
  .list { display: flex; flex-direction: column; gap: 0.2rem }
  .handoff-block { border-radius: var(--radius); overflow: hidden }
  .handoff-block.expanded { border: 1px solid var(--accent-violet) }
  .handoff-block.is-active { border-left: 3px solid var(--accent-pink, #ff79c6) }

  .handoff-row { display: flex; align-items: center; gap: 0.5rem; width: 100%; padding: 0.5rem 0.75rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); cursor: pointer; color: var(--text-primary); text-align: left; font-size: 0.8rem; transition: background 0.2s }
  .handoff-block.expanded .handoff-row { border-radius: var(--radius) var(--radius) 0 0; border-color: var(--accent-violet); border-bottom: none }
  .handoff-row:hover { background: var(--bg-tertiary) }
  .expand-icon { font-size: 0.7rem; color: var(--text-muted); width: 0.8rem }
  .status-dot { font-size: 0.7rem; flex-shrink: 0 }
  .handoff-name { font-family: var(--font-mono); font-weight: 600 }
  .spacer { flex: 1 }

  .tier-badge { font-size: 0.55rem; padding: 0.1rem 0.3rem; border-radius: 4px; background: var(--bg-primary); border: 1px solid var(--border); color: var(--text-muted) }
  .project-link { font-size: 0.6rem; padding: 0.1rem 0.35rem; background: rgba(137, 220, 235, 0.1); border: 1px solid rgba(137, 220, 235, 0.25); border-radius: 4px; color: var(--accent-cyan); cursor: pointer; transition: all 0.2s; font-family: var(--font-mono); flex-shrink: 0 }
  .project-link:hover { background: rgba(137, 220, 235, 0.25); border-color: var(--accent-cyan) }
  .consumed-badge { font-size: 0.55rem; padding: 0.1rem 0.3rem; border-radius: 4px; background: rgba(154, 219, 168, 0.1); border: 1px solid rgba(154, 219, 168, 0.2); color: var(--accent-green); font-family: var(--font-mono); flex-shrink: 0 }

  .handoff-preview { padding: 0.15rem 0.75rem 0.4rem 2.8rem; font-size: 0.7rem; color: var(--text-muted); background: var(--bg-secondary); border: 1px solid var(--border); border-top: none; border-radius: 0 0 var(--radius) var(--radius) }

  .handoff-detail { padding: 0.75rem 1rem; background: var(--bg-tertiary); border: 1px solid var(--accent-violet); border-top: none; border-radius: 0 0 var(--radius) var(--radius); max-height: 500px; overflow-y: auto; font-size: 0.8rem; color: var(--text-secondary); line-height: 1.7 }

  .markdown :global(h1) { font-size: 1.1rem; font-weight: 700; color: var(--accent-violet); margin: 0.8rem 0 0.4rem; font-family: var(--font-mono) }
  .markdown :global(h2) { font-size: 0.95rem; font-weight: 600; color: var(--accent-violet); margin: 0.7rem 0 0.3rem; font-family: var(--font-mono) }
  .markdown :global(h3) { font-size: 0.85rem; font-weight: 600; color: var(--text-primary); margin: 0.5rem 0 0.25rem; font-family: var(--font-mono) }
  .markdown :global(p) { margin: 0.4rem 0 }
  .markdown :global(ul), .markdown :global(ol) { padding-left: 1.5rem; margin: 0.3rem 0 }
  .markdown :global(li) { margin: 0.15rem 0 }
  .markdown :global(code) { font-family: var(--font-mono); font-size: 0.75rem; background: var(--bg-primary); padding: 0.1rem 0.35rem; border-radius: 3px; color: var(--accent-cyan) }
  .markdown :global(pre) { background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); padding: 0.5rem; overflow-x: auto; margin: 0.4rem 0 }
  .markdown :global(strong) { color: var(--text-primary); font-weight: 600 }
  .markdown :global(blockquote) { border-left: 3px solid var(--accent-violet); padding-left: 0.75rem; margin: 0.4rem 0; color: var(--text-muted) }
  .markdown :global(table) { width: 100%; border-collapse: collapse; margin: 0.4rem 0; font-size: 0.75rem }
  .markdown :global(th), .markdown :global(td) { border: 1px solid var(--border); padding: 0.3rem 0.5rem; text-align: left }
  .markdown :global(th) { background: var(--bg-secondary); font-weight: 600 }

  .muted { color: var(--text-muted); font-style: italic; font-size: 0.8rem; padding: 2rem; text-align: center }
</style>
