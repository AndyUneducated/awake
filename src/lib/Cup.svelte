<script lang="ts">
  import type { TeamsState } from "./api";

  let { on, teams, size = 40 }: { on: boolean; teams: TeamsState; size?: number } = $props();
  const dot = $derived(teams === "off" ? null : teams === "online" ? "var(--accent)" : "var(--amber)");
</script>

<svg width={size} height={size} viewBox="0 0 32 32" aria-hidden="true" class:on>
  <defs>
    <mask id="cup-mask">
      <rect width="32" height="32" fill="#fff" />
      {#if dot}<circle cx="26" cy="26" r="6.6" fill="#000" />{/if}
    </mask>
  </defs>
  <g mask="url(#cup-mask)">
    <path
      d="M5 12H21V18.5A6.5 6.5 0 0 1 14.5 25H11.5A6.5 6.5 0 0 1 5 18.5Z"
      fill={on ? "currentColor" : "none"}
      stroke="currentColor"
      stroke-width="2.2"
      stroke-linejoin="round"
    />
    <path d="M21 14H23A3 3 0 0 1 23 20H21" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" />
    <path
      class="steam"
      d="M10 3.5C8.8 5 11.2 6.5 10 8M15 3.5C13.8 5 16.2 6.5 15 8"
      fill="none"
      stroke="currentColor"
      stroke-width="1.9"
      stroke-linecap="round"
    />
  </g>
  {#if dot}<circle cx="26" cy="26" r="4.8" fill={dot} />{/if}
</svg>

<style>
  svg {
    color: var(--faint);
    transition: color 0.25s;
  }
  svg.on {
    color: var(--coffee);
  }
  .steam {
    opacity: 0;
    transform: translateY(2px);
    transition:
      opacity 0.3s,
      transform 0.3s;
  }
  .on .steam {
    opacity: 0.8;
    transform: none;
    animation: rise 2.4s ease-in-out infinite;
  }
  @keyframes rise {
    0%,
    100% {
      transform: translateY(0);
      opacity: 0.8;
    }
    50% {
      transform: translateY(-1px);
      opacity: 0.45;
    }
  }
</style>
