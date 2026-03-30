<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  interface Props {
    brainPath: string;
  }

  let { brainPath }: Props = $props();

  interface ServiceInfo {
    name: string;
    status: "running" | "stopped" | "unavailable" | "ready";
    pid: number | null;
    uptime: string | null;
    can_start: boolean;
    can_stop: boolean;
    cron: string | null;
    managed_by: string | null;
  }

  // Service command registry — maps name to start/stop invoke commands
  interface ServiceCommands {
    start: string;
    stop: string;
    needsBrainPath: boolean;
    icon: string;
  }

  const SERVICE_COMMANDS: Record<string, ServiceCommands> = {
    "Brain Engine": { start: "setup_brain_engine", stop: "setup_brain_engine", needsBrainPath: true, icon: "⚡" },
    "Brain API":    { start: "start_brain_api",    stop: "stop_brain_api",    needsBrainPath: true, icon: "🌐" },
    "Brain MCP":    { start: "start_brain_mcp",    stop: "stop_brain_mcp",    needsBrainPath: true, icon: "🧠" },
    "Ollama":       { start: "start_ollama",       stop: "stop_ollama",       needsBrainPath: false, icon: "🦙" },
    "Embedding":    { start: "start_embedding",    stop: "stop_embedding",    needsBrainPath: true, icon: "🔍" },
  };

  let services: ServiceInfo[] = $state([]);
  let actionStatus = $state("");
  let actingOn = $state("");

  async function fetchServices() {
    try {
      services = await invoke("get_services_v2", { brainPath });
    } catch {
      services = [];
    }
  }

  async function invokeServiceCommand(command: string, needsBrainPath: boolean): Promise<string> {
    if (needsBrainPath) {
      return await invoke(command, { brainPath }) as string;
    }
    return await invoke(command) as string;
  }

  async function startService(name: string) {
    const cmds = SERVICE_COMMANDS[name];
    if (!cmds) { actionStatus = `No start command for ${name}`; return; }
    actingOn = name;
    actionStatus = "";
    try {
      actionStatus = await invokeServiceCommand(cmds.start, cmds.needsBrainPath);
      setTimeout(fetchServices, 2000);
    } catch (e) {
      actionStatus = `Error: ${e}`;
    }
    actingOn = "";
  }

  async function stopService(name: string) {
    const cmds = SERVICE_COMMANDS[name];
    if (!cmds) { actionStatus = `No stop command for ${name}`; return; }
    actingOn = name;
    actionStatus = "";
    try {
      actionStatus = await invokeServiceCommand(cmds.stop, false);
      setTimeout(fetchServices, 2000);
    } catch (e) {
      actionStatus = `Error: ${e}`;
    }
    actingOn = "";
  }

  async function restartService(name: string) {
    const cmds = SERVICE_COMMANDS[name];
    if (!cmds) { actionStatus = `No commands for ${name}`; return; }
    actingOn = name;
    actionStatus = "";
    try {
      await invokeServiceCommand(cmds.stop, false);
      await new Promise(r => setTimeout(r, 1000));
      await invokeServiceCommand(cmds.start, cmds.needsBrainPath);
      actionStatus = `${name} restarted`;
      setTimeout(fetchServices, 2500);
    } catch (e) {
      actionStatus = `Error: ${e}`;
    }
    actingOn = "";
  }

  function serviceIcon(name: string): string {
    return SERVICE_COMMANDS[name]?.icon || "⚙️";
  }


  fetchServices();
  const interval = setInterval(fetchServices, 15000);

  $effect(() => {
    return () => clearInterval(interval);
  });
</script>

