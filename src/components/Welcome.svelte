<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import type { BrainProfile } from "../lib/profiles";
  import { DEFAULT_PROFILES } from "../lib/profiles";

  interface Props {
    onConnect: (profile: BrainProfile) => void;
  }

  let { onConnect }: Props = $props();

  let mode: "choose" | "remote" | "setup" = $state("choose");
  let remoteUrl = $state("");
  let remoteName = $state("");
  let error = $state("");
  let connecting = $state(false);
  let detectedPath = $state("");
  let scanDone = $state(false);
  let manualPath = $state("");
  let setupName = $state("");
  let setupPath = $state("");
  let setupRunning = $state(false);
  let setupLog = $state("");

  // Auto-detect local brain on mount
  async function detectLocal() {
    try {
      const path: string | null = await invoke("detect_brain");
      if (path) detectedPath = path;
    } catch {}
    scanDone = true;
  }
  detectLocal();

  function connectLocal() {
    const path = detectedPath || manualPath.trim();
    if (!path) {
      error = "No brain path — enter the path manually";
      return;
    }
    const profile: BrainProfile = {
      id: "local",
      name: "Local Brain",
      type: "local",
      endpoint: "http://localhost:3577/mcp/",
      brainPath: path,
      autoConnect: true,
      color: "#9adba8",
    };
    connecting = true;
    onConnect(profile);
  }

  async function runSetup() {
    if (!setupName.trim() || !setupPath.trim()) {
      error = "Brain name and path are required";
      return;
    }
    error = "";
    setupRunning = true;
    setupLog = "Starting setup...";
    try {
      await invoke("setup_brain", {
        brainName: setupName.trim(),
        brainPath: setupPath.trim(),
      });
      // Poll progress
      const poll = setInterval(async () => {
        try {
          const progress: string = await invoke("setup_brain_progress");
          if (progress.startsWith("error:")) {
            clearInterval(poll);
            error = progress.replace("error:", "");
            setupLog = "";
            setupRunning = false;
          } else if (progress === "done") {
            clearInterval(poll);
            setupLog = "Brain ready!";
            setupRunning = false;
            await detectLocal();
            setTimeout(() => { mode = "choose"; }, 1500);
          } else {
            setupLog = progress === "cloning" ? "Cloning template..."
              : progress === "setting up" ? "Setting up brain (satellites, config, deps)..."
              : progress === "starting engine" ? "Starting brain engine..."
              : progress;
          }
        } catch { /* ignore poll errors */ }
      }, 2000);
    } catch (e) {
      error = `Setup failed: ${e}`;
      setupLog = "";
      setupRunning = false;
    }
  }

  function connectDemo() {
    connecting = true;
    onConnect(DEFAULT_PROFILES[0]);
  }

  function connectRemote() {
    if (!remoteUrl.trim()) {
      error = "URL requise";
      return;
    }
    const profile: BrainProfile = {
      id: `remote-${Date.now()}`,
      name: remoteName || "Remote Brain",
      type: "remote",
      endpoint: remoteUrl.trim(),
      autoConnect: false,
      color: "#a4b4ff",
    };
    connecting = true;
    onConnect(profile);
  }
</script>

