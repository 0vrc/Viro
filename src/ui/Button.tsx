import type { ComponentProps } from "react";

interface Props extends ComponentProps<"button"> {
  kind?: "primary" | "plain" | "quiet";
}

const LOOK = {
  primary: "bg-active text-canvas hover:bg-secondary disabled:bg-rule-strong disabled:text-tertiary",
  plain: "border border-control hover:bg-hover disabled:border-rule-strong disabled:text-tertiary",
  quiet: "text-secondary hover:text-active disabled:text-tertiary",
};

export function Button({ kind = "plain", className = "", ...props }: Props) {
  const padding = kind === "quiet" ? "px-2" : "px-4";
  return (
    <button
      type="button"
      className={`h-8 shrink-0 rounded-control font-medium whitespace-nowrap ${padding} ${LOOK[kind]} ${className}`}
      {...props}
    />
  );
}
