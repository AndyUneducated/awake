<script lang="ts">
  import { onMount } from "svelte";
  import { formatDuration, getActivity, type ActivityReport, type LogEntry } from "./api";

  let report = $state<ActivityReport | null>(null);
  let showLog = $state(false);

  async function refresh() {
    report = await getActivity();
  }

  onMount(() => {
    refresh();
    const timer = setInterval(refresh, 10_000);
    return () => clearInterval(timer);
  });

  const today = $derived(report?.days.at(-1));
  const scale = $derived(Math.max(3600, ...(report?.days.flatMap((d) => [d.awakeSecs, d.onlineSecs]) ?? [])));

  function weekday(date: string) {
    return new Date(`${date}T00:00`).toLocaleDateString("en-US", { weekday: "narrow" });
  }

  function dayLabel(at: string) {
    const d = new Date(at);
    const now = new Date();
    const yesterday = new Date(now.getFullYear(), now.getMonth(), now.getDate() - 1);
    if (d.toDateString() === now.toDateString()) return "Today";
    if (d.toDateString() === yesterday.toDateString()) return "Yesterday";
    return d.toLocaleDateString("en-US", { weekday: "short", month: "short", day: "numeric" });
  }

  function time(at: string) {
    return new Date(at).toLocaleTimeString("en-US", { hour: "2-digit", minute: "2-digit", hour12: false });
  }

  const groups = $derived.by(() => {
    const out: { label: string; entries: LogEntry[] }[] = [];
    for (const entry of report?.log ?? []) {
      const label = dayLabel(entry.at);
      if (out.at(-1)?.label !== label) out.push({ label, entries: [] });
      out.at(-1)!.entries.push(entry);
    }
    return out;
  });
</script>

<div class="section-label">Today</div>
<div class="tiles">
  <div class="card tile">
    <div class="num">{formatDuration(today?.awakeSecs ?? 0)}</div>
    <div class="sub">Kept awake</div>
  </div>
  <div class="card tile">
    <div class="num green">{formatDuration(today?.onlineSecs ?? 0)}</div>
    <div class="sub">Teams covered</div>
  </div>
  <div class="card tile">
    <div class="num">{today?.nudges ?? 0}</div>
    <div class="sub">Nudges</div>
  </div>
</div>

<div class="section-label">Last 7 days</div>
<div class="card chart">
  <div class="bars">
    {#each report?.days ?? [] as day (day.date)}
      <div
        class="col"
        title="{day.date}: awake {formatDuration(day.awakeSecs)}, Teams {formatDuration(day.onlineSecs)}"
      >
        <div class="pair">
          <div class="bar awake" style:height="{(day.awakeSecs / scale) * 100}%"></div>
          <div class="bar online" style:height="{(day.onlineSecs / scale) * 100}%"></div>
        </div>
        <div class="wd">{weekday(day.date)}</div>
      </div>
    {/each}
  </div>
  <div class="legend">
    <span><i class="awake"></i>Kept awake</span>
    <span><i class="online"></i>Teams covered</span>
  </div>
</div>

<button class="section-label disclosure" onclick={() => (showLog = !showLog)} aria-expanded={showLog}>
  <span class="chevron">›</span> Log
</button>
{#if showLog}
  <div class="card log">
    {#each groups as group (group.label)}
      <div class="group">{group.label}</div>
      {#each group.entries as entry, i (entry.at + i)}
        <div class="entry">
          <span class="kind {entry.kind}"></span>
          <span class="time">{time(entry.at)}</span>
          <span class="msg">{entry.message}</span>
        </div>
      {/each}
    {:else}
      <div class="entry empty">No activity yet</div>
    {/each}
  </div>
{/if}

<style>
  .tiles {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 8px;
  }
  .tile {
    padding: 12px;
  }
  .num {
    font-size: 20px;
    font-weight: 650;
    font-variant-numeric: tabular-nums;
  }
  .num.green {
    color: var(--accent);
  }
  .chart {
    padding: 14px 16px 10px;
  }
  .bars {
    display: flex;
    gap: 6px;
    height: 110px;
  }
  .col {
    flex: 1;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
  }
  .pair {
    flex: 1;
    width: 100%;
    display: flex;
    align-items: flex-end;
    justify-content: center;
    gap: 3px;
  }
  .bar {
    width: 9px;
    min-height: 2px;
    border-radius: 4px 4px 2px 2px;
    transition: height 0.4s ease;
  }
  .awake,
  .legend i.awake {
    background: var(--coffee);
  }
  .online,
  .legend i.online {
    background: var(--accent);
  }
  .wd {
    color: var(--muted);
    font-size: 11px;
  }
  .legend {
    display: flex;
    gap: 14px;
    margin-top: 10px;
    color: var(--muted);
    font-size: 12px;
  }
  .legend i {
    display: inline-block;
    width: 8px;
    height: 8px;
    border-radius: 2px;
    margin-right: 6px;
  }
  .log {
    padding: 4px 0;
    margin-bottom: 8px;
  }
  .group {
    padding: 10px 16px 4px;
    color: var(--muted);
    font-size: 11.5px;
    font-weight: 600;
  }
  .entry {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 5px 16px;
    font-size: 13px;
  }
  .empty {
    color: var(--faint);
    padding: 12px 16px;
  }
  .time {
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
  .msg {
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .kind {
    width: 7px;
    height: 7px;
    flex: none;
    border-radius: 50%;
    background: var(--faint);
  }
  .kind.awake {
    background: var(--coffee);
  }
  .kind.teams,
  .kind.presence {
    background: var(--accent);
  }
  .kind.schedule {
    background: var(--amber);
  }
</style>
