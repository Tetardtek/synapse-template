# Synapse

> Brain Native Desktop App — the bridge between you and your brain.

Synapse is the first native desktop client for a self-hosted cognitive API. It connects to your [Brain](https://git.tetardtek.com/Tetardtek/brain) via direct file access (local) or MCP (remote) — the same data Claude Code reads during sessions.

Not a markdown viewer. Not a web wrapper. A native app that speaks to a cognitive system.

**"Cortex visualizes, Synapse connects."**

![Synapse Welcome](https://img.shields.io/badge/status-alpha-violet)
![License](https://img.shields.io/badge/license-Apache%202.0-blue)
![Tauri](https://img.shields.io/badge/tauri-v2-orange)

---

## Views

### 🏠 Hub
The main dashboard — your brain at a glance.
- **Focus** — current direction, extracted from `focus.md`
- **Intentions** — all active/identified/done intentions with project tags (clickable → project detail)
- **Todos** — open items from `todo/README.md`
- **Session** — active Claude Code session with duration
- **Quick Capture** — add todos and intentions without opening a terminal (Tab to switch, Enter to submit)
- **Services** — brain-engine, embedding, Ollama status with start/stop controls

### 📊 Overview
Brain metrics at a glance.
- Active projects, intentions, commits (7 days), open sessions, agent count
- Intentions progress bar (done / active / identified)
- Kernel version and brain identity

### 📦 Projects
All brain projects with filtering and sorting.
- **Filters**: All, Active (warm/hot), Has intentions, Cold
- **Sort**: Tier, A→Z, Intention count
- **Views**: Grid cards or compact list
- Click any project → **detail view** (state, stack, intentions, commits, infra)

### 🧠 Agents
Your agent army — the brain's specialized modules.
- Grid layout with status indicators (active/inactive)
- Type and tier tags
- Description preview

### 📋 ADR (Decisions)
Architectural Decision Records from `profil/decisions/`.
- Status badges (accepted, identified, deprecated)
- Date and source tracking
- Scrollable chronological list

### ⏱️ Sessions
Claude Code session history from `brain.db`.
- Open/closed filter
- Session ID, type, scope, timestamp
- Green border for active sessions

### 🔍 Search
Global brain search in the header bar.
- Searches across: projects, intentions, agents, decisions, focus
- Debounced input (300ms)
- Dropdown results with file path and matching lines

---

## Stack

| Layer | Technology | Why |
|-------|-----------|-----|
| Runtime | [Tauri v2](https://v2.tauri.app/) | Rust backend, ~15MB binary, native desktop |
| Frontend | [Svelte 5](https://svelte.dev/) | Reactive, lightweight, ecosystem-aligned |
| Backend | Rust (reqwest, tokio, chrono) | File I/O, HTTP, process management |
| Protocol | [MCP](https://modelcontextprotocol.io/) | Streamable HTTP for remote brains |
| Distribution | AppImage, .deb, .rpm | Linux-first, cross-platform via CI |
| License | Apache 2.0 | Permissive — the moat is the brain, not the client |

---

## Architecture

```
┌──────────────────────────────────────┐
│            Svelte 5 UI               │
│  Welcome → Hub → Projects → Agents  │
│  Overview → ADR → Sessions → Search │
└─────────────────┬────────────────────┘
                  │ Tauri IPC (invoke)
┌─────────────────▼────────────────────┐
│           Rust Backend               │
│  brain.rs — local file reader        │
│  mcp.rs  — MCP client (remote)       │
│  Process manager (brain-engine)      │
│  Health checks (HTTP)                │
└─────────────────┬────────────────────┘
                  │
        ┌─────────┴─────────┐
        │                   │
   Local brain         Remote brain
   (direct I/O)        (MCP HTTP)
   focus.md            brain_focus()
   intentions/         brain_search()
   projets/            brain_workflows()
   agents/             brain_write()
```

### Data sources (local brain)

| File/Directory | View | Data |
|---------------|------|------|
| `focus.md` | Hub | Current direction |
| `intentions/*.yml` | Hub, Projects | Intentions with status/project |
| `todo/README.md` | Hub | Open/done todos |
| `projets/*.md` | Projects, Detail | Project state, stack, infra |
| `agents/*.md` | Agents | Agent registry |
| `profil/decisions/` | ADR | Architecture decisions |
| `brain-compose.yml` | Overview | Kernel version |
| `brain-compose.local.yml` | Overview | Brain name, tier |
| `brain.db` | Sessions | Claims via SQLite |
| `~/.claude/session-role` | Hub | Active session ID |

---

## Getting Started

### Prerequisites

- [Rust](https://rustup.rs/) (1.70+)
- [Node.js](https://nodejs.org/) (18+)
- Linux: `sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev`

### Development

```bash
git clone git@git.tetardtek.com:Tetardtek/synapse.git
cd synapse
npm install
cargo tauri dev
```

### Build

```bash
cargo tauri build
```

Output:
- Binary: `src-tauri/target/release/synapse` (~15MB)
- Debian: `src-tauri/target/release/bundle/deb/Synapse_0.1.0_amd64.deb` (~5MB)
- RPM: `src-tauri/target/release/bundle/rpm/Synapse-0.1.0-1.x86_64.rpm`

### Wayland / COSMIC

Global shortcuts (Super+Shift+S) don't work on Wayland compositors.
Use your compositor's custom shortcut settings instead:

**COSMIC**: Settings → Keyboard → Custom Shortcuts → add:
- Shortcut: `Super+Shift+S`
- Command: `bash ~/Dev/Gitea/synapse/scripts/toggle-synapse.sh`

---

## Connection Modes

| Mode | How it works | Use case |
|------|-------------|----------|
| **Local** | Direct file I/O on `~/Dev/Brain` | Owner desktop — instant, no server needed |
| **Remote** | MCP Streamable HTTP to VPS | Access brain from another machine |
| **Demo** | Read-only MCP to showcase instance | Onboarding, evaluation |

Auto-detection: Synapse scans `$BRAIN_ROOT`, `~/.config/brain-path`, `~/Dev/Brain` for `brain-compose.yml`.

---

## Ecosystem

```
Brain (the system)
├── Cortex    → brain-ui web dashboard
├── Cosmos    → UMAP spatial visualization
├── Synapse   → native desktop client (this)
└── Ghost Shell → AGS desktop ricing (owner-only)
```

Synapse reads the same data Claude Code reads during sessions.
Same brain, different interface.

---

## Decisions

Architecture decisions are tracked in `decisions/`:

| ADR | Topic | Status |
|-----|-------|--------|
| [001](decisions/adr-001-kernel-version-gate.md) | Kernel version gate + tier enforcement | identified |
| [002](decisions/adr-002-granular-project-states.md) | Granular project states in dashboard | identified |
| [003](decisions/adr-003-project-scoped-adrs.md) | Project-scoped ADRs | accepted |

---

## Roadmap

- [ ] Notifications desktop (service down, claim expired)
- [ ] Persistent profiles (`~/.config/synapse/profiles.json`)
- [ ] Editable keyboard shortcuts UI
- [ ] OAuth 2.1 PKCE via SuperOAuth (multi-user BaaS)
- [ ] Kernel version check at handshake
- [ ] Tier-gated features (free/pro/full)
- [ ] Resource subscriptions MCP (push, no polling)
- [ ] Shared Svelte components with Cortex (`@brain/ui-components`)
- [ ] CI/CD cross-platform (Linux + Windows + macOS via GitHub Actions)
- [ ] Auto-update (tauri-updater)

---

## License

[Apache License 2.0](LICENSE) — Copyright 2026 Tetardtek
