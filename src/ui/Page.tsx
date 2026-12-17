import type { ReactNode } from "react";

interface Props {
  title: string;
  /** What the page is for, in a sentence or two. */
  note?: ReactNode;
  children?: ReactNode;
}

export function PageHeader({ title, note, children }: Props) {
  return (
    <header className="flex min-h-14 shrink-0 items-start gap-4 px-6 pt-4 pb-3">
      <div className="min-w-0 flex-1">
        <h1 className="display text-20 leading-7 font-medium">{title}</h1>
        {note !== undefined && <p className="max-w-3xl text-pretty text-secondary">{note}</p>}
      </div>
      {children}
    </header>
  );
}
