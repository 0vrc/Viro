import type { ComponentProps } from "react";

export function TextField({ className = "", ...props }: ComponentProps<"input">) {
  return (
    <input
      className={`h-control rounded-control border border-control bg-raised px-2.5 select-text placeholder:text-tertiary ${className}`}
      {...props}
    />
  );
}
