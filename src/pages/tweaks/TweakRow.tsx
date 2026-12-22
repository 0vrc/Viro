import { memo, useEffect, useRef } from "react";
import type { ListedTweak } from "../../lib/generated/ListedTweak";
import type { Tweak } from "../../lib/generated/Tweak";
import type { TweakState } from "../../lib/generated/TweakState";
import { useStore } from "../../lib/store";
import { currentChoice, note, wantedChoice } from "../../lib/tweaks";
import { StagedMark } from "../../ui/Group";
import { Mark, Scale } from "../../ui/Scale";
import { TierMark } from "../../ui/TierMark";

/** Marks a row for the arrow keys. */
export const ROW = "data-row";

export const TweakRow = memo(function TweakRow({ tweak }: { tweak: ListedTweak }) {
  const state = useStore((store) => store.states?.[tweak.id]);
  const isSelected = useStore((store) => store.selected === tweak.id);
  const isStaged = useStore((store) => tweak.id in store.staged);
  const select = useStore((store) => store.select);
  const row = useRef<HTMLDivElement>(null);

  // Opening a tweak from another page has to bring its row into view.
  useEffect(() => {
    if (useStore.getState().selected === tweak.id) {
      row.current?.scrollIntoView({ block: "center" });
    }
  }, [tweak.id]);

  return (
    <div
      ref={row}
      {...{ [ROW]: "" }}
      className={`lazy-row relative grid grid-cols-[minmax(9rem,1fr)_minmax(12rem,20rem)] items-center gap-5 px-4 py-1 transition-colors @min-[54rem]:grid-cols-[minmax(0,1fr)_minmax(0,1fr)_20rem] ${
        isSelected ? "bg-selection" : "hover:bg-hover"
      }`}
    >
      {isStaged && <StagedMark />}
      <button
        type="button"
        aria-expanded={isSelected}
        aria-description={tweak.effect}
        title={tweak.title}
        onClick={() => { select(isSelected ? null : tweak.id); }}
        // The whole row opens the details. The scale sits above this layer.
        className="flex min-w-0 items-center gap-3 rounded-mark py-1 text-left after:absolute after:inset-0"
      >
        <TierMark tier={tweak.tier} />
        <span className="min-w-0">
          <span className="block truncate leading-[18px] font-medium @min-[54rem]:text-balance">{tweak.title}</span>
          <span aria-hidden className="block truncate text-12 leading-4 text-secondary @min-[54rem]:hidden">
            <Effect tweak={tweak} state={state} />
          </span>
          {tweak.technicalName !== "" && (
            <span className="hidden truncate font-mono text-11 leading-4 text-tertiary @min-[54rem]:block">
              {tweak.technicalName}
            </span>
          )}
        </span>
      </button>
      <p className="hidden text-12 leading-4 text-secondary @min-[54rem]:block">
        <Effect tweak={tweak} state={state} />
      </p>
      <div className="relative z-[1] min-w-0"><TweakScale tweak={tweak} place="row" /></div>
    </div>
  );
});

function Effect({ tweak, state }: { tweak: Tweak; state: TweakState | undefined }) {
  const now = note(state);
  return now === null ? tweak.effect : <span className="text-warn">{now}</span>;
}

export function TweakScale({ tweak, place }: { tweak: Tweak; place: "row" | "details" }) {
  const state = useStore((store) => store.states?.[tweak.id]);
  const wanted = useStore((store) => wantedChoice(store.staged, tweak.id, state));
  const pick = useStore((store) => store.pick);

  const isRow = place === "row";
  if (state === undefined) {
    return <p className={`text-tertiary ${isRow ? "" : "px-5"}`}>Reading</p>;
  }
  if (state.current.kind === "unavailable") {
    const { reason } = state.current;
    return (
      <p title={reason} className={`text-12 wrap-break-word text-tertiary ${isRow ? "line-clamp-2" : "px-5"}`}>
        {reason}
      </p>
    );
  }
  // In the details the scale takes the whole width, because its longest labels need it.
  return (
    <div className={isRow ? "flex items-start gap-3" : "grid gap-1.5"}>
      {state.current.kind === "custom" && (
        <div className={`flex items-center text-12 ${isRow ? "w-14 shrink-0 flex-col" : "flex-row-reverse justify-center gap-2"}`}>
          <span className={`leading-4 ${wanted === null ? "font-medium text-primary" : "text-tertiary"}`}>
            Custom
          </span>
          <span aria-hidden className="flex h-4 items-center">
            <Mark current wanted={wanted === null} />
          </span>
        </div>
      )}
      <Scale
        label={tweak.title}
        name={`${place}-${tweak.id}`}
        choices={tweak.choices}
        current={currentChoice(state)}
        wanted={wanted}
        windowsDefault={tweak.windowsDefault}
        before={state.changed?.before ?? null}
        onPick={(choice) => { pick(tweak.id, choice); }}
      />
    </div>
  );
}
