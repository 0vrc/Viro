import type { ComponentProps } from "react";
import { Icon } from "./Icon";

/** The browser's own menu, with VIRO's button around it. */
export function Select({ className = "", ...props }: ComponentProps<"select">) {
  return (
    <span className={`relative inline-flex shrink-0 ${className}`}>
      <select
        className="flex h-control w-full items-center rounded-control border border-rule-strong bg-raised pr-8 pl-3 font-medium text-primary shadow-control not-disabled:hover:border-control not-disabled:hover:bg-hover disabled:text-tertiary"
        {...props}
      />
      <Icon name="menu" className="pointer-events-none absolute inset-y-0 right-2 my-auto size-3.5 text-secondary" />
    </span>
  );
}
