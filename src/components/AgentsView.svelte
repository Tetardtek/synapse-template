<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  interface Props { brainPath: string; onBack: () => void; activeTier?: string }
  let { brainPath, onBack, activeTier = "free" }: Props = $props();

  const TIER_LEVELS: Record<string, number> = { free: 0, featured: 1, pro: 2, full: 3, owner: 3 };
  function isTierLocked(requiredTier: string): boolean {
    return (TIER_LEVELS[requiredTier] ?? 0) > (TIER_LEVELS[activeTier] ?? 0);
  }

  function tierBadgeColor(tier: string): string {
    switch (tier) {
      case "free": return "var(--accent-green, #4ade80)";
      case "featured": return "var(--accent-blue, #60a5fa)";
      case "pro": return "var(--accent-orange, #fb923c)";
      case "full": case "owner": return "var(--accent-violet, #a78bfa)";
      default: return "var(--text-muted)";
    }
  }

  interface Agent { name: string; status: string; domain: string; agent_type: string; context_tier: string; description: string; required_tier: string }

  let agents: Agent[] = $state([]);
  let domainFilter = $state("all");
  let typeFilter = $state("all");
  let statusFilter: "all" | "active" = $state("all");
  let tierFilter = $state("all");
  let showLocked = $state(true);
  let expandedAgent: string | null = $state(null);

  async function load() {
    try { agents = await invoke("get_agents", { brainPath }) } catch {}
  }
  load();

  let allDomains = $derived(
    [...new Set(agents.map(a => a.domain).filter(Boolean))].sort()
  );

  let allTypes = $derived(
    [...new Set(agents.map(a => a.agent_type).filter(Boolean))].sort()
  );

  let allTiers = $derived(
    [...new Set(agents.map(a => a.required_tier).filter(Boolean))].sort((a, b) => (TIER_LEVELS[a] ?? 0) - (TIER_LEVELS[b] ?? 0))
  );

  let filtered = $derived.by(() => {
    let result = [...agents];
    if (statusFilter === "active") result = result.filter(a => a.status === "active");
    if (domainFilter !== "all") result = result.filter(a => a.domain === domainFilter);
    if (typeFilter !== "all") result = result.filter(a => a.agent_type === typeFilter);
    if (tierFilter !== "all") result = result.filter(a => a.required_tier === tierFilter);
    if (!showLocked) result = result.filter(a => !isTierLocked(a.required_tier));
    return result;
  });

  let lockedCount = $derived(agents.filter(a => isTierLocked(a.required_tier)).length);
  let unlockedCount = $derived(agents.length - lockedCount);

  function domainIcon(domain: string): string {
    switch (domain) {
      case "brain": return "🧠";
      case "infra": return "🏗️";
      case "code": return "💻";
      case "security": return "🔒";
      case "optimization": return "⚡";
      case "product": return "🎨";
      default: return "📦";
    }
  }

  function domainColor(domain: string): string {
    switch (domain) {
      case "brain": return "var(--accent-violet)";
      case "infra": return "var(--accent-cyan)";
      case "code": return "var(--accent-green)";
      case "security": return "var(--accent-red)";
      case "optimization": return "var(--accent-yellow)";
      case "product": return "var(--accent-pink)";
      default: return "var(--text-muted)";
    }
  }

  function countDomain(d: string): number {
    return agents.filter(a => a.domain === d).length;
  }

  function typeIcon(t: string): string {
    switch (t) {
      case "agent": return "🎯";
      case "protocol": return "🔄";
      case "scribe": return "✍️";
      case "orchestrator": return "🎭";
      case "daemon": return "👾";
      default: return "📦";
    }
  }

  function countType(t: string): number {
    return agents.filter(a => a.agent_type === t).length;
  }
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>← Dashboard</button>
    <h2>🧠 Agents</h2>
    <span class="total">{filtered.length}/{agents.length}</span>
  </div>

  <!-- Filters -->
  <div class="toolbar">
    <div class="filter-group">
      <span class="toolbar-label">Domain</span>
      <button class="chip" class:active={domainFilter === "all"} onclick={() => (domainFilter = "all")}>All</button>
      {#each allDomains as d}
        {@const count = countDomain(d)}
        {#if count > 0}
          <button
            class="chip"
            class:active={domainFilter === d}
            onclick={() => (domainFilter = domainFilter === d ? "all" : d)}
          >
            {domainIcon(d)} {d} ({count})
          </button>
        {/if}
      {/each}
    </div>
    <div class="filter-group">
      <span class="toolbar-label">Type</span>
      <button class="chip" class:active={typeFilter === "all"} onclick={() => (typeFilter = "all")}>All</button>
      {#each allTypes as t}
        {@const count = countType(t)}
        {#if count > 0}
          <button
            class="chip"
            class:active={typeFilter === t}
            onclick={() => (typeFilter = typeFilter === t ? "all" : t)}
          >
            {typeIcon(t)} {t} ({count})
          </button>
        {/if}
      {/each}
    </div>
    <div class="filter-group">
      <span class="toolbar-label">Tier</span>
      <button class="chip" class:active={tierFilter === "all"} onclick={() => (tierFilter = "all")}>All</button>
      {#each allTiers as t}
        <button
          class="chip"
          class:active={tierFilter === t}
          style={tierFilter === t ? `border-color: ${tierBadgeColor(t)}; color: ${tierBadgeColor(t)}` : ""}
          onclick={() => (tierFilter = tierFilter === t ? "all" : t)}
        >
          {t}
        </button>
      {/each}
    </div>
    <div class="filter-group">
      <span class="toolbar-label">Status</span>
      <button class="chip" class:active={statusFilter === "all"} onclick={() => (statusFilter = "all")}>All</button>
      <button class="chip" class:active={statusFilter === "active"} onclick={() => (statusFilter = "active")}>🟢 Active</button>
    </div>
    <div class="filter-group">
      <label class="toggle-locked">
        <input type="checkbox" bind:checked={showLocked} />
        <span class="toggle-label">{showLocked ? `🔒 ${lockedCount} locked` : `${unlockedCount} unlocked`}</span>
      </label>
    </div>
  </div>

  <!-- Grid -->
  <div class="grid">
    {#each filtered as agent}
      {@const locked = isTierLocked(agent.required_tier)}
      <button
        class="agent-card"
        class:expanded={expandedAgent === agent.name}
        class:locked
        style="--domain-color: {domainColor(agent.domain)}"
        onclick={() => (expandedAgent = expandedAgent === agent.name ? null : agent.name)}
      >
        <div class="card-top">
          {#if locked}
            <span class="lock-icon">🔒</span>
          {:else}
            <span class="dot" class:active={agent.status === "active"}></span>
          {/if}
          <span class="agent-name">{agent.name}</span>
          <span class="tier-chip" style="color: {tierBadgeColor(agent.required_tier)}; border-color: {tierBadgeColor(agent.required_tier)}">{agent.required_tier}</span>
        </div>

        {#if expandedAgent === agent.name}
          <!-- Expanded detail -->
          {#if agent.description}
            <p class="agent-desc-full">{agent.description}</p>
          {/if}
          <div class="agent-meta">
            {#if agent.domain}
              <div class="meta-row">
                <span class="meta-label">Domain</span>
                <span class="meta-value" style="color: {domainColor(agent.domain)}">{domainIcon(agent.domain)} {agent.domain}</span>
              </div>
            {/if}
            {#if agent.agent_type}
              <div class="meta-row">
                <span class="meta-label">Type</span>
                <span class="meta-value">{agent.agent_type}</span>
              </div>
            {/if}
            {#if agent.context_tier}
              <div class="meta-row">
                <span class="meta-label">Tier</span>
                <span class="meta-value">{agent.context_tier}</span>
              </div>
            {/if}
            <div class="meta-row">
              <span class="meta-label">Status</span>
              <span class="meta-value">{agent.status || "unknown"}</span>
            </div>
          </div>
        {:else}
          <!-- Collapsed -->
          {#if agent.description}
            <p class="agent-desc">{agent.description}</p>
          {/if}
          <div class="card-bottom">
            {#if agent.domain}
              <span class="domain-tag" style="color: {domainColor(agent.domain)}; border-color: {domainColor(agent.domain)}">{domainIcon(agent.domain)} {agent.domain}</span>
            {/if}
            {#if agent.context_tier}
              <span class="tier-tag">{agent.context_tier}</span>
            {/if}
          </div>
        {/if}
      </button>
    {/each}
    {#if filtered.length === 0}
      <p class="empty">No agents match this filter</p>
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

  .toolbar { display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center; margin-bottom: 0.75rem; padding: 0.5rem 0.75rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius) }
  .filter-group { display: flex; align-items: center; gap: 0.3rem; flex-wrap: wrap }
  .toolbar-label { font-size: 0.65rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; margin-right: 0.2rem }
  .chip { padding: 0.25rem 0.6rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 12px; color: var(--text-muted); cursor: pointer; font-size: 0.7rem; transition: all 0.2s; white-space: nowrap }
  .chip:hover { border-color: var(--accent-violet); color: var(--text-primary) }
  .chip.active { border-color: var(--accent-violet); color: var(--accent-violet); background: rgba(201, 160, 255, 0.1) }

  .grid { display: grid; grid-template-columns: repeat(auto-fill, minmax(220px, 1fr)); gap: 0.6rem }
  .agent-card {
    background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius);
    padding: 0.75rem 0.875rem; display: flex; flex-direction: column; gap: 0.3rem;
    border-left: 3px solid var(--domain-color); cursor: pointer; text-align: left;
    color: var(--text-primary); transition: all 0.2s;
  }
  .agent-card:hover { border-color: var(--accent-violet); border-left-color: var(--domain-color); background: var(--bg-tertiary) }
  .agent-card.expanded { border-color: var(--accent-violet); border-left-color: var(--domain-color); background: var(--bg-tertiary) }
  .agent-card.locked { opacity: 0.55 }
  .agent-card.locked:hover { opacity: 0.75 }

  .card-top { display: flex; align-items: center; gap: 0.5rem }
  .lock-icon { font-size: 0.7rem; flex-shrink: 0 }
  .tier-chip { font-size: 0.55rem; padding: 0.05rem 0.3rem; border: 1px solid; border-radius: 8px; margin-left: auto; font-family: var(--font-mono); text-transform: uppercase; letter-spacing: 0.03em }
  .dot { width: 7px; height: 7px; border-radius: 50%; background: var(--text-muted); flex-shrink: 0 }
  .dot.active { background: var(--accent-green) }
  .agent-name { font-weight: 600; font-size: 0.85rem; font-family: var(--font-mono) }
  .agent-desc { font-size: 0.7rem; color: var(--text-muted); line-height: 1.4; display: -webkit-box; -webkit-line-clamp: 2; -webkit-box-orient: vertical; overflow: hidden }
  .agent-desc-full { font-size: 0.75rem; color: var(--text-secondary); line-height: 1.5; margin: 0.25rem 0 }
  .card-bottom { display: flex; gap: 0.3rem; margin-top: auto }
  .domain-tag { font-size: 0.6rem; padding: 0.1rem 0.35rem; border-radius: 4px; border: 1px solid }
  .tier-tag { font-size: 0.6rem; padding: 0.1rem 0.35rem; border-radius: 4px; border: 1px solid var(--border); color: var(--text-muted); margin-left: auto }

  .agent-meta { display: flex; flex-direction: column; gap: 0.2rem; margin-top: 0.25rem; padding-top: 0.4rem; border-top: 1px solid var(--border) }
  .meta-row { display: flex; justify-content: space-between; font-size: 0.7rem }
  .meta-label { color: var(--text-muted) }
  .meta-value { color: var(--text-primary); font-family: var(--font-mono) }

  .toggle-locked { display: flex; align-items: center; gap: 0.4rem; cursor: pointer }
  .toggle-locked input[type="checkbox"] { width: 14px; height: 14px; accent-color: var(--accent-violet); cursor: pointer }
  .toggle-label { font-size: 0.65rem; color: var(--text-muted); font-family: var(--font-mono) }

  .empty { grid-column: 1 / -1; text-align: center; color: var(--text-muted); padding: 2rem; font-style: italic }
</style>
