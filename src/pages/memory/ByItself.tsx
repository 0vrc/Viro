import { useRef } from "react";
import type { MemoryView } from "../../lib/generated/MemoryView";
import type { OwnEntry } from "../../lib/generated/OwnEntry";
import { minutes, steps, useMemory } from "../../lib/memory";
import { Button } from "../../ui/Button";
import { Group } from "../../ui/Group";
import { Icon } from "../../ui/Icon";
import { Select } from "../../ui/Select";
import { Switch } from "../../ui/Switch";
import { OwnRow } from "./OwnRow";

const LIMITS = [50, 55, 60, 65, 70, 75, 80, 85, 90, 95];
const INTERVALS = [5, 10, 15, 30, 45, 60, 120, 180, 240, 360, 720, 1440];

export function ByItself({ view, task }: { view: MemoryView; task: OwnEntry | undefined }) {
  const change = useMemory((memory) => memory.change);
  const allow = useMemory((memory) => memory.allow);
  const permission = useRef<HTMLDivElement>(null);
  const { settings } = view;
  const on = settings.atLimit || settings.atInterval;
  const freezing = settings.areas.every((area) => view.areas.find((info) => info.area === area)?.freezes);
  return (
    <Group
      title="Clean by itself"
      note={'VIRO has to be running, so see "Close to the tray" in Settings. Nothing runs while a full screen game or program is in front. After any clean, the limit waits at least five minutes, and until use has dropped back to it.'}
    >
      {on && !view.allowed && (
        <div ref={permission} role="status" className="flex items-center gap-3 bg-warn/12 px-4 py-2.5">
          <Icon name="warning" className="size-4 text-warn" />
          <p className="min-w-0 flex-1">
            <span className="block font-medium">VIRO needs permission first.</span>
            <span className="block text-12 text-secondary">
              Until then nothing is cleaned by itself. Windows asks once, and it lasts until VIRO closes.
            </span>
          </p>
          <Button
            onClick={() => {
              // The button goes away with its row, so the focus moves to the first switch.
              const group = permission.current?.parentElement;
              void allow().then(() => {
                if (document.activeElement === document.body) {
                  group?.querySelector<HTMLElement>("[role=switch]")?.focus();
                }
              });
            }}
          >
            Give permission
          </Button>
        </div>
      )}
      {on && freezing && (
        <p className="flex items-center gap-3 bg-warn/12 px-4 py-2.5 font-medium">
          <Icon name="warning" className="size-4 text-warn" />
          {settings.areas.length === 0
            ? "Nothing would be cleaned, because nothing is selected."
            : "Nothing would be cleaned. Every selected part runs only when you ask."}
        </p>
      )}
      <Switch
        title="When memory use passes the limit"
        detail="A program that needs the memory takes it again, and may have to read its files again."
        checked={settings.atLimit}
        onChange={(atLimit) => void change({ atLimit })}
      >
        <Select
          aria-label="Limit"
          className="w-32"
          value={settings.limit}
          onChange={(event) => void change({ limit: Number(event.target.value) })}
        >
          {steps(LIMITS, settings.limit).map((limit) => <option key={limit} value={limit}>{limit}%</option>)}
        </Select>
      </Switch>
      <Switch
        title="At regular intervals"
        detail="Cleans whether memory is short or not. Each time, what was cleaned has to be read again."
        checked={settings.atInterval}
        onChange={(atInterval) => void change({ atInterval })}
      >
        <Select
          aria-label="Time between cleans"
          className="w-32"
          value={settings.interval}
          onChange={(event) => void change({ interval: Number(event.target.value) })}
        >
          {steps(INTERVALS, settings.interval).map((time) => <option key={time} value={time}>{minutes(time)}</option>)}
        </Select>
      </Switch>
      {task !== undefined && (
        <OwnRow
          entry={task}
          title="Clean memory without a prompt"
          note="One Windows prompt creates a scheduled task that runs VIRO's memory cleaning as SYSTEM. It can do nothing else, and UAC stays as it is. Anyone who is signed in to this PC can then start a clean. Undo removes the task."
        />
      )}
    </Group>
  );
}
