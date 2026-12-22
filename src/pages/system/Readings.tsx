import { Icon } from "../../ui/Icon";
import type { Reading } from "./hardware";

/** What was read from this PC, one line for each thing. */
export function Readings({ readings }: { readings: readonly Reading[] }) {
  return (
    <dl className="divide-y divide-rule select-text">
      {readings.map(({ icon, label, value, detail }, index) => (
        <div key={index} className="flex min-h-row items-center gap-3 px-4 py-2">
          <Icon name={icon} className="size-4.5 text-secondary" />
          <dt className="w-24 shrink-0 text-12 text-secondary">{label}</dt>
          <dd className="min-w-0 flex-1">
            <span className="block truncate font-medium" title={value}>{value}</span>
            {detail !== "" && <span className="block truncate text-12 text-secondary" title={detail}>{detail}</span>}
          </dd>
        </div>
      ))}
    </dl>
  );
}
