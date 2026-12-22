import { type KeyboardEvent, useMemo, useState } from "react";
import { describeError } from "../../lib/errors";
import type { Category } from "../../lib/generated/Category";
import type { ListedTweak } from "../../lib/generated/ListedTweak";
import type { Tab } from "../../lib/generated/Tab";
import { ipc } from "../../lib/ipc";
import { findTweak, usePreferences, useStore } from "../../lib/store";
import { currentChoice, isSuggested, isVisible, type Show, stageAll } from "../../lib/tweaks";
import { CATEGORIES, CATEGORY, count, TAB, TABS } from "../../lib/words";
import { Button } from "../../ui/Button";
import { Icon } from "../../ui/Icon";
import { Empty } from "../../ui/Notice";
import { PageHeader } from "../../ui/Page";
import { ScaleLegend } from "../../ui/Scale";
import { Select } from "../../ui/Select";
import { Tabs } from "../../ui/Tabs";
import { TextField } from "../../ui/TextField";
import { Inspector } from "./Inspector";
import { ROW, TweakRow } from "./TweakRow";

/** One page for every tab. The tab decides what it lists. */
export function TweaksPage() {
  const page = useStore((store) => store.page);
  const tab = TABS.find((tab) => tab === page) ?? null;
  const tweaks = useStore((store) => store.catalog?.tweaks);
  const states = useStore((store) => store.states);
  const filter = useStore((store) => store.filter);
  const selected = useStore((store) => findTweak(store.catalog, store.selected ?? ""));
  const advanced = usePreferences((preferences) => preferences.advanced);

  const visible = useMemo(
    () =>
      (tweaks ?? []).filter((tweak) =>
        isVisible(tweak, states?.[tweak.id], { ...filter, advanced, tab }),
      ),
    [tweaks, states, filter, advanced, tab],
  );
  const hidden = useMemo(
    () =>
      advanced
        ? 0
        : (tweaks ?? []).filter((tweak) =>
            isVisible(tweak, states?.[tweak.id], { ...filter, advanced: true, tab }),
          ).length - visible.length,
    [tweaks, states, filter, advanced, tab, visible],
  );
  const groups = useMemo(
    () =>
      tab === null
        ? group(visible, TABS, (tweak) => tweak.tab, (id) => TAB[id].name)
        : group(visible, CATEGORIES, (tweak) => tweak.category, (id) => CATEGORY[id]),
    [visible, tab],
  );

  return (
    // With large text in a low window the header would leave no room, so then the whole page scrolls.
    <div className="@container relative flex min-h-0 flex-1 flex-col overflow-x-hidden overflow-y-auto">
      <PageHeader
        title={tab === null ? "All tweaks" : TAB[tab].name}
        note={tab === null ? "Everything VIRO can change. Nothing is written before you review it, and every change can be undone." : TAB[tab].note}
      >
        {tab !== null && <WindowsTool tab={tab} />}
        <Search tab={tab} />
      </PageHeader>
      <Categories tab={tab} />
      <Toolbar visible={visible} />
      {/* The details take their room from the list alone, so the row that opened them stays where it is. */}
      <div className="flex min-h-32 flex-1">
        <div onKeyDown={walk} className="@container min-w-0 page-scroll">
          {groups.map(([name, tweaks]) => (
            <section key={name} aria-label={name} className="pb-2">
              <h2 className="sticky top-0 z-10 flex h-9 items-center gap-2 px-page glass-page font-semibold">
                {name}
                <span className="text-11 font-normal text-tertiary tabular-nums">{tweaks.length}</span>
              </h2>
              <div className="mx-page divide-y divide-rule overflow-hidden rounded-group border border-rule bg-panel">
                {tweaks.map((tweak) => <TweakRow key={tweak.id} tweak={tweak} />)}
              </div>
            </section>
          ))}
          {tweaks !== undefined && groups.length === 0 && <NothingFound />}
          {hidden > 0 && <Hidden number={hidden} />}
        </div>
        {selected !== undefined && <Inspector tweak={selected} />}
      </div>
    </div>
  );
}

function group<T extends string>(
  tweaks: readonly ListedTweak[],
  order: readonly T[],
  key: (tweak: ListedTweak) => T,
  name: (id: T) => string,
): [string, ListedTweak[]][] {
  return order
    .map((id): [string, ListedTweak[]] => [name(id), tweaks.filter((tweak) => key(tweak) === id)])
    .filter(([, members]) => members.length > 0);
}

/** Without this line a search could look as if VIRO did not know the setting. */
function Hidden({ number }: { number: number }) {
  const setAdvanced = usePreferences((preferences) => preferences.setAdvanced);
  return (
    <div className="mx-page mt-2 flex min-h-row items-center gap-6 rounded-group border border-dashed border-rule-strong px-4 py-2 text-secondary">
      <p className="max-w-prose flex-1">
        {count(number, "advanced tweak is", "advanced tweaks are")} hidden. They have a real cost, such as more heat or a
        feature that stops working.
      </p>
      <Button onClick={() => { setAdvanced(true); }}>Show them</Button>
    </div>
  );
}

/** Up and down move between rows. Left and right already belong to the scales. */
function walk(event: KeyboardEvent<HTMLElement>) {
  const step = { ArrowDown: 1, ArrowUp: -1 }[event.key];
  const row = (event.target as HTMLElement).closest<HTMLElement>(`[${ROW}]`);
  if (step === undefined || row === null || !(event.target instanceof HTMLButtonElement)) {
    return;
  }
  event.preventDefault();
  const rows = [...event.currentTarget.querySelectorAll<HTMLElement>(`[${ROW}]`)];
  rows[rows.indexOf(row) + step]?.querySelector("button")?.focus();
}

