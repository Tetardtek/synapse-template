<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import Welcome from "./components/Welcome.svelte";
  import Dashboard from "./components/Dashboard.svelte";
  import type { BrainProfile } from "./lib/profiles";
  import { registerShortcuts, unregisterAll, toggleWindow } from "./lib/shortcuts";

  let activeProfile: BrainProfile | null = $state(null);
  let connected = $state(false);

  onMount(() => {
    registerShortcuts({
      "toggle-app": toggleWindow,
      "quick-todo": () => {
        // Focus the app and trigger quick capture
        toggleWindow();
      },
    });

    return () => {
      unregisterAll();
    };
  });

  async function onConnect(profile: BrainProfile) {
    activeProfile = profile;

    if (profile.type === "local") {
      connected = true;
    } else {
      try {
        await invoke("mcp_handshake", { endpoint: profile.endpoint });
        connected = true;
      } catch (e) {
        console.error("MCP handshake failed:", e);
        connected = false;
      }
    }
  }

  function onDisconnect() {
    activeProfile = null;
    connected = false;
  }
</script>

<main>
  {#if connected && activeProfile}
    <Dashboard profile={activeProfile} {onDisconnect} />
  {:else}
    <Welcome {onConnect} />
  {/if}
</main>

<style>
  main {
    height: 100%;
    width: 100%;
  }
</style>
