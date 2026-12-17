import type { ReactNode } from "react";
import type { Report } from "../../lib/generated/Report";
import { ipc } from "../../lib/ipc";
import { useStore } from "../../lib/store";
import { isSuggested } from "../../lib/tweaks";
import { useReading } from "../../lib/useReading";
import { Button } from "../../ui/Button";
import { Findings } from "../system/Findings";
import { hardware } from "../system/hardware";

export function OverviewPage() {
  const { value, failure } = useReading(ipc.machine, useStore((store) => store.revision));
  return (
    <div className="relative min-h-0 flex-1 overflow-y-auto">
      <header className="px-8 pt-8 pb-6">
        <h1 className="text-32 leading-tight font-semibold">{value ? name(value.report) : "This PC"}</h1>
        <p className="mt-1 h-5 text-secondary select-text">
          {value && `${value.report.windows.name}, build ${value.report.windows.build}`}
        </p>
      </header>
      {failure !== null && <p role="alert" className="px-8 pb-6">{failure}</p>}
      <div className="grid grid-cols-[minmax(0,5fr)_minmax(0,6fr)] border-t border-rule">
        <div className="border-r border-rule">
          <Next />
        </div>
        <section aria-label="Hardware" className="px-8 py-6">
          <dl className="select-text">
            {(value ? hardware(value.report) : PENDING).map(({ label, value, detail }) => (
              <div key={label} className="grid grid-cols-[96px_minmax(0,1fr)] gap-4 border-b border-rule py-2.5 last:border-b-0">
                <dt className="text-secondary">{label}</dt>
                <dd>
                  <span className="text-15 font-medium">{value}</span>
                  {detail !== "" && <span className="block text-secondary">{detail}</span>}
                </dd>
              </div>
            ))}
          </dl>
        </section>
      </div>
      {value && value.findings.length > 0 && (
        <section className="border-t border-rule px-8 py-6">
          <h2 className="pb-2 text-20 font-semibold">Worth a look</h2>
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
  const catalog = useStore((store) => store.catalog);
  const states = useStore((store) => store.states);
  const history = useStore((store) => store.history);
  const open = useStore((store) => store.open);
  const setFilter = useStore((store) => store.setFilter);
  if (catalog === null || states === null) {
    return <p className="px-8 py-6 text-secondary">Reading your settings</p>;
  }
  const suggested = catalog.tweaks.filter((tweak) => isSuggested(tweak, states[tweak.id])).length;
  const held = new Set((history ?? []).filter((entry) => entry.undoable).map((entry) => entry.subject)).size;
  const restarts = Object.values(states).filter((state) => state.restartPending).length;
  const show = (filter: "suggested" | "changed") => {
    setFilter({ category: null, query: "", show: filter });
    open("tweaks");
  };
  return (
    <>
      <Fact
        number={suggested}
        text={suggested === 0 ? "Every recommended setting is in use." : `recommended ${suggested === 1 ? "setting is" : "settings are"} not in use.`}
        action={suggested > 0 && <Button kind="primary" onClick={() => { show("suggested"); }}>Look at them</Button>}
      />
      <Fact
        number={held}
        text={held === 0 ? "VIRO has not changed this PC." : `${held === 1 ? "change" : "changes"} made by VIRO. Each can be undone.`}
        action={held > 0 && <Button onClick={() => { open("history"); }}>Open history</Button>}
      />
      {restarts > 0 && (
        <Fact number={restarts} text={`${restarts === 1 ? "change waits" : "changes wait"} for a restart.`} />
      )}
    </>
  );
}

function Fact({ number, text, action }: { number: number; text: string; action?: ReactNode }) {
  return (
    <div className="flex min-h-24 items-center gap-5 border-b border-rule px-8 py-5 last:border-b-0">
      <p className="w-10 shrink-0 text-32 leading-none font-semibold">{number}</p>
      <p className="min-w-0 flex-1 text-15">{text}</p>
      {action}
    </div>
  );
}
