<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import SessionHeatmap from "./SessionHeatmap.svelte";

  type ViewState = string | { project: string } | { intention: string } | { adr: string };

  interface Props { brainPath: string; onBack: () => void; navigate?: (target: ViewState) => void; refreshTick?: number }
  let { brainPath, onBack, navigate, refreshTick = 0 }: Props = $props();

  interface SessionClaim {
    sess_id: string;
    claim_type: string;
    status: string;
    opened_at: string;
    project: string;
    energy: string;
    duration_min: number | null;
    tags: string;
    type?: string;
  }

  interface HeatmapDay {
    date: string;
    count: number;
    types: string[];
  }

  let sessions: SessionClaim[] = $state([]);
  let heatmap: HeatmapDay[] = $state([]);
  let loading = $state(true);

  // Derived analytics
  let timeByProject = $derived(computeTimeByProject(sessions));
  let sessionsByType = $derived(computeByField(sessions, s => s.claim_type || s.type || "?"));
  let energyDistribution = $derived(computeByField(sessions.filter(s => s.energy), s => s.energy));
  let tagsCloud = $derived(computeTags(sessions));
  let totalHours = $derived(Math.round(sessions.reduce((s, c) => s + (c.duration_min || 0), 0) / 60));
  let avgSessionMin = $derived((() => {
    const withDuration = sessions.filter(s => s.duration_min && s.duration_min > 0);
    return withDuration.length > 0 ? Math.round(withDuration.reduce((s, c) => s + (c.duration_min || 0), 0) / withDuration.length) : 0;
  })());
  let streak = $derived(computeStreak(heatmap));
  let activeDays7d = $derived(heatmap.slice(-7).filter(d => d.count > 0).length);
  let sessions7d = $derived(heatmap.slice(-7).reduce((s, d) => s + d.count, 0));

  function computeStreak(days: HeatmapDay[]): number {
    if (days.length === 0) return 0;
    let count = 0;
    const sorted = [...days].sort((a, b) => b.date.localeCompare(a.date));
    const today = new Date().toISOString().split("T")[0];
    let expected = today;
    for (const day of sorted) {
      if (day.date === expected && day.count > 0) {
        count++;
        const d = new Date(expected);
        d.setDate(d.getDate() - 1);
        expected = d.toISOString().split("T")[0];
      } else if (day.date < expected) {
        break;
      }
    }
    return count;
  }

  function computeTimeByProject(claims: SessionClaim[]): [string, number][] {
    const map = new Map<string, number>();
    for (const c of claims) {
      const proj = c.project || "(sans projet)";
      map.set(proj, (map.get(proj) ?? 0) + (c.duration_min ?? 0));
    }
    return [...map.entries()].sort((a, b) => b[1] - a[1]).slice(0, 10);
  }

  function computeByField(claims: SessionClaim[], fn: (c: SessionClaim) => string): [string, number][] {
    const map = new Map<string, number>();
    for (const c of claims) {
      const key = fn(c);
      if (key) map.set(key, (map.get(key) ?? 0) + 1);
    }
    return [...map.entries()].sort((a, b) => b[1] - a[1]);
  }

  function computeTags(claims: SessionClaim[]): [string, number][] {
    const map = new Map<string, number>();
    for (const c of claims) {
      if (!c.tags) continue;
      for (const tag of c.tags.split(",")) {
        const t = tag.trim();
        if (t) map.set(t, (map.get(t) ?? 0) + 1);
      }
    }
    return [...map.entries()].sort((a, b) => b[1] - a[1]).slice(0, 20);
  }

  function barWidth(value: number, max: number): string {
    return max > 0 ? `${Math.max(4, (value / max) * 100)}%` : "4%";
  }

  $effect(() => {
    refreshTick;
    load();
  });

  async function load() {
    loading = true;
    try {
      const [s, h] = await Promise.all([
        invoke("get_sessions", { brainPath, limit: 500 }) as Promise<SessionClaim[]>,
        invoke("get_sessions_heatmap", { brainPath, days: 90 }) as Promise<HeatmapDay[]>,
      ]);
      sessions = s;
      heatmap = h;
    } catch {}
    loading = false;
  }
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>&larr; Dashboard</button>
    <h2>Analytics</h2>
    <span class="badge">{sessions.length} sessions</span>
  </div>

  {#if loading}
    <div class="loading">Loading...</div>
  {:else}
    <!-- Summary -->
    <div class="section">
      <h3>Resume</h3>
      <div class="metrics-row">
        <div class="metric">
          <span class="metric-value">{streak}</span>
          <span class="metric-label">jours streak</span>
        </div>
        <div class="metric">
          <span class="metric-value">{activeDays7d}/7</span>
          <span class="metric-label">jours actifs</span>
        </div>
        <div class="metric">
          <span class="metric-value">{sessions7d}</span>
          <span class="metric-label">sessions 7j</span>
        </div>
        <div class="metric">
          <span class="metric-value">{totalHours}h</span>
          <span class="metric-label">temps total</span>
        </div>
        <div class="metric">
          <span class="metric-value">{avgSessionMin}m</span>
          <span class="metric-label">duree moyenne</span>
        </div>
        <div class="metric">
          <span class="metric-value">{sessions.length}</span>
          <span class="metric-label">sessions total</span>
        </div>
      </div>
    </div>

    <!-- Heatmap -->
    <SessionHeatmap {brainPath} selectedDay={null} onDaySelect={() => {}} />

    <!-- Time by project -->
    <div class="section">
      <h3>Temps par projet</h3>
      <div class="bar-chart">
        {#each timeByProject as [project, minutes]}
          {@const maxMin = timeByProject[0]?.[1] ?? 1}
          <div class="bar-row">
            <span class="bar-label clickable" onclick={() => navigate?.({ project })}>{project}</span>
            <div class="bar-track">
              <div class="bar-fill" style="width: {barWidth(minutes, maxMin)}"></div>
            </div>
            <span class="bar-value">{Math.round(minutes / 60)}h{minutes % 60}m</span>
          </div>
        {/each}
        {#if timeByProject.length === 0}
          <p class="empty">Aucune donnee de duree</p>
        {/if}
      </div>
    </div>

    <!-- Sessions by type -->
    <div class="section">
      <h3>Sessions par type</h3>
      <div class="chips">
        {#each sessionsByType as [type, count]}
          <span class="chip type-{type}">{type} ({count})</span>
        {/each}
      </div>
    </div>

    <!-- Energy distribution -->
    {#if energyDistribution.length > 0}
      <div class="section">
        <h3>Energy</h3>
        <div class="chips">
          {#each energyDistribution as [energy, count]}
            <span class="chip">{energy} ({count})</span>
          {/each}
        </div>
      </div>
    {/if}

    <!-- Tags cloud -->
    {#if tagsCloud.length > 0}
      <div class="section">
        <h3>Tags</h3>
        <div class="tags-cloud">
          {#each tagsCloud as [tag, count]}
            {@const maxCount = tagsCloud[0]?.[1] ?? 1}
            {@const size = 0.6 + (count / maxCount) * 0.5}
            <span class="tag" style="font-size: {size}rem">{tag} <sup>{count}</sup></span>
          {/each}
        </div>
      </div>
    {/if}
  {/if}
</div>

<style>
  .view { padding: 1rem 1.5rem; overflow-y: auto; height: 100% }
  .view-header { display: flex; align-items: center; gap: 0.75rem; margin-bottom: 1.5rem }
  .back { padding: 0.3rem 0.7rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.8rem; transition: all 0.2s }
  .back:hover { border-color: var(--accent-violet); color: var(--accent-violet) }
  h2 { font-size: 1.1rem; font-family: var(--font-mono); flex: 1; margin: 0 }
  .badge { font-size: 0.7rem; padding: 0.15rem 0.5rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: 8px; color: var(--text-muted); font-family: var(--font-mono) }
  .loading { color: var(--text-muted); font-style: italic; padding: 2rem }

  .section { margin-bottom: 1.5rem }
  .section h3 { font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); margin: 0 0 0.6rem 0; font-family: var(--font-mono) }

  .metrics-row { display: flex; flex-wrap: wrap; gap: 0.75rem }
  .metric { display: flex; flex-direction: column; align-items: center; padding: 0.6rem 1rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); min-width: 80px }
  .metric-value { font-size: 1.4rem; font-weight: 700; color: var(--accent-violet); font-family: var(--font-mono) }
  .metric-label { font-size: 0.6rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.03em; margin-top: 0.15rem }

  .bar-chart { display: flex; flex-direction: column; gap: 0.35rem }
  .bar-row { display: flex; align-items: center; gap: 0.5rem }
  .bar-label { font-size: 0.7rem; color: var(--text-primary); font-family: var(--font-mono); min-width: 120px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis }
  .bar-label.clickable { cursor: pointer }
  .bar-label.clickable:hover { color: var(--accent-violet) }
  .bar-track { flex: 1; height: 16px; background: var(--bg-secondary); border-radius: 4px; overflow: hidden }
  .bar-fill { height: 100%; background: var(--accent-violet); border-radius: 4px; opacity: 0.7; transition: width 0.3s }
  .bar-value { font-size: 0.65rem; color: var(--text-muted); font-family: var(--font-mono); min-width: 50px; text-align: right }
  .empty { font-size: 0.75rem; color: var(--text-muted); font-style: italic }

  .chips { display: flex; flex-wrap: wrap; gap: 0.3rem }
  .chip { padding: 0.2rem 0.5rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: 10px; font-size: 0.65rem; color: var(--text-muted) }
  .chip.type-work { border-color: var(--accent-violet); color: var(--accent-violet) }
  .chip.type-brain { border-color: var(--accent-cyan, #89dceb); color: var(--accent-cyan, #89dceb) }
  .chip.type-explore { border-color: var(--accent-green, #9adba8); color: var(--accent-green, #9adba8) }
  .chip.type-pilote { border-color: var(--accent-yellow, #e8c87a); color: var(--accent-yellow, #e8c87a) }

  .tags-cloud { display: flex; flex-wrap: wrap; gap: 0.4rem; align-items: baseline }
  .tag { color: var(--text-muted); font-family: var(--font-mono); transition: color 0.2s; cursor: default }
  .tag:hover { color: var(--accent-violet) }
  .tag sup { font-size: 0.5em; color: var(--accent-violet); opacity: 0.7 }
</style>
