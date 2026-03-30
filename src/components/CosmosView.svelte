<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import * as THREE from "three";

  type ViewState = string | { project: string } | { intention: string } | { adr: string };

  interface Props { brainPath: string; onBack: () => void; navigate?: (target: ViewState) => void }
  let { brainPath, onBack, navigate }: Props = $props();

  interface CosmosPoint {
    chunk_id: string;
    filepath: string;
    title: string;
    category: string;
    scope: string;
    x: number;
    y: number;
    z: number;
  }

  interface CosmosEdge {
    source_id: string;
    target_id: string;
    similarity: number;
  }

  interface CosmosData {
    points: CosmosPoint[];
    edges: CosmosEdge[];
  }

  // Known palette — new categories get auto-generated colors
  const KNOWN_COLORS: Record<string, string> = {
    kernel: "#f25c7a",
    agents: "#c9a0ff",
    wiki: "#e8c87a",
    projets: "#89dceb",
    adr: "#a4b4ff",
    profil: "#ff4da6",
    intentions: "#9adba8",
    todo: "#f25c7a",
    contexts: "#c9a0ff",
    workspace: "#716686",
    other: "#716686",
  };

  // Generate a deterministic color from a string (for unknown categories)
  function hashColor(str: string): string {
    let hash = 0;
    for (let i = 0; i < str.length; i++) hash = str.charCodeAt(i) + ((hash << 5) - hash);
    const h = Math.abs(hash) % 360;
    return `hsl(${h}, 55%, 65%)`;
  }

  function getColor(category: string): string {
    return KNOWN_COLORS[category] || hashColor(category);
  }

  let container: HTMLDivElement;
  let points: CosmosPoint[] = $state([]);
  let edges: CosmosEdge[] = $state([]);
  let showEdges = $state(true);
  let edgeThreshold = $state(0.90);
  let hoveredPoint: CosmosPoint | null = $state(null);
  let selectedPoint: CosmosPoint | null = $state(null);
  let tooltipX = $state(0);
  let tooltipY = $state(0);
  let allCategories = $derived(
    [...new Set(points.map(p => p.category).filter(Boolean))].sort()
  );
  let activeCategories: Set<string> = $state(new Set());
  let categoriesInitialized = false;
  let searchQuery = $state("");
  let loading = $state(true);
  let stats = $derived({
    total: points.length,
    categories: allCategories.map(c => ({ name: c, count: points.filter(p => p.category === c).length })).filter(c => c.count > 0),
  });

  // Three.js state
  let scene: THREE.Scene;
  let camera: THREE.PerspectiveCamera;
  let renderer: THREE.WebGLRenderer;
  let pointCloud: THREE.Points;
  let edgeLines: THREE.LineSegments | null = null;
  let raycaster: THREE.Raycaster;
  let mouse: THREE.Vector2;
  let animationId: number;
  let isDragging = false;
  let isPanning = false;
  let previousMouse = { x: 0, y: 0 };
  let rotationSpeed = { x: 0.001, y: 0.002 };
  let panOffset = { x: 0, y: 0 };
  let autoRotate = true;
  let searchDebounceTimer: ReturnType<typeof setTimeout>;
  let debouncedQuery = $state("");
  let visibleEdges = $state(0);

  function onSearchInput() {
    clearTimeout(searchDebounceTimer);
    searchDebounceTimer = setTimeout(() => {
      debouncedQuery = searchQuery;
    }, 300);
  }

  async function load() {
    loading = true;
    try {
      const data: CosmosData = await invoke("get_cosmos", { brainPath });
      points = data.points;
      edges = data.edges;
    } catch { points = []; edges = []; }
    // Initialize all categories as active on first load
    if (!categoriesInitialized && points.length > 0) {
      activeCategories = new Set(points.map(p => p.category).filter(Boolean));
      categoriesInitialized = true;
    }
    loading = false;
  }

  let targetZoom = 3;
  let hoveredIndex = -1;

  function buildScene() {
    if (!container || points.length === 0) return;

    // Cleanup previous
    if (renderer) {
      renderer.dispose();
      container.innerHTML = "";
    }

    const w = container.clientWidth;
    const h = container.clientHeight;

    scene = new THREE.Scene();
    scene.background = new THREE.Color(0x1a0e27);

    camera = new THREE.PerspectiveCamera(60, w / h, 0.1, 100);
    camera.position.set(0, 0, 8); // Start far for zoom-in
    targetZoom = 3;

    renderer = new THREE.WebGLRenderer({ antialias: true });
    renderer.setSize(w, h);
    renderer.setPixelRatio(window.devicePixelRatio);
    container.appendChild(renderer.domElement);

    raycaster = new THREE.Raycaster();
    raycaster.params.Points = { threshold: 0.04 };
    mouse = new THREE.Vector2();

    addStarfield();
    updatePoints();
    updateEdges();
    animate();
  }

  function addStarfield() {
    const count = 500;
    const positions = new Float32Array(count * 3);
    for (let i = 0; i < count; i++) {
      positions[i * 3] = (Math.random() - 0.5) * 20;
      positions[i * 3 + 1] = (Math.random() - 0.5) * 20;
      positions[i * 3 + 2] = (Math.random() - 0.5) * 20;
    }
    const geo = new THREE.BufferGeometry();
    geo.setAttribute("position", new THREE.BufferAttribute(positions, 3));
    const mat = new THREE.PointsMaterial({
      size: 0.015,
      color: 0x6b4f99,
      transparent: true,
      opacity: 0.5,
    });
    scene.add(new THREE.Points(geo, mat));
  }

  function updatePoints() {
    if (!scene) return;

    // Remove old
    if (pointCloud) scene.remove(pointCloud);

    const q = debouncedQuery.toLowerCase();
    // Show all points in active categories (dim non-matches instead of hiding)
    const filtered = points.filter(p => activeCategories.has(p.category));

    const geometry = new THREE.BufferGeometry();
    const positions = new Float32Array(filtered.length * 3);
    const colors = new Float32Array(filtered.length * 3);
    const sizes = new Float32Array(filtered.length);
    const alphas = new Float32Array(filtered.length);

    for (let i = 0; i < filtered.length; i++) {
      const p = filtered[i];
      positions[i * 3] = p.x * 1.5;
      positions[i * 3 + 1] = p.y * 1.5;
      positions[i * 3 + 2] = p.z * 1.5;

      const isSearchHit = q && (p.filepath.toLowerCase().includes(q) || p.title.toLowerCase().includes(q));
      const isDimmed = q && !isSearchHit;

      const color = new THREE.Color(getColor(p.category));
      if (isDimmed) {
        color.multiplyScalar(0.3);
      }
      colors[i * 3] = color.r;
      colors[i * 3 + 1] = color.g;
      colors[i * 3 + 2] = color.b;

      sizes[i] = isSearchHit ? 5.0 : 2.0;
      alphas[i] = isDimmed ? 0.15 : 0.95;
    }

    geometry.setAttribute("position", new THREE.BufferAttribute(positions, 3));
    geometry.setAttribute("color", new THREE.BufferAttribute(colors, 3));
    geometry.setAttribute("size", new THREE.BufferAttribute(sizes, 1));
    geometry.setAttribute("alpha", new THREE.BufferAttribute(alphas, 1));

    const material = new THREE.ShaderMaterial({
      uniforms: {
        uPixelRatio: { value: renderer.getPixelRatio() },
        uHoveredIndex: { value: -1 },
      },
      vertexShader: `
        attribute float size;
        attribute float alpha;
        varying vec3 vColor;
        varying float vAlpha;
        varying float vIsHovered;
        uniform float uPixelRatio;
        uniform float uHoveredIndex;
        void main() {
          vColor = color;
          vAlpha = alpha;
          float idx = float(gl_VertexID);
          vIsHovered = abs(idx - uHoveredIndex) < 0.5 ? 1.0 : 0.0;
          float s = vIsHovered > 0.5 ? size * 2.5 : size;
          vec4 mvPosition = modelViewMatrix * vec4(position, 1.0);
          gl_PointSize = s * uPixelRatio * (3.5 / -mvPosition.z);
          gl_Position = projectionMatrix * mvPosition;
        }
      `,
      fragmentShader: `
        varying vec3 vColor;
        varying float vAlpha;
        varying float vIsHovered;
        void main() {
          float d = length(gl_PointCoord - vec2(0.5));
          if (d > 0.5) discard;
          float edge = smoothstep(0.5, 0.4, d);
          float brightness = vIsHovered > 0.5 ? 1.4 : 1.0;
          gl_FragColor = vec4(vColor * brightness, edge * vAlpha);
        }
      `,
      vertexColors: true,
      transparent: true,
      depthWrite: false,
    });

    pointCloud = new THREE.Points(geometry, material);
    // Store filtered array for raycasting
    (pointCloud as any)._filteredPoints = filtered;
    scene.add(pointCloud);
  }

  function updateEdges() {
    if (!scene) return;

    // Remove old
    if (edgeLines) { scene.remove(edgeLines); edgeLines = null; }
    if (!showEdges || edges.length === 0) return;

    // Build lookup: chunk_id → index in filtered points
    const filtered = points.filter(p => activeCategories.has(p.category));
    const idToIdx = new Map<string, number>();
    filtered.forEach((p, i) => idToIdx.set(p.chunk_id, i));

    const positions: number[] = [];
    const colors: number[] = [];

    const q = debouncedQuery.toLowerCase();

    let visibleEdgeCount = 0;
    for (const edge of edges) {
      if (edge.similarity < edgeThreshold) continue;

      const si = idToIdx.get(edge.source_id);
      const ti = idToIdx.get(edge.target_id);
      if (si === undefined || ti === undefined) continue;

      const sp = filtered[si];
      const tp = filtered[ti];

      // Dim edges when searching and neither endpoint matches
      const srcMatch = !q || sp.filepath.toLowerCase().includes(q) || sp.title.toLowerCase().includes(q);
      const tgtMatch = !q || tp.filepath.toLowerCase().includes(q) || tp.title.toLowerCase().includes(q);
      if (q && !srcMatch && !tgtMatch) continue;

      positions.push(sp.x * 1.5, sp.y * 1.5, sp.z * 1.5);
      positions.push(tp.x * 1.5, tp.y * 1.5, tp.z * 1.5);

      // Subtle color based on similarity strength
      const strength = (edge.similarity - edgeThreshold) / (1.0 - edgeThreshold);
      const alpha = 0.06 + strength * 0.14; // 0.06 at threshold, 0.20 at 1.0
      const srcColor = new THREE.Color(getColor(sp.category));
      const tgtColor = new THREE.Color(getColor(tp.category));
      srcColor.multiplyScalar(alpha);
      tgtColor.multiplyScalar(alpha);

      colors.push(srcColor.r, srcColor.g, srcColor.b);
      colors.push(tgtColor.r, tgtColor.g, tgtColor.b);
      visibleEdgeCount++;
    }
    visibleEdges = visibleEdgeCount;

    if (positions.length === 0) return;

    const geometry = new THREE.BufferGeometry();
    geometry.setAttribute("position", new THREE.Float32BufferAttribute(positions, 3));
    geometry.setAttribute("color", new THREE.Float32BufferAttribute(colors, 3));

    const material = new THREE.LineBasicMaterial({
      vertexColors: true,
      transparent: true,
      opacity: 1.0,
      depthWrite: false,
    });

    edgeLines = new THREE.LineSegments(geometry, material);
    scene.add(edgeLines);
  }

  function animate() {
    animationId = requestAnimationFrame(animate);
    if (autoRotate && !isDragging && pointCloud) {
      pointCloud.rotation.y += rotationSpeed.y;
      pointCloud.rotation.x += rotationSpeed.x;
      if (edgeLines) {
        edgeLines.rotation.copy(pointCloud.rotation);
      }
    }
    // Smooth zoom-in on load
    if (camera.position.z > targetZoom + 0.01) {
      camera.position.z += (targetZoom - camera.position.z) * 0.03;
    }
    // Update hover uniform
    if (pointCloud) {
      (pointCloud.material as THREE.ShaderMaterial).uniforms.uHoveredIndex.value = hoveredIndex;
    }
    renderer.render(scene, camera);
  }

  function handleMouseMove(e: MouseEvent) {
    if (!container || !renderer) return;
    const rect = container.getBoundingClientRect();
    mouse.x = ((e.clientX - rect.left) / rect.width) * 2 - 1;
    mouse.y = -((e.clientY - rect.top) / rect.height) * 2 + 1;

    tooltipX = e.clientX - rect.left;
    tooltipY = e.clientY - rect.top;

    if (isPanning) {
      const dx = e.clientX - previousMouse.x;
      const dy = e.clientY - previousMouse.y;
      panOffset.x += dx * 0.003;
      panOffset.y -= dy * 0.003;
      camera.position.x = -panOffset.x;
      camera.position.y = -panOffset.y;
      camera.lookAt(-panOffset.x, -panOffset.y, 0);
      previousMouse = { x: e.clientX, y: e.clientY };
      return;
    }

    if (isDragging && pointCloud) {
      const dx = e.clientX - previousMouse.x;
      const dy = e.clientY - previousMouse.y;
      pointCloud.rotation.y += dx * 0.005;
      pointCloud.rotation.x += dy * 0.005;
      if (edgeLines) edgeLines.rotation.copy(pointCloud.rotation);
      previousMouse = { x: e.clientX, y: e.clientY };
      return;
    }

    // Raycast
    raycaster.setFromCamera(mouse, camera);
    const intersects = raycaster.intersectObject(pointCloud);
    if (intersects.length > 0) {
      const idx = intersects[0].index!;
      hoveredIndex = idx;
      const filtered = (pointCloud as any)._filteredPoints;
      hoveredPoint = filtered[idx] || null;
    } else {
      hoveredIndex = -1;
      hoveredPoint = null;
    }
  }

  function handleMouseDown(e: MouseEvent) {
    if (e.button === 2) {
      // Right click = pan
      isPanning = true;
    } else {
      // Left click = rotate
      isDragging = true;
    }
    autoRotate = false;
    previousMouse = { x: e.clientX, y: e.clientY };
  }

  function handleMouseUp() {
    isDragging = false;
    isPanning = false;
  }

  function handleContextMenu(e: Event) {
    e.preventDefault(); // Block right-click menu
  }

  function handleClick() {
    if (hoveredPoint) {
      selectedPoint = selectedPoint?.chunk_id === hoveredPoint.chunk_id ? null : hoveredPoint;
    } else {
      selectedPoint = null;
    }
  }

  function handleDblClick() {
    // Double-click on a point → navigate to the entity
    if (selectedPoint && navigate) {
      const target = cosmosNavigateTarget(selectedPoint);
      if (target) {
        navigate(target);
        return;
      }
    }
    // Double-click on empty space → reset rotation
    autoRotate = true;
  }

  /** Derive navigation target from a cosmos point's category and filepath */
  function cosmosNavigateTarget(point: CosmosPoint): ViewState | null {
    const fp = point.filepath;
    switch (point.category) {
      case "projets": {
        const slug = fp.replace("projets/", "").replace(".md", "");
        return { project: slug };
      }
      case "intentions": {
        const name = fp.replace("intentions/", "").replace("intentions/archive/", "").replace(".yml", "");
        return { intention: name };
      }
      case "adr": {
        const filename = fp.replace("profil/decisions/", "").replace(".md", "");
        return { adr: filename };
      }
      case "agents": return "agents";
      case "wiki": return "wiki";
      case "todo": return "todos";
      case "kernel": return "overview";
      default: return null;
    }
  }

  function handleWheel(e: WheelEvent) {
    e.preventDefault();
    camera.position.z = Math.max(1, Math.min(8, camera.position.z + e.deltaY * 0.003));
  }

  function toggleCategory(cat: string) {
    const next = new Set(activeCategories);
    if (next.has(cat)) next.delete(cat); else next.add(cat);
    activeCategories = next;
    updatePoints();
  }

  function handleResize() {
    if (!container || !renderer || !camera) return;
    const w = container.clientWidth;
    const h = container.clientHeight;
    camera.aspect = w / h;
    camera.updateProjectionMatrix();
    renderer.setSize(w, h);
  }

  // Reactivity
  $effect(() => {
    if (points.length > 0 && container) {
      buildScene();
    }
  });

  $effect(() => {
    // React to search/filter changes
    debouncedQuery;
    activeCategories;
    showEdges;
    edgeThreshold;
    if (scene && points.length > 0) {
      updatePoints();
      updateEdges();
    }
  });

  onMount(() => {
    load();
    window.addEventListener("resize", handleResize);
    return () => {
      window.removeEventListener("resize", handleResize);
      if (animationId) cancelAnimationFrame(animationId);
      if (renderer) renderer.dispose();
    };
  });
