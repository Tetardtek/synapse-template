import { invoke } from "@tauri-apps/api/core";
import {
  isPermissionGranted,
  sendNotification,
} from "@tauri-apps/plugin-notification";

interface BrainAlert {
  id: string;
  category: string;
  title: string;
  body: string;
  severity: string;
}

interface Settings {
  notifications: {
    enabled: boolean;
    poll_interval_sec: number;
    claim_stale: { enabled: boolean };
    intention_stale: { enabled: boolean };
    engine_down: { enabled: boolean };
    session_duration: { enabled: boolean };
    ratio_alert: { enabled: boolean };
  };
}

// Track already-sent alerts to avoid spam
const sentAlerts = new Set<string>();
let pollTimer: ReturnType<typeof setInterval> | null = null;

export async function startPolling(brainPath: string) {
  stopPolling();

  const settings: Settings = await invoke("load_settings");
  if (!settings.notifications.enabled) return;

  const intervalMs = (settings.notifications.poll_interval_sec || 300) * 1000;

  // Initial check
  await checkAndNotify(brainPath, settings);

  // Periodic polling
  pollTimer = setInterval(() => checkAndNotify(brainPath, settings), intervalMs);
}

export function stopPolling() {
  if (pollTimer) {
    clearInterval(pollTimer);
    pollTimer = null;
  }
}

async function checkAndNotify(brainPath: string, settings: Settings) {
  const permitted = await isPermissionGranted();
  if (!permitted) return;

  try {
    const alerts: BrainAlert[] = await invoke("check_alerts", { brainPath });

    // Map alert categories to settings keys — unknown categories pass through
    const CATEGORY_SETTINGS: Record<string, keyof Settings["notifications"]> = {
      claim: "claim_stale",
      intention: "intention_stale",
      service: "engine_down",
    };

    for (const alert of alerts) {
      // Filter by settings if category has a toggle, otherwise show it
      const settingKey = CATEGORY_SETTINGS[alert.category];
      if (settingKey) {
        const config = settings.notifications[settingKey];
        if (typeof config === "object" && "enabled" in config && !config.enabled) continue;
      }

      // Don't re-send
      if (sentAlerts.has(alert.id)) continue;

      sendNotification({
        title: `Synapse — ${alert.title}`,
        body: alert.body,
      });
      sentAlerts.add(alert.id);
    }
  } catch (e) {
    console.error("Notification poll error:", e);
  }
}

// Clear sent cache periodically (every hour)
setInterval(() => sentAlerts.clear(), 3600000);
