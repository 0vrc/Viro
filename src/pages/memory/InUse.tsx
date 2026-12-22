import type { MemoryUse } from "../../lib/generated/MemoryUse";
import { parts } from "../../lib/memory";
import { bytes } from "../../lib/words";
import { Group } from "../../ui/Group";

/** In the order of the bar. Each has a fill of its own, so colour is not the only sign. */
const PARTS = [
  { part: "programs", name: "Programs", note: "Held by programs and Windows now.", fill: "accent-fill" },
  {
    part: "modified",
    name: "Modified",
    note: "Waits to be written to a drive.",
    fill: "border border-control bg-[repeating-linear-gradient(135deg,var(--c-control)_0_2px,transparent_2px_4px)]",
  },
  { part: "standby", name: "Standby", note: "Kept in case it is needed. Free to take.", fill: "bg-control/45" },
  { part: "free", name: "Free", note: "Holds nothing.", fill: "border border-control" },
] as const;

/** `limit` is marked on the bar, in percent. */
export function InUse({ memory, limit }: { memory: MemoryUse; limit: number | null }) {
  const size = parts(memory);
  const used = Math.max(0, memory.total - memory.available);
  const share = (amount: number) => `${String((amount / Math.max(1, memory.total)) * 100)}%`;
  const figures = [
    ["In use", used],
    ["Available", memory.available],
    ["Cached", memory.standby + memory.modified],
    ["Total", memory.total],
  ] as const;
  return (
    <Group title="In use now">
      <div className="px-4 py-3 select-text">
        <div className="flex flex-wrap items-end gap-x-8 gap-y-3">
          <p className="mr-auto">
            <span className="display text-28 leading-8 font-semibold tabular-nums">
              {Math.floor((used * 100) / Math.max(1, memory.total))}%
            </span>{" "}
            <span className="text-secondary">in use</span>
          </p>
          <dl className="flex gap-x-8">
            {figures.map(([name, amount]) => (
              <div key={name}>
                <dt className="text-12 text-secondary">{name}</dt>
                <dd className="display text-15 font-semibold tabular-nums">{bytes(amount)}</dd>
              </div>
            ))}
          </dl>
        </div>
        {/* The numbers around it say all of this in words. */}
        <div aria-hidden className={`relative ${limit === null ? "mt-3" : "mt-6"}`}>
          <div className="flex h-4">
            {PARTS.filter(({ part }) => size[part] > 0).map(({ part, fill }) => (
              <span key={part} className="min-w-1 pr-0.5 last:pr-0" style={{ width: share(size[part]) }}>
                <span className={`block h-full rounded-mark ${fill}`} />
              </span>
            ))}
          </div>
          {limit !== null && (
            <span className="absolute -top-4 -bottom-1 w-0" style={{ left: `${String(limit)}%` }}>
              <span className="absolute top-4 bottom-0 -left-px w-0.5 bg-primary" />
              <span className="absolute top-0 -translate-x-1/2 text-11 leading-4 whitespace-nowrap text-secondary">
                Limit {limit}%
              </span>
            </span>
          )}
        </div>
        {limit !== null && <p className="sr-only">VIRO cleans when more than {limit}% is in use.</p>}
        <dl className="mt-3 grid grid-cols-2 gap-x-5 gap-y-3 @min-[40rem]:grid-cols-4">
          {PARTS.map(({ part, name, note, fill }) => (
            <div key={part}>
              <dt className="flex items-center gap-1.5 text-12 text-secondary">
                <span aria-hidden className={`size-3 shrink-0 rounded-mark ${fill}`} />
                {name}
              </dt>
              <dd className="display text-15 font-semibold tabular-nums">{bytes(size[part])}</dd>
              <dd className="text-12 text-pretty text-secondary">{note}</dd>
            </div>
          ))}
        </dl>
        <p className="mt-3 text-12 text-pretty text-secondary">
          In use is the first two parts of the bar, and available is the last two. Cached is modified and standby
          together, as in Task Manager.
        </p>
      </div>
    </Group>
  );
}
