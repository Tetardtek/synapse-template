<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  interface Props {
    brainPath: string;
  }

  let { brainPath }: Props = $props();

  interface SearchResult {
    file: string;
    matches: string[];
  }

  let query = $state("");
  let results: SearchResult[] = $state([]);
  let searching = $state(false);
  let showResults = $state(false);
  let debounceTimer: ReturnType<typeof setTimeout>;

  function onInput() {
    clearTimeout(debounceTimer);
    if (query.trim().length < 2) {
      results = [];
      showResults = false;
      return;
    }
    debounceTimer = setTimeout(doSearch, 300);
  }

  async function doSearch() {
    if (query.trim().length < 2) return;
    searching = true;
    showResults = true;
    try {
      results = await invoke("brain_search", {
        brainPath,
        query: query.trim(),
      });
    } catch {
      results = [];
    }
    searching = false;
  }

  function handleKeydown(e: KeyboardEvent) {
    if (e.key === "Escape") {
      showResults = false;
      query = "";
    }
    if (e.key === "Enter") {
      doSearch();
    }
  }

  function close() {
    showResults = false;
  }
</script>

<div class="search-container">
  <div class="search-input-wrapper">
    <span class="search-icon">🔍</span>
    <input
      type="text"
      bind:value={query}
      oninput={onInput}
      onkeydown={handleKeydown}
      onfocus={() => { if (results.length > 0) showResults = true }}
      placeholder="Search brain..."
      class="search-input"
    />
    {#if searching}
      <span class="spinner">⏳</span>
    {/if}
  </div>

  {#if showResults}
    <!-- svelte-ignore a11y_no_static_element_interactions -->
    <div class="results-overlay" onclick={close}></div>
    <div class="results">
      {#if results.length === 0 && !searching}
        <p class="no-results">No results for "{query}"</p>
      {/if}
      {#each results as result}
        <div class="result-item">
          <span class="result-file">{result.file}</span>
          {#each result.matches as match}
            <p class="result-match">{match}</p>
          {/each}
        </div>
      {/each}
    </div>
  {/if}
</div>

<style>
  .search-container {
    position: relative;
    flex: 1;
    max-width: 320px;
  }

  .search-input-wrapper {
    display: flex;
    align-items: center;
    background: var(--bg-primary);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    padding: 0 0.5rem;
  }

  .search-icon {
    font-size: 0.8rem;
    flex-shrink: 0;
  }

  .search-input {
    flex: 1;
    padding: 0.35rem 0.5rem;
    background: transparent;
    border: none;
    color: var(--text-primary);
    font-size: 0.8rem;
    outline: none;
  }

  .search-input::placeholder {
    color: var(--text-muted);
  }

  .spinner {
    font-size: 0.75rem;
    animation: spin 1s infinite;
  }

  @keyframes spin {
    100% { transform: rotate(360deg); }
  }

  .results-overlay {
    position: fixed;
    inset: 0;
    z-index: 99;
  }

  .results {
    position: absolute;
    top: calc(100% + 4px);
    left: 0;
    right: 0;
    background: var(--bg-secondary);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    max-height: 400px;
    overflow-y: auto;
    z-index: 100;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.4);
  }

  .result-item {
    padding: 0.6rem 0.75rem;
    border-bottom: 1px solid var(--border);
  }

  .result-item:last-child {
    border-bottom: none;
  }

  .result-file {
    font-family: var(--font-mono);
    font-size: 0.75rem;
    color: var(--accent-cyan);
    display: block;
    margin-bottom: 0.25rem;
  }

  .result-match {
    font-size: 0.8rem;
    color: var(--text-secondary);
    line-height: 1.4;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .no-results {
    padding: 0.75rem;
    color: var(--text-muted);
    font-size: 0.85rem;
    text-align: center;
  }
</style>
