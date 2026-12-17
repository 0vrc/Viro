import { useEffect, useState } from "react";
import { describeError } from "./lib/errors";
import type { AppInfo } from "./lib/generated/AppInfo";
import type { WorkerStatus } from "./lib/generated/WorkerStatus";
import { ipc } from "./lib/ipc";

type Loadable<T> =
  | { kind: "idle" }
  | { kind: "loading" }
  | { kind: "ready"; value: T }
  | { kind: "failed"; message: string };

export default function App() {
  const [info, setInfo] = useState<Loadable<AppInfo>>({ kind: "loading" });
  const [worker, setWorker] = useState<Loadable<WorkerStatus>>({ kind: "idle" });

  useEffect(() => {
    ipc.appInfo().then(
      (value) => { setInfo({ kind: "ready", value }); },
      (error: unknown) => {
        setInfo({ kind: "failed", message: describeError(error) });
      },
    );
  }, []);

  async function startWorker() {
    setWorker({ kind: "loading" });
    try {
      setWorker({ kind: "ready", value: await ipc.startWorker() });
    } catch (error) {
      setWorker({ kind: "failed", message: describeError(error) });
    }
  }

  return (
    <main className="mx-auto flex min-h-screen max-w-2xl flex-col justify-center px-8 py-12">
      <h1 className="text-32 font-semibold tracking-[0.2em]">VIRO</h1>
      <p className="mt-2 text-15 text-secondary">
        Foundation build. No optimization features exist yet, and this version
        changes no Windows settings.
      </p>

      <dl className="mt-10 border-t border-rule">
        <Row label="Version">{show(info, (value) => value.version)}</Row>
        <Row label="Windows build">
          {show(info, (value) => String(value.windowsBuild))}
        </Row>
        <Row label="Administrator process">
          {show(worker, (value) =>
            `Running, process ${String(value.processId)}`,
          )}
        </Row>
      </dl>

      <div className="mt-6 flex items-center gap-4">
        <button
          type="button"
          disabled={worker.kind === "loading"}
          onClick={() => void startWorker()}
          className="rounded-control border border-control px-4 py-2 hover:bg-hover disabled:text-tertiary"
        >
          Test administrator access
        </button>
        <p className="text-12 text-tertiary">
          Windows will ask for permission. The process only reports that it is
          running.
        </p>
      </div>
    </main>
  );
}

function Row({ label, children }: { label: string; children: string }) {
  return (
    <div className="flex min-h-11 items-center justify-between gap-8 border-b border-rule py-2">
      <dt className="shrink-0 text-secondary">{label}</dt>
      <dd className="text-right select-text" aria-live="polite">
        {children}
      </dd>
    </div>
  );
}

function show<T>(state: Loadable<T>, format: (value: T) => string): string {
  switch (state.kind) {
    case "idle":
      return "Not started";
    case "loading":
      return "Reading";
    case "ready":
      return format(state.value);
    case "failed":
      return state.message;
  }
}
