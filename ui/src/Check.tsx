import { Marked } from './icons';
import { Lines } from './lines';
import { Panel } from './Panel';
import { useRecords } from './records';

/** What `adr check` prints. */
export function Check({ opened, onClose }: { opened: boolean; onClose: () => void }) {
  const { check } = useRecords().page;
  return (
    <Panel name="Check" opened={opened} onClose={onClose}>
      {check.fails === 0 && <Marked kind="done">Check passes</Marked>}
      {check.rows.length > 0 && <Lines rows={check.rows} />}
    </Panel>
  );
}
