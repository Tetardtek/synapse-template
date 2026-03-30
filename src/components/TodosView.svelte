<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  type ViewState = string | { project: string } | { intention: string } | { adr: string };

  interface Props { brainPath: string; onBack: () => void; navigate?: (target: ViewState) => void }
  let { brainPath, onBack, navigate }: Props = $props();

  interface TodoItem { text: string; done: boolean; section: string }
  interface TodoFile { name: string; title: string; project_slug: string; items: TodoItem[]; open_count: number; done_count: number }

  let files: TodoFile[] = $state([]);
  let loading = $state(true);
  let expandedFile: string | null = $state(null);

  // Filters — multi-select status chips
  let activeStatuses: Set<string> = $state(new Set(["open", "done"]));
  let fileFilter = $state("all");

  // Inline edit state
  let editingItem: string | null = $state(null);
  let editText = $state("");
  let editStatus = $state("open");
  let savingEdit = $state(false);

  // Add todo state (global bar)
  let addText = $state("");
  let addTarget = $state("brain");
  let addSection = $state("");
  let addingTodo = $state(false);

  // Add todo in section
  let sectionAddKey: string | null = $state(null); // "filename::section"
  let sectionAddText = $state("");

  function toggleStatus(id: string) {
    const next = new Set(activeStatuses);
    if (next.has(id)) { next.delete(id); } else { next.add(id); }
    activeStatuses = next;
  }

  async function load() {
    try { files = await invoke("get_todos_detail", { brainPath }); } catch {}
    loading = false;
  }
  load();

  async function toggleItem(text: string) {
    try {
      await invoke("toggle_todo", { brainPath, text });
      await load();
    } catch (e) {
      console.error("Toggle failed:", e);
    }
  }

  // Inline edit
  function startEdit(item: TodoItem) {
    editingItem = item.text;
    editText = item.text;
    editStatus = item.done ? "done" : "open";
  }

  function cancelEdit() {
    editingItem = null;
  }

  async function saveEdit(oldText: string) {
    if (!editText.trim()) return;
    savingEdit = true;
    try {
      // Update text if changed
      if (editText.trim() !== oldText) {
        await invoke("edit_todo", { brainPath, oldText, newText: editText.trim() });
      }
      // Toggle status if changed
      const wasOpen = editingItem !== null && !files.some(f => f.items.find(i => i.text === oldText && i.done));
      const wantsDone = editStatus === "done";
      if (wasOpen && wantsDone) {
        await invoke("toggle_todo", { brainPath, text: editText.trim() });
      } else if (!wasOpen && !wantsDone) {
        await invoke("toggle_todo", { brainPath, text: editText.trim() });
      }
      editingItem = null;
      await load();
    } catch (e) {
      console.error("Edit failed:", e);
    }
    savingEdit = false;
  }

  // Add todo (global bar)
  async function addTodo() {
    if (!addText.trim()) return;
    addingTodo = true;
    try {
      const target = addTarget || null;
      await invoke("add_todo", {
        brainPath,
        text: addText.trim(),
        targetFile: target,
        section: addSection.trim() || null,
      });
      // Auto-expand the file where the todo was added
      expandedFile = addTarget;
      addText = "";
      await load();
    } catch (e) {
      console.error("Add failed:", e);
    }
    addingTodo = false;
  }

  async function addTodoInSection(fileName: string, sectionTitle: string) {
    if (!sectionAddText.trim()) return;
    try {
      await invoke("add_todo", {
        brainPath,
        text: sectionAddText.trim(),
        targetFile: fileName,
        section: sectionTitle,
      });
      sectionAddText = "";
      sectionAddKey = null;
      await load();
    } catch (e) {
      console.error("Add in section failed:", e);
    }
  }

  // Stats
  let totalOpen = $derived(files.reduce((s, f) => s + f.open_count, 0));
  let totalDone = $derived(files.reduce((s, f) => s + f.done_count, 0));
  let totalItems = $derived(totalOpen + totalDone);

  // File list for dropdown
  let fileNames = $derived(files.map(f => f.name).sort());

  // Filtered files
  let filtered = $derived.by(() => {
    let result = fileFilter === "all" ? files : files.filter(f => f.name === fileFilter);
    return result;
  });

  // Filter items within each file based on status chips
  function filterItems(items: TodoItem[]): TodoItem[] {
    return items.filter(i => {
      if (i.done) return activeStatuses.has("done");
      return activeStatuses.has("open");
    });
  }

  // Group items by section
  function groupBySection(items: TodoItem[]): { section: string; items: TodoItem[] }[] {
    const groups: { section: string; items: TodoItem[] }[] = [];
    let current: { section: string; items: TodoItem[] } | null = null;
    for (const item of items) {
      const sec = item.section || "";
      if (!current || current.section !== sec) {
        current = { section: sec, items: [] };
        groups.push(current);
      }
      current.items.push(item);
    }
    return groups;
  }

  // Parse section metadata from section title
  function parseSectionMeta(title: string): { cleanTitle: string; status: string } {
    let status = "";
    let cleanTitle = title;
    const markers = ["⬜", "🔄", "⏸", "✅", "🤖", "⚠️"];
    for (const m of markers) {
      if (title.startsWith(m)) {
        status = m;
        cleanTitle = title.slice(m.length).trim();
        break;
      }
    }
    return { cleanTitle, status };
  }

  // Count filtered totals
  let filteredOpen = $derived(filtered.reduce((s, f) => s + filterItems(f.items).filter(i => !i.done).length, 0));
  let filteredDone = $derived(filtered.reduce((s, f) => s + filterItems(f.items).filter(i => i.done).length, 0));
  let filteredTotal = $derived(filteredOpen + filteredDone);
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>← Back</button>
    <h2>✅ Todos</h2>
    <span class="total">{filteredTotal}/{totalItems}</span>
  </div>

  <!-- Stats bar -->
  <div class="stats-bar">
    <div class="stat">
      <span class="stat-value">{totalOpen}</span>
      <span class="stat-label">open</span>
    </div>
    <div class="stat">
      <span class="stat-value">{totalDone}</span>
      <span class="stat-label">done</span>
    </div>
    <div class="stat">
      <span class="stat-value">{files.length}</span>
      <span class="stat-label">files</span>
    </div>
    <div class="progress-mini">
      <div class="progress-fill" style="width: {totalItems > 0 ? (totalDone / totalItems) * 100 : 0}%"></div>
    </div>
  </div>

  <!-- Filters -->
  <div class="toolbar">
    <div class="filter-group">
      <span class="toolbar-label">Status</span>
      {#each [
        { id: "open", label: "⬜ Open" },
        { id: "done", label: "✅ Done" },
      ] as f}
        <button class="chip" class:active={activeStatuses.has(f.id)} onclick={() => toggleStatus(f.id)}>
          {f.label}
        </button>
      {/each}
    </div>

    <div class="filter-group">
      <span class="toolbar-label">File</span>
      <select class="file-select" bind:value={fileFilter}>
        <option value="all">All files</option>
        {#each fileNames as name}
          <option value={name}>{name}</option>
        {/each}
      </select>
    </div>
  </div>

  <!-- Add todo -->
  <div class="add-bar">
    <input
      class="add-input"
      bind:value={addText}
      placeholder="New todo..."
      onkeydown={(e) => { if (e.key === "Enter") addTodo(); }}
    />
    <input
      class="add-section"
      bind:value={addSection}
      placeholder="Section (optional)"
      onkeydown={(e) => { if (e.key === "Enter") addTodo(); }}
    />
    <select class="add-target" bind:value={addTarget}>
      {#each fileNames as name}
        <option value={name}>{name}</option>
      {/each}
    </select>
    <button class="add-btn" onclick={addTodo} disabled={addingTodo || !addText.trim()}>
      {addingTodo ? "..." : "+ Add"}
    </button>
  </div>

  {#if loading}
    <p class="muted">Loading...</p>
  {:else}
    <div class="files-list">
      {#each filtered as file}
        {@const visibleItems = filterItems(file.items)}
        {#if visibleItems.length > 0 || activeStatuses.size === 0}
          <div class="file-block" class:expanded={expandedFile === file.name}>
            <button class="file-header" onclick={() => expandedFile = expandedFile === file.name ? null : file.name}>
              <span class="expand-icon">{expandedFile === file.name ? "▾" : "▸"}</span>
              <span class="file-name">{file.title || file.name}</span>
              {#if file.project_slug}
                <button class="project-link" onclick={(e) => { e.stopPropagation(); navigate?.({ project: file.project_slug }) }}>
                  📦 {file.project_slug}
                </button>
              {/if}
              <span class="spacer"></span>
              <span class="file-counts">
                <span class="count-open">{file.open_count}⬜</span>
                {#if file.done_count > 0}
                  <span class="count-done">{file.done_count}✅</span>
                {/if}
              </span>
            </button>

            {#if expandedFile === file.name}
              <div class="file-items">
                {#each groupBySection(visibleItems) as group}
                  {#if group.section}
                    {@const meta = parseSectionMeta(group.section)}
                    <div class="section-header">
                      {#if meta.status}
                        <span class="section-status">{meta.status}</span>
                      {/if}
                      <span class="section-title">{meta.cleanTitle}</span>
                    </div>
                  {/if}
                  {#each group.items as item}
                    <div class="todo-row" class:done={item.done}>
                      {#if editingItem === item.text}
                        <!-- Edit mode -->
                        <select class="edit-status" bind:value={editStatus}>
                          <option value="open">⬜</option>
                          <option value="done">✅</option>
                        </select>
                        <input
                          class="edit-input"
                          bind:value={editText}
                          onkeydown={(e) => { if (e.key === "Enter") saveEdit(item.text); if (e.key === "Escape") cancelEdit(); }}
                        />
                        <button class="edit-save" onclick={() => saveEdit(item.text)} disabled={savingEdit}>{savingEdit ? "..." : "✓"}</button>
                        <button class="edit-cancel" onclick={cancelEdit}>✕</button>
                      {:else}
                        <!-- Read mode -->
                        <button class="todo-toggle" onclick={() => toggleItem(item.text)} title={item.done ? "Reopen" : "Mark done"}>
                          {item.done ? "✅" : "☐"}
                        </button>
                        <span class="todo-text">{item.text}</span>
                        <button class="todo-edit" onclick={(e) => { e.stopPropagation(); startEdit(item); }} title="Edit">✏️</button>
                        <span class="spacer-row"></span>
                      {/if}
                    </div>
                  {/each}
                  <!-- Add in section -->
                  {#if group.section}
                    {@const secKey = `${file.name}::${group.section}`}
                    {#if sectionAddKey === secKey}
                      <div class="section-add-row">
                        <input
                          class="section-add-input"
                          bind:value={sectionAddText}
                          placeholder="New todo in this section..."
                          onkeydown={(e) => { if (e.key === "Enter") addTodoInSection(file.name, group.section); if (e.key === "Escape") { sectionAddKey = null; } }}
                        />
                        <button class="section-add-confirm" onclick={() => addTodoInSection(file.name, group.section)}>✓</button>
                        <button class="section-add-cancel" onclick={() => { sectionAddKey = null; }}>✕</button>
                      </div>
                    {:else}
                      <button class="section-add-btn" onclick={() => { sectionAddKey = secKey; sectionAddText = ""; }}>+ Add here</button>
                    {/if}
                  {/if}
                {/each}
                {#if visibleItems.length === 0}
                  <p class="empty-file">No items match filter</p>
                {/if}
              </div>
            {/if}
          </div>
        {/if}
      {/each}
      {#if filtered.length === 0}
        <p class="muted">No todos found</p>
      {/if}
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

  /* Stats bar */
  .stats-bar {
    display: flex; align-items: center; gap: 1.25rem;
    padding: 0.6rem 1rem; background: var(--bg-secondary);
    border: 1px solid var(--border); border-radius: var(--radius);
    margin-bottom: 0.75rem;
  }
  .stat { display: flex; flex-direction: column; align-items: center }
  .stat-value { font-family: var(--font-mono); font-size: 1.1rem; font-weight: 700 }
  .stat-label { font-size: 0.6rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em }
  .progress-mini { flex: 1; height: 6px; background: var(--bg-primary); border-radius: 3px; position: relative; overflow: hidden; min-width: 100px }
  .progress-fill { height: 100%; background: var(--accent-green); position: absolute; left: 0; border-radius: 3px }

  /* Toolbar / Filters */
  .toolbar {
    display: flex; flex-wrap: wrap; gap: 0.75rem; align-items: center;
    margin-bottom: 0.75rem; padding: 0.5rem 0.75rem;
    background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius);
  }
  .filter-group { display: flex; align-items: center; gap: 0.35rem }
  .toolbar-label { font-size: 0.65rem; color: var(--text-muted); text-transform: uppercase; letter-spacing: 0.05em; margin-right: 0.25rem }
  .chip { padding: 0.25rem 0.6rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 12px; color: var(--text-muted); cursor: pointer; font-size: 0.7rem; transition: all 0.2s; white-space: nowrap }
  .chip:hover { border-color: var(--accent-violet); color: var(--text-primary) }
  .chip.active { border-color: var(--accent-violet); color: var(--accent-violet); background: rgba(201, 160, 255, 0.1) }
  .file-select { padding: 0.2rem 0.5rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: 8px; color: var(--text-primary); font-size: 0.7rem; cursor: pointer; outline: none }
  .file-select:focus { border-color: var(--accent-violet) }

  /* Add bar */
  .add-bar {
    display: flex; gap: 0.4rem; margin-bottom: 0.75rem; padding: 0.4rem 0.75rem;
    background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius);
  }
  .add-input { flex: 1; padding: 0.3rem 0.5rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-primary); font-size: 0.75rem }
  .add-input:focus { border-color: var(--accent-violet); outline: none }
  .add-section { width: 120px; padding: 0.3rem 0.5rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); font-size: 0.65rem; font-family: var(--font-mono) }
  .add-section:focus { border-color: var(--accent-violet); outline: none; color: var(--text-primary) }
  .add-target { padding: 0.2rem 0.4rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); font-size: 0.65rem; cursor: pointer; outline: none }
  .add-btn { padding: 0.3rem 0.6rem; background: var(--accent-violet); border: none; border-radius: var(--radius); color: var(--bg-primary); cursor: pointer; font-size: 0.7rem; font-weight: 600; transition: opacity 0.2s }
  .add-btn:hover { opacity: 0.85 }
  .add-btn:disabled { opacity: 0.4; cursor: not-allowed }

  /* File list */
  .files-list { display: flex; flex-direction: column; gap: 0.3rem }
  .file-block { border-radius: var(--radius); overflow: hidden }
  .file-block.expanded { border: 1px solid var(--accent-violet) }
  .file-header { display: flex; align-items: center; gap: 0.5rem; width: 100%; padding: 0.5rem 0.75rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); cursor: pointer; color: var(--text-primary); text-align: left; font-size: 0.8rem; transition: background 0.2s }
  .file-block.expanded .file-header { border-radius: var(--radius) var(--radius) 0 0; border-color: var(--accent-violet); border-bottom: none }
  .file-header:hover { background: var(--bg-tertiary) }
  .expand-icon { font-size: 0.7rem; color: var(--text-muted); width: 0.8rem }
  .file-name { font-family: var(--font-mono); font-weight: 600 }
  .spacer { flex: 1 }
  .project-link { font-size: 0.6rem; padding: 0.1rem 0.35rem; background: rgba(137, 220, 235, 0.1); border: 1px solid rgba(137, 220, 235, 0.25); border-radius: 4px; color: var(--accent-cyan); cursor: pointer; transition: all 0.2s; font-family: var(--font-mono); flex-shrink: 0 }
  .project-link:hover { background: rgba(137, 220, 235, 0.25); border-color: var(--accent-cyan) }
  .file-counts { display: flex; gap: 0.5rem; font-size: 0.65rem; color: var(--text-muted); flex-shrink: 0 }
  .count-open { color: var(--accent-yellow) }
  .count-done { color: var(--accent-green) }

  /* Section headers */
  .section-header { display: flex; align-items: center; gap: 0.4rem; padding: 0.4rem 0; margin-top: 0.3rem; border-bottom: 1px solid var(--border) }
  .section-status { font-size: 0.75rem }
  .section-title { font-size: 0.7rem; font-family: var(--font-mono); color: var(--accent-violet); font-weight: 600 }

  /* File items */
  .file-items { padding: 0.5rem 0.75rem; background: var(--bg-tertiary); border: 1px solid var(--accent-violet); border-top: none; border-radius: 0 0 var(--radius) var(--radius) }
  .todo-row { display: flex; align-items: center; gap: 0.4rem; padding: 0.2rem 0; font-size: 0.8rem }
  .todo-row.done { opacity: 0.5 }
  .todo-row.done .todo-text { text-decoration: line-through }
  .todo-toggle { flex-shrink: 0; width: 1.2rem; text-align: center; background: none; border: none; cursor: pointer; font-size: 0.85rem; padding: 0; color: var(--text-muted); transition: color 0.2s }
  .todo-toggle:hover { color: var(--accent-green) }
  .todo-text { color: var(--text-primary); line-height: 1.4 }
  .todo-edit { background: none; border: none; cursor: pointer; font-size: 0.65rem; padding: 0.1rem; opacity: 0; transition: opacity 0.2s; flex-shrink: 0 }
  .todo-row:hover .todo-edit { opacity: 0.5 }
  .todo-edit:hover { opacity: 1 !important }
  .spacer-row { flex: 1 }

  /* Inline edit */
  .edit-status { padding: 0.15rem 0.2rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-primary); font-size: 0.75rem; cursor: pointer; outline: none }
  .edit-input { flex: 1; padding: 0.25rem 0.5rem; background: var(--bg-primary); border: 1px solid var(--accent-violet); border-radius: var(--radius); color: var(--text-primary); font-size: 0.8rem; outline: none }
  .edit-save { background: none; border: none; cursor: pointer; color: var(--accent-green); font-size: 0.8rem; padding: 0.1rem }
  .edit-save:disabled { opacity: 0.4 }
  .edit-cancel { background: none; border: none; cursor: pointer; color: var(--text-muted); font-size: 0.7rem; padding: 0.1rem }
  .edit-cancel:hover { color: var(--text-primary) }

  /* Section add */
  .section-add-btn { margin-top: 0.2rem; padding: 0.15rem 0.4rem; background: none; border: 1px dashed var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.65rem; transition: all 0.2s }
  .section-add-btn:hover { border-color: var(--accent-violet); color: var(--accent-violet) }
  .section-add-row { display: flex; align-items: center; gap: 0.3rem; margin-top: 0.2rem }
  .section-add-input { flex: 1; padding: 0.25rem 0.5rem; background: var(--bg-primary); border: 1px solid var(--accent-violet); border-radius: var(--radius); color: var(--text-primary); font-size: 0.75rem; outline: none }
  .section-add-confirm { background: none; border: none; cursor: pointer; color: var(--accent-green); font-size: 0.8rem; padding: 0.1rem }
  .section-add-cancel { background: none; border: none; cursor: pointer; color: var(--text-muted); font-size: 0.7rem; padding: 0.1rem }
  .section-add-cancel:hover { color: var(--text-primary) }

  .empty-file { font-size: 0.75rem; color: var(--text-muted); font-style: italic; padding: 0.3rem 0 }
  .muted { color: var(--text-muted); font-style: italic; font-size: 0.8rem; padding: 2rem; text-align: center }
</style>
