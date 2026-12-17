import { useEffect } from "react";
import { useStore } from "../lib/store";
import { count } from "../lib/words";
import { Button } from "../ui/Button";

/** Appears while changes are staged. Nothing is applied before the review. */
export function ChangeTray() {
  const staged = useStore((store) => store.staged);
  const reviewing = useStore((store) => store.reviewing !== null);
  const setStaged = useStore((store) => store.setStaged);
  const review = useStore((store) => store.review);
  const number = Object.keys(staged).length;

  useEffect(() => {
    if (number === 0 || reviewing) {
      return;
    }
    const open = (event: KeyboardEvent) => {
      if (event.ctrlKey && event.key === "Enter") {
        event.preventDefault();
        review(Object.values(staged));
      }
    };
    window.addEventListener("keydown", open);
    return () => { window.removeEventListener("keydown", open); };
  }, [number, reviewing, review, staged]);

  if (number === 0) {
    return null;
  }
  return (
    <div className="flex h-11 shrink-0 animate-tray items-center gap-4 border-t border-control bg-raised px-6">
      <p role="status" className="flex-1 font-medium">
        {count(number, "change")} staged.{" "}
        <span className="font-normal text-secondary">Nothing happens until you review and apply.</span>
      </p>
      <Button kind="quiet" onClick={() => { setStaged({}); }}>Discard</Button>
      <Button kind="primary" title="Ctrl+Enter" onClick={() => { review(Object.values(staged)); }}>
        Review
      </Button>
    </div>
  );
}
