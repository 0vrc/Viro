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
 * VIRO's own control. A filled block marks what is set now, an outlined block
 * what is staged, a pointer the Windows default, and a ring the value before
 * VIRO. Underneath it is a plain radio group.
 */
export function Scale(props: Props) {
  const { label, name, choices, current, wanted, windowsDefault, before, onPick } = props;
  const at = (id: string | null) => choices.findIndex((choice) => choice.id === id);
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
        className="pointer-events-none absolute top-6 h-px bg-control"
        style={{ left: centre(0), right: centre(0) }}
      />
      {from >= 0 && to >= 0 && (
        <span
          aria-hidden
          className="pointer-events-none absolute top-[23px] h-[3px] bg-active transition-[left,right] duration-160 ease-out"
          style={{ left: centre(from), right: `calc(100% - ${centre(to)})` }}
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
              className={`h-4 max-w-full truncate rounded-control px-0.5 text-12 leading-4 outline-offset-0 outline-active peer-focus-visible:outline-2 ${
                isWanted ? "text-active" : "text-tertiary group-hover:text-primary"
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

function Mark({ current, wanted }: { current: boolean; wanted: boolean }) {
  if (current && wanted) {
    return <span className="h-3.5 w-2.5 bg-active" />;
  }
  if (current) {
    return <span className="h-3.5 w-2.5 bg-control" />;
  }
  if (wanted) {
    return <span className="h-3.5 w-2.5 border-2 border-active bg-canvas" />;
  }
  return <span className="h-2 w-px bg-control group-hover:h-3 group-hover:bg-primary" />;
}

export function DefaultPointer({ down = false }: { down?: boolean }) {
  return (
    <svg viewBox="0 0 8 6" className={`h-1.5 w-2 fill-secondary ${down ? "rotate-180" : ""}`}>
      <path d="M4 0 8 6H0Z" />
    </svg>
  );
}

export function BeforeRing() {
  return (
    <svg viewBox="0 0 6 6" className="size-1.5 fill-none stroke-secondary">
      <circle cx="3" cy="3" r="2.4" strokeWidth="1.2" />
    </svg>
  );
}

/** Explains the marks once per list. */
export function ScaleLegend() {
  return (
    <p aria-hidden className="flex items-center gap-4 text-11 text-tertiary">
      <span className="flex items-center gap-1.5">
        <span className="h-2.5 w-[7px] bg-active" /> Now
      </span>
      <span className="flex items-center gap-1.5">
        <span className="h-2.5 w-[7px] border-[1.5px] border-active" /> Staged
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
