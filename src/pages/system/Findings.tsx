import type { Finding } from "../../lib/generated/Finding";
import { ipc } from "../../lib/ipc";
import { Button } from "../../ui/Button";

export function Findings({ findings }: { findings: readonly Finding[] }) {
  return (
    <ul className="max-w-5xl">
      {findings.map(({ title, detail, normal, page }) => (
        <li key={title} className="flex items-center gap-6 border-t border-rule py-4 select-text">
          <div className="min-w-0 flex-1">
            <h3 className="text-15 font-medium">{title}</h3>
            <p>{detail}</p>
            <p className="text-secondary">{normal}</p>
          </div>
          {page !== null && (
            <Button onClick={() => void ipc.openPage(page)}>Open in Windows</Button>
          )}
        </li>
      ))}
    </ul>
  );
}
