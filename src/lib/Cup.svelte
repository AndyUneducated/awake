<script lang="ts">
  import type { TeamsState } from "./api";

  let {
    on,
    brewing = false,
    teams,
    size = 40,
  }: { on: boolean; brewing?: boolean; teams: TeamsState; size?: number } = $props();

  const BODY = "M5 12H21V18.5A6.5 6.5 0 0 1 14.5 25H11.5A6.5 6.5 0 0 1 5 18.5Z";
  const dot = $derived(teams === "off" ? null : teams === "online" ? "var(--accent)" : "var(--amber)");
  const filled = $derived(on || brewing);
</script>

<svg width={size} height={size} viewBox="0 0 32 32" aria-hidden="true" class:on={filled} class:brewing>
  <defs>
    <mask id="cup-mask">
      <rect width="32" height="32" fill="#fff" />
      {#if dot}<circle cx="26" cy="26" r="6.6" fill="#000" />{/if}
    </mask>
    <clipPath id="cup-inside"><path d={BODY} /></clipPath>
  </defs>
  <g mask="url(#cup-mask)">
    {#if filled}
      <g clip-path="url(#cup-inside)">
        {#if brewing}
          <path
            class="wave"
            d="M-16 14.5Q-12 12.5 -8 14.5T0 14.5T8 14.5T16 14.5T24 14.5T32 14.5V32H-16Z"
            fill="currentColor"
          />
        {:else}
          <rect x="0" y="11" width="32" height="21" fill="currentColor" />
        {/if}
      </g>
    {/if}
    <path d={BODY} fill="none" stroke="currentColor" stroke-width="2.2" stroke-linejoin="round" />
    <path d="M21 14H23A3 3 0 0 1 23 20H21" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" />
    {#if brewing}
      {#each [8.5, 13, 17.5] as x, i (x)}
        <path
          class="wisp"
          style:animation-delay="{i * 0.6}s"
          d="M{x} 9C{x - 1.2} 7.5 {x + 1.2} 6 {x} 4"
          fill="none"
          stroke="currentColor"
          stroke-width="1.7"
          stroke-linecap="round"
        />
      {/each}
    {:else if on}
      <path
        class="steam"
        d="M10 3.5C8.8 5 11.2 6.5 10 8M15 3.5C13.8 5 16.2 6.5 15 8"
        fill="none"
        stroke="currentColor"
        stroke-width="1.9"
        stroke-linecap="round"
      />
    {/if}
  </g>
  {#if dot}<circle cx="26" cy="26" r="4.8" fill={dot} />{/if}
</svg>

<style>
  svg {
    color: var(--faint);
    overflow: visible;
    transition: color 0.25s;
  }
  svg.on {
    color: var(--coffee);
  }
  .steam {
    opacity: 0.75;
  }
  .wave {
    animation: slosh 2.4s linear infinite;
  }
  .wisp {
    opacity: 0;
    animation: rise 1.8s ease-out infinite;
  }
  @keyframes slosh {
    from {
      transform: translateX(0);
    }
    to {
      transform: translateX(16px);
    }
  }
  @keyframes rise {
    0% {
      opacity: 0;
      transform: translateY(2.5px);
    }
    35% {
      opacity: 0.9;
    }
    100% {
      opacity: 0;
      transform: translateY(-3px);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .wave,
    .wisp {
      animation: none;
      opacity: 0.75;
    }
  }
</style>
