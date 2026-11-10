import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";

export type TeamsMode = "always" | "schedule";
export type TeamsState = "off" | "waiting" | "online";

export interface Block {
  /** Minutes since midnight. */
  start: number;
  /** Minutes since midnight, up to 1440. */
  end: number;
  random: boolean;
}

export interface Schedule {
  weekdays: Block[];
  weekend: Block[];
}

export type DayGroup = keyof Schedule;

export interface TeamsSettings {
  enabled: boolean;
  mode: TeamsMode;
  schedule: Schedule;
  steadySecs: number;
  randomMinSecs: number;
  randomMaxSecs: number;
}

export interface Settings {
  keepAwake: boolean;
  launchAtLogin: boolean;
  teams: TeamsSettings;
}

export interface Status {
  keepAwake: boolean;
  teams: TeamsState;
  /** You're away and Awake is actively nudging. */
  engaged: boolean;
  windowEndsAt: string | null;
  nextStart: string | null;
  darkTray: boolean;
  accessibility: boolean | null;
}

export interface Snapshot {
  settings: Settings;
  status: Status;
  platform: "macos" | "windows";
}

export interface DaySummary {
  date: string;
  awakeSecs: number;
  onlineSecs: number;
  nudges: number;
}

export type LogKind = "app" | "awake" | "teams" | "schedule" | "presence";

export interface LogEntry {
  at: string;
  kind: LogKind;
  message: string;
}

export interface ActivityReport {
  days: DaySummary[];
  log: LogEntry[];
}

export const MIN_INTERVAL = 30;
export const MAX_INTERVAL = 290;

export const getSnapshot = () => invoke<Snapshot>("get_snapshot");
export const updateSettings = (settings: Settings) => invoke<Settings>("update_settings", { settings });
export const getActivity = () => invoke<ActivityReport>("get_activity");
export const requestAccessibility = () => invoke<void>("request_accessibility");

export const onStatus = (fn: (s: Status) => void): Promise<UnlistenFn> =>
  listen<Status>("status", (e) => fn(e.payload));
export const onSettings = (fn: (s: Settings) => void): Promise<UnlistenFn> =>
  listen<Settings>("settings", (e) => fn(e.payload));

export function toHHMM(minutes: number): string {
  const m = minutes % 1440;
  return `${String(Math.floor(m / 60)).padStart(2, "0")}:${String(m % 60).padStart(2, "0")}`;
}

export function formatDuration(secs: number): string {
  const total = Math.round(secs / 60);
  const h = Math.floor(total / 60);
  const m = total % 60;
  if (h === 0) return `${m}m`;
  return m === 0 ? `${h}h` : `${h}h ${m}m`;
}

export function formatInterval(secs: number): string {
  const m = Math.floor(secs / 60);
  const s = secs % 60;
  if (m === 0) return `${s}s`;
  return s === 0 ? `${m} min` : `${m} min ${s}s`;
}
