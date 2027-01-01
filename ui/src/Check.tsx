import { Drawer, Stack } from '@mantine/core';
import { Lines } from './lines';
import { useRecords } from './records';
import { Body, Name } from './type';

/** What `adr check` prints. */
export function Check({ opened, onClose }: { opened: boolean; onClose: () => void }) {
  const { check } = useRecords().page;
  return (
    <Drawer
      opened={opened}
      onClose={onClose}
      position="right"
      size="lg"
      title={<Name>Check</Name>}
    >
      <Stack gap="xl">
        {check.fails === 0 && <Body>Check passes.</Body>}
        {check.rows.length > 0 && <Lines rows={check.rows} />}
      </Stack>
    </Drawer>
  );
}
