import { describeError } from "../../lib/errors";
import type { OwnEntry } from "../../lib/generated/OwnEntry";
import { useStore } from "../../lib/store";
import { Row, StagedMark } from "../../ui/Group";
import { Scale } from "../../ui/Scale";

const CHOICES = [{ id: "off", label: "Off" }, { id: "on", label: "On" }];

/** An entry VIRO makes in Windows for itself. It is staged like any change. */
export function OwnRow({ entry, title, note }: { entry: OwnEntry; title: string; note: string }) {
  const staged = useStore((store) => store.staged[entry.subject]);
  const stageOther = useStore((store) => store.stageOther);
  const current = entry.enabled ? "on" : "off";
  const other = entry.enabled ? "off" : "on";
  // Switching off and undoing stay possible where switching on is not.
  const problem = entry.enabled || entry.changed ? null : entry.problem;
  const pick = (choice: string) => {
    if (choice === current) {
      stageOther(entry.subject, null);
    } else {
      stageOther(
        entry.subject,
        entry.changed
          ? { kind: "undo", subject: entry.subject }
          : { kind: "own", entry: entry.entry, enabled: choice === "on" },
      );
    }
  };
  return (
    <div className="relative">
      {staged !== undefined && <StagedMark />}
      <Row title={title} note={problem === null ? note : `${note} ${describeError(problem)}`}>
        {problem === null && (
          <div className="w-44 shrink-0">
            <Scale
              label={title}
              name={entry.subject}
              choices={CHOICES}
              current={current}
              wanted={staged === undefined ? current : other}
              before={entry.changed ? other : null}
              onPick={pick}
            />
          </div>
        )}
      </Row>
    </div>
  );
}
