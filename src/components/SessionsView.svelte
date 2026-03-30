<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import SessionHeatmap from "./SessionHeatmap.svelte";

  interface Props { brainPath: string; onBack: () => void }
  let { brainPath, onBack }: Props = $props();

  interface Session {
    sess_id: string;
    claim_type: string;
    status: string;
    opened_at: string;
    closed_at: string;
    scope: string;
    result: string;
    mode: string;
    zone: string;
    story_angle: string;
    instance: string;
    handoff_level: string;
    // ADR-046 enrichment
    project: string;
    energy: string;
    duration_min: number | null;
    intention: string;
    tags: string;
    deliverables: string;
  }

  let sessions: Session[] = $state([]);
  let expandedSession: string | null = $state(null);
  let statusFilter = $state("all");
  let typeFilter = $state("all");
  let projectFilter = $state("all");
  let dayFilter: string | null = $state(null);
  let currentLimit = $state(50);
  let hasMore = $derived(sessions.length >= currentLimit);

  async function load() {
    try { sessions = await invoke("get_sessions", { brainPath, limit: currentLimit }) } catch {}
  }
  load();

  async function loadMore() {
    currentLimit += 50;
    await load();
  }

  let allTypes = $derived(
    [...new Set(sessions.map(s => s.claim_type).filter(Boolean))].sort()
  );

  let allProjects = $derived(
    [...new Set(sessions.map(s => s.project).filter(Boolean))].sort()
  );

  let allTags = $derived(
    [...new Set(sessions.flatMap(s => (s.tags || "").split(",").map(t => t.trim())).filter(Boolean))].sort()
  );

  let tagFilter = $state("all");

  let filtered = $derived.by(() => {
    let result = [...sessions];
    if (statusFilter !== "all") result = result.filter(s => s.status === statusFilter);
    if (typeFilter !== "all") result = result.filter(s => s.claim_type === typeFilter);
    if (projectFilter !== "all") result = result.filter(s => s.project === projectFilter);
    if (tagFilter !== "all") result = result.filter(s => (s.tags || "").includes(tagFilter));
    if (dayFilter) result = result.filter(s => extractDate(s.opened_at) === dayFilter);
    return result;
  });

  let stats = $derived({
    total: sessions.length,
    open: sessions.filter(s => s.status === "open").length,
    closed: sessions.filter(s => s.status === "closed").length,
    types: allTypes.length,
    success: sessions.filter(s => s.result === "success").length,
    projects: allProjects.length,
    totalMinutes: sessions.reduce((sum, s) => sum + (s.duration_min || 0), 0),
  });

  const PROJECT_COLORS: Record<string, string> = {
    brain: "var(--accent-violet)",
    synapse: "var(--accent-cyan)",
    clickerz: "var(--accent-green)",
    tetardpg: "var(--accent-yellow)",
    originsdigital: "var(--accent-pink)",
    portfolio: "var(--accent-cyan)",
    superoauth: "var(--accent-violet)",
    sakuin: "var(--accent-green)",
  };

  function projectColor(p: string): string {
    return PROJECT_COLORS[p] || "var(--text-muted)";
  }

  function energyIcon(e: string): string {
    switch (e) {
      case "high": return "⚡";
      case "medium": return "🔋";
      case "low": return "🪫";
      default: return "";
    }
  }

  function formatMinutes(min: number): string {
    if (min < 60) return `${min}m`;
    const h = Math.floor(min / 60);
    const m = min % 60;
    return m > 0 ? `${h}h${m}m` : `${h}h`;
  }

  // Group by day
  function extractDate(dt: string): string {
    // Handle both "2026-03-27T18:13" and "2026-03-27 18:13" formats
    return dt.split(/[T ]/)[0] || "unknown";
  }

  function groupByDay(list: Session[]): { day: string; label: string; sessions: Session[] }[] {
    const groups: Map<string, Session[]> = new Map();
    for (const s of list) {
      const day = extractDate(s.opened_at);
      if (!groups.has(day)) groups.set(day, []);
      groups.get(day)!.push(s);
    }
    const today = new Date().toISOString().split("T")[0];
    const yesterday = new Date(Date.now() - 86400000).toISOString().split("T")[0];
    return [...groups.entries()].map(([day, sessions]) => ({
      day,
      label: day === today ? "Aujourd'hui" : day === yesterday ? "Hier" : day,
      sessions,
    }));
  }

  let grouped = $derived(groupByDay(filtered));

  // Duration calc
  function duration(opened: string, closed: string): string {
    if (!opened || !closed) return "";
    try {
      const diff = new Date(closed).getTime() - new Date(opened).getTime();
      if (diff < 0) return "";
      const mins = Math.floor(diff / 60000);
      if (mins < 60) return `${mins}m`;
      const hours = Math.floor(mins / 60);
      const remMins = mins % 60;
      return remMins > 0 ? `${hours}h${remMins}m` : `${hours}h`;
    } catch { return ""; }
  }

  // Known palette
  // Sessions V2 (ADR-047) — 4 types
  const TYPE_COLORS: Record<string, string> = {
    work: "var(--accent-green)",
    brain: "var(--accent-violet)",
    explore: "var(--accent-cyan)",
    pilote: "var(--accent-yellow)",
    // Legacy types (claims pre-migration) — backward compat
    navigate: "var(--accent-cyan)",
    "edit-brain": "var(--accent-violet)",
    brainstorm: "var(--accent-pink)",
    deploy: "var(--accent-yellow)",
    debug: "var(--accent-red, #ff6b6b)",
    coach: "var(--accent-violet)",
    audit: "var(--accent-cyan)",
  };

  const TYPE_TOOLTIPS: Record<string, string> = {
    work: "Je produis — code, deploy, debug, infra",
    brain: "Je construis le systeme — agents, kernel",
    explore: "Je reflechis — navigate, brainstorm, coach, audit",
    pilote: "J'orchestre — co-construction longue duree",
    // Legacy
    navigate: "Navigation (legacy → explore)",
    "edit-brain": "Edition brain (legacy → brain)",
    brainstorm: "Brainstorm (legacy → explore)",
    deploy: "Deploy (legacy → work)",
    debug: "Debug (legacy → work)",
    coach: "Coaching (legacy → explore)",
    audit: "Audit (legacy → explore)",
  };

  function typeColor(t: string): string {
    return TYPE_COLORS[t] || "var(--accent-cyan)";
  }

  function typeTooltip(t: string): string {
    return TYPE_TOOLTIPS[t] || t;
  }

  function formatTime(dt: string): string {
    if (!dt) return "";
    const parts = dt.split(/[T ]/);
    return parts[1]?.substring(0, 5) || "";
  }

  function resultIcon(result: string): string {
    switch (result) {
      case "success": return "✅";
      case "partial": return "🟡";
      case "failed": return "❌";
      default: return "";
    }
  }
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>← Back</button>
    <h2>⏱️ Sessions</h2>
    <span class="total">{filtered.length}/{sessions.length}</span>
  </div>

  <!-- Stats -->
  <div class="stats-bar">
    <div class="stat" title="Nombre total de sessions tracees">
      <span class="stat-value">{stats.total}</span>
      <span class="stat-label">total</span>
    </div>
    <div class="stat" title="Sessions actuellement ouvertes">
      <span class="stat-value open">{stats.open}</span>
      <span class="stat-label">open</span>
    </div>
    <div class="stat" title="Sessions terminees">
      <span class="stat-value">{stats.closed}</span>
      <span class="stat-label">closed</span>
    </div>
    <div class="stat" title="Sessions terminees avec succes">
      <span class="stat-value success">{stats.success}</span>
      <span class="stat-label">success</span>
    </div>
    <div class="stat" title="Types de session differents">
      <span class="stat-value">{stats.types}</span>
      <span class="stat-label">types</span>
    </div>
    {#if stats.projects > 0}
      <div class="stat" title="Projets distincts">
        <span class="stat-value">{stats.projects}</span>
        <span class="stat-label">projets</span>
      </div>
    {/if}
    {#if stats.totalMinutes > 0}
      <div class="stat" title="Temps total enregistre">
        <span class="stat-value accent">{formatMinutes(stats.totalMinutes)}</span>
        <span class="stat-label">total</span>
      </div>
    {/if}
  </div>

  <!-- Heatmap -->
  <SessionHeatmap {brainPath} selectedDay={dayFilter} onDaySelect={(d) => dayFilter = d} />

  <!-- Filters -->
  <div class="toolbar">
    <div class="filter-group">
      <span class="toolbar-label">Status</span>
      <button class="chip" class:active={statusFilter === "all"} onclick={() => (statusFilter = "all")} title="Toutes les sessions">All</button>
      <button class="chip" class:active={statusFilter === "open"} onclick={() => (statusFilter = "open")} title="Sessions en cours">🟢 Open</button>
      <button class="chip" class:active={statusFilter === "closed"} onclick={() => (statusFilter = "closed")} title="Sessions terminees">Closed</button>
    </div>

    {#if allTypes.length > 0}
      <div class="filter-group">
        <span class="toolbar-label">Type</span>
        <select class="type-select" bind:value={typeFilter}>
          <option value="all">All types</option>
          {#each allTypes as t}
            <option value={t}>{t}</option>
          {/each}
        </select>
      </div>
    {/if}

    {#if allProjects.length > 0}
      <div class="filter-group">
        <span class="toolbar-label">Projet</span>
        <select class="type-select" bind:value={projectFilter}>
          <option value="all">All projects</option>
          {#each allProjects as p}
            <option value={p}>{p}</option>
          {/each}
        </select>
      </div>
    {/if}

    {#if allTags.length > 0}
      <div class="filter-group">
        <span class="toolbar-label">Tag</span>
        <select class="type-select" bind:value={tagFilter}>
          <option value="all">All tags</option>
          {#each allTags as t}
            <option value={t}>{t}</option>
          {/each}
        </select>
      </div>
    {/if}
  </div>

  <!-- Grouped list -->
  <div class="list">
    {#each grouped as group}
      <div class="day-header">
        <span class="day-label">{group.label}</span>
        <span class="day-count">{group.sessions.length} session{group.sessions.length > 1 ? "s" : ""}</span>
      </div>
      {#each group.sessions as session}
        <div class="session-block" class:expanded={expandedSession === session.sess_id} class:is-open={session.status === "open"}>
          <button class="session-row" onclick={() => expandedSession = expandedSession === session.sess_id ? null : session.sess_id}>
            <span class="expand-icon">{expandedSession === session.sess_id ? "▾" : "▸"}</span>
            <span class="dot" class:open={session.status === "open"}></span>
            <span class="sess-time" title="Heure d'ouverture">{formatTime(session.opened_at)}</span>
            <span class="sess-type" style="color: {typeColor(session.claim_type)}; border-color: {typeColor(session.claim_type)}" title={typeTooltip(session.claim_type)}>{session.claim_type}</span>
            <span class="sess-id" title={session.sess_id}>{session.sess_id.replace(/^sess-\d{8}-\d{4}-/, "")}</span>
            <span class="spacer"></span>
            {#if session.project}
              <span class="project-badge" style="color: {projectColor(session.project)}; border-color: {projectColor(session.project)}" title="Projet : {session.project}">{session.project}</span>
            {/if}
            {#if session.mode}
              <span class="mode-badge" title="Mode : {session.mode}">{session.mode}</span>
            {/if}
            {#if session.scope}
              <span class="sess-scope" title="Scope : {session.scope}">{session.scope}</span>
            {/if}
            {#if session.duration_min}
              <span class="duration" title="Duree : {formatMinutes(session.duration_min)}">{formatMinutes(session.duration_min)}</span>
            {:else if duration(session.opened_at, session.closed_at)}
              <span class="duration" title="Duree de la session">{duration(session.opened_at, session.closed_at)}</span>
            {/if}
            {#if session.energy}
              <span class="energy-badge" title="Energy : {session.energy}">{energyIcon(session.energy)}</span>
            {/if}
            {#if session.result}
              <span class="result-badge" title="Resultat : {session.result}">{resultIcon(session.result)}</span>
            {/if}
            <span class="sess-status" class:open={session.status === "open"}>{session.status}</span>
          </button>

          {#if expandedSession === session.sess_id}
            <div class="session-detail">
              <div class="detail-grid">
                <div class="detail-item">
                  <span class="detail-key">Session ID</span>
                  <span class="detail-val mono">{session.sess_id}</span>
                </div>
                <div class="detail-item">
                  <span class="detail-key">Ouvert</span>
                  <span class="detail-val">{session.opened_at}</span>
                </div>
                {#if session.closed_at}
                  <div class="detail-item">
                    <span class="detail-key">Ferme</span>
                    <span class="detail-val">{session.closed_at}</span>
                  </div>
                {/if}
                {#if duration(session.opened_at, session.closed_at)}
                  <div class="detail-item">
                    <span class="detail-key">Duree</span>
                    <span class="detail-val highlight">{duration(session.opened_at, session.closed_at)}</span>
                  </div>
                {/if}
                {#if session.scope}
                  <div class="detail-item">
                    <span class="detail-key">Scope</span>
                    <span class="detail-val">{session.scope}</span>
                  </div>
                {/if}
                {#if session.handoff_level}
                  <div class="detail-item">
                    <span class="detail-key">Handoff</span>
                    <span class="detail-val">{session.handoff_level}</span>
                  </div>
                {/if}
                {#if session.story_angle}
                  <div class="detail-item full">
                    <span class="detail-key">Story angle</span>
                    <span class="detail-val">{session.story_angle}</span>
                  </div>
                {/if}
                {#if session.instance}
                  <div class="detail-item">
                    <span class="detail-key">Instance</span>
                    <span class="detail-val mono">{session.instance}</span>
                  </div>
                {/if}
                {#if session.project}
                  <div class="detail-item">
                    <span class="detail-key">Projet</span>
                    <span class="detail-val" style="color: {projectColor(session.project)}">{session.project}</span>
                  </div>
                {/if}
                {#if session.duration_min}
                  <div class="detail-item">
                    <span class="detail-key">Duree (enrichi)</span>
                    <span class="detail-val highlight">{formatMinutes(session.duration_min)}</span>
                  </div>
                {/if}
                {#if session.energy}
                  <div class="detail-item">
                    <span class="detail-key">Energy</span>
                    <span class="detail-val">{energyIcon(session.energy)} {session.energy}</span>
                  </div>
                {/if}
                {#if session.intention}
                  <div class="detail-item">
                    <span class="detail-key">Intention</span>
                    <span class="detail-val mono">{session.intention}</span>
                  </div>
                {/if}
                {#if session.tags}
                  <div class="detail-item">
                    <span class="detail-key">Tags</span>
                    <span class="detail-val">{session.tags}</span>
                  </div>
                {/if}
                {#if session.deliverables}
                  <div class="detail-item full">
                    <span class="detail-key">Deliverables</span>
                    <span class="detail-val">{session.deliverables}</span>
                  </div>
                {/if}
              </div>
            </div>
          {/if}
        </div>
      {/each}
    {/each}
    {#if filtered.length === 0}
      <p class="empty">{statusFilter === "open" ? "No open sessions" : "No sessions found"}</p>
    {/if}
    {#if hasMore}
      <button class="load-more" onclick={loadMore}>Charger plus (+50)</button>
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
  .stat-value.open { color: var(--accent-green) }
  .stat-value.success { color: var(--accent-green) }
  .stat-label { font-size: 0.6rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em }

  .toolbar { display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center; margin-bottom: 0.75rem; padding: 0.5rem 0.75rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius) }
  .filter-group { display: flex; align-items: center; gap: 0.35rem }
  .toolbar-label { font-size: 0.65rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; margin-right: 0.25rem }
  .chip { padding: 0.25rem 0.6rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 12px; color: var(--text-muted); cursor: pointer; font-size: 0.7rem; transition: all 0.2s; white-space: nowrap }
  .chip:hover { border-color: var(--accent-violet); color: var(--text-primary) }
  .chip.active { border-color: var(--accent-violet); color: var(--accent-violet); background: rgba(201, 160, 255, 0.1) }
  .type-select { padding: 0.2rem 0.5rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 8px; color: var(--text-primary); font-size: 0.7rem; cursor: pointer; outline: none }
  .type-select:focus { border-color: var(--accent-violet) }

  /* Day grouping */
  .day-header { display: flex; align-items: center; gap: 0.5rem; padding: 0.4rem 0; margin-top: 0.3rem }
  .day-label { font-size: 0.7rem; font-family: var(--font-mono); font-weight: 600; color: var(--accent-violet) }
  .day-count { font-size: 0.6rem; color: var(--text-muted) }

  .list { display: flex; flex-direction: column; gap: 0.15rem }
  .session-block { border-radius: var(--radius); overflow: hidden }
  .session-block.expanded { border: 1px solid var(--accent-violet) }
  .session-block.is-open { border-left: 3px solid var(--accent-green) }
  .session-row { display: flex; align-items: center; gap: 0.5rem; width: 100%; padding: 0.4rem 0.75rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); font-size: 0.8rem; transition: background 0.2s; cursor: pointer; color: var(--text-primary); text-align: left }
  .session-block.expanded .session-row { border-radius: var(--radius) var(--radius) 0 0; border-color: var(--accent-violet); border-bottom: none }
  .session-row:hover { background: var(--bg-tertiary) }
  .expand-icon { font-size: 0.7rem; color: var(--text-muted); width: 0.8rem; flex-shrink: 0 }
  .dot { width: 6px; height: 6px; border-radius: 50%; background: var(--text-muted); flex-shrink: 0 }
  .dot.open { background: var(--accent-green); box-shadow: 0 0 4px var(--accent-green) }
  .sess-time { font-size: 0.65rem; font-family: var(--font-mono); color: var(--text-muted); flex-shrink: 0; min-width: 35px }
  .sess-type { font-size: 0.6rem; padding: 0.1rem 0.35rem; background: transparent; border: 1px solid; border-radius: 4px; flex-shrink: 0 }
  .sess-id { font-family: var(--font-mono); font-size: 0.7rem; color: var(--accent-cyan); overflow: hidden; text-overflow: ellipsis; white-space: nowrap }
  .spacer { flex: 1 }
  .mode-badge { font-size: 0.55rem; padding: 0.1rem 0.3rem; border-radius: 3px; background: var(--bg-primary); border: 1px solid var(--border); color: var(--text-muted) }
  .sess-scope { font-size: 0.6rem; color: var(--text-muted); max-width: 140px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap }
  .duration { font-size: 0.6rem; font-family: var(--font-mono); color: var(--accent-yellow); flex-shrink: 0; padding: 0.1rem 0.3rem; background: rgba(232, 200, 122, 0.1); border-radius: 3px }
  .project-badge { font-size: 0.55rem; padding: 0.1rem 0.35rem; border: 1px solid; border-radius: 4px; flex-shrink: 0; font-family: var(--font-mono) }
  .energy-badge { font-size: 0.7rem; flex-shrink: 0 }
  .result-badge { font-size: 0.7rem; flex-shrink: 0 }
  .stat-value.accent { color: var(--accent-yellow) }
  .sess-status { font-size: 0.55rem; padding: 0.1rem 0.3rem; border-radius: 3px; background: var(--bg-primary); color: var(--text-muted); border: 1px solid var(--border); flex-shrink: 0 }
  .sess-status.open { background: rgba(80, 200, 120, 0.15); color: var(--accent-green); border-color: rgba(80, 200, 120, 0.3) }
  /* Detail panel */
  .session-detail { padding: 0.6rem 0.75rem; background: var(--bg-tertiary); border: 1px solid var(--accent-violet); border-top: none; border-radius: 0 0 var(--radius) var(--radius) }
  .detail-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 0.3rem 1rem }
  .detail-item { display: flex; flex-direction: column; gap: 0.1rem }
  .detail-item.full { grid-column: 1 / -1 }
  .detail-key { font-size: 0.55rem; color: var(--accent-violet); text-transform: uppercase; letter-spacing: 0.05em; font-family: var(--font-mono) }
  .detail-val { font-size: 0.75rem; color: var(--text-primary) }
  .detail-val.mono { font-family: var(--font-mono); font-size: 0.7rem; color: var(--accent-cyan) }
  .detail-val.highlight { color: var(--accent-yellow); font-weight: 600 }

  .empty { text-align: center; color: var(--text-muted); padding: 2rem; font-style: italic }
  .load-more { display: block; margin: 1rem auto; padding: 0.4rem 1.2rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.75rem; font-family: var(--font-mono); transition: all 0.2s }
  .load-more:hover { border-color: var(--accent-violet); color: var(--accent-violet) }
</style>
