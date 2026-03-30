<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  type ViewState = string | { project: string } | { intention: string } | { adr: string };

  interface Props { brainPath: string; onBack: () => void; navigate?: (target: ViewState) => void }
  let { brainPath, onBack, navigate }: Props = $props();

  interface Overview {
    total_projects: number; active_projects: number;
    total_intentions: number; active_intentions: number; done_intentions: number;
    total_agents: number; commits_7d: number; open_sessions: number;
    kernel_version: string; brain_name: string;
    projects_by_status: [string, number][];
    projects_by_deploy: [string, number][];
    intentions_by_scope: [string, number][];
  }

  interface ServiceInfo {
    name: string;
    status: string;
    pid: number | null;
    uptime: string | null;
    cron: string | null;
  }

  let data: Overview | null = $state(null);
  let services: ServiceInfo[] = $state([]);

  async function load() {
    try {
      const [overview, svcs] = await Promise.all([
        invoke("get_overview", { brainPath }) as Promise<Overview>,
        invoke("get_services_v2", { brainPath }) as Promise<ServiceInfo[]>,
      ]);
      data = overview;
      services = svcs;
    } catch {}
  }
  load();

  function pct(done: number, total: number): number {
    return total > 0 ? Math.round((done / total) * 100) : 0;
  }
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>← Dashboard</button>
    <h2>📊 Overview</h2>
  </div>

  {#if data}
    <div class="identity">
      <span class="brain-name">{data.brain_name}</span>
      <span class="kernel">kernel v{data.kernel_version}</span>
    </div>

    <div class="metrics">
      <button class="metric-card clickable" onclick={() => navigate?.("projects")}>
        <span class="metric-value">{data.active_projects}</span>
        <span class="metric-label">Active projects</span>
        <span class="metric-sub">/ {data.total_projects} total</span>
      </button>

      <button class="metric-card clickable" onclick={() => navigate?.("intentions")}>
        <span class="metric-value">{data.active_intentions}</span>
        <span class="metric-label">Active intentions</span>
        <span class="metric-sub">/ {data.total_intentions} total</span>
      </button>

      <div class="metric-card accent">
        <span class="metric-value">{data.commits_7d}</span>
        <span class="metric-label">Commits (7d)</span>
      </div>

      <button class="metric-card clickable" onclick={() => navigate?.("sessions")}>
        <span class="metric-value">{data.open_sessions}</span>
        <span class="metric-label">Open sessions</span>
      </button>

      <button class="metric-card clickable" onclick={() => navigate?.("agents")}>
        <span class="metric-value">{data.total_agents}</span>
        <span class="metric-label">Agents</span>
      </button>

      <button class="metric-card clickable" onclick={() => navigate?.("intentions")}>
        <span class="metric-value">{data.done_intentions}</span>
        <span class="metric-label">Done</span>
        <span class="metric-sub">{pct(data.done_intentions, data.total_intentions)}% completion</span>
      </button>
    </div>

    <!-- Intentions progress bar -->
    <div class="progress-section">
      <div class="progress-header">
        <span>Intentions progress</span>
        <span class="progress-pct">{pct(data.done_intentions, data.total_intentions)}%</span>
      </div>
      <div class="progress-bar">
        <div class="progress-fill" style="width: {pct(data.done_intentions, data.total_intentions)}%"></div>
        <div class="progress-active" style="width: {pct(data.active_intentions, data.total_intentions)}%; left: {pct(data.done_intentions, data.total_intentions)}%"></div>
      </div>
      <div class="progress-legend">
        <span class="legend-item"><span class="legend-dot done"></span> Done ({data.done_intentions})</span>
        <span class="legend-item"><span class="legend-dot active"></span> Active ({data.active_intentions})</span>
        <span class="legend-item"><span class="legend-dot remaining"></span> Identified ({data.total_intentions - data.done_intentions - data.active_intentions})</span>
      </div>
    </div>
    <!-- Breakdowns -->
    <div class="breakdowns">
      {#if data.projects_by_status.length > 0}
        <div class="breakdown-card">
          <h3>Projects by status</h3>
          <div class="breakdown-bars">
            {#each data.projects_by_status as [label, count]}
              <div class="bar-row">
                <span class="bar-label">{label}</span>
                <div class="bar-track">
                  <div class="bar-fill status-{label}" style="width: {data.total_projects > 0 ? (count / data.total_projects) * 100 : 0}%"></div>
                </div>
                <span class="bar-count">{count}</span>
              </div>
            {/each}
          </div>
        </div>
      {/if}

      {#if data.projects_by_deploy.length > 0}
        <div class="breakdown-card">
          <h3>Deploy targets</h3>
          <div class="breakdown-bars">
            {#each data.projects_by_deploy as [label, count]}
              <div class="bar-row">
                <span class="bar-label">{label}</span>
                <div class="bar-track">
                  <div class="bar-fill deploy" style="width: {data.total_projects > 0 ? (count / data.total_projects) * 100 : 0}%"></div>
                </div>
                <span class="bar-count">{count}</span>
              </div>
            {/each}
          </div>
        </div>
      {/if}

      {#if data.intentions_by_scope.length > 0}
        <div class="breakdown-card">
          <h3>Intentions by scope</h3>
          <div class="breakdown-bars">
            {#each data.intentions_by_scope as [label, count]}
              <div class="bar-row">
                <span class="bar-label">{label}</span>
                <div class="bar-track">
                  <div class="bar-fill scope" style="width: {data.total_intentions > 0 ? (count / data.total_intentions) * 100 : 0}%"></div>
                </div>
                <span class="bar-count">{count}</span>
              </div>
            {/each}
          </div>
        </div>
      {/if}
    </div>

    <!-- Services summary -->
    {#if services.length > 0}
      <div class="breakdown-card services-summary">
        <h3>Infrastructure</h3>
        <div class="svc-grid">
          {#each services as svc}
            <div class="svc-pill">
              <span class="svc-dot {svc.status}"></span>
              <span class="svc-name">{svc.name}</span>
              {#if svc.uptime}
                <span class="svc-info">{svc.uptime}</span>
              {/if}
              {#if svc.cron}
                <span class="svc-cron">⏰ {svc.cron}</span>
              {/if}
            </div>
          {/each}
        </div>
      </div>
    {/if}
  {:else}
    <p class="loading">Loading metrics...</p>
  {/if}
</div>

<style>
  .view { padding: 1rem 1.25rem; overflow-y: auto; height: 100% }
  .view-header { display: flex; align-items: center; gap: 1rem; margin-bottom: 1rem }
  .back { padding: 0.3rem 0.7rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.8rem; transition: all 0.2s }
  .back:hover { border-color: var(--accent-violet); color: var(--accent-violet) }
  h2 { font-size: 1rem; font-family: var(--font-mono); flex: 1 }

  .identity { margin-bottom: 1.25rem; display: flex; align-items: baseline; gap: 0.75rem }
  .brain-name { font-family: var(--font-mono); font-size: 1.3rem; font-weight: 700; color: var(--accent-violet) }
  .kernel { font-size: 0.8rem; color: var(--text-muted) }

  .metrics { display: grid; grid-template-columns: repeat(3, 1fr); gap: 0.6rem; margin-bottom: 1.25rem }
  .metric-card { background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); padding: 0.875rem 1rem; display: flex; flex-direction: column; gap: 0.15rem; text-align: left; color: var(--text-primary) }
  .metric-card.clickable { cursor: pointer; transition: border-color 0.2s }
  .metric-card.clickable:hover { border-color: var(--accent-violet) }
  .metric-card.accent { border-color: var(--accent-violet) }
  .metric-value { font-family: var(--font-mono); font-size: 1.5rem; font-weight: 700; color: var(--text-primary) }
  .metric-card.accent .metric-value { color: var(--accent-violet) }
  .metric-label { font-size: 0.75rem; color: var(--text-muted) }
  .metric-sub { font-size: 0.65rem; color: var(--text-muted) }

  .progress-section { background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); padding: 1rem }
  .progress-header { display: flex; justify-content: space-between; margin-bottom: 0.5rem; font-size: 0.8rem; color: var(--text-secondary) }
  .progress-pct { font-family: var(--font-mono); color: var(--accent-green) }
  .progress-bar { height: 8px; background: var(--bg-primary); border-radius: 4px; position: relative; overflow: hidden }
  .progress-fill { height: 100%; background: var(--accent-green); border-radius: 4px; position: absolute; left: 0; transition: width 0.5s }
  .progress-active { height: 100%; background: var(--accent-yellow); position: absolute; transition: all 0.5s }
  .progress-legend { display: flex; gap: 1rem; margin-top: 0.5rem }
  .legend-item { font-size: 0.7rem; color: var(--text-muted); display: flex; align-items: center; gap: 0.3rem }
  .legend-dot { width: 6px; height: 6px; border-radius: 50% }
  .legend-dot.done { background: var(--accent-green) }
  .legend-dot.active { background: var(--accent-yellow) }
  .legend-dot.remaining { background: var(--bg-primary); border: 1px solid var(--border) }

  .loading { color: var(--text-muted); font-style: italic }

  .breakdowns { display: grid; grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); gap: 0.6rem; margin-top: 1rem }
  .breakdown-card { background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); padding: 0.875rem 1rem }
  .breakdown-card h3 { font-size: 0.75rem; color: var(--accent-violet); font-family: var(--font-mono); margin-bottom: 0.6rem }
  .breakdown-bars { display: flex; flex-direction: column; gap: 0.4rem }
  .bar-row { display: flex; align-items: center; gap: 0.5rem }
  .bar-label { font-size: 0.7rem; color: var(--text-muted); min-width: 60px; text-transform: uppercase; letter-spacing: 0.03em }
  .bar-track { flex: 1; height: 6px; background: var(--bg-primary); border-radius: 3px; overflow: hidden }
  .bar-fill { height: 100%; border-radius: 3px; transition: width 0.5s }
  .bar-fill.status-prod { background: var(--accent-green) }
  .bar-fill.status-dev { background: var(--accent-violet) }
  .bar-fill.status-cadrage { background: var(--accent-yellow) }
  .bar-fill.status-archived { background: var(--text-muted) }
  .bar-fill.deploy { background: var(--accent-cyan) }
  .bar-fill.scope { background: var(--accent-violet) }
  .bar-count { font-family: var(--font-mono); font-size: 0.7rem; color: var(--text-primary); min-width: 1.5rem; text-align: right }

  .services-summary { margin-top: 1rem }
  .svc-grid { display: flex; flex-wrap: wrap; gap: 0.5rem }
  .svc-pill {
    display: flex; align-items: center; gap: 0.4rem;
    padding: 0.35rem 0.65rem;
    background: var(--bg-tertiary);
    border-radius: 20px;
    font-size: 0.75rem;
  }
  .svc-dot { width: 6px; height: 6px; border-radius: 50%; flex-shrink: 0 }
  .svc-dot.running { background: var(--accent-green) }
  .svc-dot.ready { background: var(--accent-cyan) }
  .svc-dot.stopped { background: var(--accent-red) }
  .svc-dot.unavailable { background: var(--text-muted) }
  .svc-name { font-family: var(--font-mono); font-weight: 600; color: var(--text-primary) }
  .svc-info { font-size: 0.6rem; color: var(--text-muted); font-family: var(--font-mono) }
  .svc-cron { font-size: 0.55rem; padding: 0.05rem 0.3rem; background: rgba(232, 200, 122, 0.1); border: 1px solid rgba(232, 200, 122, 0.2); border-radius: 6px; color: var(--accent-yellow) }
</style>
