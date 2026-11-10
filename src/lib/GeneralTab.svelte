<script lang="ts">
  import Toggle from "./Toggle.svelte";
  import Segmented from "./Segmented.svelte";
  import SecondsInput from "./SecondsInput.svelte";
  import ScheduleEditor from "./ScheduleEditor.svelte";
  import {
    MAX_INTERVAL,
    MIN_INTERVAL,
    formatInterval,
    requestAccessibility,
    type Settings,
    type Status,
    type TeamsMode,
  } from "./api";

  let {
    settings = $bindable(),
    status,
    platform,
    commit,
  }: {
    settings: Settings;
    status: Status;
    platform: "macos" | "windows";
    commit: () => void;
  } = $props();

  let advanced = $state(false);

  function setRandomMin(v: number) {
    settings.teams.randomMinSecs = v;
    if (settings.teams.randomMaxSecs < v) settings.teams.randomMaxSecs = v;
    commit();
  }

  function setRandomMax(v: number) {
    settings.teams.randomMaxSecs = v;
    if (settings.teams.randomMinSecs > v) settings.teams.randomMinSecs = v;
    commit();
  }
</script>

<div class="section-label">Microsoft Teams</div>
<div class="card">
  <div class="row">
    <div class="grow">
      <div class="title">Keep Teams Online</div>
      <div class="sub">Keeps your status Available while you're away</div>
    </div>
    <Toggle
      label="Keep Teams Online"
      checked={settings.teams.enabled}
      onchange={(v) => {
        settings.teams.enabled = v;
        commit();
      }}
    />
  </div>

  {#if settings.teams.enabled}
    {#if platform === "macos" && status.accessibility === false}
      <div class="row hint">
        <div class="grow sub">Allow Awake in Accessibility so Teams sees activity reliably.</div>
        <button class="btn" onclick={requestAccessibility}>Allow…</button>
      </div>
    {/if}
    <div class="row">
      <div class="grow">
        <Segmented
          value={settings.teams.mode}
          options={[
            { value: "always", label: "Always" },
            { value: "schedule", label: "Scheduled" },
          ] as { value: TeamsMode; label: string }[]}
          onchange={(v) => {
            settings.teams.mode = v;
            commit();
          }}
        />
      </div>
    </div>
    {#if settings.teams.mode === "schedule"}
      {#if status.teams === "waiting"}
        <div class="waiting">
          <span class="dot"></span>
          {status.nextStart ? `Outside schedule · next block ${status.nextStart}` : "No blocks scheduled"}
        </div>
      {/if}
      <ScheduleEditor bind:settings {commit} />
    {/if}
  {/if}
</div>

<button class="section-label disclosure" onclick={() => (advanced = !advanced)} aria-expanded={advanced}>
  <span class="chevron">›</span> Advanced
</button>
{#if advanced}
  <div class="card">
    <div class="row">
      <div class="grow">
        <div class="title">Launch at login</div>
        <div class="sub">Start Awake quietly in the {platform === "macos" ? "menu bar" : "system tray"}</div>
      </div>
      <Toggle
        label="Launch at login"
        checked={settings.launchAtLogin}
        onchange={(v) => {
          settings.launchAtLogin = v;
          commit();
        }}
      />
    </div>
    <div class="row">
      <div class="grow">
        <div class="title">Steady interval</div>
        <div class="sub">{formatInterval(settings.teams.steadySecs)}</div>
      </div>
      <SecondsInput
        label="Steady interval in seconds"
        value={settings.teams.steadySecs}
        onchange={(v) => {
          settings.teams.steadySecs = v;
          commit();
        }}
      />
    </div>
    <div class="row">
      <div class="grow">
        <div class="title">Random interval</div>
        <div class="sub">
          {formatInterval(settings.teams.randomMinSecs)} – {formatInterval(settings.teams.randomMaxSecs)}
        </div>
      </div>
      <SecondsInput label="Random interval minimum in seconds" value={settings.teams.randomMinSecs} onchange={setRandomMin} />
      <span class="dash">–</span>
      <SecondsInput label="Random interval maximum in seconds" value={settings.teams.randomMaxSecs} onchange={setRandomMax} />
    </div>
    <div class="row sub">
      Between {MIN_INTERVAL} and {MAX_INTERVAL} seconds. Teams marks you Away after 5 minutes idle, so intervals stay under that.
    </div>
  </div>
{/if}

<style>
  .waiting {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0 16px 10px;
    padding: 6px 10px;
    border-radius: 8px;
    background: var(--amber-soft);
    color: var(--amber);
    font-size: 12.5px;
    font-weight: 500;
  }
  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--amber);
  }
  .hint {
    background: var(--amber-soft);
  }
  .dash {
    margin: 0 -6px;
    color: var(--faint);
  }
</style>
