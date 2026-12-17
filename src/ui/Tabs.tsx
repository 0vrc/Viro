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
    <div
      role="group"
      aria-label={label}
      className="flex shrink-0 flex-wrap gap-x-5 border-b border-rule px-6"
    >
      {tabs.map(([id, name, number]) => (
        <button
          key={name}
          type="button"
          aria-pressed={current === id}
          onClick={() => { onPick(id); }}
          className={`h-8 shrink-0 border-b -outline-offset-2 ${
            current === id
              ? "border-active text-active"
              : "border-transparent text-secondary hover:text-primary"
          }`}
        >
          {name}
          {number !== undefined && (
            <span className="pl-1.5 font-mono text-11 text-tertiary">{number}</span>
          )}
        </button>
      ))}
    </div>
  );
}
