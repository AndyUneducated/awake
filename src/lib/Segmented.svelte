<script lang="ts" generics="T extends string">
  let {
    value,
    options,
    onchange,
    small = false,
  }: { value: T; options: { value: T; label: string }[]; onchange: (v: T) => void; small?: boolean } = $props();
</script>

<div class="segmented" class:small role="tablist">
  {#each options as opt (opt.value)}
    <button
      type="button"
      role="tab"
      aria-selected={value === opt.value}
      class:active={value === opt.value}
      onclick={() => onchange(opt.value)}>{opt.label}</button
    >
  {/each}
</div>

<style>
  .segmented {
    display: flex;
    gap: 2px;
    padding: 3px;
    border-radius: 10px;
    background: var(--inset);
  }
  button {
    flex: 1;
    border: 0;
    border-radius: 8px;
    padding: 6px 10px;
    background: transparent;
    color: var(--muted);
    font: inherit;
    font-size: 13px;
    font-weight: 500;
    cursor: pointer;
    transition:
      background 0.15s,
      color 0.15s;
  }
  .small button {
    padding: 3px 8px;
    font-size: 12px;
  }
  button.active {
    background: var(--card);
    color: var(--text);
    box-shadow: var(--shadow-sm);
  }
</style>
