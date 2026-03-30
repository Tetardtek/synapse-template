<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { renderMarkdown } from "../lib/markdown";

  type ViewState = string | { project: string } | { intention: string } | { adr: string };

  interface Props { brainPath: string; onBack: () => void; navigate?: (target: ViewState) => void }
  let { brainPath, onBack, navigate }: Props = $props();

  interface WorkspaceItem {
    name: string;
    category: string;
    item_type: string;
    status: string;
    project: string;
    created: string;
    ttl: string;
    steps_done: number;
    steps_total: number;
    preview: string;
    content: string;
    path: string;
  }

  let items: WorkspaceItem[] = $state([]);
  let loading = $state(true);
  let expandedItem: string | null = $state(null);
  let renderedHtml = $state("");
  let categoryFilter = $state("all");
  let statusFilter = $state("all");

  async function load() {
    try { items = await invoke("get_workspace", { brainPath }); } catch {}
    loading = false;
  }
  load();

  // Stats
  let stats = $derived({
    visions: items.filter(i => i.category === "backlog").length,
    plans: items.filter(i => i.category === "plan").length,
    live: items.filter(i => i.category === "live").length,
    logs: items.filter(i => i.category === "log").length,
  });

  // Status counts for pipeline
  let statusCounts = $derived({
    conception: items.filter(i => i.status === "conception").length,
    seed: items.filter(i => i.status === "seed").length,
    active: items.filter(i => i.status === "active").length,
    ready: items.filter(i => i.status === "ready").length,
  });

  let allStatuses = $derived(
    [...new Set(items.map(i => i.status).filter(Boolean))].sort()
  );

  let filtered = $derived.by(() => {
    let result = [...items];
    if (categoryFilter !== "all") {
      result = result.filter(i => i.category === categoryFilter);
    }
    if (statusFilter !== "all") {
      result = result.filter(i => i.status === statusFilter);
    }
    return result;
  });

  async function toggleExpand(path: string) {
    if (expandedItem === path) {
      expandedItem = null;
      renderedHtml = "";
      return;
    }
    expandedItem = path;
    const item = items.find(i => i.path === path);
    if (item) {
      renderedHtml = await renderMarkdown(item.content);
    }
  }

  const CATEGORY_ICONS: Record<string, string> = {
    live: "🟢", backlog: "🔭", plan: "📐", log: "📝",
  };

  function categoryIcon(cat: string): string {
    return CATEGORY_ICONS[cat] || "📄";
  }
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>← Back</button>
    <h2>🗂️ Workspace</h2>
    <span class="total">{filtered.length}/{items.length}</span>
  </div>

  <!-- Stats bar -->
  <div class="stats-bar">
    <div class="stat" title="Directions long terme dans workspace/backlog/">
      <span class="stat-value">{stats.visions}</span>
      <span class="stat-label">visions</span>
    </div>
    <div class="stat" title="Plans d'execution actifs dans workspace/plans/">
      <span class="stat-value">{stats.plans}</span>
      <span class="stat-label">plans</span>
    </div>
    <div class="stat" title="Etats live (peers, sessions)">
      <span class="stat-value">{stats.live}</span>
      <span class="stat-label">live</span>
    </div>
    <div class="stat" title="Logs et briefs de session">
      <span class="stat-value">{stats.logs}</span>
      <span class="stat-label">logs</span>
    </div>
    <!-- Pipeline mini — lifecycle des visions -->
    <div class="pipeline" title="Pipeline : cycle de vie des items workspace">
      {#if statusCounts.conception > 0}<span class="pipe-dot conception" title="Conception — idee emergee, pas encore de plan">{statusCounts.conception}</span>{/if}
      {#if statusCounts.seed > 0}<span class="pipe-arrow">→</span><span class="pipe-dot seed" title="Seed — direction posee, premiers jalons">{statusCounts.seed}</span>{/if}
      {#if statusCounts.active > 0}<span class="pipe-arrow">→</span><span class="pipe-dot active-dot" title="Active — en cours de realisation">{statusCounts.active}</span>{/if}
      {#if statusCounts.ready > 0}<span class="pipe-arrow">→</span><span class="pipe-dot ready" title="Ready — pret a executer">{statusCounts.ready}</span>{/if}
    </div>
  </div>

  <!-- Filters -->
  <div class="toolbar">
    <div class="filter-group">
      <span class="toolbar-label">Type</span>
      <button class="chip" class:active={categoryFilter === "all"} onclick={() => categoryFilter = "all"} title="Tous les items workspace">All</button>
      <button class="chip" class:active={categoryFilter === "backlog"} onclick={() => categoryFilter = "backlog"} title="Directions strategiques long terme (workspace/backlog/)">🔭 Visions</button>
      <button class="chip" class:active={categoryFilter === "plan"} onclick={() => categoryFilter = "plan"} title="Plans d'execution avec steps (workspace/plans/)">📐 Plans</button>
      <button class="chip" class:active={categoryFilter === "live"} onclick={() => categoryFilter = "live"} title="Etats temps reel (peers, sessions actives)">🟢 Live</button>
      <button class="chip" class:active={categoryFilter === "log"} onclick={() => categoryFilter = "log"} title="Historique et briefs de session">📝 Logs</button>
    </div>
    {#if allStatuses.length > 0}
      <div class="filter-group">
        <span class="toolbar-label">Status</span>
        <select class="status-select" bind:value={statusFilter}>
          <option value="all">All</option>
          {#each allStatuses as s}
            <option value={s}>{s}</option>
          {/each}
        </select>
      </div>
    {/if}
  </div>

  {#if loading}
    <p class="muted">Loading...</p>
  {:else}
    <div class="list">
      {#each filtered as item}
        <div class="ws-block" class:expanded={expandedItem === item.path}>
          <button class="ws-row" onclick={() => toggleExpand(item.path)}>
            <span class="expand-icon">{expandedItem === item.path ? "▾" : "▸"}</span>
            <span class="ws-cat">{categoryIcon(item.category)}</span>
            <span class="ws-name">{item.name}</span>
            {#if item.status}
              <span class="ws-status" class:conception={item.status === "conception"} class:seed={item.status === "seed"} class:active-status={item.status === "active"} class:ready={item.status === "ready"} title="Status : {item.status}">{item.status}</span>
            {/if}
            {#if item.steps_total > 0}
              <span class="ws-progress" title="Progression : {item.steps_done} steps faits sur {item.steps_total}">
                <span class="progress-bar">
                  <span class="progress-fill" style="width: {(item.steps_done / item.steps_total) * 100}%"></span>
                </span>
                <span class="progress-text">{item.steps_done}/{item.steps_total}</span>
              </span>
            {/if}
            {#if item.project}
              <button class="project-link" onclick={(e) => { e.stopPropagation(); navigate?.({ project: item.project }) }} title="Projet lie — cliquer pour voir la fiche">
                📦 {item.project}
              </button>
            {/if}
            {#if item.ttl && item.ttl !== "permanent"}
              <span class="ttl-badge" title="Duree de vie : {item.ttl}">{item.ttl}</span>
            {/if}
            {#if item.created}
              <span class="date-label" title="Date de creation">{item.created}</span>
            {/if}
          </button>
          {#if expandedItem !== item.path && item.preview}
            <div class="ws-preview">{item.preview}</div>
          {/if}
          {#if expandedItem === item.path}
            <div class="ws-detail markdown">{@html renderedHtml}</div>
          {/if}
        </div>
      {/each}
      {#if filtered.length === 0}
        <p class="muted">No workspace items match this filter</p>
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
  .stat-label { font-size: 0.6rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em }

  /* Pipeline mini */
  .pipeline { display: flex; align-items: center; gap: 0.3rem; margin-left: auto }
  .pipe-dot { font-size: 0.65rem; font-family: var(--font-mono); font-weight: 700; padding: 0.15rem 0.4rem; border-radius: 8px }
  .pipe-dot.conception { background: rgba(137, 220, 235, 0.15); color: var(--accent-cyan) }
  .pipe-dot.seed { background: rgba(232, 200, 122, 0.15); color: var(--accent-yellow) }
  .pipe-dot.active-dot { background: rgba(154, 219, 168, 0.15); color: var(--accent-green) }
  .pipe-dot.ready { background: rgba(201, 160, 255, 0.15); color: var(--accent-violet) }
  .pipe-arrow { font-size: 0.6rem; color: var(--text-muted) }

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
  .status-select { padding: 0.2rem 0.5rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 8px; color: var(--text-primary); font-size: 0.7rem; cursor: pointer; outline: none }
  .status-select:focus { border-color: var(--accent-violet) }

  /* List */
  .list { display: flex; flex-direction: column; gap: 0.2rem }
  .ws-block { border-radius: var(--radius); overflow: hidden }
  .ws-block.expanded { border: 1px solid var(--accent-violet) }

  .ws-row { display: flex; align-items: center; gap: 0.5rem; width: 100%; padding: 0.5rem 0.75rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); cursor: pointer; color: var(--text-primary); text-align: left; font-size: 0.8rem; transition: background 0.2s }
  .ws-block.expanded .ws-row { border-radius: var(--radius) var(--radius) 0 0; border-color: var(--accent-violet); border-bottom: none }
  .ws-row:hover { background: var(--bg-tertiary) }
  .expand-icon { font-size: 0.7rem; color: var(--text-muted); width: 0.8rem }
  .ws-cat { font-size: 0.75rem }
  .ws-name { font-family: var(--font-mono); font-weight: 600; flex: 1 }

  /* Badges */
  .ws-status { font-size: 0.6rem; padding: 0.1rem 0.4rem; border-radius: 8px; font-family: var(--font-mono); border: 1px solid var(--border) }
  .ws-status.conception { background: rgba(137, 220, 235, 0.15); color: var(--accent-cyan); border-color: rgba(137, 220, 235, 0.25) }
  .ws-status.seed { background: rgba(232, 200, 122, 0.15); color: var(--accent-yellow); border-color: rgba(232, 200, 122, 0.25) }
  .ws-status.active-status { background: rgba(154, 219, 168, 0.15); color: var(--accent-green); border-color: rgba(154, 219, 168, 0.25) }
  .ws-status.ready { background: rgba(201, 160, 255, 0.15); color: var(--accent-violet); border-color: rgba(201, 160, 255, 0.25) }

  /* Progress bar (plans with steps) */
  .ws-progress { display: flex; align-items: center; gap: 0.3rem; flex-shrink: 0 }
  .progress-bar { width: 40px; height: 4px; background: var(--bg-primary); border-radius: 2px; overflow: hidden }
  .progress-fill { height: 100%; background: var(--accent-green); border-radius: 2px }
  .progress-text { font-size: 0.6rem; color: var(--text-muted); font-family: var(--font-mono) }

  .project-link { font-size: 0.6rem; padding: 0.1rem 0.35rem; background: rgba(137, 220, 235, 0.1); border: 1px solid rgba(137, 220, 235, 0.25); border-radius: 4px; color: var(--accent-cyan); cursor: pointer; transition: all 0.2s; font-family: var(--font-mono); flex-shrink: 0 }
  .project-link:hover { background: rgba(137, 220, 235, 0.25); border-color: var(--accent-cyan) }
  .ttl-badge { font-size: 0.55rem; padding: 0.1rem 0.3rem; border-radius: 4px; background: rgba(232, 200, 122, 0.1); border: 1px solid rgba(232, 200, 122, 0.2); color: var(--accent-yellow); flex-shrink: 0 }
  .date-label { font-size: 0.6rem; color: var(--text-muted); font-family: var(--font-mono); flex-shrink: 0 }

  .ws-preview { padding: 0.15rem 0.75rem 0.4rem 2.8rem; font-size: 0.7rem; color: var(--text-muted); background: var(--bg-secondary); border: 1px solid var(--border); border-top: none; border-radius: 0 0 var(--radius) var(--radius) }

  .ws-detail { padding: 0.75rem 1rem; background: var(--bg-tertiary); border: 1px solid var(--accent-violet); border-top: none; border-radius: 0 0 var(--radius) var(--radius); max-height: 500px; overflow-y: auto; font-size: 0.8rem; color: var(--text-secondary); line-height: 1.7 }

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
