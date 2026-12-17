import { type Page, useStore } from "../lib/store";

const GROUPS: { title: string; pages: [Page, string][] }[] = [
  { title: "Optimize", pages: [["tweaks", "Tweaks"], ["profiles", "Profiles"], ["games", "Games"]] },
  { title: "Maintain", pages: [["startup", "Startup"], ["apps", "Apps"], ["cleanup", "Cleanup"]] },
  { title: "Inspect", pages: [["system", "System"], ["measure", "Measure"]] },
  { title: "Recover", pages: [["history", "History"]] },
];

export function Sidebar() {
  return (
    <nav
      aria-label="Pages"
      className="flex w-52 shrink-0 flex-col overflow-y-auto border-r border-rule bg-panel py-4"
    >
      <p className="mb-5 flex shrink-0 items-center gap-3 px-6 text-15 font-semibold tracking-[0.18em]">
        <svg viewBox="0 0 64 64" aria-hidden className="size-5 fill-active">
          <path d="M4 4H22L38 60H24ZM30 4H60L43 52Z" />
        </svg>
        VIRO
      </p>
      <div className="mb-3.5"><Link page="overview" name="Overview" /></div>
      {GROUPS.map((group) => (
        <div key={group.title} className="mb-3.5">
          <h2 className="px-6 pb-1 text-12 text-tertiary">{group.title}</h2>
          {group.pages.map(([page, name]) => <Link key={page} page={page} name={name} />)}
        </div>
      ))}
      <div className="mt-auto"><Link page="settings" name="Settings" /></div>
    </nav>
  );
}

function Link({ page, name }: { page: Page; name: string }) {
  const current = useStore((store) => store.page === page);
  const open = useStore((store) => store.open);
  return (
    <button
      type="button"
      aria-current={current ? "page" : undefined}
      onClick={() => { open(page); }}
      className={`relative flex h-[30px] w-full items-center px-6 text-left -outline-offset-2 ${
        current ? "font-medium text-active" : "text-secondary hover:bg-hover hover:text-primary"
      }`}
    >
      {current && <span aria-hidden className="absolute inset-y-1.5 left-0 w-[3px] bg-active" />}
      {name}
    </button>
  );
}
