import { type ReactNode, useMemo, useState } from "react";
import type { ListedTweak } from "../../lib/generated/ListedTweak";
import { useStore } from "../../lib/store";
import { currentChoice, isSuggested, standing, type Standing, type States } from "../../lib/tweaks";
import { count, TAB, TABS } from "../../lib/words";
import { DefaultPointer } from "../../ui/Scale";

/** Height says how far a setting is from the Windows default, so the colour only helps. */
const MARK: Record<Standing, string> = {
  unavailable: "size-[0.1875rem] bg-control",
  default: "h-2.5 w-0.5 bg-control group-hover:bg-active",
  different: "h-6 w-0.5 bg-primary group-hover:bg-active",
  viro: "h-8 w-[0.1875rem] bg-active",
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
  const all = marks.flatMap((group) => group.marks);
  const total = (kind: Standing) => all.filter((mark) => mark.standing === kind).length;
  const legend: [ReactNode, string][] = [
    [<Bar key="default" standing="default" />, `${String(total("default"))} at the Windows default`],
    [<Bar key="different" standing="different" />, `${String(total("different"))} different`],
    [<Bar key="viro" standing="viro" />, `${String(total("viro"))} changed by VIRO`],
    [<Bar key="unavailable" standing="unavailable" />, `${String(total("unavailable"))} not on this PC`],
    [<DefaultPointer key="suggested" down />, `${String(all.filter((mark) => mark.suggested).length)} suggested`],
  ];
  const title = count(tweaks.length, "setting");

  return (
    <section
      aria-label="Every setting"
      className="col-span-full min-w-0 rounded-group border border-rule bg-panel px-4 pt-3 pb-3.5"
    >
      <div className="flex items-baseline gap-4">
        <h2 className="font-semibold">{title}</h2>
        <p className="min-w-0 flex-1 truncate text-right text-12 text-secondary" aria-hidden>
          {over === null ? "Point at a mark to see what it is. Click it for the details." : describe(over, states)}
        </p>
      </div>
      <div
        role="img"
        aria-label={`${title}: ${legend.map(([, text]) => text).join(", ")}`}
        onPointerLeave={() => { setOver(null); }}
        className="mt-3 flex gap-5"
      >
        {marks.map(({ tab, marks }, group) => (
          <div key={tab} className="flex min-w-18" style={{ flex: marks.length }}>
            {marks.map(({ tweak, standing, suggested }, index) => (
              <div
                key={tweak.id}
                onPointerEnter={() => { setOver(tweak); }}
                onClick={() => { reveal(tweak.id); }}
                className="group flex h-11 min-w-0 flex-1 flex-col items-center justify-end rounded-t-mark pt-0.5 hover:bg-control/20"
              >
                {suggested && <span className="mb-auto"><DefaultPointer down /></span>}
                <Bar standing={standing} delay={group * 30 + index * 3} />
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
            className="min-w-18 border-t border-rule-strong pt-1.5 text-left text-12 font-medium hover:border-active hover:text-active"
          >
            {TAB[tab].name} <span className="text-11 font-normal text-tertiary tabular-nums">{marks.length}</span>
          </button>
        ))}
      </div>
      <p aria-hidden className="mt-4 flex flex-wrap items-center gap-x-5 gap-y-1 text-12 text-secondary">
        {legend.map(([mark, text]) => (
          <span key={text} className="flex items-center gap-2">
            <span className="flex h-3.5 items-center *:max-h-full">{mark}</span>
            {text}
          </span>
        ))}
      </p>
    </section>
  );
}

function Bar({ standing, delay }: { standing: Standing; delay?: number }) {
  return (
    <span
      className={`rounded-full ${MARK[standing]} ${delay === undefined ? "" : "origin-bottom animate-rise"}`}
      style={delay === undefined ? undefined : { animationDelay: `${String(delay)}ms` }}
    />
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
