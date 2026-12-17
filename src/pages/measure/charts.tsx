import { useState } from "react";
import type { Capture } from "../../lib/generated/Capture";
import { median } from "../../lib/measure";

interface StripProps {
  label: string;
  unit: string;
  before: readonly number[];
  after: readonly number[];
}

/** One dot per run on a shared scale, so overlap is visible at a glance. */
export function RunStrip({ label, unit, before, after }: StripProps) {
  const { low, high, ticks } = scale([...before, ...after]);
  const at = (value: number) => `${String(((value - low) / (high - low)) * 100)}%`;
  const rows = [
    { name: "Before", values: before, dot: "bg-tertiary" },
    { name: "After", values: after, dot: "bg-active" },
  ];
  return (
    <div role="group" aria-label={`${label} of each run`} className="max-w-2xl">
      {rows.map(({ name, values, dot }) => (
        <div key={name} className="flex h-8 items-center">
          <span className="w-16 shrink-0 text-secondary">{name}</span>
          <div className="relative mr-4 h-full flex-1">
            {ticks.map((tick) => (
              <span key={tick} aria-hidden className="absolute inset-y-0 w-px bg-rule" style={{ left: at(tick) }} />
            ))}
            {values.length > 0 && (
              <span aria-hidden className="absolute inset-y-1.5 w-0.5 -translate-x-1/2 bg-control" style={{ left: at(median(values)) }} />
            )}
            {values.map((value, index) => (
              <span
                key={index}
                tabIndex={0}
                role="img"
                aria-label={`${name}, run ${String(index + 1)}, ${value.toFixed(1)} ${unit}`}
                className="group absolute top-1/2 flex size-6 -translate-1/2 items-center justify-center hover:z-10 focus:z-10"
                style={{ left: at(value) }}
              >
                <span className={`size-2.5 rounded-full ring-2 ring-canvas ${dot}`} />
                <span className="pointer-events-none absolute bottom-full hidden border border-control bg-raised px-2 py-1 whitespace-nowrap group-hover:block group-focus:block">
                  <b className="font-semibold">{value.toFixed(1)} {unit}</b>{" "}
                  <span className="text-secondary">run {index + 1}</span>
                </span>
              </span>
            ))}
          </div>
        </div>
      ))}
      <div aria-hidden className="relative mr-4 ml-16 h-5 text-12 text-tertiary tabular-nums">
        {ticks.map((tick) => (
          <span key={tick} className="absolute -translate-x-1/2" style={{ left: at(tick) }}>{tick}</span>
        ))}
      </div>
    </div>
  );
}

/** Round numbers around the values, at least a few percent wide. */
function scale(values: readonly number[]) {
  const [min, max] = [Math.min(...values), Math.max(...values)];
  const span = Math.max(max - min, max * 0.05, 0.1);
  const power = 10 ** Math.floor(Math.log10(span / 4));
  const step = [1, 2, 5, 10].map((size) => size * power).find((size) => span / size <= 4) ?? span;
  const [first, last] = [Math.floor(min / step), Math.ceil(max / step)];
  const end = last === first ? last + 1 : last;
  const ticks = Array.from({ length: end - first + 1 }, (_, index) => Number(((first + index) * step).toPrecision(6)));
  return { low: first * step, high: end * step, ticks };
}

const HEIGHT = 96;

/** The longest frame in each slice of one run. Spikes are stutter. */
export function FrameTimes({ name, capture, highest }: { name: string; capture: Capture; highest: number }) {
  const [pointed, setPointed] = useState<number | null>(null);
  const { slowestMs } = capture;
  const seconds = capture.frames / capture.averageFps;
  const last = slowestMs.length - 1;
  const y = (time: number) => HEIGHT - (time / highest) * HEIGHT;
  const line = slowestMs.map((time, index) => `${String(index)},${y(time).toFixed(2)}`).join(" ");
  const when = pointed === null ? "" : `${((pointed / last) * seconds).toFixed(1)} s`;
  return (
    <figure className="min-w-0 flex-1">
      <figcaption className="flex justify-between pb-2">
        <span>{name}</span>
        <span className="tabular-nums">
          {pointed === null ? (
            <span className="text-secondary">longest {Math.max(...slowestMs).toFixed(1)} ms</span>
          ) : (
            <><b className="font-semibold">{slowestMs[pointed]?.toFixed(1)} ms</b> <span className="text-secondary">at {when}</span></>
          )}
        </span>
      </figcaption>
      <div
        className="relative border-b border-rule-strong"
        onPointerMove={(event) => {
          const { left, width } = event.currentTarget.getBoundingClientRect();
          const at = Math.round(((event.clientX - left) / width) * last);
          setPointed(Math.min(last, Math.max(0, at)));
        }}
        onPointerLeave={() => { setPointed(null); }}
      >
        <svg viewBox={`0 0 ${String(last)} ${String(HEIGHT)}`} preserveAspectRatio="none" className="block h-24 w-full overflow-visible" aria-hidden>
          <polyline points={line} className="fill-none stroke-primary" strokeWidth="1.5" strokeLinejoin="round" vectorEffect="non-scaling-stroke" />
        </svg>
        {pointed !== null && (
          <span aria-hidden className="pointer-events-none absolute inset-y-0 w-px bg-control" style={{ left: `${String((pointed / last) * 100)}%` }} />
        )}
      </div>
      <div aria-hidden className="flex justify-between pt-1 text-12 text-tertiary">
        <span>0 s</span>
        <span>{seconds.toFixed(0)} s</span>
      </div>
    </figure>
  );
}
