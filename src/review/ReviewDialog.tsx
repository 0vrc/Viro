import { useEffect, useState } from "react";
import { describeError, withoutRestorePoint } from "../lib/errors";
import type { Applied } from "../lib/generated/Applied";
import type { Intent } from "../lib/generated/Intent";
import type { RestorePoint } from "../lib/generated/RestorePoint";
import type { Restart } from "../lib/generated/Restart";
import type { Review } from "../lib/generated/Review";
import { ipc } from "../lib/ipc";
import { usePreferences, useStore } from "../lib/store";
import { unstage } from "../lib/tweaks";
import { count, RESTART } from "../lib/words";
import { Button } from "../ui/Button";
import { Check } from "../ui/Check";
import { Dialog } from "../ui/Dialog";

type Step =
  | { kind: "loading" }
  | { kind: "failed"; message: string }
  | { kind: "ready" }
  | { kind: "applying" }
  | { kind: "done" };

const PROTECTED: Record<RestorePoint, string> = {
  created: "Windows made a restore point first.",
  alreadyRecent: "Windows already had a restore point from the last day and kept that one.",
  turnedOff:
    "No restore point was made, because System Protection is off on this PC. VIRO’s own undo still works.",
};

export function ReviewDialog({ intents }: { intents: Intent[] }) {
  const [step, setStep] = useState<Step>({ kind: "loading" });
  const [reviews, setReviews] = useState<Review[]>([]);
  const [results, setResults] = useState<Record<number, Applied>>({});
  const [protection, setProtection] = useState<string | null>(null);
  const close = useStore((store) => store.review);
  const refresh = useStore((store) => store.refresh);
  const { restorePoint, setRestorePoint } = usePreferences();

  useEffect(() => {
    let current = true;
    ipc.review(intents).then(
      (found) => {
        if (current) {
          setReviews(found);
          setStep({ kind: "ready" });
        }
      },
      (error: unknown) => {
        if (current) {
          setStep({ kind: "failed", message: describeError(error) });
        }
      },
    );
    return () => { current = false; };
  }, [intents]);

  const ready = reviews.filter((review) => review.problem === null && review.lines.length > 0);
  const administrator = ready.filter((review) => review.administrator).length;

  async function apply() {
    setStep({ kind: "applying" });
    if (administrator > 0 && restorePoint) {
      try {
        setProtection(PROTECTED[await ipc.createRestorePoint()]);
      } catch (error) {
        setStep({ kind: "failed", message: withoutRestorePoint(error) });
        return;
      }
    }
    const changes = ready.map((review) => ({
      administrator: review.administrator,
      approved: { intent: review.intent, fingerprint: review.fingerprint },
    }));
    try {
      await ipc.apply(changes, ({ index, applied }) => {
        setResults((results) => ({ ...results, [index]: applied }));
        const review = ready[index];
        if (review !== undefined && isVerified(applied)) {
          useStore.setState(({ staged }) => ({ staged: unstage(staged, review.subject) }));
        }
      });
      setStep({ kind: "done" });
    } catch (error) {
      setStep({ kind: "failed", message: describeError(error) });
    }
    await refresh();
  }

  const busy = step.kind === "applying";
  const done = Object.values(results).filter(isVerified).length;
  const waitingFor = (restart: Restart) =>
    ready.filter((review, index) => review.restart === restart && isVerified(results[index])).length;
  const restarts = waitingFor("reboot") + waitingFor("signOut");
  return (
    <Dialog
      title={titleOf(step, done, ready.length)}
      onClose={busy ? undefined : () => { close(null); }}
      footer={
        step.kind === "ready" ? (
          <>
            {administrator > 0 && (
              <label className="flex flex-1 items-center gap-2 text-secondary">
                <Check checked={restorePoint} onChange={setRestorePoint} />
                Create a restore point first
              </label>
            )}
            <Button key="cancel" className="ml-auto" onClick={() => { close(null); }}>Cancel</Button>
            <Button key="apply" kind="primary" disabled={ready.length === 0} onClick={() => void apply()}>
              Apply {count(ready.length, "change")}
            </Button>
          </>
        ) : (
          <>
            <p role="status" className="flex-1 text-secondary">
              {busy && "Keep VIRO open. Each change is checked after it is made."}
              {step.kind === "done" && restarts > 0 &&
                `${count(restarts, "change takes", "changes take")} effect after a restart.`}
            </p>
            {step.kind === "done" && waitingFor("explorer") > 0 && <RestartExplorer />}
            <Button key="close" disabled={busy} onClick={() => { close(null); }}>Close</Button>
          </>
        )
      }
    >
      {step.kind === "loading" && <p className="py-8 text-secondary">Reading current values</p>}
      {step.kind === "failed" && (
        <p role="alert" className="my-4 bg-active px-4 py-3 font-medium text-canvas">
          {step.message}
        </p>
      )}
      {administrator > 0 && step.kind === "ready" && (
        <p className="border-b border-rule py-2.5 text-secondary">
          Windows will ask for permission, because{" "}
          {count(administrator, "change affects", "changes affect")} every account on this PC.
        </p>
      )}
      {protection !== null && (
        <p className="border-b border-rule py-2.5 text-secondary">{protection}</p>
      )}
      <ol>
        {reviews.map((review) => {
          const index = ready.indexOf(review);
          return (
            <Change
              key={review.subject}
              review={review}
              result={results[index]}
              waiting={busy && index >= 0}
            />
          );
        })}
      </ol>
    </Dialog>
  );
}

