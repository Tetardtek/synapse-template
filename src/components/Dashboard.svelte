<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import type { BrainProfile } from "../lib/profiles";
  import HealthDots from "./HealthDots.svelte";
  import ServiceControls from "./ServiceControls.svelte";
  import QuickCapture from "./QuickCapture.svelte";
  import SearchBar from "./SearchBar.svelte";
  import ProjectDetail from "./ProjectDetail.svelte";
  import ProjectsGrid from "./ProjectsGrid.svelte";
  import AgentsView from "./AgentsView.svelte";
  import AdrView from "./AdrView.svelte";
  import SessionsView from "./SessionsView.svelte";
  import OverviewView from "./OverviewView.svelte";
  import IntentionsView from "./IntentionsView.svelte";
  import WikiView from "./WikiView.svelte";
  import IntentionEditor from "./IntentionEditor.svelte";
  import CosmosView from "./CosmosView.svelte";
  import BrainFileView from "./BrainFileView.svelte";
  import CoachView from "./CoachView.svelte";
  import SettingsView from "./SettingsView.svelte";
  import TodosView from "./TodosView.svelte";
  import HandoffsView from "./HandoffsView.svelte";
  import WorkspaceView from "./WorkspaceView.svelte";
  import BacklogView from "./BacklogView.svelte";
  import FocusView from "./FocusView.svelte";
  import WorkflowsView from "./WorkflowsView.svelte";
  import PulseView from "./PulseView.svelte";
  import KernelView from "./KernelView.svelte";
  import AnalyticsView from "./AnalyticsView.svelte";
  import { startPolling, stopPolling } from "../lib/notifications";
  import { onMount } from "svelte";

  interface Props {
    profile: BrainProfile;
    onDisconnect: () => void;
  }

  let { profile, onDisconnect }: Props = $props();

  onMount(() => {
    if (profile.brainPath) {
      startPolling(profile.brainPath);
    }
    return () => stopPolling();
  });

  interface Intention {
    name: string;
    status: string;
    project: string;
  }

  interface BrainState {
    focus: string;
    intentions: Intention[];
    todos: { open: string[]; done_count: number; open_count: number };
    session: { id: string; duration: string | null } | null;
    kernel_version: string;
    brain_name: string;
  }

  interface HubExtras {
    projects_by_status: [string, number][];
    last_session: { sess_id: string; claim_type: string; scope: string; opened_at: string } | null;
    stale_intentions: { name: string; project: string; updated: string; days_stale: number }[];
    top_stack: [string, number][];
  }

  type SimpleView = "dashboard" | "projects" | "agents" | "adrs" | "sessions" | "overview" | "intentions" | "wiki" | "cosmos" | "now" | "focus" | "coach" | "todos" | "handoffs" | "workspace" | "backlog" | "workflows" | "story" | "settings" | "pulse" | "kernel" | "analytics";
  type ViewState =
    | SimpleView
    | { project: string }
    | { intention: string }
    | { adr: string };

  let state: BrainState | null = $state(null);
  let extras: HubExtras | null = $state(null);
  let error = $state("");
  let lastUpdate = $state("");
  let currentView: ViewState = $state("dashboard");
  let viewHistory: ViewState[] = $state([]);
  let refreshTick = $state(0);
  function globalRefresh() {
    refreshTick++;
    fetchState();
  }

  /** Unified navigation — all views use this instead of ad-hoc callbacks */
  function navigate(target: ViewState) {
    // Push current view to history for breadcrumb back-navigation
    if (currentView !== target) {
      viewHistory = [...viewHistory.slice(-4), currentView]; // keep last 5
    }
    currentView = target;
  }

  /** Go back to previous view (breadcrumb) or fallback to dashboard */
  function goBack() {
    if (viewHistory.length > 0) {
      currentView = viewHistory[viewHistory.length - 1];
      viewHistory = viewHistory.slice(0, -1);
    } else {
      currentView = "dashboard";
    }
  }

  /** Get the parent view label for breadcrumb display */
  function getBackLabel(): string {
    if (viewHistory.length === 0) return "Hub";
    const prev = viewHistory[viewHistory.length - 1];
    if (typeof prev === "string") {
      const labels: Record<string, string> = {
        dashboard: "Hub", projects: "Projects", intentions: "Intentions",
        adrs: "ADR", focus: "Focus", todos: "Todos", agents: "Agents",
        sessions: "Sessions", overview: "Overview", wiki: "Wiki",
        cosmos: "Cosmos", coach: "Coach", handoffs: "Handoffs",
        workspace: "Workspace", backlog: "Backlog", workflows: "Workflows", settings: "Settings",
      };
      return labels[prev] || "Hub";
    }
    if ("project" in prev) return prev.project;
    if ("intention" in prev) return prev.intention;
    if ("adr" in prev) return prev.adr;
    return "Hub";
  }
  let penseBeteMode: "todos" | "intentions" = $state("todos");
  let justChecked: Set<string> = $state(new Set());
  let selectedTodoFile = $state("all");
  let selectedIntention = $state("");

  interface TodoFileDetail { name: string; title: string; items: { text: string; done: boolean; section: string }[]; open_count: number; done_count: number }
  interface IntentionDetail { name: string; status: string; project: string; scope: string; created: string; updated: string; vision: string; steps: { text: string; done: boolean }[] }

  let todoFiles: TodoFileDetail[] = $state([]);
  let intentionDetail: IntentionDetail | null = $state(null);
  let loadingIntention = $state(false);
  let dashEditorRef: IntentionEditor | null = $state(null);
  let lastSessionExpanded = $state(false);

  async function handleToggle(text: string) {
    if (!profile.brainPath) return;
    try {
      await invoke("toggle_todo", { brainPath: profile.brainPath, text });
      // Keep item visible as strikethrough until next auto-refresh
      justChecked = new Set([...justChecked, text]);
    } catch {}
  }

  async function loadIntentionDetail(name: string) {
    if (!profile.brainPath || !name) { intentionDetail = null; return; }
    loadingIntention = true;
    try {
      intentionDetail = await invoke("get_intention_detail", { brainPath: profile.brainPath, name });
    } catch { intentionDetail = null; }
    loadingIntention = false;
  }

  async function onDashIntentionSaved(updated: any) {
    intentionDetail = updated;
  }

  async function fetchState() {
    if (!profile.brainPath) return;
    try {
      const [result, hubExtras, todos] = await Promise.all([
        invoke("get_brain_state", { brainPath: profile.brainPath }) as Promise<BrainState>,
        invoke("get_hub_extras", { brainPath: profile.brainPath }) as Promise<HubExtras>,
        invoke("get_todos_detail", { brainPath: profile.brainPath }) as Promise<TodoFileDetail[]>,
      ]);
      state = result;
      extras = hubExtras;
      todoFiles = todos;
      justChecked = new Set();
      error = "";
      lastUpdate = new Date().toLocaleTimeString("fr-FR", {
        hour: "2-digit",
        minute: "2-digit",
        second: "2-digit",
      });
    } catch (e) {
      error = String(e);
    }
  }

  // Initial fetch + poll every 30s
  fetchState();
  const interval = setInterval(fetchState, 30000);

  $effect(() => {
    return () => clearInterval(interval);
  });

  // Refresh data when returning to dashboard from another view
  $effect(() => {
    if (currentView === "dashboard") {
      fetchState();
    }
  });

  function statusIcon(status: string): string {
    switch (status) {
      case "active": return "🔥";
      case "done": return "✅";
      case "identified": return "💡";
      default: return "⚪";
    }
  }
