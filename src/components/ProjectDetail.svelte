<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  type ViewState = string | { project: string } | { intention: string } | { adr: string };

  interface Props {
    brainPath: string;
    projectSlug: string;
    onBack: () => void;
    navigate?: (target: ViewState) => void;
  }

  let { brainPath, projectSlug, onBack, navigate }: Props = $props();

  interface TodoItem { text: string; done: boolean; section: string }

  interface ProjectData {
    name: string;
    status: string;
    context_tier: string;
    stack: string[];
    deploy: string;
    url: string;
    repo: string;
    intentions: { name: string; status: string; project: string; scope: string; priority: string }[];
    todos: TodoItem[];
    todo_open_count: number;
    todo_done_count: number;
    recent_commits: string[];
    state_summary: string;
    infra: [string, string][];
  }

  let project: ProjectData | null = $state(null);
  let error = $state("");

  // Edit mode
  let editing = $state(false);
  let editStatus = $state("");
  let editTier = $state("");
  let editDeploy = $state("");
  let saving = $state(false);

  async function load() {
    try {
      project = await invoke("get_project_detail", { brainPath, project: projectSlug });
    } catch (e) {
      error = String(e);
    }
  }
  load();

  function startEdit() {
    if (!project) return;
    editStatus = project.status;
    editTier = project.context_tier;
    editDeploy = project.deploy;
    editing = true;
  }

  function cancelEdit() {
    editing = false;
  }

  async function saveEdit() {
    if (!project) return;
    saving = true;
    try {
      await invoke("update_project", {
        brainPath,
        slug: projectSlug,
        status: editStatus !== project.status ? editStatus : null,
        contextTier: editTier !== project.context_tier ? editTier : null,
        deploy: editDeploy !== project.deploy ? editDeploy : null,
      });
      editing = false;
      await load();
    } catch (e) {
      console.error("Save failed:", e);
    }
    saving = false;
  }

  async function toggleTodo(text: string) {
    try {
      await invoke("toggle_todo", { brainPath, text });
      await load();
    } catch (e) {
      console.error("Toggle failed:", e);
    }
  }

  function isUrl(val: string): boolean {
    const clean = val.replace(/`/g, "").trim();
    return clean.startsWith("http://") || clean.startsWith("https://") || clean.includes(".tetardtek.com");
  }

  function cleanUrl(val: string): string {
    const clean = val.replace(/`/g, "").trim();
    return clean.startsWith("http") ? clean : `https://${clean}`;
  }

  function tierIcon(tier: string): string {
    switch (tier) { case "warm": return "🟢"; case "hot": return "🔥"; case "cold": return "❄️"; default: return "⚪"; }
  }

  function statusIcon(status: string): string {
    switch (status) { case "active": return "🔥"; case "done": return "✅"; case "identified": return "💡"; default: return "⚪"; }
  }

  function priorityClass(p: string): string {
    switch (p) { case "high": return "priority-high"; case "low": return "priority-low"; default: return ""; }
  }
</script>