<section class="card">
  <div class="card-header">
    <span></span>
    <button class="refresh-btn" onclick={fetchServices} title="Refresh">↻</button>
  </div>

  {#if services.length > 0}
    <div class="services">
      {#each services as svc}
        {@const isActing = actingOn === svc.name}
        <div class="service-row">
          <span class="svc-icon">{serviceIcon(svc.name)}</span>
          <div class="svc-info">
            <span class="svc-name">{svc.name}</span>
            <div class="svc-meta">
              <span class="status-badge {svc.status}">
                <span class="status-dot"></span>
                {svc.status}
              </span>
              {#if svc.pid}
                <span class="svc-detail">PID {svc.pid}</span>
              {/if}
              {#if svc.uptime}
                <span class="svc-detail">⏱ {svc.uptime}</span>
              {/if}
              {#if svc.managed_by}
                <span class="managed-badge">{svc.managed_by}</span>
              {/if}
              {#if svc.cron}
                <span class="cron-badge">⏰ {svc.cron}</span>
              {/if}
            </div>
          </div>
          <div class="svc-actions">
            {#if isActing}
              <span class="acting">...</span>
            {:else if svc.status === "running" && svc.can_stop}
              <button class="action-btn restart" onclick={() => restartService(svc.name)} title="Restart">↻</button>
              <button class="action-btn stop" onclick={() => stopService(svc.name)} title="Stop">Stop</button>
            {:else if svc.can_start}
              <button class="action-btn start" onclick={() => startService(svc.name)} title="Start">Start</button>
            {:else if svc.status === "unavailable"}
              <span class="svc-hint">not installed</span>
            {/if}
          </div>
        </div>
      {/each}
    </div>

    {#if actionStatus}
      <p class="action-status" class:error={actionStatus.startsWith("Error")}>{actionStatus}</p>
    {/if}
  {:else}
    <p class="muted">Detecting services...</p>
  {/if}
</section>

<style>
  .card {
    background: var(--bg-secondary);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 0.875rem 1rem;
  }

  .card-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 0.6rem;
  }

  h3 {
    font-size: 0.8rem;
    color: var(--accent-violet);
    font-family: var(--font-mono);
    margin: 0;
  }

  .refresh-btn {
    background: none;
    border: 1px solid var(--border);
    border-radius: 4px;
    color: var(--text-muted);
    cursor: pointer;
    font-size: 0.75rem;
    padding: 0.15rem 0.4rem;
    transition: all 0.2s;
  }
  .refresh-btn:hover {
    border-color: var(--accent-violet);
    color: var(--accent-violet);
  }

  .services {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .service-row {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    padding: 0.5rem 0.6rem;
    background: var(--bg-tertiary);
    border-radius: var(--radius);
    border: 1px solid transparent;
    transition: border-color 0.2s;
  }
  .service-row:hover {
    border-color: var(--border);
  }

  .svc-icon {
    font-size: 1rem;
    flex-shrink: 0;
  }

  .svc-info {
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 0.15rem;
  }

  .svc-name {
    font-weight: 600;
    font-size: 0.85rem;
    font-family: var(--font-mono);
    color: var(--text-primary);
  }

  .svc-meta {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .status-badge {
    display: inline-flex;
    align-items: center;
    gap: 0.3rem;
    font-size: 0.65rem;
    padding: 0.1rem 0.4rem;
    border-radius: 10px;
    font-family: var(--font-mono);
    text-transform: uppercase;
    letter-spacing: 0.03em;
  }

  .status-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  .status-badge.running {
    color: var(--accent-green);
    background: rgba(154, 219, 168, 0.1);
    border: 1px solid rgba(154, 219, 168, 0.25);
  }
  .status-badge.running .status-dot { background: var(--accent-green); }

  .status-badge.stopped {
    color: var(--accent-red);
    background: rgba(242, 92, 122, 0.1);
    border: 1px solid rgba(242, 92, 122, 0.25);
  }
  .status-badge.stopped .status-dot { background: var(--accent-red); }

  .status-badge.ready {
    color: var(--accent-cyan);
    background: rgba(137, 220, 235, 0.1);
    border: 1px solid rgba(137, 220, 235, 0.25);
  }
  .status-badge.ready .status-dot { background: var(--accent-cyan); }

  .status-badge.unavailable {
    color: var(--text-muted);
    background: var(--bg-primary);
    border: 1px solid var(--border);
  }
  .status-badge.unavailable .status-dot { background: var(--text-muted); }

  .svc-detail {
    font-size: 0.65rem;
    color: var(--text-muted);
    font-family: var(--font-mono);
  }

  .managed-badge {
    font-size: 0.6rem;
    padding: 0.05rem 0.35rem;
    background: rgba(201, 160, 255, 0.1);
    border: 1px solid rgba(201, 160, 255, 0.25);
    border-radius: 8px;
    color: var(--accent-violet);
    font-family: var(--font-mono);
  }

  .cron-badge {
    font-size: 0.6rem;
    padding: 0.05rem 0.35rem;
    background: rgba(232, 200, 122, 0.1);
    border: 1px solid rgba(232, 200, 122, 0.25);
    border-radius: 8px;
    color: var(--accent-yellow);
    font-family: var(--font-mono);
  }

  .svc-actions {
    display: flex;
    align-items: center;
    gap: 0.3rem;
    flex-shrink: 0;
  }

  .action-btn {
    padding: 0.25rem 0.6rem;
    font-size: 0.7rem;
    border-radius: 4px;
    cursor: pointer;
    font-family: var(--font-mono);
    transition: all 0.2s;
  }

  .action-btn.start {
    border: 1px solid var(--accent-green);
    background: rgba(154, 219, 168, 0.1);
    color: var(--accent-green);
  }
  .action-btn.start:hover {
    background: rgba(154, 219, 168, 0.25);
  }

  .action-btn.stop {
    border: 1px solid var(--accent-red);
    background: rgba(242, 92, 122, 0.1);
    color: var(--accent-red);
  }
  .action-btn.stop:hover {
    background: rgba(242, 92, 122, 0.25);
  }

  .action-btn.restart {
    border: 1px solid var(--accent-yellow);
    background: rgba(232, 200, 122, 0.1);
    color: var(--accent-yellow);
    font-size: 0.8rem;
    padding: 0.2rem 0.4rem;
  }
  .action-btn.restart:hover {
    background: rgba(232, 200, 122, 0.25);
  }


  .acting {
    font-size: 0.75rem;
    color: var(--text-muted);
    font-style: italic;
  }

  .svc-hint {
    font-size: 0.65rem;
    color: var(--text-muted);
    font-style: italic;
  }

  .action-status {
    margin-top: 0.5rem;
    font-size: 0.7rem;
    color: var(--accent-green);
    font-family: var(--font-mono);
    padding: 0.3rem 0.5rem;
    background: rgba(154, 219, 168, 0.08);
    border-radius: 4px;
  }

  .action-status.error {
    color: var(--accent-red);
    background: rgba(242, 92, 122, 0.08);
  }

  .muted {
    color: var(--text-muted);
    font-size: 0.85rem;
    font-style: italic;
  }
</style>
