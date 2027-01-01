import { Button, Divider, Drawer, Group, Stack, Text, Textarea } from '@mantine/core';
import { useState } from 'react';
import { useAct } from './api';
import { Lines } from './lines';
import { useRecords } from './records';
import { Outcome } from './Outcome';
import type { Row } from './record';

/** The lines of check that fail it. */
export function faults(rows: Row[]) {
  return rows.filter((row) => row.kind === 'finding' || row.kind === 'stop');
}

function Unban() {
  const act = useAct(useRecords().page.token);
  const [phrases, setPhrases] = useState('');
  return (
    <form
      onSubmit={async (event) => {
        event.preventDefault();
        const done = await act.mutateAsync({ path: '/api/unban', phrases });
        if (done.wrote) {
          setPhrases('');
        }
      }}
    >
      <Stack gap="sm">
        <Textarea
          label="Unban"
          description="One phrase a line"
          placeholder="A banned phrase"
          autosize
          minRows={2}
          value={phrases}
          onChange={(event) => setPhrases(event.currentTarget.value)}
        />
        <Group justify="flex-end">
          <Button type="submit" variant="default" loading={act.isPending}>
            Unban
          </Button>
        </Group>
        <Outcome act={act} />
      </Stack>
    </form>
  );
}

/** What `adr check` prints, and the one act no move names. */
export function Check({ opened, onClose }: { opened: boolean; onClose: () => void }) {
  const { check } = useRecords().page;
  return (
    <Drawer
      opened={opened}
      onClose={onClose}
      position="right"
      size="lg"
      title={
        <Text span size="lg" fw="var(--mantine-font-weight-bold)">
          Check
        </Text>
      }
    >
      <Stack gap="xl">
        {faults(check).length === 0 && <Text size="sm">Check passes.</Text>}
        {check.length > 0 && <Lines rows={check} />}
        <Divider />
        <Unban />
      </Stack>
    </Drawer>
  );
}
