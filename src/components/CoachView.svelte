<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  interface Props { brainPath: string; onBack: () => void }
  let { brainPath, onBack }: Props = $props();

  interface SkillItem { name: string; level: string }
  interface SkillDomain { domain: string; acquired: number; in_progress: number; not_started: number; skills: SkillItem[] }
  interface CoachData {
    level: string;
    ratio_alert: string;
    objectives: { name: string; domain: string; signal: string }[];
    skills: SkillDomain[];
    milestones: { done: number; in_progress: number; to_reach: number };
    session_types: [string, number][];
    total_sessions: number;
    recent_journal: { date: string; preview: string }[];
    patterns: { date: string; pattern: string; resolved: boolean }[];
    metabolism: {
      entries: { date: string; session: string; session_type: string; mode: string; health_score: number | null; handoff: string; notes: string }[];
      total_sessions: number;
      use_brain_count: number;
      build_brain_count: number;
      ratio_7d: number | null;
      avg_health: number | null;
    };
  }

  let data: CoachData | null = $state(null);
  let loading = $state(true);
  let expandedDomain: string | null = $state(null);

  async function load() {
    try {
      data = await invoke("get_coach_data", { brainPath });
    } catch (e) {
      console.error("Coach data error:", e);
    }
    loading = false;
  }
  load();

  let milestoneTotal = $derived(data ? data.milestones.done + data.milestones.in_progress + data.milestones.to_reach : 0);
  let milestonePct = $derived(milestoneTotal > 0 ? Math.round((data!.milestones.done / milestoneTotal) * 100) : 0);
  let totalSkills = $derived(data ? data.skills.reduce((s, d) => s + d.acquired + d.in_progress + d.not_started, 0) : 0);
  let totalAcquired = $derived(data ? data.skills.reduce((s, d) => s + d.acquired, 0) : 0);

  // Metabolism
  let scoredEntries = $derived(data ? data.metabolism.entries.filter(e => e.health_score !== null) : []);
  let maxScore = $derived(scoredEntries.length > 0 ? Math.max(...scoredEntries.map(e => e.health_score!)) : 1);
  let ratioLabel = $derived(() => {
    if (!data || data.metabolism.ratio_7d === null) return "N/A";
    const r = data.metabolism.ratio_7d;
    if (r >= 0.4) return "sain";
    if (r >= 0.2) return "build dominant";
    return "boucle narcissique";
  });

  function scoreColor(score: number): string {
    if (score >= 1.2) return "var(--accent-green)";
    if (score >= 0.8) return "var(--accent-yellow)";
    return "var(--accent-red, #ff6464)";
  }

  const DAY_NAMES = ["Dim", "Lun", "Mar", "Mer", "Jeu", "Ven", "Sam"];
  function shortDate(dateStr: string): string {
    const d = new Date(dateStr);
    if (isNaN(d.getTime())) return "";
    return `${DAY_NAMES[d.getDay()]} ${d.getDate()}`;
  }

  const DOMAIN_ICONS: Record<string, string> = {
    Backend: "🔧",
    Frontend: "🎨",
    Devops: "🚀",
    Agents: "🧠",
    Data: "📊",
    Gamedev: "🎮",
  };

  function domainIcon(domain: string): string {
    return DOMAIN_ICONS[domain] || "📦";
  }

  function skillColor(level: string): string {
    switch (level) {
      case "acquired": return "var(--accent-green)";
      case "in_progress": return "var(--accent-yellow)";
      default: return "var(--text-muted)";
    }
  }

  function skillIcon(level: string): string {
    switch (level) {
      case "acquired": return "✅";
      case "in_progress": return "🔄";
      default: return "⬜";
    }
  }
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>← Dashboard</button>
    <h2>🎓 Coach</h2>
  </div>

  {#if loading}
    <p class="muted">Loading coach data...</p>
  {:else if data}

    <!-- Level & Ratio -->
    <div class="hero">
      <div class="level-card">
        <span class="level-icon">🎯</span>
        <div class="level-text">
          <span class="level-label">Niveau actuel</span>
          <span class="level-value">{data.level.length > 80 ? data.level.slice(0, 80) + "..." : data.level}</span>
        </div>
      </div>
      {#if data.ratio_alert}
        <div class="ratio-alert" class:alert-red={data.ratio_alert.includes("🔴")} class:alert-green={!data.ratio_alert.includes("🔴")}>
          <span class="ratio-icon">{data.ratio_alert.includes("🔴") ? "⚠️" : "✅"}</span>
          <span class="ratio-text">{data.ratio_alert}</span>
        </div>
      {/if}
    </div>

    <!-- Stats Row -->
    <div class="stats-row">
      <div class="stat-card">
        <span class="stat-big">{data.total_sessions}</span>
        <span class="stat-sub">sessions</span>
      </div>
      <div class="stat-card">
        <span class="stat-big">{data.milestones.done}</span>
        <span class="stat-sub">milestones</span>
      </div>
      <div class="stat-card">
        <span class="stat-big">{totalAcquired}/{totalSkills}</span>
        <span class="stat-sub">skills acquis</span>
      </div>
      <div class="stat-card">
        <span class="stat-big">{data.objectives.length}</span>
        <span class="stat-sub">objectifs</span>
      </div>
    </div>

    <!-- Metabolism -->
    {#if data.metabolism.entries.length > 0}
      <section class="card">
        <h3>💊 Metabolism — {data.metabolism.total_sessions} sessions</h3>

        <div class="metab-stats">
          <div class="metab-stat">
            <span class="metab-value" class:metab-red={data.metabolism.ratio_7d !== null && data.metabolism.ratio_7d < 0.3}>
              {data.metabolism.ratio_7d !== null ? (data.metabolism.ratio_7d * 100).toFixed(0) + "%" : "N/A"}
            </span>
            <span class="metab-label">use-brain ratio (10 dernières)</span>
          </div>
          <div class="metab-stat">
            <span class="metab-value">{data.metabolism.avg_health !== null ? data.metabolism.avg_health.toFixed(2) : "—"}</span>
            <span class="metab-label">health score moyen</span>
          </div>
          <div class="metab-stat">
            <span class="metab-value">{data.metabolism.use_brain_count}</span>
            <span class="metab-label">use-brain</span>
          </div>
          <div class="metab-stat">
            <span class="metab-value">{data.metabolism.build_brain_count}</span>
            <span class="metab-label">build-brain</span>
          </div>
        </div>

        <!-- Health Score Timeline -->
        <div class="metab-timeline">
          <div class="timeline-label">health_score</div>
          <div class="timeline-chart">
            {#each data.metabolism.entries.slice(-20) as entry, i}
              {@const prev = i > 0 ? data.metabolism.entries.slice(-20)[i - 1] : null}
              {@const showDate = !prev || prev.date !== entry.date}
              <div class="timeline-col">
                <div class="timeline-bar-wrapper" title="{entry.session}\n{entry.date} — {entry.session_type}\nhealth: {entry.health_score ?? '—'}\n{entry.notes}">
                  {#if entry.health_score !== null}
                    <div
                      class="timeline-bar"
                      style="height: {(entry.health_score / maxScore) * 100}%; background: {scoreColor(entry.health_score)}"
                    ></div>
                  {:else}
                    <div class="timeline-bar missing">?</div>
                  {/if}
                </div>
                <span class="timeline-date" class:use={entry.session_type === "use-brain"}>
                  {showDate ? shortDate(entry.date) : ""}
                </span>
              </div>
            {/each}
          </div>
          </div>
      </section>
    {/if}

    <!-- Milestone Progress -->
    <section class="card">
      <h3>🏔️ Milestones — Junior → Intermédiaire</h3>
      <div class="milestone-bar">
        <div class="milestone-fill done" style="width: {milestonePct}%"></div>
        <div class="milestone-fill progress" style="width: {milestoneTotal > 0 ? (data.milestones.in_progress / milestoneTotal) * 100 : 0}%"></div>
      </div>
      <div class="milestone-legend">
        <span class="legend-item"><span class="dot done"></span> {data.milestones.done} franchis</span>
        <span class="legend-item"><span class="dot progress"></span> {data.milestones.in_progress} en cours</span>
        <span class="legend-item"><span class="dot todo"></span> {data.milestones.to_reach} à atteindre</span>
        <span class="legend-pct">{milestonePct}%</span>
      </div>
    </section>

    <!-- Skills Matrix -->
    <section class="card">
      <h3>🧬 Matrice Skills</h3>
      <div class="skills-grid">
        {#each data.skills as domain}
          <button class="skill-domain" onclick={() => expandedDomain = expandedDomain === domain.domain ? null : domain.domain}>
            <div class="domain-header">
              <span class="domain-icon">{domainIcon(domain.domain)}</span>
              <span class="domain-name">{domain.domain}</span>
              <span class="domain-expand">{expandedDomain === domain.domain ? "▾" : "▸"}</span>
            </div>
            <div class="domain-bar">
              {#if domain.acquired + domain.in_progress + domain.not_started > 0}
                <div class="bar-fill acquired" style="width: {(domain.acquired / (domain.acquired + domain.in_progress + domain.not_started)) * 100}%"></div>
                <div class="bar-fill in-progress" style="width: {(domain.in_progress / (domain.acquired + domain.in_progress + domain.not_started)) * 100}%"></div>
              {/if}
            </div>
            <div class="domain-counts">
              <span class="count-acquired">{domain.acquired}✅</span>
              <span class="count-progress">{domain.in_progress}🔄</span>
              <span class="count-todo">{domain.not_started}⬜</span>
            </div>
          </button>
          {#if expandedDomain === domain.domain}
            <div class="domain-detail">
              {#each domain.skills as skill}
                <div class="skill-row">
                  <span class="skill-icon">{skillIcon(skill.level)}</span>
                  <span class="skill-name" style="color: {skillColor(skill.level)}">{skill.name}</span>
                </div>
              {/each}
            </div>
          {/if}
        {/each}
      </div>
    </section>

    <!-- Objectives -->
    {#if data.objectives.length > 0}
      <section class="card">
        <h3>🎯 Objectifs actifs</h3>
        <div class="objectives-list">
          {#each data.objectives as obj}
            <div class="objective-row">
              <span class="obj-domain">{obj.domain}</span>
              <span class="obj-name">{obj.name}</span>
              <span class="obj-signal" title={obj.signal}>📍</span>
            </div>
          {/each}
        </div>
      </section>
    {/if}

    <!-- Session Distribution -->
    {#if data.session_types.length > 0}
      <section class="card">
        <h3>📊 Sessions ({data.total_sessions} total)</h3>
        <div class="session-types">
          {#each data.session_types.slice(0, 8) as [type_, count]}
            <div class="type-row">
              <span class="type-name">{type_}</span>
              <div class="type-bar-bg">
                <div class="type-bar-fill" style="width: {(count / data.total_sessions) * 100}%"></div>
              </div>
              <span class="type-count">{count}</span>
            </div>
          {/each}
        </div>
      </section>
    {/if}

    <!-- Recent Journal -->
    {#if data.recent_journal.length > 0}
      <section class="card">
        <h3>📓 Journal récent</h3>
        <div class="journal-list">
          {#each data.recent_journal as entry}
            <div class="journal-row">
              <span class="journal-date">{entry.date}</span>
              <span class="journal-preview">{entry.preview || "—"}</span>
            </div>
          {/each}
        </div>
      </section>
    {/if}

    <!-- Patterns -->
    {#if data.patterns.length > 0}
      <section class="card">
        <h3>🔁 Patterns détectés</h3>
        <div class="patterns-list">
          {#each data.patterns as p}
            <div class="pattern-row">
              <span class="pattern-status">{p.resolved ? "✅" : "⚠️"}</span>
              <span class="pattern-text">{p.pattern}</span>
              <span class="pattern-date">{p.date}</span>
            </div>
          {/each}
        </div>
      </section>
    {/if}

  {/if}
</div>

<style>
  .view { padding: 1rem 1.25rem; overflow-y: auto; height: 100% }
  .view-header { display: flex; align-items: center; gap: 1rem; margin-bottom: 1rem }
  .back { padding: 0.3rem 0.7rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.8rem; transition: all 0.2s }
  .back:hover { border-color: var(--accent-violet); color: var(--accent-violet) }
  h2 { font-size: 1rem; font-family: var(--font-mono); flex: 1 }
  .muted { color: var(--text-muted); font-style: italic; font-size: 0.8rem; padding: 2rem; text-align: center }

  /* Hero */
  .hero { display: flex; flex-direction: column; gap: 0.5rem; margin-bottom: 0.75rem }
  .level-card { display: flex; align-items: center; gap: 0.75rem; padding: 0.75rem 1rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius) }
  .level-icon { font-size: 1.5rem }
  .level-text { display: flex; flex-direction: column }
  .level-label { font-size: 0.6rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em }
  .level-value { font-size: 0.8rem; color: var(--text-primary); font-family: var(--font-mono); line-height: 1.4 }
  .ratio-alert { display: flex; align-items: center; gap: 0.5rem; padding: 0.5rem 0.75rem; border-radius: var(--radius); font-size: 0.75rem }
  .alert-red { background: rgba(239, 68, 68, 0.1); border: 1px solid rgba(239, 68, 68, 0.3); color: #f87171 }
  .alert-green { background: rgba(34, 197, 94, 0.1); border: 1px solid rgba(34, 197, 94, 0.3); color: #4ade80 }
  .ratio-icon { flex-shrink: 0 }
  .ratio-text { font-family: var(--font-mono); font-size: 0.7rem }

  /* Stats Row */
  .stats-row { display: grid; grid-template-columns: repeat(4, 1fr); gap: 0.5rem; margin-bottom: 0.75rem }
  .stat-card { display: flex; flex-direction: column; align-items: center; padding: 0.6rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius) }
  .stat-big { font-family: var(--font-mono); font-size: 1.3rem; font-weight: 700; color: var(--accent-violet) }
  .stat-sub { font-size: 0.55rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em }

  /* Cards */
  .card { background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); padding: 0.75rem 1rem; margin-bottom: 0.5rem }
  .card h3 { font-size: 0.85rem; font-family: var(--font-mono); color: var(--accent-violet); margin: 0 0 0.5rem }

  /* Metabolism */
  .metab-stats { display: grid; grid-template-columns: repeat(4, 1fr); gap: 0.5rem; margin-bottom: 0.75rem }
  .metab-stat { display: flex; flex-direction: column; align-items: center; padding: 0.4rem }
  .metab-value { font-family: var(--font-mono); font-size: 1.1rem; font-weight: 700; color: var(--accent-cyan) }
  .metab-value.metab-red { color: var(--accent-red, #ff6464) }
  .metab-label { font-size: 0.5rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.04em; text-align: center }

  .metab-timeline { margin-top: 0.25rem }
  .timeline-label { font-size: 0.6rem; color: var(--text-muted); font-family: var(--font-mono); margin-bottom: 0.3rem }
  .timeline-chart { display: flex; align-items: flex-end; gap: 2px; height: 60px; padding: 0 0.25rem }
  .timeline-col { flex: 1; display: flex; flex-direction: column; align-items: center; min-width: 0 }
  .timeline-bar-wrapper { width: 100%; display: flex; flex-direction: column; align-items: center; height: 60px; justify-content: flex-end; cursor: help }
  .timeline-bar { width: 100%; border-radius: 2px 2px 0 0; min-height: 2px; transition: height 0.3s }
  .timeline-bar.missing { height: 100%; background: repeating-linear-gradient(45deg, transparent, transparent 3px, rgba(150, 150, 150, 0.15) 3px, rgba(150, 150, 150, 0.15) 6px); border: 1px dashed var(--border); display: flex; align-items: center; justify-content: center; font-size: 0.55rem; color: var(--text-muted); font-family: var(--font-mono) }
  .timeline-date { font-size: 0.45rem; font-family: var(--font-mono); color: var(--text-muted); margin-top: 4px; white-space: nowrap; height: 12px }
  .timeline-date.use { color: var(--accent-green) }

  /* Milestone bar */
  .milestone-bar { height: 10px; background: var(--bg-primary); border-radius: 5px; display: flex; overflow: hidden; margin-bottom: 0.4rem }
  .milestone-fill.done { background: var(--accent-green) }
  .milestone-fill.progress { background: var(--accent-yellow) }
  .milestone-legend { display: flex; gap: 1rem; align-items: center; font-size: 0.65rem; color: var(--text-muted) }
  .legend-item { display: flex; align-items: center; gap: 0.25rem }
  .dot { width: 8px; height: 8px; border-radius: 50%; display: inline-block }
  .dot.done { background: var(--accent-green) }
  .dot.progress { background: var(--accent-yellow) }
  .dot.todo { background: var(--bg-primary); border: 1px solid var(--border) }
  .legend-pct { margin-left: auto; font-family: var(--font-mono); font-weight: 700; color: var(--accent-green) }

  /* Skills */
  .skills-grid { display: flex; flex-direction: column; gap: 0.3rem }
  .skill-domain { padding: 0.5rem 0.75rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); cursor: pointer; transition: all 0.2s; text-align: left; width: 100%; color: var(--text-primary) }
  .skill-domain:hover { border-color: var(--accent-violet) }
  .domain-header { display: flex; align-items: center; gap: 0.5rem; margin-bottom: 0.3rem }
  .domain-icon { font-size: 1rem }
  .domain-name { font-family: var(--font-mono); font-weight: 600; font-size: 0.8rem; flex: 1 }
  .domain-expand { font-size: 0.7rem; color: var(--text-muted) }
  .domain-bar { height: 6px; background: var(--bg-secondary); border-radius: 3px; display: flex; overflow: hidden; margin-bottom: 0.25rem }
  .bar-fill.acquired { background: var(--accent-green) }
  .bar-fill.in-progress { background: var(--accent-yellow) }
  .domain-counts { display: flex; gap: 0.6rem; font-size: 0.6rem; color: var(--text-muted) }

  .domain-detail { padding: 0.4rem 0.75rem; background: var(--bg-tertiary); border: 1px solid var(--border); border-top: none; border-radius: 0 0 var(--radius) var(--radius); margin-top: -0.3rem }
  .skill-row { display: flex; align-items: center; gap: 0.4rem; padding: 0.15rem 0; font-size: 0.75rem }
  .skill-icon { width: 1.2rem; text-align: center; flex-shrink: 0 }

  /* Objectives */
  .objectives-list { display: flex; flex-direction: column; gap: 0.2rem }
  .objective-row { display: flex; align-items: center; gap: 0.5rem; padding: 0.35rem 0; font-size: 0.75rem; border-bottom: 1px solid var(--border) }
  .objective-row:last-child { border-bottom: none }
  .obj-domain { font-size: 0.6rem; padding: 0.1rem 0.35rem; background: rgba(201, 160, 255, 0.1); border: 1px solid rgba(201, 160, 255, 0.25); border-radius: 4px; color: var(--accent-violet); flex-shrink: 0 }
  .obj-name { flex: 1; color: var(--text-primary) }
  .obj-signal { cursor: help; flex-shrink: 0 }

  /* Session types */
  .session-types { display: flex; flex-direction: column; gap: 0.25rem }
  .type-row { display: flex; align-items: center; gap: 0.5rem; font-size: 0.75rem }
  .type-name { width: 90px; font-family: var(--font-mono); color: var(--text-muted); flex-shrink: 0; text-align: right }
  .type-bar-bg { flex: 1; height: 6px; background: var(--bg-primary); border-radius: 3px; overflow: hidden }
  .type-bar-fill { height: 100%; background: var(--accent-violet); border-radius: 3px; min-width: 2px }
  .type-count { width: 25px; font-family: var(--font-mono); font-size: 0.65rem; color: var(--text-muted) }

  /* Journal */
  .journal-list { display: flex; flex-direction: column; gap: 0.2rem }
  .journal-row { display: flex; align-items: center; gap: 0.75rem; padding: 0.3rem 0; border-bottom: 1px solid var(--border); font-size: 0.75rem }
  .journal-row:last-child { border-bottom: none }
  .journal-date { font-family: var(--font-mono); color: var(--accent-cyan); flex-shrink: 0; font-size: 0.7rem }
  .journal-preview { color: var(--text-secondary); flex: 1 }

  /* Patterns */
  .patterns-list { display: flex; flex-direction: column; gap: 0.2rem }
  .pattern-row { display: flex; align-items: center; gap: 0.5rem; padding: 0.3rem 0; border-bottom: 1px solid var(--border); font-size: 0.75rem }
  .pattern-row:last-child { border-bottom: none }
  .pattern-status { flex-shrink: 0 }
  .pattern-text { flex: 1; color: var(--text-primary) }
  .pattern-date { font-family: var(--font-mono); color: var(--text-muted); font-size: 0.65rem; flex-shrink: 0 }
</style>
