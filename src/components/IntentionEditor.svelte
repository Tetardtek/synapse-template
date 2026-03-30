<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  interface IntentionDetail {
    name: string; status: string; project: string; scope: string;
    domain: string; priority: string;
    created: string; updated: string; vision: string;
    depends_on: string[]; blocks: string[]; adrs: string[];
    agents: string[]; tags: string[];
    steps: { text: string; done: boolean }[];
  }

  interface Props {
    brainPath: string;
    detail: IntentionDetail;
    compact?: boolean;
    availableProjects?: string[];
    availableIntentions?: string[];
    onSaved?: (updated: IntentionDetail) => void;
  }

  let { brainPath, detail, compact = false, availableProjects = [], availableIntentions = [], onSaved }: Props = $props();

  let editing = $state(false);
  let editVision = $state("");
  let editStatus = $state("");
  let editPriority = $state("");
  let editProject = $state("");
  let editTags = $state("");
  let editDependsOn: string[] = $state([]);
  let editBlocks: string[] = $state([]);
  let editSteps: { text: string; done: boolean }[] = $state([]);
  let saving = $state(false);

  // For adding new depends_on / blocks
  let newDepInput = $state("");
  let newBlockInput = $state("");

  // Intentions available for relation dropdowns (exclude self)
  let otherIntentions = $derived(
    availableIntentions.filter(n => n !== detail.name).sort()
  );

  export function startEdit() {
    editVision = detail.vision || "";
    editStatus = detail.status || "identified";
    editPriority = detail.priority || "medium";
    editProject = detail.project || "";
    editTags = detail.tags.join(", ");
    editDependsOn = [...detail.depends_on];
    editBlocks = [...detail.blocks];
    editSteps = detail.steps.map(s => ({ ...s }));
    newDepInput = "";
    newBlockInput = "";
    editing = true;
  }

  function cancelEdit() {
    editing = false;
  }

  function addStep() {
    editSteps = [...editSteps, { text: "", done: false }];
  }

  function removeStep(index: number) {
    editSteps = editSteps.filter((_, i) => i !== index);
  }

  function toggleStepDone(index: number) {
    editSteps = editSteps.map((s, i) => i === index ? { ...s, done: !s.done } : s);
  }

  function addDep() {
    if (newDepInput && !editDependsOn.includes(newDepInput)) {
      editDependsOn = [...editDependsOn, newDepInput];
      newDepInput = "";
    }
  }

  function removeDep(name: string) {
    editDependsOn = editDependsOn.filter(d => d !== name);
  }

  function addBlock() {
    if (newBlockInput && !editBlocks.includes(newBlockInput)) {
      editBlocks = [...editBlocks, newBlockInput];
      newBlockInput = "";
    }
  }

  function removeBlock(name: string) {
    editBlocks = editBlocks.filter(b => b !== name);
  }

  function parseTags(input: string): string[] {
    return input.split(",").map(t => t.trim()).filter(Boolean);
  }

  async function save() {
    saving = true;
    try {
      const steps = editSteps.filter(s => s.text.trim()).map(s => s.text.trim());
      const doneSteps = editSteps.filter(s => s.text.trim()).map(s => s.done);
      const newTags = parseTags(editTags);

      await invoke("update_intention", {
        brainPath,
        name: detail.name,
        vision: editVision,
        steps,
        doneSteps,
        status: editStatus !== detail.status ? editStatus : null,
        priority: editPriority !== detail.priority ? editPriority : null,
        project: editProject !== detail.project ? editProject : null,
        tags: JSON.stringify(newTags) !== JSON.stringify(detail.tags) ? newTags : null,
        dependsOn: JSON.stringify(editDependsOn) !== JSON.stringify(detail.depends_on) ? editDependsOn : null,
        blocks: JSON.stringify(editBlocks) !== JSON.stringify(detail.blocks) ? editBlocks : null,
      });
      const updated: IntentionDetail = await invoke("get_intention_detail", { brainPath, name: detail.name });
      editing = false;
      onSaved?.(updated);
    } catch (e) {
      console.error("Failed to save intention:", e);
    }
    saving = false;
  }
</script>

