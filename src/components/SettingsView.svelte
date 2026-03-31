<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { isPermissionGranted, requestPermission, sendNotification } from "@tauri-apps/plugin-notification";

  interface Props { onBack: () => void }
  let { onBack }: Props = $props();

  interface NotifConfig {
    enabled: boolean;
    threshold_hours?: number;
    threshold_days?: number;
    threshold?: number;
  }

  interface Settings {
    notifications: {
      enabled: boolean;
      poll_interval_sec: number;
      claim_stale: NotifConfig;
      intention_stale: NotifConfig;
      engine_down: NotifConfig;
      session_duration: NotifConfig;
      ratio_alert: NotifConfig;
    };
  }

  let settings: Settings | null = $state(null);
  let loading = $state(true);
  let saving = $state(false);
  let saved = $state(false);
  let permissionGranted = $state(false);
  let appVersion = $state("...");

  async function load() {
    try {
      settings = await invoke("load_settings") as Settings;
      appVersion = await invoke("get_app_version") as string;
      permissionGranted = await isPermissionGranted();
    } catch (e) {
      console.error("Settings load error:", e);
    }
    loading = false;
  }
  load();

  async function save() {
    if (!settings) return;
    saving = true;
    try {
      await invoke("save_settings", { settings });
      saved = true;
      setTimeout(() => saved = false, 2000);
    } catch (e) {
      console.error("Settings save error:", e);
    }
    saving = false;
  }

  async function requestNotifPermission() {
    const perm = await requestPermission();
    permissionGranted = perm === "granted";
  }

  async function testNotification() {
    if (!permissionGranted) {
      await requestNotifPermission();
    }
    if (permissionGranted) {
      sendNotification({ title: "Synapse", body: "Notifications fonctionnelles !" });
    }
  }

  const NOTIF_ITEMS = [
    { key: "claim_stale", label: "Claims stale", desc: "Session ouverte trop longtemps", unit: "heures", field: "threshold_hours" },
    { key: "intention_stale", label: "Intentions stale", desc: "Intention active non mise a jour", unit: "jours", field: "threshold_days" },
    { key: "engine_down", label: "Brain-engine down", desc: "Le brain-engine ne repond plus", unit: null, field: null },
    { key: "session_duration", label: "Duree de session", desc: "Rappel de pause apres X heures", unit: "heures", field: "threshold_hours" },
    { key: "ratio_alert", label: "Ratio use/build", desc: "Ratio trop bas sur 7 jours", unit: "ratio min", field: "threshold" },
  ] as const;
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>← Dashboard</button>
    <h2>⚙️ Settings</h2>
    <div class="header-actions">
      {#if saved}
        <span class="saved-badge">✅ Saved</span>
      {/if}
      <button class="save-btn" onclick={save} disabled={saving || !settings}>
        {saving ? "..." : "Save"}
      </button>
    </div>
  </div>

  {#if loading}
    <p class="muted">Loading settings...</p>
  {:else if settings}

    <!-- Notifications Section -->
    <section class="card">
      <div class="section-header">
        <h3>🔔 Notifications</h3>
        <label class="toggle-row master-toggle">
          <input type="checkbox" bind:checked={settings.notifications.enabled} />
          <span class="toggle-label">{settings.notifications.enabled ? "Actives" : "Desactivees"}</span>
        </label>
      </div>

      {#if !permissionGranted}
        <div class="permission-banner">
          <span>⚠️ Permissions notifications non accordees</span>
          <button class="perm-btn" onclick={requestNotifPermission}>Autoriser</button>
        </div>
      {:else}
        <button class="test-btn" onclick={testNotification}>🧪 Tester une notification</button>
      {/if}

      {#if settings.notifications.enabled}
        <div class="poll-row">
          <span class="poll-label">Frequence de verification</span>
          <select class="poll-select" bind:value={settings.notifications.poll_interval_sec}>
            <option value={60}>1 min</option>
            <option value={120}>2 min</option>
            <option value={300}>5 min</option>
            <option value={600}>10 min</option>
            <option value={900}>15 min</option>
          </select>
        </div>

        <div class="notif-list">
          {#each NOTIF_ITEMS as item}
            {@const config = settings.notifications[item.key as keyof typeof settings.notifications] as NotifConfig}
            <div class="notif-item">
              <div class="notif-main">
                <label class="toggle-row">
                  <input type="checkbox" bind:checked={config.enabled} />
                  <div class="notif-text">
                    <span class="notif-label">{item.label}</span>
                    <span class="notif-desc">{item.desc}</span>
                  </div>
                </label>
              </div>
              {#if config.enabled && item.field && item.unit}
                <div class="notif-threshold">
                  <span class="threshold-label">Seuil :</span>
                  {#if item.field === "threshold_hours"}
                    <input type="number" class="threshold-input" bind:value={config.threshold_hours} min="1" max="24" />
                  {:else if item.field === "threshold_days"}
                    <input type="number" class="threshold-input" bind:value={config.threshold_days} min="1" max="30" />
                  {:else if item.field === "threshold"}
                    <input type="number" class="threshold-input" bind:value={config.threshold} min="0.1" max="2" step="0.1" />
                  {/if}
                  <span class="threshold-unit">{item.unit}</span>
                </div>
              {/if}
            </div>
          {/each}
        </div>
      {/if}
    </section>

    <!-- Help -->
    <section class="card">
      <h3>❓ Help</h3>
      <div class="help-list">
        <div class="help-item">
          <span class="help-q">Comment connecter mon brain ?</span>
          <span class="help-a">Au lancement, choisis "Local" et selectionne ton dossier brain. Synapse detecte automatiquement brain-compose.yml.</span>
        </div>
        <div class="help-item">
          <span class="help-q">Comment changer de tier ?</span>
          <span class="help-a">Va dans Kernel → Tier Gate → entre ta Brain API Key → Valider. Le tier se met a jour partout.</span>
        </div>
        <div class="help-item">
          <span class="help-q">Pourquoi certaines vues sont grisees ?</span>
          <span class="help-a">Ces vues requierent un tier superieur. Survole pour voir le tier requis. Upgrade ta cle pour debloquer.</span>
        </div>
        <div class="help-item">
          <span class="help-q">Ou sont les docs du brain ?</span>
          <span class="help-a">Dans la sidebar → Guide. Ce sont les 16 guides humains du brain (getting-started, architecture, sessions...).</span>
        </div>
        <div class="help-item">
          <span class="help-q">Le dashboard ne se met pas a jour ?</span>
          <span class="help-a">Clique le bouton ↻ dans la sidebar. Les donnees se rechargent aussi a chaque changement de vue.</span>
        </div>
        <div class="help-item">
          <span class="help-q">Comment lancer brain-engine ?</span>
          <span class="help-a">Dans ton terminal : <code>cd ~/Dev/Brain && bash brain-engine/start.sh</code>. Ou depuis Kernel → Services.</span>
        </div>
      </div>
      <div class="help-footer">
        <a class="help-link" href="https://discord.gg/nqAVHMphXc" target="_blank">💬 Discord — Le Brain</a>
      </div>
    </section>

    <!-- About -->
    <section class="card">
      <h3>📦 Synapse</h3>
      <div class="about-grid">
        <span class="about-label">Version</span><span class="about-value">{appVersion}</span>
        <span class="about-label">Runtime</span><span class="about-value">Tauri v2 + Svelte 5</span>
        <span class="about-label">Config</span><span class="about-value">~/.config/synapse/settings.json</span>
      </div>
    </section>

    <!-- Synapse Changelog -->
    <section class="card">
      <h3>📋 Synapse Changelog</h3>
      <div class="changelog">
        <div class="cl-version">
          <span class="cl-tag">v0.9.0</span>
          <span class="cl-date">2026-03-31</span>
        </div>
        <ul class="cl-list">
          <li>Tier Gate UI — edit API key + validate dans KernelView</li>
          <li>Agents tier-aware — badge tier color-coded + 🔒 locked agents</li>
          <li>Filtre par tier + toggle show/hide locked agents</li>
          <li>Sidebar dynamique — view-catalog avec vues lockees par tier</li>
          <li>DocsView (Guide) — 16 guides humains lisibles dans l'app</li>
          <li>Help FAQ — 6 questions + lien Discord</li>
          <li>7 vues routees (coach, analytics, pulse, workflows, workspace, handoffs, ADR)</li>
          <li>Global refresh auto apres changement de tier</li>
          <li>Audit distribution — 8 traces perso nettoyees</li>
          <li>Health checks → localhost (template-ready, zero remote dependency)</li>
          <li>Cosmos embarque — 829 embeddings UMAP des le fresh fork</li>
        </ul>
        <div class="cl-version">
          <span class="cl-tag">v0.8.1</span>
          <span class="cl-date">2026-03-29</span>
        </div>
        <ul class="cl-list">
          <li>Fix sessions — colonnes ADR-046 enrichies (project, energy, tags)</li>
          <li>Fix duration_min — parsing robuste string/int</li>
          <li>Analytics — charge toutes les sessions (500) au lieu de 50</li>
          <li>Nettoyage energy — normalisation donnees sales (H, 0.8 → high)</li>
        </ul>
        <div class="cl-version">
          <span class="cl-tag">v0.8.0</span>
          <span class="cl-date">2026-03-29</span>
        </div>
        <ul class="cl-list">
          <li>SYN-1 BrainView — PulseView, KernelView, AnalyticsView</li>
          <li>Sidebar Brain premier citoyen (3 sous-vues)</li>
          <li>Refresh global depuis sidebar</li>
          <li>Backend SQLite natif (brain.db)</li>
          <li>Pagination sessions (50 + charger plus)</li>
          <li>ServiceControls deplaces dans KernelView</li>
          <li>Heatmap integree dans Analytics</li>
        </ul>
        <div class="cl-version">
          <span class="cl-tag">v0.7.0</span>
          <span class="cl-date">2026-03-29</span>
        </div>
        <ul class="cl-list">
          <li>Cosmos V2 — visualisation 3D, liens semantiques, slider seuil</li>
          <li>Fondations tests — 27 tests (Vitest + testing-library)</li>
          <li>CI/CD Gitea — build + tests automatises</li>
          <li>SYN-0 complet</li>
        </ul>
        <div class="cl-version">
          <span class="cl-tag">v0.6.0</span>
          <span class="cl-date">2026-03-28</span>
        </div>
        <ul class="cl-list">
          <li>WorkflowsView — launch + args + badges status</li>
          <li>Coach V2 — metabolism timeline</li>
          <li>SessionHeatmap — GitHub-style violet-chaton, 90 jours</li>
          <li>Sessions V2 — types 4 couleurs, filtre tags (ADR-047)</li>
          <li>BSI enrichi — project, energy, tags, deliverables (ADR-046)</li>
          <li>Cross-navigation — 13 connexions inter-vues</li>
          <li>BacklogView, HandoffsView v2</li>
        </ul>
        <div class="cl-version">
          <span class="cl-tag">v0.5.0</span>
          <span class="cl-date">2026-03-27</span>
        </div>
        <ul class="cl-list">
          <li>Refacto brain.rs — 9 modules (parsers, focus, intentions, projects, todos, coach, services, cosmos, views)</li>
          <li>Fix slug FocusView — navigation projet fiable (resolve_slug backend)</li>
          <li>Fix version dynamique — lue depuis Cargo.toml</li>
          <li>Fix domaines agents — extraction dynamique</li>
          <li>Audit coherence — 3 intentions orphelines corrigees</li>
          <li>Fix perf list_projects — read_intentions 1x au lieu de Nx</li>
          <li>WorkspaceView — filtres par categorie, expansion markdown</li>
          <li>FocusView — accordions, parsing structure, ecosystem grid</li>
        </ul>
        <div class="cl-version">
          <span class="cl-tag">v0.4.0</span>
          <span class="cl-date">2026-03-27</span>
        </div>
        <ul class="cl-list">
          <li>Sidebar navigation persistante (3 groupes)</li>
          <li>Now + Focus views (BrainFileView generique)</li>
          <li>Coach View — cockpit progression complet</li>
          <li>Todos View — agregation fichiers todo/</li>
          <li>Handoffs View — rendu markdown</li>
          <li>Changelog View — wiki/CHANGELOG.md</li>
          <li>Settings — config persistee + notifications</li>
          <li>Notifications desktop (5 types, polling configurable)</li>
          <li>Intentions archive (filtre Done)</li>
          <li>Syntax highlighting (highlight.js, 10 langages)</li>
        </ul>
        <div class="cl-version">
          <span class="cl-tag">v0.3.0</span>
          <span class="cl-date">2026-03-27</span>
        </div>
        <ul class="cl-list">
          <li>Cosmos 3D — UMAP 2949 chunks, Three.js shader custom</li>
          <li>Services panel v2 — runtime reel, PID, start/stop/restart</li>
          <li>Wiki markdown rendering (marked.js)</li>
          <li>AgentsView type filter (7 types)</li>
          <li>Cron badges</li>
        </ul>
        <div class="cl-version">
          <span class="cl-tag">v0.1.0</span>
          <span class="cl-date">2026-03-26</span>
        </div>
        <ul class="cl-list">
          <li>Initial release — Hub, Overview, Projects, Agents, ADR, Sessions</li>
          <li>Search, Quick Capture, Services controls</li>
          <li>15MB binary, COSMIC validated</li>
        </ul>
      </div>
    </section>

  {/if}
</div>

<style>
  .view { padding: 1rem 1.25rem; overflow-y: auto; height: 100% }
  .view-header { display: flex; align-items: center; gap: 1rem; margin-bottom: 1rem }
  .back { padding: 0.3rem 0.7rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.8rem; transition: all 0.2s }
  .back:hover { border-color: var(--accent-violet); color: var(--accent-violet) }
  h2 { font-size: 1rem; font-family: var(--font-mono); flex: 1 }
  .header-actions { display: flex; align-items: center; gap: 0.5rem }
  .saved-badge { font-size: 0.75rem; color: var(--accent-green) }
  .save-btn { padding: 0.3rem 0.8rem; background: var(--accent-violet); border: none; border-radius: var(--radius); color: #fff; cursor: pointer; font-size: 0.8rem; font-family: var(--font-mono); transition: opacity 0.2s }
  .save-btn:hover { opacity: 0.9 }
  .save-btn:disabled { opacity: 0.5; cursor: default }
  .muted { color: var(--text-muted); font-style: italic; font-size: 0.8rem; padding: 2rem; text-align: center }

  .card { background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); padding: 0.75rem 1rem; margin-bottom: 0.75rem }
  .card h3 { font-size: 0.85rem; font-family: var(--font-mono); color: var(--accent-violet); margin: 0 0 0.5rem }

  .section-header { display: flex; align-items: center; justify-content: space-between; margin-bottom: 0.5rem }
  .section-header h3 { margin: 0 }

  .master-toggle { gap: 0.4rem }
  .toggle-row { display: flex; align-items: center; gap: 0.5rem; cursor: pointer }
  .toggle-row input[type="checkbox"] { width: 16px; height: 16px; accent-color: var(--accent-violet); cursor: pointer }
  .toggle-label { font-size: 0.75rem; color: var(--text-muted); font-family: var(--font-mono) }

  .permission-banner { display: flex; align-items: center; justify-content: space-between; padding: 0.5rem 0.75rem; background: rgba(239, 168, 68, 0.1); border: 1px solid rgba(239, 168, 68, 0.3); border-radius: var(--radius); font-size: 0.75rem; color: #f0a030; margin-bottom: 0.5rem }
  .perm-btn { padding: 0.2rem 0.6rem; background: rgba(239, 168, 68, 0.2); border: 1px solid rgba(239, 168, 68, 0.4); border-radius: var(--radius); color: #f0a030; cursor: pointer; font-size: 0.7rem }
  .test-btn { padding: 0.25rem 0.6rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.7rem; margin-bottom: 0.5rem; transition: all 0.2s }
  .test-btn:hover { border-color: var(--accent-violet); color: var(--accent-violet) }

  .poll-row { display: flex; align-items: center; gap: 0.5rem; margin-bottom: 0.75rem; padding-bottom: 0.5rem; border-bottom: 1px solid var(--border) }
  .poll-label { font-size: 0.75rem; color: var(--text-muted); flex: 1 }
  .poll-select { padding: 0.2rem 0.5rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-primary); font-size: 0.75rem; cursor: pointer }

  .notif-list { display: flex; flex-direction: column; gap: 0.4rem }
  .notif-item { padding: 0.5rem 0.6rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius) }
  .notif-main { display: flex; align-items: center }
  .notif-text { display: flex; flex-direction: column }
  .notif-label { font-size: 0.8rem; color: var(--text-primary); font-weight: 600 }
  .notif-desc { font-size: 0.65rem; color: var(--text-muted) }

  .notif-threshold { display: flex; align-items: center; gap: 0.4rem; margin-top: 0.35rem; padding-top: 0.35rem; border-top: 1px solid var(--border) }
  .threshold-label { font-size: 0.65rem; color: var(--text-muted) }
  .threshold-input { width: 50px; padding: 0.15rem 0.3rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: 4px; color: var(--text-primary); font-size: 0.75rem; font-family: var(--font-mono); text-align: center }
  .threshold-input:focus { border-color: var(--accent-violet); outline: none }
  .threshold-unit { font-size: 0.65rem; color: var(--text-muted) }

  .help-list { display: flex; flex-direction: column; gap: 0.5rem }
  .help-item { padding: 0.5rem 0.6rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius) }
  .help-q { display: block; font-size: 0.8rem; font-weight: 600; color: var(--text-primary); margin-bottom: 0.2rem }
  .help-a { display: block; font-size: 0.7rem; color: var(--text-muted); line-height: 1.5 }
  .help-a code { font-family: var(--font-mono); font-size: 0.65rem; background: var(--bg-secondary); padding: 0.1rem 0.3rem; border-radius: 3px; color: var(--accent-cyan) }
  .help-footer { margin-top: 0.6rem; text-align: center }
  .help-link { font-size: 0.75rem; color: var(--accent-violet); text-decoration: none; transition: opacity 0.2s }
  .help-link:hover { opacity: 0.8; text-decoration: underline }

  .about-grid { display: grid; grid-template-columns: 80px 1fr; gap: 0.25rem 0.75rem; font-size: 0.75rem }
  .about-label { color: var(--text-muted) }
  .about-value { color: var(--text-primary); font-family: var(--font-mono) }

  .changelog { display: flex; flex-direction: column; gap: 0.5rem }
  .cl-version { display: flex; align-items: center; gap: 0.5rem; margin-top: 0.25rem }
  .cl-tag { font-family: var(--font-mono); font-size: 0.8rem; font-weight: 700; color: var(--accent-violet) }
  .cl-date { font-size: 0.65rem; color: var(--text-muted); font-family: var(--font-mono) }
  .cl-list { padding-left: 1.25rem; margin: 0.15rem 0 0.5rem; font-size: 0.7rem; color: var(--text-secondary); line-height: 1.6 }
  .cl-list li { margin: 0.1rem 0 }
</style>
