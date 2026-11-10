<script lang="ts">
  import Segmented from "./Segmented.svelte";
  import TimeInput from "./TimeInput.svelte";
  import type { Block, DayGroup, Settings } from "./api";

  let { settings = $bindable(), commit }: { settings: Settings; commit: () => void } = $props();

  const GROUPS: { key: DayGroup; name: string; days: string }[] = [
    { key: "weekdays", name: "Weekdays", days: "Mon – Fri" },
    { key: "weekend", name: "Weekend", days: "Sat – Sun" },
  ];
  const PACES = [
    { value: "steady", label: "Steady" },
    { value: "random", label: "Random" },
  ] as const;

  function addBlock(group: DayGroup) {
    const blocks = settings.teams.schedule[group];
    const last = blocks.at(-1);
    const start = last ? Math.min(last.end + 30, 1380) : 9 * 60;
    const end = last ? Math.min(start + 120, 1440) : 18 * 60;
    blocks.push({ start, end, random: false });
    commit();
  }

  function removeBlock(group: DayGroup, index: number) {
    settings.teams.schedule[group].splice(index, 1);
    commit();
  }

  function setTime(block: Block, field: "start" | "end", minutes: number) {
    block[field] = minutes;
    commit();
  }
</script>

{#each GROUPS as group (group.key)}
  <div class="group">
    <div class="head">
      <span class="name">{group.name}</span>
      <span class="days">{group.days}</span>
      <button class="link small" onclick={() => addBlock(group.key)}>+ Add</button>
    </div>
    {#each settings.teams.schedule[group.key] as block, i (i)}
      <div class="block">
        <TimeInput
          minutes={block.start}
          label="{group.name} start"
          invalid={block.start >= block.end}
          onchange={(m) => setTime(block, "start", m)}
        />
        <span class="dash">–</span>
        <TimeInput
          minutes={block.end}
          isEnd
          label="{group.name} end"
          invalid={block.start >= block.end}
          onchange={(m) => setTime(block, "end", m)}
        />
        <Segmented
          small
          value={block.random ? "random" : "steady"}
          options={[...PACES]}
          onchange={(v) => {
            block.random = v === "random";
            commit();
          }}
        />
        <button class="remove" aria-label="Remove block" onclick={() => removeBlock(group.key, i)}>×</button>
      </div>
    {:else}
      <div class="block off">Off all day</div>
    {/each}
  </div>
{/each}
<div class="foot">
  <b>Steady</b> nudges at a fixed interval. <b>Random</b> varies each interval so the pattern looks natural.
</div>

<style>
  .group {
    padding: 10px 16px 8px;
    border-top: 1px solid var(--border);
  }
  .head {
    display: flex;
    align-items: baseline;
    gap: 8px;
    margin-bottom: 6px;
  }
  .name {
    font-weight: 600;
  }
  .days {
    flex: 1;
    color: var(--faint);
    font-size: 12px;
  }
  .small {
    font-size: 12.5px;
  }
  .block {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 4px 0;
  }
  .block :global(.segmented) {
    margin-left: auto;
  }
  .dash {
    color: var(--faint);
  }
  .remove {
    width: 24px;
    height: 24px;
    border: 0;
    border-radius: 50%;
    background: transparent;
    color: var(--faint);
    font-size: 17px;
    line-height: 1;
    cursor: pointer;
  }
  .remove:hover {
    background: var(--inset);
    color: var(--danger);
  }
  .off {
    color: var(--faint);
    font-size: 13px;
  }
  .foot {
    padding: 10px 16px 14px;
    border-top: 1px solid var(--border);
    color: var(--muted);
    font-size: 12px;
  }
</style>