</script>

<div class="dashboard">
  <!-- Sidebar -->
  <nav class="sidebar">
    <div class="sidebar-header">
      <span class="dot" style="background: {profile.color}"></span>
      <span class="brain-name">{state?.brain_name || profile.name}</span>
      <button class="refresh-btn" onclick={globalRefresh} title="Refresh">↻</button>
    </div>

    <div class="nav-group">
      <span class="group-label">Brain</span>
      <button class="nav-item" class:active={currentView === "pulse"} onclick={() => navigate("pulse")}>💜 Pulse</button>
      <button class="nav-item" class:active={currentView === "sessions"} onclick={() => navigate("sessions")}>⏱️ Sessions</button>
      <button class="nav-item" class:active={currentView === "kernel"} onclick={() => navigate("kernel")}>⚙️ Kernel</button>
      <button class="nav-item" class:active={currentView === "analytics"} onclick={() => navigate("analytics")}>📈 Analytics</button>
      <button class="nav-item" class:active={currentView === "cosmos"} onclick={() => navigate("cosmos")}>🌌 Cosmos</button>
    </div>

    <div class="nav-group">
      <span class="group-label">Pilotage</span>
      <button class="nav-item" class:active={currentView === "dashboard"} onclick={() => navigate("dashboard")}>🏠 Hub</button>
      <button class="nav-item" class:active={currentView === "now"} onclick={() => navigate("now")}>⏱️ Now</button>
      <button class="nav-item" class:active={currentView === "focus"} onclick={() => navigate("focus")}>🎯 Focus</button>
      <button class="nav-item" class:active={currentView === "coach"} onclick={() => navigate("coach")}>🎓 Coach</button>
    </div>

    <div class="nav-group">
      <span class="group-label">Travail</span>
      <button class="nav-item" class:active={currentView === "intentions" || (typeof currentView === "object" && "intention" in currentView)} onclick={() => navigate("intentions")}>📋 Intentions</button>
      <button class="nav-item" class:active={currentView === "todos"} onclick={() => navigate("todos")}>✅ Todos</button>
      <button class="nav-item" class:active={currentView === "projects" || (typeof currentView === "object" && "project" in currentView)} onclick={() => navigate("projects")}>📦 Projects</button>
      <button class="nav-item" class:active={currentView === "handoffs"} onclick={() => navigate("handoffs")}>🤝 Handoffs</button>
      <button class="nav-item" class:active={currentView === "workspace"} onclick={() => navigate("workspace")}>🗂️ Workspace</button>
      <button class="nav-item" class:active={currentView === "backlog"} onclick={() => navigate("backlog")}>🔭 Backlog</button>
    </div>

    <div class="nav-group">
      <span class="group-label">Systeme</span>
      <button class="nav-item" class:active={currentView === "overview"} onclick={() => navigate("overview")}>📊 Overview</button>
      <button class="nav-item" class:active={currentView === "agents"} onclick={() => navigate("agents")}>🧠 Agents</button>
      <button class="nav-item" class:active={currentView === "adrs" || (typeof currentView === "object" && "adr" in currentView)} onclick={() => navigate("adrs")}>📋 ADR</button>
      <button class="nav-item" class:active={currentView === "wiki"} onclick={() => navigate("wiki")}>📚 Wiki</button>
      <button class="nav-item" class:active={currentView === "story"} onclick={() => navigate("story")}>📖 Changelog</button>
      <button class="nav-item" class:active={currentView === "workflows"} onclick={() => navigate("workflows")}>⚙️ Workflows</button>
    </div>

    <div class="nav-spacer"></div>

    <button class="nav-item settings-item" class:active={currentView === "settings"} onclick={() => navigate("settings")}>⚙️ Settings</button>
  </nav>

  <!-- Main content -->
  <div class="main">
    <header>
      <div class="header-left">
        {#if state?.kernel_version}
          <span class="badge">v{state.kernel_version}</span>
        {/if}
        <span class="badge type">{profile.type}</span>
        {#if state?.session}
          <span class="session-pill">⚡ {state.session.id}</span>
        {/if}
      </div>
      <div class="header-center">
        {#if profile.brainPath}
          <SearchBar brainPath={profile.brainPath} />
        {/if}
      </div>
      <div class="header-right">
        <HealthDots />
        <button class="disconnect" onclick={onDisconnect}>✕</button>
      </div>
    </header>

    <div class="content">
      {#if typeof currentView === "object" && "project" in currentView && profile.brainPath}
        <ProjectDetail
          brainPath={profile.brainPath}
          projectSlug={currentView.project}
          onBack={goBack}
          {navigate}
        />
      {:else if typeof currentView === "object" && "intention" in currentView && profile.brainPath}
        <IntentionsView
          brainPath={profile.brainPath}
          onBack={goBack}
          {navigate}
          focusIntention={currentView.intention}
        />
      {:else if typeof currentView === "object" && "adr" in currentView && profile.brainPath}
        <AdrView
          brainPath={profile.brainPath}
          onBack={goBack}
          focusAdr={currentView.adr}
        />
      {:else if currentView === "projects" && profile.brainPath}
        <ProjectsGrid
          brainPath={profile.brainPath}
          onSelectProject={(slug) => navigate({ project: slug })}
          onBack={goBack}
        />
      {:else if currentView === "agents" && profile.brainPath}
        <AgentsView brainPath={profile.brainPath} onBack={goBack} />
      {:else if currentView === "adrs" && profile.brainPath}
        <AdrView brainPath={profile.brainPath} onBack={goBack} />
      {:else if currentView === "sessions" && profile.brainPath}
        <SessionsView brainPath={profile.brainPath} onBack={goBack} />
      {:else if currentView === "pulse" && profile.brainPath}
        <PulseView brainPath={profile.brainPath} onBack={goBack} {navigate} {refreshTick} />
      {:else if currentView === "kernel" && profile.brainPath}
        <KernelView brainPath={profile.brainPath} onBack={goBack} {navigate} {refreshTick} />
      {:else if currentView === "analytics" && profile.brainPath}
        <AnalyticsView brainPath={profile.brainPath} onBack={goBack} {navigate} {refreshTick} />
      {:else if currentView === "overview" && profile.brainPath}
        <OverviewView brainPath={profile.brainPath} onBack={goBack} {navigate} />
      {:else if currentView === "cosmos" && profile.brainPath}
        <CosmosView brainPath={profile.brainPath} onBack={goBack} {navigate} />
      {:else if currentView === "wiki" && profile.brainPath}
        <WikiView brainPath={profile.brainPath} onBack={goBack} />
      {:else if currentView === "now" && profile.brainPath}
        <BrainFileView brainPath={profile.brainPath} relative="now.md" title="Now" icon="⏱️" onBack={goBack} />
      {:else if currentView === "focus" && profile.brainPath}
        <FocusView brainPath={profile.brainPath} onBack={goBack} onSelectProject={(slug) => navigate({ project: slug })} {navigate} />
      {:else if currentView === "coach" && profile.brainPath}
        <CoachView brainPath={profile.brainPath} onBack={goBack} />
      {:else if currentView === "todos" && profile.brainPath}
        <TodosView brainPath={profile.brainPath} onBack={goBack} {navigate} />
      {:else if currentView === "handoffs" && profile.brainPath}
        <HandoffsView brainPath={profile.brainPath} onBack={goBack} {navigate} />
      {:else if currentView === "workspace" && profile.brainPath}
        <WorkspaceView brainPath={profile.brainPath} onBack={goBack} {navigate} />
      {:else if currentView === "backlog" && profile.brainPath}
        <BacklogView brainPath={profile.brainPath} onBack={goBack} {navigate} />
      {:else if currentView === "workflows" && profile.brainPath}
        <WorkflowsView brainPath={profile.brainPath} onBack={goBack} />
      {:else if currentView === "story" && profile.brainPath}
        <BrainFileView brainPath={profile.brainPath} relative="wiki/CHANGELOG.md" title="Changelog" icon="📖" onBack={goBack} />
      {:else if currentView === "settings"}
        <SettingsView onBack={goBack} />
      {:else if currentView === "intentions" && profile.brainPath}
        <IntentionsView
          brainPath={profile.brainPath}
          onBack={goBack}
          {navigate}
        />
      {:else}
        {#if error}
          <section class="card error-card">
            <p class="error">{error}</p>
          </section>
        {/if}

      <!-- Focus -->
      <section class="card">
        <h3>🎯 Focus</h3>
        <p class="focus-text">{state?.focus || "Loading..."}</p>
      </section>

      <!-- Quick metrics -->
      {#if state}
        <div class="hub-metrics">
          <button class="hub-metric" onclick={() => navigate("intentions")}>
            <span class="metric-val">{state.intentions.filter((i) => i.status === "active").length}</span>
            <span class="metric-lbl">🔥 active</span>
          </button>
          <button class="hub-metric" onclick={() => navigate("projects")}>
            <span class="metric-val">{[...new Set(state.intentions.map((i) => i.project).filter(Boolean))].length}</span>
            <span class="metric-lbl">📦 projects</span>
          </button>
          <button class="hub-metric" onclick={() => navigate("intentions")}>
            <span class="metric-val">{state.intentions.length}</span>
            <span class="metric-lbl">📋 intentions</span>
          </button>
          <div class="hub-metric">
            <span class="metric-val">{state.todos.open_count}</span>
            <span class="metric-lbl">⬜ todos</span>
          </div>
        </div>
      {/if}

      <!-- Hub extras -->
      {#if extras}
        <!-- 1. Status distribution bar -->
        {#if extras.projects_by_status.length > 0}
          {@const total = extras.projects_by_status.reduce((s, [, c]) => s + c, 0)}
          <div class="status-bar-container">
            <div class="status-bar">
              {#each extras.projects_by_status as [label, count]}
                <div
                  class="status-segment {label}"
                  style="width: {(count / total) * 100}%"
                  title="{label}: {count}"
                ></div>
              {/each}
            </div>
            <div class="status-legend">
              {#each extras.projects_by_status as [label, count]}
                <span class="legend-item"><span class="legend-dot {label}"></span>{label} {count}</span>
              {/each}
            </div>
          </div>
        {/if}

        <!-- 2. Last session (accordion) -->
        {#if extras.last_session}
          <button class="card last-session-card" onclick={() => (lastSessionExpanded = !lastSessionExpanded)}>
            <div class="ls-row">
              <span class="ls-icon">{lastSessionExpanded ? "▾" : "▸"}</span>
              <span class="ls-label">Last session</span>
              <span class="ls-type">{extras.last_session.claim_type}</span>
              <span class="ls-spacer"></span>
              <span class="ls-date">{extras.last_session.opened_at.split("T")[0]}</span>
            </div>
            {#if lastSessionExpanded}
              <div class="ls-detail">
                <div class="ls-detail-row"><span class="ls-key">ID</span><span class="ls-val">{extras.last_session.sess_id}</span></div>
                <div class="ls-detail-row"><span class="ls-key">Type</span><span class="ls-val">{extras.last_session.claim_type}</span></div>
                <div class="ls-detail-row"><span class="ls-key">Scope</span><span class="ls-val">{extras.last_session.scope}</span></div>
                <div class="ls-detail-row"><span class="ls-key">Opened</span><span class="ls-val">{extras.last_session.opened_at}</span></div>
              </div>
            {/if}
          </button>
        {/if}

        <!-- 3. Stale intentions warning -->
        {#if extras.stale_intentions.length > 0}
          <section class="card stale-card">
            <h3>⚠️ Stale intentions</h3>
            <div class="list">
              {#each extras.stale_intentions as si}
                <div class="stale-row">
                  <span class="stale-name">{si.name}</span>
                  <span class="stale-project">{si.project}</span>
                  <span class="stale-spacer"></span>
                  <span class="stale-days">{si.days_stale}d stale</span>
                </div>
              {/each}
            </div>
          </section>
        {/if}

        <!-- 4. Top stack -->
        {#if extras.top_stack.length > 0}
          <div class="top-stack">
            {#each extras.top_stack as [tag, count]}
              <span class="stack-pill" title="{count} projects">{tag}<span class="pill-count">{count}</span></span>
            {/each}
          </div>
        {/if}
      {/if}

      <!-- Pense-bête (toggle Todos / Intentions) -->
      {#if state}
        <section class="card">
          <div class="card-header">
            <h3>📌 Pense-bête</h3>
            <div class="pense-bete-toggle">
              <button class="pb-tab" class:active={penseBeteMode === "todos"} onclick={() => (penseBeteMode = "todos")}>
                ⬜ Todos <span class="pb-count">{todoFiles.reduce((s, f) => s + f.open_count, 0)}</span>
              </button>
              <button class="pb-tab" class:active={penseBeteMode === "intentions"} onclick={() => (penseBeteMode = "intentions")}>
                📋 Intentions <span class="pb-count">{state.intentions.filter(i => i.status === "active").length}</span>
              </button>
            </div>
          </div>

          {#if penseBeteMode === "todos"}
            <!-- Todo file selector -->
            <div class="pb-selector">
              <select class="pb-select" bind:value={selectedTodoFile}>
                <option value="all">Tous les fichiers ({todoFiles.reduce((s, f) => s + f.open_count, 0)} open)</option>
                {#each todoFiles as f}
                  <option value={f.name}>{f.title} ({f.open_count})</option>
                {/each}
              </select>
            </div>
            <div class="list">
              {#each todoFiles as file}
                {#if selectedTodoFile === "all" || selectedTodoFile === file.name}
                  {#each file.items.filter(i => !i.done || justChecked.has(i.text)) as item}
                    <div class="todo-item" class:just-checked={justChecked.has(item.text)}>
                      <button class="todo-check" onclick={() => handleToggle(item.text)} title="Mark as done" disabled={justChecked.has(item.text)}>
                        {justChecked.has(item.text) ? "✅" : "☐"}
                      </button>
                      <span class="item-name">{item.text}</span>
                      {#if selectedTodoFile === "all"}
                        <span class="item-tag">{file.name}</span>
                      {/if}
                    </div>
                  {/each}
                {/if}
              {/each}
              {#if todoFiles.reduce((s, f) => s + f.open_count, 0) === 0}
                <p class="muted">Aucun todo ouvert</p>
              {/if}
            </div>
          {:else}
            <!-- Intention selector -->
            <div class="pb-selector">
              <select class="pb-select" bind:value={selectedIntention} onchange={() => loadIntentionDetail(selectedIntention)}>
                <option value="">Choisir une intention...</option>
                {#each state.intentions.filter(i => i.status === "active") as intent}
                  <option value={intent.name}>🔥 {intent.name}</option>
                {/each}
                {#each state.intentions.filter(i => i.status === "identified") as intent}
                  <option value={intent.name}>💡 {intent.name}</option>
                {/each}
              </select>
            </div>
            {#if loadingIntention}
              <p class="muted">Loading...</p>
            {:else if intentionDetail}
              <div class="intention-hub">
                <div class="ih-meta">
                  <span class="ih-status">{intentionDetail.status === "active" ? "🔥" : "💡"} {intentionDetail.status}</span>
                  {#if intentionDetail.project}<span class="item-tag">{intentionDetail.project}</span>{/if}
                  {#if intentionDetail.scope}<span class="item-tag">{intentionDetail.scope}</span>{/if}
                  <span class="ih-date">{intentionDetail.updated || intentionDetail.created}</span>
                  <button class="ih-edit-btn" onclick={() => dashEditorRef?.startEdit()}>✏️</button>
                </div>

                <IntentionEditor
                  bind:this={dashEditorRef}
                  brainPath={profile.brainPath}
                  detail={intentionDetail}
                  compact={true}
                  availableProjects={state ? [...new Set(state.intentions.map((i: any) => i.project).filter(Boolean))].sort() : []}
                  availableIntentions={state ? state.intentions.map((i: any) => i.name) : []}
                  onSaved={onDashIntentionSaved}
                />
              </div>
            {:else if !selectedIntention}
              <div class="list">
                {#each state.intentions.filter(i => i.status === "active" || i.status === "identified").slice(0, 8) as intent}
                  <button class="todo-item intent-clickable" onclick={() => { selectedIntention = intent.name; loadIntentionDetail(intent.name) }}>
                    <span class="intent-status">{intent.status === "active" ? "🔥" : "💡"}</span>
                    <span class="item-name">{intent.name}</span>
                    {#if intent.project}<span class="item-tag">{intent.project}</span>{/if}
                  </button>
                {/each}
              </div>
            {/if}
          {/if}
        </section>
      {/if}

      <!-- Quick Capture -->
      {#if profile.type === "local" && profile.brainPath}
        <QuickCapture brainPath={profile.brainPath} onCaptured={fetchState} targetFile={penseBeteMode === "todos" ? selectedTodoFile : undefined} />
      {/if}

      <!-- Services moved to KernelView -->
    {/if}
    </div>
  </div>
</div>

<style>
  .dashboard {
    height: 100%;
    display: flex;
    flex-direction: row;
  }

  /* Sidebar */
  .sidebar {
    width: 160px;
    flex-shrink: 0;
    background: var(--bg-secondary);
    border-right: 1px solid var(--border);
    display: flex;
    flex-direction: column;
    padding: 0.5rem 0;
    overflow-y: auto;
  }

  .sidebar-header {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.5rem 0.75rem 0.75rem;
    border-bottom: 1px solid var(--border);
    margin-bottom: 0.25rem;
  }
  .refresh-btn {
    margin-left: auto;
    background: none;
    border: 1px solid var(--border);
    border-radius: 4px;
    color: var(--text-muted);
    cursor: pointer;
    font-size: 0.9rem;
    padding: 0.1rem 0.35rem;
    transition: all 0.2s;
    line-height: 1;
  }
  .refresh-btn:hover { border-color: var(--accent-violet); color: var(--accent-violet) }

  .brain-name {
    font-family: var(--font-mono);
    font-size: 0.8rem;
    font-weight: 700;
    color: var(--text-primary);
  }

  .nav-group {
    padding: 0.25rem 0;
  }

  .group-label {
    display: block;
    font-size: 0.55rem;
    color: var(--text-muted);
    text-transform: uppercase;
    letter-spacing: 0.08em;
    padding: 0.4rem 0.75rem 0.15rem;
  }

  .nav-item {
    display: block;
    width: 100%;
    padding: 0.35rem 0.75rem;
    background: none;
    border: none;
    color: var(--text-muted);
    font-size: 0.75rem;
    font-family: var(--font-mono);
    cursor: pointer;
    text-align: left;
    transition: all 0.15s;
    border-left: 2px solid transparent;
  }

  .nav-item:hover {
    color: var(--text-primary);
    background: var(--bg-tertiary);
  }

  .nav-item.active {
    color: var(--accent-violet);
    border-left-color: var(--accent-violet);
    background: rgba(201, 160, 255, 0.08);
  }

  .nav-spacer { flex: 1 }

  .settings-item {
    border-top: 1px solid var(--border);
    margin-top: 0.25rem;
    padding-top: 0.5rem;
  }

  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    flex-shrink: 0;
  }

  /* Main */
  .main {
    flex: 1;
    display: flex;
    flex-direction: column;
    min-width: 0;
  }

  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0.5rem 1rem;
    background: var(--bg-secondary);
    border-bottom: 1px solid var(--border);
  }

  .header-left {
    display: flex;
    align-items: center;
    gap: 0.5rem;
  }

  .header-center {
    flex: 1;
    display: flex;
    justify-content: center;
    padding: 0 1rem;
  }

  .header-right {
    display: flex;
    align-items: center;
    gap: 0.75rem;
  }

  .badge {
    font-size: 0.65rem;
    padding: 0.1rem 0.4rem;
    background: var(--bg-tertiary);
    border: 1px solid var(--border);
    border-radius: 10px;
    color: var(--text-muted);
  }

  .badge.type {
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .session-pill {
    font-size: 0.65rem;
    padding: 0.1rem 0.4rem;
    background: rgba(100, 200, 255, 0.1);
    border: 1px solid rgba(100, 200, 255, 0.25);
    border-radius: 10px;
    color: var(--accent-cyan);
    font-family: var(--font-mono);
  }

  .disconnect {
    padding: 0.25rem 0.5rem;
    background: transparent;
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: var(--text-muted);
    cursor: pointer;
    font-size: 0.75rem;
    transition: all 0.2s;
  }

  .disconnect:hover {
    border-color: var(--accent-red);
    color: var(--accent-red);
  }

  .content {
    flex: 1;
    padding: 1rem 1.25rem;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }

  .card {
    background: var(--bg-secondary);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 0.875rem 1rem;
  }

  .error-card {
    border-color: var(--accent-red);
  }

  .card-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 0.5rem;
  }

  .card h3 {
    font-size: 0.8rem;
    color: var(--accent-violet);
    font-family: var(--font-mono);
    margin-bottom: 0.5rem;
  }

  .card-header h3 {
    margin-bottom: 0;
  }

  .count {
    font-size: 0.75rem;
    color: var(--text-muted);
    font-family: var(--font-mono);
  }

  .focus-text {
    color: var(--text-primary);
    line-height: 1.6;
    font-size: 0.9rem;
    white-space: pre-line;
  }

  .list {
    display: flex;
    flex-direction: column;
    gap: 0.35rem;
  }

  .list-item {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.25rem 0;
    font-size: 0.85rem;
  }

  .item-icon {
    flex-shrink: 0;
    width: 1.2rem;
    text-align: center;
  }

  .item-name {
    color: var(--text-primary);
  }

  .item-tag {
    font-size: 0.7rem;
    padding: 0.1rem 0.4rem;
    background: var(--bg-primary);
    border: 1px solid var(--border);
    border-radius: 4px;
    color: var(--text-muted);
    margin-left: auto;
    flex-shrink: 0;
  }

  .item-tag.clickable {
    cursor: pointer;
    transition: all 0.2s;
  }

  .item-tag.clickable:hover {
    border-color: var(--accent-violet);
    color: var(--accent-violet);
    background: rgba(201, 160, 255, 0.1);
  }

  /* Pense-bête toggle */
  .pense-bete-toggle { display: flex; gap: 0.25rem }
  .pb-tab { padding: 0.2rem 0.5rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 8px; color: var(--text-muted); cursor: pointer; font-size: 0.65rem; transition: all 0.2s; display: flex; align-items: center; gap: 0.3rem }
  .pb-tab:hover { border-color: var(--accent-violet); color: var(--text-primary) }
  .pb-tab.active { border-color: var(--accent-violet); color: var(--accent-violet); background: rgba(201, 160, 255, 0.1) }
  .pb-count { font-family: var(--font-mono); font-size: 0.6rem; font-weight: 700 }
  .intent-status { flex-shrink: 0; width: 1.2rem; text-align: center }
  .pb-selector { margin-bottom: 0.5rem }
  .pb-select { width: 100%; padding: 0.3rem 0.5rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-primary); font-size: 0.75rem; font-family: var(--font-mono); cursor: pointer }
  .pb-select:focus { border-color: var(--accent-violet); outline: none }
  .intention-hub { display: flex; flex-direction: column; gap: 0.4rem }
  .ih-meta { display: flex; align-items: center; gap: 0.5rem; font-size: 0.7rem; flex-wrap: wrap }
  .ih-status { font-weight: 600; color: var(--text-primary) }
  .ih-date { font-family: var(--font-mono); color: var(--text-muted); font-size: 0.65rem; margin-left: auto }
  .ih-vision { font-size: 0.8rem; color: var(--text-secondary); line-height: 1.5; white-space: pre-line; padding: 0.4rem 0; border-bottom: 1px solid var(--border) }
  .done-item { opacity: 0.5 }
  .just-checked { opacity: 0.5 }
  .just-checked .item-name { text-decoration: line-through; color: var(--text-muted) }
  .intent-clickable { cursor: pointer; transition: background 0.15s; background: none; border: none; width: 100%; text-align: left; color: inherit }
  .intent-clickable:hover { background: var(--bg-tertiary) }
  .ih-edit-btn { background: none; border: none; cursor: pointer; font-size: 0.7rem; padding: 0.1rem 0.3rem; color: var(--text-muted); transition: color 0.2s; margin-left: auto }
  .ih-edit-btn:hover { color: var(--accent-violet) }
  .ih-edit { display: flex; flex-direction: column; gap: 0.4rem; margin-top: 0.4rem }
  .ih-edit-label { font-size: 0.65rem; color: var(--accent-violet); text-transform: uppercase; letter-spacing: 0.05em; font-family: var(--font-mono) }
  .ih-edit-textarea { width: 100%; padding: 0.4rem 0.5rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-primary); font-size: 0.8rem; font-family: inherit; resize: vertical; outline: none }
  .ih-edit-textarea:focus { border-color: var(--accent-violet) }
  .ih-edit-step { display: flex; align-items: center; gap: 0.4rem }
  .ih-edit-step input[type="checkbox"] { accent-color: var(--accent-violet); cursor: pointer }
  .ih-edit-step-input { flex: 1; padding: 0.25rem 0.4rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 4px; color: var(--text-primary); font-size: 0.8rem; outline: none }
  .ih-edit-step-input:focus { border-color: var(--accent-violet) }
  .ih-edit-rm { background: none; border: none; color: var(--text-muted); cursor: pointer; font-size: 0.7rem; padding: 0.1rem 0.3rem }
  .ih-edit-rm:hover { color: var(--accent-red, #ef4444) }
  .ih-add-step { background: none; border: 1px dashed var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.7rem; padding: 0.25rem 0.5rem; transition: all 0.2s }
  .ih-add-step:hover { border-color: var(--accent-violet); color: var(--accent-violet) }
  .ih-edit-actions { display: flex; gap: 0.4rem; margin-top: 0.25rem }
  .ih-save { padding: 0.25rem 0.6rem; background: var(--accent-violet); border: none; border-radius: var(--radius); color: #fff; cursor: pointer; font-size: 0.75rem; font-family: var(--font-mono) }
  .ih-save:hover { opacity: 0.9 }
  .ih-save:disabled { opacity: 0.5 }
  .ih-cancel { padding: 0.25rem 0.6rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.75rem }
  .ih-cancel:hover { border-color: var(--accent-violet); color: var(--text-primary) }

  .hub-metrics {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 0.5rem;
    margin-bottom: 0.75rem;
  }

  .hub-metric {
    background: var(--bg-secondary);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 0.6rem;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.15rem;
    cursor: pointer;
    color: var(--text-primary);
    transition: all 0.2s;
  }

  .hub-metric:hover {
    border-color: var(--accent-violet);
    background: var(--bg-tertiary);
  }

  .metric-val {
    font-family: var(--font-mono);
    font-size: 1.3rem;
    font-weight: 700;
  }

  .metric-lbl {
    font-size: 0.65rem;
    color: var(--text-muted);
  }

  .todo-item {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    padding: 0.2rem 0;
  }

  .todo-check {
    background: none;
    border: none;
    cursor: pointer;
    font-size: 0.9rem;
    padding: 0;
    color: var(--text-muted);
    transition: color 0.2s;
  }

  .todo-check:hover {
    color: var(--accent-green);
  }

  .todo-edit-input {
    flex: 1;
    padding: 0.25rem 0.5rem;
    background: var(--bg-primary);
    border: 1px solid var(--accent-violet);
    border-radius: 4px;
    color: var(--text-primary);
    font-size: 0.85rem;
    outline: none;
  }

  .todo-save {
    background: none;
    border: none;
    cursor: pointer;
    color: var(--accent-green);
    font-size: 1rem;
    padding: 0;
  }

  .muted {
    color: var(--text-muted);
    font-size: 0.85rem;
    font-style: italic;
  }

  .error {
    color: var(--accent-red);
    font-size: 0.85rem;
  }

  /* footer removed — info moved to sidebar header */

  /* Hub extras */
  .status-bar-container { margin-bottom: 0.5rem }
  .status-bar { display: flex; height: 6px; border-radius: 3px; overflow: hidden; background: var(--bg-tertiary) }
  .status-segment { transition: width 0.5s }
  .status-segment.prod { background: var(--accent-green) }
  .status-segment.dev { background: var(--accent-violet) }
  .status-segment.cadrage { background: var(--accent-yellow) }
  .status-segment.archived { background: var(--text-muted) }
  .status-legend { display: flex; gap: 0.75rem; margin-top: 0.3rem }
  .legend-item { font-size: 0.6rem; color: var(--text-muted); display: flex; align-items: center; gap: 0.25rem }
  .legend-dot { width: 6px; height: 6px; border-radius: 50% }
  .legend-dot.prod { background: var(--accent-green) }
  .legend-dot.dev { background: var(--accent-violet) }
  .legend-dot.cadrage { background: var(--accent-yellow) }
  .legend-dot.archived { background: var(--text-muted) }

  .last-session-card { cursor: pointer; text-align: left; width: 100% }
  .ls-row { display: flex; align-items: center; gap: 0.5rem }
  .ls-icon { font-size: 0.7rem; color: var(--text-muted) }
  .ls-label { font-size: 0.75rem; color: var(--text-muted) }
  .ls-type { font-size: 0.65rem; padding: 0.1rem 0.35rem; border-radius: 4px; background: rgba(201, 160, 255, 0.12); color: var(--accent-violet); border: 1px solid rgba(201, 160, 255, 0.25) }
  .ls-spacer { flex: 1 }
  .ls-date { font-size: 0.65rem; color: var(--text-muted); font-family: var(--font-mono) }
  .ls-detail { margin-top: 0.5rem; padding-top: 0.5rem; border-top: 1px solid var(--border); display: flex; flex-direction: column; gap: 0.2rem }
  .ls-detail-row { display: flex; gap: 0.75rem; font-size: 0.7rem }
  .ls-key { color: var(--text-muted); min-width: 50px }
  .ls-val { color: var(--accent-cyan); font-family: var(--font-mono); font-size: 0.65rem }

  .stale-card { border-color: var(--accent-yellow) }
  .stale-card h3 { margin-bottom: 0.4rem }
  .stale-row { display: flex; align-items: center; gap: 0.5rem; font-size: 0.8rem; padding: 0.15rem 0 }
  .stale-name { color: var(--text-primary) }
  .stale-project { font-size: 0.6rem; padding: 0.1rem 0.3rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 3px; color: var(--text-muted) }
  .stale-spacer { flex: 1 }
  .stale-days { font-size: 0.65rem; color: var(--accent-yellow); font-family: var(--font-mono) }

  .services-details { margin-top: 0.25rem }
  .services-summary {
    cursor: pointer;
    font-size: 0.8rem;
    color: var(--text-muted);
    font-family: var(--font-mono);
    padding: 0.4rem 0;
    list-style: none;
    user-select: none;
  }
  .services-summary::-webkit-details-marker { display: none }
  .services-summary::before { content: "▸ "; font-size: 0.7rem }
  .services-details[open] .services-summary::before { content: "▾ " }
  .services-summary:hover { color: var(--accent-violet) }

  .top-stack { display: flex; flex-wrap: wrap; gap: 0.35rem; margin-bottom: 0.5rem }
  .stack-pill { font-size: 0.7rem; padding: 0.2rem 0.55rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: 12px; color: var(--text-secondary); display: flex; align-items: center; gap: 0.3rem; font-family: var(--font-mono) }
  .pill-count { font-size: 0.55rem; background: var(--bg-tertiary); padding: 0 0.25rem; border-radius: 6px; color: var(--text-muted) }
</style>