function WindowsTool({ tab }: { tab: Tab }) {
  const [failure, setFailure] = useState<string | null>(null);
  return (
    <div className="flex items-center gap-3">
      {failure !== null && <p role="alert" className="max-w-56 text-12 text-danger">{failure}</p>}
      <Button
        kind="quiet"
        title={`Opens ${TAB[tab].tool}, which is part of Windows`}
        onClick={() => {
          setFailure(null);
          ipc.openWindowsTool(tab).catch((error: unknown) => { setFailure(describeError(error)); });
        }}
      >
        <Icon name="open" className="size-3.5" />
        {TAB[tab].tool}
      </Button>
    </div>
  );
}

/** Ctrl+K finds the field by this name, from any page. */
export const SEARCH = "search";

function Search({ tab }: { tab: Tab | null }) {
  const query = useStore((store) => store.filter.query);
  const setFilter = useStore((store) => store.setFilter);

  return (
    <div className="relative w-60 shrink-0">
      <Icon name="search" className="pointer-events-none absolute inset-y-0 left-2.5 my-auto size-3.5 text-tertiary" />
      <TextField
        id={SEARCH}
        type="search"
        aria-label="Search tweaks"
        placeholder={tab === null ? "Search names or paths" : `Search ${TAB[tab].name}`}
        value={query}
        onChange={(event) => { setFilter({ query: event.target.value }); }}
        onKeyDown={(event) => {
          if (event.key === "Escape") {
            event.preventDefault();
            setFilter({ query: "" });
          }
        }}
        className="w-full pr-14 pl-8! [&::-webkit-search-cancel-button]:hidden"
      />
      <kbd className="pointer-events-none absolute inset-y-0 right-2.5 flex items-center font-sans text-11 text-tertiary">
        Ctrl K
      </kbd>
    </div>
  );
}

function Categories({ tab }: { tab: Tab | null }) {
  const tweaks = useStore((store) => store.catalog?.tweaks);
  const category = useStore((store) => store.filter.category);
  const setFilter = useStore((store) => store.setFilter);
  const here = (tweaks ?? []).filter((tweak) => tab === null || tweak.tab === tab);
  const present = CATEGORIES.filter((id) => here.some((tweak) => tweak.category === id));
  // One category would only repeat the heading of the list.
  if (present.length < 2) {
    return null;
  }
  return (
    <Tabs<Category | null>
      label="Category"
      tabs={[[null, "All"], ...present.map((id) => [id, CATEGORY[id]] as const)]}
      current={category}
      onPick={(category) => { setFilter({ category }); }}
    />
  );
}

const SHOW: [Show, string][] = [
  ["all", "Every setting"],
  ["suggested", "Suggested by VIRO"],
  ["different", "Not at the Windows default"],
  ["changed", "Changed by VIRO"],
  ["unavailable", "Not on this PC"],
];

function Toolbar({ visible }: { visible: readonly ListedTweak[] }) {
  const states = useStore((store) => store.states);
  const staged = useStore((store) => store.staged);
  const show = useStore((store) => store.filter.show);
  const setFilter = useStore((store) => store.setFilter);
  const setStaged = useStore((store) => store.setStaged);

  const open = visible.filter((tweak) => !(tweak.id in staged));
  const suggestions = open.flatMap((tweak) =>
    tweak.recommended !== null && isSuggested(tweak, states?.[tweak.id])
      ? [[tweak.id, tweak.recommended] as const]
      : [],
  );
  const defaults = open.flatMap((tweak) => {
    const state = states?.[tweak.id];
    return state !== undefined &&
      state.current.kind !== "unavailable" &&
      currentChoice(state) !== tweak.windowsDefault
      ? [[tweak.id, tweak.windowsDefault] as const]
      : [];
  });
  const stage = (choices: readonly (readonly [string, string])[]) => {
    if (states !== null) {
      setStaged(stageAll(staged, states, choices));
    }
  };

  return (
    <div className="flex shrink-0 flex-wrap items-center gap-x-5 gap-y-2 border-b border-rule px-page pb-3">
      <Select
        aria-label="Show"
        value={show}
        onChange={(event) => { setFilter({ show: event.target.value as Show }); }}
      >
        {SHOW.map(([id, name]) => <option key={id} value={id}>{name}</option>)}
      </Select>
      <ScaleLegend />
      <div className="ml-auto flex items-center gap-2">
        {defaults.length > 0 && (
          <Button
            kind="quiet"
            title="Stages the Windows default for every setting in this list that has another value"
            onClick={() => { stage(defaults); }}
          >
            Stage {count(defaults.length, "Windows default")}
          </Button>
        )}
        {suggestions.length > 0 && (
          <Button onClick={() => { stage(suggestions); }}>
            Stage {count(suggestions.length, "suggestion")}
          </Button>
        )}
      </div>
    </div>
  );
}

function NothingFound() {
  const show = useStore((store) => store.filter.show);
  const query = useStore((store) => store.filter.query);
  const setFilter = useStore((store) => store.setFilter);
  const reset = (
    <Button onClick={() => { setFilter({ category: null, show: "all", query: "" }); }}>
      Clear the filter
    </Button>
  );
  if (query !== "") {
    return (
      <Empty action={reset}>
        Nothing here matches “{query}”. Press Ctrl+K to search every tab.
      </Empty>
    );
  }
  const text: Record<Show, string> = {
    all: "Nothing in this category is shown.",
    suggested: "Nothing left to suggest. This PC already uses every recommended setting here.",
    different: "Every setting here is at the Windows default.",
    changed: "VIRO has not changed anything here.",
    unavailable: "Every tweak here works on this PC.",
  };
  return <Empty action={reset}>{text[show]}</Empty>;
}
