import { Button, Divider, Drawer, Group, Stack, Textarea } from '@mantine/core';
import { useState } from 'react';
import { useAct } from './api';
import { Lines } from './lines';
import { useRecords } from './records';
import { Outcome } from './Outcome';
import { Name } from './type';

function Unban() {
  const act = useAct(useRecords().page.token);
  const [phrases, setPhrases] = useState('');
  return (
    <form
      onSubmit={async (event) => {
        event.preventDefault();
        const done = await act.mutateAsync({ path: '/api/unban', phrases });
        // A line that lifted nothing is named by its number: the text it is
        // a line of stays to be read beside it.
        if (done.rows.every((row) => row.kind === 'event')) {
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
          maxRows={8}
          value={phrases}
          onChange={(event) => setPhrases(event.currentTarget.value)}
        />
        <Group justify="flex-end">
          <Button
            type="submit"
            variant="default"
            loading={act.isPending}
            disabled={phrases.trim() === ''}
          >
            Unban
          </Button>
        </Group>
        <Outcome act={act} />
      </Stack>
    </form>
  );
}

/** What `adr show --bans` prints, and the act that lifts a ban. */
export function Bans({ opened, onClose }: { opened: boolean; onClose: () => void }) {
  const { bans } = useRecords().page;
  return (
    <Drawer
      opened={opened}
      onClose={onClose}
      position="right"
      size="lg"
      title={<Name>Bans</Name>}
    >
      <Stack gap="xl">
        <Lines rows={bans} />
        <Divider />
        <Unban />
      </Stack>
    </Drawer>
  );
}
