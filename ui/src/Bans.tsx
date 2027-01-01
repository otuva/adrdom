import { Button, Divider, Drawer, Group, Select, Stack, Textarea } from '@mantine/core';
import { useState } from 'react';
import { useAct, type Act } from './api';
import { Lines } from './lines';
import { useRecords } from './records';
import { Outcome } from './Outcome';
import { Name } from './type';

/** The phrases typed, and the act on them. */
function Phrases({ act }: { act: ReturnType<typeof useAct> }) {
  const { page } = useRecords();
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

  return (
    <Stack gap="sm">
      <Textarea
        label="Phrases"
        description="One phrase a line"
        placeholder="A phrase to ban"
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
          loading={act.isPending}
          disabled={empty}
          onClick={() => run({ path: '/api/ban', phrases, term: term ?? undefined })}
        >
          Ban
        </Button>
      </Group>
    </Stack>
  );
}

/** What `adr show --bans` prints, each ban with the act that lifts it, and the
    act that bans. */
export function Bans({ opened, onClose }: { opened: boolean; onClose: () => void }) {
  const { bans, token } = useRecords().page;
  const act = useAct(token);
  return (
    <Drawer
      opened={opened}
      onClose={onClose}
      position="right"
      size="lg"
      title={<Name>Bans</Name>}
    >
      <Stack gap="xl">
        <Outcome act={act} nothing="Already banned" />
        {bans.nothing && <Lines rows={[bans.nothing]} />}
        {bans.banned.map((ban) => (
          <Group key={ban.key} justify="space-between" wrap="nowrap">
            <Lines rows={[ban.line]} />
            <Button
              variant="default"
              disabled={act.isPending}
              onClick={() => act.mutate({ path: '/api/unban', hash: ban.key })}
            >
              Unban
            </Button>
          </Group>
        ))}
        <Divider />
        <Phrases act={act} />
      </Stack>
    </Drawer>
  );
}
