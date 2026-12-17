import type { ReactNode } from "react";

/** A problem. Inverted, because VIRO has no red. */
export function Alert({ children, action }: { children: ReactNode; action?: ReactNode }) {
  return (
    <div
      role="alert"
      className="flex shrink-0 items-center gap-4 bg-active px-6 py-2.5 font-medium text-canvas select-text"
    >
      <p className="min-w-0 flex-1">{children}</p>
      {action}
    </div>
  );
}

export function Empty({ children, action }: { children: ReactNode; action?: ReactNode }) {
  return (
    <div className="flex flex-col items-start gap-4 px-8 py-16">
      <p className="max-w-md text-15 text-secondary">{children}</p>
      {action}
    </div>
  );
}
