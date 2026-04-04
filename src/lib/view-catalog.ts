/**
 * VIEW_CATALOG — source de verite pour la sidebar et la navigation.
 * Ajouter/retirer une vue = modifier ce fichier uniquement.
 * Le tier filtre ce qui est visible : free = fondamentaux, featured = progression, pro = production, full = owner.
 */

export type ViewGroup = "brain" | "pilotage" | "travail" | "systeme";
export type Tier = "free" | "featured" | "pro" | "full";

export interface ViewEntry {
  id: string;
  label: string;
  icon: string;
  group: ViewGroup;
  tier: Tier;
}

export const VIEW_CATALOG: ViewEntry[] = [
  // — Brain
  { id: "identity",  label: "Identity",  icon: "🪪", group: "brain",    tier: "free" },
  { id: "dashboard", label: "Hub",       icon: "🏠", group: "brain",    tier: "free" },
  { id: "focus",     label: "Focus",     icon: "🎯", group: "brain",    tier: "free" },
  { id: "sessions",  label: "Sessions",  icon: "⏱️", group: "brain",    tier: "free" },
  { id: "kernel",    label: "Kernel",    icon: "⚙️", group: "brain",    tier: "free" },
  { id: "cosmos",    label: "Cosmos",    icon: "🌌", group: "brain",    tier: "free" },

  // — Pilotage
  { id: "coach",      label: "Coach",      icon: "🎓", group: "pilotage", tier: "featured" },
  { id: "analytics",  label: "Analytics",  icon: "📈", group: "pilotage", tier: "pro" },
  { id: "pulse",      label: "Pulse",      icon: "💜", group: "pilotage", tier: "full" },

  // — Travail
  { id: "intentions", label: "Intentions", icon: "📋", group: "travail", tier: "free" },
  { id: "todos",      label: "Todos",      icon: "✅", group: "travail", tier: "free" },
  { id: "projects",   label: "Projects",   icon: "📦", group: "travail", tier: "free" },
  { id: "backlog",    label: "Backlog",    icon: "🔭", group: "travail", tier: "free" },
  { id: "workflows",  label: "Workflows",  icon: "⚙️", group: "travail", tier: "pro" },
  { id: "workspace",  label: "Workspace",  icon: "🗂️", group: "travail", tier: "pro" },
  { id: "handoffs",   label: "Handoffs",   icon: "🤝", group: "travail", tier: "full" },

  // — Systeme
  { id: "overview",  label: "Overview",  icon: "📊", group: "systeme", tier: "pro" },
  { id: "docs",      label: "Guide",          icon: "📖", group: "systeme", tier: "free" },
  { id: "agents",    label: "Agents",         icon: "🧠", group: "systeme", tier: "free" },
  { id: "wiki",      label: "Wiki (technique)", icon: "📚", group: "systeme", tier: "free" },
  { id: "adrs",      label: "ADR",            icon: "📋", group: "systeme", tier: "full" },
];

/** Group order for sidebar rendering */
const GROUP_ORDER: ViewGroup[] = ["brain", "pilotage", "travail", "systeme"];

const GROUP_LABELS: Record<ViewGroup, string> = {
  brain: "Brain",
  pilotage: "Pilotage",
  travail: "Travail",
  systeme: "Systeme",
};

const TIER_RANK: Record<Tier, number> = { free: 0, featured: 1, pro: 2, full: 3 };

/** Returns ALL views grouped and ordered, with a `locked` flag per view */
export function getViewsByGroup(activeTier: Tier = "free"): { group: ViewGroup; label: string; views: (ViewEntry & { locked: boolean })[] }[] {
  const rank = TIER_RANK[activeTier] ?? 0;

  return GROUP_ORDER
    .map((g) => ({
      group: g,
      label: GROUP_LABELS[g],
      views: VIEW_CATALOG
        .filter((v) => v.group === g)
        .map((v) => ({ ...v, locked: (TIER_RANK[v.tier] ?? 0) > rank })),
    }))
    .filter((g) => g.views.length > 0);
}

/** Label map for breadcrumb back-navigation */
export function getViewLabel(id: string): string {
  return VIEW_CATALOG.find((v) => v.id === id)?.label ?? "Hub";
}

/** Tier badge color */
export function tierColor(tier: Tier): string {
  switch (tier) {
    case "free": return "var(--accent-green, #4ade80)";
    case "featured": return "var(--accent-blue, #60a5fa)";
    case "pro": return "var(--accent-orange, #fb923c)";
    case "full": return "var(--accent-violet, #a78bfa)";
    default: return "var(--text-muted)";
  }
}
