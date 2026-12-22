import { beforeEach, expect, test, vi } from "vitest";

const saved = new Map<string, string>();
vi.stubGlobal("window", {
  localStorage: {
    getItem: (key: string) => saved.get(key) ?? null,
    setItem: (key: string, value: string) => { saved.set(key, value); },
  },
});

/** Starts VIRO again with what is saved. */
async function restart() {
  vi.resetModules();
  const { useAppearance } = await import("./appearance");
  const { usePreferences } = await import("./store");
  return { look: useAppearance, preferences: usePreferences };
}

beforeEach(() => { saved.clear(); });

test("the look starts with the defaults", async () => {
  const { look } = await restart();
  expect(look.getState()).toMatchObject({
    theme: "system", accent: "violet", glass: "full", motion: "full",
    density: "comfortable", font: "inter", blur: 24, text: 100,
  });
});

test("a change is there after a restart, and a reset clears it", async () => {
  const first = await restart();
  first.look.getState().change({ theme: "light", accent: "teal", blur: 0 });
  const second = await restart();
  expect(second.look.getState()).toMatchObject({ theme: "light", accent: "teal", blur: 0, font: "inter" });
  second.look.getState().reset();
  expect((await restart()).look.getState()).toMatchObject({ theme: "system", accent: "violet", blur: 24 });
});

test("a broken value becomes the default, and the others stay", async () => {
  const state = { theme: "dark", accent: "mauve", glass: null, text: 900, blur: "12", density: "compact" };
  saved.set("viro-appearance", JSON.stringify({ state, version: 1 }));
  const { look } = await restart();
  expect(look.getState()).toMatchObject({
    theme: "dark", accent: "violet", glass: "full", text: 100, blur: 24, density: "compact",
  });
});

test("preferences saved by VIRO 0.0.3 survive, whatever happens to the look", async () => {
  const state = {
    advanced: true, restorePoint: false,
    profiles: [{ name: "Mine", choices: [["gaming.game-mode", "on"]] }],
    programs: ["D:\\Games\\game.exe"],
  };
  saved.set("viro-preferences", JSON.stringify({ state, version: 1 }));
  saved.set("viro-appearance", "not even JSON");
  const { look, preferences } = await restart();
  look.getState().change({ accent: "blue" });
  expect(preferences.getState()).toMatchObject(state);
  expect((await restart()).preferences.getState()).toMatchObject(state);
});
