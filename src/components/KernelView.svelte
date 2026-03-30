<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import ServiceControls from "./ServiceControls.svelte";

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

  interface AgentInfo {
    name: string;
    domain: string;
    status: string;
    context_tier: string;
  }

  interface AdrInfo {
    filename: string;
    title: string;
    status: string;
    date: string;
  }

  let state: BrainState | null = $state(null);
  let agents: AgentInfo[] = $state([]);
  let adrs: AdrInfo[] = $state([]);
  let loading = $state(true);

  // Valid statuses for filtering
  const VALID_AGENT_STATUS = new Set(["active", "draft", "stable", "retired", "experimental"]);
  const VALID_ADR_STATUS = new Set(["accepted", "proposed", "deprecated", "superseded", "draft", "identified"]);

  // Derived
  let agentsByStatus = $derived(groupBy(agents.filter(a => VALID_AGENT_STATUS.has(a.status)), a => a.status));
  let agentsByDomain = $derived(groupBy(agents.filter(a => a.domain), a => a.domain));
  let adrsByStatus = $derived(groupBy(adrs.filter(a => VALID_ADR_STATUS.has(a.status)), a => a.status));
  let recentAdrs = $derived(
    [...adrs]
      .filter(a => a.date && /^\d{4}-\d{2}-\d{2}/.test(a.date))
      .sort((a, b) => b.date.localeCompare(a.date))
      .slice(0, 5)
  );

  function groupBy<T>(arr: T[], fn: (item: T) => string): [string, number][] {
    const map = new Map<string, number>();
    for (const item of arr) {
      const key = fn(item);
      map.set(key, (map.get(key) ?? 0) + 1);
    }
    return [...map.entries()].sort((a, b) => b[1] - a[1]);
  }

  // React to global refresh
  $effect(() => {
    refreshTick; // track
    load();
  });

  async function load() {
    loading = true;
    try {
      // Use get_brain_state instead of get_overview — it doesn't call list_sessions (which hangs)
      const [s, ag, ad] = await Promise.all([
        invoke("get_brain_state", { brainPath }) as Promise<BrainState>,
        invoke("get_agents", { brainPath }) as Promise<AgentInfo[]>,
        invoke("get_adrs", { brainPath }) as Promise<AdrInfo[]>,
      ]);
      state = s;
      agents = ag;
      adrs = ad;
    } catch {}
    loading = false;
  }
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>&larr; Dashboard</button>
    <h2>Kernel</h2>
    {#if state}
      <span class="badge">v{state.kernel_version}</span>
      <span class="badge">{state.brain_name}</span>
    {/if}
  </div>

  {#if loading}
    <div class="loading">Loading...</div>
  {:else if !state}
    <div class="loading">Impossible de charger les donnees kernel</div>
  {:else}
    <!-- Identity + Services side by side -->
    <div class="top-row">
      <div class="section">
        <h3>Identite</h3>
        <div class="info-grid">
          <div class="info-item"><span class="label">Version</span><span class="value">v{state.kernel_version}</span></div>
          <div class="info-item"><span class="label">Instance</span><span class="value">{state.brain_name}</span></div>
          <div class="info-item"><span class="label">Intentions</span><span class="value">{state.intentions.filter(i => i.status === "active").length} actives</span></div>
          <div class="info-item"><span class="label">Todos</span><span class="value">{state.todos.open_count} ouverts</span></div>
        </div>
      </div>
      <div class="section">
        <h3>Services</h3>
        <ServiceControls brainPath={brainPath} />
      </div>
    </div>

    <!-- Agents -->
    <div class="section">
      <h3>Agents <span class="count">{agents.length}</span></h3>
      <div class="breakdown">
        <div class="breakdown-row">
          <span class="breakdown-label">Par status</span>
          <div class="chips">
            {#each agentsByStatus as [status, count]}
              <span class="chip" class:active={status === "active"} onclick={() => navigate?.("agents")}>{status} ({count})</span>
            {/each}
          </div>
        </div>
        <div class="breakdown-row">
          <span class="breakdown-label">Par domaine</span>
          <div class="chips">
            {#each agentsByDomain.slice(0, 8) as [domain, count]}
              <span class="chip">{domain} ({count})</span>
            {/each}
            {#if agentsByDomain.length > 8}
              <span class="chip muted">+{agentsByDomain.length - 8}</span>
            {/if}
          </div>
        </div>
      </div>
    </div>

    <!-- ADRs -->
    <div class="section">
      <h3>Decisions (ADR) <span class="count">{adrs.length}</span></h3>
      <div class="breakdown">
        <div class="breakdown-row">
          <div class="chips">
            {#each adrsByStatus as [status, count]}
              <span class="chip">{status} ({count})</span>
            {/each}
          </div>
        </div>
      </div>
      {#if recentAdrs.length > 0}
        <div class="recent-list">
          <span class="list-label">Recentes</span>
          {#each recentAdrs as adr}
            <button class="recent-item" onclick={() => navigate?.({ adr: adr.filename })}>
              <span class="adr-title">{adr.title || adr.filename}</span>
              <span class="adr-date">{adr.date}</span>
            </button>
          {/each}
        </div>
      {/if}
    </div>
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

  .top-row { display: flex; gap: 1.5rem; margin-bottom: 1.5rem }
  .top-row .section { flex: 1; margin-bottom: 0 }
  .section { margin-bottom: 1.5rem }
  .section h3 { font-size: 0.75rem; text-transform: uppercase; letter-spacing: 0.05em; color: var(--text-muted); margin: 0 0 0.6rem 0; font-family: var(--font-mono) }
  .section h3 .count { color: var(--accent-violet) }

  .info-grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(140px, 1fr)); gap: 0.5rem }
  .info-item { display: flex; flex-direction: column; padding: 0.5rem 0.75rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius) }
  .info-item .label { font-size: 0.6rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.03em }
  .info-item .value { font-size: 1rem; font-weight: 600; color: var(--accent-violet); font-family: var(--font-mono); margin-top: 0.1rem }

  .breakdown { display: flex; flex-direction: column; gap: 0.5rem }
  .breakdown-row { display: flex; flex-direction: column; gap: 0.3rem }
  .breakdown-label { font-size: 0.6rem; color: var(--text-muted); text-transform: uppercase }
  .chips { display: flex; flex-wrap: wrap; gap: 0.3rem }
  .chip { padding: 0.2rem 0.5rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: 10px; font-size: 0.65rem; color: var(--text-muted); cursor: pointer; transition: all 0.2s }
  .chip:hover { border-color: var(--accent-violet); color: var(--text-primary) }
  .chip.active { border-color: var(--accent-green, #9adba8); color: var(--accent-green, #9adba8) }
  .chip.muted { opacity: 0.6; cursor: default }

  .recent-list { margin-top: 0.6rem; display: flex; flex-direction: column; gap: 0.2rem }
  .list-label { font-size: 0.6rem; color: var(--text-muted); text-transform: uppercase; margin-bottom: 0.2rem }
  .recent-item { display: flex; align-items: center; gap: 0.5rem; padding: 0.35rem 0.6rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); cursor: pointer; transition: all 0.2s; text-align: left }
  .recent-item:hover { border-color: var(--accent-violet) }
  .adr-title { font-size: 0.75rem; color: var(--text-primary); flex: 1; overflow: hidden; text-overflow: ellipsis; white-space: nowrap }
  .adr-date { font-size: 0.6rem; color: var(--text-muted); font-family: var(--font-mono) }
</style>
