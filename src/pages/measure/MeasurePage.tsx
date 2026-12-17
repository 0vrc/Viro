import { describeError } from "../../lib/errors";
import type { Capture } from "../../lib/generated/Capture";
import { ipc } from "../../lib/ipc";
import { type Metric, RUNS, type Side, type Verdict, compare, useTest } from "../../lib/measure";
import { useKeptState } from "../../lib/useKeptState";
import { Button } from "../../ui/Button";
import { Dialog } from "../../ui/Dialog";
import { Alert } from "../../ui/Notice";
import { PageHeader } from "../../ui/Page";
import { FrameTimes, RunStrip } from "./charts";

const METRICS: { id: Metric; name: string; unit: string; detail: string }[] = [
  { id: "averageFps", name: "Average", unit: "FPS", detail: "Frames drawn per second over the whole run." },
  { id: "lowFps", name: "1% low", unit: "FPS", detail: "The rate during the slowest one percent of frames. Stutter lowers it." },
];
const DELAY = 10;
const LENGTHS = [15, 30, 60];

type Status =
  | { kind: "idle" }
  | { kind: "busy"; side: Side; text: string }
  | { kind: "choosing"; side: Side; captures: Capture[] }
  | { kind: "failed"; message: string };

const IDLE: Status = { kind: "idle" };

export function MeasurePage() {
  const test = useTest();
  const [seconds, setSeconds] = useKeptState("measure.seconds", 30);
  const [status, setStatus] = useKeptState<Status>("measure", IDLE);
  const { before, after, program } = test;
  const isBusy = status.kind === "busy";

  const record = async (side: Side) => {
    setStatus({ kind: "busy", side, text: "Waiting for administrator access" });
    try {
      const captures = await ipc.recordFrames(DELAY, seconds, (stage) => {
        setStatus({
          kind: "busy",
          side,
          text: stage === "waiting"
            ? `Switch to the game. Recording starts in ${String(DELAY)} seconds, with a beep.`
            : `Recording for ${String(seconds)} seconds. A second beep marks the end.`,
        });
      });
      const wanted = captures.filter((capture) => program === null || capture.program === program);
      const [only, ...others] = wanted;
      if (only === undefined) {
        setStatus({
          kind: "failed",
          message: program === null
            ? "No program drew enough frames. Keep the game in front while VIRO records."
            : `${program} drew too few frames. Keep it in front while VIRO records.`,
        });
      } else if (program !== null || others.length === 0) {
        test.add(side, only);
        setStatus({ kind: "idle" });
      } else {
        setStatus({ kind: "choosing", side, captures: wanted });
      }
    } catch (error) {
      setStatus({ kind: "failed", message: describeError(error) });
    }
  };

  const hasRuns = before.length + after.length > 0;
  const last = { before: before.at(-1), after: after.at(-1) };
  const highest = Math.max(1, ...[last.before, last.after].flatMap((capture) => capture?.slowestMs ?? []));
  return (
    <>
      {status.kind === "failed" && <Alert>{status.message}</Alert>}
      <PageHeader title="Measure">
        {hasRuns && <Button kind="quiet" disabled={isBusy} onClick={test.clear}>Start over</Button>}
      </PageHeader>
      <div className="relative min-h-0 flex-1 overflow-y-auto pb-10">
        <div className="max-w-3xl px-8 pb-6">
          <p className="text-15">
            Find out whether a change helps your game. Record {RUNS} runs, apply the change, then record {RUNS} more.
          </p>
          <p className="mt-1 text-secondary">
            Play the same scene each time, and the game’s own benchmark is best. Intel PresentMon counts the frames
            from outside, so nothing is added to the game.
          </p>
        </div>
        <div className="flex min-h-20 flex-wrap items-end gap-x-8 gap-y-3 border-y border-rule px-8 py-4">
          <Recorder side="before" runs={before.length} disabled={isBusy} onRecord={record} />
          <Recorder side="after" runs={after.length} disabled={isBusy || before.length === 0} onRecord={record} />
          <label className="text-secondary">
            <span className="block pb-1">Length</span>
            <select
              value={seconds}
              disabled={isBusy}
              onChange={(event) => { setSeconds(Number(event.target.value)); }}
              className="h-8 rounded-control border border-control bg-canvas px-2 text-primary"
            >
              {LENGTHS.map((length) => <option key={length} value={length}>{length} seconds</option>)}
            </select>
          </label>
          <p role="status" className="min-h-8 min-w-60 flex-1 text-15 font-medium">{isBusy && status.text}</p>
        </div>

        {hasRuns && (
          <>
            <p className="px-8 pt-6 font-mono text-12 text-secondary select-text">{program}</p>
            {METRICS.map(({ id, name, unit, detail }) => (
              <section key={id} className="grid grid-cols-[220px_minmax(0,1fr)] gap-8 border-b border-rule px-8 py-5">
                <div>
                  <h2 className="text-20 font-semibold">{name}</h2>
                  <Answer verdict={compare(before.map((run) => run[id]), after.map((run) => run[id]))} />
                  <p className="mt-1 text-12 text-tertiary">{detail}</p>
                </div>
                <RunStrip label={name} unit={unit} before={before.map((run) => run[id])} after={after.map((run) => run[id])} />
              </section>
            ))}
            <section className="border-b border-rule px-8 py-5">
              <h2 className="text-20 font-semibold">Frame times of the last run</h2>
              <p className="pb-4 text-12 text-tertiary">
                The longest frame in each moment, on one scale for both. Lower and flatter is smoother.
              </p>
              <div className="flex gap-8">
                {last.before && <FrameTimes name="Before" capture={last.before} highest={highest} />}
                {last.after && <FrameTimes name="After" capture={last.after} highest={highest} />}
              </div>
            </section>
            <Runs />
          </>
        )}
      </div>
      {status.kind === "choosing" && (
        <Dialog
          title="Which one is the game?"
          onClose={() => { setStatus({ kind: "idle" }); }}
          footer={<Button className="ml-auto" onClick={() => { setStatus({ kind: "idle" }); }}>Cancel</Button>}
        >
          <ul>
            {status.captures.map((capture, index) => (
              <li key={index} className="flex items-center gap-4 border-b border-rule py-3 last:border-b-0">
                <span className="min-w-0 flex-1 truncate text-15">{capture.program}</span>
                <span className="text-secondary">{capture.averageFps.toFixed(0)} FPS</span>
                <Button
                  onClick={() => {
                    test.add(status.side, capture);
                    setStatus({ kind: "idle" });
                  }}
                >
                  Use this
                </Button>
              </li>
            ))}
          </ul>
        </Dialog>
      )}
    </>
  );
}

