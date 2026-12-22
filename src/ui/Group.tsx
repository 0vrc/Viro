import type { ReactNode } from "react";

interface Props {
  /** Names the group for screen readers when it has no title. */
  label?: string;
  title?: ReactNode;
  note?: ReactNode;
  action?: ReactNode;
  className?: string;
  children: ReactNode;
}

/** Rows that belong together, in one box with a hairline between them. */
export function Group({ label, title, note, action, className = "", children }: Props) {
  return (
    <section aria-label={label} className={className}>
      {title !== undefined && (
        <div className="flex min-h-control items-end gap-4 px-1 pb-2">
          <div className="min-w-0 flex-1">
            <h2 className="font-semibold">{title}</h2>
            {note !== undefined && <p className="max-w-prose text-12 text-secondary">{note}</p>}
          </div>
          {action}
        </div>
      )}
      <div className="divide-y divide-rule overflow-hidden rounded-group border border-rule bg-panel">{children}</div>
    </section>
  );
}

/** The mark of a row with a staged change. The row itself is `relative`. */
export function StagedMark() {
  return <span aria-hidden className="absolute inset-y-1.5 left-0 w-[0.1875rem] rounded-r-full bg-active" />;
}