<div class="welcome">
  <div class="welcome-content">
    <div class="logo">⚡</div>
    <h1>Synapse</h1>
    <p class="subtitle">Brain Native Desktop App</p>

    {#if mode === "choose"}
      <div class="options">
        <div class="local-section">
          <button class="option local" onclick={connectLocal} disabled={connecting}>
            <span class="option-icon">🏠</span>
            <div class="option-text">
              <span class="option-title">Local Brain</span>
              {#if detectedPath}
                <span class="option-desc detected">{detectedPath}</span>
              {:else if !scanDone}
                <span class="option-desc">Scanning...</span>
              {:else if manualPath.trim()}
                <span class="option-desc detected">{manualPath.trim()}</span>
              {:else}
                <span class="option-desc not-found">Not found — enter path below</span>
              {/if}
            </div>
            {#if detectedPath}
              <span class="detected-badge">detected</span>
            {/if}
          </button>
          {#if scanDone && !detectedPath}
            <input
              type="text"
              bind:value={manualPath}
              placeholder="/home/user/Dev/Brain"
              class="input manual-path"
            />
            <p class="hint">Tip: set BRAIN_ROOT env var or create ~/.config/brain-path</p>
          {/if}
        </div>

        <button class="option remote" onclick={() => (mode = "remote")} disabled={connecting}>
          <span class="option-icon">🌐</span>
          <div class="option-text">
            <span class="option-title">Remote Brain</span>
            <span class="option-desc">Connect to a brain on your VPS</span>
          </div>
        </button>

        <button class="option demo" onclick={connectDemo} disabled={connecting}>
          <span class="option-icon">👁️</span>
          <div class="option-text">
            <span class="option-title">Demo</span>
            <span class="option-desc">Explore a read-only brain showcase</span>
          </div>
        </button>

        <button class="option setup" onclick={() => (mode = "setup")} disabled={connecting}>
          <span class="option-icon">⚡</span>
          <div class="option-text">
            <span class="option-title">Setup New Brain</span>
            <span class="option-desc">Clone the template and initialize your brain</span>
          </div>
        </button>
      </div>

      {#if error}
        <p class="error">{error}</p>
      {/if}
    {:else if mode === "remote"}
      <div class="remote-form">
        <input
          type="text"
          bind:value={remoteName}
          placeholder="Brain name (optional)"
          class="input"
        />
        <input
          type="url"
          bind:value={remoteUrl}
          placeholder="https://brain.example.com/mcp/"
          class="input"
        />
        {#if error}
          <p class="error">{error}</p>
        {/if}
        <div class="form-actions">
          <button class="btn secondary" onclick={() => (mode = "choose")}>← Back</button>
          <button class="btn primary" onclick={connectRemote} disabled={connecting}>
            Connect
          </button>
        </div>
      </div>
    {:else if mode === "setup"}
      <div class="setup-form">
        <p class="setup-title">Initialize a new brain from the Cortex template</p>
        <input
          type="text"
          bind:value={setupName}
          placeholder="Brain name (e.g. my-brain)"
          class="input"
          disabled={setupRunning}
        />
        <input
          type="text"
          bind:value={setupPath}
          placeholder="Brain path (e.g. ~/Dev/Brain)"
          class="input mono"
          disabled={setupRunning}
        />
        {#if error}
          <p class="error">{error}</p>
        {/if}
        {#if setupLog}
          <pre class="setup-log">{setupLog}</pre>
        {/if}
        <div class="form-actions">
          <button class="btn secondary" onclick={() => { mode = "choose"; error = ""; setupLog = ""; }} disabled={setupRunning}>
            ← Back
          </button>
          <button class="btn primary" onclick={runSetup} disabled={setupRunning}>
            {setupRunning ? "Setting up..." : "Initialize"}
          </button>
        </div>
      </div>
    {/if}

    {#if connecting}
      <p class="connecting">Connecting...</p>
    {/if}
  </div>
</div>

<style>
  .welcome {
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    background: radial-gradient(ellipse at center, var(--bg-secondary) 0%, var(--bg-primary) 70%);
  }

  .welcome-content {
    text-align: center;
    max-width: 480px;
    padding: 2rem;
  }

  .logo {
    font-size: 3rem;
    margin-bottom: 0.5rem;
  }

  h1 {
    font-family: var(--font-mono);
    font-size: 2rem;
    color: var(--accent-violet);
    margin-bottom: 0.25rem;
  }

  .subtitle {
    color: var(--text-muted);
    margin-bottom: 2rem;
    font-size: 0.9rem;
  }

  .options {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }

  .option {
    display: flex;
    align-items: center;
    gap: 1rem;
    padding: 1rem 1.25rem;
    background: var(--bg-secondary);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    cursor: pointer;
    text-align: left;
    color: var(--text-primary);
    transition: border-color 0.2s, background 0.2s;
  }

  .option:hover:not(:disabled) {
    background: var(--bg-tertiary);
    border-color: var(--accent-violet);
  }

  .option:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .option-icon {
    font-size: 1.5rem;
    flex-shrink: 0;
  }

  .option-text {
    display: flex;
    flex-direction: column;
    gap: 0.15rem;
    flex: 1;
  }

  .option-title {
    font-weight: 600;
    font-size: 0.95rem;
  }

  .option-desc {
    font-size: 0.8rem;
    color: var(--text-muted);
  }

  .option-desc.detected {
    color: var(--accent-green);
    font-family: var(--font-mono);
    font-size: 0.75rem;
  }

  .local-section {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  .manual-path {
    font-family: var(--font-mono);
    font-size: 0.8rem;
  }

  .option-desc.not-found {
    color: var(--accent-yellow);
  }

  .hint {
    font-size: 0.7rem;
    color: var(--text-muted);
    margin: 0;
    padding-left: 0.25rem;
  }

  .detected-badge {
    font-size: 0.65rem;
    padding: 0.15rem 0.5rem;
    background: rgba(154, 219, 168, 0.15);
    border: 1px solid var(--accent-green);
    border-radius: 10px;
    color: var(--accent-green);
    text-transform: uppercase;
    letter-spacing: 0.05em;
    flex-shrink: 0;
  }

  .remote-form {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }

  .input {
    padding: 0.75rem 1rem;
    background: var(--bg-secondary);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    color: var(--text-primary);
    font-size: 0.9rem;
    outline: none;
  }

  .input:focus {
    border-color: var(--accent-violet);
  }

  .input::placeholder {
    color: var(--text-muted);
  }

  .form-actions {
    display: flex;
    gap: 0.5rem;
    justify-content: flex-end;
  }

  .btn {
    padding: 0.6rem 1.25rem;
    border-radius: var(--radius);
    font-size: 0.9rem;
    cursor: pointer;
    border: 1px solid var(--border);
    transition: all 0.2s;
  }

  .btn.primary {
    background: var(--accent-violet);
    color: var(--bg-primary);
    border-color: var(--accent-violet);
    font-weight: 600;
  }

  .btn.primary:hover:not(:disabled) {
    background: #d4b0ff;
  }

  .btn.secondary {
    background: var(--bg-secondary);
    color: var(--text-secondary);
  }

  .btn.secondary:hover {
    background: var(--bg-tertiary);
  }

  .btn:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .option.setup {
    border-color: rgba(201, 160, 255, 0.3);
  }
  .option.setup:hover:not(:disabled) {
    border-color: var(--accent-violet);
    background: rgba(201, 160, 255, 0.05);
  }

  .setup-form {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    text-align: left;
  }

  .setup-title {
    font-size: 0.85rem;
    color: var(--text-muted);
    text-align: center;
    margin-bottom: 0.25rem;
  }

  .input.mono {
    font-family: var(--font-mono);
    font-size: 0.8rem;
  }

  .setup-log {
    font-family: var(--font-mono);
    font-size: 0.7rem;
    color: var(--text-muted);
    background: var(--bg-primary);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 0.75rem;
    max-height: 200px;
    overflow-y: auto;
    white-space: pre-wrap;
    word-break: break-word;
    text-align: left;
  }

  .error {
    color: var(--accent-red);
    font-size: 0.85rem;
    margin-top: 0.75rem;
  }

  .connecting {
    color: var(--accent-cyan);
    margin-top: 1rem;
    font-size: 0.85rem;
    animation: pulse 1.5s infinite;
  }

  @keyframes pulse {
    0%, 100% { opacity: 1; }
    50% { opacity: 0.5; }
  }
</style>
