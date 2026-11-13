<script lang="ts">
  import { onMount } from "svelte";
  import ActiveCard from "./lib/ActiveCard.svelte";
  import AdvancedCard from "./lib/AdvancedCard.svelte";
  import TodayCard from "./lib/TodayCard.svelte";
  import {
    getSnapshot,
    onSettings,
    onStatus,
    updateSettings,
    type Settings,
    type Status,
  } from "./lib/api";

  let settings = $state<Settings | null>(null);
  let status = $state<Status | null>(null);
  let platform = $state<"macos" | "windows">("windows");
  let showAdvanced = $state(false);
  let showLog = $state(false);
  let saveTimer: ReturnType<typeof setTimeout> | undefined;

  onMount(() => {
    getSnapshot().then((snap) => {
      settings = snap.settings;
      status = snap.status;
      platform = snap.platform;
    });
    const unlisten = [
      onStatus((s) => (status = s)),
      // The tray can switch Stay Active on/off and change its mode.
      onSettings((s) => {
        if (!settings) return;
        settings.enabled = s.enabled;
        settings.mode = s.mode;
      }),
    ];
    return () => unlisten.forEach((p) => p.then((off) => off()));
  });

  /** Debounced save. The backend drops blocks that are still invalid mid-edit. */
  function commit() {
    clearTimeout(saveTimer);
    saveTimer = setTimeout(() => {
      if (settings) updateSettings($state.snapshot(settings) as Settings);
    }, 250);
  }
</script>

{#if settings && status}
  <main>
    <div class="content">
      <ActiveCard bind:settings {status} {commit} />

      <button class="section-label disclosure" onclick={() => (showAdvanced = !showAdvanced)} aria-expanded={showAdvanced}>
        <span class="chevron">›</span> Advanced
      </button>
      {#if showAdvanced}
        <AdvancedCard bind:settings {platform} {commit} />
      {/if}

      <button class="section-label disclosure" onclick={() => (showLog = !showLog)} aria-expanded={showLog}>
        <span class="chevron">›</span> Log
      </button>
      {#if showLog}
        <TodayCard />
      {/if}
    </div>
  </main>
{/if}

<style>
  main {
    display: flex;
    flex-direction: column;
    gap: 8px;
    height: 100vh;
    padding: 10px 10px 0;
  }
  .content {
    flex: 1;
    overflow-y: auto;
    margin: 0 -10px;
    padding: 0 10px 10px;
  }
</style>