/** Folder windows close, so this is never done without asking. */
function RestartExplorer() {
  const refresh = useStore((store) => store.refresh);
  const [label, setLabel] = useState("Restart Explorer to finish");
  const restart = async () => {
    setLabel("Restarting Explorer");
    try {
      await ipc.runTool("restartExplorer");
      setLabel("Explorer restarted");
      await refresh();
    } catch (error) {
      setLabel(describeError(error));
    }
  };
  return (
    <Button disabled={label !== "Restart Explorer to finish"} onClick={() => void restart()}>
      {label}
    </Button>
  );
}

function titleOf(step: Step, done: number, total: number): string {
  if (step.kind === "applying") {
    return "Applying changes";
  }
  if (step.kind !== "done") {
    return "Review changes";
  }
  return done === total
    ? `${count(done, "change")} applied and checked`
    : `${String(done)} of ${count(total, "change")} applied`;
}

function Change(props: { review: Review; result: Applied | undefined; waiting: boolean }) {
  const { review, result, waiting } = props;
  return (
    <li className="border-b border-rule py-2.5 last:border-b-0">
      <div className="flex items-baseline gap-4">
        <h3 className="min-w-0 flex-1 font-medium">
          {review.title}{" "}
          <span className="font-normal text-secondary">
            {review.intent.kind === "undo" ? "back to before VIRO" : `to ${review.choice}`}
          </span>
        </h3>
        <p className="text-right text-12 text-secondary">{status(review, result, waiting)}</p>
      </div>
      {result !== undefined && !isVerified(result) && (
        <p role="alert" className="mt-2 bg-active px-3 py-2 font-medium text-canvas select-text">
          {problem(result)}
        </p>
      )}
      {review.lines.map((line) => (
        <div key={line.location} className="mt-1 font-mono text-11 leading-4 select-text">
          <p className="wrap-anywhere text-tertiary">{line.location}</p>
          <p className="wrap-anywhere">
            <span className="text-secondary">{line.before}</span>
            <span aria-label="becomes" className="px-2 text-tertiary">→</span>
            <span className="text-active">{line.after}</span>
          </p>
        </div>
      ))}
    </li>
  );
}

function status(review: Review, result: Applied | undefined, waiting: boolean): string {
  if (result !== undefined) {
    return isVerified(result) ? "Applied" : "Not applied";
  }
  if (waiting) {
    return "Waiting";
  }
  if (review.problem !== null) {
    return `Skipped. ${review.problem}.`;
  }
  if (review.lines.length === 0) {
    return "Already set";
  }
  return [
    review.administrator && "Administrator",
    review.restart !== "none" && RESTART[review.restart],
  ]
    .filter(Boolean)
    .join(". ");
}

function isVerified(applied: Applied | undefined): boolean {
  return applied?.kind === "finished" && applied.detail.kind === "verified";
}

function problem(applied: Applied): string {
  if (applied.kind === "failed") {
    return describeError(applied.detail);
  }
  switch (applied.detail.kind) {
    case "verified":
      return "";
    case "rolledBack":
      return `This change was put back, because ${applied.detail.reason}.`;
    case "incomplete":
      return `This change stopped, because ${applied.detail.reason}. These settings could not be put back: ${applied.detail.left.join(", ")}.`;
  }
}
