import { useState } from "react";
import type { StartupEntry } from "../../lib/generated/StartupEntry";
import type { StartupSource } from "../../lib/generated/StartupSource";
import { ipc } from "../../lib/ipc";
import { useStore } from "../../lib/store";
import { useReading } from "../../lib/useReading";
import { PageHeader } from "../../ui/Page";
import { Scale } from "../../ui/Scale";
import { Tabs } from "../../ui/Tabs";

const SOURCE: Record<StartupSource, string> = {
  userRun: "Your account",
  userFolder: "Your Startup folder",
  storeApp: "Store app",
  machineRun: "Every account",
  machineRun32: "Every account",
  machineFolder: "Startup folder for every account",
  task: "Scheduled task",
};

const CHOICES = [{ id: "off", label: "Off" }, { id: "on", label: "On" }];

type Show = "on" | "off" | "all";

export function StartupPage() {
  const [show, setShow] = useState<Show>("on");
  const { value, failure } = useReading(ipc.startup, useStore((store) => store.revision));
  const staged = useStore((store) => store.staged);
  const entries = value ?? [];
  const on = entries.filter((entry) => entry.enabled);
  const shown = entries.filter(
    // A staged row stays in view, so it can be changed back.
    (entry) => show === "all" || entry.enabled === (show === "on") || entry.subject in staged,
  );
  return (
    <>
      <PageHeader title="Startup" />
      <p className="px-8 pb-3 text-secondary">
        Programs that start when you sign in. Switching one off does not remove it, and you can still open it yourself.
      </p>
      <Tabs
        label="Show"
        tabs={[
          ["on", `On (${String(on.length)})`],
          ["off", `Off (${String(entries.length - on.length)})`],
          ["all", "All"],
        ]}
        current={show}
        onPick={setShow}
      />
      <div className="relative min-h-0 flex-1 overflow-y-auto pb-10">
        {value === null && <p className="px-8 py-6 text-secondary">{failure ?? "Reading"}</p>}
        {shown.map((entry) => <Row key={entry.subject} entry={entry} />)}
        {value !== null && shown.length === 0 && (
          <p className="px-8 py-10 text-15 text-secondary">Nothing here.</p>
        )}
      </div>
    </>
  );
}

function Row({ entry }: { entry: StartupEntry }) {
  const staged = useStore((store) => store.staged[entry.subject]);
  const stageOther = useStore((store) => store.stageOther);
  const current = entry.enabled ? "on" : "off";
  const other = entry.enabled ? "off" : "on";
  const pick = (choice: string) => {
    if (choice === current) {
      stageOther(entry.subject, null);
    } else {
      stageOther(
        entry.subject,
        entry.changed
          ? { kind: "undo", subject: entry.subject }
          : { kind: "startup", item: entry.item, enabled: choice === "on" },
      );
    }
  };
  return (
    <div className="relative grid min-h-15 grid-cols-[minmax(0,720px)_176px] items-center gap-6 border-b border-rule px-8 py-2">
      {staged !== undefined && <span aria-hidden className="absolute inset-y-0 left-0 w-[3px] bg-active" />}
      <div className="min-w-0 select-text">
        <p className="truncate text-15 font-medium">{entry.title}</p>
        <p className="truncate text-secondary" title={entry.command}>
          {SOURCE[entry.item.source]}
          {entry.command !== "" && <span className="pl-3 font-mono text-12 text-tertiary">{entry.command}</span>}
        </p>
        {entry.warning !== null && <p>{entry.warning}</p>}
      </div>
      <Scale
        label={`${entry.title} at startup`}
        name={entry.subject}
        choices={CHOICES}
        current={current}
        wanted={staged === undefined ? current : other}
        before={entry.changed ? other : null}
        onPick={pick}
      />
    </div>
  );
}
