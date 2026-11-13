<script lang="ts">
  import Cup from "./Cup.svelte";
  import Segmented from "./Segmented.svelte";
  import ScheduleEditor from "./ScheduleEditor.svelte";
  import { formatInterval, requestAccessibility, type Mode, type Pace, type Settings, type Status } from "./api";

  type Choice = "off" | Mode;

  let { settings = $bindable(), status, commit }: { settings: Settings; status: Status; commit: () => void } = $props();

  const choice = $derived<Choice>(settings.enabled ? settings.mode : "off");
  const summary = $derived.by(() => {
    switch (status.state) {
      case "off":
        return "Your computer sleeps and locks as usual";
      case "waiting":
        return status.nextStart ? `Waiting · next ${status.nextStart}` : "Nothing scheduled";
      case "active":
        if (status.engaged) return "Covering for you while you're away";
        return status.endsAt ? `On until ${status.endsAt}` : "On";
    }
  });
  const every = $derived(
    settings.pace === "steady"
      ? `Every ${formatInterval(settings.steadySecs)} idle`
      : `Every ${formatInterval(settings.randomMinSecs)} – ${formatInterval(settings.randomMaxSecs)} idle`,
  );

  function choose(v: Choice) {
    settings.enabled = v !== "off";
    if (v !== "off") settings.mode = v;
    commit();
  }
</script>

<section class="card" class:on={status.state === "active"}>
  <div class="row head">
    <Cup state={status.state} brewing={status.engaged} size={34} />
    <div class="grow">
      <div class="title">Stay Active</div>
      <div class="sub" class:waiting={status.state === "waiting"}>{summary}</div>
    </div>
  </div>
  <div class="mode">
    <Segmented
      value={choice}
      options={[
        { value: "off", label: "Off" },
        { value: "scheduled", label: "Scheduled" },
        { value: "always", label: "Always" },
      ] as { value: Choice; label: string }[]}
      onchange={choose}
    />
  </div>

  {#if settings.enabled}
    {#if status.accessibility === false}
      <div class="notice">
        <div class="grow">Allow Accessibility so Awake can simulate input. Until then it only prevents sleep.</div>
        <button class="btn" onclick={requestAccessibility}>Allow…</button>
      </div>
    {/if}

    <div class="row pace">
      <div class="grow">
        <div class="title">Pace</div>
        <div class="sub">{every}</div>
      </div>
      <Segmented
        small
        value={settings.pace}
        options={[
          { value: "steady", label: "Steady" },
          { value: "random", label: "Random" },
        ] as { value: Pace; label: string }[]}
        onchange={(v) => {
          settings.pace = v;
          commit();
        }}
      />
    </div>

    {#if settings.mode === "scheduled"}
      <ScheduleEditor bind:settings {commit} />
    {/if}

    <div class="foot">
      Prevents sleep and, once you've been idle for the interval, simulates input, so lock policies, Teams and Slack
      see you as active.
    </div>
  {/if}
</section>

<style>
  .card {
    transition: background 0.3s;
  }
  .card.on {
    background: linear-gradient(135deg, color-mix(in srgb, var(--coffee) 10%, var(--card)), var(--card) 70%);
  }
  .head {
    gap: 12px;
  }
  .waiting {
    color: var(--amber);
  }
  .mode {
    padding: 0 12px 10px;
  }
  .pace {
    border-top: 1px solid var(--border);
  }
  .notice {
    display: flex;
    align-items: center;
    gap: 8px;
    margin: 0 12px 10px;
    padding: 6px 10px;
    border-radius: 8px;
    background: var(--amber-soft);
    color: var(--muted);
    font-size: 12.5px;
    line-height: 1.35;
  }
  .notice .btn {
    flex: none;
  }
  .foot {
    padding: 8px 12px 10px;
    border-top: 1px solid var(--border);
    color: var(--muted);
    font-size: 12px;
  }
</style>
