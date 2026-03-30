<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { renderMarkdown } from "../lib/markdown";

  type ViewState = string | { project: string } | { intention: string } | { adr: string };

  interface Props { brainPath: string; onBack: () => void; navigate?: (target: ViewState) => void }
  let { brainPath, onBack, navigate }: Props = $props();

  interface Milestone { code: string; title: string; done: boolean }
  interface LinkedIntention { name: string; status: string }
  interface ContentSections { north_star: string; milestones_section: string; questions: string; rest: string }

  interface BacklogItem {
    name: string; item_type: string; status: string; project: string;
    created: string; ttl: string; estimated_duration: string;
    milestones_done: number; milestones_total: number;
    milestones: Milestone[]; intentions: LinkedIntention[]; sections: ContentSections;
    preview: string; content: string; path: string;
  }

  interface ProjectGroup { project: string; items: BacklogItem[] }

  let items: BacklogItem[] = $state([]);
  let loading = $state(true);
  let expandedItem: string | null = $state(null);
  let renderedSections = $state({ north_star: "", milestones: "", questions: "", rest: "" });
  let typeFilter = $state("all");
  let statusFilter = $state("all");
  let groupExpanded: Record<string, boolean> = $state({});
  let promoting: string | null = $state(null);

  async function load() {
    try { items = await invoke("get_backlog", { brainPath }); } catch {}
    loading = false;
  }
  load();

  let stats = $derived({
    visions: items.filter(i => i.item_type === "vision").length,
    briefs: items.filter(i => i.item_type === "brief").length,
    designs: items.filter(i => i.item_type === "design" || i.item_type === "spec").length,
    docs: items.filter(i => !["vision", "brief", "design", "spec"].includes(i.item_type)).length,
  });

  let statusCounts = $derived({
    conception: items.filter(i => i.status === "conception").length,
    seed: items.filter(i => i.status === "seed").length,
    active: items.filter(i => i.status === "active").length,
    ready: items.filter(i => i.status === "ready").length,
    draft: items.filter(i => i.status === "draft").length,
  });

  let allStatuses = $derived([...new Set(items.map(i => i.status).filter(Boolean))].sort());

  let filtered = $derived.by(() => {
    let result = [...items];
    if (typeFilter !== "all") {
      if (typeFilter === "design") {
        result = result.filter(i => i.item_type === "design" || i.item_type === "spec");
      } else {
        result = result.filter(i => i.item_type === typeFilter);
      }
    }
    if (statusFilter !== "all") result = result.filter(i => i.status === statusFilter);
    return result;
  });

  let grouped = $derived.by(() => {
    const groups: Map<string, BacklogItem[]> = new Map();
    for (const item of filtered) {
      const key = item.project || "__other__";
      if (!groups.has(key)) groups.set(key, []);
      groups.get(key)!.push(item);
    }
    const result: ProjectGroup[] = [];
    for (const [project, gitems] of groups) {
      result.push({ project: project === "__other__" ? "Other" : project, items: gitems });
    }
    result.sort((a, b) => {
      if (a.project === "Other") return 1;
      if (b.project === "Other") return -1;
      return b.items.length - a.items.length;
    });
    return result;
  });

  function isGroupOpen(project: string): boolean {
    return groupExpanded[project] !== false;
  }

  function toggleGroup(project: string) {
    groupExpanded = { ...groupExpanded, [project]: !isGroupOpen(project) };
  }

  async function toggleExpand(path: string) {
    if (expandedItem === path) { expandedItem = null; return; }
    expandedItem = path;
    const item = items.find(i => i.path === path);
    if (item) {
      const [ns, ms, qs, rs] = await Promise.all([
        item.sections.north_star ? renderMarkdown(item.sections.north_star) : Promise.resolve(""),
        item.sections.milestones_section ? renderMarkdown(item.sections.milestones_section) : Promise.resolve(""),
        item.sections.questions ? renderMarkdown(item.sections.questions) : Promise.resolve(""),
        renderMarkdown(item.sections.rest || item.content),
      ]);
      renderedSections = { north_star: ns, milestones: ms, questions: qs, rest: rs };
    }
  }

  async function promoteToIntention(item: BacklogItem) {
    promoting = item.path;
    try {
      await invoke("add_intention", { brainPath, name: item.name, project: item.project || "brain" });
      items = await invoke("get_backlog", { brainPath });
    } catch (e) { console.error("Promote failed:", e); }
    promoting = null;
  }

  const TYPE_ICONS: Record<string, string> = { vision: "🔭", brief: "📋", design: "📐", spec: "📜", storytelling: "📖" };
  function typeIcon(t: string): string { return TYPE_ICONS[t] || "📄"; }
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>← Back</button>
    <h2>🔭 Backlog</h2>
    <span class="total">{filtered.length}/{items.length}</span>
  </div>

  <div class="stats-bar">
    <div class="stat" title="Visions long terme"><span class="stat-value">{stats.visions}</span><span class="stat-label">visions</span></div>
    <div class="stat" title="Briefs de session"><span class="stat-value">{stats.briefs}</span><span class="stat-label">briefs</span></div>
    <div class="stat" title="Designs et specs"><span class="stat-value">{stats.designs}</span><span class="stat-label">designs</span></div>
    {#if stats.docs > 0}<div class="stat" title="Documents"><span class="stat-value">{stats.docs}</span><span class="stat-label">docs</span></div>{/if}
    <div class="pipeline" title="Pipeline">
      {#if statusCounts.conception > 0}<span class="pipe-dot conception">{statusCounts.conception}</span>{/if}
      {#if statusCounts.seed > 0}<span class="pipe-arrow">→</span><span class="pipe-dot seed">{statusCounts.seed}</span>{/if}
      {#if statusCounts.draft > 0}<span class="pipe-arrow">→</span><span class="pipe-dot draft">{statusCounts.draft}</span>{/if}
      {#if statusCounts.ready > 0}<span class="pipe-arrow">→</span><span class="pipe-dot ready">{statusCounts.ready}</span>{/if}
      {#if statusCounts.active > 0}<span class="pipe-arrow">→</span><span class="pipe-dot active-dot">{statusCounts.active}</span>{/if}
    </div>
  </div>

  <div class="toolbar">
    <div class="filter-group">
      <span class="toolbar-label">Type</span>
      <button class="chip" class:active={typeFilter === "all"} onclick={() => typeFilter = "all"}>All</button>
      <button class="chip" class:active={typeFilter === "vision"} onclick={() => typeFilter = "vision"}>🔭 Visions</button>
      <button class="chip" class:active={typeFilter === "brief"} onclick={() => typeFilter = "brief"}>📋 Briefs</button>
      <button class="chip" class:active={typeFilter === "design"} onclick={() => typeFilter = "design"}>📐 Designs</button>
    </div>
    {#if allStatuses.length > 0}
      <div class="filter-group">
        <span class="toolbar-label">Status</span>
        <select class="status-select" bind:value={statusFilter}>
          <option value="all">All</option>
          {#each allStatuses as s}<option value={s}>{s}</option>{/each}
        </select>
      </div>
    {/if}
  </div>

  {#if loading}
    <p class="muted">Loading...</p>
  {:else}
    <div class="list">
      {#each grouped as group}
        <div class="project-group">
          <button class="group-header" onclick={() => toggleGroup(group.project)}>
            <span class="group-arrow">{isGroupOpen(group.project) ? "▾" : "▸"}</span>
            <span class="group-icon">📦</span>
            <span class="group-name">{group.project}</span>
            <span class="group-count">{group.items.length}</span>
          </button>

          {#if isGroupOpen(group.project)}
            <div class="group-items">
              {#each group.items as item}
                <div class="bl-block" class:expanded={expandedItem === item.path}>
                  <!-- Card header -->
                  <button class="bl-row" onclick={() => toggleExpand(item.path)}>
                    <span class="expand-icon">{expandedItem === item.path ? "▾" : "▸"}</span>
                    <span class="bl-type">{typeIcon(item.item_type)}</span>
                    <span class="bl-name">{item.name}</span>
                    {#if item.status}
                      <span class="bl-status" class:conception={item.status === "conception"} class:seed={item.status === "seed"} class:active-status={item.status === "active"} class:ready={item.status === "ready"} class:draft={item.status === "draft"}>{item.status}</span>
                    {/if}
                    {#if item.milestones.length > 0}
                      <span class="bl-progress" title="{item.milestones.filter(m => m.done).length}/{item.milestones.length} jalons">
                        <span class="progress-bar"><span class="progress-fill" style="width: {item.milestones.length > 0 ? (item.milestones.filter(m => m.done).length / item.milestones.length) * 100 : 0}%"></span></span>
                        <span class="progress-text">{item.milestones.filter(m => m.done).length}/{item.milestones.length}</span>
                      </span>
                    {/if}
                    {#if item.estimated_duration}
                      <span class="duration-badge">{item.estimated_duration}</span>
                    {/if}
                    {#if item.created}
                      <span class="date-label">{item.created}</span>
                    {/if}
                  </button>

                  <!-- Milestones chips (always visible) -->
                  {#if item.milestones.length > 0}
                    <div class="milestone-chips">
                      {#each item.milestones as m}
                        <span class="milestone-chip" class:done={m.done}>
                          <span class="m-code">{m.code}</span>
                          <span class="m-title">{m.title}</span>
                          {#if m.done}<span class="m-check">✓</span>{/if}
                        </span>
                      {/each}
                    </div>
                  {/if}

                  <!-- Linked intentions (always visible) -->
                  {#if item.intentions.length > 0}
                    <div class="intention-links">
                      {#each item.intentions as int}
                        <button class="intention-chip" class:int-active={int.status === "active"} class:int-identified={int.status === "identified"} onclick={(e) => { e.stopPropagation(); navigate?.({ intention: int.name }) }}>
                          {int.status === "active" ? "🔥" : "💡"} {int.name}
                        </button>
                      {/each}
                    </div>
                  {/if}

                  <!-- Promote button -->
                  {#if item.item_type === "vision" && !item.intentions.some(i => i.status === "active" || i.status === "identified")}
                    <div class="promote-row">
                      <button class="promote-btn" onclick={(e) => { e.stopPropagation(); promoteToIntention(item) }} disabled={promoting === item.path}>
                        {promoting === item.path ? "..." : "➕ Promote to intention"}
                      </button>
                    </div>
                  {/if}

                  <!-- Preview (collapsed) -->
                  {#if expandedItem !== item.path && item.preview && item.milestones.length === 0 && item.intentions.length === 0}
                    <div class="bl-preview">{item.preview}</div>
                  {/if}

                  <!-- Expanded detail: structured sections -->
                  {#if expandedItem === item.path}
                    <div class="bl-detail">
                      {#if renderedSections.north_star}
                        <div class="section">
                          <h4 class="section-title">⭐ North Star</h4>
                          <div class="section-content markdown">{@html renderedSections.north_star}</div>
                        </div>
                      {/if}
                      {#if renderedSections.milestones}
                        <div class="section">
                          <h4 class="section-title">📍 Jalons <span class="section-meta">{item.milestones.filter(m => m.done).length}/{item.milestones.length} completed</span></h4>
                          <div class="section-content markdown">{@html renderedSections.milestones}</div>
                        </div>
                      {/if}
                      {#if renderedSections.questions}
                        <div class="section">
                          <h4 class="section-title">❓ Questions ouvertes</h4>
                          <div class="section-content markdown">{@html renderedSections.questions}</div>
                        </div>
                      {/if}
                      {#if renderedSections.rest}
                        <details class="full-content">
                          <summary>📄 Full content</summary>
                          <div class="section-content markdown">{@html renderedSections.rest}</div>
                        </details>
                      {/if}
                    </div>
                  {/if}
                </div>
              {/each}
            </div>
          {/if}
        </div>
      {/each}
      {#if filtered.length === 0}
        <p class="muted">No backlog items match this filter</p>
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

  .stats-bar { display: flex; align-items: center; gap: 1.25rem; padding: 0.6rem 1rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); margin-bottom: 0.75rem }
  .stat { display: flex; flex-direction: column; align-items: center }
  .stat-value { font-family: var(--font-mono); font-size: 1.1rem; font-weight: 700 }
  .stat-label { font-size: 0.6rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em }
  .pipeline { display: flex; align-items: center; gap: 0.3rem; margin-left: auto }
  .pipe-dot { font-size: 0.65rem; font-family: var(--font-mono); font-weight: 700; padding: 0.15rem 0.4rem; border-radius: 8px }
  .pipe-dot.conception { background: rgba(137, 220, 235, 0.15); color: var(--accent-cyan) }
  .pipe-dot.seed { background: rgba(232, 200, 122, 0.15); color: var(--accent-yellow) }
  .pipe-dot.draft { background: rgba(200, 200, 200, 0.15); color: var(--text-muted) }
  .pipe-dot.active-dot { background: rgba(154, 219, 168, 0.15); color: var(--accent-green) }
  .pipe-dot.ready { background: rgba(201, 160, 255, 0.15); color: var(--accent-violet) }
  .pipe-arrow { font-size: 0.6rem; color: var(--text-muted) }

  .toolbar { display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center; margin-bottom: 0.75rem; padding: 0.5rem 0.75rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius) }
  .filter-group { display: flex; align-items: center; gap: 0.35rem }
  .toolbar-label { font-size: 0.65rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; margin-right: 0.25rem }
  .chip { padding: 0.25rem 0.6rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 12px; color: var(--text-muted); cursor: pointer; font-size: 0.7rem; transition: all 0.2s; white-space: nowrap }
  .chip:hover { border-color: var(--accent-violet); color: var(--text-primary) }
  .chip.active { border-color: var(--accent-violet); color: var(--accent-violet); background: rgba(201, 160, 255, 0.1) }
  .status-select { padding: 0.2rem 0.5rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 8px; color: var(--text-primary); font-size: 0.7rem; cursor: pointer; outline: none }
  .status-select:focus { border-color: var(--accent-violet) }

  /* Project groups */
  .list { display: flex; flex-direction: column; gap: 0.5rem }
  .project-group { border-radius: var(--radius); overflow: hidden }
  .group-header { display: flex; align-items: center; gap: 0.5rem; width: 100%; padding: 0.45rem 0.75rem; background: var(--bg-tertiary); border: 1px solid var(--border); border-radius: var(--radius); cursor: pointer; color: var(--text-primary); font-size: 0.8rem; transition: all 0.2s }
  .group-header:hover { border-color: var(--accent-violet) }
  .group-arrow { font-size: 0.7rem; color: var(--text-muted); width: 0.8rem }
  .group-icon { font-size: 0.75rem }
  .group-name { font-family: var(--font-mono); font-weight: 700; flex: 1 }
  .group-count { font-size: 0.6rem; padding: 0.1rem 0.4rem; border-radius: 8px; background: rgba(201, 160, 255, 0.1); color: var(--accent-violet); font-family: var(--font-mono); font-weight: 700 }
  .group-items { padding: 0.25rem 0 0.25rem 1rem; display: flex; flex-direction: column; gap: 0.15rem }

  /* Cards */
  .bl-block { border-radius: var(--radius); overflow: hidden }
  .bl-block.expanded { border: 1px solid var(--accent-violet) }
  .bl-row { display: flex; align-items: center; gap: 0.5rem; width: 100%; padding: 0.4rem 0.65rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); cursor: pointer; color: var(--text-primary); text-align: left; font-size: 0.78rem; transition: background 0.2s }
  .bl-block.expanded .bl-row { border-radius: var(--radius) var(--radius) 0 0; border-color: var(--accent-violet); border-bottom: none }
  .bl-row:hover { background: var(--bg-tertiary) }
  .expand-icon { font-size: 0.7rem; color: var(--text-muted); width: 0.8rem }
  .bl-type { font-size: 0.75rem }
  .bl-name { font-family: var(--font-mono); font-weight: 600; flex: 1 }

  .bl-status { font-size: 0.6rem; padding: 0.1rem 0.4rem; border-radius: 8px; font-family: var(--font-mono); border: 1px solid var(--border) }
  .bl-status.conception { background: rgba(137, 220, 235, 0.15); color: var(--accent-cyan); border-color: rgba(137, 220, 235, 0.25) }
  .bl-status.seed { background: rgba(232, 200, 122, 0.15); color: var(--accent-yellow); border-color: rgba(232, 200, 122, 0.25) }
  .bl-status.draft { background: rgba(200, 200, 200, 0.15); color: var(--text-muted); border-color: rgba(200, 200, 200, 0.25) }
  .bl-status.active-status { background: rgba(154, 219, 168, 0.15); color: var(--accent-green); border-color: rgba(154, 219, 168, 0.25) }
  .bl-status.ready { background: rgba(201, 160, 255, 0.15); color: var(--accent-violet); border-color: rgba(201, 160, 255, 0.25) }

  .bl-progress { display: flex; align-items: center; gap: 0.3rem; flex-shrink: 0 }
  .progress-bar { width: 40px; height: 4px; background: var(--bg-primary); border-radius: 2px; overflow: hidden }
  .progress-fill { height: 100%; background: var(--accent-green); border-radius: 2px }
  .progress-text { font-size: 0.6rem; color: var(--text-muted); font-family: var(--font-mono) }

  .duration-badge { font-size: 0.55rem; padding: 0.1rem 0.3rem; border-radius: 4px; background: rgba(232, 200, 122, 0.1); border: 1px solid rgba(232, 200, 122, 0.2); color: var(--accent-yellow); flex-shrink: 0 }
  .date-label { font-size: 0.6rem; color: var(--text-muted); font-family: var(--font-mono); flex-shrink: 0 }

  /* Milestone chips */
  .milestone-chips { display: flex; flex-wrap: wrap; gap: 0.25rem; padding: 0.2rem 0.65rem 0.35rem 2.5rem; background: var(--bg-secondary); border: 1px solid var(--border); border-top: none }
  .milestone-chip { display: inline-flex; align-items: center; gap: 0.25rem; padding: 0.12rem 0.45rem; border-radius: 10px; font-size: 0.6rem; font-family: var(--font-mono); background: rgba(201, 160, 255, 0.08); border: 1px solid rgba(201, 160, 255, 0.2); color: var(--accent-violet) }
  .milestone-chip.done { background: rgba(154, 219, 168, 0.1); border-color: rgba(154, 219, 168, 0.25); color: var(--accent-green) }
  .m-code { font-weight: 700 }
  .m-title { color: var(--text-secondary); font-size: 0.55rem }
  .m-check { font-weight: 700 }

  /* Intention links */
  .intention-links { display: flex; flex-wrap: wrap; gap: 0.25rem; padding: 0.2rem 0.65rem 0.35rem 2.5rem; background: var(--bg-secondary); border: 1px solid var(--border); border-top: none }
  .intention-chip { display: inline-flex; align-items: center; gap: 0.2rem; padding: 0.1rem 0.4rem; border-radius: 4px; font-size: 0.6rem; font-family: var(--font-mono); cursor: pointer; transition: all 0.2s; border: 1px solid var(--border); background: none; color: var(--text-secondary) }
  .intention-chip:hover { border-color: var(--accent-violet); background: rgba(201, 160, 255, 0.08) }
  .intention-chip.int-active { background: rgba(154, 219, 168, 0.1); border-color: rgba(154, 219, 168, 0.25); color: var(--accent-green) }
  .intention-chip.int-identified { background: rgba(201, 160, 255, 0.08); border-color: rgba(201, 160, 255, 0.2); color: var(--accent-violet) }

  /* Promote button */
  .promote-row { padding: 0.2rem 0.65rem 0.35rem 2.5rem; background: var(--bg-secondary); border: 1px solid var(--border); border-top: none }
  .promote-btn { padding: 0.2rem 0.5rem; font-size: 0.6rem; font-family: var(--font-mono); background: none; border: 1px dashed var(--accent-violet); border-radius: 4px; color: var(--accent-violet); cursor: pointer; transition: all 0.2s }
  .promote-btn:hover { background: rgba(201, 160, 255, 0.1); border-style: solid }
  .promote-btn:disabled { opacity: 0.5; cursor: default }

  .bl-preview { padding: 0.15rem 0.65rem 0.4rem 2.5rem; font-size: 0.7rem; color: var(--text-muted); background: var(--bg-secondary); border: 1px solid var(--border); border-top: none; border-radius: 0 0 var(--radius) var(--radius) }

  /* Expanded detail */
  .bl-detail { padding: 0.5rem 0.75rem; background: var(--bg-tertiary); border: 1px solid var(--accent-violet); border-top: none; border-radius: 0 0 var(--radius) var(--radius); max-height: 600px; overflow-y: auto; font-size: 0.8rem; color: var(--text-secondary); line-height: 1.7 }
  .section { padding: 0.4rem 0; border-top: 1px solid var(--border) }
  .section:first-child { border-top: none }
  .section-title { font-size: 0.8rem; font-weight: 700; color: var(--accent-violet); font-family: var(--font-mono); margin-bottom: 0.3rem; display: flex; align-items: center; gap: 0.5rem }
  .section-meta { font-size: 0.6rem; font-weight: 400; color: var(--text-muted) }
  .section-content { padding-left: 0.25rem }
  .full-content { margin-top: 0.4rem }
  .full-content summary { font-size: 0.7rem; color: var(--text-muted); cursor: pointer; font-family: var(--font-mono); padding: 0.3rem 0 }
  .full-content summary:hover { color: var(--accent-violet) }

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