<div class="detail">
  <button class="back" onclick={onBack}>← Back</button>

  {#if error}
    <p class="error">{error}</p>
  {:else if project}
    <div class="detail-header">
      <h2>{tierIcon(project.context_tier)} {project.name}</h2>
      <div class="badges">
        {#if editing}
          <select class="edit-select" bind:value={editStatus}>
            {#each ["prod", "dev", "cadrage", "pause", "archived"] as s}
              <option value={s}>{s}</option>
            {/each}
          </select>
          <select class="edit-select" bind:value={editTier}>
            {#each ["hot", "warm", "cold"] as t}
              <option value={t}>{t}</option>
            {/each}
          </select>
          <select class="edit-select" bind:value={editDeploy}>
            {#each ["vps", "local", "none", "github-pages"] as d}
              <option value={d}>{d}</option>
            {/each}
          </select>
          <button class="edit-save" onclick={saveEdit} disabled={saving}>{saving ? "..." : "✓"}</button>
          <button class="edit-cancel" onclick={cancelEdit}>✕</button>
        {:else}
          {#if project.status}
            <span class="status-badge {project.status}">{project.status}</span>
          {/if}
          <span class="badge tier">{project.context_tier}</span>
          {#if project.deploy && project.deploy !== "none"}
            <span class="deploy-badge">{project.deploy}</span>
          {/if}
          <button class="edit-btn" onclick={startEdit}>✏️</button>
        {/if}
      </div>
    </div>

    <div class="url-line">
      {#if project.url}
        <span class="url">{project.url}</span>
      {/if}
      {#if project.repo}
        <span class="repo">{project.repo}</span>
      {/if}
    </div>

    <!-- State -->
    {#if project.state_summary}
      <section class="card">
        <h3>📍 État courant</h3>
        <p class="state-text">{project.state_summary}</p>
      </section>
    {/if}

    <!-- Intentions -->
    <section class="card">
      <div class="card-header">
        <h3>📋 Intentions</h3>
        <div class="card-actions">
          <span class="count">{project.intentions.filter(i => i.status === "active").length} active / {project.intentions.length} total</span>
          <button class="link-btn" onclick={() => navigate?.("intentions")}>View all →</button>
        </div>
      </div>
      {#if project.intentions.length > 0}
        <div class="list">
          {#each project.intentions as intention}
            <button class="list-item clickable" onclick={() => navigate?.({ intention: intention.name })}>
              <span class="item-icon">{statusIcon(intention.status)}</span>
              <span class="item-name">{intention.name}</span>
              {#if intention.scope}
                <span class="scope-chip">{intention.scope}</span>
              {/if}
              {#if intention.priority}
                <span class="priority-badge {priorityClass(intention.priority)}">{intention.priority}</span>
              {/if}
              <span class="item-spacer"></span>
              <span class="item-status">{intention.status}</span>
            </button>
          {/each}
        </div>
      {:else}
        <p class="muted">No intentions linked</p>
      {/if}
    </section>

    <!-- Todos -->
    <section class="card">
      <div class="card-header">
        <h3>✅ Todos</h3>
        <div class="card-actions">
          <span class="count">{project.todo_open_count} open / {project.todo_done_count} done</span>
          <button class="link-btn" onclick={() => navigate?.("todos")}>View all →</button>
        </div>
      </div>
      {#if project.todos.length > 0}
        <div class="list">
          {#each project.todos.filter(t => !t.done).slice(0, 10) as todo}
            <div class="todo-row">
              <button class="todo-toggle" onclick={() => toggleTodo(todo.text)}>☐</button>
              <span class="todo-text">{todo.text}</span>
              {#if todo.section}
                <span class="section-chip">{todo.section.replace(/^[⬜🔄⏸✅🤖⚠️]\s*/, "").slice(0, 30)}</span>
              {/if}
            </div>
          {/each}
          {#if project.todo_open_count > 10}
            <p class="more-items">+ {project.todo_open_count - 10} more open todos</p>
          {/if}
        </div>
      {:else}
        <p class="muted">No todos for this project</p>
      {/if}
    </section>

    <!-- Stack -->
    {#if project.stack.length > 0}
      <section class="card">
        <h3>🔧 Stack</h3>
        <div class="stack-grid">
          {#each project.stack as item}
            <span class="stack-item">{item}</span>
          {/each}
        </div>
      </section>
    {/if}

    <!-- Commits -->
    {#if project.recent_commits.length > 0}
      <section class="card">
        <h3>📝 Recent commits</h3>
        <div class="commits">
          {#each project.recent_commits as commit}
            <p class="commit">{commit}</p>
          {/each}
        </div>
      </section>
    {/if}

    <!-- Infra -->
    {#if project.infra.length > 0}
      <section class="card">
        <h3>🏗️ Infra</h3>
        <div class="infra-table">
          {#each project.infra as [key, val]}
            <div class="infra-row">
              <span class="infra-key">{key}</span>
              {#if isUrl(val)}
                <a class="infra-val infra-link" href={cleanUrl(val)} target="_blank" rel="noopener">{val}</a>
              {:else}
                <span class="infra-val">{val}</span>
              {/if}
            </div>
          {/each}
        </div>
      </section>
    {/if}
  {:else}
    <p class="muted">Loading...</p>
  {/if}
</div>

<style>
  .detail { padding: 1rem 1.25rem; overflow-y: auto; height: 100% }
  .back { padding: 0.3rem 0.7rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.8rem; margin-bottom: 1rem; transition: all 0.2s }
  .back:hover { border-color: var(--accent-violet); color: var(--accent-violet) }

  .detail-header { display: flex; align-items: center; justify-content: space-between; margin-bottom: 0.5rem }
  h2 { font-size: 1.2rem; font-family: var(--font-mono) }
  .badges { display: flex; gap: 0.4rem; align-items: center }
  .badge { font-size: 0.7rem; padding: 0.15rem 0.5rem; border-radius: 10px; border: 1px solid var(--border) }
  .badge.tier { background: var(--bg-tertiary); color: var(--text-muted) }
  .status-badge { font-size: 0.65rem; padding: 0.15rem 0.5rem; border-radius: 10px; text-transform: uppercase; letter-spacing: 0.03em; font-weight: 600 }
  .status-badge.prod { background: rgba(80, 200, 120, 0.15); color: var(--accent-green); border: 1px solid rgba(80, 200, 120, 0.3) }
  .status-badge.dev { background: rgba(201, 160, 255, 0.15); color: var(--accent-violet); border: 1px solid rgba(201, 160, 255, 0.3) }
  .status-badge.cadrage { background: rgba(255, 200, 50, 0.15); color: var(--accent-yellow); border: 1px solid rgba(255, 200, 50, 0.3) }
  .status-badge.archived { background: rgba(128, 128, 128, 0.15); color: var(--text-muted); border: 1px solid var(--border) }
  .deploy-badge { font-size: 0.65rem; padding: 0.15rem 0.5rem; border-radius: 10px; background: rgba(100, 180, 255, 0.12); color: var(--accent-cyan); border: 1px solid rgba(100, 180, 255, 0.25); text-transform: uppercase; letter-spacing: 0.03em }

  /* Edit header */
  .edit-btn { background: none; border: none; cursor: pointer; font-size: 0.7rem; padding: 0.1rem; opacity: 0.5; transition: opacity 0.2s }
  .edit-btn:hover { opacity: 1 }
  .edit-select { padding: 0.2rem 0.4rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-primary); font-size: 0.65rem; cursor: pointer; outline: none }
  .edit-select:focus { border-color: var(--accent-violet) }
  .edit-save { background: none; border: none; cursor: pointer; color: var(--accent-green); font-size: 0.8rem }
  .edit-save:disabled { opacity: 0.4 }
  .edit-cancel { background: none; border: none; cursor: pointer; color: var(--text-muted); font-size: 0.7rem }
  .edit-cancel:hover { color: var(--text-primary) }

  .url-line { display: flex; gap: 1.5rem; margin-bottom: 1rem }
  .url { font-family: var(--font-mono); font-size: 0.8rem; color: var(--accent-cyan) }
  .repo { font-family: var(--font-mono); font-size: 0.75rem; color: var(--text-muted) }

  .card { background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); padding: 0.875rem 1rem; margin-bottom: 0.75rem }
  .card-header { display: flex; align-items: center; justify-content: space-between; margin-bottom: 0.5rem }
  .card-actions { display: flex; align-items: center; gap: 0.75rem }
  h3 { font-size: 0.8rem; color: var(--accent-violet); font-family: var(--font-mono); margin-bottom: 0.5rem }
  .card-header h3 { margin-bottom: 0 }
  .count { font-size: 0.75rem; color: var(--text-muted); font-family: var(--font-mono) }
  .link-btn { font-size: 0.65rem; padding: 0.15rem 0.4rem; background: none; border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; transition: all 0.2s }
  .link-btn:hover { border-color: var(--accent-violet); color: var(--accent-violet) }
  .state-text { color: var(--text-primary); font-size: 0.85rem; line-height: 1.5; white-space: pre-line }

  .list { display: flex; flex-direction: column; gap: 0.3rem }
  .list-item { display: flex; align-items: center; gap: 0.5rem; font-size: 0.85rem; width: 100%; text-align: left }
  .list-item.clickable { background: none; border: none; color: var(--text-primary); cursor: pointer; padding: 0.25rem 0.4rem; border-radius: 4px; transition: background 0.2s }
  .list-item.clickable:hover { background: rgba(201, 160, 255, 0.08) }
  .list-item.clickable .item-name { color: var(--accent-cyan) }
  .item-icon { flex-shrink: 0; width: 1.2rem; text-align: center }
  .item-name { color: var(--text-primary) }
  .item-spacer { flex: 1 }
  .item-status { font-size: 0.65rem; color: var(--text-muted); min-width: 55px; text-align: right }

  .scope-chip { font-size: 0.55rem; padding: 0.05rem 0.3rem; background: rgba(100, 180, 255, 0.12); color: var(--accent-cyan); border: 1px solid rgba(100, 180, 255, 0.25); border-radius: 3px; text-transform: uppercase; letter-spacing: 0.03em }
  .priority-badge { font-size: 0.55rem; padding: 0.05rem 0.3rem; border-radius: 3px; border: 1px solid var(--border); color: var(--text-muted) }
  .priority-high { background: rgba(255, 121, 198, 0.12); border-color: rgba(255, 121, 198, 0.25); color: var(--accent-pink, #ff79c6) }
  .priority-low { opacity: 0.6 }

  /* Todos */
  .todo-row { display: flex; align-items: center; gap: 0.4rem; padding: 0.15rem 0.4rem; font-size: 0.8rem }
  .todo-toggle { flex-shrink: 0; width: 1.2rem; text-align: center; background: none; border: none; cursor: pointer; font-size: 0.85rem; padding: 0; color: var(--text-muted); transition: color 0.2s }
  .todo-toggle:hover { color: var(--accent-green) }
  .todo-text { color: var(--text-primary); flex: 1 }
  .section-chip { font-size: 0.5rem; padding: 0.05rem 0.3rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 3px; color: var(--text-muted); max-width: 120px; overflow: hidden; text-overflow: ellipsis; white-space: nowrap }
  .more-items { font-size: 0.7rem; color: var(--text-muted); font-style: italic; padding: 0.2rem 0.4rem }

  .stack-grid { display: flex; flex-wrap: wrap; gap: 0.4rem }
  .stack-item { font-size: 0.75rem; padding: 0.2rem 0.6rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 4px; color: var(--text-secondary); font-family: var(--font-mono) }

  .commits { display: flex; flex-direction: column; gap: 0.2rem }
  .commit { font-family: var(--font-mono); font-size: 0.75rem; color: var(--text-secondary); overflow: hidden; text-overflow: ellipsis; white-space: nowrap }

  .infra-table { display: flex; flex-direction: column; gap: 0.25rem }
  .infra-row { display: flex; gap: 1rem; font-size: 0.8rem }
  .infra-key { color: var(--text-muted); min-width: 100px; flex-shrink: 0 }
  .infra-link { color: var(--accent-cyan); text-decoration: none; transition: color 0.2s }
  .infra-link:hover { color: var(--accent-violet); text-decoration: underline }
  .infra-val { color: var(--text-primary); font-family: var(--font-mono); font-size: 0.75rem; overflow: hidden; text-overflow: ellipsis }

  .muted { color: var(--text-muted); font-size: 0.85rem; font-style: italic }
  .error { color: var(--accent-red) }
</style>
