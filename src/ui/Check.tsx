interface Props {
  checked: boolean;
  disabled?: boolean;
  onChange: (checked: boolean) => void;
  "aria-label"?: string;
}

export function Check({ onChange, ...props }: Props) {
  return (
    <input
      type="checkbox"
      className="size-4 shrink-0 appearance-none border border-control bg-canvas checked:border-active checked:bg-active checked:shadow-[inset_0_0_0_2px_var(--color-canvas)] disabled:border-rule-strong forced-colors:appearance-auto"
      onChange={(event) => { onChange(event.target.checked); }}
      {...props}
    />
  );
}
