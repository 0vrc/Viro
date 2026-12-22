import { useState } from "react";
import { describeError } from "../../lib/errors";
import type { InstalledApp } from "../../lib/generated/InstalledApp";
import { ipc } from "../../lib/ipc";
import { useReading } from "../../lib/useReading";
import { count } from "../../lib/words";
import { Button } from "../../ui/Button";
import { Check } from "../../ui/Check";
import { Dialog } from "../../ui/Dialog";
import { Icon } from "../../ui/Icon";
import { Empty, Waiting } from "../../ui/Notice";
import { PageHeader } from "../../ui/Page";

type Result = { kind: "removed" } | { kind: "failed"; message: string };

// Shared by the column names and the rows, so the two line up.
const COLUMNS = "grid grid-cols-[1rem_minmax(0,3fr)_minmax(0,4fr)_minmax(0,5fr)] items-center gap-4 px-4";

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
      <PageHeader
        title="Apps"
        note="Apps that came with Windows and can be removed safely. For programs you installed yourself, use Windows Settings. Removing an app deletes its data, and VIRO cannot bring that back."
      >
        {chosen.length > 0 && (
          <Button kind="primary" onClick={() => { setRemoving(chosen); }}>
            Remove {count(chosen.length, "app")}
          </Button>
        )}
      </PageHeader>
      <div className="page-scroll px-page">
        {value === null && <Waiting failure={failure} />}
        {value?.length === 0 && <Empty>None of the apps on VIRO’s list is on this PC.</Empty>}
        {value !== null && value.length > 0 && (
          <>
            {/* The clear side borders stand in for those of the box. */}
            <div aria-hidden className="sticky top-0 z-10 flex h-9 items-center border-x border-transparent glass-page">
              <div className={`${COLUMNS} flex-1 text-12 text-secondary`}>
                <span />
                <span>App</span>
                <span>What it does</span>
                <span>What you lose</span>
              </div>
            </div>
            <div className="divide-y divide-rule overflow-hidden rounded-group border border-rule bg-panel">
              {value.map((app) => (
                <label
                  key={app.family}
                  className={`${COLUMNS} min-h-row py-1.5 ${selected.has(app.family) ? "bg-selection" : "hover:bg-hover"}`}
                >
                  <Check checked={selected.has(app.family)} onChange={(on) => { toggle(app.family, on); }} />
                  <span className="font-medium">{app.title}</span>
                  <span className="text-12 text-secondary">{app.detail}</span>
                  <span>
                    <span className="sr-only">You lose: </span>
                    {app.loss}
                  </span>
                </label>
              ))}
            </div>
          </>
        )}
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
            <Button kind="danger" disabled={busy} onClick={() => void remove()}>
              {busy ? "Removing" : `Remove ${count(apps.length, "app")}`}
            </Button>
          </>
        )
      }
    >
      <ul className="divide-y divide-rule">
        {apps.map((app) => {
          const result = results[app.family];
          return (
            <li key={app.family} className="flex min-h-row items-center gap-4 py-2">
              <div className="min-w-0 flex-1">
                <p className="font-medium">{app.title}</p>
                <p>{result?.kind === "failed" ? result.message : `You lose: ${app.loss}`}</p>
              </div>
              {result === undefined && busy && (
                <p className="flex shrink-0 items-center gap-1.5 text-secondary">
                  <Icon name="history" className="size-3.5" />
                  Waiting
                </p>
              )}
              {result?.kind === "removed" && (
                <>
                  <p className="flex shrink-0 items-center gap-1.5 font-medium text-good">
                    <Icon name="check" className="size-3.5" />
                    Removed
                  </p>
                  <Button kind="quiet" onClick={() => void ipc.openStorePage(app.family)}>Get it back</Button>
                </>
              )}
              {result?.kind === "failed" && (
                <p className="flex shrink-0 items-center gap-1.5 font-medium text-danger">
                  <Icon name="warning" className="size-3.5" />
                  Not removed
                </p>
              )}
            </li>
          );
        })}
      </ul>
    </Dialog>
  );
}
