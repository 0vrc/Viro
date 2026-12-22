import { beforeEach, expect, test, vi } from "vitest";
import type { MemorySettings } from "./generated/MemorySettings";

const fake = vi.hoisted(() => ({ has: {} as MemorySettings }));

// Stands in for VIRO, which refuses a limit under 50.
vi.mock("./ipc", () => ({
  ipc: {
    memory: () => Promise.resolve({ settings: { ...fake.has }, cleans: [] }),
    setMemorySettings: async (settings: MemorySettings) => {
      await new Promise((done) => setTimeout(done, 1));
      if (settings.limit < 50) {
        // VIRO answers with a plain object, not an Error.
        // eslint-disable-next-line @typescript-eslint/only-throw-error
        throw { kind: "unsupported", reason: "The limit must be between 50% and 95%" };
      }
      fake.has = settings;
      return null;
    },
  },
}));

const START: MemorySettings = {
  areas: ["workingSets"], atLimit: false, limit: 85, atInterval: false, interval: 15,
  useShortcut: false, shortcut: { ctrl: true, alt: false, shift: false, key: "F1" },
  notify: false, startInTray: true, closeToTray: false, minimiseToTray: false,
};

async function open() {
  vi.resetModules();
  fake.has = { ...START };
  const module = await import("./memory");
  const { useMemory } = module;
  await useMemory.getState().read();
  return module;
}

let memory: Awaited<ReturnType<typeof open>>;
beforeEach(async () => { memory = await open(); });

test("two quick changes both survive, and show at once", async () => {
  const { change, read } = memory.useMemory.getState();
  const first = change({ notify: true });
  const meanwhile = read();
  const second = change({ atLimit: true });
  expect(memory.useMemory.getState().view?.settings).toMatchObject({ notify: true, atLimit: true });
  await Promise.all([first, meanwhile, second]);
  expect(fake.has).toMatchObject({ notify: true, atLimit: true });
  expect(memory.useMemory.getState().view?.settings).toEqual(fake.has);
});

test("a refused change returns to what VIRO has, and the next one still arrives", async () => {
  const { change } = memory.useMemory.getState();
  const first = change({ limit: 20 });
  const second = change({ notify: true });
  expect(memory.useMemory.getState().view?.settings.limit).toBe(20);
  await first;
  expect(memory.useMemory.getState().problem?.reason).toBe("The limit must be between 50% and 95%.");
  expect(memory.useMemory.getState().view?.settings.limit).toBe(85);
  await second;
  expect(fake.has).toEqual({ ...START, notify: true });
  expect(memory.useMemory.getState().problem?.change).toEqual({ limit: 20 });
});

test("a change does not bring back a part that VIRO switched off since", async () => {
  fake.has = { ...START, areas: [] };
  await memory.useMemory.getState().change({ notify: true });
  expect(fake.has).toEqual({ ...START, areas: [], notify: true });
});

test("the four parts add up to the total, and none is below zero", () => {
  expect(memory.parts({ total: 100, available: 60, standby: 45, modified: 5 }))
    .toEqual({ programs: 35, modified: 5, standby: 45, free: 15 });
  expect(memory.parts({ total: 100, available: 30, standby: 31, modified: 71 }))
    .toEqual({ programs: 0, modified: 71, standby: 31, free: 0 });
});

test("the keys are named by their virtual key, also with Shift or another layout", () => {
  expect([memory.keyOf(0x31, "!"), memory.keyOf(0x51, "a"), memory.keyOf(0x87, "F24"), memory.keyOf(13, "Enter")])
    .toEqual(["1", "Q", "F24", "Enter"]);
  expect(memory.keysName({ ctrl: true, alt: false, shift: true, key: "M" })).toBe("Ctrl + Shift + M");
});

test("a stored time that the menu does not offer stays in it", () => {
  expect(memory.steps([5, 60, 1440], 90).map(memory.minutes))
    .toEqual(["5 minutes", "1 hour", "90 minutes", "1 day"]);
});
