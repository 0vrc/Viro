import type { Category } from "./generated/Category";
import type { Impact } from "./generated/Impact";
import type { Restart } from "./generated/Restart";
import type { Risk } from "./generated/Risk";
import type { Tab } from "./generated/Tab";
import type { Tier } from "./generated/Tier";

export const CATEGORY: Record<Category, string> = {
  gaming: "Gaming",
  power: "Power",
  input: "Input",
  network: "Network",
  interface: "Interface",
  privacy: "Privacy",
  services: "Services",
  system: "System",
  updates: "Updates",
};

export const CATEGORIES = Object.keys(CATEGORY) as Category[];

/** The four places Windows keeps settings, and the Windows tool for each. */
export const TAB: Record<Tab, { name: string; note: string; tool: string }> = {
  windows: {
    name: "Windows",
    note: "Settings that Windows, a power plan or a device has its own switch for.",
    tool: "Windows Settings",
  },
  registry: {
    name: "Registry",
    note: "Settings without a switch in Windows. Only the registry holds them.",
    tool: "Registry Editor",
  },
  policy: {
    name: "Group Policy",
    note: "Rules for the whole PC. Windows then says your organization manages the setting.",
    tool: "Policy Editor",
  },
  services: {
    name: "Services",
    note: "When background services start. Manual means only when something asks for one.",
    tool: "Services",
  },
};

export const TABS = Object.keys(TAB) as Tab[];

export const TIER: Record<Tier, { name: string; meaning: string }> = {
  recommended: { name: "Recommended", meaning: "Helps most people and has no real downside." },
  optional: { name: "Optional", meaning: "A matter of taste, or useful on some PCs." },
  advanced: { name: "Advanced", meaning: "Has a real cost. Read the downside first." },
  experimental: { name: "Experimental", meaning: "May do nothing. Measure before you keep it." },
};

export const IMPACT: Record<Impact, string> = {
  fps: "Frame rate",
  latency: "Latency",
  background: "Background load",
  none: "No performance effect",
};

export const RISK: Record<Risk, string> = {
  low: "Low",
  moderate: "Moderate",
  high: "High",
};

export const RESTART: Record<Restart, string> = {
  none: "Takes effect at once",
  explorer: "Needs Explorer to restart",
  signOut: "Needs you to sign in again",
  reboot: "Needs a Windows restart",
};

/** Windows counts in steps of 1,024, so VIRO shows the same numbers. */
export function bytes(number: number): string {
  const units = ["bytes", "KB", "MB", "GB", "TB"];
  const step = number < 1 ? 0 : Math.min(4, Math.floor(Math.log2(number) / 10));
  const value = number / 1024 ** step;
  const digits = step < 2 || value >= 10 ? 0 : 1;
  return `${value.toFixed(digits)} ${units[step] ?? "bytes"}`;
}

export function count(number: number, one: string, many = `${one}s`): string {
  return `${number.toLocaleString("en")} ${number === 1 ? one : many}`;
}

const WHEN = new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" });

export function when(milliseconds: number): string {
  return WHEN.format(new Date(milliseconds));
}
