export type ProfileType = "local" | "remote" | "demo";

export interface BrainProfile {
  id: string;
  name: string;
  type: ProfileType;
  endpoint: string;
  brainPath?: string;
  autoConnect: boolean;
  color: string;
}

export const DEFAULT_PROFILES: BrainProfile[] = [
  {
    id: "demo",
    name: "Brain Demo",
    type: "demo",
    endpoint: "https://brain.tetardtek.com/mcp/",
    autoConnect: false,
    color: "#716686",
  },
];

export async function loadActiveProfile(): Promise<BrainProfile | null> {
  // TODO: load from ~/.config/synapse/profiles.json via Tauri fs plugin
  return null;
}

export async function saveProfiles(
  profiles: BrainProfile[],
): Promise<void> {
  // TODO: write to ~/.config/synapse/profiles.json via Tauri fs plugin
}
