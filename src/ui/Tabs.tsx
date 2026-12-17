interface Props<T> {
  label: string;
  tabs: readonly (readonly [T, string])[];
  current: T;
  onPick: (tab: T) => void;
}

/** A row of words that narrows what a page shows. */
export function Tabs<T extends string | null>({ label, tabs, current, onPick }: Props<T>) {
  return (
    <div
      role="group"
      aria-label={label}
      className="flex shrink-0 flex-wrap gap-x-5 border-b border-rule px-8"
    >
      {tabs.map(([id, name]) => (
        <button
          key={name}
          type="button"
          aria-pressed={current === id}
          onClick={() => { onPick(id); }}
          className={`h-9 shrink-0 border-b-2 -outline-offset-2 ${
            current === id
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
