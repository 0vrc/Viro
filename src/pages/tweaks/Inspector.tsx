import { type ReactNode, useEffect } from "react";
import type { Evidence } from "../../lib/generated/Evidence";
import type { Tweak } from "../../lib/generated/Tweak";
import { ipc } from "../../lib/ipc";
import { useStore } from "../../lib/store";
import { currentChoice, isSuggested } from "../../lib/tweaks";
import { IMPACT, RESTART, RISK, TIER } from "../../lib/words";
import { Button } from "../../ui/Button";
import { TierMark } from "../../ui/TierMark";
import { TweakScale } from "./TweakRow";

export function Inspector({ tweak }: { tweak: Tweak }) {
  const state = useStore((store) => store.states?.[tweak.id]);
  const isStaged = useStore((store) => tweak.id in store.staged);
  const select = useStore((store) => store.select);
  const pick = useStore((store) => store.pick);
  const review = useStore((store) => store.review);
  const label = (id: string | null) => tweak.choices.find((choice) => choice.id === id)?.label;

  useEffect(() => {
    const close = (event: KeyboardEvent) => {
      const free = !event.defaultPrevented && document.querySelector("dialog") === null;
      if (event.key === "Escape" && free) {
        select(null);
      }
    };
    window.addEventListener("keydown", close);
    return () => { window.removeEventListener("keydown", close); };
  }, [select]);

  const changed = state?.changed ?? null;
  const suggestion = isSuggested(tweak, state) && !isStaged ? tweak.recommended : null;
  return (
    <aside
      aria-label="Details"
      className="w-[360px] shrink-0 overflow-y-auto border-l border-rule bg-panel pb-6 select-text max-[1099px]:absolute max-[1099px]:inset-y-0 max-[1099px]:right-0 max-[1099px]:z-20 max-[1099px]:border-control"
    >
      <div className="flex items-start gap-3 px-6 pt-6">
        <h2 className="flex-1 text-20 leading-snug font-semibold">{tweak.title}</h2>
        <button
          type="button"
          aria-label="Close details"
          onClick={() => { select(null); }}
          className="-mr-2 flex size-8 items-center justify-center text-secondary hover:text-active"
        >
          <svg viewBox="0 0 12 12" aria-hidden className="size-3 stroke-current" strokeWidth="1.5">
            <path d="m1 1 10 10M11 1 1 11" />
          </svg>
        </button>
      </div>
      <p className="px-6 pt-2 text-secondary">{tweak.effect}</p>
      <div className="px-6 pt-5 pb-4"><TweakScale tweak={tweak} place="details" /></div>

      {(suggestion !== null || changed !== null) && (
        <div className="flex flex-wrap gap-3 px-6 pb-5">
          {suggestion !== null && (
            <Button onClick={() => { pick(tweak.id, suggestion); }}>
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

      <dl className="border-t border-rule px-6 py-4">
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

      <div className="border-t border-rule px-6 py-4">
        <p className="flex items-center gap-2 font-medium">
          <TierMark tier={tweak.tier} /> {TIER[tweak.tier].name}
        </p>
        <p className="mt-1 text-secondary">{TIER[tweak.tier].meaning}</p>
        <Source evidence={tweak.evidence} id={tweak.id} />
      </div>

      {state !== undefined && state.settings.length > 0 && (
        <div className="border-t border-rule px-6 py-4">
          <h3 className="pb-2 text-12 text-tertiary">Exact settings</h3>
          {state.settings.map((setting) => (
            <p key={setting.location} className="pb-2 font-mono text-12 wrap-anywhere text-secondary">
              {setting.location}
              <span className="block text-primary">{setting.value}</span>
            </p>
          ))}
        </div>
      )}
    </aside>
  );
}

function Section({ title, children }: { title: string; children: ReactNode }) {
  return (
    <section className="border-t border-rule px-6 py-4">
      <h3 className="pb-1 text-12 text-tertiary">{title}</h3>
      <p>{children}</p>
    </section>
  );
}

function Fact({ name, children }: { name: string; children: ReactNode }) {
  return (
    <div className="flex justify-between gap-4 py-1">
      <dt className="shrink-0 text-secondary">{name}</dt>
      <dd className="text-right">{children}</dd>
    </div>
  );
}

function Source({ evidence, id }: { evidence: Evidence; id: string }) {
  if (evidence.kind === "windowsSetting") {
    return (
      <p className="mt-3 text-secondary">Windows has the same switch under {evidence.source}.</p>
    );
  }
  return (
    <button
      type="button"
      title={evidence.source}
      onClick={() => void ipc.openSource(id)}
      className="mt-3 text-left underline decoration-control underline-offset-4 hover:decoration-active"
    >
      Open the {evidence.kind === "documented" ? "documentation" : "source"} in your browser
    </button>
  );
}
