<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  interface Props {
    brainPath: string;
    selectedDay: string | null;
    onDaySelect: (day: string | null) => void;
  }
  let { brainPath, selectedDay, onDaySelect }: Props = $props();

  interface HeatmapDay {
    date: string;
    count: number;
    types: string[];
  }

  let data: HeatmapDay[] = $state([]);

  async function load() {
    try {
      data = await invoke("get_sessions_heatmap", { brainPath, days: 91 });
    } catch {}
  }
  load();

  // Build 13-week grid (91 days) ending today
  interface Cell {
    date: string;
    count: number;
    types: string[];
    isToday: boolean;
  }

  let grid = $derived.by(() => {
    const lookup = new Map<string, HeatmapDay>();
    for (const d of data) lookup.set(d.date, d);

    const today = new Date();
    const cells: Cell[] = [];

    // Go back 90 days from today = 91 days total (13 weeks)
    for (let i = 90; i >= 0; i--) {
      const d = new Date(today);
      d.setDate(d.getDate() - i);
      const iso = d.toISOString().split("T")[0];
      const entry = lookup.get(iso);
      cells.push({
        date: iso,
        count: entry?.count ?? 0,
        types: entry?.types ?? [],
        isToday: i === 0,
      });
    }

    // Pad start to align with Monday (weekday 0=Sun → pad to start on Mon)
    const firstDay = new Date(cells[0].date).getDay();
    // Convert Sun=0 to Mon-based: Mon=0, Tue=1, ..., Sun=6
    const mondayOffset = firstDay === 0 ? 6 : firstDay - 1;
    const padded: (Cell | null)[] = [];
    for (let i = 0; i < mondayOffset; i++) padded.push(null);
    padded.push(...cells);

    // Build columns (weeks)
    const weeks: (Cell | null)[][] = [];
    for (let i = 0; i < padded.length; i += 7) {
      weeks.push(padded.slice(i, i + 7));
    }
    // Pad last week to 7
    const last = weeks[weeks.length - 1];
    while (last.length < 7) last.push(null);

    return weeks;
  });

  let activeDays = $derived(data.length);
  let totalSessions = $derived(data.reduce((s, d) => s + d.count, 0));

  const DAY_LABELS = ["L", "M", "M", "J", "V", "S", "D"];

  function intensity(count: number): string {
    if (count === 0) return "rgba(255, 255, 255, 0.04)";
    if (count === 1) return "rgba(201, 160, 255, 0.35)";
    if (count === 2) return "rgba(201, 160, 255, 0.55)";
    if (count === 3) return "rgba(201, 160, 255, 0.75)";
    return "rgba(201, 160, 255, 0.95)";
  }

  function tooltip(cell: Cell): string {
    if (cell.count === 0) return `${cell.date} — aucune session`;
    const s = cell.count > 1 ? "s" : "";
    const types = cell.types.join(", ");
    return `${cell.date} — ${cell.count} session${s} (${types})`;
  }

  function monthLabel(weekIdx: number, weeks: (Cell | null)[][]): string {
    const col = weeks[weekIdx];
    const first = col.find((c) => c !== null);
    if (!first) return "";
    const d = new Date(first.date);
    // Show month name if it's the first week or the month changed
    if (weekIdx === 0) return MONTHS[d.getMonth()];
    const prevCol = weeks[weekIdx - 1];
    const prevFirst = prevCol.find((c) => c !== null);
    if (!prevFirst) return "";
    const prevMonth = new Date(prevFirst.date).getMonth();
    if (d.getMonth() !== prevMonth) return MONTHS[d.getMonth()];
    return "";
  }

  const MONTHS = ["Jan", "Fev", "Mar", "Avr", "Mai", "Jun", "Jul", "Aou", "Sep", "Oct", "Nov", "Dec"];
</script>

