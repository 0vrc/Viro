import { useState } from "react";
import { describeError } from "../../lib/errors";
import type { Entry } from "../../lib/generated/Entry";
import { ipc } from "../../lib/ipc";
import { useStore } from "../../lib/store";
import { count, when } from "../../lib/words";
import { Button } from "../../ui/Button";
import { Arrow } from "../../ui/Group";
import { Icon, type IconName } from "../../ui/Icon";
import { Alert, Empty, Waiting } from "../../ui/Notice";
import { PageHeader } from "../../ui/Page";
import { Path } from "../../ui/Path";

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
      {interrupted && <Interrupted />}
      <PageHeader
        title="History"
        note={
          subjects.length > 0
            ? `VIRO holds ${count(subjects.length, "change")}. Undo returns each one to the exact value it had before VIRO.`
            : "Every change VIRO makes is listed here, with the value it replaced."
        }
      >
        {subjects.length > 0 && (
          <Button
            onClick={() => { review(subjects.map((subject) => ({ kind: "undo", subject }))); }}
          >
            Undo everything
          </Button>
        )}
      </PageHeader>
      <div className="page-scroll px-page">
        {history === null && <Waiting failure={null} />}
        {history?.length === 0 && (
          <Empty action={<Button onClick={() => { open("tweaks"); }}>Look at the tweaks</Button>}>
            No changes yet. VIRO has not touched this PC.
          </Empty>
        )}
        {history !== null && history.length > 0 && (
          <ol className="divide-y divide-rule overflow-hidden rounded-group border border-rule bg-panel">
            {history.map((entry) => <Row key={entry.id} entry={entry} />)}
          </ol>
        )}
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
    <li className="lazy-row relative">
      <details className="group">
        <summary className="grid min-h-row cursor-default grid-cols-[auto_auto_minmax(0,1fr)_auto] items-center gap-3 py-1 pr-24 pl-4 -outline-offset-2 hover:bg-hover">
          <Arrow />
          <OutcomeIcon {...entry} />
          <span className="min-w-0">
            <span className="block truncate font-medium" title={entry.title}>{entry.title}</span>
            <span className="block truncate text-12 text-secondary group-open:wrap-anywhere group-open:whitespace-normal">
              {summary(entry)}
            </span>
          </span>
          <time className="text-12 text-secondary tabular-nums" dateTime={new Date(entry.at).toISOString()}>
            {when(entry.at)}
          </time>
        </summary>
        {/* The left padding is the arrow, the icon and their gaps, so this lines up with the title. */}
        <div className="grid gap-2 pt-1 pr-4 pb-3 pl-17 font-mono text-12 select-text">
          {entry.lines.map((line) => (
            <div key={line.location}>
              <p className="wrap-anywhere text-11 text-tertiary"><Path>{line.location}</Path></p>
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
          // Centred on the closed row. It stays there when the row opens.
          className="absolute top-[calc((var(--spacing-row)-var(--spacing-control))/2)] right-4 w-16"
          onClick={() => { review([{ kind: "undo", subject: entry.subject }]); }}
        >
          Undo
        </Button>
      )}
    </li>
  );
}

/** Repeats in a shape what the words beside it say. */
function OutcomeIcon({ action, outcome }: Entry) {
  const [name, colour]: [IconName, string] =
    outcome === null
      ? ["warning", "text-danger"]
      : outcome.kind !== "verified"
        ? ["warning", "text-warn"]
        : action === "undo"
          ? ["restart", "text-secondary"]
          : ["check", "text-good"];
  return <Icon name={name} className={`size-4 ${colour}`} />;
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
        <Button onClick={() => void repair()}>Repair</Button>
      }
    >
      {failure ?? "VIRO stopped while it was changing this PC. Repair puts the old values back."}
    </Alert>
  );
}
