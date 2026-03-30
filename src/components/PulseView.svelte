<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";

  type ViewState = string | { project: string } | { intention: string } | { adr: string };

  interface Props { brainPath: string; onBack: () => void; navigate?: (target: ViewState) => void; refreshTick?: number }
  let { brainPath, onBack, navigate, refreshTick = 0 }: Props = $props();

  interface BrainState {
    focus: string;
    intentions: { name: string; status: string; project: string }[];
    todos: { open: string[]; done_count: number; open_count: number };
    session: { id: string; duration: string | null } | null;
    kernel_version: string;
    brain_name: string;
  }

  interface ServiceInfo {
    name: string;
    status: string;
    pid: number | null;
    uptime: string | null;
    cron: string | null;
  }

  interface HeatmapDay {
    date: string;
    count: number;
    types: string[];
  }

  interface Overview {
    total_projects: number; active_projects: number;
    total_intentions: number; active_intentions: number; done_intentions: number;
    total_agents: number; commits_7d: number; open_sessions: number;
    kernel_version: string; brain_name: string;
  }

  let state: BrainState | null = $state(null);
  let services: ServiceInfo[] = $state([]);
  let heatmap: HeatmapDay[] = $state([]);
  let overview: Overview | null = $state(null);
  let loading = $state(true);

  // Derived metrics
  let healthyServices = $derived(services.filter(s => s.status === "running").length);
  let totalServices = $derived(services.length);
  let streak = $derived(computeStreak(heatmap));
  let activeIntentions = $derived(state?.intentions.filter(i => i.status === "active").length ?? 0);
  let todosOpen = $derived(state?.todos.open_count ?? 0);
  let todosDone = $derived(state?.todos.done_count ?? 0);
  let focusOneLiner = $derived(extractFocusOneLiner(state?.focus ?? ""));
  let totalSessions7d = $derived(heatmap.slice(-7).reduce((s, d) => s + d.count, 0));
  let activeDays7d = $derived(heatmap.slice(-7).filter(d => d.count > 0).length);

  function computeStreak(days: HeatmapDay[]): number {
    if (days.length === 0) return 0;
    let count = 0;
    // Walk backwards from today
    const sorted = [...days].sort((a, b) => b.date.localeCompare(a.date));
    const today = new Date().toISOString().split("T")[0];
    let expected = today;
    for (const day of sorted) {
      if (day.date === expected && day.count > 0) {
        count++;
        // Go to previous day
        const d = new Date(expected);
        d.setDate(d.getDate() - 1);
        expected = d.toISOString().split("T")[0];
      } else if (day.date < expected) {
        break;
      }
    }
    return count;
  }

  function extractFocusOneLiner(focus: string): string {
    // Extract first meaningful line after frontmatter
    const lines = focus.split("\n");
    let pastFm = false;
    for (const line of lines) {
      if (line.trim() === "---") { pastFm = !pastFm; continue; }
      if (!pastFm) continue;
      const t = line.trim();
      if (t && !t.startsWith("#") && !t.startsWith(">") && !t.startsWith("|")) {
        return t.length > 100 ? t.substring(0, 100) + "..." : t;
      }
    }
    return "";
  }

  function statusColor(s: string): string {
    return s === "running" ? "var(--accent-green, #9adba8)" : "var(--accent-red, #f25c7a)";
  }

  async function load() {
    loading = true;
    try {
      const [s, svcs, h, ov] = await Promise.all([
        invoke("get_brain_state", { brainPath }) as Promise<BrainState>,
        invoke("get_services_v2", { brainPath }) as Promise<ServiceInfo[]>,
        invoke("get_sessions_heatmap", { brainPath, days: 30 }) as Promise<HeatmapDay[]>,
        invoke("get_overview", { brainPath }) as Promise<Overview>,
      ]);
      state = s;
      services = svcs;
      heatmap = h;
      overview = ov;
    } catch {}
    loading = false;
  }

  let pollInterval: ReturnType<typeof setInterval>;
  // React to global refresh
  $effect(() => {
    refreshTick; // track
    load();
  });

  onMount(() => {
    pollInterval = setInterval(load, 30000);
    return () => clearInterval(pollInterval);
  });
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>&larr; Dashboard</button>
    <h2>Pulse</h2>
    {#if state}
      <span class="badge">{state.brain_name} v{state.kernel_version}</span>
    {/if}
  </div>

  {#if loading && !state}
    <div class="loading">Loading...</div>
  {:else if state}
    <!-- Session active -->
    <div class="pulse-section">
      <h3>Session active</h3>
      {#if state.session}
        <div class="session-card active">
          <span class="session-id">{state.session.id}</span>
          {#if state.session.duration}
            <span class="session-duration">{state.session.duration}</span>
          {/if}
        </div>
      {:else}
        <div class="session-card idle">
          <span class="session-idle">Aucune session active</span>
        </div>
      {/if}
    </div>

    <!-- Health dots -->
    <div class="pulse-section">
      <h3>Services <span class="count">{healthyServices}/{totalServices}</span></h3>
      <div class="services-grid">
        {#each services as svc}
          <div class="service-dot">
            <span class="dot" style="background: {statusColor(svc.status)}"></span>
            <span class="svc-name">{svc.name}</span>
            {#if svc.uptime}
              <span class="svc-uptime">{svc.uptime}</span>
            {/if}
          </div>
        {/each}
      </div>
    </div>

    <!-- Focus one-liner -->
    {#if focusOneLiner}
      <div class="pulse-section">
        <h3>Direction</h3>
        <p class="focus-oneliner" onclick={() => navigate?.("focus")}>{focusOneLiner}</p>
      </div>
    {/if}

    <!-- Quick stats -->
    <div class="pulse-section">
      <h3>Etat courant</h3>
      <div class="metrics-row">
        <div class="metric clickable" onclick={() => navigate?.("intentions")}>
          <span class="metric-value">{activeIntentions}</span>
          <span class="metric-label">intentions actives</span>
        </div>
        <div class="metric clickable" onclick={() => navigate?.("todos")}>
          <span class="metric-value">{todosOpen}</span>
          <span class="metric-label">todos ouverts</span>
        </div>
        <div class="metric">
          <span class="metric-value">{todosDone}</span>
          <span class="metric-label">todos done</span>
        </div>
        <div class="metric clickable" onclick={() => navigate?.("projects")}>
          <span class="metric-value">{overview?.active_projects ?? 0}</span>
          <span class="metric-label">projets actifs</span>
        </div>
        <div class="metric clickable" onclick={() => navigate?.("agents")}>
          <span class="metric-value">{overview?.total_agents ?? 0}</span>
          <span class="metric-label">agents</span>
        </div>
      </div>
    </div>
  {/if}
</div>

<style>
  .view { padding: 1rem 1.5rem; overflow-y: auto; height: 100% }
  .view-header { display: flex; align-items: center; gap: 1rem; margin-bottom: 1.5rem }
  .back { padding: 0.3rem 0.7rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.8rem; transition: all 0.2s }
  .back:hover { border-color: var(--accent-violet); color: var(--accent-violet) }
  h2 { font-size: 1.1rem; font-family: var(--font-mono); flex: 1; margin: 0 }
  .badge { font-size: 0.7rem; padding: 0.15rem 0.5rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: 8px; color: var(--text-muted); font-family: var(--font-mono) }
  .loading { color: var(--text-muted); font-style: italic; padding: 2rem }

  .pulse-section { margin-bottom: 1.5rem }
  .pulse-section h3 { font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); margin: 0 0 0.6rem 0; font-family: var(--font-mono) }
  .pulse-section h3 .count { color: var(--accent-violet) }

  .session-card { padding: 0.6rem 1rem; border-radius: var(--radius); border: 1px solid var(--border); display: flex; align-items: center; gap: 0.75rem }
  .session-card.active { border-color: var(--accent-violet); background: rgba(201, 160, 255, 0.06) }
  .session-card.idle { border-color: var(--border) }
  .session-id { font-family: var(--font-mono); font-size: 0.8rem; color: var(--accent-violet) }
  .session-duration { font-size: 0.75rem; color: var(--text-muted); margin-left: auto; font-family: var(--font-mono) }
  .session-idle { font-size: 0.8rem; color: var(--text-muted); font-style: italic }

  .services-grid { display: flex; flex-wrap: wrap; gap: 0.5rem }
  .service-dot { display: flex; align-items: center; gap: 0.35rem; padding: 0.3rem 0.6rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: 8px; font-size: 0.7rem }
  .dot { width: 7px; height: 7px; border-radius: 50%; flex-shrink: 0 }
  .svc-name { color: var(--text-primary); font-family: var(--font-mono) }
  .svc-uptime { color: var(--text-muted); font-size: 0.6rem }

  .metrics-row { display: flex; flex-wrap: wrap; gap: 0.75rem }
  .metric { display: flex; flex-direction: column; align-items: center; padding: 0.6rem 1rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); min-width: 80px; transition: all 0.2s }
  .metric.clickable { cursor: pointer }
  .metric.clickable:hover { border-color: var(--accent-violet) }
  .metric-value { font-size: 1.4rem; font-weight: 700; color: var(--accent-violet); font-family: var(--font-mono) }
  .metric-label { font-size: 0.6rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.03em; margin-top: 0.15rem }

  .focus-oneliner { font-size: 0.85rem; color: var(--text-primary); line-height: 1.4; cursor: pointer; padding: 0.5rem 0.75rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); margin: 0; transition: border-color 0.2s }
  .focus-oneliner:hover { border-color: var(--accent-violet) }
</style>
