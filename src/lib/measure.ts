import { create } from "zustand";
import { persist } from "zustand/middleware";
import type { Capture } from "./generated/Capture";

export type Side = "before" | "after";
export type Metric = "averageFps" | "lowFps" | "medianMs";

export type Verdict =
  | { kind: "needsRuns"; before: number; after: number }
  | { kind: "noChange" }
  /** The change of the middle run, in percent of the value before. */
  | { kind: "change"; percent: number };

/** Fewer runs cannot show how much a game varies by itself. */
export const RUNS = 3;
const SMALLEST_CHANGE = 2;

/**
 * Games vary from run to run. A change counts only when no run before overlaps
 * a run after, and the middle runs are further apart than either group is wide.
 */
export function compare(before: readonly number[], after: readonly number[]): Verdict {
  if (before.length < RUNS || after.length < RUNS) {
    return {
      kind: "needsRuns",
      before: Math.max(0, RUNS - before.length),
      after: Math.max(0, RUNS - after.length),
    };
  }
  const distance = median(after) - median(before);
  const apart = Math.min(...after) > Math.max(...before) || Math.max(...after) < Math.min(...before);
  const percent = (distance / median(before)) * 100;
  const isLarger = Math.abs(distance) > Math.max(width(before), width(after));
  return apart && isLarger && Math.abs(percent) >= SMALLEST_CHANGE
    ? { kind: "change", percent }
    : { kind: "noChange" };
}

export function median(values: readonly number[]): number {
  const sorted = [...values].sort((a, b) => a - b);
  const middle = sorted.length / 2;
  const upper = sorted[Math.floor(middle)] ?? 0;
  return Number.isInteger(middle) ? ((sorted[middle - 1] ?? 0) + upper) / 2 : upper;
}

function width(values: readonly number[]): number {
  return Math.max(...values) - Math.min(...values);
}

interface Test {
  /** The program being compared. It is settled by the first recording. */
  program: string | null;
  before: Capture[];
  after: Capture[];
  add: (side: Side, capture: Capture) => void;
  remove: (side: Side, index: number) => void;
  clear: () => void;
}

/** Kept between starts, because some changes need a restart in the middle. */
export const useTest = create<Test>()(
  persist(
    (set) => ({
      program: null,
      before: [],
      after: [],
      add: (side, capture) => {
        set((test) => ({ program: capture.program, [side]: [...test[side], capture] }));
      },
      remove: (side, index) => {
        set((test) => ({ [side]: test[side].filter((_, at) => at !== index) }));
      },
      clear: () => { set({ program: null, before: [], after: [] }); },
    }),
    { name: "viro-measure", version: 1 },
  ),
);
