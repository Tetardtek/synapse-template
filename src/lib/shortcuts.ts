import {
  register,
  unregister,
  isRegistered,
} from "@tauri-apps/plugin-global-shortcut";
import { getCurrentWindow } from "@tauri-apps/api/window";

export interface ShortcutBinding {
  id: string;
  label: string;
  shortcut: string;
  action: () => void;
}

const defaultBindings: Omit<ShortcutBinding, "action">[] = [
  { id: "toggle-app", label: "Toggle Synapse", shortcut: "Super+Shift+S" },
  { id: "quick-todo", label: "Quick Todo", shortcut: "Super+Shift+T" },
];

let activeBindings: ShortcutBinding[] = [];

export function getDefaultBindings() {
  return defaultBindings;
}

export async function registerShortcuts(actions: Record<string, () => void>) {
  for (const binding of defaultBindings) {
    const action = actions[binding.id];
    if (!action) continue;

    try {
      const alreadyRegistered = await isRegistered(binding.shortcut);
      if (alreadyRegistered) {
        await unregister(binding.shortcut);
      }

      await register(binding.shortcut, (event) => {
        if (event.state === "Pressed") {
          action();
        }
      });

      activeBindings.push({ ...binding, action });
    } catch (e) {
      console.warn(`Failed to register ${binding.shortcut}:`, e);
    }
  }
}

export async function unregisterAll() {
  for (const binding of activeBindings) {
    try {
      await unregister(binding.shortcut);
    } catch {}
  }
  activeBindings = [];
}

export async function toggleWindow() {
  const win = getCurrentWindow();
  const visible = await win.isVisible();
  if (visible) {
    await win.hide();
  } else {
    await win.show();
    await win.setFocus();
  }
}
