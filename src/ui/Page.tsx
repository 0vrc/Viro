import type { ReactNode } from "react";

interface Props {
  title: string;
  /** What the page is for, in a sentence or two. */
  note?: ReactNode;
  children?: ReactNode;
}

export function PageHeader({ title, note, children }: Props) {
  return (
    <header className="flex shrink-0 flex-wrap items-start gap-x-4 gap-y-3 px-page pt-5 pb-4">
      <div className="min-w-80 flex-1">
        <h1 className="display text-20 leading-7 font-semibold">{title}</h1>
        {note !== undefined && <p className="max-w-3xl text-pretty text-secondary">{note}</p>}
      </div>
      {children !== undefined && <div className="flex items-center gap-3">{children}</div>}
    </header>
  );
}
