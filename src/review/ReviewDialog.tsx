import { type ReactNode, useEffect, useState } from "react";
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
import { Icon } from "../ui/Icon";
import { Problem } from "../ui/Notice";
import { Path } from "../ui/Path";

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
      {step.kind === "failed" && <Problem>{step.message}</Problem>}
      {administrator > 0 && (step.kind === "ready" || busy) && protection === null && (
        <Note>
          Windows will ask for permission, because{" "}
          {count(administrator, "change affects", "changes affect")} every account on this PC.
        </Note>
      )}
      {protection !== null && <Note>{protection}</Note>}
      <ol className="divide-y divide-rule overflow-hidden rounded-group border border-rule bg-panel empty:hidden">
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

function Note({ children }: { children: ReactNode }) {
  return (
    <p className="flex items-start gap-2 px-1 pb-3 text-secondary">
      <Icon name="shield" className="mt-0.5 size-4" />
      <span className="min-w-0 flex-1">{children}</span>
    </p>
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
    // It can hold a whole error message, which has to wrap instead of pushing Close out of the sheet.
    <Button
      className="h-auto! min-h-control min-w-0 shrink! py-1 whitespace-normal!"
      disabled={label !== "Restart Explorer to finish"}
      onClick={() => void restart()}
    >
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
    <li className="px-4 py-2.5">
      <div className="flex items-start gap-4">
        <h3 className="min-w-0 flex-1 leading-5 font-medium">
          {review.title}{" "}
          <span className="font-normal text-secondary">
            {review.intent.kind === "undo" ? "back to before VIRO" : `to ${review.choice}`}
          </span>
        </h3>
        <Status review={review} result={result} waiting={waiting} />
      </div>
      {result !== undefined && !isVerified(result) && <Problem>{problem(result)}</Problem>}
      {review.lines.map((line) => (
        <div key={line.location} className="mt-1.5 font-mono select-text">
          <p className="text-11 leading-4 wrap-anywhere text-tertiary"><Path>{line.location}</Path></p>
          <p className="text-12 leading-5 wrap-anywhere">
            <span className="text-secondary">{line.before}</span>
            <span aria-label="becomes" className="px-2 text-tertiary">→</span>
            <span className="font-bold text-active">{line.after}</span>
          </p>
        </div>
      ))}
    </li>
  );
}

function Status({ review, result, waiting }: { review: Review; result: Applied | undefined; waiting: boolean }) {
  const applied = result !== undefined && isVerified(result);
  const failed = result !== undefined && !applied;
  const needsPermission = result === undefined && !waiting && review.problem === null
    && review.lines.length > 0 && review.administrator;
  return (
    <p
      className={`flex max-w-[55%] items-start justify-end gap-1.5 text-right text-12 leading-5 ${
        applied ? "font-medium text-good" : failed ? "font-medium text-danger" : "text-secondary"
      }`}
    >
      {applied && <Icon name="check" className="mt-[0.1875rem] size-3.5" />}
      {failed && <Icon name="warning" className="mt-[0.1875rem] size-3.5" />}
      {needsPermission && <Icon name="shield" className="mt-[0.1875rem] size-3.5" />}
      <span>{status(review, result, waiting)}</span>
    </p>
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
