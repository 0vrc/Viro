import type { ReactNode } from "react";

export function PageHeader({ title, children }: { title: string; children?: ReactNode }) {
  return (
    <header className="flex min-h-16 shrink-0 items-center gap-6 px-8 pt-5 pb-4">
      <h1 className="flex-1 text-20 font-semibold">{title}</h1>
      {children}
    </header>
  );
}
