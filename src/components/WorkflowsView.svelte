<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  interface Props { brainPath: string; onBack: () => void }
  let { brainPath, onBack }: Props = $props();

  interface WorkflowInfo {
    name: string;
    description: string;
    trigger: string;
    steps: string[];
    script: string;
    command: string;
    args: { value: string; label: string }[];
    last_run: string | null;
    last_status: string | null;
  }

  let workflows: WorkflowInfo[] = $state([]);
  let loading = $state(true);
  let copied: string | null = $state(null);
  let triggerFilter = $state("all");
  let launching: string | null = $state(null);
  let launchResult: { script: string; ok: boolean; msg: string } | null = $state(null);
  let selectedArgs: Record<string, string> = $state({});

  async function load() {
    try { workflows = await invoke("get_workflows", { brainPath }); } catch {}
    loading = false;
  }
  load();

  async function launchWorkflow(script: string, args: { value: string; label: string }[]) {
    const arg = args.length > 0 ? (selectedArgs[script] || args[0].value) : null;
    launching = script;
    launchResult = null;
    try {
      const msg: string = await invoke("launch_workflow", { brainPath, script, arg });
      launchResult = { script, ok: true, msg };
      await load();
    } catch (e) {
      launchResult = { script, ok: false, msg: String(e) };
      await load();
    }
    launching = null;
    setTimeout(() => { if (launchResult?.script === script) launchResult = null; }, 5000);
  }

  function statusBadge(wf: WorkflowInfo): { label: string; cls: string } {
    if (!wf.last_run) return { label: "never", cls: "never" };
    const hours = (Date.now() - new Date(wf.last_run).getTime()) / 3600000;
    if (wf.last_status === "failed") return { label: "failed", cls: "failed" };
    if (hours > 168) return { label: "stale", cls: "stale" };
    return { label: "ok", cls: "ok" };
  }

  function timeAgo(ts: string): string {
    const diff = Date.now() - new Date(ts).getTime();
    const mins = Math.floor(diff / 60000);
    if (mins < 1) return "just now";
    if (mins < 60) return `${mins}m ago`;
    const hours = Math.floor(mins / 60);
    if (hours < 24) return `${hours}h ago`;
    const days = Math.floor(hours / 24);
    return `${days}d ago`;
  }

  let triggers = $derived([...new Set(workflows.map(w => w.trigger).filter(Boolean))].sort());

  let filtered = $derived.by(() => {
    if (triggerFilter === "all") return workflows;
    return workflows.filter(w => w.trigger === triggerFilter);
  });

  let triggerCounts = $derived({
    manuel: workflows.filter(w => w.trigger === "manuel").length,
    cron: workflows.filter(w => w.trigger.includes("cron")).length,
    hook: workflows.filter(w => w.trigger === "hook").length,
  });

  async function copyCommand(cmd: string, name: string) {
    try {
      await navigator.clipboard.writeText(cmd);
      copied = name;
      setTimeout(() => { copied = null; }, 2000);
    } catch {}
  }

  const TRIGGER_ICONS: Record<string, string> = { manuel: "👤", cron: "⏰", hook: "🔗" };
  function triggerIcon(t: string): string {
    if (t.includes("cron")) return "⏰";
    return TRIGGER_ICONS[t] || "⚡";
  }
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>← Back</button>
    <h2>⚙️ Workflows</h2>
    <span class="total">{filtered.length}/{workflows.length}</span>
  </div>

  <div class="stats-bar">
    <div class="stat"><span class="stat-value">{workflows.length}</span><span class="stat-label">total</span></div>
    {#if triggerCounts.manuel > 0}<div class="stat"><span class="stat-value">{triggerCounts.manuel}</span><span class="stat-label">👤 manuel</span></div>{/if}
    {#if triggerCounts.cron > 0}<div class="stat"><span class="stat-value">{triggerCounts.cron}</span><span class="stat-label">⏰ cron</span></div>{/if}
    {#if triggerCounts.hook > 0}<div class="stat"><span class="stat-value">{triggerCounts.hook}</span><span class="stat-label">🔗 hook</span></div>{/if}
  </div>

  {#if triggers.length > 1}
    <div class="toolbar">
      <div class="filter-group">
        <span class="toolbar-label">Trigger</span>
        <button class="chip" class:active={triggerFilter === "all"} onclick={() => triggerFilter = "all"}>All</button>
        {#each triggers as t}
          <button class="chip" class:active={triggerFilter === t} onclick={() => triggerFilter = t}>{triggerIcon(t)} {t}</button>
        {/each}
      </div>
    </div>
  {/if}

  {#if loading}
    <p class="muted">Loading...</p>
  {:else if filtered.length === 0}
    <p class="muted">No workflows found — add @workflow headers to scripts/</p>
  {:else}
    <div class="list">
      {#each filtered as wf}
        {@const badge = statusBadge(wf)}
        <div class="wf-card" class:card-failed={badge.cls === "failed"}>
          <div class="wf-header">
            <span class="wf-icon">⚙️</span>
            <span class="wf-name">{wf.name}</span>
            <span class="wf-badge {badge.cls}">{badge.label}</span>
            <span class="wf-trigger" class:cron={wf.trigger.includes("cron")} class:manuel={wf.trigger === "manuel"} class:hook={wf.trigger === "hook"}>
              {triggerIcon(wf.trigger)} {wf.trigger}
            </span>
          </div>

          {#if wf.description}
            <div class="wf-desc">{wf.description}</div>
          {/if}

          {#if wf.steps.length > 0}
            <div class="wf-pipeline">
              {#each wf.steps as step, i}
                <span class="pipe-step">{step}</span>
                {#if i < wf.steps.length - 1}
                  <span class="pipe-arrow">→</span>
                {/if}
              {/each}
            </div>
          {/if}

          <div class="wf-footer">
            <span class="wf-script">
              {wf.script}
              {#if wf.last_run}
                <span class="wf-last-run">— {timeAgo(wf.last_run)}</span>
              {/if}
            </span>
            <div class="wf-actions">
              <button class="copy-btn" onclick={() => copyCommand(wf.command, wf.name)}>
                {copied === wf.name ? "✓ Copied" : "📋 Copy"}
              </button>
              {#if wf.args.length > 0}
                <select
                  class="arg-select"
                  value={selectedArgs[wf.script] || wf.args[0].value}
                  onchange={(e) => selectedArgs[wf.script] = (e.target as HTMLSelectElement).value}
                  title={wf.args.find(a => a.value === (selectedArgs[wf.script] || wf.args[0].value))?.label || ""}
                >
                  {#each wf.args as a}
                    <option value={a.value} title={a.label}>{a.value}</option>
                  {/each}
                </select>
              {/if}
              <button
                class="launch-btn"
                disabled={launching === wf.script}
                onclick={() => launchWorkflow(wf.script, wf.args)}
              >
                {launching === wf.script ? "⏳ Running..." : "▶ Launch"}
              </button>
            </div>
          </div>

          {#if launchResult && launchResult.script === wf.script}
            <div class="wf-result" class:result-ok={launchResult.ok} class:result-err={!launchResult.ok}>
              {launchResult.msg}
            </div>
          {/if}
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .view { padding: 1rem 1.25rem; overflow-y: auto; height: 100% }
  .view-header { display: flex; align-items: center; gap: 1rem; margin-bottom: 0.75rem }
  .back { padding: 0.3rem 0.7rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.8rem; transition: all 0.2s }
  .back:hover { border-color: var(--accent-violet); color: var(--accent-violet) }
  h2 { font-size: 1rem; font-family: var(--font-mono); flex: 1 }
  .total { font-size: 0.75rem; color: var(--text-muted); font-family: var(--font-mono) }

  .stats-bar { display: flex; align-items: center; gap: 1.25rem; padding: 0.6rem 1rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); margin-bottom: 0.75rem }
  .stat { display: flex; flex-direction: column; align-items: center }
  .stat-value { font-family: var(--font-mono); font-size: 1.1rem; font-weight: 700 }
  .stat-label { font-size: 0.6rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em }

  .toolbar { display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center; margin-bottom: 0.75rem; padding: 0.5rem 0.75rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius) }
  .filter-group { display: flex; align-items: center; gap: 0.35rem }
  .toolbar-label { font-size: 0.65rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; margin-right: 0.25rem }
  .chip { padding: 0.25rem 0.6rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 12px; color: var(--text-muted); cursor: pointer; font-size: 0.7rem; transition: all 0.2s; white-space: nowrap }
  .chip:hover { border-color: var(--accent-violet); color: var(--text-primary) }
  .chip.active { border-color: var(--accent-violet); color: var(--accent-violet); background: rgba(201, 160, 255, 0.1) }

  .list { display: flex; flex-direction: column; gap: 0.5rem }

  .wf-card { background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); padding: 0.65rem 0.85rem; transition: border-color 0.2s }
  .wf-card:hover { border-color: var(--accent-violet) }

  .wf-header { display: flex; align-items: center; gap: 0.5rem; margin-bottom: 0.3rem }
  .wf-icon { font-size: 0.85rem }
  .wf-name { font-family: var(--font-mono); font-weight: 700; font-size: 0.85rem; flex: 1 }
  .wf-trigger { font-size: 0.6rem; padding: 0.12rem 0.45rem; border-radius: 8px; font-family: var(--font-mono); border: 1px solid var(--border) }
  .wf-trigger.manuel { background: rgba(201, 160, 255, 0.12); color: var(--accent-violet); border-color: rgba(201, 160, 255, 0.25) }
  .wf-trigger.cron { background: rgba(232, 200, 122, 0.12); color: var(--accent-yellow); border-color: rgba(232, 200, 122, 0.25) }
  .wf-trigger.hook { background: rgba(137, 220, 235, 0.12); color: var(--accent-cyan); border-color: rgba(137, 220, 235, 0.25) }

  .wf-desc { font-size: 0.75rem; color: var(--text-secondary); margin-bottom: 0.4rem; line-height: 1.4 }

  .wf-pipeline { display: flex; align-items: center; flex-wrap: wrap; gap: 0.25rem; padding: 0.4rem 0.6rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); margin-bottom: 0.4rem }
  .pipe-step { font-size: 0.65rem; font-family: var(--font-mono); padding: 0.15rem 0.45rem; background: rgba(201, 160, 255, 0.08); border: 1px solid rgba(201, 160, 255, 0.2); border-radius: 6px; color: var(--accent-violet) }
  .pipe-arrow { font-size: 0.6rem; color: var(--text-muted) }

  .wf-badge { font-size: 0.55rem; padding: 0.1rem 0.4rem; border-radius: 8px; font-family: var(--font-mono); font-weight: 600; text-transform: uppercase; letter-spacing: 0.04em }
  .wf-badge.ok { background: rgba(80, 200, 120, 0.15); color: var(--accent-green, #50c878); border: 1px solid rgba(80, 200, 120, 0.3) }
  .wf-badge.stale { background: rgba(232, 200, 122, 0.15); color: var(--accent-yellow); border: 1px solid rgba(232, 200, 122, 0.3) }
  .wf-badge.failed { background: rgba(255, 100, 100, 0.15); color: var(--accent-red, #ff6464); border: 1px solid rgba(255, 100, 100, 0.3) }
  .wf-badge.never { background: rgba(150, 150, 150, 0.1); color: var(--text-muted); border: 1px solid var(--border) }

  .card-failed { border-color: rgba(255, 100, 100, 0.3) }

  .wf-footer { display: flex; align-items: center; justify-content: space-between; gap: 0.5rem }
  .wf-script { font-size: 0.65rem; color: var(--text-muted); font-family: var(--font-mono) }
  .wf-last-run { color: var(--text-muted); opacity: 0.7 }
  .wf-actions { display: flex; gap: 0.35rem }
  .copy-btn { padding: 0.2rem 0.5rem; font-size: 0.6rem; font-family: var(--font-mono); background: none; border: 1px solid var(--border); border-radius: 4px; color: var(--text-muted); cursor: pointer; transition: all 0.2s }
  .copy-btn:hover { border-color: var(--accent-violet); color: var(--accent-violet); background: rgba(201, 160, 255, 0.08) }
  .arg-select { padding: 0.2rem 0.4rem; font-size: 0.6rem; font-family: var(--font-mono); background: var(--bg-primary); border: 1px solid var(--border); border-radius: 4px; color: var(--text-secondary); cursor: pointer; appearance: auto }
  .arg-select:focus { border-color: var(--accent-violet); outline: none }
  .launch-btn { padding: 0.2rem 0.5rem; font-size: 0.6rem; font-family: var(--font-mono); background: rgba(80, 200, 120, 0.08); border: 1px solid rgba(80, 200, 120, 0.25); border-radius: 4px; color: var(--accent-green, #50c878); cursor: pointer; transition: all 0.2s }
  .launch-btn:hover { background: rgba(80, 200, 120, 0.15); border-color: rgba(80, 200, 120, 0.4) }
  .launch-btn:disabled { opacity: 0.5; cursor: wait }

  .wf-result { font-size: 0.65rem; font-family: var(--font-mono); padding: 0.35rem 0.6rem; margin-top: 0.35rem; border-radius: var(--radius); line-height: 1.4 }
  .result-ok { background: rgba(80, 200, 120, 0.08); color: var(--accent-green, #50c878); border: 1px solid rgba(80, 200, 120, 0.2) }
  .result-err { background: rgba(255, 100, 100, 0.08); color: var(--accent-red, #ff6464); border: 1px solid rgba(255, 100, 100, 0.2) }

  .muted { color: var(--text-muted); font-style: italic; font-size: 0.8rem; padding: 2rem; text-align: center }
</style>
