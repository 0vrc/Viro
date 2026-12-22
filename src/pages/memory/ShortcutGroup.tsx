import { type KeyboardEvent, useState } from "react";
import { describeError } from "../../lib/errors";
import type { MemoryView } from "../../lib/generated/MemoryView";
import { keyOf, keysName, useMemory } from "../../lib/memory";
import { Button } from "../../ui/Button";
import { Group, Row } from "../../ui/Group";
import { Problem } from "../../ui/Notice";
import { Switch } from "../../ui/Switch";

/** Shift, Ctrl, Alt, the Windows keys and Caps Lock. */
const HELD = [16, 17, 18, 20, 91, 92];

export function ShortcutGroup({ view }: { view: MemoryView }) {
  const change = useMemory((memory) => memory.change);
  const problem = useMemory((memory) => memory.problem);
  const [listening, setListening] = useState(false);
  const { useShortcut, shortcut } = view.settings;
  const keys = keysName(shortcut);
  const listen = (event: KeyboardEvent) => {
    // Tab leaves the control as it always does.
    if (!listening || event.key === "Tab") {
      setListening(false);
      return;
    }
    event.preventDefault();
    // VIRO's own shortcuts must not see the new keys.
    event.stopPropagation();
    if (event.key === "Escape") {
      setListening(false);
      return;
    }
    // Windows registers virtual keys, and only this deprecated field holds them.
    // eslint-disable-next-line @typescript-eslint/no-deprecated
    const code = event.keyCode;
    if (event.repeat || event.metaKey || HELD.includes(code) || event.key === "AltGraph") {
      return;
    }
    setListening(false);
    void change({
      shortcut: { ctrl: event.ctrlKey, alt: event.altKey, shift: event.shiftKey, key: keyOf(code, event.key) },
    });
  };
  return (
    <Group title="Shortcut">
      <Switch
        title="Clean with a shortcut"
        detail="The keys start a clean from any program, and other programs no longer get them. If Windows has to ask for permission, its prompt opens on top of a game too."
        checked={useShortcut}
        onChange={(useShortcut) => void change({ useShortcut })}
      />
      <div>
        <Row title="Keys" note="Select the button, then press the new keys.">
          <Button
            aria-label={listening ? undefined : `Change the keys, now ${keys}`}
            className="min-w-32"
            onClick={() => { setListening(!listening); }}
            onBlur={() => { setListening(false); }}
            onKeyDown={listen}
          >
            {listening ? "Press the new keys. Escape cancels." : keys}
          </Button>
        </Row>
        <p role="status" className="sr-only">
          {listening ? "Listening." : `The keys are ${keys}.`}
        </p>
        {(problem?.change.shortcut !== undefined || (useShortcut && view.shortcutProblem !== null)) && (
          <div className="px-4">
            {problem?.change.shortcut !== undefined && (
              <Problem>{keysName(problem.change.shortcut)} was not taken. {problem.reason}</Problem>
            )}
            {useShortcut && view.shortcutProblem !== null && (
              <Problem>{keys} does not work. {describeError(view.shortcutProblem)}</Problem>
            )}
          </div>
        )}
        {keys === "Ctrl + F1" && (
          <p className="px-4 pb-2.5 text-12 text-secondary">
            Word and Excel use Ctrl + F1 to show or hide the ribbon. Windows cannot tell VIRO about such a conflict.
          </p>
        )}
      </div>
    </Group>
  );
}
