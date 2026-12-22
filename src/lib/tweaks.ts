import type { Category } from "./generated/Category";
import type { Intent } from "./generated/Intent";
import type { ListedTweak } from "./generated/ListedTweak";
import type { Tab } from "./generated/Tab";
import type { Tier } from "./generated/Tier";
import type { Tweak } from "./generated/Tweak";
import type { TweakState } from "./generated/TweakState";

/** What the user picked but has not applied, by the subject it changes. */
export type Staged = Readonly<Record<string, Intent>>;

export type States = Readonly<Record<string, TweakState>>;

export type Show = "all" | "suggested" | "different" | "changed" | "unavailable";

export interface Filter {
  /** `null` shows every tab. */
  tab: Tab | null;
  category: Category | null;
  show: Show;
  query: string;
  /** Advanced and Experimental are hidden until the user turns them on. */
  advanced: boolean;
}

export function currentChoice(state: TweakState | undefined): string | null {
  return state?.current.kind === "choice" ? state.current.id : null;
}

/** The choice the user will end up with: the staged one, or what is set now. */
export function wantedChoice(
  staged: Staged,
  id: string,
  state: TweakState | undefined,
): string | null {
  const pick = staged[id];
  switch (pick?.kind) {
    case "set":
      return pick.choice;
    case "undo":
      return state?.changed?.before ?? null;
    default:
      return currentChoice(state);
  }
}

/**
 * Stages a choice. Picking what is already set clears the pick, and picking the
 * choice from before VIRO becomes an undo, which restores the exact old values.
 */
export function stage(staged: Staged, state: TweakState, choice: string): Staged {
  if (choice === currentChoice(state)) {
    return unstage(staged, state.id);
  }
  const { id, changed } = state;
  const intent: Intent =
    changed?.before === choice
      ? { kind: "undo", subject: id }
      : { kind: "set", tweak: id, choice };
  return { ...staged, [id]: intent };
}

export function unstage(staged: Staged, id: string): Staged {
  return Object.fromEntries(Object.entries(staged).filter(([key]) => key !== id));
}

/** Stages many choices at once, skipping what this PC cannot use. */
export function stageAll(
  staged: Staged,
  states: States,
  choices: readonly (readonly [string, string])[],
): Staged {
  return choices.reduce((result, [id, choice]) => {
    const state = states[id];
    return state === undefined || state.current.kind === "unavailable"
      ? result
      : stage(result, state, choice);
  }, staged);
}

/** True when VIRO recommends a choice that is not set. */
export function isSuggested(tweak: Tweak, state: TweakState | undefined): boolean {
  return (
    tweak.recommended !== null &&
    state !== undefined &&
    state.current.kind !== "unavailable" &&
    currentChoice(state) !== tweak.recommended
  );
}

export function isAdvanced(tier: Tier): boolean {
  return tier === "advanced" || tier === "experimental";
}

export function isVisible(
  tweak: ListedTweak,
  state: TweakState | undefined,
  filter: Filter,
): boolean {
  if (filter.tab !== null && tweak.tab !== filter.tab) {
    return false;
  }
  if (filter.category !== null && tweak.category !== filter.category) {
    return false;
  }
  if (!matches(tweak, state, filter.query)) {
    return false;
  }
  const unavailable = state?.current.kind === "unavailable";
  // A tweak VIRO changed is always shown, so it can always be undone.
  const changed = state !== undefined && state.changed !== null;
  switch (filter.show) {
    case "suggested":
      return isSuggested(tweak, state);
    case "different":
      return state !== undefined && !unavailable && currentChoice(state) !== tweak.windowsDefault;
    case "changed":
      return changed;
    case "unavailable":
      return unavailable;
    case "all":
      return changed || (!unavailable && (filter.advanced || !isAdvanced(tweak.tier)));
  }
}

/** What to know about a tweak right now. */
export function note(state: TweakState | undefined): string | null {
  if (state?.restartPending === true) {
    return "Changed. Waiting for a restart.";
  }
  return state?.changed?.drifted === true ? "Something else changed this after VIRO did." : null;
}

/**
 * Where a setting stands against the Windows default. The overview draws one
 * mark for each.
 */
export type Standing = "unavailable" | "default" | "different" | "viro";

export function standing(tweak: Tweak, state: TweakState | undefined): Standing {
  if (state === undefined || state.current.kind === "unavailable") {
    return "unavailable";
  }
  if (state.changed !== null) {
    return "viro";
  }
  return currentChoice(state) === tweak.windowsDefault ? "default" : "different";
}

/** Every word must appear in the name, the description or a registry location. */
function matches(tweak: ListedTweak, state: TweakState | undefined, query: string): boolean {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  if (words.length === 0) {
    return true;
  }
  const text = [
    tweak.title,
    tweak.effect,
    tweak.detail,
    tweak.category,
    tweak.technicalName,
    ...(state?.settings.map((setting) => setting.location) ?? []),
  ]
    .join("\n")
    .toLowerCase();
  return words.every((word) => text.includes(word));
}
