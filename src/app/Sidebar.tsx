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
  { title: "Maintain", pages: [["startup", "Startup"], ["apps", "Apps"], ["cleanup", "Cleanup"], ["memory", "Memory"]] },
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

  // It has no background of its own, so the glass of the window shows.
  return (
    <nav aria-label="Pages" className="flex w-(--sidebar) shrink-0 flex-col pb-2">
      <div className="min-h-0 flex-1 overflow-y-auto px-2.5 pt-1">
        <Link page="overview" name="Overview" />
        {GROUPS.map((group) => (
          // In a low window the gaps give way first, before the list has to scroll.
          <div key={group.title} className="mt-[min(0.75rem,1.2vh)]">
            <h2 className="px-2 pb-1 text-11 leading-4 font-semibold text-tertiary">{group.title}</h2>
            {group.pages.map(([page, name]) => (
              <Link key={page} page={page} name={name} number={counts[page]} />
            ))}
          </div>
        ))}
      </div>
      <div className="px-2.5 pt-[min(0.75rem,1.2vh)]"><Link page="settings" name="Settings" /></div>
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
      className={`flex h-nav w-full shrink-0 items-center gap-2.5 rounded-control px-2 text-left -outline-offset-2 ${
        current ? "bg-selection font-medium text-primary" : "text-secondary hover:bg-control/15 hover:text-primary"
      }`}
    >
      <Icon name={page} className={`size-4 ${current ? "text-active" : ""}`} />
      <span className="min-w-0 flex-1 truncate">{name}</span>
      {number !== undefined && (
        <span aria-hidden className={`text-11 font-normal tabular-nums ${current ? "text-secondary" : "text-tertiary"}`}>{number}</span>
      )}
    </button>
  );
}
