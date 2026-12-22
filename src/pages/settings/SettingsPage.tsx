import { useEffect, useState } from "react";
import icon from "../../../brand/icon.svg";
import type { Verdict } from "../../lib/generated/Verdict";
import { ipc } from "../../lib/ipc";
import { useMemory } from "../../lib/memory";
import { usePreferences, useStore } from "../../lib/store";
import { useReading } from "../../lib/useReading";
import { Button } from "../../ui/Button";
import { Dialog } from "../../ui/Dialog";
import { Group } from "../../ui/Group";
import { Problem } from "../../ui/Notice";
import { PageHeader } from "../../ui/Page";
import { Switch } from "../../ui/Switch";
import { OwnRow } from "../memory/OwnRow";
import { Appearance } from "./Appearance";

const VERDICT: Record<Verdict, string> = {
  placebo: "Does nothing",
  unproven: "Not proven",
  harmful: "Harmful",
  blocked: "Windows refuses it",
};

export function SettingsPage() {
  const info = useStore((store) => store.info);
  const rejected = useStore((store) => store.catalog?.rejected);
  const preferences = usePreferences();
  return (
    <>
      <PageHeader title="Settings" />
      <div className="page-scroll px-page">
        <div className="grid max-w-5xl gap-gap">
          <Group title="Changes">
            <Switch
              title="Show advanced tweaks"
              detail="These have a real cost, such as more heat or a feature that stops working. Experimental ones may do nothing."
              checked={preferences.advanced}
              onChange={preferences.setAdvanced}
            />
            <Switch
              title="Create a restore point first"
              detail="Asks Windows for a restore point before changes that affect the whole PC. Windows makes at most one a day."
              checked={preferences.restorePoint}
              onChange={preferences.setRestorePoint}
            />
          </Group>
          <WithoutWindow />
          <Appearance />
          <Group
            title="Tweaks VIRO refuses"
            note="Other tools offer these. VIRO leaves them out on purpose, and this is why."
          >
            <dl className="divide-y divide-rule select-text">
              {rejected?.map((entry) => (
                <div key={entry.title} className="grid grid-cols-[minmax(0,2fr)_6.5rem_minmax(0,3fr)] gap-5 px-4 py-2.5">
                  <dt className="font-medium wrap-anywhere">{entry.title}</dt>
                  <dd className="text-12 leading-5 text-secondary">{VERDICT[entry.verdict]}</dd>
                  <dd className="text-12 leading-5 wrap-anywhere text-secondary">{entry.reason}</dd>
                </div>
              ))}
            </dl>
          </Group>
          <Group title="About">
            <div className="flex flex-wrap items-center gap-4 px-4 py-3.5">
              <img src={icon} alt="" className="size-11" />
              <div className="min-w-64 flex-1 select-text">
                <h3 className="font-medium">VIRO {info?.version}</h3>
                <p className="text-12 text-secondary">
                  Free software under GPL-3.0 or later, running on Windows build {info?.windowsBuild}. VIRO sends
                  nothing over the internet.
                </p>
              </div>
              <Licences />
            </div>
          </Group>
        </div>
      </div>
    </>
  );
}

function WithoutWindow() {
  const { view, unread, problem, read, change } = useMemory();
  const revision = useStore((store) => store.revision);
  const own = useReading(ipc.ownEntries, revision);
  useEffect(() => {
    void read();
  }, [read, revision]);
  const startup = own.value?.find(({ entry }) => entry === "startup");
  const failure = unread ?? own.failure ?? (problem?.change.shortcut === undefined ? problem?.reason : undefined);
  return (
    <Group title="Without the window">
      {failure !== undefined && <div className="px-4"><Problem>{failure}</Problem></div>}
      {startup !== undefined && (
        <OwnRow
          entry={startup}
          title="Start VIRO with Windows"
          note="Windows starts VIRO when you sign in. It uses some memory for as long as it runs."
        />
      )}
      {view !== null && (
        <>
          <Switch
            title="Start next to the clock"
            detail="When Windows starts VIRO, no window opens. You open it from its icon next to the clock."
            checked={view.settings.startInTray}
            onChange={(startInTray) => void change({ startInTray })}
          />
          <Switch
            title="Close to the tray"
            detail="Closing the window keeps VIRO running next to the clock and frees the memory of the page. With staged changes or a running job the window only hides. Exit VIRO from its icon."
            checked={view.settings.closeToTray}
            onChange={(closeToTray) => void change({ closeToTray })}
          />
          <Switch
            title="Minimise to the tray"
            detail="A minimised window leaves the taskbar. You open it again from the icon next to the clock."
            checked={view.settings.minimiseToTray}
            onChange={(minimiseToTray) => void change({ minimiseToTray })}
          />
        </>
      )}
    </Group>
  );
}

const LICENCES = {
  "GNU General Public License": () => import("../../../LICENSE?raw"),
  "Work by other people": () => import("../../../THIRD-PARTY.txt?raw"),
};

/** Loaded on request, because the texts are longer than the program. */
function Licences() {
  const [shown, setShown] = useState<{ title: string; text: string } | null>(null);
  return (
    <div className="flex gap-2">
      {Object.entries(LICENCES).map(([title, load]) => (
        <Button
          key={title}
          onClick={() => void load().then((file) => { setShown({ title, text: file.default }); })}
        >
          {title}
        </Button>
      ))}
      {shown !== null && (
        <Dialog
          title={shown.title}
          onClose={() => { setShown(null); }}
          footer={<Button className="ml-auto" onClick={() => { setShown(null); }}>Close</Button>}
        >
          <pre className="py-2 font-mono text-12 whitespace-pre-wrap text-secondary select-text">{shown.text}</pre>
        </Dialog>
      )}
    </div>
  );
}
