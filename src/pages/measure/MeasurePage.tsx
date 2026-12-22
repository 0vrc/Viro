import { describeError } from "../../lib/errors";
import type { Capture } from "../../lib/generated/Capture";
import { ipc } from "../../lib/ipc";
import { type Metric, RUNS, type Side, type Verdict, compare, useTest } from "../../lib/measure";
import { useKeptState } from "../../lib/useKeptState";
import { Button } from "../../ui/Button";
import { Dialog } from "../../ui/Dialog";
import { Group } from "../../ui/Group";
import { Alert } from "../../ui/Notice";
import { PageHeader } from "../../ui/Page";
import { Select } from "../../ui/Select";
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
  const step = before.length < RUNS ? "before" : after.length < RUNS ? "after" : null;
  return (
    <>
      {status.kind === "failed" && <Alert>{status.message}</Alert>}
      <PageHeader
        title="Measure"
        note={`Find out whether a change helps your game. Record ${String(RUNS)} runs, apply the change, then record ${String(RUNS)} more of the same scene. Intel PresentMon counts the frames from outside the game.`}
      >
        {hasRuns && <Button kind="quiet" disabled={isBusy} onClick={test.clear}>Start over</Button>}
      </PageHeader>
      <div className="page-scroll px-page @container">
        <div className="grid max-w-5xl gap-gap">
          <div className="flex flex-wrap items-end gap-x-3 gap-y-3 rounded-group border border-rule bg-panel px-4 py-3">
            <Recorder side="before" runs={before.length} isStep={step === "before"} disabled={isBusy} onRecord={record} />
            <Recorder
              side="after"
              runs={after.length}
              isStep={step === "after"}
              disabled={isBusy || before.length === 0}
              onRecord={record}
            />
            <label>
              <span className="block pb-1 text-12 text-secondary">Length</span>
              <Select value={seconds} disabled={isBusy} onChange={(event) => { setSeconds(Number(event.target.value)); }}>
                {LENGTHS.map((length) => <option key={length} value={length}>{length} seconds</option>)}
              </Select>
            </label>
            {/* A fixed basis, so that the words arriving never moves the line or the controls. */}
            <p role="status" className="-my-1.5 flex min-h-10 grow basis-44 items-center font-medium text-pretty">
              {isBusy && status.text}
            </p>
          </div>

          {hasRuns && (
            <>
              <div className="min-w-0">
                <p className="px-1 pb-2 font-mono text-12 wrap-anywhere text-secondary select-text">{program}</p>
                {/* Not clipped, because the tooltips of the first strip reach above the box. */}
                <div className="divide-y divide-rule rounded-group border border-rule bg-panel">
                  {METRICS.map(({ id, name, unit, detail }) => (
                    <section
                      key={id}
                      className="grid items-center gap-x-6 gap-y-3 px-4 py-4 @min-[50rem]:grid-cols-[19rem_minmax(0,1fr)]"
                    >
                      <div>
                        <h2 className="font-medium text-secondary">{name}</h2>
                        <Answer verdict={compare(before.map((run) => run[id]), after.map((run) => run[id]))} />
                        <p className="mt-1 text-12 text-pretty text-secondary">{detail}</p>
                      </div>
                      <RunStrip
                        label={name}
                        unit={unit}
                        before={before.map((run) => run[id])}
                        after={after.map((run) => run[id])}
                      />
                    </section>
                  ))}
                </div>
              </div>
              <Group
                title="Frame times of the last run"
                note="The longest frame in each moment, on one scale for both. Lower and flatter is smoother."
              >
                <div className="grid gap-6 px-4 py-3 @min-[46rem]:auto-cols-fr @min-[46rem]:grid-flow-col">
                  {last.before && <FrameTimes name="Before" capture={last.before} highest={highest} />}
                  {last.after && <FrameTimes name="After" capture={last.after} highest={highest} />}
                </div>
              </Group>
              <Runs />
            </>
          )}
        </div>
      </div>
      {status.kind === "choosing" && (
        <Dialog
          title="Which one is the game?"
          onClose={() => { setStatus({ kind: "idle" }); }}
          footer={<Button className="ml-auto" onClick={() => { setStatus({ kind: "idle" }); }}>Cancel</Button>}
        >
          <ul className="divide-y divide-rule overflow-hidden rounded-group border border-rule bg-panel">
            {status.captures.map((capture, index) => (
              <li key={index} className="flex min-h-row items-center gap-4 px-4 py-2">
                <span className="min-w-0 flex-1 truncate font-medium" title={capture.program}>{capture.program}</span>
                <span className="text-secondary tabular-nums">{capture.averageFps.toFixed(0)} FPS</span>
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

interface RecorderProps {
  side: Side;
  runs: number;
  /** Whether this side is what to record next. */
  isStep: boolean;
  disabled: boolean;
  onRecord: (side: Side) => Promise<void>;
}

function Recorder({ side, runs, isStep, disabled, onRecord }: RecorderProps) {
  const done = side === "before" ? "border-control bg-control" : "border-active bg-active";
  return (
    <div role="group" aria-label={`Runs ${side} the change`}>
      <p aria-hidden className="flex items-center gap-1 pb-1 text-12 text-secondary">
        <span className="mr-1">{side === "before" ? "Before" : "After"} the change</span>
        {Array.from({ length: RUNS }, (_, index) => (
          <span key={index} className={`size-2 rounded-full border ${index < runs ? done : "border-control"}`} />
        ))}
      </p>
      <Button
        kind={isStep ? "primary" : "plain"}
        className="min-w-37"
        disabled={disabled}
        onClick={() => void onRecord(side)}
      >
        {runs < RUNS ? `Record run ${String(runs + 1)} of ${String(RUNS)}` : "Record another run"}
      </Button>
    </div>
  );
}

function Answer({ verdict }: { verdict: Verdict }) {
  switch (verdict.kind) {
    case "needsRuns": {
      const { before, after } = verdict;
      const missing = [before > 0 && `${String(before)} before`, after > 0 && `${String(after)} after`].filter(Boolean);
      return <p className="text-15 font-semibold">Runs still needed: {missing.join(", ")}</p>;
    }
    case "noChange":
      return <p className="display text-20 font-semibold">No measurable change</p>;
    case "change":
      return (
        <p className="display text-20 font-semibold text-pretty">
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
    <Group title="Every run">
      <table className="w-full text-right tabular-nums select-text [&_td]:px-2 [&_td]:py-1 [&_td:first-child]:pl-4 [&_th]:px-2 [&_th:first-child]:pl-4">
        <thead className="text-12 text-secondary">
          <tr className="border-b border-rule [&>th]:py-2 [&>th]:font-normal">
            <th className="text-left">Run</th>
            <th>Average FPS</th>
            <th>1% low FPS</th>
            <th>Median frame</th>
            <th>Frames</th>
            <th><span className="sr-only">Remove</span></th>
          </tr>
        </thead>
        <tbody className="divide-y divide-rule">
          {runs.map(({ side, capture, index }) => {
            const name = `${side === "before" ? "Before" : "After"} ${String(index + 1)}`;
            return (
              <tr key={name}>
                <td className="text-left font-medium">{name}</td>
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
    </Group>
  );
}
