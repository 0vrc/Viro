import { create } from "zustand";
import { persist } from "zustand/middleware";
import { describeError } from "./errors";
import type { AppInfo } from "./generated/AppInfo";
import type { Catalog } from "./generated/Catalog";
import type { Entry } from "./generated/Entry";
import type { Intent } from "./generated/Intent";
import type { ListedTweak } from "./generated/ListedTweak";
import type { Tab } from "./generated/Tab";
import { ipc } from "./ipc";
import { type Filter, type Show, type Staged, type States, stage, unstage } from "./tweaks";

export type Page =
  | "overview"
  | "tweaks"
  | Tab
  | "profiles"
  | "games"
  | "startup"
  | "apps"
  | "cleanup"
  | "memory"
  | "system"
  | "measure"
  | "history"
  | "settings";

interface Store {
  page: Page;
  info: AppInfo | null;
  catalog: Catalog | null;
  states: States | null;
  history: Entry[] | null;
  /** Why the last read failed. */
  failure: string | null;
  staged: Staged;
  selected: string | null;
  filter: Omit<Filter, "advanced" | "tab">;
  /** The changes being reviewed, or `null` when no review is open. */
  reviewing: Intent[] | null;
  /** Counts every refresh, so pages with their own readings read again. */
  revision: number;

  load: () => Promise<void>;
  refresh: () => Promise<void>;
  /** Opens a page with a clean filter. */
  open: (page: Page, show?: Show) => void;
  /** Shows one tweak in the full list. */
  reveal: (id: string) => void;
  select: (id: string | null) => void;
  setFilter: (change: Partial<Store["filter"]>) => void;
  pick: (id: string, choice: string) => void;
  unpick: (id: string) => void;
  setStaged: (staged: Staged) => void;
  /** Stages a change that is not a tweak, or clears it with `null`. */
  stageOther: (subject: string, intent: Intent | null) => void;
  review: (intents: Intent[] | null) => void;
}

const EVERYTHING = { category: null, show: "all", query: "" } as const;

export const useStore = create<Store>((set, get) => ({
  page: "overview",
  info: null,
  catalog: null,
  states: null,
  history: null,
  failure: null,
  staged: {},
  selected: null,
  filter: EVERYTHING,
  reviewing: null,
  revision: 0,

  load: async () => {
    try {
      const [info, catalog] = await Promise.all([ipc.appInfo(), ipc.catalog()]);
      set({ info, catalog });
      await get().refresh();
    } catch (error) {
      set({ failure: describeError(error) });
    }
  },
  refresh: async () => {
    try {
      const [states, history] = await Promise.all([ipc.states(), ipc.history()]);
      set(({ revision }) => ({
        revision: revision + 1,
        states: Object.fromEntries(states.map((state) => [state.id, state])),
        history,
        failure: null,
      }));
    } catch (error) {
      set({ failure: describeError(error) });
    }
  },
  open: (page, show = "all") => {
    set({ page, selected: null, filter: { ...EVERYTHING, show } });
  },
  reveal: (selected) => { set({ page: "tweaks", selected, filter: EVERYTHING }); },
  select: (selected) => { set({ selected }); },
  setFilter: (change) => { set(({ filter }) => ({ filter: { ...filter, ...change } })); },
  pick: (id, choice) => {
    set(({ staged, states }) => {
      const state = states?.[id];
      return state === undefined ? {} : { staged: stage(staged, state, choice) };
    });
  },
  unpick: (id) => { set(({ staged }) => ({ staged: unstage(staged, id) })); },
  setStaged: (staged) => { set({ staged }); },
  stageOther: (subject, intent) => {
    set(({ staged }) => ({
      staged: intent === null ? unstage(staged, subject) : { ...staged, [subject]: intent },
    }));
  },
  review: (reviewing) => { set({ reviewing }); },
}));

/** A profile the user made or imported. */
export interface OwnProfile {
  name: string;
  choices: [string, string][];
}

interface Preferences {
  advanced: boolean;
  restorePoint: boolean;
  profiles: OwnProfile[];
  /** Programs added to Games by hand. */
  programs: string[];
  saveProfile: (profile: OwnProfile) => void;
  deleteProfile: (name: string) => void;
  addProgram: (program: string) => void;
  setAdvanced: (advanced: boolean) => void;
  setRestorePoint: (restorePoint: boolean) => void;
}

/** Choices about VIRO itself. They stay on this PC. */
export const usePreferences = create<Preferences>()(
  persist(
    (set) => ({
      advanced: false,
      restorePoint: true,
      profiles: [],
      programs: [],
      saveProfile: (profile) => {
        set(({ profiles }) => ({
          profiles: [...profiles.filter(({ name }) => name !== profile.name), profile],
        }));
      },
      deleteProfile: (name) => {
        set(({ profiles }) => ({ profiles: profiles.filter((one) => one.name !== name) }));
      },
      addProgram: (program) => {
        set(({ programs }) => ({ programs: [...new Set([...programs, program])] }));
      },
      setAdvanced: (advanced) => { set({ advanced }); },
      setRestorePoint: (restorePoint) => { set({ restorePoint }); },
    }),
    { name: "viro-preferences", version: 1 },
  ),
);

export function findTweak(catalog: Catalog | null, id: string): ListedTweak | undefined {
  return catalog?.tweaks.find((tweak) => tweak.id === id);
}
