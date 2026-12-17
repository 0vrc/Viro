import { describe, expect, it } from "vitest";
import { compare, median } from "./measure";

describe("comparing runs", () => {
  it("asks for three runs on each side", () => {
    expect(compare([60, 61], [])).toEqual({ kind: "needsRuns", before: 1, after: 3 });
  });

  it("finds no change between identical runs", () => {
    expect(compare([60, 61, 62], [60, 61, 62])).toEqual({ kind: "noChange" });
  });

  it("finds no change when runs overlap, even if the middle moved", () => {
    expect(compare([100, 104, 120], [110, 125, 130])).toEqual({ kind: "noChange" });
  });

  it("finds no change when the gap is smaller than the spread", () => {
    expect(compare([100, 104, 110], [111, 112, 113])).toEqual({ kind: "noChange" });
  });

  it("ignores a steady difference that nobody would notice", () => {
    expect(compare([100, 100, 100], [101, 101, 101])).toEqual({ kind: "noChange" });
  });

  it("detects a frame cap", () => {
    expect(compare([118, 120, 122], [60, 60, 60])).toEqual({ kind: "change", percent: -50 });
  });

  it("takes the middle of an even number of runs", () => {
    expect(median([4, 1, 3, 2])).toBe(2.5);
  });
});
