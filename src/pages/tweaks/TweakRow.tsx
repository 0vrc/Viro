import { memo, useEffect, useRef } from "react";
import type { ListedTweak } from "../../lib/generated/ListedTweak";
import type { Tweak } from "../../lib/generated/Tweak";
import type { TweakState } from "../../lib/generated/TweakState";
import { useStore } from "../../lib/store";
import { currentChoice, wantedChoice } from "../../lib/tweaks";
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
      className={`lazy-row relative grid min-h-row grid-cols-[minmax(9rem,1fr)_minmax(12rem,20rem)] items-center gap-5 px-4 py-1 transition-colors @min-[54rem]:grid-cols-[minmax(0,5fr)_minmax(0,6fr)_20rem] ${
        isSelected ? "bg-selection" : "hover:bg-hover"
      }`}
    >
      {isStaged && <StagedMark />}
      <button
        type="button"
        aria-expanded={isSelected}
        aria-description={tweak.effect}
        onClick={() => { select(isSelected ? null : tweak.id); }}
        // The whole row opens the details. The scale sits above this layer.
        className="flex min-w-0 items-center gap-3 rounded-mark py-1 text-left after:absolute after:inset-0"
      >
        <TierMark tier={tweak.tier} />
        <span className="min-w-0">
          <span className="block truncate leading-[18px] font-medium" title={tweak.title}>{tweak.title}</span>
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
      <p className="line-clamp-2 hidden text-12 leading-4 text-secondary @min-[54rem]:[display:-webkit-box]">
        <Effect tweak={tweak} state={state} />
      </p>
      <div className="relative z-[1] min-w-0"><TweakScale tweak={tweak} place="row" /></div>
    </div>
  );
});

/** What the tweak does, unless there is something to know about it right now. */
function Effect({ tweak, state }: { tweak: Tweak; state: TweakState | undefined }) {
  if (state?.restartPending === true) {
    return <span className="text-warn">Changed. Waiting for a restart.</span>;
  }
  return state?.changed?.drifted === true
    ? <span className="text-warn">Something else changed this after VIRO did.</span>
    : tweak.effect;
}

export function TweakScale({ tweak, place }: { tweak: Tweak; place: "row" | "details" }) {
  const state = useStore((store) => store.states?.[tweak.id]);
  const wanted = useStore((store) => wantedChoice(store.staged, tweak.id, state));
  const pick = useStore((store) => store.pick);

  if (state === undefined) {
    return <p className="text-tertiary">Reading</p>;
  }
  if (state.current.kind === "unavailable") {
    return (
      <p className="line-clamp-2 text-12 wrap-break-word text-tertiary">{state.current.reason}</p>
    );
  }
  return (
    <div className="flex items-start gap-3">
      {state.current.kind === "custom" && (
        <div className="flex w-14 shrink-0 flex-col items-center text-12">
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
