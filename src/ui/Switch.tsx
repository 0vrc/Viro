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
    <label className="flex min-h-12 items-center gap-6 border-b border-rule py-1.5">
      <span className="min-w-0 flex-1">
        <span className="block font-medium">{title}</span>
        <span id={id} className="block text-12 text-secondary">{detail}</span>
      </span>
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
        className={`relative h-4 w-9 border outline-offset-2 outline-active peer-focus-visible:outline-2 ${
          checked ? "border-active" : "border-control"
        }`}
      >
        <span className={`absolute inset-y-0.5 left-0.5 w-3.5 transition-transform duration-120 ease-out ${checked ? "translate-x-4 bg-active" : "bg-control"}`} />
      </span>
      <span className="w-6 text-secondary">{checked ? "On" : "Off"}</span>
    </label>
  );
}
