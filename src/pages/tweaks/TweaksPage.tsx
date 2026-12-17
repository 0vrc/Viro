import { useEffect, useMemo, useRef } from "react";
import type { Category } from "../../lib/generated/Category";
import type { Tweak } from "../../lib/generated/Tweak";
import { findTweak, usePreferences, useStore } from "../../lib/store";
import { isSuggested, isVisible, type Show, stageAll } from "../../lib/tweaks";
import { CATEGORIES, CATEGORY, count } from "../../lib/words";
import { Button } from "../../ui/Button";
import { Empty } from "../../ui/Notice";
import { PageHeader } from "../../ui/Page";
import { ScaleLegend } from "../../ui/Scale";
import { Inspector } from "./Inspector";
import { TweakRow } from "./TweakRow";

const SHOW: [Show, string][] = [
  ["all", "All"],
  ["suggested", "Suggested"],
  ["changed", "Changed by VIRO"],
  ["unavailable", "Not available"],
];

export function TweaksPage() {
  const catalog = useStore((store) => store.catalog);
  const states = useStore((store) => store.states);
  const filter = useStore((store) => store.filter);
  const selected = useStore((store) => store.selected);
  const advanced = usePreferences((preferences) => preferences.advanced);

  const groups = useMemo(() => {
    const visible = (catalog?.tweaks ?? []).filter((tweak) =>
      isVisible(tweak, states?.[tweak.id], { ...filter, advanced }),
    );
    return CATEGORIES.map(
      (category) => [category, visible.filter((tweak) => tweak.category === category)] as const,
    ).filter(([, tweaks]) => tweaks.length > 0);
  }, [catalog, states, filter, advanced]);

  const tweak = selected === null ? undefined : findTweak(catalog, selected);
  return (
    <div className="relative flex min-h-0 flex-1">
      <div className="flex min-w-0 flex-1 flex-col">
        <PageHeader title="Tweaks"><Search /></PageHeader>
        <Categories />
        <Toolbar />
        <div className="relative min-h-0 flex-1 overflow-y-auto pb-10">
          {groups.map(([category, tweaks]) => (
            <Group key={category} category={category} tweaks={tweaks} />
          ))}
          {catalog !== null && groups.length === 0 && <NothingFound />}
        </div>
      </div>
      {tweak !== undefined && <Inspector tweak={tweak} />}
    </div>
  );
}

function Group({ category, tweaks }: { category: Category; tweaks: readonly Tweak[] }) {
  return (
    <section aria-label={CATEGORY[category]}>
      <h2 className="sticky top-0 z-10 flex h-8 items-center justify-between border-b border-rule bg-canvas px-8 text-12 text-tertiary">
        {CATEGORY[category]}
        <span>{tweaks.length}</span>
      </h2>
      {tweaks.map((tweak) => <TweakRow key={tweak.id} tweak={tweak} />)}
    </section>
  );
}

function Search() {
  const query = useStore((store) => store.filter.query);
  const setFilter = useStore((store) => store.setFilter);
  const input = useRef<HTMLInputElement>(null);

  useEffect(() => {
    const focus = (event: KeyboardEvent) => {
      if (event.ctrlKey && event.key.toLowerCase() === "k") {
        event.preventDefault();
        input.current?.select();
      }
    };
    window.addEventListener("keydown", focus);
    return () => { window.removeEventListener("keydown", focus); };
  }, []);

  return (
    <div className="relative w-72">
      <input
        ref={input}
        type="search"
        aria-label="Search tweaks"
        placeholder="Search names or registry paths"
        value={query}
        onChange={(event) => { setFilter({ query: event.target.value }); }}
        onKeyDown={(event) => {
          if (event.key === "Escape") {
            event.preventDefault();
            setFilter({ query: "" });
          }
        }}
        className="h-8 w-full rounded-control border border-control bg-canvas pr-14 pl-3 placeholder:text-tertiary [&::-webkit-search-cancel-button]:hidden"
      />
      <kbd className="pointer-events-none absolute inset-y-0 right-3 flex items-center font-sans text-12 text-tertiary">
        Ctrl K
      </kbd>
    </div>
  );
}

function Categories() {
  const category = useStore((store) => store.filter.category);
  const setFilter = useStore((store) => store.setFilter);
  const all: [Category | null, string][] = [
    [null, "All"],
    ...CATEGORIES.map((id): [Category, string] => [id, CATEGORY[id]]),
  ];
  return (
    <div
      role="group"
      aria-label="Category"
      className="flex shrink-0 flex-wrap gap-x-5 border-b border-rule px-8"
    >
      {all.map(([id, name]) => (
        <button
          key={name}
          type="button"
          aria-pressed={category === id}
          onClick={() => { setFilter({ category: id }); }}
          className={`h-9 shrink-0 border-b-2 -outline-offset-2 ${
            category === id
              ? "border-active font-medium text-active"
              : "border-transparent text-secondary hover:text-primary"
          }`}
        >
          {name}
        </button>
      ))}
    </div>
  );
}

function Toolbar() {
  const catalog = useStore((store) => store.catalog);
  const states = useStore((store) => store.states);
  const staged = useStore((store) => store.staged);
  const show = useStore((store) => store.filter.show);
  const setFilter = useStore((store) => store.setFilter);
  const setStaged = useStore((store) => store.setStaged);

  const suggestions = (catalog?.tweaks ?? [])
    .filter((tweak) => isSuggested(tweak, states?.[tweak.id]) && !(tweak.id in staged))
    .flatMap((tweak) =>
      tweak.recommended === null ? [] : [[tweak.id, tweak.recommended] as const],
    );

  return (
    <div className="flex min-h-12 shrink-0 flex-wrap items-center gap-x-6 gap-y-1 px-8 py-2">
      <label className="flex items-center gap-2 text-secondary">
        Show
        <select
          value={show}
          onChange={(event) => { setFilter({ show: event.target.value as Show }); }}
          className="h-7 rounded-control border border-control bg-canvas px-2 text-primary"
        >
          {SHOW.map(([id, name]) => <option key={id} value={id}>{name}</option>)}
        </select>
      </label>
      <ScaleLegend />
      {states !== null && suggestions.length > 0 && (
        <Button
          className="ml-auto"
          onClick={() => { setStaged(stageAll(staged, states, suggestions)); }}
        >
          Stage {count(suggestions.length, "suggestion")}
        </Button>
      )}
    </div>
  );
}

function NothingFound() {
  const show = useStore((store) => store.filter.show);
  const query = useStore((store) => store.filter.query);
  const setFilter = useStore((store) => store.setFilter);
  const reset = (
    <Button onClick={() => { setFilter({ category: null, show: "all", query: "" }); }}>
      Show every tweak
    </Button>
  );
  if (query !== "") {
    return (
      <Empty action={reset}>
        Nothing matches “{query}”. Advanced tweaks are hidden unless you turn them on in Settings.
      </Empty>
    );
  }
  const text = {
    all: "No tweaks in this category fit this PC.",
    suggested: "Nothing left to suggest. This PC already uses every recommended setting here.",
    changed: "VIRO has not changed anything here.",
    unavailable: "Every tweak here works on this PC.",
  };
  return <Empty action={reset}>{text[show]}</Empty>;
}
