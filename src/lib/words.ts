import type { Category } from "./generated/Category";
import type { Impact } from "./generated/Impact";
import type { Restart } from "./generated/Restart";
import type { Risk } from "./generated/Risk";
import type { Tier } from "./generated/Tier";

export const CATEGORY: Record<Category, string> = {
  gaming: "Gaming",
  power: "Power",
  input: "Input",
  network: "Network",
  interface: "Interface",
  privacy: "Privacy",
  services: "Services",
  updates: "Updates",
};

export const CATEGORIES = Object.keys(CATEGORY) as Category[];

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

export function count(number: number, one: string, many = `${one}s`): string {
  return `${String(number)} ${number === 1 ? one : many}`;
}

const WHEN = new Intl.DateTimeFormat(undefined, { dateStyle: "medium", timeStyle: "short" });

export function when(milliseconds: number): string {
  return WHEN.format(new Date(milliseconds));
}
