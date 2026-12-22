import { create } from "zustand";
import { persist } from "zustand/middleware";
import { ipc } from "./ipc";

/** What can be picked. The first of each is the default. */
export const OPTIONS = {
  theme: ["system", "light", "dark"],
  accent: ["violet", "indigo", "blue", "teal", "green", "amber", "orange", "red", "pink", "graphite"],
  glass: ["full", "subtle", "solid"],
  motion: ["full", "reduced", "off"],
  density: ["comfortable", "compact", "spacious"],
  font: ["inter", "segoe", "archivo"],
} as const;

export const RANGES = {
  /** In pixels. */
  blur: { min: 0, max: 40, step: 4, initial: 24 },
  /** In percent. */
  text: { min: 90, max: 125, step: 5, initial: 100 },
} as const;

export type Appearance = { [Key in keyof typeof OPTIONS]: (typeof OPTIONS)[Key][number] } & {
  [Key in keyof typeof RANGES]: number;
};

/** A saved value that is no longer offered becomes the default. The others stay. */
export function parseAppearance(saved: unknown): Appearance {
  const values = { ...(saved as Record<string, unknown> | null) };
  const picks = Object.entries(OPTIONS).map(([key, offered]) => [
    key,
    offered.find((option) => option === values[key]) ?? offered[0],
  ]);
  const numbers = Object.entries(RANGES).map(([key, { min, max, initial }]) => {
    const value = values[key];
    return [key, typeof value === "number" && value >= min && value <= max ? value : initial];
  });
  return Object.fromEntries([...picks, ...numbers]) as Appearance;
}

interface Store extends Appearance {
  change: (change: Partial<Appearance>) => void;
  reset: () => void;
}

/**
 * How VIRO looks. It has a place of its own on this PC, so nothing here can
 * ever cost someone a profile they saved.
 */
export const useAppearance = create<Store>()(
  persist(
    (set) => ({
      ...parseAppearance(null),
      change: (change) => { set(change); },
      reset: () => { set(parseAppearance(null)); },
    }),
    { name: "viro-appearance", version: 1, merge: (saved, now) => ({ ...now, ...parseAppearance(saved) }) },
  ),
);

declare global {
  interface Window {
    /** Set by the window before the page loads. Only Windows 11 has glass. */
    __VIRO_GLASS__?: boolean;
  }
}

/** Everything goes on the root element, and `tokens.css` does the rest. */
function draw({ blur, text, glass, ...picks }: Appearance) {
  const root = document.documentElement;
  const { theme, accent, motion, density, font } = picks;
  Object.assign(root.dataset, { theme, accent, motion, density, font });
  // Without blur the text under a see-through panel would stay sharp.
  root.dataset["glass"] = glass === "solid" || blur === 0 ? "off" : glass;
  root.toggleAttribute("data-solid", glass === "solid" || window.__VIRO_GLASS__ !== true);
  root.style.setProperty("--blur", `${String(blur)}px`);
  root.style.setProperty("--text-size", `${String(text)}%`);
}

/** Draws the saved look before the first paint, and every change after that. */
export function startAppearance() {
  const contrast = window.matchMedia("(forced-colors: active)");
  const dress = () => {
    const { theme, glass } = useAppearance.getState();
    // A contrast theme draws the title bar in colours of its own. Only a window with glass leaves it alone.
    // Cosmetic only. If this fails, the window keeps the look it has.
    ipc.setWindowLook({ theme, glass: contrast.matches ? "full" : glass }).catch(() => undefined);
  };
  draw(useAppearance.getState());
  dress();
  contrast.addEventListener("change", dress);
  useAppearance.subscribe((now, before) => {
    draw(now);
    if (now.theme !== before.theme || now.glass !== before.glass) {
      dress();
    }
  });
}
