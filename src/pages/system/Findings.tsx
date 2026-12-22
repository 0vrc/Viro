import type { Finding } from "../../lib/generated/Finding";
import { ipc } from "../../lib/ipc";
import { Button } from "../../ui/Button";
import { Group, Row } from "../../ui/Group";

export function Findings({ findings }: { findings: readonly Finding[] }) {
  return (
    <Group title="Worth a look">
      {findings.map(({ title, detail, normal, page }) => (
        <Row key={title} title={title} note={`${detail} ${normal}`}>
          {page !== null && <Button onClick={() => void ipc.openPage(page)}>Open in Windows</Button>}
        </Row>
      ))}
    </Group>
  );
}
