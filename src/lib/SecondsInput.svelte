<script lang="ts">
  import { MAX_INTERVAL, MIN_INTERVAL } from "./api";

  let { value, label, onchange }: { value: number; label: string; onchange: (secs: number) => void } = $props();

  function commit(e: Event & { currentTarget: HTMLInputElement }) {
    const parsed = Number.parseInt(e.currentTarget.value, 10);
    const next = Number.isNaN(parsed) ? value : Math.min(MAX_INTERVAL, Math.max(MIN_INTERVAL, parsed));
    e.currentTarget.value = String(next);
    if (next !== value) onchange(next);
  }
</script>

<label class="field">
  <input
    type="text"
    inputmode="numeric"
    maxlength="3"
    spellcheck="false"
    aria-label={label}
    class="num-input"
    {value}
    onchange={commit}
    onfocus={(e) => e.currentTarget.select()}
    onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()}
  />
  <span>sec</span>
</label>

<style>
  .field {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    color: var(--muted);
    font-size: 12.5px;
  }
  input {
    width: 52px;
  }
</style>
