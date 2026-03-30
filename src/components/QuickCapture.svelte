<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  interface Props {
    brainPath: string;
    onCaptured: () => void;
    targetFile?: string;
  }

  let { brainPath, onCaptured, targetFile }: Props = $props();

  let mode: "todo" | "intention" = $state("todo");
  let text = $state("");
  let project = $state("");
  let status = $state("");
  let submitting = $state(false);

  async function submit() {
    if (!text.trim()) return;
    submitting = true;
    status = "";

    try {
      if (mode === "todo") {
        const result: string = await invoke("add_todo", {
          brainPath,
          text: text.trim(),
          targetFile: targetFile || null,
        });
        status = result;
      } else {
        const result: string = await invoke("add_intention", {
          brainPath,
          name: text.trim(),
          project: project.trim(),
        });
        status = result;
      }
      text = "";
      project = "";
      onCaptured();
    } catch (e) {
      status = `Error: ${e}`;
    }
    submitting = false;
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      submit();
    }
    if (e.key === "Tab" && !e.shiftKey) {
      e.preventDefault();
      mode = mode === "todo" ? "intention" : "todo";
    }
  }
</script>

<div class="capture">
  <div class="capture-tabs">
    <button
      class="tab"
      class:active={mode === "todo"}
      onclick={() => (mode = "todo")}
    >
      ⬜ Todo
    </button>
    <button
      class="tab"
      class:active={mode === "intention"}
      onclick={() => (mode = "intention")}
    >
      💡 Intention
    </button>
  </div>
  <div class="capture-input">
    <input
      type="text"
      bind:value={text}
      placeholder={mode === "todo" ? "New todo..." : "New intention name..."}
      onkeydown={handleKeydown}
      disabled={submitting}
    />
    {#if mode === "intention"}
      <input
        type="text"
        bind:value={project}
        placeholder="project (optional)"
        class="project-input"
        onkeydown={handleKeydown}
        disabled={submitting}
      />
    {/if}
    <button class="submit" onclick={submit} disabled={submitting || !text.trim()}>
      {submitting ? "..." : "↵"}
    </button>
  </div>
  {#if status}
    <p class="status" class:error={status.startsWith("Error")}>{status}</p>
  {/if}
</div>

<style>
  .capture {
    background: var(--bg-secondary);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    overflow: hidden;
  }

  .capture-tabs {
    display: flex;
    border-bottom: 1px solid var(--border);
  }

  .tab {
    flex: 1;
    padding: 0.4rem;
    background: transparent;
    border: none;
    color: var(--text-muted);
    font-size: 0.75rem;
    cursor: pointer;
    transition: all 0.2s;
  }

  .tab.active {
    color: var(--accent-violet);
    background: var(--bg-tertiary);
  }

  .tab:hover:not(.active) {
    color: var(--text-secondary);
  }

  .capture-input {
    display: flex;
    gap: 0;
    align-items: center;
  }

  input {
    flex: 1;
    padding: 0.6rem 0.75rem;
    background: transparent;
    border: none;
    color: var(--text-primary);
    font-size: 0.85rem;
    outline: none;
  }

  input::placeholder {
    color: var(--text-muted);
  }

  .project-input {
    max-width: 140px;
    border-left: 1px solid var(--border);
    font-size: 0.8rem;
  }

  .submit {
    padding: 0.6rem 0.75rem;
    background: transparent;
    border: none;
    border-left: 1px solid var(--border);
    color: var(--accent-violet);
    cursor: pointer;
    font-size: 1rem;
    transition: color 0.2s;
  }

  .submit:hover:not(:disabled) {
    color: var(--accent-pink);
  }

  .submit:disabled {
    color: var(--text-muted);
    cursor: not-allowed;
  }

  .status {
    padding: 0.3rem 0.75rem;
    font-size: 0.75rem;
    color: var(--accent-green);
    border-top: 1px solid var(--border);
  }

  .status.error {
    color: var(--accent-red);
  }
</style>
