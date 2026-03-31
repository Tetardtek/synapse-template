<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { renderMarkdown } from "../lib/markdown";

  interface Props { brainPath: string; onBack: () => void }
  let { brainPath, onBack }: Props = $props();

  interface DocPage { slug: string; title: string; preview: string }

  let pages: DocPage[] = $state([]);
  let searchQuery = $state("");
  let expandedPage: string | null = $state(null);
  let renderedHtml = $state("");
  let loadingContent = $state(false);

  async function load() {
    try { pages = await invoke("get_docs", { brainPath }) } catch {}
  }
  load();

  let filtered = $derived.by(() => {
    if (!searchQuery.trim()) return pages;
    const q = searchQuery.toLowerCase();
    return pages.filter(p =>
      p.title.toLowerCase().includes(q) ||
      p.preview.toLowerCase().includes(q) ||
      p.slug.toLowerCase().includes(q)
    );
  });

  async function toggleExpand(slug: string) {
    if (expandedPage === slug) {
      expandedPage = null;
      renderedHtml = "";
      return;
    }
    expandedPage = slug;
    loadingContent = true;
    try {
      const content: string = await invoke("read_doc_page", { brainPath, slug });
      renderedHtml = await renderMarkdown(content);
    } catch {
      renderedHtml = "<p>Content not available</p>";
    }
    loadingContent = false;
  }
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>&larr; Dashboard</button>
    <h2>📖 Documentation</h2>
    <span class="total">{filtered.length} guides</span>
  </div>

  <div class="toolbar">
    <input class="search-input" type="text" placeholder="Search docs..." bind:value={searchQuery} />
  </div>

  <div class="list">
    {#each filtered as page}
      <div class="doc-block" class:expanded={expandedPage === page.slug}>
        <button class="doc-row" onclick={() => toggleExpand(page.slug)}>
          <span class="expand-icon">{expandedPage === page.slug ? "▾" : "▸"}</span>
          <div class="doc-info">
            <span class="doc-title">{page.title}</span>
            {#if page.preview && expandedPage !== page.slug}
              <span class="doc-preview">{page.preview}</span>
            {/if}
          </div>
        </button>

        {#if expandedPage === page.slug}
          <div class="doc-detail">
            {#if loadingContent}
              <p class="muted">Loading...</p>
            {:else}
              <div class="doc-content markdown">{@html renderedHtml}</div>
            {/if}
          </div>
        {/if}
      </div>
    {/each}
    {#if filtered.length === 0}
      <p class="empty">No docs found</p>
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

  .toolbar { margin-bottom: 0.75rem }
  .search-input { width: 100%; padding: 0.4rem 0.75rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-primary); font-size: 0.8rem; outline: none }
  .search-input:focus { border-color: var(--accent-violet) }

  .list { display: flex; flex-direction: column; gap: 0.3rem }
  .doc-block { border-radius: var(--radius); overflow: hidden }
  .doc-block.expanded { border: 1px solid var(--accent-violet) }

  .doc-row {
    display: flex; align-items: flex-start; gap: 0.5rem; width: 100%;
    padding: 0.6rem 0.75rem; background: var(--bg-secondary);
    border: 1px solid var(--border); border-radius: var(--radius);
    cursor: pointer; color: var(--text-primary); text-align: left;
    transition: background 0.2s;
  }
  .doc-block.expanded .doc-row { border-radius: var(--radius) var(--radius) 0 0; border-color: var(--accent-violet); border-bottom: none }
  .doc-row:hover { background: var(--bg-tertiary) }

  .expand-icon { font-size: 0.7rem; color: var(--text-muted); flex-shrink: 0; width: 0.8rem; margin-top: 0.15rem }
  .doc-info { display: flex; flex-direction: column; gap: 0.15rem; flex: 1; min-width: 0 }
  .doc-title { font-family: var(--font-mono); font-weight: 600; font-size: 0.85rem }
  .doc-preview { font-size: 0.7rem; color: var(--text-muted); overflow: hidden; text-overflow: ellipsis; white-space: nowrap }

  .doc-detail {
    padding: 0.75rem 1rem; background: var(--bg-tertiary);
    border: 1px solid var(--accent-violet); border-top: none;
    border-radius: 0 0 var(--radius) var(--radius);
    max-height: 600px; overflow-y: auto;
  }
  .doc-content { font-size: 0.8rem; color: var(--text-secondary); line-height: 1.7 }

  /* Markdown styles — same as WikiView */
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
  .markdown :global(th) { background: var(--bg-primary); padding: 0.35rem 0.5rem; border: 1px solid var(--border); text-align: left; font-weight: 600 }
  .markdown :global(td) { padding: 0.3rem 0.5rem; border: 1px solid var(--border) }
  .markdown :global(a) { color: var(--accent-cyan); text-decoration: none }
  .markdown :global(a:hover) { text-decoration: underline }
  .markdown :global(strong) { color: var(--text-primary); font-weight: 600 }

  .muted { color: var(--text-muted); font-style: italic; font-size: 0.8rem }
  .empty { text-align: center; color: var(--text-muted); padding: 2rem; font-style: italic }
</style>
