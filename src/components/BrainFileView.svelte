<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { renderMarkdown } from "../lib/markdown";

  interface Props {
    brainPath: string;
    relative: string;
    title: string;
    icon: string;
    onBack: () => void;
  }
  let { brainPath, relative, title, icon, onBack }: Props = $props();

  let renderedHtml = $state("");
  let loading = $state(true);
  let error = $state("");

  async function load() {
    try {
      const content: string = await invoke("read_brain_file", { brainPath, relative });
      renderedHtml = await renderMarkdown(content);
    } catch (e: any) {
      error = e?.toString() || "File not found";
    }
    loading = false;
  }
  load();
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>← Dashboard</button>
    <h2>{icon} {title}</h2>
  </div>

  {#if loading}
    <p class="muted">Loading...</p>
  {:else if error}
    <p class="error">{error}</p>
  {:else}
    <div class="markdown">{@html renderedHtml}</div>
  {/if}
</div>

<style>
  .view { padding: 1rem 1.25rem; overflow-y: auto; height: 100% }
  .view-header { display: flex; align-items: center; gap: 1rem; margin-bottom: 1rem }
  .back { padding: 0.3rem 0.7rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.8rem; transition: all 0.2s }
  .back:hover { border-color: var(--accent-violet); color: var(--accent-violet) }
  h2 { font-size: 1rem; font-family: var(--font-mono); flex: 1 }

  .markdown :global(h1) { font-size: 1.1rem; font-weight: 700; color: var(--accent-violet); margin: 0.8rem 0 0.4rem; font-family: var(--font-mono) }
  .markdown :global(h2) { font-size: 0.95rem; font-weight: 600; color: var(--accent-violet); margin: 0.7rem 0 0.3rem; font-family: var(--font-mono) }
  .markdown :global(h3) { font-size: 0.85rem; font-weight: 600; color: var(--text-primary); margin: 0.5rem 0 0.25rem; font-family: var(--font-mono) }
  .markdown :global(p) { margin: 0.4rem 0 }
  .markdown :global(ul), .markdown :global(ol) { padding-left: 1.5rem; margin: 0.3rem 0 }
  .markdown :global(li) { margin: 0.15rem 0 }
  .markdown :global(code) { font-family: var(--font-mono); font-size: 0.75rem; background: var(--bg-primary); padding: 0.1rem 0.35rem; border-radius: 3px; color: var(--accent-cyan) }
  .markdown :global(pre) { background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); padding: 0.6rem 0.8rem; margin: 0.4rem 0; overflow-x: auto }
  .markdown :global(pre code) { background: none; padding: 0; font-size: 0.72rem; color: var(--text-secondary) }
  .markdown :global(blockquote) { border-left: 3px solid var(--accent-violet); padding-left: 0.75rem; margin: 0.4rem 0; color: var(--text-muted); font-style: italic }
  .markdown :global(table) { border-collapse: collapse; width: 100%; margin: 0.4rem 0; font-size: 0.75rem }
  .markdown :global(th) { background: var(--bg-primary); padding: 0.35rem 0.5rem; border: 1px solid var(--border); text-align: left; font-weight: 600; color: var(--text-primary) }
  .markdown :global(td) { padding: 0.3rem 0.5rem; border: 1px solid var(--border) }
  .markdown :global(a) { color: var(--accent-cyan); text-decoration: none }
  .markdown :global(a:hover) { text-decoration: underline }
  .markdown :global(hr) { border: none; border-top: 1px solid var(--border); margin: 0.6rem 0 }
  .markdown :global(strong) { color: var(--text-primary); font-weight: 600 }
  .markdown :global(em) { color: var(--text-muted) }

  .muted { color: var(--text-muted); font-style: italic; font-size: 0.8rem; padding: 2rem; text-align: center }
  .error { color: var(--accent-red, #ef4444); font-size: 0.8rem; padding: 2rem; text-align: center }
</style>
