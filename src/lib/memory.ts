import { create } from "zustand";
import { describeError } from "./errors";
import type { MemoryClean } from "./generated/MemoryClean";
import type { MemorySettings } from "./generated/MemorySettings";
import type { MemoryUse } from "./generated/MemoryUse";
import type { MemoryView } from "./generated/MemoryView";
import type { Shortcut } from "./generated/Shortcut";
import { ipc } from "./ipc";
import { count } from "./words";

type Change = Partial<MemorySettings>;

interface Memory {
  /** What VIRO has, with the changes that are still on their way. */
  view: MemoryView | null;
  unread: string | null;
  /** The change or the clean that failed last, and why. */
  problem: { change: Change; reason: string } | null;
  /** A clean that this page started is running. */
  busy: boolean;
  read: () => Promise<void>;
  change: (change: Change) => Promise<void>;
  clean: () => Promise<void>;
  allow: () => Promise<void>;
  /** A page that closes takes its problem with it. */
  forget: () => void;
}

/** What VIRO last said it has. */
let saved: MemorySettings | null = null;
const waiting: Change[] = [];
let queue = Promise.resolve();

/** Reads and changes take turns, so neither can overtake the other. */
function inTurn(run: () => Promise<void>): Promise<void> {
  queue = queue.then(run);
  return queue;
}

const overlaid = (settings: MemorySettings): MemorySettings =>
  waiting.reduce<MemorySettings>((all, change) => ({ ...all, ...change }), settings);

/** The Memory page and Settings change the same object, so it lives here. */
export const useMemory = create<Memory>((set, get) => {
  const fetch = async () => {
    try {
      const view = await ipc.memory();
      saved = view.settings;
      set({ view: { ...view, settings: overlaid(view.settings) }, unread: null });
    } catch (error) {
      set({ unread: describeError(error) });
    }
  };
  const show = () => {
    const { view } = get();
    if (view !== null && saved !== null) {
      set({ view: { ...view, settings: overlaid(saved) } });
    }
  };
  const act = async (run: () => Promise<unknown>) => {
    set({ problem: null });
    try {
      await run();
    } catch (error) {
      set({ problem: { change: {}, reason: describeError(error) } });
    }
    await get().read();
  };
  return {
    view: null,
    unread: null,
    problem: null,
    busy: false,
    read: () => inTurn(fetch),
    change: (change) => {
      waiting.push(change);
      set({ problem: null });
      show();
      return inTurn(async () => {
        // A clean may have switched a part off since.
        await fetch();
        if (saved === null) {
          return;
        }
        // Built on what VIRO has, so a refused change does not take the next one with it.
        const settings = { ...saved, ...change };
        try {
          await ipc.setMemorySettings(settings);
          saved = settings;
          waiting.shift();
          show();
        } catch (error) {
          waiting.shift();
          set({ problem: { change, reason: describeError(error) } });
          await fetch();
        }
      });
    },
    clean: async () => {
      set({ busy: true });
      await act(ipc.cleanMemory);
      set({ busy: false });
    },
    allow: () => act(ipc.allowMemory),
    forget: () => { set({ problem: null }); },
  };
});

/** The share that is in use. */
export function percent({ total, available }: MemoryUse): string {
  return `${String(Math.floor((Math.max(0, total - available) * 100) / Math.max(1, total)))}%`;
}

export function nothingCleaned({ areas }: MemoryClean): boolean {
  return areas.every(({ problem }) => problem !== null);
}

/** The four parts of the memory, which add up to the total. */
export function parts({ total, available, standby, modified }: MemoryUse) {
  // The readings are taken a moment apart, so a difference can fall below zero.
  return {
    programs: Math.max(0, total - available - modified),
    modified,
    standby,
    free: Math.max(0, available - standby),
  };
}

/** A time between cleans in words. */
export function minutes(number: number): string {
  if (number % 1440 === 0) {
    return count(number / 1440, "day");
  }
  return number % 60 === 0 ? count(number / 60, "hour") : count(number, "minute");
}

/** The steps of a menu. A stored value that is none of them stays one. */
export function steps(offered: readonly number[], stored: number): number[] {
  return [...new Set([...offered, stored])].sort((a, b) => a - b);
}

export function keysName({ ctrl, alt, shift, key }: Shortcut): string {
  return [ctrl && "Ctrl", alt && "Alt", shift && "Shift", key].filter(Boolean).join(" + ");
}

/**
 * The key as VIRO stores it, from the virtual key of Windows. Anything else
 * keeps the browser's name, and VIRO then says why it cannot use it.
 */
export function keyOf(code: number, name: string): string {
  if ((code >= 0x30 && code <= 0x39) || (code >= 0x41 && code <= 0x5a)) {
    return String.fromCharCode(code);
  }
  return code >= 0x70 && code <= 0x87 ? `F${String(code - 0x6f)}` : name;
}
