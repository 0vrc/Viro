import { useState } from "react";
import type { Verdict } from "../../lib/generated/Verdict";
import { usePreferences, useStore } from "../../lib/store";
import { Button } from "../../ui/Button";
import { Dialog } from "../../ui/Dialog";
import { PageHeader } from "../../ui/Page";
import { Switch } from "../../ui/Switch";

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
      <div className="relative min-h-0 flex-1 overflow-y-auto px-6 pb-10">
        <div className="max-w-3xl border-t border-rule">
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
        </div>

        <h2 className="display mt-8 text-15 font-medium">Tweaks VIRO refuses</h2>
        <p className="max-w-2xl text-secondary">
          Other tools offer these. VIRO leaves them out on purpose, and this is why.
        </p>
        <dl className="mt-2 max-w-5xl border-t border-rule select-text">
          {rejected?.map((entry) => (
            <div
              key={entry.title}
              className="grid grid-cols-[minmax(0,2fr)_100px_minmax(0,3fr)] gap-6 border-b border-rule py-2"
            >
              <dt className="font-medium">{entry.title}</dt>
              <dd className="text-12 leading-5 text-secondary">{VERDICT[entry.verdict]}</dd>
              <dd className="text-12 leading-5 text-secondary">{entry.reason}</dd>
            </div>
          ))}
        </dl>

        <h2 className="display mt-8 text-15 font-medium">About</h2>
        <p className="mt-1 text-secondary select-text">
          VIRO {info?.version}. Windows build {info?.windowsBuild}. Free software under GPL-3.0 or
          later. VIRO sends nothing over the internet.
        </p>
        <Licences />
      </div>
    </>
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
    <div className="mt-3 flex gap-2">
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
          <pre className="py-4 font-mono text-12 whitespace-pre-wrap text-secondary select-text">{shown.text}</pre>
        </Dialog>
      )}
    </div>
  );
}
