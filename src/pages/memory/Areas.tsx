import { describeError } from "../../lib/errors";
import type { MemoryView } from "../../lib/generated/MemoryView";
import { useMemory } from "../../lib/memory";
import { Check } from "../../ui/Check";
import { Group } from "../../ui/Group";
import { Icon } from "../../ui/Icon";

export function Areas({ view }: { view: MemoryView }) {
  const change = useMemory((memory) => memory.change);
  const selected = view.settings.areas;
  return (
    <Group title="What to clean" note="Each part has a cost, which stands next to it.">
      {view.areas.map(({ area, title, detail, cost, documented, freezes }) => {
        const checked = selected.includes(area);
        const refused = view.refused.find((one) => one.area === area)?.problem;
        return (
          <label
            key={area}
            className={`grid min-h-row grid-cols-[1rem_minmax(0,3fr)_minmax(0,2fr)] items-center gap-4 px-4 py-2 ${
              checked ? "bg-selection" : "hover:bg-hover"
            }`}
          >
            <Check
              checked={checked}
              onChange={(on) =>
                void change({
                  areas: on ? [...selected, area] : selected.filter((other) => other !== area),
                })
              }
            />
            <span className="min-w-0">
              <span className="block font-medium">{title}</span>
              <span className="block text-12 text-pretty text-secondary">{detail}</span>
              {!documented && <span className="block text-12 text-secondary">Microsoft does not document this call.</span>}
              {freezes && (
                <span className="block text-12 text-secondary">Runs only when you ask, never by itself.</span>
              )}
              {refused && !checked && (
                <span className="flex items-start gap-1.5 text-12 text-warn">
                  <Icon name="warning" className="mt-0.5 size-3.5" />
                  <span className="min-w-0 wrap-break-word">
                    Windows refused it, so it was switched off. {describeError(refused)}
                  </span>
                </span>
              )}
            </span>
            <span className="text-pretty">{cost}</span>
          </label>
        );
      })}
    </Group>
  );
}
