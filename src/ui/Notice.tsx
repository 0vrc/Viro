import type { ReactNode } from "react";
import { Icon } from "./Icon";

/** A problem with the page, across its whole width. */
export function Alert({ children, action }: { children: ReactNode; action?: ReactNode }) {
  return (
    <div
      role="alert"
      className="flex min-h-11 shrink-0 items-center gap-3 border-b border-danger/35 bg-danger/12 px-page py-2 font-medium select-text"
    >
      <Icon name="warning" className="size-4 text-danger" />
      <p className="min-w-0 flex-1">{children}</p>
      {action}
    </div>
  );
}

/** A problem with one thing, right where it belongs. */
export function Problem({ children }: { children: ReactNode }) {
  return (
    <p
      role="alert"
      className="my-2 flex items-start gap-2.5 rounded-control border border-danger/35 bg-danger/12 px-3 py-2 font-medium select-text"
    >
      <Icon name="warning" className="mt-0.5 size-4 text-danger" />
      <span className="min-w-0 flex-1 wrap-break-word">{children}</span>
    </p>
  );
}

/** Stands in for a reading that is not there yet, or says why it never came. */
export function Waiting({ failure }: { failure: string | null }) {
  return failure === null ? <p className="py-6 text-secondary">Reading</p> : <Problem>{failure}</Problem>;
}

/** Says why a page has nothing to show, and what to do about it. */
export function Empty({ children, action }: { children: ReactNode; action?: ReactNode }) {
  return (
    <div className="flex flex-col items-center gap-4 px-page py-14 text-center">
      <p className="max-w-md text-pretty text-secondary">{children}</p>
      {action}
    </div>
  );
}
