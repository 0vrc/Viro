import { type ReactNode, useEffect, useLayoutEffect, useRef } from "react";
import type { Evidence } from "../../lib/generated/Evidence";
import type { ListedTweak } from "../../lib/generated/ListedTweak";
import { ipc } from "../../lib/ipc";
import { useStore } from "../../lib/store";
import { currentChoice, isSuggested, note } from "../../lib/tweaks";
import { IMPACT, RESTART, RISK, TIER } from "../../lib/words";
import { Button } from "../../ui/Button";
import { Icon } from "../../ui/Icon";
import { TierMark } from "../../ui/TierMark";
import { TweakScale } from "./TweakRow";

export function Inspector({ tweak }: { tweak: ListedTweak }) {
  const state = useStore((store) => store.states?.[tweak.id]);
  const isStaged = useStore((store) => tweak.id in store.staged);
  const select = useStore((store) => store.select);
  const pick = useStore((store) => store.pick);
  const review = useStore((store) => store.review);
  const label = (id: string | null) => tweak.choices.find((choice) => choice.id === id)?.label;
  const pane = useRef<HTMLElement>(null);
  const heading = useRef<HTMLHeadingElement>(null);

  // The whole list lies between a row and its details. Opened with a key, the
  // details take the focus, and they give it back when they close.
  useLayoutEffect(() => {
    const row = document.activeElement;
    const box = pane.current;
    if (!(row instanceof HTMLElement) || !row.matches(":focus-visible")) {
      return;
    }
    heading.current?.focus();
    return () => {
      if (box?.contains(document.activeElement)) {
        row.focus();
      }
    };
  }, [tweak.id]);

  useEffect(() => {
    const close = (event: KeyboardEvent) => {
      // An open menu closes first, and the key comes from the choice in it.
      const isMenu = event.target instanceof HTMLOptionElement;
      const free = !event.defaultPrevented && !isMenu && document.querySelector("dialog") === null;
      if (event.key === "Escape" && free) {
        select(null);
      }
    };
    window.addEventListener("keydown", close);
    return () => { window.removeEventListener("keydown", close); };
  }, [select]);

  const changed = state?.changed ?? null;
  const now = note(state);
  const suggestion = isSuggested(tweak, state) && !isStaged ? tweak.recommended : null;
  return (
    <aside
      ref={pane}
      aria-label="Details"
      className="w-[21rem] shrink-0 animate-aside overflow-y-auto border-l border-rule bg-panel pb-[calc(var(--page)+var(--tray,0rem))] select-text @max-[60rem]:absolute @max-[60rem]:inset-y-3 @max-[60rem]:right-3 @max-[60rem]:z-20 @max-[60rem]:rounded-sheet @max-[60rem]:border @max-[60rem]:border-rule-strong @max-[60rem]:glass @max-[60rem]:shadow-float"
    >
      <div className="flex items-start gap-3 px-5 pt-5">
        <h2 ref={heading} tabIndex={-1} className="display flex-1 text-20 leading-6 font-semibold outline-none">{tweak.title}</h2>
        <Button kind="quiet" aria-label="Close details" onClick={() => { select(null); }} className="-mt-0.5 -mr-2 w-control px-0!">
          <Icon name="close" />
        </Button>
      </div>
      {tweak.technicalName !== "" && (
        <p className="px-5 pt-0.5 font-mono text-12 wrap-anywhere text-tertiary">{tweak.technicalName}</p>
      )}
      <p className="px-5 pt-2 text-secondary">{tweak.effect}</p>
      {now !== null && <p className="px-5 pt-2 font-medium text-warn">{now}</p>}
      {/* A scale takes the whole width, because its longest labels need it. */}
      <div className={`mt-5 mb-1 ${state?.current.kind === "choice" ? "" : "px-5"}`}>
        <TweakScale tweak={tweak} place="details" />
      </div>

      {(suggestion !== null || changed !== null) && (
        <div className="flex flex-wrap gap-2 px-5 pt-3">
          {suggestion !== null && (
            <Button kind="primary" onClick={() => { pick(tweak.id, suggestion); }}>
              Stage suggestion: {label(suggestion)}
            </Button>
          )}
          {changed !== null && (
            <Button onClick={() => { review([{ kind: "undo", subject: tweak.id }]); }}>
              Undo VIRO’s change
            </Button>
          )}
        </div>
      )}

      <Section title="Benefit">{tweak.benefit}</Section>
      <Section title="Downside">{tweak.downside}</Section>
      <Section title="How it works">{tweak.detail}</Section>

      <dl className="mx-5 mt-5 divide-y divide-rule rounded-group border border-rule bg-canvas px-3">
        <Fact name="Set now">
          {state?.current.kind === "custom"
            ? "A custom value"
            : (label(currentChoice(state)) ?? "Not available")}
        </Fact>
        {changed !== null && (
          <Fact name="Before VIRO">{label(changed.before) ?? "A custom value"}</Fact>
        )}
        <Fact name="Windows default">{label(tweak.windowsDefault)}</Fact>
        {tweak.recommended !== null && <Fact name="VIRO suggests">{label(tweak.recommended)}</Fact>}
        <Fact name="Affects">{IMPACT[tweak.impact]}</Fact>
        <Fact name="Risk">{RISK[tweak.risk]}</Fact>
        <Fact name="After applying">{RESTART[tweak.restart]}</Fact>
      </dl>

      <div className="px-5 pt-5">
        <p className="flex items-center gap-2 font-semibold">
          <TierMark tier={tweak.tier} /> {TIER[tweak.tier].name}
        </p>
        <p className="mt-0.5 text-secondary">{TIER[tweak.tier].meaning}</p>
        <Source evidence={tweak.evidence} id={tweak.id} />
      </div>

      {state !== undefined && state.settings.length > 0 && (
        <div className="px-5 pt-5">
          <h3 className="pb-1.5 font-semibold">Exact settings</h3>
          <div className="divide-y divide-rule rounded-group border border-rule bg-canvas px-3 font-mono text-12">
            {state.settings.map((setting) => (
              <p key={setting.location} className="py-2 wrap-anywhere text-secondary">
                {setting.location}
                <span className="block text-primary">{setting.value}</span>
              </p>
            ))}
          </div>
        </div>
      )}
    </aside>
  );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="px-5 pt-5">
      <h3 className="pb-0.5 font-semibold">{title}</h3>
      <p className="text-secondary">{children}</p>
    </section>
  );
}

function Fact({ name, children }: { name: string; children: ReactNode }) {
  return (
    <div className="flex justify-between gap-4 py-1.5 text-12">
      <dt className="shrink-0 text-secondary">{name}</dt>
      <dd className="text-right font-medium">{children}</dd>
    </div>
  );
}

function Source({ evidence, id }: { evidence: Evidence; id: string }) {
  if (evidence.kind === "windowsSetting") {
    return (
      <p className="mt-2 text-secondary">Windows has the same switch under {evidence.source}.</p>
    );
  }
  return (
    <button
      type="button"
      title={evidence.source}
      onClick={() => void ipc.openSource(id)}
      className="mt-2 rounded-mark text-left font-medium text-active underline decoration-active/40 underline-offset-4 hover:decoration-active"
    >
      Open the {evidence.kind === "documented" ? "documentation" : "source"} in your browser
    </button>
  );
}
