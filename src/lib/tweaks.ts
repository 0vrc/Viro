import type { Category } from "./generated/Category";
import type { Intent } from "./generated/Intent";
import type { Tier } from "./generated/Tier";
import type { Tweak } from "./generated/Tweak";
import type { TweakState } from "./generated/TweakState";

/** What the user picked but has not applied. `null` means the value before VIRO. */
export type Staged = Readonly<Record<string, string | null>>;

export type States = Readonly<Record<string, TweakState>>;

export type Show = "all" | "suggested" | "changed" | "unavailable";

export interface Filter {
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
  if (pick === undefined) {
    return currentChoice(state);
  }
  return pick ?? state?.changed?.before ?? null;
}

/**
 * Stages a choice. Picking what is already set clears the pick, and picking the
 * choice from before VIRO becomes an undo, which restores the exact old values.
 */
export function stage(staged: Staged, state: TweakState, choice: string): Staged {
  if (choice === currentChoice(state)) {
    return unstage(staged, state.id);
  }
  const undo = state.changed !== null && state.changed.before === choice;
  return { ...staged, [state.id]: undo ? null : choice };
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

export function toIntents(staged: Staged): Intent[] {
  return Object.entries(staged).map(([id, choice]) =>
    choice === null
      ? { kind: "undo", subject: id }
      : { kind: "set", tweak: id, choice },
  );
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
  tweak: Tweak,
  state: TweakState | undefined,
  filter: Filter,
): boolean {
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
    case "changed":
      return changed;
    case "unavailable":
      return unavailable;
    case "all":
      return changed || (!unavailable && (filter.advanced || !isAdvanced(tweak.tier)));
  }
}

/** Every word must appear in the name, the description or a registry location. */
function matches(tweak: Tweak, state: TweakState | undefined, query: string): boolean {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  if (words.length === 0) {
    return true;
  }
  const text = [
    tweak.title,
    tweak.effect,
    tweak.detail,
    tweak.category,
    ...(state?.settings.map((setting) => setting.location) ?? []),
  ]
    .join("\n")
    .toLowerCase();
  return words.every((word) => text.includes(word));
}
