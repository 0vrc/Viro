import { useId } from "react";

interface Props {
  title: string;
  detail: string;
  checked: boolean;
  onChange: (checked: boolean) => void;
}

/** A preference of VIRO itself. It takes effect at once, unlike a tweak. */
export function Switch({ title, detail, checked, onChange }: Props) {
  const id = useId();
  return (
    <label className="flex min-h-row items-center gap-6 px-4 py-2.5">
      <span className="min-w-0 flex-1">
        <span className="block font-medium">{title}</span>
        <span id={id} className="block max-w-prose text-12 text-secondary">{detail}</span>
      </span>
      <span className="w-6 text-right text-12 text-secondary">{checked ? "On" : "Off"}</span>
      <input
        type="checkbox"
        role="switch"
        className="peer sr-only"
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
    </label>
  );
}
