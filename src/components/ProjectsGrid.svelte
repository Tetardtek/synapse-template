<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  interface Props {
    brainPath: string;
    onSelectProject: (slug: string) => void;
    onBack: () => void;
  }

  let { brainPath, onSelectProject, onBack }: Props = $props();

  interface ProjectSummary {
    slug: string;
    name: string;
    context_tier: string;
    status: string;
    stack: string[];
    deploy: string;
    active_intentions: number;
    total_intentions: number;
  }

  type TierFilter = "all" | "warm" | "cold" | "active";
  type StatusFilter = "all" | "prod" | "dev" | "cadrage" | "archived";
  type SortMode = "tier" | "name" | "intentions" | "activity";
  type ViewMode = "grid" | "list";

  let projects: ProjectSummary[] = $state([]);
  let tierFilter: TierFilter = $state("all");
  let statusFilter: StatusFilter = $state("all");
  let stackFilter = $state("all");
  let sortMode: SortMode = $state("tier");
  let viewMode: ViewMode = $state("grid");

  // Extract unique stack tags across all projects
  let allStacks = $derived(
    [...new Set(projects.flatMap((p) => p.stack).filter(Boolean))].sort()
  );

  async function load() {
    try {
      projects = await invoke("list_projects", { brainPath });
    } catch {}
  }
  load();

  let filtered = $derived.by(() => {
    let result = [...projects];

    // Tier filter
    switch (tierFilter) {
      case "warm":
        result = result.filter((p) => p.context_tier === "warm" || p.context_tier === "hot");
        break;
      case "cold":
        result = result.filter((p) => p.context_tier === "cold");
        break;
      case "active":
        result = result.filter((p) => p.active_intentions > 0);
        break;
    }

    // Status filter
    if (statusFilter !== "all") {
      result = result.filter((p) => p.status === statusFilter);
    }

    // Stack filter
    if (stackFilter !== "all") {
      result = result.filter((p) => p.stack.includes(stackFilter));
    }

    // Sort
    switch (sortMode) {
      case "name":
        result.sort((a, b) => a.name.localeCompare(b.name));
        break;
      case "intentions":
        result.sort((a, b) => b.active_intentions - a.active_intentions || b.total_intentions - a.total_intentions);
        break;
      case "activity":
        result.sort((a, b) => b.active_intentions - a.active_intentions);
        break;
      case "tier":
      default:
        result.sort((a, b) => {
          const order = (t: string) => (t === "warm" || t === "hot" ? 0 : t === "cold" ? 2 : 1);
          return order(a.context_tier) - order(b.context_tier) || b.active_intentions - a.active_intentions;
        });
    }

    return result;
  });

  function tierColor(tier: string): string {
    switch (tier) {
      case "warm": return "var(--accent-green)";
      case "hot": return "var(--accent-red)";
      case "cold": return "var(--accent-blue)";
      default: return "var(--text-muted)";
    }
  }
</script>

