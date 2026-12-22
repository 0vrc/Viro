import type { ReactNode } from "react";
import { Icon } from "./Icon";

interface GroupProps {
  /** Names the group for screen readers when it has no title. */
  label?: string;
  title?: ReactNode;
  note?: ReactNode;
  action?: ReactNode;
  className?: string;
  children: ReactNode;
}

/** Rows that belong together, in one box with a hairline between them. */
export function Group({ label, title, note, action, className = "", children }: GroupProps) {
  return (
    <section aria-label={label} className={`min-w-0 ${className}`}>
      {title !== undefined && (
        <div className="flex min-h-control items-center gap-4 px-1 pb-2">
          <div className="min-w-0 flex-1">
            <h2 className="font-semibold">{title}</h2>
            {note !== undefined && <p className="max-w-2xl text-12 text-pretty text-secondary">{note}</p>}
          </div>
          {action}
        </div>
      )}
      <div className="divide-y divide-rule overflow-hidden rounded-group border border-rule bg-panel">{children}</div>
    </section>
  );
}

interface RowProps {
  title: ReactNode;
  note?: ReactNode;
  /** What stands at the end: a value, a control or a button. */
  children?: ReactNode;
}

/** One thing in a group, and what to know about it. */
export function Row({ title, note, children }: RowProps) {
  return (
    <div className="flex min-h-row items-center gap-5 px-4 py-2.5">
      <div className="min-w-0 flex-1">
        <h3 className="font-medium">{title}</h3>
        {note !== undefined && <p className="max-w-prose text-12 text-pretty text-secondary">{note}</p>}
      </div>
      {children}
    </div>
  );
}

/** The mark of a row with a staged change. The row itself is `relative`. */
export function StagedMark() {
  return <span aria-hidden className="absolute inset-y-1.5 left-0 w-[0.1875rem] rounded-r-full bg-active" />;
}

/** The arrow of a `details` with the class `group`. It turns when that opens. */
export function Arrow() {
  return (
    <Icon name="chevron" className="size-3 text-tertiary transition-transform duration-(--quick) group-open:rotate-90" />
  );
}

/** More about the same thing, for those who want it. */
export function More({ summary, children }: { summary: ReactNode; children: ReactNode }) {
  return (
    <details className="group">
      <summary className="-ml-1 flex h-control w-fit items-center gap-1.5 rounded-control px-1 text-secondary hover:text-primary">
        <Arrow />
        {summary}
      </summary>
      {children}
    </details>
  );
}
