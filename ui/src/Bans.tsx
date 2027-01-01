import { Button, Divider, Drawer, Group, Select, Stack, Textarea } from '@mantine/core';
import { useState } from 'react';
import { useAct, type Act } from './api';
import { Lines } from './lines';
import { useRecords } from './records';
import { Outcome } from './Outcome';
import { Name } from './type';

/** The phrases typed, and the two acts on them. */
function Phrases() {
  const { page } = useRecords();
  const act = useAct(page.token);
  const [phrases, setPhrases] = useState('');
  const [term, setTerm] = useState<string | null>(null);
  const terms = page.terms?.entries.filter((entry) => entry.takes_ban) ?? [];
  const empty = phrases.trim() === '';

  const run = async (one: Act) => {
    const done = await act.mutateAsync(one);
    // A line that did nothing is named by its number, and a phrase in use by
    // where it stands: the text typed stays to be read beside it.
    if (done.rows.every((row) => row.kind === 'event')) {
      setPhrases('');
      setTerm(null);
    }
  };
  const running = (path: Act['path']) => act.isPending && act.variables.path === path;

  return (
    <Stack gap="sm">
      <Textarea
        label="Phrases"
        description="One phrase a line"
        placeholder="A phrase to ban or unban"
        autosize
        minRows={2}
        maxRows={8}
        value={phrases}
        onChange={(event) => setPhrases(event.currentTarget.value)}
      />
      {terms.length > 0 && (
        <Select
          label="Term of a ban"
          description="Shown beside the ban in the list"
          placeholder="No term"
          data={terms.map((entry) => entry.name)}
          value={term}
          onChange={setTerm}
          searchable
          clearable
          nothingFoundMessage="No such term"
        />
      )}
      <Group justify="flex-end">
        <Button
          variant="default"
          loading={running('/api/unban')}
          disabled={empty || running('/api/ban')}
          onClick={() => run({ path: '/api/unban', phrases })}
        >
          Unban
        </Button>
        <Button
          loading={running('/api/ban')}
          disabled={empty || running('/api/unban')}
          onClick={() => run({ path: '/api/ban', phrases, term: term ?? undefined })}
        >
          Ban
        </Button>
      </Group>
      <Outcome act={act} nothing="Already banned" />
    </Stack>
  );
}

/** What `adr show --bans` prints, and the acts that ban and lift a ban. */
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
        <Phrases />
      </Stack>
    </Drawer>
  );
}