function Recorder(props: { side: Side; runs: number; disabled: boolean; onRecord: (side: Side) => Promise<void> }) {
  const { side, runs, disabled, onRecord } = props;
  const isNext = runs < RUNS;
  return (
    <div role="group" aria-label={`Runs ${side} the change`}>
      <p aria-hidden className="pb-1 text-secondary">{side === "before" ? "Before" : "After"} the change</p>
      <Button kind={isNext ? "primary" : "plain"} disabled={disabled} onClick={() => void onRecord(side)}>
        {isNext ? `Record run ${String(runs + 1)} of ${String(RUNS)}` : "Record another run"}
      </Button>
    </div>
  );
}

function Answer({ verdict }: { verdict: Verdict }) {
  switch (verdict.kind) {
    case "needsRuns": {
      const { before, after } = verdict;
      const missing = [before > 0 && `${String(before)} before`, after > 0 && `${String(after)} after`].filter(Boolean);
      return <p className="text-secondary">Runs still needed: {missing.join(", ")}</p>;
    }
    case "noChange":
      return <p className="text-15 font-medium">No measurable change</p>;
    case "change":
      return (
        <p className="text-15 font-medium">
          {Math.abs(verdict.percent).toFixed(0)}% {verdict.percent > 0 ? "higher" : "lower"} after the change
        </p>
      );
  }
}

function Runs() {
  const test = useTest();
  const runs = (["before", "after"] as const).flatMap((side) =>
    test[side].map((capture, index) => ({ side, capture, index })),
  );
  return (
    <section className="max-w-4xl px-8 py-5">
      <h2 className="pb-2 text-20 font-semibold">Every run</h2>
      <table className="w-full text-right tabular-nums select-text">
        <thead className="text-12 text-tertiary">
          <tr className="border-b border-rule [&>th]:py-2 [&>th]:font-normal">
            <th className="text-left">Run</th>
            <th>Average FPS</th>
            <th>1% low FPS</th>
            <th>Median frame</th>
            <th>Frames</th>
            <th><span className="sr-only">Remove</span></th>
          </tr>
        </thead>
        <tbody>
          {runs.map(({ side, capture, index }) => {
            const name = `${side === "before" ? "Before" : "After"} ${String(index + 1)}`;
            return (
              <tr key={name} className="border-b border-rule">
                <td className="text-left">{name}</td>
                <td>{capture.averageFps.toFixed(1)}</td>
                <td>{capture.lowFps.toFixed(1)}</td>
                <td>{capture.medianMs.toFixed(2)} ms</td>
                <td>{capture.frames.toLocaleString()}</td>
                <td>
                  <Button kind="quiet" aria-label={`Remove ${name}`} onClick={() => { test.remove(side, index); }}>Remove</Button>
                </td>
              </tr>
            );
          })}
        </tbody>
      </table>
    </section>
  );
}
