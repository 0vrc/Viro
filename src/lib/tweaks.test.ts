import { describe, expect, it } from "vitest";
import type { Intent } from "./generated/Intent";
import type { ListedTweak } from "./generated/ListedTweak";
import type { TweakState } from "./generated/TweakState";
import { type Filter, isSuggested, isVisible, stage, stageAll, standing, wantedChoice } from "./tweaks";

const gameMode: ListedTweak = {
  id: "gaming.game-mode",
  category: "gaming",
  title: "Game Mode",
  effect: "Lets Windows favour the game.",
  detail: "",
  benefit: "",
  downside: "",
  impact: "fps",
  tier: "recommended",
  risk: "low",
  evidence: { kind: "windowsSetting", source: "Settings" },
  restart: "none",
  choices: [
    { id: "off", label: "Off" },
    { id: "on", label: "On" },
  ],
  windowsDefault: "on",
  recommended: "on",
  tab: "windows",
  technicalName: "AutoGameModeEnabled",
};

const off: TweakState = {
  id: "gaming.game-mode",
  current: { kind: "choice", id: "off" },
  settings: [{ location: "HKCU\\Software\\Microsoft\\GameBar\\AutoGameModeEnabled", value: "0" }],
  changed: null,
  restartPending: false,
};

const changedByViro: TweakState = { ...off, changed: { before: "on", drifted: false } };
const unavailable: TweakState = { ...off, current: { kind: "unavailable", reason: "No" } };

const on: Intent = { kind: "set", tweak: "gaming.game-mode", choice: "on" };

const everything: Filter = { tab: null, category: null, show: "all", query: "", advanced: false };

describe("staging", () => {
  it("keeps a new choice and drops it when the current one is picked again", () => {
    const staged = stage({}, off, "on");
    expect(staged).toEqual({ "gaming.game-mode": on });
    expect(stage(staged, off, "off")).toEqual({});
  });

  it("turns a return to the earlier choice into an undo", () => {
    const staged = stage({}, changedByViro, "on");
    expect(Object.values(staged)).toEqual([{ kind: "undo", subject: "gaming.game-mode" }]);
    expect(wantedChoice(staged, "gaming.game-mode", changedByViro)).toBe("on");
  });

  it("skips what this PC cannot use when staging a profile", () => {
    const states = { "gaming.game-mode": off, other: { ...unavailable, id: "other" } };
    const profile = [["gaming.game-mode", "on"], ["other", "on"], ["missing", "on"]] as const;
    expect(stageAll({}, states, profile)).toEqual({ "gaming.game-mode": on });
  });
});

describe("filtering", () => {
  it("suggests only recommended choices that are not set", () => {
    expect(isSuggested(gameMode, off)).toBe(true);
    expect(isSuggested(gameMode, { ...off, current: { kind: "choice", id: "on" } })).toBe(false);
    expect(isSuggested(gameMode, unavailable)).toBe(false);
  });

  it("finds a tweak by the registry name it writes", () => {
    expect(isVisible(gameMode, off, { ...everything, query: "autogamemode gamebar" })).toBe(true);
    expect(isVisible(gameMode, off, { ...everything, query: "autogamemode hklm" })).toBe(false);
  });

  it("lists a tweak only in its own tab", () => {
    expect(isVisible(gameMode, off, { ...everything, tab: "windows" })).toBe(true);
    expect(isVisible(gameMode, off, { ...everything, tab: "services" })).toBe(false);
  });

  it("finds settings that are away from the Windows default", () => {
    const atDefault: TweakState = { ...off, current: { kind: "choice", id: "on" } };
    const custom: TweakState = { ...off, current: { kind: "custom" } };
    const different: Filter = { ...everything, show: "different" };
    expect(isVisible(gameMode, off, different)).toBe(true);
    expect(isVisible(gameMode, custom, different)).toBe(true);
    expect(isVisible(gameMode, atDefault, different)).toBe(false);
    expect(isVisible(gameMode, unavailable, different)).toBe(false);
    expect([off, atDefault, custom, unavailable, changedByViro].map((state) => standing(gameMode, state)))
      .toEqual(["different", "default", "different", "unavailable", "viro"]);
  });

  it("hides advanced and unavailable tweaks, but never one VIRO changed", () => {
    const advanced: ListedTweak = { ...gameMode, tier: "advanced" };
    expect(isVisible(advanced, off, everything)).toBe(false);
    expect(isVisible(advanced, off, { ...everything, advanced: true })).toBe(true);
    expect(isVisible(gameMode, unavailable, everything)).toBe(false);
    expect(isVisible(advanced, changedByViro, everything)).toBe(true);
  });
});
