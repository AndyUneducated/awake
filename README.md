# Awake

A tiny menu bar / system tray app for macOS and Windows that keeps your computer awake (like Caffeine) and can keep Microsoft Teams showing you as **Available** while you're away.

## Features

- **Keep Awake** — click the menu bar / tray icon to toggle. Blocks sleep, screen-off and auto-lock by sending a harmless F15 keypress (Windows) or a user-activity assertion (macOS) every 59 s.
- **Keep Teams Online** (in Settings) — runs independently of Keep Awake:
  - *Always* or *Scheduled* (separate blocks for Weekdays and Weekend, several per day).
  - Each block is *Steady* (fixed interval, default 4 min) or *Random* (1–4 min) pacing.
  - Pauses automatically while you're actually using the computer.
- **Activity** — today's totals, a 7‑day chart and an event log (kept 7 days, stored locally).
- Launch at login (on by default). Quitting the app stops everything, schedules included.

Tray icon: empty cup = off, filled cup = Keep Awake on. A dot shows Teams: green = kept online, amber = outside schedule. In the Settings window the cup starts brewing while you're away and Awake is doing the work.

## Install (unsigned builds)

Download from the latest GitHub Release.

- **macOS**: open the `.dmg`, drag Awake to Applications, then run `xattr -cr /Applications/Awake.app` once (or right‑click → Open). For the most reliable Teams status, grant Accessibility when prompted in Settings.
- **Windows**: run the `-setup.exe`; on the SmartScreen prompt choose *More info → Run anyway*.

## Develop

Requires Node 20+ and Rust stable (plus MSVC Build Tools on Windows, Xcode CLT on macOS).

```sh
npm install
npm run tauri dev      # run
cd src-tauri && cargo test
npm run icons          # regenerate tray + app icons from scripts/gen-icons.mjs
```

Release: push a tag like `v0.1.0`; GitHub Actions builds the macOS universal `.dmg` and the Windows installer into a draft release.

## Limitations

Nothing can keep Teams online while the laptop lid is closed, the system is asleep, or the screen is already locked.
