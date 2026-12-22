import type { Choice } from "../lib/generated/Choice";

interface Props {
  /** Names the setting for screen readers. */
  label: string;
  name: string;
  choices: readonly Choice[];
  /** What is set now, or `null` when it is none of the choices. */
  current: string | null;
  /** What will be set once changes are applied. */
  wanted: string | null;
  /** Left out where Windows has no default of its own. */
  windowsDefault?: string;
  /** The choice before VIRO, when VIRO changed it and the choice is known. */
  before?: string | null;
  onPick: (choice: string) => void;
}

/**
 * VIRO's own control, a slider with named stops. A filled knob marks what is
 * set now, an open knob what is staged, a pointer the Windows default, and a
 * ring the value before VIRO. Underneath it is a plain radio group.
 */
export function Scale(props: Props) {
  const { label, name, choices, current, wanted, windowsDefault, before, onPick } = props;
  const at = (id: string | null) => choices.findIndex((choice) => choice.id === id);
  const steps = choices.length - 1;
  const centre = (index: number) => `${String(((index + 0.5) / choices.length) * 100)}%`;
  const [from, to] = [at(current), at(wanted)].sort((a, b) => a - b) as [number, number];

  return (
    <div
      role="radiogroup"
      aria-label={label}
      className="relative grid h-10 w-full"
      style={{ gridTemplateColumns: `repeat(${String(choices.length)}, minmax(0, 1fr))` }}
    >
      <span
        aria-hidden
        className="pointer-events-none absolute top-[1.4375rem] h-0.5 rounded-full bg-rule-strong"
        style={{ left: centre(0), right: centre(0) }}
      />
      {from >= 0 && to >= 0 && (
        <span
          aria-hidden
          className="pointer-events-none absolute top-[1.4375rem] h-0.5 origin-left bg-active transition-transform duration-(--calm)"
          style={{
            left: centre(0),
            right: centre(0),
            transform: `translateX(${String((from / steps) * 100)}%) scaleX(${String((to - from) / steps)})`,
          }}
        />
      )}
      {choices.map((choice) => {
        const isCurrent = choice.id === current;
        const isWanted = choice.id === wanted;
        return (
          <label
            key={choice.id}
            className="group relative flex cursor-default flex-col items-center"
          >
            <input
              type="radio"
              className="peer sr-only"
              name={name}
              checked={isWanted}
              onChange={() => { onPick(choice.id); }}
              // A radio does not change when it is already checked, so clicking
              // the current choice still has to clear a custom or staged value.
              onClick={() => { onPick(choice.id); }}
            />
            <span
              title={choice.label}
              className={`h-4 max-w-full truncate rounded-mark text-12 leading-4 outline-offset-2 outline-active peer-focus-visible:outline-2 ${
                isWanted ? "font-medium text-primary" : "text-tertiary group-hover:text-primary"
              }`}
            >
              {choice.label}
              {marks(isCurrent, isWanted, choice.id === windowsDefault, choice.id === before)}
            </span>
            <span aria-hidden className="relative flex h-4 items-center justify-center">
              <Mark current={isCurrent} wanted={isWanted} />
            </span>
            <span aria-hidden className="flex h-2 items-start gap-1">
              {choice.id === windowsDefault && <DefaultPointer />}
              {choice.id === before && <BeforeRing />}
            </span>
          </label>
        );
      })}
    </div>
  );
}

function marks(current: boolean, wanted: boolean, isDefault: boolean, before: boolean) {
  const notes = [
    current && "set now",
    wanted && !current && "staged",
    isDefault && "Windows default",
    before && "before VIRO",
  ].filter(Boolean);
  return notes.length > 0 && <span className="sr-only">, {notes.join(", ")}</span>;
}

export function Mark({ current, wanted }: { current: boolean; wanted: boolean }) {
  if (current && wanted) {
    return <span className="size-3.5 rounded-full accent-fill shadow-control" />;
  }
  if (current) {
    return <span className="size-2.5 rounded-full bg-control" />;
  }
  if (wanted) {
    return <span className="size-3.5 rounded-full border-[0.1875rem] border-active bg-canvas" />;
  }
  return <span className="size-1.5 rounded-full bg-control transition-transform group-hover:scale-150 group-hover:bg-primary" />;
}

export function DefaultPointer({ down = false }: { down?: boolean }) {
  return (
    <svg aria-hidden viewBox="0 0 8 6" className={`h-1.5 w-2 fill-secondary ${down ? "rotate-180" : ""}`}>
      <path d="M4 0 8 6H0Z" />
    </svg>
  );
}

export function BeforeRing() {
  return (
    <svg aria-hidden viewBox="0 0 6 6" className="size-1.5 fill-none stroke-secondary">
      <circle cx="3" cy="3" r="2.4" strokeWidth="1.2" />
    </svg>
  );
}

/** Explains the marks once per list. */
export function ScaleLegend() {
  return (
    <p aria-hidden className="flex items-center gap-4 text-11 text-tertiary">
      <span className="flex items-center gap-1.5">
        <span className="size-2.5 rounded-full accent-fill" /> Now
      </span>
      <span className="flex items-center gap-1.5">
        <span className="size-2.5 rounded-full border-2 border-active" /> Staged
      </span>
      <span className="flex items-center gap-1.5">
        <DefaultPointer /> Windows default
      </span>
      <span className="flex items-center gap-1.5">
        <BeforeRing /> Before VIRO
      </span>
    </p>
  );
}
