import { type ReactNode, useId } from "react";

interface Props {
  title: string;
  detail: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
  /** A control that belongs to the sentence. It stands before the switch. */
  children?: ReactNode;
}

/** A preference of VIRO itself. It takes effect at once, unlike a tweak. */
export function Switch({ title, detail, checked, onChange, children }: Props) {
  const id = useId();
  const text = (
    <>
      <span id={`${id}t`} className="block font-medium">{title}</span>
      <span id={id} className="block max-w-prose text-12 text-secondary">{detail}</span>
    </>
  );
  const control = (
    <>
      <span className="w-6 text-right text-12 text-secondary">{checked ? "On" : "Off"}</span>
      <input
        type="checkbox"
        id={`${id}i`}
        role="switch"
        className="peer sr-only"
        aria-labelledby={`${id}t`}
        aria-describedby={id}
        checked={checked}
        onChange={(event) => { onChange(event.target.checked); }}
      />
      <span
        aria-hidden
        className={`flex h-5.5 w-9.5 shrink-0 items-center rounded-full border p-0.5 outline-offset-2 outline-active peer-focus-visible:outline-2 ${
          checked ? "accent-fill border-transparent" : "border-control bg-control/25"
        }`}
      >
        <span
          className={`size-4 rounded-full shadow-control transition-transform duration-(--calm) ${
            checked ? "translate-x-4 bg-on-accent" : "bg-control"
          }`}
        />
      </span>
    </>
  );
  // A label may hold one control only, so a second one needs two labels.
  return children === undefined ? (
    <label className="flex min-h-row items-center gap-6 px-4 py-2.5">
      <span className="min-w-0 flex-1">{text}</span>
      {control}
    </label>
  ) : (
    <div className="flex min-h-row items-center gap-6 px-4 py-2.5">
      <label htmlFor={`${id}i`} className="min-w-0 flex-1">{text}</label>
      {children}
      <label className="flex items-center gap-6">{control}</label>
    </div>
  );
}
