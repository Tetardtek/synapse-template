<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import IntentionEditor from "./IntentionEditor.svelte";

  type ViewState = string | { project: string } | { intention: string } | { adr: string };

  interface Props {
    brainPath: string;
    onBack: () => void;
    navigate?: (target: ViewState) => void;
    focusIntention?: string;
  }

  let { brainPath, onBack, navigate, focusIntention }: Props = $props();

  interface Intention {
    name: string;
    status: string;
    project: string;
    scope: string;
    domain: string;
    priority: string;
    created: string;
    updated: string;
    archived: boolean;
  }

  interface IntentionDetail {
    name: string; status: string; project: string; scope: string;
    domain: string; priority: string;
    created: string; updated: string; vision: string;
    depends_on: string[]; blocks: string[]; adrs: string[];
    agents: string[]; tags: string[];
    steps: { text: string; done: boolean }[];
  }

  let intentions: Intention[] = $state([]);
  let activeFilters: Set<string> = $state(new Set(["active", "identified"]));
  let projectFilter = $state("all");
  let scopeFilter = $state("all");
  let sortBy = $state("priority");

  function toggleFilter(id: string) {
    const next = new Set(activeFilters);
    if (next.has(id)) {
      next.delete(id);
    } else {
      next.add(id);
    }
    activeFilters = next;
  }

  // Extract unique scopes
  let allScopes = $derived(
    [...new Set(intentions.map((i) => i.scope).filter(Boolean))].sort()
  );
  let expandedIntention: string | null = $state(null);
  let intentionDetail: IntentionDetail | null = $state(null);
  let loadingDetail = $state(false);

  // Edit mode — managed by IntentionEditor component
  let editorRef: IntentionEditor | null = $state(null);

  async function onIntentionSaved(updated: IntentionDetail) {
    intentionDetail = updated;
    // Refresh list (updated date changed)
    const state: any = await invoke("get_brain_state", { brainPath });
    intentions = state.intentions;
  }

  async function toggleExpand(name: string) {
    if (expandedIntention === name) {
      expandedIntention = null;
      intentionDetail = null;
      return;
    }
    expandedIntention = name;
    loadingDetail = true;
    try {
      intentionDetail = await invoke("get_intention_detail", { brainPath, name });
    } catch {
      intentionDetail = null;
    }
    loadingDetail = false;
  }

  async function load() {
    try {
      const state: any = await invoke("get_brain_state", { brainPath });
      intentions = state.intentions;
      // Auto-expand if navigated to a specific intention
      if (focusIntention) {
        toggleExpand(focusIntention);
      }
    } catch {}
  }
  load();

  // Extract unique projects
  let projects = $derived(
    [...new Set(intentions.map((i) => i.project).filter(Boolean))].sort()
  );

  let filtered = $derived.by(() => {
    let result = [...intentions];
    // Filter by active status chips (multi-select)
    if (activeFilters.size > 0) {
      result = result.filter((i) => {
        if (i.archived) return activeFilters.has("archived");
        return activeFilters.has(i.status);
      });
    }
    if (projectFilter !== "all") {
      result = result.filter((i) => i.project === projectFilter);
    }
    if (scopeFilter !== "all") {
      result = result.filter((i) => i.scope === scopeFilter);
    }
    // Sort
    const priorityOrder: Record<string, number> = { high: 0, medium: 1, low: 2 };
    if (sortBy === "priority") {
      result.sort((a, b) => (priorityOrder[a.priority] ?? 3) - (priorityOrder[b.priority] ?? 3));
    } else if (sortBy === "date") {
      result.sort((a, b) => b.updated.localeCompare(a.updated));
    } else if (sortBy === "project") {
      result.sort((a, b) => a.project.localeCompare(b.project));
    } else if (sortBy === "name") {
      result.sort((a, b) => a.name.localeCompare(b.name));
    }
    return result;
  });

  // Stats
  let stats = $derived({
    active: intentions.filter((i) => !i.archived && i.status === "active").length,
    identified: intentions.filter((i) => !i.archived && i.status === "identified").length,
    done: intentions.filter((i) => !i.archived && i.status === "done").length,
    archived: intentions.filter((i) => i.archived).length,
    total: intentions.length,
  });

  function statusIcon(status: string): string {
    switch (status) {
      case "active": return "🔥";
      case "done": return "✅";
      case "identified": return "💡";
      default: return "⚪";
    }
  }
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>← Back</button>
    <h2>📋 Intentions</h2>
    <span class="total">{filtered.length}/{intentions.length}</span>
  </div>

  <!-- Stats bar -->
  <div class="stats-bar">
    <div class="stat">
      <span class="stat-value">{stats.active}</span>
      <span class="stat-label">active</span>
    </div>
    <div class="stat">
      <span class="stat-value">{stats.identified}</span>
      <span class="stat-label">identified</span>
    </div>
    <div class="stat">
      <span class="stat-value">{stats.done}</span>
      <span class="stat-label">done</span>
    </div>
    <div class="stat">
      <span class="stat-value">{stats.archived}</span>
      <span class="stat-label">archived</span>
    </div>
    <div class="progress-mini">
      <div class="progress-fill" style="width: {stats.total > 0 ? (stats.done / stats.total) * 100 : 0}%"></div>
      <div class="progress-active" style="width: {stats.total > 0 ? (stats.active / stats.total) * 100 : 0}%; left: {stats.total > 0 ? (stats.done / stats.total) * 100 : 0}%"></div>
    </div>
  </div>

  <!-- Filters -->
  <div class="toolbar">
    <div class="filter-group">
      <span class="toolbar-label">Status</span>
      {#each [
        { id: "active", label: "🔥 Active" },
        { id: "identified", label: "💡 Identified" },
        { id: "done", label: "✅ Done" },
        { id: "archived", label: "📦 Archived" },
      ] as f}
        <button
          class="chip"
          class:active={activeFilters.has(f.id)}
          onclick={() => toggleFilter(f.id)}
        >
          {f.label}
        </button>
      {/each}
    </div>

    <div class="filter-group">
      <span class="toolbar-label">Project</span>
      <select class="project-select" bind:value={projectFilter}>
        <option value="all">All projects</option>
        {#each projects as p}
          <option value={p}>{p}</option>
        {/each}
      </select>
    </div>

    {#if allScopes.length > 0}
      <div class="filter-group">
        <span class="toolbar-label">Scope</span>
        <select class="project-select" bind:value={scopeFilter}>
          <option value="all">All scopes</option>
          {#each allScopes as s}
            <option value={s}>{s}</option>
          {/each}
        </select>
      </div>
    {/if}

    <div class="filter-group">
      <span class="toolbar-label">Tri</span>
      <select class="project-select" bind:value={sortBy}>
        <option value="priority">Priority</option>
        <option value="date">Date MAJ</option>
        <option value="project">Projet</option>
        <option value="name">Nom</option>
      </select>
    </div>
  </div>

  <!-- List -->
  <div class="list">
    {#each filtered as intention}
      <div class="intention-block" class:expanded={expandedIntention === intention.name}>
        <button class="intention-row" class:done={intention.status === "done"} class:archived={intention.archived} onclick={() => toggleExpand(intention.name)}>
          <span class="expand-icon">{expandedIntention === intention.name ? "▾" : "▸"}</span>
          <span class="status-icon">{statusIcon(intention.status)}</span>
          <span class="intention-name">{intention.name}</span>
          {#if intention.scope}
            <span class="scope-badge">{intention.scope}</span>
          {/if}
          <span class="spacer"></span>
          {#if intention.updated}
            <span class="date-label">{intention.updated}</span>
          {/if}
          {#if intention.project}
            <button
              class="project-tag"
              onclick={(e) => { e.stopPropagation(); navigate?.({ project: intention.project }) }}
            >
              {intention.project}
            </button>
          {/if}
          <span class="status-label">{intention.status}</span>
        </button>

        {#if expandedIntention === intention.name}
          <div class="intention-detail">
            {#if loadingDetail}
              <p class="muted">Loading...</p>
            {:else if intentionDetail}

              <!-- Edit button + shared editor component -->
              {#if !intention.archived}
                <div class="detail-header-actions">
                  <button class="btn-edit" onclick={() => editorRef?.startEdit()}>✏️ Edit</button>
                </div>
              {/if}

              <IntentionEditor
                bind:this={editorRef}
                {brainPath}
                detail={intentionDetail}
                availableProjects={projects}
                availableIntentions={intentions.map(i => i.name)}
                onSaved={onIntentionSaved}
              />

                <!-- Cross-references -->
                {#if intentionDetail.depends_on.length > 0 || intentionDetail.blocks.length > 0 || intentionDetail.adrs.length > 0 || intentionDetail.agents.length > 0}
                  <div class="detail-section">
                    <span class="detail-label">Relations</span>
                    <div class="relations">
                      {#if intentionDetail.depends_on.length > 0}
                        <div class="relation-row">
                          <span class="relation-type">depends on</span>
                          {#each intentionDetail.depends_on as dep}
                            <button class="relation-link" onclick={() => navigate?.({ intention: dep })}>{dep}</button>
                          {/each}
                        </div>
                      {/if}
                      {#if intentionDetail.blocks.length > 0}
                        <div class="relation-row">
                          <span class="relation-type">blocks</span>
                          {#each intentionDetail.blocks as b}
                            <button class="relation-link blocking" onclick={() => navigate?.({ intention: b })}>{b}</button>
                          {/each}
                        </div>
                      {/if}
                      {#if intentionDetail.adrs.length > 0}
                        <div class="relation-row">
                          <span class="relation-type">ADRs</span>
                          {#each intentionDetail.adrs as adr}
                            <button class="relation-link adr" onclick={() => navigate?.({ adr })}>{adr}</button>
                          {/each}
                        </div>
                      {/if}
                      {#if intentionDetail.agents.length > 0}
                        <div class="relation-row">
                          <span class="relation-type">agents</span>
                          {#each intentionDetail.agents as agent}
                            <span class="relation-tag">{agent}</span>
                          {/each}
                        </div>
                      {/if}
                    </div>
                  </div>
                {/if}

                {#if intentionDetail.tags.length > 0}
                  <div class="detail-section">
                    <div class="tag-list">
                      {#each intentionDetail.tags as tag}
                        <span class="tag">#{tag}</span>
                      {/each}
                    </div>
                  </div>
                {/if}

                <div class="detail-meta">
                  {#if intentionDetail.domain}<span>Domain: {intentionDetail.domain}</span>{/if}
                  {#if intentionDetail.priority}<span>Priority: {intentionDetail.priority}</span>{/if}
                  {#if intentionDetail.scope}<span>Scope: {intentionDetail.scope}</span>{/if}
                  {#if intentionDetail.created}<span>Created: {intentionDetail.created}</span>{/if}
                  {#if intentionDetail.updated}<span>Updated: {intentionDetail.updated}</span>{/if}
                </div>

            {/if}
          </div>
        {/if}
      </div>
    {/each}
    {#if filtered.length === 0}
      <p class="empty">No intentions match this filter</p>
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

  .stats-bar {
    display: flex; align-items: center; gap: 1.25rem;
    padding: 0.6rem 1rem; background: var(--bg-secondary);
    border: 1px solid var(--border); border-radius: var(--radius);
    margin-bottom: 0.75rem;
  }
  .stat { display: flex; flex-direction: column; align-items: center }
  .stat-value { font-family: var(--font-mono); font-size: 1.1rem; font-weight: 700 }
  .stat-label { font-size: 0.6rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em }
  .progress-mini { flex: 1; height: 6px; background: var(--bg-primary); border-radius: 3px; position: relative; overflow: hidden; min-width: 100px }
  .progress-fill { height: 100%; background: var(--accent-green); position: absolute; left: 0; border-radius: 3px }
  .progress-active { height: 100%; background: var(--accent-yellow); position: absolute }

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

  .project-select {
    padding: 0.2rem 0.5rem; background: var(--bg-primary); border: 1px solid var(--border);
    border-radius: 8px; color: var(--text-primary); font-size: 0.7rem; cursor: pointer; outline: none;
  }
  .project-select:focus { border-color: var(--accent-violet) }

  .list { display: flex; flex-direction: column; gap: 0.2rem }
  .intention-block { border-radius: var(--radius); overflow: hidden }
  .intention-block.expanded { border: 1px solid var(--accent-violet) }
  .intention-row {
    display: flex; align-items: center; gap: 0.5rem; width: 100%;
    padding: 0.45rem 0.75rem; background: var(--bg-secondary);
    border: 1px solid var(--border); border-radius: var(--radius);
    font-size: 0.8rem; transition: background 0.2s; cursor: pointer;
    color: var(--text-primary); text-align: left;
  }
  .intention-block.expanded .intention-row { border-radius: var(--radius) var(--radius) 0 0; border-color: var(--accent-violet); border-bottom: none }
  .intention-row:hover { background: var(--bg-tertiary) }
  .intention-row.done { opacity: 0.6 }
  .intention-row.archived { opacity: 0.45 }
  .expand-icon { font-size: 0.7rem; color: var(--text-muted); flex-shrink: 0; width: 0.8rem }
  .status-icon { flex-shrink: 0; width: 1.2rem; text-align: center }
  .intention-name { color: var(--text-primary) }
  .spacer { flex: 1 }
  .project-tag {
    font-size: 0.65rem; padding: 0.1rem 0.4rem;
    background: var(--bg-primary); border: 1px solid var(--border);
    border-radius: 4px; color: var(--text-muted); cursor: pointer;
    transition: all 0.2s; flex-shrink: 0;
  }
  .project-tag:hover { border-color: var(--accent-violet); color: var(--accent-violet) }
  .status-label { font-size: 0.6rem; color: var(--text-muted); min-width: 60px; text-align: right; flex-shrink: 0 }

  .intention-detail {
    padding: 0.75rem 1rem; background: var(--bg-tertiary);
    border: 1px solid var(--accent-violet); border-top: none;
    border-radius: 0 0 var(--radius) var(--radius);
  }
  .detail-section { margin-bottom: 0.6rem }
  .detail-label { font-size: 0.65rem; color: var(--accent-violet); text-transform: uppercase; letter-spacing: 0.05em; font-family: var(--font-mono); display: block; margin-bottom: 0.25rem }
  .detail-meta { display: flex; gap: 1rem; font-size: 0.65rem; color: var(--text-muted); font-family: var(--font-mono); margin-top: 0.5rem; padding-top: 0.5rem; border-top: 1px solid var(--border) }

  /* Relations */
  .relations { display: flex; flex-direction: column; gap: 0.3rem }
  .relation-row { display: flex; align-items: center; gap: 0.4rem; flex-wrap: wrap }
  .relation-type { font-size: 0.6rem; color: var(--text-muted); font-family: var(--font-mono); min-width: 70px; text-align: right }
  .relation-link { font-size: 0.7rem; padding: 0.1rem 0.4rem; background: rgba(201, 160, 255, 0.1); border: 1px solid rgba(201, 160, 255, 0.25); border-radius: 4px; color: var(--accent-violet); cursor: pointer; transition: all 0.2s; font-family: var(--font-mono) }
  .relation-link:hover { background: rgba(201, 160, 255, 0.25); border-color: var(--accent-violet) }
  .relation-link.blocking { background: rgba(255, 121, 198, 0.1); border-color: rgba(255, 121, 198, 0.25); color: var(--accent-pink, #ff79c6) }
  .relation-link.blocking:hover { background: rgba(255, 121, 198, 0.25) }
  .relation-link.adr { background: rgba(164, 180, 255, 0.1); border-color: rgba(164, 180, 255, 0.25); color: var(--accent-cyan) }
  .relation-link.adr:hover { background: rgba(164, 180, 255, 0.25) }
  .relation-tag { font-size: 0.65rem; padding: 0.1rem 0.35rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 4px; color: var(--text-muted) }
  .tag-list { display: flex; gap: 0.25rem; flex-wrap: wrap }
  .tag { font-size: 0.6rem; padding: 0.1rem 0.35rem; background: rgba(154, 219, 168, 0.1); border: 1px solid rgba(154, 219, 168, 0.2); border-radius: 4px; color: var(--accent-green); font-family: var(--font-mono) }

  /* Edit button */
  .detail-header-actions { display: flex; justify-content: flex-end; margin-bottom: 0.5rem }
  .btn-edit { padding: 0.25rem 0.6rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.7rem; transition: all 0.2s }
  .btn-edit:hover { border-color: var(--accent-violet); color: var(--accent-violet) }

  .muted { color: var(--text-muted); font-style: italic; font-size: 0.8rem }
  .empty { text-align: center; color: var(--text-muted); padding: 2rem; font-style: italic }

  .scope-badge {
    font-size: 0.55rem;
    padding: 0.1rem 0.35rem;
    border-radius: 4px;
    background: rgba(100, 180, 255, 0.12);
    color: var(--accent-cyan);
    border: 1px solid rgba(100, 180, 255, 0.25);
    text-transform: uppercase;
    letter-spacing: 0.03em;
    flex-shrink: 0;
  }
  .date-label {
    font-size: 0.6rem;
    color: var(--text-muted);
    font-family: var(--font-mono);
    flex-shrink: 0;
  }
</style>