<div class="heatmap-container">
  <div class="heatmap-header">
    <span class="heatmap-title">Activite</span>
    <span class="heatmap-stats">
      <span class="stat-highlight">{activeDays}</span> jours actifs / 90
      {#if totalSessions > 0}
        <span class="stat-sep">·</span>
        <span class="stat-highlight">{totalSessions}</span> sessions
      {/if}
    </span>
    {#if selectedDay}
      <button class="clear-filter" onclick={() => onDaySelect(null)} title="Retirer le filtre jour">
        {selectedDay} ✕
      </button>
    {/if}
  </div>

  <div class="heatmap-grid-wrapper">
    <div class="day-labels">
      {#each DAY_LABELS as label, i}
        <span class="day-label" class:dim={i % 2 === 1}>{i % 2 === 0 ? label : ""}</span>
      {/each}
    </div>
    <div class="heatmap-scroll">
      <div class="month-labels">
        {#each grid as _, weekIdx}
          <span class="month-label">{monthLabel(weekIdx, grid)}</span>
        {/each}
      </div>
      <div class="heatmap-grid">
        {#each grid as week}
          <div class="heatmap-col">
            {#each week as cell}
              {#if cell}
                <button
                  class="heatmap-cell"
                  class:today={cell.isToday}
                  class:selected={selectedDay === cell.date}
                  style="background: {selectedDay === cell.date ? 'var(--accent-pink)' : intensity(cell.count)}"
                  title={tooltip(cell)}
                  onclick={() => onDaySelect(selectedDay === cell.date ? null : cell.date)}
                ></button>
              {:else}
                <div class="heatmap-cell empty"></div>
              {/if}
            {/each}
          </div>
        {/each}
      </div>
    </div>
  </div>

  <div class="heatmap-legend">
    <span class="legend-label">Moins</span>
    <div class="legend-cell" style="background: rgba(255, 255, 255, 0.04)"></div>
    <div class="legend-cell" style="background: rgba(201, 160, 255, 0.35)"></div>
    <div class="legend-cell" style="background: rgba(201, 160, 255, 0.55)"></div>
    <div class="legend-cell" style="background: rgba(201, 160, 255, 0.75)"></div>
    <div class="legend-cell" style="background: rgba(201, 160, 255, 0.95)"></div>
    <span class="legend-label">Plus</span>
  </div>
</div>

<style>
  .heatmap-container {
    padding: 0.6rem 0.75rem;
    background: var(--bg-secondary);
    border: 1px solid var(--border);
    border-radius: var(--radius);
    margin-bottom: 0.75rem;
  }

  .heatmap-header {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    margin-bottom: 0.5rem;
  }

  .heatmap-title {
    font-size: 0.7rem;
    font-family: var(--font-mono);
    font-weight: 600;
    color: var(--accent-violet);
    text-transform: uppercase;
    letter-spacing: 0.05em;
  }

  .heatmap-stats {
    font-size: 0.65rem;
    color: var(--text-muted);
    font-family: var(--font-mono);
  }

  .stat-highlight {
    color: var(--text-primary);
    font-weight: 600;
  }

  .stat-sep {
    margin: 0 0.15rem;
    color: var(--border);
  }

  .clear-filter {
    margin-left: auto;
    padding: 0.15rem 0.4rem;
    background: rgba(255, 77, 166, 0.15);
    border: 1px solid rgba(255, 77, 166, 0.3);
    border-radius: 4px;
    color: var(--accent-pink);
    font-size: 0.6rem;
    font-family: var(--font-mono);
    cursor: pointer;
    transition: all 0.2s;
  }
  .clear-filter:hover {
    background: rgba(255, 77, 166, 0.25);
  }

  .heatmap-grid-wrapper {
    display: flex;
    gap: 0.25rem;
  }

  .day-labels {
    display: flex;
    flex-direction: column;
    gap: 1px;
    padding-top: 14px; /* align with grid (skip month labels) */
  }

  .day-label {
    height: 11px;
    font-size: 0.5rem;
    font-family: var(--font-mono);
    color: var(--text-muted);
    display: flex;
    align-items: center;
    line-height: 1;
  }
  .day-label.dim { color: transparent }

  .heatmap-scroll {
    flex: 1;
    overflow-x: auto;
    min-width: 0;
  }

  .month-labels {
    display: flex;
    gap: 1px;
    height: 14px;
    margin-bottom: 2px;
  }

  .month-label {
    width: 11px;
    font-size: 0.45rem;
    font-family: var(--font-mono);
    color: var(--text-muted);
    white-space: nowrap;
    overflow: visible;
  }

  .heatmap-grid {
    display: flex;
    gap: 1px;
  }

  .heatmap-col {
    display: flex;
    flex-direction: column;
    gap: 1px;
  }

  .heatmap-cell {
    width: 11px;
    height: 11px;
    border-radius: 2px;
    border: none;
    padding: 0;
    cursor: pointer;
    transition: all 0.15s;
    outline: none;
  }

  .heatmap-cell:hover {
    outline: 1px solid var(--accent-violet);
    outline-offset: -1px;
    transform: scale(1.2);
    z-index: 1;
  }

  .heatmap-cell.today {
    outline: 1px solid var(--accent-cyan);
    outline-offset: -1px;
  }

  .heatmap-cell.selected {
    outline: 1px solid var(--accent-pink);
    outline-offset: -1px;
    transform: scale(1.15);
  }

  .heatmap-cell.empty {
    cursor: default;
    background: transparent;
  }
  .heatmap-cell.empty:hover {
    outline: none;
    transform: none;
  }

  .heatmap-legend {
    display: flex;
    align-items: center;
    gap: 3px;
    justify-content: flex-end;
    margin-top: 0.35rem;
  }

  .legend-label {
    font-size: 0.45rem;
    color: var(--text-muted);
    font-family: var(--font-mono);
    margin: 0 2px;
  }

  .legend-cell {
    width: 9px;
    height: 9px;
    border-radius: 2px;
  }
</style>
