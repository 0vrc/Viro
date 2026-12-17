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
  const heading = useRef<HTMLHeadingElement>(null);
  useEffect(() => {
    dialog.current?.showModal();
    // The browser would focus the first button, so a key that is still held
    // down could press it.
    const first = dialog.current?.querySelector<HTMLElement>("input[type=text]");
    (first ?? heading.current)?.focus();
  }, []);

  return (
    <dialog
      ref={dialog}
      aria-labelledby="dialog-title"
      onCancel={(event) => {
        event.preventDefault();
        onClose?.();
      }}
      className="m-auto animate-page max-h-[86vh] w-[680px] max-w-[92vw] flex-col border border-rule-strong bg-panel p-0 text-primary backdrop:bg-canvas/80 open:flex"
    >
      <h2
        ref={heading}
        id="dialog-title"
        tabIndex={-1}
        className="display shrink-0 border-b border-rule px-5 py-2.5 text-15 leading-6 font-medium outline-none"
      >
        {title}
      </h2>
      <div className="relative min-h-0 flex-1 overflow-y-auto px-5">{children}</div>
      {footer !== undefined && (
        <div className="flex shrink-0 items-center gap-3 border-t border-rule px-5 py-2.5">{footer}</div>
      )}
    </dialog>
  );
}
