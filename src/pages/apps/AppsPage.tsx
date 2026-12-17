import { useState } from "react";
import { describeError } from "../../lib/errors";
import type { InstalledApp } from "../../lib/generated/InstalledApp";
import { ipc } from "../../lib/ipc";
import { useReading } from "../../lib/useReading";
import { count } from "../../lib/words";
import { Button } from "../../ui/Button";
import { Check } from "../../ui/Check";
import { Dialog } from "../../ui/Dialog";
import { PageHeader } from "../../ui/Page";

type Result = { kind: "removed" } | { kind: "failed"; message: string };

export function AppsPage() {
  const { value, failure, reload } = useReading(ipc.apps);
  const [selected, setSelected] = useState<ReadonlySet<string>>(new Set());
  const [removing, setRemoving] = useState<InstalledApp[] | null>(null);
  const toggle = (family: string, on: boolean) => {
    const next = new Set(selected);
    if (on) {
      next.add(family);
    } else {
      next.delete(family);
    }
    setSelected(next);
  };
  const chosen = (value ?? []).filter((app) => selected.has(app.family));
  return (
    <>
      <PageHeader title="Apps">
        {chosen.length > 0 && (
          <Button kind="primary" onClick={() => { setRemoving(chosen); }}>
            Remove {count(chosen.length, "app")}
          </Button>
        )}
      </PageHeader>
      <div className="border-b border-rule px-8 pb-4 text-secondary">
        <p className="max-w-4xl">
        Apps that came with Windows and can be removed safely. VIRO lists only these. Use Windows Settings for programs
        you installed yourself. Removing an app deletes its data, and VIRO cannot bring that back.
        </p>
      </div>
      <div className="relative min-h-0 flex-1 overflow-y-auto pb-10">
        {value === null && <p className="px-8 py-6 text-secondary">{failure ?? "Reading"}</p>}
        {value?.length === 0 && (
          <p className="px-8 py-10 text-15 text-secondary">None of the apps on VIRO’s list is on this PC.</p>
        )}
        {value?.map((app) => (
          <label
            key={app.family}
            className="grid min-h-15 grid-cols-[16px_minmax(0,2fr)_minmax(0,3fr)] items-center gap-5 border-b border-rule px-8 py-2.5 hover:bg-panel"
          >
            <Check checked={selected.has(app.family)} onChange={(on) => { toggle(app.family, on); }} />
            <span className="min-w-0">
              <span className="block truncate text-15 font-medium">{app.title}</span>
              <span className="block truncate text-secondary">{app.detail}</span>
            </span>
            <span>
              <span className="block text-12 text-tertiary">You lose</span>
              {app.loss}
            </span>
          </label>
        ))}
      </div>
      {removing !== null && (
        <Remove
          apps={removing}
          onClose={() => {
            setRemoving(null);
            setSelected(new Set());
            reload();
          }}
        />
      )}
    </>
  );
}

function Remove({ apps, onClose }: { apps: InstalledApp[]; onClose: () => void }) {
  const [busy, setBusy] = useState(false);
  const [results, setResults] = useState<Readonly<Record<string, Result>>>({});
  const done = Object.keys(results).length === apps.length;
  const remove = async () => {
    setBusy(true);
    for (const { family } of apps) {
      let result: Result;
      try {
        await ipc.removeApp(family);
        result = { kind: "removed" };
      } catch (error) {
        result = { kind: "failed", message: describeError(error) };
      }
      setResults((results) => ({ ...results, [family]: result }));
    }
    setBusy(false);
  };
  return (
    <Dialog
      title={done ? "Finished" : `Remove ${count(apps.length, "app")}?`}
      onClose={busy ? undefined : onClose}
      footer={
        done ? (
          <Button className="ml-auto" onClick={onClose}>Close</Button>
        ) : (
          <>
            <p className="flex-1 text-secondary">This cannot be undone.</p>
            <Button disabled={busy} onClick={onClose}>Keep them</Button>
            <Button kind="primary" disabled={busy} onClick={() => void remove()}>
              {busy ? "Removing" : `Remove ${count(apps.length, "app")}`}
            </Button>
          </>
        )
      }
    >
      <ul>
        {apps.map((app) => {
          const result = results[app.family];
          return (
            <li key={app.family} className="flex items-center gap-4 border-b border-rule py-3 last:border-b-0">
              <div className="min-w-0 flex-1">
                <p className="text-15 font-medium">{app.title}</p>
                <p className="text-secondary">{result?.kind === "failed" ? result.message : `You lose: ${app.loss}`}</p>
              </div>
              {result?.kind === "removed" && (
                <>
                  <p>Removed</p>
                  <Button kind="quiet" onClick={() => void ipc.openStorePage(app.family)}>Get it back</Button>
                </>
              )}
              {result?.kind === "failed" && <p className="font-medium">Not removed</p>}
            </li>
          );
        })}
      </ul>
    </Dialog>
  );
}
