<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  interface Health {
    brain_engine: boolean;
    mcp: boolean;
    vps: boolean;
  }

  let health: Health = $state({ brain_engine: false, mcp: false, vps: false });

  async function fetchHealth() {
    try {
      health = await invoke("get_health");
    } catch {
      health = { brain_engine: false, mcp: false, vps: false };
    }
  }

  fetchHealth();
  setInterval(fetchHealth, 30000);
</script>

<div class="health-dots">
  <div class="health-item" title="Brain Engine">
    <span class="dot" class:up={health.brain_engine}></span>
    <span class="label">brain</span>
  </div>
  <div class="health-item" title="MCP">
    <span class="dot" class:up={health.mcp}></span>
    <span class="label">mcp</span>
  </div>
  <div class="health-item" title="VPS">
    <span class="dot" class:up={health.vps}></span>
    <span class="label">vps</span>
  </div>
</div>

<style>
  .health-dots {
    display: flex;
    gap: 0.75rem;
  }

  .health-item {
    display: flex;
    align-items: center;
    gap: 0.3rem;
  }

  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--accent-red);
    transition: background 0.3s;
  }

  .dot.up {
    background: var(--accent-green);
  }

  .label {
    font-size: 0.65rem;
    color: var(--text-muted);
    font-family: var(--font-mono);
  }
</style>