<div class="grid-container">
  <div class="grid-header">
    <button class="back" onclick={onBack}>← Dashboard</button>
    <h2>Projects</h2>
    <span class="total">{filtered.length}/{projects.length}</span>
  </div>

  <!-- Filters -->
  <div class="toolbar">
    <div class="filter-group">
      <span class="toolbar-label">Filter</span>
      {#each [
        { id: "all", label: "All", icon: "📦" },
        { id: "warm", label: "Active", icon: "🟢" },
        { id: "active", label: "Has intentions", icon: "🔥" },
        { id: "cold", label: "Cold", icon: "❄️" },
      ] as filter}
        <button
          class="chip"
          class:active={tierFilter === filter.id}
          onclick={() => (tierFilter = filter.id as TierFilter)}
        >
          {filter.icon} {filter.label}
        </button>
      {/each}
    </div>

    <div class="filter-group">
      <span class="toolbar-label">Status</span>
      {#each [
        { id: "all", label: "All" },
        { id: "prod", label: "Prod" },
        { id: "dev", label: "Dev" },
        { id: "cadrage", label: "Cadrage" },
        { id: "archived", label: "Archived" },
      ] as f}
        <button
          class="chip small"
          class:active={statusFilter === f.id}
          onclick={() => (statusFilter = f.id as StatusFilter)}
        >
          {f.label}
        </button>
      {/each}
    </div>

    {#if allStacks.length > 0}
      <div class="filter-group">
        <span class="toolbar-label">Stack</span>
        <select class="stack-select" bind:value={stackFilter}>
          <option value="all">All</option>
          {#each allStacks as s}
            <option value={s}>{s}</option>
          {/each}
        </select>
      </div>
    {/if}

    <div class="filter-group">
      <span class="toolbar-label">Sort</span>
      {#each [
        { id: "tier", label: "Tier" },
        { id: "name", label: "A→Z" },
        { id: "intentions", label: "Intentions" },
      ] as sort}
        <button
          class="chip small"
          class:active={sortMode === sort.id}
          onclick={() => (sortMode = sort.id as SortMode)}
        >
          {sort.label}
        </button>
      {/each}
    </div>

    <div class="filter-group right">
      <button
        class="chip icon-only"
        class:active={viewMode === "grid"}
        onclick={() => (viewMode = "grid")}
        title="Grid view"
      >⊞</button>
      <button
        class="chip icon-only"
        class:active={viewMode === "list"}
        onclick={() => (viewMode = "list")}
        title="List view"
      >☰</button>
    </div>
  </div>

  <!-- Grid view -->
  {#if viewMode === "grid"}
    <div class="grid">
      {#each filtered as project}
        <button class="project-card" onclick={() => onSelectProject(project.slug)}>
          <div class="card-top">
            <span class="tier-dot" style="background: {tierColor(project.context_tier)}"></span>
            <span class="project-name">{project.name}</span>
            {#if project.status}
              <span class="status-badge {project.status}">{project.status}</span>
            {/if}
          </div>
          {#if project.stack.length > 0}
            <div class="stack-chips">
              {#each project.stack.slice(0, 4) as tag}
                <span class="stack-chip">{tag}</span>
              {/each}
              {#if project.stack.length > 4}
                <span class="stack-chip more">+{project.stack.length - 4}</span>
              {/if}
            </div>
          {/if}
          <div class="card-bottom">
            {#if project.active_intentions > 0}
              <span class="intention-badge active">🔥 {project.active_intentions}</span>
            {/if}
            {#if project.total_intentions > 0}
              <span class="intention-badge total">{project.total_intentions} int.</span>
            {/if}
            {#if project.deploy && project.deploy !== "none"}
              <span class="deploy-badge">{project.deploy}</span>
            {/if}
            <span class="tier-label">{project.context_tier}</span>
          </div>
        </button>
      {/each}
      {#if filtered.length === 0}
        <p class="empty">No projects match this filter</p>
      {/if}
    </div>

  <!-- List view -->
  {:else}
    <div class="list">
      {#each filtered as project}
        <button class="list-row" onclick={() => onSelectProject(project.slug)}>
          <span class="tier-dot" style="background: {tierColor(project.context_tier)}"></span>
          <span class="list-name">{project.name}</span>
          {#if project.status}
            <span class="status-badge {project.status}">{project.status}</span>
          {/if}
          {#each project.stack.slice(0, 3) as tag}
            <span class="stack-chip">{tag}</span>
          {/each}
          <span class="list-spacer"></span>
          {#if project.deploy && project.deploy !== "none"}
            <span class="deploy-badge">{project.deploy}</span>
          {/if}
          {#if project.active_intentions > 0}
            <span class="intention-badge active">🔥 {project.active_intentions}</span>
          {/if}
          <span class="intention-badge total">{project.total_intentions} int.</span>
          <span class="tier-label">{project.context_tier}</span>
        </button>
      {/each}
      {#if filtered.length === 0}
        <p class="empty">No projects match this filter</p>
      {/if}
    </div>
  {/if}
</div>

<style>
  .grid-container {
    padding: 1rem 1.25rem;
    overflow-y: auto;
    height: 100%;
  }

  .grid-header {
    display: flex;
    align-items: center;
    gap: 1rem;
    margin-bottom: 0.75rem;
  }

  .back {
    padding: 0.3rem 0.7rem;
    background: var(--bg-secondary);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: var(--text-muted);
    cursor: pointer;
    font-size: 0.8rem;
    transition: all 0.2s;
  }

  .back:hover {
    border-color: var(--accent-violet);
    color: var(--accent-violet);
  }

  h2 {
    font-size: 1rem;
    font-family: var(--font-mono);
    flex: 1;
  }

  .total {
    font-size: 0.75rem;
    color: var(--text-muted);
    font-family: var(--font-mono);
  }

  /* Toolbar */
  .toolbar {
    display: flex;
    flex-wrap: wrap;
    gap: 0.75rem;
    align-items: center;
    margin-bottom: 1rem;
    padding: 0.5rem 0.75rem;
    background: var(--bg-secondary);
    border: 1px solid var(--border);
    border-radius: var(--radius);
  }

  .filter-group {
    display: flex;
    align-items: center;
    gap: 0.35rem;
  }

  .filter-group.right {
    margin-left: auto;
  }

  .toolbar-label {
    font-size: 0.65rem;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.05em;
    margin-right: 0.25rem;
  }

  .chip {
    padding: 0.25rem 0.6rem;
    background: var(--bg-primary);
    border: 1px solid var(--border);
    border-radius: 12px;
    color: var(--text-muted);
    cursor: pointer;
    font-size: 0.7rem;
    transition: all 0.2s;
    white-space: nowrap;
  }

  .chip.small {
    padding: 0.2rem 0.5rem;
    font-size: 0.65rem;
  }

  .chip.icon-only {
    padding: 0.2rem 0.45rem;
    font-size: 0.8rem;
  }

  .chip:hover {
    border-color: var(--accent-violet);
    color: var(--text-primary);
  }

  .chip.active {
    border-color: var(--accent-violet);
    color: var(--accent-violet);
    background: rgba(201, 160, 255, 0.1);
  }

  /* Grid */
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(200px, 1fr));
    gap: 0.6rem;
  }

  .project-card {
    background: var(--bg-secondary);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 0.75rem 0.875rem;
    cursor: pointer;
    text-align: left;
    color: var(--text-primary);
    transition: all 0.2s;
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }

  .project-card:hover {
    border-color: var(--accent-violet);
    background: var(--bg-tertiary);
    transform: translateY(-1px);
  }

  .card-top {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .tier-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .project-name {
    font-weight: 600;
    font-size: 0.85rem;
    font-family: var(--font-mono);
  }

  .project-status {
    font-size: 0.7rem;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .card-bottom {
    display: flex;
    align-items: center;
    gap: 0.35rem;
    margin-top: auto;
  }

  .intention-badge {
    font-size: 0.6rem;
    padding: 0.1rem 0.35rem;
    border-radius: 4px;
    border: 1px solid var(--border);
  }

  .intention-badge.active {
    border-color: var(--accent-yellow);
    color: var(--accent-yellow);
  }

  .intention-badge.total {
    color: var(--text-muted);
  }

  .tier-label {
    font-size: 0.6rem;
    color: var(--text-muted);
    margin-left: auto;
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  /* List */
  .list {
    display: flex;
    flex-direction: column;
    gap: 0.25rem;
  }

  .list-row {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    padding: 0.5rem 0.75rem;
    background: var(--bg-secondary);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    cursor: pointer;
    color: var(--text-primary);
    transition: all 0.2s;
    text-align: left;
  }

  .list-row:hover {
    border-color: var(--accent-violet);
    background: var(--bg-tertiary);
  }

  .list-name {
    font-family: var(--font-mono);
    font-size: 0.85rem;
    font-weight: 600;
  }

  .list-status {
    font-size: 0.7rem;
    color: var(--text-muted);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 200px;
  }

  .list-spacer {
    flex: 1;
  }

  .empty {
    grid-column: 1 / -1;
    text-align: center;
    color: var(--text-muted);
    padding: 2rem;
    font-style: italic;
  }

  .stack-select {
    padding: 0.2rem 0.5rem;
    background: var(--bg-primary);
    border: 1px solid var(--border);
    border-radius: 8px;
    color: var(--text-primary);
    font-size: 0.7rem;
    cursor: pointer;
    outline: none;
  }
  .stack-select:focus { border-color: var(--accent-violet) }

  .status-badge {
    font-size: 0.55rem;
    padding: 0.1rem 0.35rem;
    border-radius: 4px;
    text-transform: uppercase;
    letter-spacing: 0.03em;
    font-weight: 600;
    flex-shrink: 0;
  }
  .status-badge.prod { background: rgba(80, 200, 120, 0.15); color: var(--accent-green); border: 1px solid rgba(80, 200, 120, 0.3) }
  .status-badge.dev { background: rgba(201, 160, 255, 0.15); color: var(--accent-violet); border: 1px solid rgba(201, 160, 255, 0.3) }
  .status-badge.cadrage { background: rgba(255, 200, 50, 0.15); color: var(--accent-yellow); border: 1px solid rgba(255, 200, 50, 0.3) }
  .status-badge.archived { background: rgba(128, 128, 128, 0.15); color: var(--text-muted); border: 1px solid var(--border) }

  .stack-chips {
    display: flex;
    flex-wrap: wrap;
    gap: 0.2rem;
  }
  .stack-chip {
    font-size: 0.55rem;
    padding: 0.05rem 0.3rem;
    background: var(--bg-primary);
    border: 1px solid var(--border);
    border-radius: 3px;
    color: var(--text-muted);
  }
  .stack-chip.more { font-style: italic }

  .deploy-badge {
    font-size: 0.55rem;
    padding: 0.1rem 0.3rem;
    border-radius: 3px;
    background: rgba(100, 180, 255, 0.12);
    color: var(--accent-cyan);
    border: 1px solid rgba(100, 180, 255, 0.25);
    text-transform: uppercase;
    letter-spacing: 0.03em;
    flex-shrink: 0;
  }
</style>
