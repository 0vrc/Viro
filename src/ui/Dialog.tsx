import { type ReactNode, useLayoutEffect, useRef } from "react";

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
  useLayoutEffect(() => {
    const box = dialog.current;
    box?.showModal();
    // The browser would focus the first button, so a key that is still held
    // down could press it.
    const first = box?.querySelector<HTMLElement>("input[type=text]");
    (first ?? heading.current)?.focus();
    // Closing gives the focus back. Only removing the dialog would lose it.
    return () => { box?.close(); };
  }, []);

  return (
    <dialog
      ref={dialog}
      aria-labelledby="dialog-title"
      onCancel={(event) => {
        event.preventDefault();
        onClose?.();
      }}
      // Centred over the page, not the window. Blur does not work over the see-through sidebar.
      className="m-auto max-h-[86vh] w-[42.5rem] max-w-[calc(100vw-var(--sidebar)-3rem)] animate-sheet flex-col overflow-hidden rounded-sheet border border-rule-strong glass p-0 text-primary shadow-sheet inset-shadow-edge backdrop:bg-(--c-scrim) open:flex left-(--sidebar)!"
    >
      <h2
        ref={heading}
        id="dialog-title"
        tabIndex={-1}
        className="display shrink-0 px-5 pt-4 pb-2 text-15 leading-6 font-semibold wrap-anywhere outline-none"
      >
        {title}
      </h2>
      {/* The browser lets the keyboard scroll this when nothing in it takes the focus. */}
      <div className="relative min-h-0 flex-1 overflow-y-auto px-5 pb-4 -outline-offset-2">{children}</div>
      {footer !== undefined && (
        <div className="flex shrink-0 items-center gap-2.5 border-t border-rule-strong/60 px-5 py-3">{footer}</div>
      )}
    </dialog>
  );
}
