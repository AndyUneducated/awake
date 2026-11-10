<script lang="ts">
  import { toHHMM } from "./api";

  let {
    minutes,
    isEnd = false,
    label,
    invalid = false,
    onchange,
  }: { minutes: number; isEnd?: boolean; label: string; invalid?: boolean; onchange: (m: number) => void } =
    $props();

  /** Accepts "9", "930", "0930", "9:30", "18.00"; end times of 00:00 or 24:00 mean midnight. */
  function parse(raw: string): number | null {
    const text = raw.trim().replace(/[.\s]/g, ":");
    const match = text.includes(":") ? text.match(/^(\d{1,2}):(\d{1,2})$/) : text.match(/^(\d{1,2})(\d{2})?$/);
    if (!match) return null;
    const h = Number(match[1]);
    const m = Number(match[2] ?? 0);
    if (m > 59 || h > 24 || (h === 24 && m > 0)) return null;
    const total = h * 60 + m;
    if (isEnd && total === 0) return 1440;
    if (!isEnd && total === 1440) return null;
    return total;
  }

  function commit(e: Event & { currentTarget: HTMLInputElement }) {
    const parsed = parse(e.currentTarget.value);
    if (parsed === null || parsed === minutes) {
      e.currentTarget.value = toHHMM(minutes);
      return;
    }
    onchange(parsed);
  }
</script>

<input
  type="text"
  inputmode="numeric"
  maxlength="5"
  spellcheck="false"
  aria-label={label}
  class:invalid
  value={toHHMM(minutes)}
  onchange={commit}
  onfocus={(e) => e.currentTarget.select()}
  onkeydown={(e) => e.key === "Enter" && e.currentTarget.blur()}
/>

<style>
  input {
    width: 54px;
    padding: 4px 0;
    border: 1px solid var(--border);
    border-radius: 7px;
    background: var(--inset);
    font-size: 13.5px;
    font-variant-numeric: tabular-nums;
    text-align: center;
    user-select: text;
    cursor: text;
  }
  input:focus {
    outline: none;
    border-color: var(--accent);
    background: var(--card);
  }
  input.invalid {
    border-color: var(--danger);
    color: var(--danger);
  }
</style>
