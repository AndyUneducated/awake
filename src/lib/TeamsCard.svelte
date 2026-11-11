<script lang="ts">
  import Segmented from "./Segmented.svelte";
  import ScheduleEditor from "./ScheduleEditor.svelte";
  import { requestAccessibility, type Settings, type Status } from "./api";

  type Choice = "off" | "schedule" | "always";

  let {
    settings = $bindable(),
    status,
    platform,
    commit,
  }: { settings: Settings; status: Status; platform: "macos" | "windows"; commit: () => void } = $props();

  const choice = $derived<Choice>(settings.teams.enabled ? settings.teams.mode : "off");

  function choose(v: Choice) {
    settings.teams.enabled = v !== "off";
    if (v !== "off") settings.teams.mode = v;
    commit();
  }
</script>

<div class="card">
  <div class="row">
    <div class="grow title">Keep Teams Online</div>
    <div class="choice">
      <Segmented
        small
        value={choice}
        options={[
          { value: "off", label: "Off" },
          { value: "schedule", label: "Scheduled" },
          { value: "always", label: "Always" },
        ] as { value: Choice; label: string }[]}
        onchange={choose}
      />
    </div>
  </div>

  {#if settings.teams.enabled && platform === "macos" && status.accessibility === false}
    <div class="notice hint">
      <div class="grow">Allow Awake in Accessibility so Teams sees activity reliably.</div>
      <button class="btn" onclick={requestAccessibility}>Allow…</button>
    </div>
  {/if}

  {#if choice === "schedule"}
    {#if status.teams === "waiting"}
      <div class="notice waiting">
        <span class="dot"></span>
        {status.nextStart ? `Outside schedule · next ${status.nextStart}` : "No blocks scheduled"}
      </div>
    {/if}
    <ScheduleEditor bind:settings {commit} />
  {/if}
</div>

<style>
  .choice {
    flex: none;
  }
  .title {
    white-space: nowrap;
  }
  /* Inset pills under the header; stacked notices keep an 8px gap. */
  .notice {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0 12px 8px;
    padding: 6px 10px;
    border-radius: 8px;
    background: var(--amber-soft);
    font-size: 12.5px;
    line-height: 1.35;
  }
  .hint {
    color: var(--muted);
  }
  .hint .btn {
    flex: none;
  }
  .waiting {
    color: var(--amber);
    font-weight: 500;
  }
  .dot {
    flex: none;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: var(--amber);
  }
</style>
