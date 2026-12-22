import type { Report } from "../../lib/generated/Report";
import { ipc } from "../../lib/ipc";
import { useStore } from "../../lib/store";
import { isSuggested } from "../../lib/tweaks";
import { useReading } from "../../lib/useReading";
import { count } from "../../lib/words";
import { Button } from "../../ui/Button";
import { Group, Row } from "../../ui/Group";
import { Problem } from "../../ui/Notice";
import { Findings } from "../system/Findings";
import { hardware, type Reading } from "../system/hardware";
import { Readings } from "../system/Readings";
import { Register } from "./Register";

export function OverviewPage() {
  const { value, failure } = useReading(ipc.machine, useStore((store) => store.revision));
  const catalog = useStore((store) => store.catalog);
  const states = useStore((store) => store.states);
  const isRead = catalog !== null && states !== null;
  return (
    <div className="@container page-scroll px-page">
      <header className="pt-6 pb-5 select-text">
        <h1 className="display text-28 leading-9 font-semibold">{value ? name(value.report) : "This PC"}</h1>
        <p className="min-h-5 text-secondary">
          {value && `${value.report.windows.name}, build ${value.report.windows.build}`}
        </p>
      </header>
      {failure !== null && <Problem>{failure}</Problem>}
      <div className="grid items-start gap-gap @min-[52rem]:grid-cols-2">
        {isRead && <Register tweaks={catalog.tweaks} states={states} />}
        <div className="grid min-w-0 gap-gap">
          {isRead && <Next />}
          {value && value.findings.length > 0 && <Findings findings={value.findings} />}
        </div>
        {(value !== null || failure === null) && (
          <Group title="Hardware">
            <Readings readings={value ? hardware(value.report) : PENDING} />
          </Group>
        )}
      </div>
    </div>
  );
}

const PENDING: Reading[] = (
  [
    ["system", "Processor"],
    ["graphics", "Graphics"],
    ["memory", "Memory"],
    ["display", "Display"],
    ["storage", "Storage"],
    ["network", "Network"],
  ] as const
).map(([icon, label]) => ({ icon, label, value: "Reading", detail: "" }));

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
    <Group title="Next steps">
      <Row
        title={suggested === 0 ? "Every recommended setting is in use" : `${count(suggested, "recommended setting")} not in use`}
        note={suggested === 0 ? "VIRO has nothing to suggest for this PC." : "Each one shows its downside before you pick it."}
      >
        {suggested > 0 && <Button kind="primary" onClick={() => { open("tweaks", "suggested"); }}>Look at them</Button>}
      </Row>
      <Row
        title={held === 0 ? "VIRO has not changed this PC" : `${count(held, "change")} made by VIRO`}
        note={held === 0 ? "History keeps every change you make, with the value from before." : "Undo returns the exact value from before."}
      >
        {held > 0 && <Button onClick={() => { open("history"); }}>Open history</Button>}
      </Row>
      {restarts > 0 && (
        <Row title={`${count(restarts, "change")} waiting for a restart`} note="Restart Windows when it suits you." />
      )}
    </Group>
  );
}
