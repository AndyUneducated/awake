<script lang="ts">
  let {
    checked,
    onchange,
    label,
    size = "md",
  }: { checked: boolean; onchange: (v: boolean) => void; label: string; size?: "md" | "lg" } = $props();
</script>

<button
  type="button"
  role="switch"
  aria-checked={checked}
  aria-label={label}
  class="toggle {size}"
  class:on={checked}
  onclick={() => onchange(!checked)}
>
  <span class="knob"></span>
</button>

<style>
  .toggle {
    --w: 42px;
    --h: 24px;
    position: relative;
    flex: none;
    width: var(--w);
    height: var(--h);
    border: 0;
    border-radius: 999px;
    padding: 0;
    background: var(--track);
    cursor: pointer;
    transition: background 0.2s ease;
  }
  .toggle.lg {
    --w: 52px;
    --h: 30px;
  }
  .toggle.on {
    background: var(--accent);
  }
  .knob {
    position: absolute;
    top: 3px;
    left: 3px;
    width: calc(var(--h) - 6px);
    height: calc(var(--h) - 6px);
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.25);
    transition: transform 0.22s cubic-bezier(0.3, 0.7, 0.4, 1.2);
  }
  .on .knob {
    transform: translateX(calc(var(--w) - var(--h)));
  }
  .toggle:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
</style>
