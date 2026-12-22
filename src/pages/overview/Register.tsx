import { useMemo, useState } from "react";
import type { ListedTweak } from "../../lib/generated/ListedTweak";
import { useStore } from "../../lib/store";
import { currentChoice, isSuggested, standing, type Standing, type States } from "../../lib/tweaks";
import { count, TAB, TABS } from "../../lib/words";
import { DefaultPointer } from "../../ui/Scale";

/** Height says how far a setting is from the Windows default, because VIRO has no colours. */
const MARK: Record<Standing, string> = {
  unavailable: "h-0.5 w-px bg-control",
  default: "h-2.5 w-px bg-control group-hover:bg-active",
  different: "h-6 w-px bg-primary group-hover:bg-active",
  viro: "h-8 w-[3px] bg-active",
};

/** Every setting VIRO knows, drawn as one mark read from this PC. */
export function Register({ tweaks, states }: { tweaks: readonly ListedTweak[]; states: States }) {
  const [over, setOver] = useState<ListedTweak | null>(null);
  const reveal = useStore((store) => store.reveal);
  const open = useStore((store) => store.open);

  const marks = useMemo(
    () =>
      TABS.map((tab) => ({
        tab,
        marks: tweaks
          .filter((tweak) => tweak.tab === tab)
          .map((tweak) => ({
            tweak,
            standing: standing(tweak, states[tweak.id]),
            suggested: isSuggested(tweak, states[tweak.id]),
          })),
      })),
    [tweaks, states],
  );
  const total = (kind: Standing) =>
    marks.flatMap((group) => group.marks).filter((mark) => mark.standing === kind).length;
  const summary = [
    `${String(total("default"))} match the Windows default`,
    `${String(total("different"))} differ from it`,
    `${String(total("viro"))} changed by VIRO`,
    `${String(total("unavailable"))} not on this PC`,
  ].join(", ");

  return (
    <section aria-label="Every setting" className="border-t border-rule px-page pt-4 pb-3">
      <div className="flex items-baseline gap-4">
        <h2 className="font-medium">{count(tweaks.length, "setting")}</h2>
        <p className="min-w-0 flex-1 truncate text-12 text-secondary" aria-hidden>
          {over === null ? summary : describe(over, states)}
        </p>
      </div>
      <div
        role="img"
        aria-label={`${count(tweaks.length, "setting")}: ${summary}`}
        onPointerLeave={() => { setOver(null); }}
        className="mt-2 flex gap-5"
      >
        {marks.map(({ tab, marks }, group) => (
          <div key={tab} className="flex min-w-0" style={{ flex: marks.length }}>
            {marks.map(({ tweak, standing, suggested }, index) => (
              <div
                key={tweak.id}
                onPointerEnter={() => { setOver(tweak); }}
                onClick={() => { reveal(tweak.id); }}
                className="group flex h-12 min-w-0 flex-1 flex-col items-center justify-end hover:bg-raised"
              >
                {suggested && <span className="mb-1"><DefaultPointer down /></span>}
                <span
                  className={`origin-bottom animate-rise ${MARK[standing]}`}
                  style={{ animationDelay: `${String(group * 30 + index * 3)}ms` }}
                />
              </div>
            ))}
          </div>
        ))}
      </div>
      <div className="flex gap-5">
        {marks.map(({ tab, marks }) => (
          <button
            key={tab}
            type="button"
            onClick={() => { open(tab); }}
            style={{ flex: marks.length }}
            className="min-w-0 truncate border-t border-control pt-1.5 text-left text-12 text-secondary hover:border-active hover:text-active"
          >
            {TAB[tab].name} <span className="font-mono text-11 text-tertiary">{marks.length}</span>
          </button>
        ))}
      </div>
      <p aria-hidden className="mt-3 flex items-center gap-5 text-11 text-tertiary">
        <span className="flex items-center gap-1.5"><span className="h-2 w-px bg-control" /> Windows default</span>
        <span className="flex items-center gap-1.5"><span className="h-3.5 w-px bg-primary" /> Different</span>
        <span className="flex items-center gap-1.5"><span className="h-3.5 w-[3px] bg-active" /> Changed by VIRO</span>
        <span className="flex items-center gap-1.5"><DefaultPointer down /> VIRO suggests a change</span>
      </p>
    </section>
  );
}

function describe(tweak: ListedTweak, states: States): string {
  const state = states[tweak.id];
  const label = (id: string | null) => tweak.choices.find((choice) => choice.id === id)?.label;
  if (state === undefined || state.current.kind === "unavailable") {
    return `${tweak.title}. ${state?.current.kind === "unavailable" ? state.current.reason : "Reading"}.`;
  }
  const now = label(currentChoice(state)) ?? "Custom value";
  return `${tweak.title}. Set to ${now}. The Windows default is ${label(tweak.windowsDefault) ?? "unknown"}.`;
}
