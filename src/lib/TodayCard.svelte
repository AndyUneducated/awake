<script lang="ts">
  import { onMount } from "svelte";
  import { formatDuration, getToday, type DayStats } from "./api";

  let today = $state<DayStats>({ awakeSecs: 0, onlineSecs: 0, nudges: 0 });
  const rows = $derived([
    ["Kept awake today", formatDuration(today.awakeSecs)],
    ["Teams covered while away", formatDuration(today.onlineSecs)],
    ["Nudges sent", String(today.nudges)],
  ]);

  onMount(() => {
    const refresh = async () => (today = await getToday());
    refresh();
    const timer = setInterval(refresh, 10_000);
    return () => clearInterval(timer);
  });
</script>

<div class="card">
  {#each rows as [label, value] (label)}
    <div class="row line"><span class="grow">{label}</span><span class="value">{value}</span></div>
  {/each}
</div>

<style>
  .line {
    font-size: 13px;
  }
  .value {
    color: var(--muted);
    font-variant-numeric: tabular-nums;
  }
</style>
