<script lang="ts">
  import { onMount } from "svelte";
  import { formatDuration, getToday, type DayStats } from "./api";

  let today = $state<DayStats | null>(null);

  onMount(() => {
    const refresh = async () => (today = await getToday());
    refresh();
    const timer = setInterval(refresh, 10_000);
    return () => clearInterval(timer);
  });
</script>

<div class="card">
  <div class="row line">
    <span class="grow">Kept awake today</span><span class="value">{formatDuration(today?.awakeSecs ?? 0)}</span>
  </div>
  <div class="row line">
    <span class="grow">Teams covered while away</span><span class="value">{formatDuration(today?.onlineSecs ?? 0)}</span>
  </div>
  <div class="row line">
    <span class="grow">Nudges sent</span><span class="value">{today?.nudges ?? 0}</span>
  </div>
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
