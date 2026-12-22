import { useState } from "react";
import type { StartupEntry } from "../../lib/generated/StartupEntry";
import type { StartupSource } from "../../lib/generated/StartupSource";
import { ipc } from "../../lib/ipc";
import { useStore } from "../../lib/store";
import { useReading } from "../../lib/useReading";
import { Group, StagedMark } from "../../ui/Group";
import { Icon } from "../../ui/Icon";
import { Empty, Waiting } from "../../ui/Notice";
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
  const count = (enabled: boolean) => value?.filter((entry) => entry.enabled === enabled).length ?? null;
  const shown = (value ?? []).filter(
    // A staged row stays in view, so it can be changed back.
    (entry) => show === "all" || entry.enabled === (show === "on") || entry.subject in staged,
  );
  return (
    <>
      <PageHeader
        title="Startup"
        note="Programs that start when you sign in. Switching one off does not remove it, and you can still open it yourself."
      />
      <Tabs
        label="Show"
        tabs={[
          ["on", "On", count(true)],
          ["off", "Off", count(false)],
          ["all", "All", value?.length ?? null],
        ]}
        current={show}
        onPick={setShow}
      />
      <div className="page-scroll px-page">
        {value === null && <Waiting failure={failure} />}
        {shown.length > 0 && (
          <Group>
            {shown.map((entry) => <Row key={entry.subject} entry={entry} />)}
          </Group>
        )}
        {value !== null && shown.length === 0 && <Empty>Nothing here.</Empty>}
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
    <div className="lazy-row relative grid grid-cols-[minmax(0,1fr)_11rem] items-center gap-6 px-4 py-1.5 transition-colors hover:bg-hover">
      {staged !== undefined && <StagedMark />}
      <div className="min-w-0 select-text">
        <p className="truncate leading-[18px] font-medium" title={entry.title}>{entry.title}</p>
        <p className="truncate text-12 leading-4 text-secondary" title={entry.command}>
          {SOURCE[entry.item.source]}
          {entry.command !== "" && <span className="pl-3 font-mono text-11 text-tertiary">{entry.command}</span>}
        </p>
        {entry.warning !== null && (
          <p className="flex items-start gap-1.5 pt-0.5 text-12 leading-4 text-warn">
            <Icon name="warning" className="mt-px size-3.5" />
            <span className="min-w-0 wrap-break-word">{entry.warning}</span>
          </p>
        )}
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
