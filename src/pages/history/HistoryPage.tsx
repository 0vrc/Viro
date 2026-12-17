import { useState } from "react";
import { describeError } from "../../lib/errors";
import type { Entry } from "../../lib/generated/Entry";
import { ipc } from "../../lib/ipc";
import { useStore } from "../../lib/store";
import { count, when } from "../../lib/words";
import { Button } from "../../ui/Button";
import { Alert, Empty } from "../../ui/Notice";
import { PageHeader } from "../../ui/Page";

export function HistoryPage() {
  const history = useStore((store) => store.history);
  const review = useStore((store) => store.review);
  const open = useStore((store) => store.open);
  const subjects = [
    ...new Set((history ?? []).filter((entry) => entry.undoable).map((entry) => entry.subject)),
  ];
  const interrupted = history?.some((entry) => entry.outcome === null) ?? false;

  return (
    <>
      <PageHeader title="History">
        {subjects.length > 0 && (
          <Button
            onClick={() => { review(subjects.map((subject) => ({ kind: "undo", subject }))); }}
          >
            Undo everything
          </Button>
        )}
      </PageHeader>
      {interrupted && <Interrupted />}
      <p className="border-b border-rule px-8 pb-4 text-secondary">
        {subjects.length > 0
          ? `VIRO holds ${count(subjects.length, "change")}. Undo returns each one to the exact value it had before VIRO.`
          : "Every change VIRO makes is listed here, with the value it replaced."}
      </p>
      <div className="relative min-h-0 flex-1 overflow-y-auto pb-10">
        {history === null && <p className="px-8 py-6 text-secondary">Reading</p>}
        {history?.length === 0 && (
          <Empty action={<Button onClick={() => { open("tweaks"); }}>Look at the tweaks</Button>}>
            No changes yet. VIRO has not touched this PC.
          </Empty>
        )}
        <ol>{history?.map((entry) => <Row key={entry.id} entry={entry} />)}</ol>
      </div>
    </>
  );
}

function Row({ entry }: { entry: Entry }) {
  const review = useStore((store) => store.review);
  const latest = useStore((store) =>
    store.history?.find((other) => other.subject === entry.subject),
  );
  return (
    <li className="relative border-b border-rule">
      <details className="group">
        <summary className="grid min-h-13 cursor-default grid-cols-[10px_minmax(0,1fr)_auto] items-center gap-4 py-2 pr-32 pl-8 -outline-offset-2 hover:bg-panel">
          <svg
            viewBox="0 0 6 10"
            aria-hidden
            className="h-2.5 fill-none stroke-tertiary group-open:rotate-90"
            strokeWidth="1.5"
          >
            <path d="m1 1 4 4-4 4" />
          </svg>
          <span className="min-w-0">
            <span className="block truncate text-15 font-medium">{entry.title}</span>
            <span className="block truncate text-secondary">{summary(entry)}</span>
          </span>
          <time className="text-secondary" dateTime={new Date(entry.at).toISOString()}>
            {when(entry.at)}
          </time>
        </summary>
        <div className="pr-8 pb-4 pl-[58px] font-mono text-12 select-text">
          {entry.lines.map((line) => (
            <div key={line.location} className="pt-2">
              <p className="wrap-anywhere text-tertiary">{line.location}</p>
              <p className="wrap-anywhere">
                <span className="text-secondary">{line.before}</span>
                <span aria-label="became" className="px-2 text-tertiary">→</span>
                {line.after}
              </p>
            </div>
          ))}
        </div>
      </details>
      {entry.undoable && latest?.id === entry.id && (
        <Button
          aria-label={`Undo ${entry.title}`}
          className="absolute top-2.5 right-8"
          onClick={() => { review([{ kind: "undo", subject: entry.subject }]); }}
        >
          Undo
        </Button>
      )}
    </li>
  );
}

function summary({ action, choice, outcome, administrator }: Entry): string {
  const what = action === "undo" ? "Returned to the value before VIRO" : `Set to ${choice}`;
  const who = administrator ? " for every account" : "";
  if (outcome === null) {
    return `${what}${who}. Interrupted.`;
  }
  switch (outcome.kind) {
    case "verified":
      return `${what}${who}`;
    case "rolledBack":
      return `Not applied, and put back. ${outcome.reason}.`;
    case "incomplete":
      return `Stopped part-way. ${outcome.reason}. Check: ${outcome.left.join(", ")}.`;
  }
}

/** A change to the whole PC stopped half-way. Its process repairs it on start. */
function Interrupted() {
  const refresh = useStore((store) => store.refresh);
  const [failure, setFailure] = useState<string | null>(null);
  const repair = async () => {
    try {
      await ipc.repair();
      setFailure(null);
      await refresh();
    } catch (error) {
      setFailure(describeError(error));
    }
  };
  return (
    <Alert
      action={
        <button type="button" className="underline outline-canvas" onClick={() => void repair()}>
          Repair
        </button>
      }
    >
      {failure ?? "VIRO stopped while it was changing this PC. Repair puts the old values back."}
    </Alert>
  );
}