{#if editing}
  <!-- EDIT MODE -->

  <!-- Row 1: status, priority, project -->
  <div class="ie-fields">
    <div class="ie-field">
      <label class="ie-label">Status</label>
      <select class="ie-select" bind:value={editStatus}>
        <option value="active">🔥 Active</option>
        <option value="identified">💡 Identified</option>
        <option value="done">✅ Done</option>
      </select>
    </div>
    <div class="ie-field">
      <label class="ie-label">Priority</label>
      <select class="ie-select" bind:value={editPriority}>
        <option value="high">High</option>
        <option value="medium">Medium</option>
        <option value="low">Low</option>
      </select>
    </div>
    <div class="ie-field">
      <label class="ie-label">Project</label>
      {#if availableProjects.length > 0}
        <select class="ie-select" bind:value={editProject}>
          <option value="">—</option>
          {#each availableProjects as p}
            <option value={p}>{p}</option>
          {/each}
        </select>
      {:else}
        <input class="ie-input" bind:value={editProject} placeholder="project slug..." />
      {/if}
    </div>
  </div>

  <!-- Tags -->
  <div class="ie-section">
    <label class="ie-label">Tags</label>
    <input class="ie-input ie-input-wide" bind:value={editTags} placeholder="tag1, tag2, tag3..." />
  </div>

  <!-- Relations: depends_on -->
  <div class="ie-section">
    <label class="ie-label">Depends on</label>
    <div class="ie-chips">
      {#each editDependsOn as dep}
        <span class="ie-chip">
          {dep}
          <button class="ie-chip-rm" onclick={() => removeDep(dep)}>✕</button>
        </span>
      {/each}
      <div class="ie-chip-add">
        <select class="ie-select-sm" bind:value={newDepInput} onchange={addDep}>
          <option value="">+ add...</option>
          {#each otherIntentions.filter(n => !editDependsOn.includes(n)) as opt}
            <option value={opt}>{opt}</option>
          {/each}
        </select>
      </div>
    </div>
  </div>

  <!-- Relations: blocks -->
  <div class="ie-section">
    <label class="ie-label">Blocks</label>
    <div class="ie-chips">
      {#each editBlocks as b}
        <span class="ie-chip ie-chip-block">
          {b}
          <button class="ie-chip-rm" onclick={() => removeBlock(b)}>✕</button>
        </span>
      {/each}
      <div class="ie-chip-add">
        <select class="ie-select-sm" bind:value={newBlockInput} onchange={addBlock}>
          <option value="">+ add...</option>
          {#each otherIntentions.filter(n => !editBlocks.includes(n)) as opt}
            <option value={opt}>{opt}</option>
          {/each}
        </select>
      </div>
    </div>
  </div>

  <!-- Vision -->
  <div class="ie-section">
    <label class="ie-label">Vision</label>
    <textarea class="ie-textarea" bind:value={editVision} rows={compact ? 3 : 4} placeholder="Vision de l'intention..."></textarea>
  </div>

  <!-- Steps -->
  <div class="ie-section">
    <label class="ie-label">Steps ({editSteps.filter(s => s.done).length}/{editSteps.length})</label>
    <div class="ie-steps">
      {#each editSteps as step, i}
        <div class="ie-step">
          <button class="ie-step-toggle" onclick={() => toggleStepDone(i)}>{step.done ? "✅" : "⬜"}</button>
          <input class="ie-step-input" bind:value={step.text} placeholder="Step description..." />
          <button class="ie-step-rm" onclick={() => removeStep(i)}>✕</button>
        </div>
      {/each}
    </div>
    <button class="ie-add-step" onclick={addStep}>+ Add step</button>
  </div>

  <div class="ie-actions">
    <button class="ie-save" onclick={save} disabled={saving}>{saving ? "Saving..." : "Save"}</button>
    <button class="ie-cancel" onclick={cancelEdit}>Cancel</button>
  </div>

{:else}
  <!-- READ MODE -->
  {#if detail.vision}
    <div class="ie-section">
      <span class="ie-label">Vision</span>
      <p class="ie-text">{detail.vision}</p>
    </div>
  {/if}

  {#if detail.steps.length > 0}
    <div class="ie-section">
      <span class="ie-label">Steps ({detail.steps.filter(s => s.done).length}/{detail.steps.length})</span>
      <div class="ie-steps">
        {#each detail.steps as step}
          <div class="ie-step-read" class:ie-step-done={step.done}>
            <span>{step.done ? "✅" : "⬜"}</span>
            <span>{step.text}</span>
          </div>
        {/each}
      </div>
    </div>
  {/if}
{/if}

<style>
  .ie-fields { display: flex; gap: 0.75rem; margin-bottom: 0.75rem; flex-wrap: wrap }
  .ie-field { display: flex; flex-direction: column; gap: 0.2rem; min-width: 100px }
  .ie-select { padding: 0.3rem 0.5rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-primary); font-size: 0.75rem; cursor: pointer; outline: none }
  .ie-select:focus { border-color: var(--accent-violet) }
  .ie-select-sm { padding: 0.15rem 0.3rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); font-size: 0.65rem; cursor: pointer; outline: none }
  .ie-select-sm:focus { border-color: var(--accent-violet) }
  .ie-input { padding: 0.3rem 0.5rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-primary); font-size: 0.75rem; font-family: var(--font-mono) }
  .ie-input:focus { border-color: var(--accent-violet); outline: none }
  .ie-input-wide { width: 100% }
  .ie-section { margin-bottom: 0.6rem }
  .ie-label { font-size: 0.65rem; color: var(--accent-violet); text-transform: uppercase; letter-spacing: 0.05em; font-family: var(--font-mono); display: block; margin-bottom: 0.25rem }
  .ie-text { font-size: 0.8rem; color: var(--text-secondary); line-height: 1.5; white-space: pre-line }
  .ie-textarea { width: 100%; padding: 0.5rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-primary); font-size: 0.8rem; font-family: var(--font-mono); resize: vertical; line-height: 1.5 }
  .ie-textarea:focus { border-color: var(--accent-violet); outline: none }

  /* Chips for relations */
  .ie-chips { display: flex; gap: 0.3rem; flex-wrap: wrap; align-items: center }
  .ie-chip { display: inline-flex; align-items: center; gap: 0.25rem; padding: 0.15rem 0.4rem; background: rgba(201, 160, 255, 0.1); border: 1px solid rgba(201, 160, 255, 0.25); border-radius: 4px; color: var(--accent-violet); font-size: 0.7rem; font-family: var(--font-mono) }
  .ie-chip-block { background: rgba(255, 121, 198, 0.1); border-color: rgba(255, 121, 198, 0.25); color: var(--accent-pink, #ff79c6) }
  .ie-chip-rm { background: none; border: none; color: inherit; cursor: pointer; font-size: 0.6rem; padding: 0; opacity: 0.6; transition: opacity 0.2s }
  .ie-chip-rm:hover { opacity: 1 }
  .ie-chip-add { flex-shrink: 0 }

  /* Steps */
  .ie-steps { display: flex; flex-direction: column; gap: 0.15rem }
  .ie-step { display: flex; align-items: center; gap: 0.4rem }
  .ie-step-input { flex: 1; padding: 0.3rem 0.5rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-primary); font-size: 0.8rem }
  .ie-step-input:focus { border-color: var(--accent-violet); outline: none }
  .ie-step-toggle { background: none; border: none; cursor: pointer; font-size: 0.8rem; padding: 0 }
  .ie-step-rm { background: none; border: none; color: var(--text-muted); cursor: pointer; font-size: 0.7rem; padding: 0.2rem; opacity: 0.5; transition: all 0.2s }
  .ie-step-rm:hover { color: var(--accent-pink, #ff79c6); opacity: 1 }
  .ie-step-read { display: flex; align-items: center; gap: 0.4rem; font-size: 0.8rem; color: var(--text-primary) }
  .ie-step-done { opacity: 0.5 }
  .ie-add-step { margin-top: 0.3rem; padding: 0.2rem 0.5rem; background: none; border: 1px dashed var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.7rem; transition: all 0.2s }
  .ie-add-step:hover { border-color: var(--accent-violet); color: var(--accent-violet) }

  /* Actions */
  .ie-actions { display: flex; gap: 0.5rem; margin-top: 0.75rem; padding-top: 0.5rem; border-top: 1px solid var(--border) }
  .ie-save { padding: 0.3rem 0.8rem; background: var(--accent-violet); border: none; border-radius: var(--radius); color: var(--bg-primary); cursor: pointer; font-size: 0.75rem; font-weight: 600; transition: opacity 0.2s }
  .ie-save:hover { opacity: 0.85 }
  .ie-save:disabled { opacity: 0.5; cursor: not-allowed }
  .ie-cancel { padding: 0.3rem 0.8rem; background: var(--bg-primary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.75rem; transition: all 0.2s }
  .ie-cancel:hover { border-color: var(--text-muted); color: var(--text-primary) }
</style>
