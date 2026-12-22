interface Props<T> {
  label: string;
  /** The value, its name, and how many things it holds. */
  tabs: readonly (readonly [T, string, number?])[];
  current: T;
  onPick: (tab: T) => void;
}

/** A row of words that narrows what a page shows. */
export function Tabs<T extends string | null>({ label, tabs, current, onPick }: Props<T>) {
  return (
    <div role="group" aria-label={label} className="flex shrink-0 flex-wrap gap-1 px-[calc(var(--page)-0.375rem)] pb-3">
      {tabs.map(([id, name, number]) => (
        <button
          key={name}
          type="button"
          aria-pressed={current === id}
          onClick={() => { onPick(id); }}
          className={`h-control shrink-0 rounded-full border px-2.5 ${
            current === id
              ? "border-active/40 bg-selection font-medium text-primary"
              : "border-transparent text-secondary hover:bg-control/15 hover:text-primary"
          }`}
        >
          {name}{" "}
          {number !== undefined && (
            <span className="pl-1 text-11 font-normal text-tertiary tabular-nums">{number}</span>
          )}
        </button>
      ))}
    </div>
  );
}
