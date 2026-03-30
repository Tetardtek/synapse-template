<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { renderMarkdown } from "../lib/markdown";

  interface Props { brainPath: string; onBack: () => void }
  let { brainPath, onBack }: Props = $props();

  interface WikiPage {
    slug: string;
    name: string;
    topic: string;
    relates_to: string[];
    preview: string;
  }

  let pages: WikiPage[] = $state([]);
  let topicFilter = $state("all");
  let relatesFilter = $state("all");
  let searchQuery = $state("");
  let expandedPage: string | null = $state(null);
  let pageContent = $state("");
  let renderedHtml = $state("");
  let loadingContent = $state(false);

  async function load() {
    try { pages = await invoke("get_wiki", { brainPath }) } catch {}
  }
  load();

  let allTopics = $derived(
    [...new Set(pages.map(p => p.topic).filter(Boolean))].sort()
  );

  let allRelates = $derived(
    [...new Set(pages.flatMap(p => p.relates_to).filter(Boolean))].sort()
  );

  let filtered = $derived.by(() => {
    let result = [...pages];
    if (topicFilter !== "all") result = result.filter(p => p.topic === topicFilter);
    if (relatesFilter !== "all") result = result.filter(p => p.relates_to.includes(relatesFilter));
    if (searchQuery.trim()) {
      const q = searchQuery.toLowerCase();
      result = result.filter(p =>
        p.name.toLowerCase().includes(q) ||
        p.preview.toLowerCase().includes(q) ||
        p.relates_to.some(r => r.toLowerCase().includes(q))
      );
    }
    return result;
  });

  let stats = $derived({
    total: pages.length,
    architecture: pages.filter(p => p.topic === "architecture").length,
    guide: pages.filter(p => p.topic === "guide").length,
    reference: pages.filter(p => p.topic === "reference").length,
    protocol: pages.filter(p => p.topic === "protocol").length,
  });

  async function toggleExpand(slug: string) {
    if (expandedPage === slug) {
      expandedPage = null;
      pageContent = "";
      renderedHtml = "";
      return;
    }
    expandedPage = slug;
    loadingContent = true;
    try {
      pageContent = await invoke("read_wiki_page", { brainPath, slug });
      renderedHtml = await renderMarkdown(pageContent);
    } catch {
      pageContent = "Content not available";
      renderedHtml = "<p>Content not available</p>";
    }
    loadingContent = false;
  }

  function topicIcon(topic: string): string {
    switch (topic) {
      case "architecture": return "🏗️";
      case "guide": return "📖";
      case "reference": return "📋";
      case "protocol": return "🔄";
      case "context": return "🎯";
      default: return "📄";
    }
  }

  function topicColor(topic: string): string {
    switch (topic) {
      case "architecture": return "var(--accent-cyan)";
      case "guide": return "var(--accent-green)";
      case "reference": return "var(--accent-violet)";
      case "protocol": return "var(--accent-yellow)";
      default: return "var(--text-muted)";
    }
  }
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>← Dashboard</button>
    <h2>📚 Wiki</h2>
    <span class="total">{filtered.length}/{pages.length}</span>
  </div>

  <!-- Stats -->
  <div class="stats-bar">
    <div class="stat">
      <span class="stat-value">{stats.total}</span>
      <span class="stat-label">pages</span>
    </div>
    {#each allTopics as t}
      <button class="stat clickable" onclick={() => { topicFilter = topicFilter === t ? "all" : t }}>
        <span class="stat-value" style="color: {topicFilter === t ? topicColor(t) : 'inherit'}">{pages.filter(p => p.topic === t).length}</span>
        <span class="stat-label">{topicIcon(t)} {t}</span>
      </button>
    {/each}
  </div>

  <!-- Filters -->
  <div class="toolbar">
    <div class="filter-group">
      <span class="toolbar-label">Topic</span>
      <button class="chip" class:active={topicFilter === "all"} onclick={() => (topicFilter = "all")}>All</button>
      {#each allTopics as t}
        <button class="chip" class:active={topicFilter === t} onclick={() => (topicFilter = topicFilter === t ? "all" : t)}>
          {topicIcon(t)} {t}
        </button>
      {/each}
    </div>

    {#if allRelates.length > 0}
      <div class="filter-group">
        <span class="toolbar-label">Related to</span>
        <select class="relates-select" bind:value={relatesFilter}>
          <option value="all">All</option>
          {#each allRelates as r}
            <option value={r}>{r}</option>
          {/each}
        </select>
      </div>
    {/if}

    <div class="filter-group search-group">
      <input class="search-input" type="text" placeholder="Search wiki..." bind:value={searchQuery} />
    </div>
  </div>

  <!-- List -->
  <div class="list">
    {#each filtered as page}
      <div class="wiki-block" class:expanded={expandedPage === page.slug}>
        <button class="wiki-row" onclick={() => toggleExpand(page.slug)}>
          <span class="expand-icon">{expandedPage === page.slug ? "▾" : "▸"}</span>
          <span class="topic-badge" style="color: {topicColor(page.topic)}; border-color: {topicColor(page.topic)}">{topicIcon(page.topic)} {page.topic}</span>
          <span class="wiki-name">{page.name}</span>
          <span class="spacer"></span>
          {#each page.relates_to.slice(0, 3) as tag}
            <span class="relates-chip">{tag}</span>
          {/each}
          {#if page.relates_to.length > 3}
            <span class="relates-chip more">+{page.relates_to.length - 3}</span>
          {/if}
        </button>

        {#if page.preview && expandedPage !== page.slug}
          <div class="wiki-preview">{page.preview}</div>
        {/if}

        {#if expandedPage === page.slug}
          <div class="wiki-detail">
            {#if loadingContent}
              <p class="muted">Loading...</p>
            {:else}
              <div class="wiki-content markdown">{@html renderedHtml}</div>
            {/if}
          </div>
        {/if}
      </div>
    {/each}
    {#if filtered.length === 0}
      <p class="empty">No wiki pages match this filter</p>
    {/if}
  </div>
</div>

<style>
  .view { padding: 1rem 1.25rem; overflow-y: auto; height: 100% }
  .view-header { display: flex; align-items: center; gap: 1rem; margin-bottom: 0.75rem }
  .back { padding: 0.3rem 0.7rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.8rem; transition: all 0.2s }
  .back:hover { border-color: var(--accent-violet); color: var(--accent-violet) }
  h2 { font-size: 1rem; font-family: var(--font-mono); flex: 1 }
  .total { font-size: 0.75rem; color: var(--text-muted); font-family: var(--font-mono) }

  .stats-bar {
    display: flex; align-items: center; gap: 1rem;
    padding: 0.6rem 1rem; background: var(--bg-secondary);
    border: 1px solid var(--border); border-radius: var(--radius);
    margin-bottom: 0.75rem;
  }
  .stat { display: flex; flex-direction: column; align-items: center }
  .stat.clickable { cursor: pointer; padding: 0.2rem 0.4rem; border-radius: var(--radius); transition: background 0.2s }
  .stat.clickable:hover { background: var(--bg-tertiary) }
  .stat-value { font-family: var(--font-mono); font-size: 1rem; font-weight: 700 }
  .stat-label { font-size: 0.55rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; white-space: nowrap }

  .toolbar { display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center; margin-bottom: 0.75rem; padding: 0.5rem 0.75rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius) }
  .filter-group { display: flex; align-items: center; gap: 0.35rem }
  .search-group { margin-left: auto }
  .toolbar-label { font-size: 0.65rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; margin-right: 0.25rem }
  .chip { padding: 0.25rem 0.6rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 12px; color: var(--text-muted); cursor: pointer; font-size: 0.7rem; transition: all 0.2s; white-space: nowrap }
  .chip:hover { border-color: var(--accent-violet); color: var(--text-primary) }
  .chip.active { border-color: var(--accent-violet); color: var(--accent-violet); background: rgba(201, 160, 255, 0.1) }

  .relates-select { padding: 0.2rem 0.5rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 8px; color: var(--text-primary); font-size: 0.7rem; cursor: pointer; outline: none }
  .relates-select:focus { border-color: var(--accent-violet) }

  .search-input { padding: 0.25rem 0.6rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 8px; color: var(--text-primary); font-size: 0.75rem; outline: none; width: 160px }
  .search-input:focus { border-color: var(--accent-violet) }

  .list { display: flex; flex-direction: column; gap: 0.2rem }
  .wiki-block { border-radius: var(--radius); overflow: hidden }
  .wiki-block.expanded { border: 1px solid var(--accent-violet) }

  .wiki-row {
    display: flex; align-items: center; gap: 0.5rem; width: 100%;
    padding: 0.5rem 0.75rem; background: var(--bg-secondary);
    border: 1px solid var(--border); border-radius: var(--radius);
    font-size: 0.8rem; cursor: pointer; color: var(--text-primary); text-align: left;
    transition: background 0.2s;
  }
  .wiki-block.expanded .wiki-row { border-radius: var(--radius) var(--radius) 0 0; border-color: var(--accent-violet); border-bottom: none }
  .wiki-row:hover { background: var(--bg-tertiary) }

  .expand-icon { font-size: 0.7rem; color: var(--text-muted); flex-shrink: 0; width: 0.8rem }
  .topic-badge { font-size: 0.6rem; padding: 0.1rem 0.4rem; border: 1px solid; border-radius: 4px; flex-shrink: 0; white-space: nowrap }
  .wiki-name { font-family: var(--font-mono); font-weight: 600 }
  .spacer { flex: 1 }
  .relates-chip { font-size: 0.55rem; padding: 0.05rem 0.3rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 3px; color: var(--text-muted); flex-shrink: 0 }
  .relates-chip.more { font-style: italic }

  .wiki-preview { padding: 0.15rem 0.75rem 0.4rem 2.3rem; font-size: 0.7rem; color: var(--text-muted); background: var(--bg-secondary); border: 1px solid var(--border); border-top: none; border-radius: 0 0 var(--radius) var(--radius) }

  .wiki-detail {
    padding: 0.75rem 1rem; background: var(--bg-tertiary);
    border: 1px solid var(--accent-violet); border-top: none;
    border-radius: 0 0 var(--radius) var(--radius);
    max-height: 500px; overflow-y: auto;
  }
  .wiki-content { font-size: 0.8rem; color: var(--text-secondary); line-height: 1.7; margin: 0 }

  /* Markdown rendered styles */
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

  .muted { color: var(--text-muted); font-style: italic; font-size: 0.8rem }
  .empty { text-align: center; color: var(--text-muted); padding: 2rem; font-style: italic }
</style>
