import type { ReactNode } from "react";
import type { Report } from "../../lib/generated/Report";
import { ipc } from "../../lib/ipc";
import { useStore } from "../../lib/store";
import { isSuggested } from "../../lib/tweaks";
import { useReading } from "../../lib/useReading";
import { count } from "../../lib/words";
import { Button } from "../../ui/Button";
import { Findings } from "../system/Findings";
import { hardware } from "../system/hardware";
import { Register } from "./Register";

export function OverviewPage() {
  const { value, failure } = useReading(ipc.machine, useStore((store) => store.revision));
  const catalog = useStore((store) => store.catalog);
  const states = useStore((store) => store.states);
  return (
    <div className="relative min-h-0 flex-1 overflow-y-auto pb-6">
      <header className="flex flex-wrap items-baseline justify-between gap-x-6 px-6 pt-6 pb-5">
        <h1 className="display text-32 leading-tight font-medium">{value ? name(value.report) : "This PC"}</h1>
        <p className="h-5 text-secondary select-text">
          {value && `${value.report.windows.name}, build ${value.report.windows.build}`}
        </p>
      </header>
      {failure !== null && <p role="alert" className="px-6 pb-6">{failure}</p>}
      <section aria-label="Hardware" className="border-t border-rule px-6">
        <dl className="grid grid-cols-3 gap-x-6 select-text">
          {(value ? hardware(value.report) : PENDING).map(({ label, value, detail }, index) => (
            <div key={label} className={`min-w-0 py-3 ${index > 2 ? "border-t border-rule" : ""}`}>
              <dt className="text-11 text-tertiary">{label}</dt>
              <dd>
                <span className="block truncate font-medium" title={value}>{value}</span>
                <span className="block min-h-[18px] truncate text-12 text-secondary" title={detail}>{detail}</span>
              </dd>
            </div>
          ))}
        </dl>
      </section>
      {catalog !== null && states !== null && (
        <>
          <Register tweaks={catalog.tweaks} states={states} />
          <Next />
        </>
      )}
      {value && value.findings.length > 0 && (
        <section aria-label="Worth a look" className="px-6">
          <Findings findings={value.findings} />
        </section>
      )}
    </div>
  );
}

const PENDING = ["Processor", "Graphics", "Memory", "Display", "Storage", "Network"].map(
  (label) => ({ label, value: "Reading", detail: "" }),
);

function name(report: Report): string {
  const board = report.board.kind === "known" ? report.board.value : null;
  return [board?.computer, board?.board].find((text) => text !== undefined && text !== "") ?? "This PC";
}

/** What to do here, from the state of the tweaks and the history. */
function Next() {
  const tweaks = useStore((store) => store.catalog?.tweaks) ?? [];
  const states = useStore((store) => store.states) ?? {};
  const history = useStore((store) => store.history);
  const open = useStore((store) => store.open);
  const suggested = tweaks.filter((tweak) => isSuggested(tweak, states[tweak.id])).length;
  const held = new Set((history ?? []).filter((entry) => entry.undoable).map((entry) => entry.subject)).size;
  const restarts = Object.values(states).filter((state) => state.restartPending).length;
  return (
    <section aria-label="Next steps" className="px-6">
      <Fact
        title={suggested === 0 ? "Every recommended setting is in use" : `${count(suggested, "recommended setting")} not in use`}
        note={suggested === 0 ? "VIRO has nothing to suggest for this PC." : "Each one shows its downside before you pick it."}
        action={suggested > 0 && <Button kind="primary" onClick={() => { open("tweaks", "suggested"); }}>Look at them</Button>}
      />
      <Fact
        title={held === 0 ? "VIRO has not changed this PC" : `${count(held, "change")} made by VIRO`}
        note={held === 0 ? "History keeps every change you make, with the value from before." : "Undo returns the exact value from before."}
        action={held > 0 && <Button onClick={() => { open("history"); }}>Open history</Button>}
      />
      {restarts > 0 && (
        <Fact title={`${count(restarts, "change")} waiting for a restart`} note="Restart Windows when it suits you." />
      )}
    </section>
  );
}

function Fact({ title, note, action }: { title: string; note: string; action?: ReactNode }) {
  return (
    <div className="flex min-h-13 items-center gap-6 border-t border-rule py-2">
      <div className="min-w-0 flex-1">
        <h2 className="font-medium">{title}</h2>
        <p className="text-12 text-secondary">{note}</p>
      </div>
      {action}
    </div>
  );
}
