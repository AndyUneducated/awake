<script lang="ts">
  import "../app.css";
  import { onMount } from "svelte";
  import Toggle from "$lib/Toggle.svelte";
  import Segmented from "$lib/Segmented.svelte";
  import Cup from "$lib/Cup.svelte";
  import GeneralTab from "$lib/GeneralTab.svelte";
  import ScheduleTab from "$lib/ScheduleTab.svelte";
  import ActivityTab from "$lib/ActivityTab.svelte";
  import {
    getSnapshot,
    onSettings,
    onStatus,
    updateSettings,
    type Block,
    type Settings,
    type Status,
  } from "$lib/api";

  type Tab = "general" | "schedule" | "activity";

  let settings = $state<Settings | null>(null);
  let status = $state<Status | null>(null);
  let platform = $state<"macos" | "windows">("windows");
  let tab = $state<Tab>("general");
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

  const awakeSub = $derived.by(() => {
    if (status?.engaged) return "Brewing… covering for you while you're away";
    if (settings?.keepAwake) return "Sleep, screen-off and auto-lock are blocked";
    return `Click the ${platform === "macos" ? "menu bar" : "tray"} icon to toggle anytime`;
  });
</script>

{#if settings && status}
  <main>
    <section class="card hero" class:on={settings.keepAwake || status.engaged}>
      <Cup on={settings.keepAwake} brewing={status.engaged} teams={status.teams} size={46} />
      <div class="grow">
        <div class="hero-title">Keep Awake</div>
        <div class="sub">{awakeSub}</div>
      </div>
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

    <nav>
      <Segmented
        value={tab}
        options={[
          { value: "general", label: "General" },
          { value: "schedule", label: "Schedule" },
          { value: "activity", label: "Activity" },
        ] as { value: Tab; label: string }[]}
        onchange={(v) => (tab = v)}
      />
    </nav>

    <div class="content">
      {#if tab === "general"}
        <GeneralTab bind:settings {status} {platform} {commit} openSchedule={() => (tab = "schedule")} />
      {:else if tab === "schedule"}
        <ScheduleTab bind:settings {commit} />
      {:else}
        <ActivityTab />
      {/if}
    </div>
  </main>
{/if}

<style>
  main {
    display: flex;
    flex-direction: column;
    height: 100vh;
    padding: 16px 16px 0;
  }
  .hero {
    display: flex;
    align-items: center;
    gap: 14px;
    padding: 16px;
    transition: background 0.3s;
  }
  .hero.on {
    background: linear-gradient(135deg, color-mix(in srgb, var(--coffee) 10%, var(--card)), var(--card) 70%);
  }
  .hero-title {
    font-size: 17px;
    font-weight: 650;
  }
  nav {
    margin-top: 14px;
  }
  .content {
    flex: 1;
    overflow-y: auto;
    margin: 0 -16px;
    padding: 0 16px 16px;
  }
</style>
