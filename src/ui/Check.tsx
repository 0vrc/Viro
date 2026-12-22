import { Icon } from "./Icon";

interface Props {
  checked: boolean;
  disabled?: boolean;
  onChange: (checked: boolean) => void;
  "aria-label"?: string;
}

export function Check({ onChange, ...props }: Props) {
  return (
    <span className="relative grid size-4 shrink-0">
      <input
        type="checkbox"
        className="peer size-full appearance-none rounded-mark border border-control bg-raised checked:accent-fill checked:border-transparent disabled:border-rule-strong forced-colors:appearance-auto"
        onChange={(event) => { onChange(event.target.checked); }}
        {...props}
      />
      <Icon
        name="check"
        className="pointer-events-none absolute inset-0 size-4 stroke-[2.2] text-on-accent opacity-0 peer-checked:opacity-100 forced-colors:hidden"
      />
    </span>
  );
}
