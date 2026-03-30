<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  type ViewState = string | { project: string } | { intention: string } | { adr: string };

  interface Props {
    brainPath: string;
    onBack: () => void;
    onSelectProject?: (slug: string) => void;
    navigate?: (target: ViewState) => void;
  }
  let { brainPath, onBack, onSelectProject, navigate }: Props = $props();

  /** Extract intention slug from focus.md format: "slug — description" */
  function intentionSlug(text: string): string {
    return text.split(" — ")[0].trim();
  }

  interface EcoRow { category: string; project: string; role: string }
  interface Milestone { title: string; detail: string; date: string }
  interface Project { slug: string; name: string; state: string; next_action: string }
  interface FocusData {
    instance: string;
    updated: string;
    direction: string;
    ecosystem: EcoRow[];
    milestones: Milestone[];
    projects: Project[];
    frontiers: string[];
    intentions_high: string[];
    intentions_medium: string[];
    intentions_low: string[];
    blockers: string[];
  }

  let data: FocusData | null = $state(null);
  let loading = $state(true);

  // Accordion state — direction open by default
  let openSections: Set<string> = $state(new Set(["direction"]));

  function toggle(section: string) {
    if (openSections.has(section)) {
      openSections.delete(section);
    } else {
      openSections.add(section);
    }
    openSections = new Set(openSections);
  }

  async function load() {
    try { data = await invoke("get_focus_data", { brainPath }); } catch (e) { console.error(e); }
    loading = false;
  }
  load();

  let totalIntentions = $derived(data ? data.intentions_high.length + data.intentions_medium.length + data.intentions_low.length : 0);
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>← Hub</button>
    <h2>🎯 Focus</h2>
    {#if data?.updated}
      <span class="updated">{data.updated}</span>
    {/if}
  </div>

  {#if loading}
    <p class="muted">Loading...</p>
  {:else if data}

    <!-- Direction — open by default -->
    <div class="accordion" class:open={openSections.has("direction")}>
      <button class="accordion-header" onclick={() => toggle("direction")}>
        <span class="chevron">{openSections.has("direction") ? "▾" : "▸"}</span>
        <span class="section-title">Direction</span>
      </button>
      {#if openSections.has("direction")}
        <div class="accordion-body">
          <p class="direction-text">{@html data.direction.replace(/\*\*(.+?)\*\*/g, '<strong>$1</strong>').replace(/\|[-]+\|[-|]+\|/g, '').replace(/\|/g, '')}</p>
          {#if data.ecosystem.length > 0}
            <div class="eco-grid">
              {#each data.ecosystem as row}
                <div class="eco-card">
                  <span class="eco-cat">{row.category}</span>
                  <span class="eco-proj">{row.project}</span>
                  <span class="eco-role">{row.role}</span>
                </div>
              {/each}
            </div>
          {/if}
        </div>
      {/if}
    </div>

    <!-- Milestones -->
    <div class="accordion" class:open={openSections.has("milestones")}>
      <button class="accordion-header" onclick={() => toggle("milestones")}>
        <span class="chevron">{openSections.has("milestones") ? "▾" : "▸"}</span>
        <span class="section-title">Milestones</span>
        <span class="badge-count">{data.milestones.length}</span>
      </button>
      {#if openSections.has("milestones")}
        <div class="accordion-body">
          {#each data.milestones as m}
            <div class="milestone-row">
              <span class="ms-title">{m.title}</span>
              {#if m.date}<span class="ms-date">{m.date}</span>{/if}
              {#if m.detail}<div class="ms-detail">{m.detail}</div>{/if}
            </div>
          {/each}
        </div>
      {/if}
    </div>

    <!-- Projets actifs -->
    <div class="accordion" class:open={openSections.has("projects")}>
      <button class="accordion-header" onclick={() => toggle("projects")}>
        <span class="chevron">{openSections.has("projects") ? "▾" : "▸"}</span>
        <span class="section-title">Projets actifs</span>
        <span class="badge-count">{data.projects.length}</span>
      </button>
      {#if openSections.has("projects")}
        <div class="accordion-body">
          {#each data.projects as p}
            <div class="project-row">
              <button class="proj-name" onclick={() => onSelectProject?.(p.slug)}>
                {p.name}
              </button>
              <span class="proj-state">{p.state}</span>
              <span class="proj-next">{p.next_action}</span>
            </div>
          {/each}
        </div>
      {/if}
    </div>

    <!-- Prochaine frontiere -->
    <div class="accordion" class:open={openSections.has("frontiers")}>
      <button class="accordion-header" onclick={() => toggle("frontiers")}>
        <span class="chevron">{openSections.has("frontiers") ? "▾" : "▸"}</span>
        <span class="section-title">Prochaine frontiere</span>
        <span class="badge-count">{data.frontiers.length}</span>
      </button>
      {#if openSections.has("frontiers")}
        <div class="accordion-body">
          {#each data.frontiers as f}
            <div class="frontier-item">→ {f}</div>
          {/each}
        </div>
      {/if}
    </div>

    <!-- Intentions -->
    <div class="accordion" class:open={openSections.has("intentions")}>
      <button class="accordion-header" onclick={() => toggle("intentions")}>
        <span class="chevron">{openSections.has("intentions") ? "▾" : "▸"}</span>
        <span class="section-title">Intentions</span>
        <span class="badge-count">{totalIntentions}</span>
      </button>
      {#if openSections.has("intentions")}
        <div class="accordion-body">
          {#if data.intentions_high.length > 0}
            <div class="intent-group">
              <span class="intent-label high">high ({data.intentions_high.length})</span>
              {#each data.intentions_high as i}
                <button class="intent-item clickable" onclick={() => navigate?.({ intention: intentionSlug(i) })}>{i}</button>
              {/each}
            </div>
          {/if}
          {#if data.intentions_medium.length > 0}
            <div class="intent-group">
              <span class="intent-label medium">medium ({data.intentions_medium.length})</span>
              {#each data.intentions_medium as i}
                <button class="intent-item clickable" onclick={() => navigate?.({ intention: intentionSlug(i) })}>{i}</button>
              {/each}
            </div>
          {/if}
          {#if data.intentions_low.length > 0}
            <div class="intent-group">
              <span class="intent-label low">low ({data.intentions_low.length})</span>
              {#each data.intentions_low as i}
                <button class="intent-item clickable" onclick={() => navigate?.({ intention: intentionSlug(i) })}>{i}</button>
              {/each}
            </div>
          {/if}
        </div>
      {/if}
    </div>

    <!-- Blockers -->
    {#if data.blockers.length > 0}
      <div class="accordion" class:open={openSections.has("blockers")}>
        <button class="accordion-header blockers-header" onclick={() => toggle("blockers")}>
          <span class="chevron">{openSections.has("blockers") ? "▾" : "▸"}</span>
          <span class="section-title">Blockers</span>
          <span class="badge-count blocker">{data.blockers.length}</span>
        </button>
        {#if openSections.has("blockers")}
          <div class="accordion-body">
            {#each data.blockers as b}
              <div class="blocker-item">{b}</div>
            {/each}
          </div>
        {/if}
      </div>
    {:else}
      <div class="no-blockers">Aucun blocker actif</div>
    {/if}

  {:else}
    <p class="muted">focus.md not found</p>
  {/if}
</div>

<style>
  .view { padding: 1rem 1.25rem; overflow-y: auto; height: 100% }
  .view-header { display: flex; align-items: center; gap: 1rem; margin-bottom: 1rem }
  .back { padding: 0.3rem 0.7rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.8rem; transition: all 0.2s }
  .back:hover { border-color: var(--accent-violet); color: var(--accent-violet) }
  h2 { font-size: 1rem; font-family: var(--font-mono); flex: 1 }
  .updated { font-size: 0.7rem; color: var(--text-muted); font-family: var(--font-mono) }

  /* Accordion */
  .accordion { margin-bottom: 0.3rem; border-radius: var(--radius); overflow: hidden }
  .accordion.open { border: 1px solid var(--border) }
  .accordion-header { display: flex; align-items: center; gap: 0.5rem; width: 100%; padding: 0.55rem 0.75rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); cursor: pointer; color: var(--text-primary); font-size: 0.8rem; transition: all 0.2s }
  .accordion.open .accordion-header { border-radius: var(--radius) var(--radius) 0 0; border-bottom: 1px solid var(--border) }
  .accordion-header:hover { background: var(--bg-tertiary) }
  .chevron { font-size: 0.7rem; color: var(--text-muted); width: 0.8rem }
  .section-title { font-family: var(--font-mono); font-weight: 600; flex: 1 }
  .badge-count { font-size: 0.65rem; padding: 0.1rem 0.45rem; border-radius: 10px; background: rgba(201, 160, 255, 0.15); color: var(--accent-violet); font-family: var(--font-mono) }
  .badge-count.blocker { background: rgba(255, 121, 198, 0.15); color: var(--accent-pink, #ff79c6) }
  .accordion-body { padding: 0.6rem 0.75rem; background: var(--bg-tertiary) }

  /* Direction */
  .direction-text { font-size: 0.8rem; color: var(--text-secondary); line-height: 1.6; margin-bottom: 0.6rem }
  .eco-grid { display: flex; flex-direction: column; gap: 0.2rem }
  .eco-card { display: grid; grid-template-columns: 120px 1fr 2fr; gap: 0.5rem; padding: 0.35rem 0.5rem; background: var(--bg-secondary); border-radius: 4px; font-size: 0.75rem; align-items: center }
  .eco-cat { color: var(--accent-violet); font-weight: 600; font-family: var(--font-mono) }
  .eco-proj { color: var(--text-primary); font-weight: 500 }
  .eco-role { color: var(--text-muted); font-size: 0.7rem }

  /* Milestones */
  .milestone-row { padding: 0.35rem 0; border-bottom: 1px solid var(--border) }
  .milestone-row:last-child { border-bottom: none }
  .ms-title { font-family: var(--font-mono); font-weight: 600; font-size: 0.8rem; color: var(--text-primary) }
  .ms-date { font-size: 0.65rem; color: var(--text-muted); margin-left: 0.5rem; font-family: var(--font-mono) }
  .ms-detail { font-size: 0.7rem; color: var(--text-muted); margin-top: 0.15rem; padding-left: 0.25rem }

  /* Projects */
  .project-row { display: grid; grid-template-columns: 120px 1fr 1fr; gap: 0.5rem; padding: 0.35rem 0.25rem; border-bottom: 1px solid var(--border); font-size: 0.75rem; align-items: start }
  .project-row:last-child { border-bottom: none }
  .proj-name { background: none; border: none; color: var(--accent-cyan); font-family: var(--font-mono); font-weight: 600; cursor: pointer; padding: 0; text-align: left; font-size: 0.75rem }
  .proj-name:hover { color: var(--accent-violet); text-decoration: underline }
  .proj-state { color: var(--text-secondary) }
  .proj-next { color: var(--text-muted); font-style: italic }

  /* Frontiers */
  .frontier-item { padding: 0.25rem 0; font-size: 0.8rem; color: var(--text-secondary) }

  /* Intentions */
  .intent-group { margin-bottom: 0.5rem }
  .intent-group:last-child { margin-bottom: 0 }
  .intent-label { font-size: 0.65rem; font-family: var(--font-mono); font-weight: 600; padding: 0.1rem 0.4rem; border-radius: 8px; display: inline-block; margin-bottom: 0.25rem }
  .intent-label.high { background: rgba(255, 121, 198, 0.15); color: var(--accent-pink, #ff79c6) }
  .intent-label.medium { background: rgba(232, 200, 122, 0.15); color: var(--accent-yellow) }
  .intent-label.low { background: rgba(108, 112, 134, 0.2); color: var(--text-muted) }
  .intent-item { padding: 0.15rem 0 0.15rem 0.75rem; font-size: 0.75rem; color: var(--text-secondary); display: block; width: 100%; text-align: left }
  .intent-item.clickable { background: none; border: none; cursor: pointer; border-radius: 4px; transition: background 0.2s }
  .intent-item.clickable:hover { background: rgba(201, 160, 255, 0.08); color: var(--accent-cyan) }

  /* Blockers */
  .blockers-header { border-color: var(--accent-pink, #ff79c6) }
  .blocker-item { padding: 0.25rem 0; font-size: 0.8rem; color: var(--accent-pink, #ff79c6) }
  .no-blockers { text-align: center; padding: 0.5rem; font-size: 0.7rem; color: var(--accent-green); font-family: var(--font-mono) }

  .muted { color: var(--text-muted); font-style: italic; font-size: 0.8rem; padding: 2rem; text-align: center }
</style>