</script>

<div class="view">
  <div class="view-header">
    <button class="back" onclick={onBack}>&larr; Dashboard</button>
    <h2>🌌 Cosmos</h2>
    <span class="total">{points.length} chunks</span>
  </div>

  <!-- Toolbar -->
  <div class="toolbar">
    <div class="filter-group">
      {#each stats.categories as cat}
        <button
          class="chip"
          class:active={activeCategories.has(cat.name)}
          style="--chip-color: {getColor(cat.name)}"
          onclick={() => toggleCategory(cat.name)}
        >
          <span class="chip-dot" style="background: {getColor(cat.name)}"></span>
          {cat.name} ({cat.count})
        </button>
      {/each}
    </div>
    <div class="filter-group edge-controls">
      <button
        class="chip"
        class:active={showEdges}
        style="--chip-color: var(--accent-violet)"
        onclick={() => showEdges = !showEdges}
      >
        <span class="chip-dot" style="background: var(--accent-violet)"></span>
        liens ({visibleEdges})
      </button>
      {#if showEdges}
        <input
          class="threshold-slider"
          type="range"
          min="0.80"
          max="0.99"
          step="0.01"
          bind:value={edgeThreshold}
        />
        <span class="threshold-label">{edgeThreshold.toFixed(2)}</span>
      {/if}
    </div>
    <div class="filter-group search-group">
      <input class="search-input" type="text" placeholder="Search..." bind:value={searchQuery} oninput={onSearchInput} />
    </div>
  </div>

  <!-- 3D Canvas -->
  <div class="cosmos-container"
    bind:this={container}
    onmousemove={handleMouseMove}
    onmousedown={handleMouseDown}
    onmouseup={handleMouseUp}
    onclick={handleClick}
    ondblclick={handleDblClick}
    onwheel={handleWheel}
    oncontextmenu={handleContextMenu}
    role="application"
  >
    {#if loading}
      <div class="loading-overlay">Loading brain topology...</div>
    {/if}

    {#if hoveredPoint && !isDragging}
      <div class="tooltip" style="left: {tooltipX + 12}px; top: {tooltipY - 8}px">
        <span class="tooltip-cat" style="color: {getColor(hoveredPoint.category)}">{hoveredPoint.category}</span>
        <span class="tooltip-path">{hoveredPoint.filepath}</span>
        {#if hoveredPoint.title && hoveredPoint.title !== "---"}
          <span class="tooltip-title">{hoveredPoint.title}</span>
        {/if}
      </div>
    {/if}
  </div>

  <!-- Selected detail -->
  {#if selectedPoint}
    <div class="detail-panel">
      <div class="detail-header">
        <span class="detail-cat" style="color: {getColor(selectedPoint.category)}; border-color: {getColor(selectedPoint.category)}">{selectedPoint.category}</span>
        <span class="detail-path">{selectedPoint.filepath}</span>
        <button class="detail-close" onclick={() => (selectedPoint = null)}>&times;</button>
      </div>
      {#if selectedPoint.title && selectedPoint.title !== "---"}
        <p class="detail-title">{selectedPoint.title}</p>
      {/if}
      <div class="detail-meta">
        <span>scope: {selectedPoint.scope}</span>
        <span>id: {selectedPoint.chunk_id}</span>
        {#if cosmosNavigateTarget(selectedPoint)}
          <span class="nav-hint">double-click to open</span>
        {/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .view { padding: 0; display: flex; flex-direction: column; height: 100%; overflow: hidden }
  .view-header { display: flex; align-items: center; gap: 1rem; padding: 0.75rem 1.25rem; flex-shrink: 0 }
  .back { padding: 0.3rem 0.7rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: var(--radius); color: var(--text-muted); cursor: pointer; font-size: 0.8rem; transition: all 0.2s }
  .back:hover { border-color: var(--accent-violet); color: var(--accent-violet) }
  h2 { font-size: 1rem; font-family: var(--font-mono); flex: 1 }
  .total { font-size: 0.75rem; color: var(--text-muted); font-family: var(--font-mono) }

  .toolbar { display: flex; flex-wrap: wrap; gap: 0.5rem; align-items: center; padding: 0.4rem 1.25rem; flex-shrink: 0 }
  .filter-group { display: flex; align-items: center; gap: 0.25rem; flex-wrap: wrap }
  .search-group { margin-left: auto }
  .chip {
    padding: 0.2rem 0.5rem; background: var(--bg-secondary); border: 1px solid var(--border);
    border-radius: 12px; color: var(--text-muted); cursor: pointer; font-size: 0.65rem;
    transition: all 0.2s; display: flex; align-items: center; gap: 0.25rem;
  }
  .chip:hover { border-color: var(--chip-color, var(--accent-violet)); color: var(--text-primary) }
  .chip.active { border-color: var(--chip-color, var(--accent-violet)); color: var(--text-primary); background: rgba(201, 160, 255, 0.08) }
  .chip-dot { width: 6px; height: 6px; border-radius: 50%; flex-shrink: 0 }
  .search-input { padding: 0.2rem 0.5rem; background: var(--bg-secondary); border: 1px solid var(--border); border-radius: 8px; color: var(--text-primary); font-size: 0.7rem; outline: none; width: 140px }
  .search-input:focus { border-color: var(--accent-violet) }

  .edge-controls { display: flex; align-items: center; gap: 0.35rem }
  .threshold-slider { width: 80px; height: 3px; accent-color: var(--accent-violet); cursor: pointer }
  .threshold-label { font-size: 0.6rem; color: var(--text-muted); font-family: var(--font-mono); min-width: 2.2em }

  .cosmos-container {
    flex: 1; position: relative; cursor: grab; overflow: hidden;
    border-top: 1px solid var(--border);
  }
  .cosmos-container:active { cursor: grabbing }

  .loading-overlay {
    position: absolute; inset: 0; display: flex; align-items: center; justify-content: center;
    color: var(--text-muted); font-style: italic; font-size: 0.9rem;
    background: var(--bg-primary);
  }

  .tooltip {
    position: absolute; pointer-events: none; z-index: 10;
    background: var(--bg-secondary); border: 1px solid var(--border);
    border-radius: var(--radius); padding: 0.4rem 0.6rem;
    display: flex; flex-direction: column; gap: 0.1rem;
    max-width: 300px; box-shadow: 0 4px 12px rgba(0,0,0,0.4);
  }
  .tooltip-cat { font-size: 0.6rem; font-weight: 600; text-transform: uppercase; letter-spacing: 0.05em }
  .tooltip-path { font-size: 0.7rem; color: var(--text-primary); font-family: var(--font-mono) }
  .tooltip-title { font-size: 0.65rem; color: var(--text-muted); white-space: nowrap; overflow: hidden; text-overflow: ellipsis }

  .detail-panel {
    flex-shrink: 0; padding: 0.75rem 1.25rem;
    background: var(--bg-secondary); border-top: 1px solid var(--accent-violet);
    max-height: 120px; overflow-y: auto;
  }
  .detail-header { display: flex; align-items: center; gap: 0.5rem }
  .detail-cat { font-size: 0.6rem; padding: 0.1rem 0.4rem; border: 1px solid; border-radius: 4px; text-transform: uppercase }
  .detail-path { font-family: var(--font-mono); font-size: 0.8rem; color: var(--accent-cyan); flex: 1 }
  .detail-close { background: none; border: none; color: var(--text-muted); cursor: pointer; font-size: 1.1rem; padding: 0 }
  .detail-close:hover { color: var(--accent-red) }
  .detail-title { font-size: 0.8rem; color: var(--text-primary); margin: 0.3rem 0 0 }
  .detail-meta { display: flex; gap: 1rem; font-size: 0.65rem; color: var(--text-muted); font-family: var(--font-mono); margin-top: 0.25rem }
  .nav-hint { color: var(--accent-violet); font-style: italic; margin-left: auto }
</style>
