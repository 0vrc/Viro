import { useState } from "react";
import { describeError } from "../../lib/errors";
import type { AreaInfo } from "../../lib/generated/AreaInfo";
import type { MemoryClean } from "../../lib/generated/MemoryClean";
import type { MemoryUse } from "../../lib/generated/MemoryUse";
import type { Trigger } from "../../lib/generated/Trigger";
import { nothingCleaned, percent } from "../../lib/memory";
import { bytes, when } from "../../lib/words";
import { Button } from "../../ui/Button";
import { Group } from "../../ui/Group";
import { Icon } from "../../ui/Icon";

const STARTED: Record<Trigger, [by: string, short: string]> = {
  button: ["the button", "Button"],
  tray: ["the tray icon", "Tray icon"],
  shortcut: ["the shortcut", "Shortcut"],
  limit: ["the limit", "Limit"],
  interval: ["the interval", "Interval"],
};

const FIGURES: [name: string, of: (memory: MemoryUse) => number][] = [
  ["In use", ({ total, available }) => Math.max(0, total - available)],
  ["Available", ({ available }) => available],
  ["Standby", ({ standby }) => standby],
  ["Modified", ({ modified }) => modified],
];

const SHOWN = 10;

function difference(before: number, after: number): string {
  return after === before ? "No change" : `${after > before ? "+" : "-"}${bytes(Math.abs(after - before))}`;
}

function Failures({ clean, areas }: { clean: MemoryClean; areas: readonly AreaInfo[] }) {
  return clean.areas.map(({ area, problem }) =>
    problem === null ? null : (
      <p key={area} className="flex items-start gap-1.5 text-12 text-warn">
        <Icon name="warning" className="mt-0.5 size-3.5" />
        <span className="min-w-0 wrap-break-word">
          {areas.find((info) => info.area === area)?.title}: {describeError(problem)}
        </span>
      </p>
    ),
  );
}

export function LastClean({ clean, areas }: { clean: MemoryClean; areas: readonly AreaInfo[] }) {
  const { before, after } = clean;
  const nothing = nothingCleaned(clean);
  return (
    <Group title="Last clean" note={`${when(clean.at)}. Started by ${STARTED[clean.trigger][0]}.`}>
      <table className="w-full table-fixed text-left tabular-nums select-text">
        <thead className="text-12 text-secondary">
          <tr className="h-8 border-b border-rule">
            <th className="px-4 font-normal"><span className="sr-only">Memory</span></th>
            <th className="w-28 px-4 text-right font-normal">Before</th>
            <th className="w-28 px-4 text-right font-normal">After</th>
            <th className="w-32 px-4 text-right font-normal">Difference</th>
          </tr>
        </thead>
        <tbody className="divide-y divide-rule">
          {FIGURES.map(([name, of]) => (
            <tr key={name} className="h-8">
              <th scope="row" className="px-4 font-medium">{name}</th>
              <td className="px-4 text-right text-secondary">{bytes(of(before))}</td>
              <td className="px-4 text-right">{bytes(of(after))}</td>
              <td className="px-4 text-right">{difference(of(before), of(after))}</td>
            </tr>
          ))}
        </tbody>
      </table>
      <div className="px-4 py-2">
        {nothing && <p className="font-medium">Nothing was cleaned.</p>}
        {!nothing && after.available <= before.available && (
          <p className="font-medium">No more memory is available than before.</p>
        )}
        <Failures clean={clean} areas={areas} />
        <p className="text-12 text-secondary">
          Both are readings taken a moment apart. Programs change them too.
        </p>
      </div>
    </Group>
  );
}

export function PastCleans({ cleans, areas }: { cleans: readonly MemoryClean[]; areas: readonly AreaInfo[] }) {
  const [all, setAll] = useState(false);
  return (
    <Group title="Past cleans" note="This is also VIRO's log of cleaning. The newest 100 are kept on this PC.">
      {cleans.length === 0 && <p className="px-4 py-3 text-secondary">Nothing has been cleaned yet.</p>}
      {cleans.length > 0 && (
        <ul className="divide-y divide-rule tabular-nums select-text">
          {cleans.slice(0, all ? cleans.length : SHOWN).map((clean) => {
            const more = clean.after.available - clean.before.available;
            return (
              <li key={clean.at} className="px-4 py-1.5">
                <div className="grid grid-cols-[minmax(0,3fr)_minmax(0,2fr)_minmax(0,2fr)_minmax(0,3fr)] items-center gap-4">
                  <time dateTime={new Date(clean.at).toISOString()}>{when(clean.at)}</time>
                  <span className="text-secondary">{STARTED[clean.trigger][1]}</span>
                  <span>
                    <span className="sr-only">In use: </span>
                    {percent(clean.before)}
                    <span aria-hidden className="px-1.5 text-tertiary">→</span>
                    <span className="sr-only"> to </span>
                    {percent(clean.after)}
                  </span>
                  <span className="text-right">
                    {nothingCleaned(clean)
                      ? "Not cleaned"
                      : more > 0 ? `${bytes(more)} more available` : more < 0 ? `${bytes(-more)} less available` : "No change"}
                  </span>
                </div>
                <Failures clean={clean} areas={areas} />
              </li>
            );
          })}
        </ul>
      )}
      {cleans.length > SHOWN && (
        <div className="px-4 py-2">
          <Button onClick={() => { setAll(!all); }}>{all ? "Show fewer" : `Show all ${String(cleans.length)}`}</Button>
        </div>
      )}
    </Group>
  );
}
