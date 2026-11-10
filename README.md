<p align="center"><img src="app-icon.png" width="96" alt="Awake icon"></p>

<h1 align="center">Awake</h1>

<p align="center">A tiny menu bar / tray app that keeps your computer awake (like Caffeine) and keeps Microsoft Teams showing <b>Available</b> while you're away.</p>

<p align="center">
  <a href="https://github.com/AndyUneducated/awake/actions/workflows/release.yml"><img src="https://github.com/AndyUneducated/awake/actions/workflows/release.yml/badge.svg" alt="Build"></a>
  <img src="https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=white" alt="Tauri 2">
  <img src="https://img.shields.io/badge/Rust-2024-000000?logo=rust&logoColor=white" alt="Rust 2024">
  <img src="https://img.shields.io/badge/Svelte-5-FF3E00?logo=svelte&logoColor=white" alt="Svelte 5">
  <img src="https://img.shields.io/badge/TypeScript-6-3178C6?logo=typescript&logoColor=white" alt="TypeScript 6">
  <img src="https://img.shields.io/badge/Vite-8-646CFF?logo=vite&logoColor=white" alt="Vite 8">
  <br>
  <img src="https://img.shields.io/badge/macOS-26%2B%20Apple%20Silicon-000000?logo=apple&logoColor=white" alt="macOS 26+ Apple Silicon">
  <img src="https://img.shields.io/badge/Windows-11-0078D4?logo=windows11&logoColor=white" alt="Windows 11">
</p>

## Features

- **Keep Awake**: click the menu bar / tray icon. Blocks sleep, screen-off and auto-lock.
- **Keep Teams Online**: `Off` / `Scheduled` / `Always`, independent of Keep Awake.
  - Schedules have separate **Weekdays** and **Weekend** blocks, several per day.
  - Each block is **Steady** (fixed interval, default 4 min) or **Random** (1–4 min).
- **Out of your way**: no nudges while you're using the computer; the in-app cup starts brewing when Awake takes over.
- Today's totals in a collapsible log. Launch at login (on by default). Quitting stops everything, schedules included.

| Windows tray | macOS menu bar | Meaning |
|---|---|---|
| Empty cup | Cup outline | Keep Awake off |
| Filled cup | Cup with steam | Keep Awake on |
| Green dot | Solid dot | Teams kept online |
| Amber dot | Hollow ring | Outside the Teams schedule |

On macOS the icon is a template image, so the menu bar tints it white or black to match your wallpaper, and Awake stays out of the Dock.

## Install

Download the latest build from **[Releases](https://github.com/AndyUneducated/awake/releases/latest)**.

- **macOS**: open `Awake_*_aarch64.dmg` and drag Awake to Applications. The app isn't notarized, so on first launch run `xattr -cr /Applications/Awake.app` (or allow it in *System Settings → Privacy & Security → Open Anyway*). For the most reliable Teams status, click **Allow…** in Awake to grant Accessibility.
- **Windows**: run `Awake_*_x64-setup.exe`. On the SmartScreen prompt choose *More info → Run anyway*.

## How it works

```mermaid
flowchart LR
  subgraph UI["Svelte 5 UI (WebView)"]
    W[Settings window]
  end
  subgraph Core["Rust core (Tauri 2)"]
    T[Tray icon & menu]
    E["Engine thread<br/>1 s tick"]
    S[(settings.json)]
    A[(activity.json)]
    SC[Schedule]
  end
  subgraph OS["Platform layer"]
    WIN["Windows<br/>SendInput F15 · SetThreadExecutionState · GetLastInputInfo"]
    MAC["macOS<br/>IOPMAssertion · DeclareUserActivity · CGEvent"]
  end
  IDLE{{"System idle timer"}}
  TEAMS[Teams presence & lock screen]

  W <-- "commands / events" --> E
  T -- "toggle Keep Awake" --> E
  E -- status --> T
  E <--> S
  E --> A
  E --> SC
  E --> WIN & MAC
  WIN & MAC --> IDLE --> TEAMS
```

Every second the engine decides whether to act, and nudges only when the idle time reaches the current interval:

```mermaid
flowchart TD
  tick([tick]) --> want{"Keep Awake on<br/>or inside a Teams block?"}
  want -- no --> release[Release power assertion] --> tick
  want -- yes --> hold[Hold power assertion] --> idle{"Idle ≥ interval?<br/>59 s Keep Awake · 4 min steady · 1–4 min random"}
  idle -- "no (you're active)" --> tick
  idle -- yes --> nudge["Nudge: F15 / user-activity"] --> brew[Status: brewing] --> tick
```

## Project layout

```
src/                  Svelte UI (App.svelte, lib/*)
src-tauri/src/
  engine.rs           control loop, status, cadence
  schedule.rs         weekday/weekend blocks
  settings.rs         persisted settings
  activity.rs         daily totals
  tray.rs             tray icon, menu, click-to-toggle
  platform/           windows.rs · macos.rs
scripts/gen-icons.mjs tray + app icon generator
```

## Develop

Requires Node 24 and Rust stable (MSVC Build Tools on Windows, Xcode CLT on macOS).

```sh
npm install
npm run tauri dev
cd src-tauri && cargo test
npm run icons      # regenerate tray + app icons
```

Push a tag like `v0.2.0` and GitHub Actions publishes a Release with the macOS and Windows installers.

## Limitations

Nothing keeps Teams online while the lid is closed, the system is asleep, or the screen is already locked.
