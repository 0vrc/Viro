import { useMemo } from "react";
import { type Page, useStore } from "../lib/store";
import { TAB, TABS } from "../lib/words";
import { Icon } from "../ui/Icon";

const GROUPS: { title: string; pages: [Page, string][] }[] = [
  {
    title: "Tweaks",
    pages: [["tweaks", "All"], ...TABS.map((tab): [Page, string] => [tab, TAB[tab].name])],
  },
  { title: "Play", pages: [["profiles", "Profiles"], ["games", "Games"], ["measure", "Measure"]] },
  { title: "Maintain", pages: [["startup", "Startup"], ["apps", "Apps"], ["cleanup", "Cleanup"]] },
  { title: "This PC", pages: [["system", "System"], ["history", "History"]] },
];

export function Sidebar() {
  const tweaks = useStore((store) => store.catalog?.tweaks);
  const counts = useMemo(() => {
    const result: Partial<Record<Page, number>> = { tweaks: tweaks?.length };
    for (const { tab } of tweaks ?? []) {
      result[tab] = (result[tab] ?? 0) + 1;
    }
    return result;
  }, [tweaks]);

  return (
    <nav
      aria-label="Pages"
      className="flex w-48 shrink-0 flex-col overflow-y-auto border-r border-rule bg-panel pt-4 pb-2"
    >
      <p className="display mb-3 flex shrink-0 items-center gap-2.5 px-4 text-15 font-semibold tracking-[0.2em]!">
        <svg viewBox="0 0 64 64" aria-hidden className="size-[18px] fill-active">
          <path d="M4 4H22L38 60H24ZM30 4H60L43 52Z" />
        </svg>
        VIRO
      </p>
      <Link page="overview" name="Overview" />
      {GROUPS.map((group) => (
        <div key={group.title} className="mt-2.5">
          <h2 className="px-4 pb-0.5 text-11 leading-4 text-tertiary">{group.title}</h2>
          {group.pages.map(([page, name]) => (
            <Link key={page} page={page} name={name} number={counts[page]} />
          ))}
        </div>
      ))}
      <div className="mt-auto pt-2.5"><Link page="settings" name="Settings" /></div>
    </nav>
  );
}

function Link({ page, name, number }: { page: Page; name: string; number?: number }) {
  const current = useStore((store) => store.page === page);
  const open = useStore((store) => store.open);
  return (
    <button
      type="button"
      aria-current={current ? "page" : undefined}
      onClick={() => { open(page); }}
      className={`relative flex h-[27px] w-full shrink-0 items-center gap-2.5 px-4 text-left -outline-offset-2 ${
        current ? "bg-hover text-active" : "text-secondary hover:bg-raised hover:text-primary"
      }`}
    >
      {current && <span aria-hidden className="absolute inset-y-0 left-0 w-0.5 bg-active" />}
      <Icon name={page} />
      <span className="flex-1">{name}</span>
      {number !== undefined && (
        <span aria-hidden className="font-mono text-11 text-tertiary">{number}</span>
      )}
    </button>
  );
}
