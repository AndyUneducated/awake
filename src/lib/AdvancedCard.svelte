<script lang="ts">
  import Toggle from "./Toggle.svelte";
  import SecondsInput from "./SecondsInput.svelte";
  import { MAX_INTERVAL, MIN_INTERVAL, formatInterval, type Settings } from "./api";

  let {
    settings = $bindable(),
    platform,
    commit,
  }: { settings: Settings; platform: "macos" | "windows"; commit: () => void } = $props();

  function setRandomMin(v: number) {
    settings.randomMinSecs = v;
    settings.randomMaxSecs = Math.max(settings.randomMaxSecs, v);
    commit();
  }

  function setRandomMax(v: number) {
    settings.randomMaxSecs = v;
    settings.randomMinSecs = Math.min(settings.randomMinSecs, v);
    commit();
  }
</script>

<div class="card">
  <div class="row">
    <div class="grow">
      <div class="title">Launch at login</div>
      <div class="sub">Start quietly in the {platform === "macos" ? "menu bar" : "system tray"}</div>
    </div>
    <Toggle
      label="Launch at login"
      checked={settings.launchAtLogin}
      onchange={(v) => {
        settings.launchAtLogin = v;
        commit();
      }}
    />
  </div>
  <div class="row">
    <div class="grow">
      <div class="title">Steady interval</div>
      <div class="sub">{formatInterval(settings.steadySecs)}</div>
    </div>
    <SecondsInput
      label="Steady interval in seconds"
      value={settings.steadySecs}
      onchange={(v) => {
        settings.steadySecs = v;
        commit();
      }}
    />
  </div>
  <div class="row">
    <div class="grow">
      <div class="title">Random interval</div>
      <div class="sub">{formatInterval(settings.randomMinSecs)} – {formatInterval(settings.randomMaxSecs)}</div>
    </div>
    <SecondsInput label="Random interval minimum in seconds" value={settings.randomMinSecs} onchange={setRandomMin} />
    <span class="dash">–</span>
    <SecondsInput label="Random interval maximum in seconds" value={settings.randomMaxSecs} onchange={setRandomMax} />
  </div>
  <div class="row sub">{MIN_INTERVAL}–{MAX_INTERVAL} s. Teams shows Away after 5 min idle, so intervals stay below that.</div>
</div>

<style>
  .dash {
    margin: 0 -6px;
    color: var(--faint);
  }
</style>
