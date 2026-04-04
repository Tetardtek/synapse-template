<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { tierColor } from "../lib/view-catalog";

  interface Props { brainPath: string; onBack: () => void }
  let { brainPath, onBack }: Props = $props();

  interface PeerInfo { name: string; url: string; active: boolean }
  interface BrainIdentity {
    brain_name: string;
    kernel_version: string;
    machine: string;
    tier: string;
    mode: string;
    config_status: string;
    kerneluser: boolean;
    brain_path: string;
    last_kernel_sync: string;
    feature_agents: string;
    feature_contexts: string;
    feature_distillation: boolean;
    feature_expires_at: string;
    peers: PeerInfo[];
  }

  let identity: BrainIdentity | null = $state(null);
  let loading = $state(true);

  async function load() {
    try {
      identity = await invoke("get_identity", { brainPath });
    } catch {}
    loading = false;
  }
  load();

  function tierLabel(tier: string): string {
    switch (tier) {
      case "free": return "Free";
      case "featured": return "Featured";
      case "pro": return "Pro";
      case "full": return "Full (Owner)";
      default: return tier;
    }
  }
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>&larr; Dashboard</button>
    <h2>🪪 Identity</h2>
  </div>

  {#if loading}
    <p class="muted">Loading...</p>
  {:else if identity}
    <div class="identity-grid">

      <!-- Brain card -->
      <section class="card">
        <h3>Brain</h3>
        <div class="field-grid">
          <div class="field">
            <span class="label">Name</span>
            <span class="value name">{identity.brain_name}</span>
          </div>
          <div class="field">
            <span class="label">Kernel</span>
            <span class="value mono">v{identity.kernel_version}</span>
          </div>
          <div class="field">
            <span class="label">Machine</span>
            <span class="value">{identity.machine}</span>
          </div>
          <div class="field">
            <span class="label">Mode</span>
            <span class="value">{identity.mode}</span>
          </div>
          <div class="field">
            <span class="label">Path</span>
            <span class="value mono small">{identity.brain_path}</span>
          </div>
          {#if identity.last_kernel_sync}
            <div class="field">
              <span class="label">Last sync</span>
              <span class="value mono">{identity.last_kernel_sync}</span>
            </div>
          {/if}
          <div class="field">
            <span class="label">Config</span>
            <span class="value">
              {#if identity.config_status === "hydrated"}
                <span class="status-dot green"></span> Ready
              {:else if identity.config_status === "pending" || !identity.config_status}
                <span class="status-dot yellow"></span> Pending setup
              {:else}
                <span class="status-dot yellow"></span> {identity.config_status}
              {/if}
            </span>
          </div>
        </div>
      </section>

      <!-- Tier & Features card -->
      <section class="card">
        <h3>Tier & Features</h3>
        <div class="tier-badge-row">
          <span class="tier-badge" style="background: {tierColor(identity.tier as any)}">
            {tierLabel(identity.tier)}
          </span>
          {#if identity.kerneluser}
            <span class="kerneluser-badge">kerneluser</span>
          {/if}
        </div>
        <div class="field-grid">
          <div class="field">
            <span class="label">Agents</span>
            <span class="value mono">{identity.feature_agents}</span>
          </div>
          <div class="field">
            <span class="label">Contexts</span>
            <span class="value mono">{identity.feature_contexts}</span>
          </div>
          <div class="field">
            <span class="label">Distillation</span>
            <span class="value">
              {#if identity.feature_distillation}
                <span class="status-dot green"></span> enabled
              {:else}
                <span class="status-dot muted-dot"></span> disabled
              {/if}
            </span>
          </div>
          {#if identity.feature_expires_at && identity.feature_expires_at !== "null"}
            <div class="field">
              <span class="label">Expires</span>
              <span class="value mono">{identity.feature_expires_at}</span>
            </div>
          {:else}
            <div class="field">
              <span class="label">Expires</span>
              <span class="value muted">never</span>
            </div>
          {/if}
        </div>
      </section>

      <!-- Peers card -->
      <section class="card">
        <h3>Peers</h3>
        {#if identity.peers.length === 0}
          <p class="muted">No peers configured</p>
        {:else}
          <div class="peers-list">
            {#each identity.peers as peer}
              <div class="peer-row">
                <span class="status-dot" class:green={peer.active} class:muted-dot={!peer.active}></span>
                <span class="peer-name">{peer.name}</span>
                <span class="peer-url mono">{peer.url}</span>
              </div>
            {/each}
          </div>
        {/if}
      </section>

    </div>
  {:else}
    <p class="muted">Could not load identity</p>
  {/if}
</div>

<style>
  .view { padding: 1rem 1.25rem; overflow-y: auto; height: 100% }
  .view-header { display: flex; align-items: center; gap: 1rem; margin-bottom: 1rem }
  .back { padding: 0.3rem 0.7rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.8rem; transition: all 0.2s }
  .back:hover { border-color: var(--accent-violet); color: var(--accent-violet) }
  h2 { font-size: 1rem; font-family: var(--font-mono); flex: 1 }

  .identity-grid { display: flex; flex-direction: column; gap: 0.75rem }

  .card { background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); padding: 0.85rem 1rem }
  .card h3 { font-size: 0.85rem; font-family: var(--font-mono); color: var(--accent-violet); margin: 0 0 0.6rem; font-weight: 600 }

  .field-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 0.4rem 1.5rem }
  .field { display: flex; flex-direction: column; gap: 0.1rem }
  .label { font-size: 0.65rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em }
  .value { font-size: 0.8rem; color: var(--text-primary) }
  .value.name { font-weight: 700; font-size: 0.9rem; color: var(--accent-violet) }
  .value.mono { font-family: var(--font-mono) }
  .value.small { font-size: 0.7rem; word-break: break-all }
  .muted { color: var(--text-muted); font-style: italic; font-size: 0.8rem }

  .tier-badge-row { display: flex; align-items: center; gap: 0.5rem; margin-bottom: 0.6rem }
  .tier-badge { padding: 0.25rem 0.75rem; border-radius: 999px; font-size: 0.75rem; font-weight: 700; color: var(--bg-primary); font-family: var(--font-mono) }
  .kerneluser-badge { padding: 0.2rem 0.6rem; border-radius: var(--radius); font-size: 0.7rem; font-family: var(--font-mono); background: var(--bg-tertiary); border: 1px solid var(--accent-violet); color: var(--accent-violet) }

  .status-dot { display: inline-block; width: 8px; height: 8px; border-radius: 50%; flex-shrink: 0 }
  .status-dot.green { background: var(--accent-green, #4ade80) }
  .status-dot.yellow { background: var(--accent-orange, #fb923c) }
  .status-dot.muted-dot { background: var(--text-muted); opacity: 0.4 }

  .peers-list { display: flex; flex-direction: column; gap: 0.35rem }
  .peer-row { display: flex; align-items: center; gap: 0.5rem; padding: 0.35rem 0.5rem; background: var(--bg-tertiary); border-radius: var(--radius); font-size: 0.8rem }
  .peer-name { font-weight: 600; min-width: 5rem }
  .peer-url { font-family: var(--font-mono); font-size: 0.7rem; color: var(--text-muted) }
</style>
