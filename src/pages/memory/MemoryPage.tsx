import { useEffect, useLayoutEffect, useRef, useState } from "react";
import { describeError } from "../../lib/errors";
import type { MemoryNow } from "../../lib/generated/MemoryNow";
import { ipc } from "../../lib/ipc";
import { nothingCleaned, percent, useMemory } from "../../lib/memory";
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
  const { view, unread, problem, busy, read, change, clean, forget } = useMemory();
  const revision = useStore((store) => store.revision);
  const own = useReading(ipc.ownEntries, revision);
  const [now, setNow] = useState<MemoryNow | null>(null);
  const [failure, setFailure] = useState<string | null>(null);
  const [opened] = useState(() => Date.now());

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
  useEffect(() => forget, [forget]);

  const cleaning = busy || now?.cleaning === true;
  // The button is disabled during a clean and loses the focus, so it gets it back.
  const button = useRef<HTMLButtonElement>(null);
  const focused = useRef(false);
  useLayoutEffect(() => {
    if (cleaning) {
      focused.current = document.activeElement === button.current;
    } else if (focused.current && document.activeElement === document.body) {
      button.current?.focus();
    }
  }, [cleaning]);

  const nothing = view?.settings.areas.length === 0;
  const hint = nothing
    ? "Select what to clean first."
    : view?.allowed === false ? "Windows will ask for permission." : null;
  const last = view?.cleans[0];
  let news = "";
  if (cleaning) {
    news = "Cleaning memory.";
  } else if (last !== undefined && last.at > opened) {
    news = nothingCleaned(last)
      ? "Nothing was cleaned."
      : `${percent(last.after)} of the memory is in use now. It was ${percent(last.before)}.`;
  }
  const alert =
    unread ?? failure ?? own.failure ?? (problem?.change.shortcut === undefined ? problem?.reason : undefined);
  return (
    <>
      {view !== null && alert !== undefined && <Alert>{alert}</Alert>}
      <PageHeader
        title="Memory"
        note="Windows uses spare memory for files it may need again, and empties it as soon as a program needs the room. Cleaning empties it now. That rarely makes a PC faster, and what was cleaned has to be read again."
      >
        {hint !== null && <p id="memory-hint" className="text-secondary">{hint}</p>}
        <p role="status" className="sr-only">{news}</p>
        <Button
          ref={button}
          kind="primary"
          className="min-w-32"
          aria-describedby={hint === null ? undefined : "memory-hint"}
          disabled={view === null || cleaning || nothing}
          onClick={() => void clean()}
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
