import type { ComponentProps } from "react";

interface Props extends ComponentProps<"button"> {
  /** `danger` is for the last click before something is gone for good. */
  kind?: "primary" | "plain" | "quiet" | "danger";
}

const OFF = "disabled:border-rule disabled:bg-panel disabled:bg-none disabled:text-tertiary disabled:shadow-none";
const FILL = `px-3.5 shadow-control inset-shadow-edge not-disabled:hover:brightness-93 not-disabled:active:brightness-86 disabled:border ${OFF}`;

const LOOK = {
  primary: `accent-fill ${FILL}`,
  danger: `danger-fill ${FILL}`,
  plain: `border border-rule-strong bg-raised px-3 shadow-control not-disabled:hover:border-control not-disabled:hover:bg-hover ${OFF}`,
  quiet: "px-2 text-secondary not-disabled:hover:bg-control/15 not-disabled:hover:text-primary disabled:text-tertiary",
};

export function Button({ kind = "plain", className = "", ...props }: Props) {
  return (
    <button
      type="button"
      className={`inline-flex h-control shrink-0 items-center justify-center gap-1.5 rounded-control font-medium whitespace-nowrap not-disabled:active:scale-[calc(1-0.03*var(--shift))] ${LOOK[kind]} ${className}`}
      {...props}
    />
  );
}
