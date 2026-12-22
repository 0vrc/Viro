import { useEffect, useRef, useState } from "react";
import { describeError } from "../../lib/errors";
import type { MemoryNow } from "../../lib/generated/MemoryNow";
import { ipc } from "../../lib/ipc";
import { useMemory } from "../../lib/memory";
import { useStore } from "../../lib/store";
import { useReading } from "../../lib/useReading";
import { Button } from "../../ui/Button";
import { Group } from "../../ui/Group";
import { Alert, Waiting } from "../../ui/Notice";
import { PageHeader } from "../../ui/Page";
import { Switch } from "../../ui/Switch";
import { Areas } from "./Areas";
import { ByItself } from "./ByItself";
import { LastClean, PastCleans } from "./Cleans";
import { InUse } from "./InUse";
import { ShortcutGroup } from "./ShortcutGroup";

export function MemoryPage() {
  const { view, unread, problem, busy, read, change, clean } = useMemory();
  const revision = useStore((store) => store.revision);
  const own = useReading(ipc.ownEntries, revision);
  const [now, setNow] = useState<MemoryNow | null>(null);
  const [failure, setFailure] = useState<string | null>(null);

  // Starts again when a clean ends, so the bar does not wait two seconds.
  useEffect(() => {
    let timer = 0;
    let open = true;
    const look = async () => {
      try {
        const now = await ipc.memoryNow();
        if (open) {
          setNow(now);
          setFailure(null);
        }
      } catch (error) {
        if (open) {
          setFailure(describeError(error));
        }
      }
      if (open) {
        timer = window.setTimeout(() => void look(), 2000);
      }
    };
    void look();
    return () => {
      open = false;
      window.clearTimeout(timer);
    };
  }, [busy]);

  // A clean by the schedule or the shortcut changes the revision of VIRO.
  useEffect(() => {
    void read();
  }, [read, revision, now?.revision]);

  const cleaning = busy || now?.cleaning === true;
  const nothing = view?.settings.areas.length === 0;
  // A disabled button loses the focus, so it gets it back.
  const button = useRef<HTMLButtonElement>(null);
  const focused = useRef(false);
  useEffect(() => {
    if (!cleaning && focused.current) {
      focused.current = false;
      if (document.activeElement === document.body) {
        button.current?.focus();
      }
    }
  }, [cleaning]);

  const alert = unread ?? failure ?? (problem?.change.shortcut === undefined ? problem?.reason : undefined);
  return (
    <>
      {view !== null && alert !== undefined && <Alert>{alert}</Alert>}
      <PageHeader
        title="Memory"
        note="Windows fills free memory with files it may need again, and gives it up as soon as a program asks. Cleaning gives it back at once. It rarely makes a PC faster, and what was cleared has to be read again."
      >
        {nothing && <p id="memory-why" className="text-secondary">Select what to clean first.</p>}
        <p role="status" className="sr-only">{cleaning ? "Cleaning memory." : ""}</p>
        <Button
          ref={button}
          kind="primary"
          className="min-w-32"
          aria-describedby={nothing ? "memory-why" : undefined}
          disabled={view === null || cleaning || nothing}
          onClick={() => {
            focused.current = true;
            void clean();
          }}
        >
          {cleaning ? "Cleaning" : "Clean memory"}
        </Button>
      </PageHeader>
      <div className="@container page-scroll px-page">
        {view === null && <Waiting failure={unread} />}
        {view !== null && (
          <div className="grid max-w-5xl gap-gap">
            {now === null ? (
              <Waiting failure={failure} />
            ) : (
              <InUse memory={now.memory} limit={view.settings.atLimit ? view.settings.limit : null} />
            )}
            {view.cleans[0] !== undefined && <LastClean clean={view.cleans[0]} areas={view.areas} />}
            <Areas view={view} />
            <ByItself view={view} task={own.value?.find(({ entry }) => entry === "memoryTask")} />
            <ShortcutGroup view={view} />
            <Group title="After a clean">
              <Switch
                title="Show a notification"
                detail="For cleans that were not started on this page. It can get in the way of what you are doing."
                checked={view.settings.notify}
                onChange={(notify) => void change({ notify })}
              />
            </Group>
            <PastCleans cleans={view.cleans} areas={view.areas} />
          </div>
        )}
      </div>
    </>
  );
}
