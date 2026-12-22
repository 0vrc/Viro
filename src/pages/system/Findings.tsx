import type { Finding } from "../../lib/generated/Finding";
import { ipc } from "../../lib/ipc";
import { Button } from "../../ui/Button";

export function Findings({ findings }: { findings: readonly Finding[] }) {
  return (
    <ul>
      {findings.map(({ title, detail, normal, page }) => (
        <li key={title} className="flex items-center gap-6 border-t border-rule min-h-row py-2 select-text">
          <div className="min-w-0 flex-1">
            <h3 className="font-medium">{title}</h3>
            <p className="text-12 text-secondary">{detail} {normal}</p>
          </div>
          {page !== null && (
            <Button onClick={() => void ipc.openPage(page)}>Open in Windows</Button>
          )}
        </li>
      ))}
    </ul>
  );
}
