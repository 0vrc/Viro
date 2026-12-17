import { type ReactNode, useEffect, useRef } from "react";

interface Props {
  title: string;
  /** Left out while the dialog must stay open. */
  onClose?: () => void;
  children: ReactNode;
  footer?: ReactNode;
}

/** The browser's own dialog, which handles focus, Escape and the backdrop. */
export function Dialog({ title, onClose, children, footer }: Props) {
  const dialog = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    dialog.current?.showModal();
  }, []);

  return (
    <dialog
      ref={dialog}
      aria-labelledby="dialog-title"
      onCancel={(event) => {
        event.preventDefault();
        onClose?.();
      }}
      className="m-auto max-h-[86vh] w-[720px] max-w-[92vw] flex-col border border-rule-strong bg-panel p-0 text-primary backdrop:bg-canvas/80 open:flex"
    >
      <h2 id="dialog-title" className="shrink-0 border-b border-rule px-6 py-4 text-20 font-semibold">
        {title}
      </h2>
      <div className="relative min-h-0 flex-1 overflow-y-auto px-6">{children}</div>
      {footer !== undefined && (
        <div className="flex shrink-0 items-center gap-3 border-t border-rule px-6 py-4">{footer}</div>
      )}
    </dialog>
  );
}
