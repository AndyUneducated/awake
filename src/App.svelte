<script lang="ts">
  import { onMount } from "svelte";
  import Toggle from "./lib/Toggle.svelte";
  import Cup from "./lib/Cup.svelte";
  import TeamsCard from "./lib/TeamsCard.svelte";
  import AdvancedCard from "./lib/AdvancedCard.svelte";
  import TodayCard from "./lib/TodayCard.svelte";
  import {
    getSnapshot,
    onSettings,
    onStatus,
    updateSettings,
    type Block,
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
      // Only Keep Awake can change outside this window (tray click).
      onSettings((s) => {
        if (settings) settings.keepAwake = s.keepAwake;
      }),
    ];
    return () => unlisten.forEach((p) => p.then((off) => off()));
  });

  /** Debounced save; blocks still being edited into a valid range are held back. */
  function commit() {
    clearTimeout(saveTimer);
    saveTimer = setTimeout(() => {
      if (!settings) return;
      const next = $state.snapshot(settings) as Settings;
      const valid = (blocks: Block[]) => blocks.filter((b) => b.start < b.end);
      next.teams.schedule = { weekdays: valid(next.teams.schedule.weekdays), weekend: valid(next.teams.schedule.weekend) };
      updateSettings(next);
    }, 250);
  }
</script>

{#if settings && status}
  <main>
    <section class="card hero" class:on={settings.keepAwake || status.engaged}>
      <Cup on={settings.keepAwake} brewing={status.engaged} teams={status.teams} size={34} />
      <Toggle
        size="lg"
        label="Keep Awake"
        checked={settings.keepAwake}
        onchange={(v) => {
          settings!.keepAwake = v;
          commit();
        }}
      />
    </section>

    <div class="content">
      <TeamsCard bind:settings {status} {platform} {commit} />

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
  .hero {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 6px 12px;
    transition: background 0.3s;
  }
  .hero.on {
    background: linear-gradient(135deg, color-mix(in srgb, var(--coffee) 10%, var(--card)), var(--card) 70%);
  }
  .content {
    flex: 1;
    overflow-y: auto;
    margin: 0 -10px;
    padding: 0 10px 10px;
  }
</style>
